"""The song of the loading screen: eight bars at 100 BPM and the closing hit.

Original, and made here from nothing: heavy bass, claps, a crowd that answers and a
lead of its own. No recording of anybody goes in. The same seed gives the same song.
"""

import numpy as np

from dsp import RATE, band_pass, glide, high_pass, limit, low_pass, pulse, ring, saw, seconds, spread

SEED = 525
BPM = 100.0
BEAT_S = 60 / BPM
BARS = 8
BEATS = BARS * 4
# Beats after the last bar, for the closing hit to die out.
TAIL = 4
SAMPLES = int((BEATS + TAIL) * BEAT_S * RATE)

# Where the kick falls in a bar: kick_at, in reel.gd, moves the picture with it.
KICKS = [0, 0.75, 1.5, 2.5, 3.25]
# D minor, with a flat second for the threat: (beat, MIDI note, beats).
D = 38
BASS = [
    [(0, D, 0.7), (0.75, D, 0.65), (1.5, D + 3, 0.9), (2.5, D, 0.7), (3.25, D - 2, 0.7)],
    [(0, D, 0.7), (0.75, D, 0.65), (1.5, D + 1, 0.9), (2.5, D, 0.7), (3.25, D + 5, 0.7)],
]
RIFF = [
    [(0, 62, 0.22), (0.25, 62, 0.22), (0.5, 69, 0.24), (1.0, 68, 0.24), (1.5, 65, 0.45)]
    + [(2.25, 62, 0.22), (2.5, 65, 0.24), (3.0, 63, 0.6)],
    [(0, 62, 0.22), (0.25, 62, 0.22), (0.5, 69, 0.24), (1.0, 72, 0.24), (1.5, 70, 0.45)]
    + [(2.25, 69, 0.22), (2.5, 65, 0.24), (3.0, 62, 0.24), (3.25, 60, 0.22), (3.5, 62, 0.4)],
]
# In the tunnel it runs in sixteenths.
RUN = [
    [62, 74, 62, 69, 62, 65, 62, 68, 62, 74, 62, 69, 63, 65, 68, 69],
    [62, 74, 65, 72, 63, 75, 68, 74, 62, 74, 65, 72, 69, 70, 72, 74],
]
HOME = [50, 57, 62, 65]
THREAT = [51, 58, 63, 67]
# Of each vowel, the bands that the mouth lets through: (Hz, width).
VOWELS = {
    "e": [(560, 90), (1850, 130), (2550, 170), (3500, 250)],
    "i": [(320, 60), (2250, 130), (3000, 180), (3700, 250)],
    "o": [(480, 80), (900, 100), (2450, 170), (3300, 250)],
    "a": [(780, 100), (1250, 120), (2550, 170), (3500, 250)],
}

chance = np.random.default_rng(SEED)


class Track:
    def __init__(self):
        self.sound = np.zeros((SAMPLES, 2))

    def put(self, sound, beat, gain=1.0, pan=0.0):
        start = int(round(beat * BEAT_S * RATE))
        if sound.ndim == 1:
            sound = spread(sound, pan)
        count = min(len(sound), SAMPLES - start)
        if count > 0:
            self.sound[start : start + count] += sound[:count] * gain


def pitch(note):
    return 440 * 2 ** ((note - 69) / 12)


def sine(hertz):
    return np.sin(2 * np.pi * np.cumsum(hertz) / RATE)


def envelope(count, attack, decay, floor=0.0, release=0.02):
    t = np.arange(count) / RATE
    fall = floor + (1 - floor) * np.exp(-(t - attack) / decay)
    out = np.where(t < attack, t / attack, fall)
    last = int(release * RATE)
    out[-last:] *= np.linspace(1, 0, last)
    return out


# --- Drums


def kick():
    t = seconds(0.42)
    body = sine(46 + 150 * np.exp(-t / 0.022) + 40 * np.exp(-t / 0.09))
    body *= envelope(len(t), 0.001, 0.17)
    click = high_pass(chance.standard_normal(len(t)), 2500) * np.exp(-t / 0.004) * 0.35
    return np.tanh((body + click) * 2.1) * 0.85


