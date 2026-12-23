"""The sampler: short voices on a grid of sixteenths, as a funk DJ plays them.

`chops.toml` says what each pad holds. A song puts them on its bars:

    [[adlib]]
    part = "drop"                       # every time this part comes
    bars = [0, 4]                       # or `bar = 0`, counted from the start of the part
    pads = { d = "du_corre", v = "vai" }
    play = "D.....d..d..v..v"           # one sixteenth each, in capitals louder
    fx = "megafone"                     # instead of the usual effect of the pad
    gain_db = -2

    pad = "ie"                          # one pad played as an instrument, on notes
    notes = "D4:3 F4:3 A4:2 .:8"

A pad stops when the next one starts, unless `ring = true`.
"""

from __future__ import annotations

import re
import threading
import tomllib
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from effects import RATE, STYLES, Take, Wet, resample, run

BANK = Path(__file__).resolve().parent / "chops.toml"
STEPS_PER_BAR = 16
KNOWN_PAD = {"file", "slice_s", "mc", "who", "say", "lang", "note", "pace_s", "tape", "bars", "root"}
KNOWN_PAD |= {"reverse", "hold_s", "fx", "gain_db"}
KNOWN_ADLIB = {"part", "bar", "bars", "pads", "pad", "play", "notes", "fx", "gain_db", "ring", "tape"}


@dataclass
class Hit:
    step: int
    pad: str
    strength: float
    hz: float | None = None
    steps: int = 0


@dataclass
class Adlib:
    """One pattern of pads, and every moment of the song where it plays."""

    say: str
    hits: list[Hit]
    starts_s: list[float]
    steps: int
    fx: str | None
    gain_db: float
    ring: bool
    tape: float


@dataclass
class Pad:
    audio: np.ndarray
    lead: int
    """Samples before the vowel, which is what the ear puts on the beat."""
    root_hz: float
    fx: str
    gain_db: float
    fitted: bool = False
    """Cut to a number of bars, so its length never changes."""


def load_bank() -> dict:
    with BANK.open("rb") as file:
        bank = tomllib.load(file)
    for name, pad in bank.items():
        if unknown := set(pad) - KNOWN_PAD:
            raise SystemExit(f"chops.toml, {name}: unknown {', '.join(unknown)}")
        if len({"file", "mc", "who"} & set(pad)) != 1:
            raise SystemExit(f"chops.toml, {name}: needs one of file, mc and who")
        if pad.get("fx", "corte") not in STYLES:
            raise SystemExit(f"chops.toml, {name}: there is no effect {pad['fx']}")
    return bank


def read_adlib(entry: dict, where: str, begins: dict, bars_of: dict, bar_s: float, melody) -> Adlib:
    """Reads one `[[adlib]]`. `melody` turns notes into beats, in sixteenths."""
    if unknown := set(entry) - KNOWN_ADLIB:
        raise SystemExit(f"{where}: unknown {', '.join(unknown)}")
    if entry["part"] not in begins:
        raise SystemExit(f"{where}: the song has no part {entry['part']}")
    if "notes" in entry:
        beats, steps = melody(entry["notes"])
        hits = [
            Hit(round(b.start_s), entry["pad"], 0.9, b.hz, round(b.end_s - b.start_s)) for b in beats
        ]
        say = entry["pad"]
    else:
        pads = entry.get("pads") or {"x": entry["pad"]}
        marks = re.sub(r"[\s|]", "", entry["play"])
        if wrong := set(marks.lower()) - set(pads) - {"."}:
            raise SystemExit(f"{where}: no pad for {', '.join(sorted(wrong))}")
        hits = [
            Hit(at, pads[mark.lower()], 1.0 if mark.isupper() else 0.82)
            for at, mark in enumerate(marks)
            if mark != "."
        ]
        steps, say = len(marks), " ".join(pads.values())
    bars = entry.get("bars", [entry.get("bar", 0)])
    room = bars_of[entry["part"]] - max(bars)
    if not hits or steps % STEPS_PER_BAR or steps > room * STEPS_PER_BAR:
        raise SystemExit(f"{where}: {steps} sixteenths with {room} bars left")
    return Adlib(
        say=say,
        hits=hits,
        starts_s=[(b + bar) * bar_s for b in begins[entry["part"]] for bar in bars],
        steps=steps,
        fx=entry.get("fx"),
        gain_db=entry.get("gain_db", 0.0),
        ring=entry.get("ring", False),
        tape=entry.get("tape", 0.0),
    )


