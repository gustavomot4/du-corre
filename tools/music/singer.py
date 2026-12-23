"""Makes the Kokoro voice model sing: the song decides when each syllable lands and on which note.

Kokoro (Apache-2.0) predicts how long every sound lasts and the pitch of the voice, then draws
the audio from both. This module opens that graph in memory and puts the song's own numbers in
place of the predicted ones, so the voice raps on the grid and sings the melody by itself,
without stretching a finished recording.
"""

from __future__ import annotations

import struct
import threading
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

RATE = 24_000
FRAME_S = 0.025
"""One duration frame of the model. The pitch has two values in each."""

DURATIONS = "/encoder/Clip_output_0"
PITCH = "/decoder/decoder/Unsqueeze_output_0"
PITCH_CODED = "/decoder/decoder/Unsqueeze_output_0_QuantizeInput_quantized"
VOICED_HZ = 12.0
# The model draws each sound a little before the place its duration says, measured on five voices
# by matching the energy of the vowels with their frames. In half frames.
EARLY = 5
EARLY_S = 0.056
"""The model draws no harmonics under 10 Hz: its way to say a sound has no voice."""

VOWELS = set("aeiouɐɑɒæɛɔəɨɪʊɯʌœøyɜAEIOUWYQ")
GLIDES = set("ɪʊjwɥ")
MARKS = set("ˈˌ̃ːˑʲʷʰ̩̯")
PAUSES = set(" ,.;:!?—…")


# --- The model graph -----------------------------------------------------------------------


def _varint(value: int) -> bytes:
    out = bytearray()
    while value > 127:
        out.append(value & 127 | 128)
        value >>= 7
    out.append(value)
    return bytes(out)


def _read_varint(data: memoryview, at: int) -> tuple[int, int]:
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return value, at


def _parts(data: memoryview):
    """Yields (field number, payload, whole field) of one protobuf message."""
    at = 0
    while at < len(data):
        start = at
        key, at = _read_varint(data, at)
        wire = key & 7
        payload = None
        if wire == 0:
            _, at = _read_varint(data, at)
        elif wire == 2:
            size, at = _read_varint(data, at)
            payload = data[at : at + size]
            at += size
        else:
            at += 4 if wire == 5 else 8
        yield key >> 3, payload, data[start:at]


def _bytes_field(number: int, payload: bytes) -> bytes:
    return _varint(number << 3 | 2) + _varint(len(payload)) + payload


def _node(op: str, inputs: list[str], outputs: list[str]) -> bytes:
    body = b"".join(_bytes_field(1, name.encode()) for name in inputs)
    body += b"".join(_bytes_field(2, name.encode()) for name in outputs)
    body += _bytes_field(3, (op + outputs[0]).encode()) + _bytes_field(4, op.encode())
    return _bytes_field(1, body)


def _value(name: str, dims: list[str]) -> bytes:
    """A float tensor with named dimensions, as a graph input or output."""
    shape = b"".join(_bytes_field(1, _bytes_field(2, dim.encode())) for dim in dims)
    tensor = b"\x08\x01" + _bytes_field(2, shape)
    return _bytes_field(1, name.encode()) + _bytes_field(2, _bytes_field(1, tensor))


