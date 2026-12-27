"""Filters and oscillators for the song of the loading screen, with NumPy alone.

A filter here is its frequency response, applied to the whole sound at once: the
result is the one of the usual recursive filter, without a loop per sample.
"""

import wave

import numpy as np

RATE = 48_000
# Silence after a sound, for the ringing of a filter not to come back at its start, samples.
ROOM = 24_000


def seconds(length):
    """Time of each sample of a sound that lasts `length` seconds."""
    return np.arange(int(length * RATE)) / RATE


def _through(sound, response):
    """`response` takes z^-1 at each frequency and answers how it passes."""
    count = len(sound) + ROOM
    size = 1 << int(np.ceil(np.log2(count)))
    delay = np.exp(-2j * np.pi * np.arange(size // 2 + 1) / size)
    shape = response(delay)
    if sound.ndim == 2:
        shape = shape[:, None]
    return np.fft.irfft(np.fft.rfft(sound, size, axis=0) * shape, size, axis=0)[: len(sound)]


def _butterworth(order, warp):
    poles = np.exp(1j * np.pi * (2 * np.arange(order) + order + 1) / (2 * order))

    def response(delay):
        # The bilinear transform: what turns a circuit into a digital filter.
        with np.errstate(divide="ignore", invalid="ignore"):
            s = warp((1 - delay) / (1 + delay))
            out = np.ones(len(delay), complex)
            for pole in poles:
                out = out / (s - pole)
        return np.where(np.isfinite(out), out, 0.0)

    return response


def _warped(hertz):
    return np.tan(np.pi * hertz / RATE)


def low_pass(sound, hertz, order=2):
    edge = _warped(hertz)
    return _through(sound, _butterworth(order, lambda s: s / edge))


def high_pass(sound, hertz, order=2):
    edge = _warped(hertz)
    return _through(sound, _butterworth(order, lambda s: edge / s))


def band_pass(sound, low, high, order=2):
    a, b = _warped(low), _warped(high)
    return _through(sound, _butterworth(order, lambda s: (s + a * b / s) / (b - a)))


def ring(sound, hertz, sharp):
    """What a throat does to a voice: lets a narrow band through."""
    turn = 2 * np.pi * hertz / RATE
    gain = 1 / (1 + np.tan(turn / sharp / 2))
    top = 1 - gain
    return _through(
        sound,
        lambda d: top * (1 - d**2) / (1 - 2 * gain * np.cos(turn) * d + (2 * gain - 1) * d**2),
    )


def glide(values, time_s):
    """Slides from one value to the next instead of jumping."""
    keep = np.exp(-1 / (time_s * RATE))
    return _through(values - values[0], lambda d: (1 - keep) / (1 - keep * d)) + values[0]


def saw(hertz, count, phase=0.0):
    """Sawtooth without the whistle of its corners."""
    step = np.broadcast_to(hertz, (count,)) / RATE
    at = (phase + np.cumsum(step)) % 1
    out = 2 * at - 1
    after, before = at < step, at > 1 - step
    x = at[after] / step[after]
    out[after] -= x + x - x * x - 1
    x = (at[before] - 1) / step[before]
    out[before] -= x * x + x + x + 1
    return out


def pulse(hertz, count, width):
    return (saw(hertz, count, 0.13) - saw(hertz, count, 0.13 + width)) * 0.5


def spread(sound, pan):
    """One sound between the two sides: -1 left, 1 right."""
    side = (pan + 1) * np.pi / 4
    left, right = np.cos(side), np.sin(side)
    return np.stack([sound * left, sound * right], 1)


def resample(sound, rate):
    """Any rate to RATE."""
    count = len(sound)
    size = int(np.ceil((count + rate // 10) / 441)) * 441
    out = size * RATE // rate
    bands = np.fft.rfft(sound, size)
    full = np.zeros(out // 2 + 1, complex)
    full[: len(bands)] = bands
    return np.fft.irfft(full, out)[: int(np.ceil(count * RATE / rate))] * (out / size)


def limit(sound, ceiling, ahead_s=0.004):
    """Turns the loud moments down a little before they come."""
    ahead = int(ahead_s * RATE)
    peaks = np.pad(np.abs(sound).max(1), ahead, mode="edge")
    windows = np.lib.stride_tricks.sliding_window_view(peaks, 2 * ahead + 1)
    top = np.concatenate([part.max(1) for part in np.array_split(windows, 64)])
    gain = np.minimum(1, ceiling / np.maximum(top, 1e-6))
    total = np.cumsum(np.pad(gain, (ahead // 2 + 1, (ahead - 1) // 2), mode="edge"))
    return sound * ((total[ahead:] - total[:-ahead]) / ahead)[:, None]


def read(path):
    with wave.open(str(path)) as file:
        data = np.frombuffer(file.readframes(file.getnframes()), "<i2")
        return data.reshape(-1, file.getnchannels()) / 32768, file.getframerate()


def save(path, sound):
    with wave.open(str(path), "wb") as file:
        file.setnchannels(sound.shape[1])
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes((np.clip(sound, -1, 1) * 32767).astype("<i2").tobytes())
