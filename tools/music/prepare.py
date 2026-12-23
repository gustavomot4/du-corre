"""Prepares the songs of the owner for the game.

Reads `game/data/music/songs.toml` and the original files from a folder, and
leaves in `generated/music`, outside Git, one ogg per song and `songs.json`, the
list the game reads. Each song loses the silence at its ends and gets the same
loudness. The ones that loop are cut where the bars after the seam sound like the
bars before it.

    python tools/music/prepare.py "C:/pasta/com/as/musicas"
    python tools/music/prepare.py <folder> chase race     # only these
"""

import argparse
import json
import math
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unicodedata
import wave
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SHEET = ROOT / "game/data/music/songs.toml"
OUT = ROOT / "generated/music"
VENV = OUT / ".venv"
NEEDS = Path(__file__).with_name("requirements.txt")

RATE = 48_000
MOODS = {"intro", "menu", "garage", "night", "day", "race", "chase", "story", "defeat"}
# Integrated loudness of every song, LUFS, and the room left above the peaks, dB.
LOUDNESS = -14.0
CEILING_DB = -1.0
# Quieter than this at the ends is silence, dB.
SILENCE_DB = -50.0
# One frame of the analysis, samples (10 ms).
HOP = 480
WINDOW = 2048
BEATS = 4
# A loop is at least this share of the song, and a whole number of these bars.
LONGEST_SHARE = 0.5
PHRASE_BARS = 4
# Heard on both sides of the seam to choose it, and blended over it, in beats.
SEEN_BEATS = 8
BLEND_BEATS = 1.0


def own_python() -> None:
    """Runs again inside a small environment of its own, made the first time."""
    try:
        import numpy  # noqa: F401
        import pedalboard  # noqa: F401
    except ImportError:
        python = VENV / ("Scripts/python.exe" if sys.platform == "win32" else "bin/python")
        if Path(sys.prefix) == VENV:
            raise
        if not python.exists():
            subprocess.run([sys.executable, "-m", "venv", VENV], check=True)
            subprocess.run([python, "-m", "pip", "install", "-q", "-r", NEEDS], check=True)
        sys.exit(subprocess.run([python, "-X", "utf8", *sys.argv]).returncode)


def decode(source: Path, target: Path) -> None:
    """Any song to a 48 kHz stereo wav, with what the system has."""
    if ffmpeg := shutil.which("ffmpeg"):
        order = [ffmpeg, "-v", "error", "-y", "-i", source, "-ac", "2", "-ar", str(RATE), target]
    elif sys.platform == "win32":
        script = Path(__file__).with_name("decode.ps1")
        order = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script]
        order += ["-from", source, "-to", target]
    elif afconvert := shutil.which("afconvert"):
        order = [afconvert, "-f", "WAVE", "-d", f"LEI16@{RATE}", "-c", "2", source, target]
    else:
        raise SystemExit("no decoder: install ffmpeg")
    subprocess.run(order, check=True)


def read(path: Path):
    import numpy as np

    with wave.open(str(path)) as f:
        assert f.getframerate() == RATE and f.getnchannels() == 2 and f.getsampwidth() == 2
        data = np.frombuffer(f.readframes(f.getnframes()), "<i2")
    return data.reshape(-1, 2).astype(np.float32) / 32768.0