def open_graph(model: bytes) -> bytes:
    """Rewires the model: durations come from outside, and so can the pitch.

    New inputs: `durations` (frames of each token), `keep` (0 or 1: how much of the predicted
    pitch stays) and `pitch` (Hz to add). New outputs: `natural` durations and `spoken` pitch.
    """
    head, graph = [], None
    for number, payload, whole in _parts(memoryview(model)):
        if number == 7:
            graph = payload
        else:
            head.append(bytes(whole))
    if graph is None:
        raise ValueError("not an ONNX model")

    scale = zero = None
    kept: list[bytes | memoryview] = []
    found = 0
    for number, payload, whole in _parts(graph):
        if number != 1:
            kept.append(whole)
            continue
        inputs = [bytes(p).decode() for n, p, _ in _parts(payload) if n == 1]
        outputs = [bytes(p).decode() for n, p, _ in _parts(payload) if n == 2]
        if outputs == [DURATIONS]:
            found += 1
            kept.append(_node("Clip", inputs, ["natural"]))
            kept.append(_node("Identity", ["durations"], [DURATIONS]))
        elif outputs == [PITCH_CODED]:
            # The predicted pitch, still packed in 8 bits, under a name of its own.
            found += 1
            kept.append(whole_with_output(payload, "spoken_coded"))
        elif outputs == [PITCH]:
            found += 1
            _, scale, zero = inputs
            kept.append(_node("DequantizeLinear", ["spoken_coded", scale, zero], ["spoken"]))
            kept.append(_node("Mul", ["spoken", "keep"], ["spoken_kept"]))
            kept.append(_node("Add", ["spoken_kept", "pitch"], [PITCH]))
            kept.append(_node("QuantizeLinear", [PITCH, scale, zero], [PITCH_CODED]))
        else:
            kept.append(whole)
    if found != 3:
        raise ValueError(f"this export of the voice model is not the expected one ({found}/3)")

    for name, dims in (("durations", ["one", "tokens_n"]), ("keep", ["a", "b", "half_frames"])):
        kept.append(_bytes_field(11, _value(name, dims)))
    kept.append(_bytes_field(11, _value("pitch", ["a", "b", "half_frames"])))
    kept.append(_bytes_field(12, _value("natural", ["one", "tokens_n"])))
    kept.append(_bytes_field(12, _value("spoken", ["a", "b", "half_frames"])))
    body = b"".join(bytes(part) for part in kept)
    return b"".join(head) + _bytes_field(7, body)


def whole_with_output(payload: memoryview, name: str) -> bytes:
    parts = [bytes(whole) for number, _, whole in _parts(payload) if number != 2]
    parts.append(_bytes_field(2, name.encode()))
    return _bytes_field(1, b"".join(parts))


# --- The score of one line -----------------------------------------------------------------


@dataclass
class Syllable:
    """One vowel and the sounds around it, as positions in the phoneme string."""

    onset: list[int] = field(default_factory=list)
    vowel: list[int] = field(default_factory=list)
    coda: list[int] = field(default_factory=list)


@dataclass
class Beat:
    """Where one syllable lands: vowel start and end in seconds, and the note (Hz) or None."""

    start_s: float
    end_s: float
    hz: float | None = None
    slide_to_hz: float | None = None


def syllables(phonemes: str) -> list[Syllable]:
    """Groups the phonemes around their vowels. A glide right after a vowel belongs to it."""
    found: list[Syllable] = []
    waiting: list[int] = []
    previous = ""
    for at, sound in enumerate(phonemes):
        if sound in MARKS:
            # Stress comes before its vowel; length and nasal marks come after.
            follows = sound not in "ˈˌ"
            (found[-1].vowel if follows and found and not waiting else waiting).append(at)
            if not follows:
                previous = ""
            continue
        glide = sound in GLIDES and previous in VOWELS
        # The little vowel after the r of "marcha" is how the r sounds, not a syllable.
        rolled = sound == "ə" and previous == "ɾ"
        if sound in VOWELS and not glide and not rolled:
            # A stress mark has its own share of the time of its vowel.
            cut = len(waiting)
            while cut and phonemes[waiting[cut - 1]] in "ˈˌ":
                cut -= 1
            found.append(Syllable(onset=waiting[:cut], vowel=[*waiting[cut:], at]))
            waiting = []
        elif glide and not waiting:
            found[-1].vowel.append(at)
        else:
            waiting.append(at)
        previous = sound
    if found:
        found[-1].coda = waiting
    for left, right in zip(found, found[1:]):
        # Sounds before a pause close the syllable they follow.
        cut = max((n + 1 for n, at in enumerate(right.onset) if phonemes[at] in PAUSES), default=0)
        left.coda, right.onset = right.onset[:cut], right.onset[cut:]
    return found


