"""What happens to a voice between the singer and the mix.

Every effect takes a mono line at 44.1 kHz and gives back a stereo one, plus how much of it
goes to the echo and to the room that the whole song shares. The plugins are Spotify's
pedalboard (GPL-3.0).
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np
from pedalboard import (
    Bitcrush,
    Chorus,
    Clipping,
    Compressor,
    Distortion,
    GSMFullRateCompressor,
    HighpassFilter,
    HighShelfFilter,
    LowpassFilter,
    LowShelfFilter,
    PeakFilter,
    Pedalboard,
    Phaser,
)

RATE = 44_100
TARGET = 0.12
"""Level of a finished line, before the mix sets its place."""


@dataclass
class Take:
    """A line as the singer left it, and what the effects need to know about it."""

    audio: np.ndarray
    origin_s: float
    """Where the audio starts, in the time of the beats."""
    beats: list
    step_s: float
    seed: int


@dataclass
class Wet:
    audio: np.ndarray
    """Stereo, one row for each side."""
    echo: float = 0.0
    room: float = 0.0


def run(chain: list, audio: np.ndarray) -> np.ndarray:
    return Pedalboard(chain)(audio.astype(np.float32), RATE, reset=True)


def level(audio: np.ndarray, target: float = TARGET) -> np.ndarray:
    """Brings the loud half of a line to `target`."""
    size = 1024
    mono = audio if audio.ndim == 1 else audio.mean(0)
    blocks = mono[: len(mono) // size * size].reshape(-1, size)
    if not len(blocks):
        return audio
    power = np.sort((blocks**2).mean(1))[::-1]
    loud = np.sqrt(power[: max(1, len(power) // 3)].mean())
    return audio * (target / max(loud, 1e-5))


def resample(audio: np.ndarray, ratio: float, taps: int = 24) -> np.ndarray:
    """Plays `audio` at `1 / ratio` of its speed: a ratio of 2 gives twice the samples."""
    count = int(len(audio) * ratio)
    return read_at(audio, np.arange(count) / ratio, taps, min(1.0, ratio))


def read_at(audio: np.ndarray, where: np.ndarray, taps: int = 24, cut: float = 1.0) -> np.ndarray:
    """The samples of `audio` at any positions, through a windowed sinc."""
    base = np.floor(where).astype(np.int64)
    part = where - base
    padded = np.pad(audio, taps)
    out = np.zeros(len(where))
    for tap in range(-taps // 2 + 1, taps // 2 + 1):
        far = tap - part
        window = 0.5 + 0.5 * np.cos(np.pi * np.clip(far / (taps / 2), -1.0, 1.0))
        index = np.clip(base + tap + taps, 0, len(padded) - 1)
        out += padded[index] * np.sinc(far * cut) * cut * window
    return out


def clean(audio: np.ndarray, low_hz: float = 100.0, presence_db: float = 4.0) -> np.ndarray:
    """What any voice gets first: no rumble, no mud, even level, words up front."""
    return level(
        run(
            [
                HighpassFilter(low_hz),
                HighpassFilter(low_hz),
                PeakFilter(320.0, -3.0, 0.9),
                Compressor(threshold_db=-24.0, ratio=4.0, attack_ms=4.0, release_ms=90.0),
                PeakFilter(3_200.0, presence_db, 0.8),
                HighShelfFilter(7_500.0, 4.0),
                Compressor(threshold_db=-18.0, ratio=3.0, attack_ms=1.0, release_ms=60.0),
            ],
            level(audio, 0.1),
        )
    )


def dirt(audio: np.ndarray, drive_db: float, low_hz: float, high_hz: float) -> np.ndarray:
    """The same voice through an amplifier that cannot take it."""
    return level(
        run(
            [
                HighpassFilter(low_hz),
                Distortion(drive_db=drive_db),
                PeakFilter(1_700.0, 3.0, 0.8),
                LowpassFilter(high_hz),
                LowpassFilter(high_hz),
            ],
            level(audio, 0.1),
        )
    )


def shifted(audio: np.ndarray, cents: float, late_ms: float) -> np.ndarray:
    """A second take: the pitch wavers around `cents` and the timing is never the same."""
    clock = np.arange(len(audio))
    depth = 2.0 ** (abs(cents) / 1200.0) - 1.0
    period = 2.6 * RATE
    sway = np.sign(cents) * depth * period / (2 * np.pi) * np.sin(2 * np.pi * clock / period)
    return read_at(audio, clock - late_ms * 0.001 * RATE + sway, taps=16)


def spread(middle: np.ndarray, sides: list[tuple[np.ndarray, float, float]]) -> np.ndarray:
    """Stereo from a centre and copies of it, each with a gain and a pan."""
    out = np.stack([middle, middle])
    for copy, gain, pan in sides:
        angle = (pan + 1.0) * np.pi / 4
        size = min(len(copy), out.shape[1])
        out[:, :size] += gain * np.sqrt(2) * np.outer([np.cos(angle), np.sin(angle)], copy[:size])
    return out


def street(take: Take) -> Wet:
    voice = clean(take.audio)
    rough = dirt(voice, 20.0, 260.0, 6_500.0)
    body = level(voice + 0.55 * rough)
    sides = [(shifted(body, 14, 17), 0.3, -0.8), (shifted(body, -13, 23), 0.3, 0.8)]
    return Wet(spread(body, sides), echo=0.2, room=0.14)


def shout(take: Take) -> Wet:
    voice = clean(take.audio, 170.0, 6.0)
    rough = dirt(voice, 32.0, 380.0, 5_600.0)
    body = level(0.55 * voice + rough)
    sides = [(shifted(rough, 18, 13), 0.34, -0.9), (shifted(rough, -17, 19), 0.34, 0.9)]
    return Wet(spread(body, sides), echo=0.26, room=0.16)


def deep(take: Take) -> Wet:
    voice = clean(take.audio, 62.0, 4.5)
    # An octave below, made only of the chest.
    under = run([LowpassFilter(420.0), LowpassFilter(420.0)], octave_down(take.audio))
    rough = dirt(voice, 16.0, 200.0, 4_800.0)
    body = level(voice + 0.4 * rough + 0.35 * level(under))
    sides = [(shifted(voice, 9, 15), 0.2, -0.7), (shifted(voice, -9, 21), 0.2, 0.7)]
    return Wet(spread(body, sides), echo=0.14, room=0.12)


def octave_down(audio: np.ndarray) -> np.ndarray:
    """Turns over every second cycle, as the old octave pedals do."""
    low = run([LowpassFilter(300.0) for _ in range(3)], audio)
    rising = np.flatnonzero((low[:-1] <= 0) & (low[1:] > 0)) + 1
    flips = np.zeros(len(low), dtype=np.int64)
    flips[rising] = 1
    return low * np.where(np.cumsum(flips) % 2, 1.0, -1.0)


def crowd(takes: list[Take]) -> Wet:
    """Everybody shouts the same thing, nobody at the same time."""
    rng = np.random.default_rng(takes[0].seed)
    origin = min(take.origin_s for take in takes)
    size = max(len(t.audio) + int((t.origin_s - origin) * RATE) for t in takes) + RATE // 6
    out = np.zeros((2, size))
    copies = 2
    for number, take in enumerate(takes):
        voice = clean(take.audio, 180.0, 4.0)
        rough = level(voice + 0.45 * dirt(voice, 18.0, 300.0, 5_500.0))
        for copy in range(copies):
            place = number * copies + copy
            pan = 1.8 * (place + 0.5) / (len(takes) * copies) - 0.9
            again = shifted(rough, rng.uniform(-22, 22), rng.uniform(0, 26))
            first = int((take.origin_s - origin) * RATE)
            angle = (pan + 1.0) * np.pi / 4
            out[:, first : first + len(again)] += np.outer([np.cos(angle), np.sin(angle)], again)
    takes[0].origin_s = origin
    return Wet(level(out), echo=0.1, room=0.24)


def robot(take: Take) -> Wet:
    """A vocoder: the words shape a chord of saws on the notes of the line."""
    clock = np.arange(len(take.audio)) / RATE + take.origin_s
    hz = np.full(len(clock), take.beats[0].hz or 110.0)
    for beat in take.beats:
        hz[clock >= beat.start_s] = beat.hz or 110.0
    # A little slide between the notes, as on a machine of the time.
    width = int(0.03 * RATE)
    hz = np.convolve(np.pad(hz, width, mode="edge"), np.ones(width) / width, "same")[width:-width]
    turns = np.cumsum(hz) / RATE
    carrier = np.zeros(len(clock))
    for ratio, gain in ((0.5, 0.8), (0.503, 0.6), (1.0, 1.0), (1.006, 0.9), (0.994, 0.9), (1.498, 0.4)):
        carrier += gain * (2.0 * ((turns * ratio + gain) % 1.0) - 1.0)
    noise = np.random.default_rng(take.seed).normal(0.0, 1.0, len(clock))
    voice = clean(take.audio, 90.0, 5.0)
    spoken = level(_vocode(voice, carrier + 0.35 * noise))
    crushed = run([Distortion(drive_db=9.0), Bitcrush(bit_depth=9), HighShelfFilter(5_000.0, 3.0)], spoken)
    body = level(spoken + 0.7 * level(crushed) + 0.3 * voice)
    wide = Pedalboard([Chorus(rate_hz=0.6, depth=0.3, mix=0.5)])(
        np.stack([body, np.roll(body, 380)]).astype(np.float32), RATE
    )
    return Wet(level(wide.astype(np.float64)), echo=0.3, room=0.2)


def _vocode(voice: np.ndarray, carrier: np.ndarray, bands: int = 28) -> np.ndarray:
    size, hop = 1024, 256
    window = np.hanning(size)
    count = 1 + max(0, (len(voice) - size)) // hop
    at = np.arange(count)[:, None] * hop + np.arange(size)
    padded = max(len(voice), size)
    voice, carrier = (np.pad(x, (0, padded - len(x))) for x in (voice, carrier))
    speech = np.abs(np.fft.rfft(voice[at] * window, axis=1))
    tone = np.fft.rfft(carrier[at] * window, axis=1)
    hz = np.fft.rfftfreq(size, 1 / RATE)
    centres = np.geomspace(110.0, 9_500.0, bands)
    spot = np.interp(np.log(np.maximum(hz, 20.0)), np.log(centres), np.arange(bands))
    share = np.maximum(0.0, 1.0 - np.abs(spot[:, None] - np.arange(bands)))
    share[hz < 80.0] = 0.0
    shape = np.sqrt((speech**2) @ share) @ share.T
    own = np.sqrt((np.abs(tone) ** 2) @ share) @ share.T
    made = np.fft.irfft(tone * shape / (own + 1e-3), size, axis=1) * window
    out = np.zeros(padded)
    np.add.at(out, at, made)
    return out


def radio(take: Take) -> Wet:
    """The police centre, with the click of the button and the hiss before the words."""
    lead, tail = int(0.16 * RATE), int(0.22 * RATE)
    voice = np.concatenate([np.zeros(lead), clean(take.audio, 300.0, 6.0), np.zeros(tail)])
    rng = np.random.default_rng(take.seed)
    hiss = rng.normal(0.0, 0.03, len(voice))
    hiss[:lead] *= 3.0
    hiss[-tail:] *= 4.0
    edge = int(0.004 * RATE)
    hiss[:edge] += rng.normal(0.0, 0.5, edge)
    hiss[-edge:] += rng.normal(0.0, 0.5, edge)
    said = run(
        [
            HighpassFilter(480.0),
            HighpassFilter(480.0),
            Distortion(drive_db=24.0),
            GSMFullRateCompressor(),
            LowpassFilter(2_900.0),
            LowpassFilter(2_900.0),
            PeakFilter(1_500.0, 5.0, 1.0),
        ],
        voice + hiss,
    )
    take.origin_s -= lead / RATE
    return Wet(np.stack([level(said)] * 2), echo=0.12, room=0.05)


def blown(take: Take) -> Wet:
    """Bright and burst, as in phonk."""
    voice = clean(take.audio, 200.0, 5.0)
    rough = dirt(voice, 34.0, 420.0, 7_500.0)
    crushed = level(run([Bitcrush(bit_depth=5), LowpassFilter(8_000.0)], voice))
    body = level(0.5 * voice + 0.9 * rough + 0.35 * crushed)
    sides = [(shifted(rough, 22, 14), 0.42, -0.9), (shifted(rough, -20, 21), 0.42, 0.9)]
    return Wet(spread(body, sides), echo=0.3, room=0.26)


def doll(take: Take) -> Wet:
    voice = clean(take.audio, 240.0, 4.0)
    rough = dirt(voice, 26.0, 600.0, 8_000.0)
    phased = level(run([Phaser(rate_hz=0.4, depth=0.6, mix=0.5)], voice))
    body = level(phased + 0.6 * rough)
    sides = [(shifted(phased, 26, 19), 0.5, -1.0), (shifted(phased, -24, 27), 0.5, 1.0)]
    return Wet(spread(body, sides), echo=0.32, room=0.34)


def shadow(take: Take) -> Wet:
    """A voice from a tape that was left in the sun."""
    voice = clean(take.audio, 70.0, 5.0)
    clock = np.arange(len(voice))
    wow = 42.0 * np.sin(2 * np.pi * 0.7 * clock / RATE) + 7.0 * np.sin(2 * np.pi * 6.1 * clock / RATE)
    worn = read_at(voice, clock + wow, taps=16)
    rough = dirt(worn, 26.0, 160.0, 4_200.0)
    body = level(run([LowShelfFilter(180.0, 3.0), LowpassFilter(6_000.0)], 0.7 * worn + 0.8 * rough))
    sides = [(shifted(rough, 16, 24), 0.35, -0.9), (shifted(rough, -15, 31), 0.35, 0.9)]
    return Wet(spread(body, sides), echo=0.26, room=0.34)


def far(take: Take) -> Wet:
    voice = clean(take.audio, 380.0, 2.0)
    thin = level(run([LowpassFilter(3_200.0), LowpassFilter(3_200.0)], voice))
    sides = [(shifted(thin, 12, 19), 0.6, -1.0), (shifted(thin, -12, 29), 0.6, 1.0)]
    return Wet(0.55 * spread(thin, sides), echo=0.6, room=0.8)


def tuned(take: Take) -> Wet:
    """Trap singing: hard on the note, wide, with air."""
    voice = clean(take.audio, 120.0, 4.0)
    rough = dirt(voice, 14.0, 500.0, 7_000.0)
    body = level(voice + 0.28 * rough)
    double = run([HighpassFilter(300.0), HighShelfFilter(6_000.0, 3.0)], body)
    sides = [(shifted(double, 11, 18), 0.42, -0.95), (shifted(double, -10, 26), 0.42, 0.95)]
    return Wet(spread(body, sides), echo=0.3, room=0.3)


def record(take: Take) -> Wet:
    """The word under the hand of a DJ: pushed, pulled back and let go."""
    voice = level(
        run([HighpassFilter(220.0), Clipping(threshold_db=-14.0), LowpassFilter(5_200.0)], clean(take.audio))
    )
    first = max(0, int((take.beats[0].start_s - take.origin_s) * RATE))
    word = voice[max(0, first - RATE // 40) :]
    # Speeds of the hand on each sixteenth: forward, back, forward, back, and play.
    moves = [1.5, -1.5, 1.8, -1.4, 0.9, -1.3, 2.0, -1.2]
    step = int(take.step_s * RATE)
    speed = np.concatenate([np.full(step, move) for move in moves] + [np.ones(len(word))])
    speed = np.convolve(speed, np.hanning(step // 2) / np.hanning(step // 2).sum(), "same")
    where = np.cumsum(speed) / 1.0
    where = np.clip(where, 0, len(word) - 1)
    heard = read_at(word, where, taps=16)
    # The fader closes a little before each turn of the hand.
    gate = np.ones(len(heard))
    for number in range(len(moves)):
        gate[(number + 1) * step - step // 6 : (number + 1) * step] = 0.0
    gate = np.convolve(gate, np.ones(128) / 128, "same")
    take.origin_s = take.beats[0].start_s
    return Wet(np.stack([level(heard * gate)] * 2), echo=0.1, room=0.06)


EFFECTS: dict[str, Callable[[Take], Wet]] = {
    "rua": street,
    "grito": shout,
    "grave": deep,
    "robo": robot,
    "radio": radio,
    "estourada": blown,
    "boneca": doll,
    "sombra": shadow,
    "longe": far,
    "afinado": tuned,
    "disco": record,
}