def clap():
    t = seconds(0.5)
    noise = chance.standard_normal(len(t))
    hands = np.zeros(len(t))
    for late, gain in ((0, 0.7), (0.011, 0.8), (0.021, 0.7), (0.032, 1.0)):
        start = int(late * RATE)
        fall = np.exp(-t[: len(t) - start] / (0.008 if late < 0.03 else 0.085))
        hands[start:] += noise[start:] * fall * gain
    out = band_pass(hands, 750, 5200)
    out += 0.35 * band_pass(noise * np.exp(-t / 0.05), 180, 320)
    return np.stack([out, np.roll(out, int(0.0035 * RATE))], 1) * 1.25


def snare():
    t = seconds(0.28)
    noise = chance.standard_normal(len(t))
    skin = sine(190 + 70 * np.exp(-t / 0.012)) * np.exp(-t / 0.06) * 0.8
    wires = high_pass(noise, 1600) * np.exp(-t / 0.075) * 0.55
    return np.tanh((skin + wires) * 1.8) * 0.7


def hat(opened=False):
    t = seconds(0.26 if opened else 0.06)
    metal = sum(
        np.sign(np.sin(2 * np.pi * f * t + f)) for f in (3170, 4210, 5337, 6113, 7431, 8219)
    )
    mixed = metal / 6 * 0.6 + chance.standard_normal(len(t)) * 0.6
    return high_pass(mixed, 7200, 4) * np.exp(-t / (0.09 if opened else 0.014))


def crash():
    t = seconds(2.2)
    air = high_pass(chance.standard_normal((len(t), 2)), 3800)
    metal = sum(np.sin(2 * np.pi * f * t) for f in (3421, 4597, 5813, 7219, 8861)) / 5
    return (air * 0.6 + metal[:, None] * 0.5) * np.exp(-t / 0.55)[:, None] * 0.6


def tom(hertz):
    t = seconds(0.22)
    skin = sine(hertz * (1 + 0.9 * np.exp(-t / 0.02))) * np.exp(-t / 0.075)
    return np.tanh(skin * 2) * 0.7


# --- Notes


def bass(note, length, slide=None, drive=2.6):
    count = int(length * RATE)
    t = np.arange(count) / RATE
    hertz = np.full(count, pitch(note))
    if slide is not None:
        share = np.clip((t - length * 0.45) / (length * 0.25), 0, 1)
        hertz = pitch(note) * (pitch(slide) / pitch(note)) ** share
    hertz = hertz * (1 + 1.1 * np.exp(-t / 0.018))
    out = sine(hertz) * envelope(count, 0.002, length * 0.9, 0.12, 0.03)
    out = np.tanh(out * drive) / np.tanh(drive)
    # The octave above, for a phone to have something to play.
    out += 0.12 * sine(hertz * 2) * envelope(count, 0.002, length * 0.4)
    return low_pass(out, 2600)


def lead(notes, cut):
    """`notes` holds (beat, MIDI note, beats); each one glides into the next."""
    count = int((max(at + length for at, _, length in notes) + 0.3) * BEAT_S * RATE)
    hertz, loud = np.full(count, pitch(notes[0][1])), np.zeros(count)
    for at, note, length in notes:
        start, end = int(at * BEAT_S * RATE), int((at + length) * BEAT_S * RATE)
        hertz[start:] = pitch(note)
        t = np.arange(end - start) / RATE
        loud[start:end] = np.minimum(t / 0.004, 1) * np.exp(-t / 0.32)
        loud[end - 240 : end] *= np.linspace(1, 0, 240)
    hertz = 2 ** glide(np.log2(hertz), 0.012)
    hertz *= 1 + 0.004 * np.sin(2 * np.pi * 5.8 * np.arange(count) / RATE)
    left = pulse(hertz * 1.004, count, 0.38) + 0.6 * saw(hertz * 0.5, count, 0.3)
    right = pulse(hertz * 0.996, count, 0.42) + 0.6 * saw(hertz * 0.502, count, 0.7)
    both = np.stack([left, right], 1) * loud[:, None]
    return np.tanh(low_pass(both, cut) * 1.3) * 0.5