def fit(phonemes: str, count: int) -> list[Syllable]:
    """The syllables of a line sung in `count` beats, the way people sing.

    With too many, vowels that meet across words become one ("apaga a" turns into "apagá"),
    the weak ones first. With too few, a word that ends in "-io" or "-eio" opens in two.
    """
    groups = syllables(phonemes)
    while len(groups) > count:
        meetings = [
            (stressed(phonemes, left) + 2 * stressed(phonemes, right), at)
            for at, (left, right) in enumerate(zip(groups, groups[1:]))
            if not left.coda and all(phonemes[i] in MARKS or phonemes[i] == " " for i in right.onset)
            or left.coda and all(phonemes[i] == " " for i in left.coda)
            and all(phonemes[i] in MARKS for i in right.onset)
        ]
        if not meetings:
            break
        _, at = min(meetings)
        left, right = groups[at], groups[at + 1]
        joined = [*left.vowel, *left.coda, *right.onset, *right.vowel]
        groups[at : at + 2] = [Syllable(left.onset, joined, right.coda)]
    while len(groups) < count:
        opens = [
            at
            for at, group in enumerate(groups)
            if len(group.vowel) > 1
            and phonemes[group.vowel[-1]] == "ʊ"
            and phonemes[group.vowel[-2]] in "iɪ"
        ]
        if not opens:
            break
        group = groups[opens[-1]]
        groups.insert(opens[-1] + 1, Syllable([], [group.vowel.pop()], group.coda))
        group.coda = []
    return groups


def stressed(phonemes: str, group: Syllable) -> bool:
    return any(phonemes[i] == "ˈ" for i in group.vowel)


class Reader:
    """Turns text into the sounds the model knows."""

    def __init__(self):
        from kokoro_onnx.config import EspeakConfig
        from kokoro_onnx.tokenizer import Tokenizer

        self._tokenizer = Tokenizer(EspeakConfig())
        self._japanese = None
        # Neither of the two readers can be used from two threads.
        self._turn = threading.Lock()

    def phonemes(self, text: str, language: str) -> str:
        with self._turn:
            if language == "ja":
                if self._japanese is None:
                    from misaki import ja

                    self._japanese = ja.JAG2P()
                spoken, _ = self._japanese(text)
            else:
                spoken = self._tokenizer.phonemize(text, language)
            return " ".join(self._tokenizer.known(spoken).split())

    def tokens(self, phonemes: str) -> list[int]:
        return self._tokenizer.tokenize(phonemes)


