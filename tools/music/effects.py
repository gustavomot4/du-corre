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
    Compressor,
    Distortion,
    HighpassFilter,
    HighShelfFilter,
    LowpassFilter,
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


def tuned(take: Take) -> Wet:
    """Trap singing: hard on the note, wide, with air."""
    voice = clean(take.audio, 120.0, 4.0)
    rough = dirt(voice, 14.0, 500.0, 7_000.0)
    body = level(voice + 0.28 * rough)
    double = run([HighpassFilter(300.0), HighShelfFilter(6_000.0, 3.0)], body)
    sides = [(shifted(double, 11, 18), 0.42, -0.95), (shifted(double, -10, 26), 0.42, 0.95)]
    return Wet(spread(body, sides), echo=0.3, room=0.3)


def shaped(audio: np.ndarray, low_hz: float, high_hz: float, lift_hz: float, lift_db: float) -> np.ndarray:
    """One smooth curve: soft edges at both ends and a bell where the words are."""
    size = 1 << max(1, len(audio) - 1).bit_length()
    hz = np.fft.rfftfreq(size, 1 / RATE)
    low = (hz / low_hz) ** 2
    high = (high_hz / np.maximum(hz, 1.0)) ** 3
    bell = 10 ** (lift_db * np.exp(-0.5 * ((hz - lift_hz) / (0.55 * lift_hz)) ** 2) / 20)
    curve = low / (1.0 + low) * high / (1.0 + high) * bell
    return np.fft.irfft(np.fft.rfft(audio, size) * curve, size)[: len(audio)]


def pad_style(
    low_hz: float,
    high_hz: float,
    lift: tuple[float, float],
    drive: float,
    double_ms: float,
    echo: tuple[int, float],
    room: float = 0.06,
) -> Callable[[Take], Wet]:
    """The sound of the pads of a baile: narrow, driven, doubled on one side, and an echo that
    jumps from ear to ear every `echo[0]` sixteenths."""

    def treat(take: Take) -> Wet:
        voice = np.tanh(shaped(take.audio, low_hz, high_hz, *lift) * drive)
        far = shaped(voice, 380.0, 2_900.0, 1_400.0, 0.0)
        turn = int(echo[0] * take.step_s * RATE)
        out = np.zeros((2, len(voice) + 4 * turn + RATE // 20))
        out[0, : len(voice)] = 0.94 * voice
        other = read_at(voice, np.arange(int(len(voice) / 1.003_5)) * 1.003_5, taps=16)
        late = int(double_ms * 0.001 * RATE)
        out[1, late : late + len(other)] = 0.82 * other
        for jump, share in enumerate((1.0, 0.52, 0.25, 0.12), 1):
            out[jump % 2, jump * turn : jump * turn + len(far)] += share * echo[1] * far
        return Wet(level(out), echo=0.0, room=room)

    return treat


STYLES: dict[str, Callable[[Take], Wet]] = {
    "megafone": pad_style(260.0, 4_800.0, (1_900.0, 4.5), 2.15, 14.0, (3, 0.25)),
    "montagem": pad_style(230.0, 5_600.0, (2_100.0, 4.0), 2.05, 13.0, (2, 0.26)),
    "corte": pad_style(195.0, 7_200.0, (2_300.0, 3.0), 1.55, 9.0, (2, 0.18)),
    "coro": pad_style(240.0, 6_500.0, (2_400.0, 3.0), 1.65, 11.0, (3, 0.30)),
    "phonk": pad_style(330.0, 3_400.0, (1_650.0, 4.5), 2.35, 16.0, (3, 0.28)),
    "alma": pad_style(200.0, 4_200.0, (1_400.0, 2.5), 1.45, 18.0, (4, 0.34), 0.22),
    "neblina": pad_style(420.0, 3_000.0, (1_200.0, 0.0), 1.2, 22.0, (6, 0.5), 0.7),
    "caco": pad_style(500.0, 9_000.0, (3_000.0, 5.0), 3.6, 7.0, (1, 0.22)),
}
"""For the pads (`pads.py`). The first six repeat the voices of the first menu song."""


EFFECTS: dict[str, Callable[[Take], Wet]] = {
    "rua": street,
    "estourada": blown,
    "boneca": doll,
    "afinado": tuned,
}
"""For the lines that are sung."""
