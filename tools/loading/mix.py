"""The sound of the loading film: its song, with the engines of each shot under it."""

import numpy as np
from song import BEAT_S, BPM, KICKS, SAMPLES, ducking, song

from dsp import RATE, band_pass, high_pass, limit, read, resample

ENGINES = 1.2
SONG = 0.76
SOUND_MPS = 343.0
# Each shot of reel.gd: beat, beats, side (-1 left, 1 right) and gain. "past" comes from
# far away, goes by the camera and leaves; "along" crosses from left to right.
SHOTS = [
    (0, 2, -0.1, 1),
    (2, 1, 0, 1),
    (3, 1, 0, 0.9),
    (4, 1.5, -0.15, 1),
    (5.5, 2.5, "past", 1.25),
    (8, 2, 0, 1),
    (10, 1, 0, 1.05),
    (11, 1, 0, 1.05),
    (12, 2, 0, 1.05),
    (14, 2, "along", 1),
    (16, 1, 0, 0.85),
    (17, 1, 0.2, 0.9),
    (18, 2, 0, 1.05),
    (20, 1, 0, 1),
    (21, 1, 0, 1.1),
    (22, 2, "along", 1),
    (24, 2, 0, 0.25),
    (26, 2, 0, 1),
    (28, 2, 0, 1),
    (30, 2, 0, 1.05),
]
assert BPM == 100.0, "the film is cut at 100 BPM"


def _level(sound):
    return sound / np.sqrt((sound**2).mean() + 1e-9) * 0.12


def _past(engine, count):
    """A car that comes, passes and goes, with the pitch that falls as it does."""
    speed = 13 + 20 * np.linspace(0, 1, count)
    ahead = 33 - np.cumsum(speed) / RATE
    far = np.sqrt(ahead**2 + 3.2**2)
    heard = np.cumsum(SOUND_MPS / (SOUND_MPS - speed * ahead / far))
    heard *= (count - 2) / heard[-1]
    out = np.interp(heard, np.arange(len(engine)), engine)
    out = out / np.sqrt((engine[:count] ** 2).mean()) * 0.12
    out *= np.minimum(1.5, 6.0 / far) ** 0.8
    wind = band_pass(np.random.default_rng(7).standard_normal(count), 300, 2600)
    out += wind * np.minimum(1, 3.4 / far) ** 2 * 0.5 * 0.35
    return out, np.clip(0.8 - 1.6 / (1 + np.exp(ahead * 0.6)), -0.8, 0.8)


def _engines(folder):
    out = np.zeros((SAMPLES, 2))
    for beat, beats, side, gain in SHOTS:
        sound, rate = read(folder / f"shot-{beat:.2f}.wav")
        count = int(beats * BEAT_S * RATE)
        sound = resample(sound[:, 0], rate)
        sound = np.pad(sound, (0, max(0, count + 1200 - len(sound))))
        if side == "past":
            sound, pan = _past(sound, count)
        else:
            sound = _level(sound[:count])
            pan = np.linspace(-0.45, 0.45, count) if side == "along" else np.full(count, side)
        edge = int(0.012 * RATE)
        sound[:edge] *= np.linspace(0, 1, edge)
        sound[-edge:] *= np.linspace(1, 0, edge)
        # Some width, so that it sits beside the lead of the song.
        late = 0.25 * np.roll(sound, int(0.009 * RATE))
        turn = (pan + 1) * np.pi / 4
        both = np.stack([sound * np.cos(turn) + late, sound * np.sin(turn) - late], 1)
        start = int(beat * BEAT_S * RATE)
        out[start : start + count] += both * gain * 1.3
    return high_pass(out, 75)


def mix(folder):
    """`folder` holds what `cargo run --example reel` left there."""
    hits = [bar * 4 + hit for bar in range(8) for hit in (*KICKS, 1, 3)]
    engines = _engines(folder) * ducking(0.4, 0.18, 0.06, hits)[:, None]
    return limit(song() * SONG + engines * ENGINES, 0.84)