class Singer(Reader):
    def __init__(self, model: Path, voices: Path):
        import onnxruntime as ort

        super().__init__()
        options = ort.SessionOptions()
        options.log_severity_level = 3
        options.intra_op_num_threads = 2
        self._session = ort.InferenceSession(
            open_graph(model.read_bytes()), options, providers=["CPUExecutionProvider"]
        )
        self._voices = np.load(voices)

    def style(self, voice: dict[str, float], tokens: int) -> np.ndarray:
        """One voice, or a blend of several: `{"pm_alex": 0.6, "am_onyx": 0.4}`."""
        total = sum(voice.values())
        mixed = sum(
            self._voices[name][min(tokens, len(self._voices[name])) - 1] * (share / total)
            for name, share in voice.items()
        )
        return np.asarray(mixed, dtype=np.float32).reshape(1, 256)

    def _run(self, wanted: list[str], tokens, style, frames, keep, pitch):
        feed = {
            "tokens": np.asarray([[0, *tokens, 0]], dtype=np.int64),
            "style": style,
            "speed": np.asarray([1.0], dtype=np.float32),
            "durations": frames.astype(np.float32)[None, :],
            "keep": keep.astype(np.float32)[None, None, :],
            "pitch": pitch.astype(np.float32)[None, None, :],
        }
        return self._session.run(wanted, feed)

    def natural_frames(self, tokens, style) -> np.ndarray:
        blank = np.ones(len(tokens) + 2)
        still = np.zeros(2 * len(blank))
        return self._run(["natural"], tokens, style, blank, still + 1, still)[0].ravel()

    def speak(self, phonemes: str, voice: dict[str, float], speed: float = 1.0) -> np.ndarray:
        """The line as the model would say it."""
        tokens = self.tokens(phonemes)
        style = self.style(voice, len(tokens))
        frames = np.maximum(1, np.round(self.natural_frames(tokens, style) / speed))
        still = np.zeros(int(2 * frames.sum()))
        return self._run(["audio"], tokens, style, frames, still + 1, still)[0].ravel()

    def sing(
        self,
        phonemes: str,
        beats: list[Beat],
        voice: dict[str, float],
        *,
        melody: float = 1.0,
        centre_hz: float | None = None,
        swing: float = 1.0,
        glide_s: float = 0.03,
        vibrato: float = 0.25,
        top_hz: float = 400.0,
    ) -> tuple[np.ndarray, float]:
        """Sings `phonemes`, one vowel on each beat.

        `melody` goes from 0 (spoken pitch) to 1 (the notes, hard tuned). A spoken pitch is moved
        to `centre_hz` and its ups and downs are scaled by `swing`. Over `top_hz` the voice would
        turn to breath, so the pitch bends to stay under it. Returns the audio and the
        second, in the time of the beats, where it starts.
        """
        groups = fit(phonemes, len(beats))
        if len(groups) != len(beats):
            shown = " ".join("".join(phonemes[i] for i in g.onset + g.vowel + g.coda) for g in groups)
            raise ValueError(f"{len(groups)} syllables for {len(beats)} beats: {shown}")
        tokens = self.tokens(phonemes)
        if len(tokens) != len(phonemes):
            raise ValueError(f"the model does not know every sound of {phonemes!r}")
        style = self.style(voice, len(tokens))
        natural = self.natural_frames(tokens, style)
        frames, starts, origin = _lay_out(phonemes, groups, beats, natural)

        half = int(2 * frames.sum())
        still = np.zeros(half)
        spoken = self._run(["spoken"], tokens, style, frames, still + 1, still)[0].ravel()
        voiced = spoken > VOICED_HZ
        # The model whispers some vowels. A singer does not.
        edges = np.concatenate([[0], np.cumsum(frames)]).astype(int) * 2 - EARLY
        for group in groups:
            voiced[edges[group.vowel[0] + 1] : edges[group.vowel[-1] + 2] + 1] = True
        curve = self._curve(spoken, voiced, beats, starts, half, melody, centre_hz, swing, glide_s, vibrato)
        over = np.maximum(12.0 * np.log2(curve / top_hz) + 2.0, 0.0)
        curve = curve * 2.0 ** ((2.0 * np.tanh(over / 2.0) - over) / 12.0)
        audio = self._run(["audio"], tokens, style, frames, still, curve * voiced)[0].ravel()
        return audio, origin

    @staticmethod
    def _curve(spoken, voiced, beats, starts, half, melody, centre_hz, swing, glide_s, vibrato):
        """Pitch of every half frame, in Hz."""
        semis = 12.0 * np.log2(np.maximum(spoken, VOICED_HZ))
        middle = float(np.median(semis[voiced])) if voiced.any() else 12.0 * np.log2(120.0)
        centre = 12.0 * np.log2(centre_hz) if centre_hz else middle
        talk = centre + (semis - middle) * swing
        notes = np.array(talk)
        step = FRAME_S / 2
        ends = [*starts[1:], half]
        for beat, first, last in zip(beats, starts, ends):
            if beat.hz is None:
                continue
            line = np.full(last - first, 12.0 * np.log2(beat.hz))
            clock = np.arange(last - first) * step
            if beat.slide_to_hz:
                length = max(beat.end_s - beat.start_s, 0.05)
                ramp = np.clip((clock - 0.35 * length) / (0.5 * length), 0.0, 1.0)
                line += ramp * 12.0 * np.log2(beat.slide_to_hz / beat.hz)
            late = np.clip((clock - 0.22) / 0.2, 0.0, 1.0)
            line += vibrato * late * np.sin(2 * np.pi * 5.4 * clock)
            notes[first:last] = line
        mixed = talk + (notes - talk) * melody
        width = max(1, int(round(glide_s / step)))
        if width > 1:
            padded = np.pad(mixed, (width, width), mode="edge")
            mixed = np.convolve(padded, np.ones(width) / width, mode="same")[width:-width]
        return 2.0 ** (mixed / 12.0)