class Sampler:
    """Fills the pads, each one only once for each tempo."""

    def __init__(self, bank: dict, booth, fetch) -> None:
        self.bank = bank
        self.booth = booth
        self.fetch = fetch
        self.pads: dict[tuple[str, float], Pad] = {}
        self.speakers: dict = {}
        self.lock = threading.Lock()

    def pad(self, name: str, step_s: float) -> Pad:
        with self.lock:
            key = (name, step_s)
            if key not in self.pads:
                self.pads[key] = self._fill(name, step_s)
            return self.pads[key]

    def play(self, adlib: Adlib, step_s: float) -> tuple[Wet, float]:
        """The pattern with its effects, and the second where it starts."""
        pads = {hit.pad: self.pad(hit.pad, step_s) for hit in adlib.hits}
        cuts = []
        for hit in adlib.hits:
            pad = pads[hit.pad]
            up = 2.0 ** (adlib.tape / 12.0) * (hit.hz / pad.root_hz if hit.hz else 1.0)
            if up == 1.0:
                audio = pad.audio
            elif pad.fitted:
                audio = higher(pad.audio, 12.0 * np.log2(up))
            else:
                audio = resample(pad.audio, 1.0 / up)
            cuts.append((int(hit.step * step_s * RATE) - int(pad.lead / up), audio, hit))
        # The consonants come before the first beat.
        lead = max(0, -min(at for at, _, _ in cuts))
        cuts = [(at + lead, audio, hit) for at, audio, hit in cuts]
        size = max(at + len(audio) for at, audio, _ in cuts)
        dry = np.zeros(size + 1)
        for (at, audio, hit), after in zip(cuts, [*cuts[1:], None]):
            end = len(audio)
            if after is not None and not adlib.ring:
                end = min(end, max(after[0] - at, 64))
            if hit.steps:
                end = min(end, int((hit.steps * step_s + 0.03) * RATE))
            piece = audio[:end] * hit.strength
            fade = min(len(piece), int(0.007 * RATE))
            if end < len(audio):
                piece[-fade:] *= np.linspace(1.0, 0.0, fade)
            dry[at : at + len(piece)] += piece[: size - at]
        first = pads[adlib.hits[0].pad]
        wet = STYLES[adlib.fx or first.fx](Take(dry, -lead / RATE, [], step_s, 0))
        return wet, -lead / RATE

    def _fill(self, name: str, step_s: float) -> Pad:
        if name not in self.bank:
            raise SystemExit(f"chops.toml has no pad called {name}")
        spec = self.bank[name]
        root = note_hz(spec.get("root") or spec.get("note") or "D4")
        if "file" in spec:
            audio = read_mono(self.fetch(spec["file"]))
            if cut := spec.get("slice_s"):
                audio = audio[int(cut[0] * RATE) : int(cut[1] * RATE)]
        elif "mc" in spec:
            audio = self._speak(spec["mc"], spec["say"])
        else:
            audio = self.booth.word(spec, root)
        if bars := spec.get("bars"):
            audio = higher(audio, 0.0, len(audio) / (bars * STEPS_PER_BAR * step_s * RATE))
        else:
            audio = trim(audio)
        if tape := spec.get("tape"):
            audio = resample(audio, 2.0 ** (-tape / 12.0))
        if held := spec.get("hold_s"):
            audio = audio[: int(held * RATE)].copy()
            audio[-int(0.02 * RATE) :] *= np.linspace(1.0, 0.0, int(0.02 * RATE))
        lead = 0 if bars else attack(audio)
        if spec.get("reverse"):
            audio, lead = audio[::-1].copy(), 0
        audio = audio / max(np.abs(audio).max(), 1e-5)
        return Pad(audio, lead, root, spec.get("fx", "corte"), spec.get("gain_db", 0.0), bool(bars))

    def _speak(self, mc: str, text: str) -> np.ndarray:
        from piper_tts import PiperVoice, SynthesisConfig

        if mc not in self.speakers:
            self.speakers[mc] = PiperVoice.load(str(self.fetch(mc)), config_path=str(self.fetch(f"{mc}-config")))
        voice = self.speakers[mc]
        # Fast and even, as somebody who shouts on the microphone of the party.
        manner = SynthesisConfig(length_scale=0.84, noise_scale=0.58, noise_w_scale=0.36)
        said = np.concatenate([chunk.audio_float_array for chunk in voice.synthesize(text, manner)])
        return resample(said.astype(np.float64), RATE / voice.config.sample_rate)


def higher(audio: np.ndarray, semitones: float, speed: float = 1.0) -> np.ndarray:
    """Another pitch and another speed, each on its own."""
    from pedalboard import time_stretch

    return time_stretch(audio.astype(np.float32), RATE, speed, semitones)[0].astype(np.float64)


def read_mono(path: Path) -> np.ndarray:
    from pedalboard.io import AudioFile

    with AudioFile(str(path)).resampled_to(RATE) as file:
        return file.read(file.frames).mean(0).astype(np.float64)


def loudness(audio: np.ndarray, seconds: float = 0.006) -> np.ndarray:
    size = int(seconds * RATE)
    return np.sqrt(np.convolve(audio**2, np.ones(size) / size, "same"))


def trim(audio: np.ndarray, floor_db: float = -33.0) -> np.ndarray:
    """Takes the silence off both ends."""
    heard = np.flatnonzero(loudness(audio) > np.abs(audio).max() * 10 ** (floor_db / 20))
    if not len(heard):
        return audio
    first, last = max(0, heard[0] - int(0.006 * RATE)), heard[-1] + int(0.035 * RATE)
    audio = audio[first:last].copy()
    for edge, seconds in ((slice(None), 0.004), (slice(None, None, -1), 0.02)):
        size = min(len(audio), int(seconds * RATE))
        audio[edge][:size] *= np.linspace(0.0, 1.0, size)
    return audio


def attack(audio: np.ndarray) -> int:
    """Samples until the first vowel is open, up to 90 ms."""
    from pedalboard import LowpassFilter

    body = loudness(run([LowpassFilter(1_100.0)], audio), 0.012)
    early = body[: int(0.3 * RATE)]
    return min(int(np.argmax(early > 0.45 * early.max())), int(0.09 * RATE))


def note_hz(name: str) -> float:
    from sheet import note_hz as read

    return read(name)
