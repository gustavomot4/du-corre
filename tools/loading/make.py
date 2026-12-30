"""Makes the film of the loading screen: tuned cars at full throttle, cut to its song.

    python tools/loading/make.py

Leaves `film.jpgs` and `film.wav` in `generated/loading`, outside Git. It needs what the
game itself needs to open (the bridge, the meshes of the cars and the font), NumPy and a
graphics card: a window shows the film while it is drawn. Without the two files the game
covers a loading with a still screen.
"""

import argparse
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

import dsp
import mix

ROOT = Path(__file__).resolve().parents[2]
GAME = ROOT / "game"
FPS = 30
# Moments drawn for each frame: TRACES, in reel_film.gd.
TRACES = 4
# A step that takes longer than this is stuck, for instance behind a minimised window, s.
LONGEST_S = 1500
FRAMES = round(mix.SAMPLES / dsp.RATE * FPS) - round(4 * mix.BEAT_S * FPS)


def find_godot():
    local = ROOT / "generated/lab/tools/Godot_v4.8-stable_win64_console.exe"
    if found := os.environ.get("GODOT") or shutil.which("godot"):
        return Path(found)
    if local.exists():
        return local
    raise SystemExit("no Godot 4.8 here: use --godot or the GODOT variable")


def run(*order, says=None, **where):
    """Runs a step and, when it is one of ours, waits to hear that it went well."""
    print(">", *order, flush=True)
    done = subprocess.run(
        [str(word) for word in order], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        encoding="utf8", errors="replace", timeout=LONGEST_S, **where,
    )
    if done.returncode or (says and says not in done.stdout):
        raise SystemExit(done.stdout[-3000:] + "\nthis step failed")


def pack(pictures, out):
    """Every picture in one file, behind where each one ends, as film_frames.gd reads it.

    A video would be ten times smaller, but the engine unfolds it on the main thread and
    the game stops at every jump."""
    sizes = [picture.stat().st_size for picture in pictures]
    ends = [sum(sizes[:i + 1]) for i in range(len(sizes))]
    with out.open("wb") as film:
        film.write(b"DCF1" + struct.pack(f"<I{len(ends)}q", len(ends), *ends))
        for picture in pictures:
            film.write(picture.read_bytes())


def make(godot, project, out, room):
    reel = ["--path", project, "--script"]
    cues, sounds, frames = room / "cues.csv", room / "engines", room / "frames"
    run(godot, "--headless", *reel, "res://loading/reel_cues.gd", "--", cues, says="OK: ")
    run("cargo", "run", "--locked", "--release", "-p", "dc-audio", "--example", "reel", "--",
        cues, sounds, cwd=GAME)
    print("the song and the engines...", flush=True)
    dsp.save(room / "film.wav", mix.mix(sounds))
    run(godot, *reel, "res://loading/reel_film.gd", "--fixed-fps", FPS * TRACES,
        "--resolution", "640x360", "--", f"frames={frames}", says="OK: ")
    if len(list(frames.glob("*.jpg"))) != FRAMES:
        raise SystemExit("the film has frames missing")
    pack(sorted(frames.glob("*.jpg")), room / "film.jpgs")
    out.mkdir(parents=True, exist_ok=True)
    for name in ("film.jpgs", "film.wav"):
        if not (room / name).stat().st_size:
            raise SystemExit(f"{name} came out empty")
        shutil.move(room / name, out / name)
    print("OK: the film is in", out)


def main():
    words = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    words.add_argument("--godot", type=Path)
    words.add_argument("--project", type=Path, default=GAME / "godot")
    words.add_argument("--out", type=Path, default=ROOT / "generated/loading")
    asked = words.parse_args()
    with tempfile.TemporaryDirectory() as room:
        make((asked.godot or find_godot()).resolve(), asked.project.resolve(),
             asked.out.resolve(), Path(room).resolve())


if __name__ == "__main__":
    sys.exit(main())
