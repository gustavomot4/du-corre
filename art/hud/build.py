#!/usr/bin/env python3
"""Builds the HUD study page and its stills in generated/hud-study/.

The page inlines fonts, telemetry and video, so it opens as a single file.
Needs the capture (frames/, telemetry.json, night.mp4 and day.mp4) and Chrome."""
import base64
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "generated/hud-study"
SCRIPTS = ("common.js", "a-lamina.js", "b-copo.js", "c-cerco.js")
# Redline, crosswalk (worst contrast), shift at speed, braking and daylight.
STILLS = (92, 150, 246, 370, 505)
CHROME = os.getenv("CHROME", "C:/Program Files/Google/Chrome/Application/chrome.exe")


def data_url(path: Path, mime: str) -> str:
    return f"data:{mime};base64," + base64.b64encode(path.read_bytes()).decode()


def build(with_video: bool = True) -> Path:
    vao = data_url(ROOT / "generated/fonts/dc-vao.woff2", "font/woff2")
    archivo = data_url(ROOT / "art/brand/fonts/archivo-latin-standard-normal.woff2", "font/woff2")
    fonts = (
        f'@font-face{{font-family:"Du Corre Vao";src:url({vao})}}'
        f"@font-face{{font-family:Archivo;font-weight:100 900;src:url({archivo})}}"
    )
    telemetry = json.dumps(json.loads((OUT / "telemetry.json").read_text("utf-8")))
    video = json.dumps({k: data_url(OUT / f"{k}.mp4", "video/mp4") for k in ("night", "day") if with_video})
    page = (HERE / "index.html").read_text("utf-8")
    page = page.replace("/*FONTS*/", fonts)
    page = page.replace("/*DATA*/", f"const TELEMETRY={telemetry};const VIDEO={video};")
    page = page.replace("/*SCRIPTS*/", "\n".join((HERE / s).read_text("utf-8") for s in SCRIPTS))
    target = OUT / ("propostas-hud.html" if with_video else "still.html")
    target.write_text(page, encoding="utf-8")
    return target


def still(page: Path, hud: str, frame: int, extra: str = "") -> Path:
    shot = OUT / f"{hud}-{frame}{'-manual' if extra else ''}.png"
    background = (OUT / f"frames/{frame:03}.jpg").as_uri()
    url = f"{page.as_uri()}?hud={hud}&still={frame}&bg={background}{extra}"
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as profile:
        subprocess.run(
            [CHROME, "--headless=new", "--disable-gpu", f"--user-data-dir={profile}",
             "--no-first-run", "--hide-scrollbars", "--window-size=1920,1080",
             "--virtual-time-budget=4000", f"--screenshot={shot}", url],
            check=True, capture_output=True, timeout=60)
    return shot


if __name__ == "__main__":
    html = build()
    print(html)
    if "--stills" in sys.argv:
        light = build(with_video=False)
        jobs = [(light, h, f) for h in "abc" for f in STILLS]
        with ThreadPoolExecutor(4) as pool:
            for path in pool.map(lambda job: still(*job), jobs):
                print(path.name)
