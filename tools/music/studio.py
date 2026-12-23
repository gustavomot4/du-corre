"""Makes the songs of the game: plays the instruments, makes the voices sing, and mixes.

    python tools/music/studio.py                 every song, to generated/music/<id>.ogg
    python tools/music/studio.py racha neon      only these
    python tools/music/studio.py --check         only reads the songs and counts the syllables
    python tools/music/studio.py --list          what there is

Sung lines are kept in generated/music/cache/lines, so a second run only sings what changed.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import subprocess
import sys
import tomllib
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "generated" / "music"
VENV = OUT / ".venv"
CACHE = OUT / "cache"
RATE = 44_100
SINGERS = 4
"""Voices at a time. Each one takes two threads."""
MIXERS = 3
LOUDNESS_DB = -13.0
CEILING = 0.88
BED_DB = -19.0
CLEAR_DB = 4.0
"""How far a voice stands above the instruments, in the band where words live."""


def enter_venv() -> None:
    """Runs again inside generated/music/.venv, created on the first time."""
    if Path(sys.prefix).resolve() == VENV.resolve():
        return
    python = VENV / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    wanted = (HERE / "requirements.txt").read_text(encoding="utf-8")
    mark = VENV / "requirements.txt"
    if not python.exists():
        subprocess.run([sys.executable, "-m", "venv", str(VENV)], check=True)
    if not mark.exists() or mark.read_text(encoding="utf-8") != wanted:
        print("Installing the studio in generated/music/.venv ...", flush=True)
        install = [str(python), "-m", "pip", "install", "--quiet", "-r", str(HERE / "requirements.txt")]
        subprocess.run(install, check=True)
        mark.write_text(wanted, encoding="utf-8")
    here = {**os.environ, "PYTHONIOENCODING": "utf-8"}
    sys.exit(subprocess.run([str(python), str(HERE / "studio.py"), *sys.argv[1:]], env=here).returncode)


def fetch_models() -> tuple[Path, Path]:
    with (HERE / "models.toml").open("rb") as file:
        models = tomllib.load(file)
    found = []
    for entry in (models["model"], models["voices"]):
        path = CACHE / "kokoro" / entry["file"]
        if not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            print(f"Fetching {entry['file']} ...", flush=True)
            ask = urllib.request.Request(entry["url"], headers={"User-Agent": "python-urllib"})
            with urllib.request.urlopen(ask, timeout=60) as reply:
                path.write_bytes(reply.read())
        with path.open("rb") as file:
            if hashlib.file_digest(file, "sha256").hexdigest() != entry["sha256"]:
                raise SystemExit(f"{path} is not the expected file. Remove it and run again.")
        found.append(path)
    return found[0], found[1]


def play_beds(ids: list[str]) -> Path:
    """The instruments, from the Rust crate that the game itself uses."""
    folder = CACHE / "beds"
    command = ["cargo", "run", "--release", "--quiet", "-p", "dc-music", "--example", "songs"]
    if target := os.environ.get("DC_MUSIC_TARGET"):
        command += ["--target-dir", target]
    subprocess.run([*command, "--", "--tape", "--out", str(folder), *ids], cwd=ROOT / "game", check=True)
    return folder


# --- Singing -------------------------------------------------------------------------------


class Booth:
    """Sings lines, and remembers the ones already sung."""

    def __init__(self, cast: dict) -> None:
        from singer import Singer

        self.cast = cast
        self.singer = Singer(*fetch_models())
        code = (HERE / "singer.py").read_bytes()
        self.stamp = hashlib.sha256(code).hexdigest()[:12]

    def reach(self, song) -> None:
        """Brings the melodies of a song to where each singer can sing them.

        A note that is a little too high makes the throat smaller, and a melody that is far too
        high goes down an octave, for every line that person sings in the song.
        """
        for who in {line.who for line in song.lines if line.sung}:
            part = self.cast[who]
            if part.get("spoken") or "voice" not in part:
                continue
            lines = [line for line in song.lines if line.who == who and line.sung]
            top = max(beat.hz for line in lines for beat in line.beats)
            speed = 2.0 ** (-part.get("throat", 0.0) / 12.0)
            extra = 12.0 * math.log2(top * speed / part["top_hz"]) + 0.5
            drop = 1
            while extra > part.get("stretch", 0):
                extra, drop = extra - 12.0, drop * 2
            for line in lines:
                line.throat = max(extra, 0.0)
                for beat in line.beats:
                    beat.hz /= drop

    def take(self, line, who: str, step_s: float):
        """One singer on one line, at 44.1 kHz."""
        import numpy as np
        from effects import Take, resample
        from singer import Beat

        part = self.cast[who]
        beats = _pad_beats(line, step_s, self.count(line)) if line.chop else line.beats
        # A throat of another size: sing higher and faster, then play the tape slower.
        speed = 2.0 ** (-(part.get("throat", 0.0) + line.throat) / 12.0)
        shifted = [
            Beat(b.start_s / speed, b.end_s / speed, b.hz and b.hz * speed, b.slide_to_hz) for b in beats
        ]
        settings = {
            "melody": 1.0 if line.sung and not part.get("spoken") else 0.0,
            "centre_hz": part.get("centre_hz", 140.0) * speed,
            "swing": part.get("swing", 1.0),
            "glide_s": 0.025 if line.sung else 0.03,
            "vibrato": 0.18,
            "top_hz": part["top_hz"],
        }
        phonemes = self.singer.phonemes(line.say, line.language)
        key = json.dumps([self.stamp, phonemes, part["voice"], settings, [vars(b) for b in shifted]])
        name = hashlib.sha256(key.encode()).hexdigest()
        kept = CACHE / "lines" / f"{name[:20]}.npz"
        if kept.exists():
            with np.load(kept) as file:
                audio, origin = file["audio"].astype(np.float64), float(file["origin"])
        else:
            audio, origin = self.singer.sing(phonemes, shifted, part["voice"], **settings)
            kept.parent.mkdir(parents=True, exist_ok=True)
            np.savez(kept, audio=audio.astype(np.float32), origin=origin)
        return Take(
            audio=resample(audio, speed * RATE / 24_000),
            origin_s=origin * speed,
            beats=beats,
            step_s=step_s,
            seed=int(name[:8], 16),
        )

    def count(self, line) -> int:
        from singer import syllables

        return len(syllables(self.singer.phonemes(line.say, line.language)))

    def sing(self, line, step_s: float):
        """The line with its effects, and the second where it starts."""
        from effects import EFFECTS, crowd

        part = self.cast[line.who]
        fx = line.fx or part["fx"]
        if members := part.get("crowd"):
            takes = [self.take(line, who, step_s) for who in members]
            wet = crowd(takes) if fx == "galera" else EFFECTS[fx](takes[0])
            return wet, takes[0].origin_s
        take = self.take(line, line.who, step_s)
        wet = EFFECTS[fx](take)
        if line.chop:
            wet.audio, take.origin_s = _chop(wet.audio, take, line.beats)
        return wet, take.origin_s


def _pad_beats(line, step_s: float, count: int) -> list:
    """The even beats of a word that will be cut into pads."""
    from singer import Beat

    each = min(0.19, 1.5 * step_s)
    return [Beat(n * each, (n + 1) * each) for n in range(count)]


def _chop(audio, take, hits):
    """Starts the word again on every hit, cut by the next one."""
    import numpy as np

    first = int(max(0.0, -take.origin_s) * RATE)
    # The hit is the vowel, so the consonant comes a little before.
    lead = min(first, int(0.07 * RATE))
    word = audio[:, first - lead :]
    origin = hits[0].start_s - lead / RATE
    end = hits[-1].start_s + word.shape[1] / RATE
    out = np.zeros((2, int((end - origin) * RATE) + 2))
    fade = int(0.006 * RATE)
    for hit, after in zip(hits, [*hits[1:], None]):
        at = int((hit.start_s - lead / RATE - origin) * RATE)
        size = word.shape[1]
        if after is not None:
            size = min(size, int((after.start_s - hit.start_s) * RATE) - fade)
        piece = word[:, :size].copy()
        piece[:, -fade:] *= np.linspace(1.0, 0.0, fade)
        out[:, at : at + size] += piece[:, : out.shape[1] - at]
    return out, origin


# --- Mixing --------------------------------------------------------------------------------


def read_tape(path: Path):
    """A 32-bit float WAV as written by the `songs` example."""
    import numpy as np

    data = path.read_bytes()
    return np.frombuffer(data[44:], "<f4").reshape(-1, 2).T.astype(np.float64)


def band(audio, low_hz: float, high_hz: float):
    from effects import run
    from pedalboard import HighpassFilter, LowpassFilter

    cuts = [HighpassFilter(low_hz), HighpassFilter(low_hz), LowpassFilter(high_hz), LowpassFilter(high_hz)]
    return run(cuts, audio)


def loudness_db(audio) -> float:
    """Level as the ear weighs it (ITU-R BS.1770 weighting and gate), dB."""
    import numpy as np
    from effects import run
    from pedalboard import HighpassFilter, HighShelfFilter

    heard = run([HighpassFilter(38.0), HighShelfFilter(1_680.0, 4.0)], audio)
    size = int(0.4 * RATE)
    blocks = heard[:, : heard.shape[1] // size * size].reshape(2, -1, size)
    power = (blocks**2).mean(2).sum(0)
    power = power[power > 10 ** (-69.3 / 10)]
    power = power[power > 0.1 * power.mean()]
    return -0.691 + 10 * np.log10(power.mean())


def envelope(mono, attack_s: float, release_s: float, block: int = 256):
    """How loud the sound is along the time, one value for each block."""
    import numpy as np

    padded = np.pad(mono, (0, -len(mono) % block)).reshape(-1, block)
    peaks = np.sqrt((padded**2).mean(1))
    out, now = np.zeros(len(peaks)), 0.0
    up, down = (np.exp(-block / RATE / s) for s in (attack_s, release_s))
    for at, peak in enumerate(peaks):
        keep = up if peak > now else down
        now = keep * now + (1 - keep) * peak
        out[at] = now
    return out


def stretch(values, block: int, size: int):
    import numpy as np

    return np.interp(np.arange(size), np.arange(len(values)) * block + block / 2, values)


def mix(song, bed, sung: list) -> tuple:
    """Lays the voices on the bed. Returns the song, the voices and how clear each line is, dB."""
    import numpy as np
    from effects import run
    from pedalboard import Delay, HighpassFilter, LowpassFilter, Reverb

    # The level of the voices when they come out of the effects.
    bed = bed * 10 ** ((BED_DB - loudness_db(bed)) / 20)
    size = bed.shape[1]
    voices, echo, room = (np.zeros((2, size)) for _ in range(3))
    words_bed = band(bed, 400.0, 4_000.0)
    clear = []
    for line, wet, origin_s, level_db in sung:
        audio = wet.audio
        words = np.sqrt((band(audio, 400.0, 4_000.0) ** 2).mean())
        for start_s in line.starts_s:
            at = int((start_s + origin_s) * RATE)
            skip = max(0, -at)
            at = max(0, at)
            length = min(audio.shape[1] - skip, size - at)
            if length <= 0:
                continue
            # The hand on the fader: each line finds its place over what is playing there.
            under = np.sqrt((words_bed[:, at : at + length] ** 2).mean())
            wanted = CLEAR_DB + level_db + line.gain_db - 20 * np.log10(words / max(under, 1e-3))
            gain = 10 ** (np.clip(wanted, -9.0, 10.0) / 20)
            clear.append((20 * np.log10(gain * words / max(under, 1e-3)), line.say))
            piece = gain * audio[:, skip : skip + length]
            voices[:, at : at + length] += piece
            echo[:, at : at + length] += wet.echo * piece
            room[:, at : at + length] += wet.room * piece

    step = song.step_s
    repeats = np.zeros_like(echo)
    left = run([HighpassFilter(350.0), Delay(6 * step, 0.38, 1.0), LowpassFilter(4_200.0)], echo[0])
    right = run([HighpassFilter(350.0), Delay(6 * step, 0.38, 1.0), LowpassFilter(3_600.0)], echo[1])
    turn = int(3 * step * RATE)
    repeats[0] = left
    repeats[1, turn:] = right[:-turn]
    hall = run(
        [HighpassFilter(280.0), Reverb(room_size=0.72, damping=0.45, wet_level=1.0, dry_level=0.0, width=1.0)],
        room + 0.25 * repeats,
    )
    # The tail answers in the gaps and steps back while the voice is on.
    block = 256
    here = envelope(voices.mean(0), 0.01, 0.22, block)
    here = np.clip(here / 0.08, 0.0, 1.0)
    back = stretch(1.0 - 0.55 * here, block, size)
    # And so do the instruments, only where the words are.
    give = stretch(1.0 - 0.34 * here, block, size)
    middle = band(bed, 300.0, 3_800.0)
    bed = bed + (give - 1.0) * middle
    voices = voices + (0.9 * repeats + 1.5 * hall) * back
    return bed + voices, voices, clear


def master(audio):
    """Levels the mix and keeps its peaks under the ceiling."""
    import numpy as np
    from effects import run
    from pedalboard import Compressor, HighpassFilter

    audio = audio * 10 ** ((LOUDNESS_DB - loudness_db(audio)) / 20)
    audio = run([HighpassFilter(28.0), Compressor(-12.0, 1.7, 20.0, 180.0)], audio)
    for _ in range(3):
        audio = limit(audio * 10 ** ((LOUDNESS_DB - loudness_db(audio)) / 20))
    return audio * min(1.0, CEILING / np.abs(audio).max())


def limit(audio, block: int = 32):
    """Turns the peaks down just before they arrive and lets go slowly."""
    import numpy as np

    size = audio.shape[1]
    peaks = np.abs(np.pad(audio, ((0, 0), (0, -size % block)))).max(0).reshape(-1, block).max(1)
    wanted = np.minimum(1.0, CEILING / np.maximum(peaks, 1e-6))
    ahead = 4
    held = np.pad(wanted, ahead, mode="edge")
    held = np.lib.stride_tricks.sliding_window_view(held, 2 * ahead + 1).min(1)
    back, now = np.exp(-block / RATE / 0.09), 1.0
    for at, gain in enumerate(held):
        now = min(gain, back * now + (1.0 - back) * gain)
        held[at] = now
    held = np.convolve(np.pad(held, ahead // 2, mode="edge"), np.ones(ahead + 1) / (ahead + 1), "valid")
    # What is left over the ceiling for a moment is rounded.
    return np.clip(audio * stretch(held, block, size), -CEILING, CEILING)


def write(path: Path, audio) -> None:
    import numpy as np
    from pedalboard.io import AudioFile

    path.parent.mkdir(parents=True, exist_ok=True)
    unfinished = path.with_name(f".{path.name}")
    with AudioFile(str(unfinished), "w", samplerate=RATE, num_channels=2, quality="160 kbps") as file:
        file.write(audio.astype(np.float32))
    unfinished.replace(path)


def produce(song, bed_path: Path, takes: list, cast: dict, stems: bool) -> str:
    import numpy as np

    bed = read_tape(bed_path)
    sung = []
    for line, take in zip(song.lines, takes):
        wet, origin_s = take.result()
        sung.append((line, wet, origin_s, cast[line.who].get("level_db", 0.0)))
    mixed, voices, clear = mix(song, bed, sung)
    done = master(mixed)
    write(OUT / f"{song.id}.ogg", done)
    if stems:
        write(OUT / "stems" / f"{song.id}-voices.ogg", limit(voices * 3.0))
    worst = sorted(clear)[:2]
    return (
        f"{song.id:<10} {done.shape[1] / RATE:5.1f} s  {loudness_db(done):5.1f} LUFS  peak {np.abs(done).max():.2f}"
        f"  {len(clear)} lines, hardest to hear: " + ", ".join(f"{db:.0f} dB {say}" for db, say in worst)
    )


# --- Command line --------------------------------------------------------------------------


def check(songs: list, cast: dict) -> int:
    from effects import EFFECTS
    from singer import Reader, fit

    reader, wrong, lines = Reader(), 0, 0
    for song in songs:
        for line in song.lines:
            lines += 1
            where = f"{song.id}: {line.say}"
            if line.who not in cast:
                raise SystemExit(f"{where}: nobody is called {line.who}")
            fx = line.fx or cast[line.who]["fx"]
            if fx not in EFFECTS and fx != "galera":
                raise SystemExit(f"{where}: there is no effect {fx}")
            sounds = reader.phonemes(line.say, line.language)
            count = len(fit(sounds, len(line.beats)))
            if not line.chop and count != len(line.beats):
                wrong += 1
                print(f"{where}: {count} syllables on {len(line.beats)} beats ({sounds})")
    print(f"{len(songs)} songs, {lines} lines, {wrong} wrong")
    return 1 if wrong else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("ids", nargs="*", help="songs to make, all of them when missing")
    parser.add_argument("--check", action="store_true", help="only read the songs and count the syllables")
    parser.add_argument("--list", action="store_true", help="only show what there is")
    parser.add_argument("--stems", action="store_true", help="also write the voices alone")
    options = parser.parse_args()

    from sheet import load_cast, load_songs

    songs, cast = load_songs(options.ids), load_cast()
    if options.list:
        for song in songs:
            singers = sorted({line.who for line in song.lines})
            print(f"{song.id:<10} {song.title}, {song.artist} [{', '.join(song.moods)}] {', '.join(singers)}")
        return 0
    if options.check:
        return check(songs, cast)
    if check(songs, cast):
        return 1
    beds = play_beds([song.id for song in songs])
    booth = Booth(cast)
    for song in songs:
        booth.reach(song)
    # Every line of every song goes to the singers at once, and each song is mixed when its own
    # lines are ready.
    with ThreadPoolExecutor(SINGERS) as singers, ThreadPoolExecutor(MIXERS) as mixers:
        takes = [[singers.submit(booth.sing, line, song.step_s) for line in song.lines] for song in songs]
        work = [
            mixers.submit(produce, song, beds / f"{song.id}.wav", lines, cast, options.stems)
            for song, lines in zip(songs, takes)
        ]
        for job in work:
            print(job.result(), flush=True)
    return 0


if __name__ == "__main__":
    enter_venv()
    sys.exit(main())