def _lay_out(phonemes, groups, beats, natural):
    """Frames of every token so that each vowel starts on its beat.

    Consonants keep their natural length, squeezed when the gap is short, and vowels take what
    is left. Returns the frames, the first half frame of each syllable and the start second.
    """
    frames = np.zeros(len(natural))
    own = natural[1:-1]
    first = groups[0]
    lead = np.round(own[first.onset]) if first.onset else np.zeros(0)
    for at, size in zip(first.onset, lead):
        frames[at + 1] = min(max(size, 1), 6)
    # Without this silence the model swallows the first sound.
    frames[0] = np.clip(np.round(natural[0]), 9, 16)
    before = float(frames[0] + sum(frames[i + 1] for i in first.onset)) * FRAME_S
    origin = beats[0].start_s - before + EARLY_S
    now = beats[0].start_s

    vowel_at = []
    for index, (group, beat) in enumerate(zip(groups, beats)):
        vowel_at.append(now)
        after = groups[index + 1].onset if index + 1 < len(groups) else []
        target = beats[index + 1].start_s if index + 1 < len(beats) else None
        room = None if target is None else max(2, int(round((target - now) / FRAME_S)))
        sung = max(1, int(round((beat.end_s - now) / FRAME_S)))

        closing = [i for i in group.coda if phonemes[i] not in PAUSES]
        silent = [i for i in group.coda if phonemes[i] in PAUSES]
        need = {i: float(np.clip(np.round(own[i]), 1, 5)) for i in [*closing, *after]}
        for i in [*group.coda, *after]:
            if phonemes[i] in MARKS or phonemes[i] == " ":
                need[i] = 0.0
        if room is not None:
            # At least half of the gap, or two frames, is vowel.
            budget = room - max(2, int(np.ceil(room * 0.5)))
            while sum(need.values()) > budget and any(need.values()):
                longest = max(need, key=need.get)
                need[longest] -= 1.0
        used = int(sum(need.values()))
        length = sung if room is None else min(max(sung, 1), room - used)
        rest = 0 if room is None else room - used - length
        if rest and not silent:
            # Nowhere to breathe: the vowel holds until the next sound.
            length, rest = length + rest, 0
        nucleus = [i for i in group.vowel if phonemes[i] in VOWELS]
        longer = [i for i in group.vowel if phonemes[i] in "ˈˌː"]
        left = length
        for at in longer:
            # The stress mark and the long mark are time of the vowel too.
            frames[at + 1] = min(int(np.clip(own[at], 1, 5)), left // 3)
            left -= int(frames[at + 1])
        for spot, at in enumerate(nucleus):
            # Of two vowels in one breath, each has its share. A glide only colours the end.
            most = left // len(nucleus) if phonemes[at] not in GLIDES else min(left // 3, 4)
            frames[at + 1] = min(int(np.clip(own[at], 1, 6)), most) if spot else 0
        frames[nucleus[0] + 1] = left - sum(frames[i + 1] for i in nucleus[1:])
        for at, size in need.items():
            frames[at + 1] = size
        if rest:
            frames[silent[0] + 1] += rest
        now += (length + used + rest) * FRAME_S
    if groups[-1].coda:
        for at in groups[-1].coda:
            if phonemes[at] in PAUSES:
                frames[at + 1] = max(frames[at + 1], 2)
    frames[-1] = 4

    edges = np.concatenate([[0], np.cumsum(frames)])
    starts = []
    for index, group in enumerate(groups):
        opening = min([*group.onset, *group.vowel]) + 1
        starts.append(0 if index == 0 else int(2 * edges[opening]) - EARLY)
    return frames, starts, origin