def stab(notes, length=0.34):
    t = seconds(length)
    out = np.zeros((len(t), 2))
    bend = 1 - 0.03 * np.exp(-t / 0.02)
    for note in notes:
        for detune, pan in ((-0.13, -0.7), (0.0, 0), (0.12, 0.7)):
            one = saw(pitch(note + detune) * bend, len(t), chance.random())
            out += np.stack([one * (1 - pan) / 2, one * (1 + pan) / 2], 1)
    loud = envelope(len(t), 0.004, 0.16, 0.05)[:, None]
    return np.tanh(low_pass(out, 5200) * loud * 0.42) * 0.8


# --- The crowd and the rest


def shout(vowels, length, hertz, people=14):
    """Many throats at once, none of them quite together. No words, only vowels."""
    t = seconds(length)
    count = len(t)
    out = np.zeros((count, 2))
    along = np.clip(t / length * len(vowels) * 1.15, 0, len(vowels) - 1e-3)
    fade = np.exp(-(t - length * 0.6) / (length * 0.16))
    loud = np.minimum(t / 0.012, 1) * np.where(t < length * 0.6, 1, fade)
    for _ in range(people):
        late = int(chance.uniform(0, 0.028) * RATE)
        own = hertz * 2 ** (chance.normal(0, 2.2) / 12)
        rise = 1.12 - 0.12 + 0.12 * np.exp(-(((t - 0.09) / 0.09) ** 2))
        rise -= 0.16 * np.clip(t / length, 0, 1)
        shaky = np.cumsum(chance.standard_normal(count)) / np.sqrt(np.arange(1, count + 1))
        tone = own * rise * (1 + 0.012 * shaky)
        voice = saw(tone, count, chance.random()) + 0.18 * chance.standard_normal(count)
        head = 2 ** (chance.normal(0, 1.1) / 12)
        said = np.zeros(count)
        for i, vowel in enumerate(vowels):
            weight = np.clip(1 - np.abs(along - i - 0.35), 0, 1)
            for (band, width), gain in zip(VOWELS[vowel], (1, 0.75, 0.4, 0.25)):
                at = min(band * head, 9000)
                said += ring(voice, at, at / width / 1.4) * gain * weight
        said = np.roll(said * loud, late)
        said[:late] = 0
        out += spread(said, chance.uniform(-0.9, 0.9))
    out = high_pass(out, 220)
    return np.tanh(out / np.abs(out).max() * 2.2) * 0.6


def riser(beats):
    count = int(beats * BEAT_S * RATE)
    noise = chance.standard_normal((count, 2))
    out = np.zeros_like(noise)
    steps = 16
    for i in range(steps):
        start, end = i * count // steps, (i + 1) * count // steps
        low = 500 * 2 ** (i / steps * 4.2)
        # A little of what came before, for the filter to be ringing already.
        piece = band_pass(noise[max(0, start - 2000) : end], low, min(low * 2.2, 20000))
        out[start:end] = piece[-(end - start) :]
    return out * ((np.arange(count) / count) ** 2)[:, None] * 0.5


def room(sound, length, gain):
    t = seconds(length)
    echo = chance.standard_normal((len(t), 2)) * np.exp(-t / (length / 5))[:, None]
    echo = band_pass(echo, 350, 7000)
    echo /= np.sqrt((echo**2).sum(0))
    size = 1 << int(np.ceil(np.log2(len(sound) + len(echo))))
    both = np.fft.rfft(sound, size, axis=0) * np.fft.rfft(echo, size, axis=0)
    return np.fft.irfft(both, size, axis=0)[: len(sound)] * gain


def ducking(depth, length, recovery, hits):
    """What makes way for the drums: 1 far from the hits, given in beats."""
    out = np.ones(SAMPLES)
    for beat in hits:
        start = int(beat * BEAT_S * RATE)
        count = min(int(length * RATE), SAMPLES - start)
        if count > 0:
            dip = 1 - depth * np.exp(-np.arange(count) / RATE / recovery)
            out[start : start + count] = np.minimum(out[start : start + count], dip)
    return out