def spectrum(mono):
    """Loudness of 40 bands every 10 ms, as the ear hears it, in logarithm."""
    import numpy as np

    count = len(mono) // HOP
    padded = np.concatenate([np.zeros(WINDOW // 2), mono, np.zeros(WINDOW)]).astype(np.float32)
    frames = np.lib.stride_tricks.sliding_window_view(padded, WINDOW)
    shape = np.hanning(WINDOW).astype(np.float32)
    edges = np.geomspace(35.0, 14_000.0, 41) * WINDOW / RATE
    out = np.zeros((count, 40), np.float32)
    for start in range(0, count, 1000):
        k = np.arange(start, min(count, start + 1000))
        power = np.abs(np.fft.rfft(frames[k * HOP] * shape, axis=1)) ** 2
        total = np.cumsum(power, axis=1)
        low, high = edges[:-1].astype(int), np.maximum(edges[1:].astype(int), edges[:-1].astype(int) + 1)
        out[k] = np.log10(total[:, high] - total[:, low] + 1e-3)
    return out


def loudness(audio) -> float:
    """Integrated loudness of ITU-R BS.1770, LUFS."""
    import numpy as np

    size = len(audio)
    f = np.fft.rfftfreq(size, 1.0 / RATE)
    z = np.exp(-2j * math.pi * f / RATE)
    shelf = (1.53512485958697 - 2.69169618940638 * z + 1.19839281085285 * z**2) / (
        1.0 - 1.69065929318241 * z + 0.73248077421585 * z**2
    )
    low_cut = (1.0 - 2.0 * z + z**2) / (1.0 - 1.99004745483398 * z + 0.99007225036621 * z**2)
    heard = np.fft.irfft(np.fft.rfft(audio, axis=0) * (shelf * low_cut)[:, None], size, axis=0)
    step, block = RATE // 10, RATE * 4 // 10
    total = np.concatenate([[0.0], np.cumsum((heard**2).sum(1))])
    starts = np.arange(0, size - block, step)
    power = (total[starts + block] - total[starts]) / block
    level = -0.691 + 10.0 * np.log10(power + 1e-12)
    loud = power[level > -70.0]
    gate = -0.691 + 10.0 * math.log10(loud.mean()) - 10.0
    return -0.691 + 10.0 * math.log10(power[level > gate].mean())


def ends(audio) -> tuple[int, int]:
    """First and last sample worth keeping."""
    import numpy as np

    count = len(audio) // HOP
    level = np.sqrt((audio[: count * HOP].reshape(count, -1) ** 2).mean(1))
    loud = np.nonzero(level > 10 ** (SILENCE_DB / 20.0))[0]
    return max(0, loud[0] - 1) * HOP, min(len(audio), (loud[-1] + 2) * HOP)


def beat_grid(bands, bpm: float) -> float:
    """Second of the first beat, the one whose grid falls on most attacks."""
    import numpy as np

    rise = np.maximum(0.0, np.diff(bands, axis=0)).mean(1)
    beat = 60.0 / bpm * RATE / HOP
    k = np.arange(int(len(rise) / beat) - 1)
    shifts = np.arange(0.0, beat, 0.5)
    t = np.arange(len(rise))
    hits = [np.interp(s + k * beat, t, rise).sum() for s in shifts]
    return float(shifts[int(np.argmax(hits))]) * HOP / RATE


def takes_off(bands, bpm: float, first: float) -> float:
    """The bar, in the first half, where the sound grows the most and stays."""
    import numpy as np

    bar = 60.0 / bpm * BEATS
    level = 10.0 ** bands
    power = np.concatenate([[0.0], np.cumsum(level.sum(1))])
    at = lambda s: int(np.clip(s * RATE / HOP, 0, len(power) - 1))
    mean = lambda a, b: (power[at(b)] - power[at(a)]) / max(1, at(b) - at(a))
    length = len(bands) * HOP / RATE
    best, second = 0.0, first
    s = first + 2 * bar
    while s < length * 0.45:
        before, after = mean(s - 2 * bar, s), mean(s, s + 4 * bar)
        # A step up counts for more where the song ends up loud.
        gain = math.log10(after / before) * after
        if gain > best:
            best, second = gain, s
        s += bar / BEATS
    return second


def seam(audio, bands, bpm: float, first: float, floor: float) -> tuple[int, int, float]:
    """Samples where a loop starts and ends, and how alike both are, 0 to 1."""
    import numpy as np

    beat = 60.0 / bpm * RATE / HOP
    phrase = beat * BEATS * PHRASE_BARS
    half = int(beat * SEEN_BEATS)
    shape = bands - bands.mean(0)
    offset = first * RATE / HOP
    count = len(bands)
    look = lambda at: shape[int(at) - half : int(at) + half]
    best = (-1.0, 0.0, 0.0)
    k = math.ceil((max(floor * RATE / HOP, half) - offset) / (beat * BEATS))
    while (start := offset + k * beat * BEATS) < count * (1.0 - LONGEST_SHARE):
        a = look(start)
        n = math.ceil(count * LONGEST_SHARE / phrase)
        while (end := start + n * phrase) < count - half:
            b = look(end)
            alike = float((a * b).sum() / math.sqrt((a * a).sum() * (b * b).sum()))
            score = alike + 0.06 * (end - start) / count
            if score > best[0]:
                best = (score, start, end)
            n += 1
        k += 1
    if best[0] < 0.0:
        raise SystemExit("no place to loop")
    start, end = (int(round(v * HOP)) for v in best[1:])
    # To the sample: slide the end until both waves lie on each other.
    reach, size = RATE // 25, RATE // 2
    mono = audio.mean(1)
    a, b = mono[start - size : start + size], mono[end - size - reach : end + size + reach]
    n = len(b) + len(a)
    cross = np.fft.irfft(np.fft.rfft(b, n) * np.conj(np.fft.rfft(a, n)), n)[: 2 * reach + 1]
    end += int(np.argmax(cross)) - reach
    a, b = look(start / HOP), look(end / HOP)
    return start, end, float((a * b).sum() / math.sqrt((a * a).sum() * (b * b).sum()))


def blend(audio, start: int, end: int, size: int):
    """The song up to `end`, whose last moments become the ones before `start`."""
    import numpy as np

    out = audio[:end].copy()
    turn = np.linspace(0.0, math.pi / 2.0, size)[:, None]
    out[end - size :] = audio[end - size : end] * np.cos(turn) ** 2 + audio[start - size : start] * np.sin(turn) ** 2
    return out.astype(np.float32)


def prepare(song: dict, folder: Path, work: Path) -> tuple[dict, str]:
    from pedalboard.io import AudioFile

    source = find(folder, song["file"])
    wav = work / f"{song['id']}.wav"
    decode(source, wav)
    audio = read(wav)
    wav.unlink()
    a, b = ends(audio)
    audio = audio[a:b]
    bands = spectrum(audio.mean(1))
    first = beat_grid(bands, song["bpm"])
    drop = song.get("drop", takes_off(bands, song["bpm"], first))
    about = f"{song['id']:18} drop {drop:6.2f} s"
    entry = {k: song[k] for k in ("id", "title", "moods")}
    entry["radio"] = song.get("radio", False)
    entry["loop"] = song.get("loop", False)
    entry["loop_start"] = 0.0
    if entry["loop"]:
        start, end, alike = seam(audio, bands, song["bpm"], first, drop)
        audio = blend(audio, start, end, int(BLEND_BEATS * 60.0 / song["bpm"] * RATE))
        entry["loop_start"] = round(start / RATE, 5)
        about += f"   loop {start / RATE:6.2f} to {end / RATE:6.2f} s, alike {alike:.2f}"
    level = loudness(audio)
    gain = 10.0 ** ((LOUDNESS - level) / 20.0)
    gain = min(gain, 10.0 ** (CEILING_DB / 20.0) / float(abs(audio).max()))
    with AudioFile(str(OUT / f"{song['id']}.ogg"), "w", RATE, 2, quality="192 kbps") as f:
        f.write((audio * gain).T)
    entry["drop"] = round(drop, 3)
    entry["length"] = round(len(audio) / RATE, 3)
    return entry, f"{about}   {level:6.1f} LUFS {20.0 * math.log10(gain):+5.1f} dB   {entry['length']:6.1f} s"


def find(folder: Path, name: str) -> Path:
    # Accents may be written in two ways, by one system or the other.
    plain = unicodedata.normalize("NFC", name).lower()
    for path in folder.iterdir():
        if unicodedata.normalize("NFC", path.name).lower() == plain:
            return path
    raise SystemExit(f"missing in {folder}: {name}")


def check(songs: list[dict]) -> None:
    ids = [s["id"] for s in songs]
    assert len(set(ids)) == len(ids), "two songs with the same id"
    heard = set()
    for song in songs:
        assert set(song["moods"]) <= MOODS, f"{song['id']}: unknown moment"
        heard |= set(song["moods"])
    assert heard == MOODS, f"nothing plays in: {MOODS - heard}"


def main() -> None:
    args = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    args.add_argument("folder", type=Path, help="where the original songs are")
    args.add_argument("ids", nargs="*", help="only these songs")
    args = args.parse_args()
    songs = tomllib.loads(SHEET.read_text(encoding="utf8"))["song"]
    check(songs)
    own_python()
    OUT.mkdir(parents=True, exist_ok=True)
    listing = OUT / "songs.json"
    done = {s["id"]: s for s in json.loads(listing.read_text("utf8"))} if listing.exists() else {}
    asked = [s for s in songs if not args.ids or s["id"] in args.ids]
    with tempfile.TemporaryDirectory(dir=OUT) as work, ThreadPoolExecutor(4) as pool:
        for entry, about in pool.map(lambda s: prepare(s, args.folder, Path(work)), asked):
            print(about, flush=True)
            done[entry["id"]] = entry
    ready = [done[s["id"]] for s in songs if s["id"] in done]
    listing.write_text(json.dumps(ready, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
    print(f"{len(ready)} of {len(songs)} songs ready in {OUT}")


if __name__ == "__main__":
    main()
