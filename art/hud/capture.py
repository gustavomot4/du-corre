#!/usr/bin/env python3
"""Records the avenue without HUD, plus per-frame telemetry, for the HUD study.

Opens one Godot window for about a minute (reserve the GPU first) and then
encodes both runs with Blender. Output goes to generated/hud-study/."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools/avenue-drive"))
import run as avenue  # noqa: E402

OUT = ROOT / "generated/hud-study"
BLENDER = os.getenv("BLENDER", "C:/Program Files/Blender Foundation/Blender 5.3/blender.exe")
# First frame, one past the last, matching START and END in index.html.
RUNS = {"night": (12, 400), "day": (412, 530)}


def record(movie: Path) -> None:
    avenue.ensure_lab_cache()
    avenue.ensure_bridge()
    avenue.build_project()
    shutil.copyfile(HERE / "capture.gd", avenue.PROJECT / "avenue_smoke.gd")
    project = avenue.PROJECT / "project.godot"
    project.write_text(
        project.read_text("utf-8") + "\n[editor]\n\nmovie_writer/mjpeg_quality=0.93\n", "utf-8")
    command = avenue.build_command(avenue.godot_binary(), avenue.parse_args(["--smoke"]))
    user_args = command[command.index("--"):]
    subprocess.run(
        [command[0], "--path", str(avenue.PROJECT), "--resolution", "1920x1080",
         "--fixed-fps", "30", "--write-movie", str(movie), *user_args],
        check=True, capture_output=True, timeout=280,
        env={**os.environ, "HUD_LOG": str(OUT / "telemetry.json")})


def split_frames(movie: Path) -> int:
    """The movie is MJPEG in AVI, so every 00db chunk is already a JPEG."""
    data = movie.read_bytes()
    count = position = 0
    while (position := data.find(b"00db", position)) >= 0:
        size = int.from_bytes(data[position + 4:position + 8], "little")
        chunk = data[position + 8:position + 8 + size]
        if chunk[:2] == b"\xff\xd8":
            (OUT / "frames" / f"{count:03}.jpg").write_bytes(chunk)
            count += 1
            position += 8 + size
        else:
            position += 4
    return count


if __name__ == "__main__":
    (OUT / "frames").mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as folder:
        movie = Path(folder) / "avenue.avi"
        record(movie)
        frames = split_frames(movie)
    if frames < RUNS["day"][1]:
        sys.exit(f"capture stopped early: {frames} frames")
    jobs = [
        subprocess.Popen(
            [BLENDER, "-b", "--factory-startup", "--python-exit-code", "1", "-P",
             str(HERE / "encode.py"), "--", str(OUT / "frames"), str(a), str(b),
             str(OUT / f"{name}.mp4")], stdout=subprocess.DEVNULL)
        for name, (a, b) in RUNS.items()
    ]
    if any([job.wait() for job in jobs]):
        sys.exit("Blender failed to encode")
    print(f"OK: {frames} frames in {OUT}")