def song():
    global chance
    chance = np.random.default_rng(SEED)
    drums, low, tune, crowd, extra = Track(), Track(), Track(), Track(), Track()
    boom, hands, snap, tick, open_tick, splash = (
        kick(), clap(), snare(), hat(), hat(True), crash(),
    )
    for bar in range(BARS):
        at = bar * 4
        # Four takes of two bars, like the film. The second bar of each one answers.
        take, second = bar // 2, bar % 2
        busy, tunnel = take % 2 == 1, take == 2
        for hit in KICKS:
            drums.put(boom, at + hit)
        if busy:
            drums.put(boom, at + 3.75, 0.75)
        for hit in (1, 3):
            drums.put(hands, at + hit, 0.95)
            drums.put(snap, at + hit, 0.6)
        for i in range(16):
            gain = (0.5, 0.22, 0.36, 0.26)[i % 4] * (1.0 if take else 0.85)
            drums.put(tick, at + i / 4 + 0.02 * (i % 2), gain, 0.25)
        drums.put(open_tick, at + 0.5, 0.34, 0.2)
        drums.put(open_tick, at + 2.5, 0.3, 0.2)
        if second:
            for i in range(6):
                drums.put(tick, at + 3 + i / 6, 0.28 + 0.05 * i, -0.3 + 0.1 * i)
            for i, hertz in enumerate((150, 150, 120, 95)):
                drums.put(tom(hertz), at + 3.5 + i / 8, 0.75, -0.4 + 0.27 * i)
        if busy:
            for hit, hertz in ((0.375, 210), (1.25, 170), (1.875, 210), (2.25, 250), (2.875, 170)):
                drums.put(tom(hertz), at + hit, 0.38, 0.45 if hertz > 200 else -0.45)
        for hit, note, length in BASS[second]:
            slide = note - 5 if second and hit == 3.25 else None
            low.put(bass(note, length * BEAT_S * 1.02, slide), at + hit, 0.92)
        if tunnel:
            run = [(i / 4, note, 0.2) for i, note in enumerate(RUN[second])]
            tune.put(lead(run, 2600 + 1500 * second), at, 0.5)
        else:
            tune.put(lead(RIFF[second], 3600), at, 0.55)
        if busy:
            high = [(hit, note + 12, length) for hit, note, length in RIFF[second]]
            tune.put(lead(high, 6000), at, 0.2)
        for hit in (0, 1.5, 2.5) if tunnel else (0, 1.5):
            tune.put(stab(THREAT if second and hit == 1.5 else HOME), at + hit, 0.5)
        crowd.put(shout("ei", 0.34, 168), at + 1, 0.62)
        crowd.put(shout("ei", 0.34, 168), at + 3, 0.62)
        if busy:
            crowd.put(shout("ei", 0.24, 190), at + 3.5, 0.5)
        if second:
            extra.put(riser(1.5), at + 2.5, 0.55)
        else:
            extra.put(splash, at, 0.55 if bar else 0.7)
    drums.put(boom, BEATS, 1.1)
    drums.put(hands, BEATS, 0.9)
    extra.put(splash, BEATS, 0.9)
    tune.put(stab([*HOME, 69], 0.7), BEATS, 0.9)
    low.put(bass(D, BEAT_S * 3.4, D - 7, 3.2), BEATS)
    crowd.put(shout("oa", 0.8, 150, 20), BEATS, 0.6)
    return _mix(drums.sound, low.sound, tune.sound, crowd.sound, extra.sound)


def _mix(drums, low, tune, crowd, extra):
    hits = [bar * 4 + hit for bar in range(BARS) for hit in KICKS] + [BEATS]
    duck = ducking(0.6, 0.2, 0.055, hits)[:, None]
    tune = high_pass(tune, 170)
    tune = tune + room(tune, 1.0, 0.16)
    crowd = crowd + room(crowd, 1.2, 0.3)
    drums = drums + room(high_pass(drums, 170), 0.6, 0.07)
    out = drums * 0.8 + low * duck * 0.3 + tune * (0.45 + 0.55 * duck) * 1.6
    out = high_pass(out + crowd * 1.35 + extra * 0.6, 28)
    out = out / np.percentile(np.abs(out), 99.93)
    return limit(np.tanh(out) / np.tanh(1.0), 0.84)
