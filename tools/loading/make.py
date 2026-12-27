"""Makes the film of the loading screen: tuned cars at full throttle, cut to its song.

    python tools/loading/make.py

Leaves `film.ogv` and `film.wav` in `generated/loading`, outside Git. It needs what the
game itself needs to open (the bridge, the meshes of the cars and the font), NumPy and a
graphics card: a window shows the film while it is drawn. Without the two files the game
covers a loading with a still screen.
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import dsp
import mix

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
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
    # The engine writes in the project it opens, so it opens a copy.
    joiner = shutil.copytree(HERE / "join", room / "join")
    run(godot, "--path", joiner, "--script", "res://join.gd", "--write-movie",
        room / "film.ogv", "--fixed-fps", FPS, "--", frames, says="OK: ")
    out.mkdir(parents=True, exist_ok=True)
    for name in ("film.ogv", "film.wav"):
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
