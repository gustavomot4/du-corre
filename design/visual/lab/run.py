"""Laboratório isolado. Usa Python padrão e mantém downloads e importações em gerado/."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from urllib.request import urlopen
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / "gerado/lab"
TOOLS = CACHE / "tools"
ASSETS = CACHE / "materials"
HATCH = ROOT / "design/direcoes/teste-modelo-forte/hatch-v3/hatch.glb"
NAME = "Godot_v4.8-stable_win64"
BUILD = "77434f7784af1cdec189904028a8ba1fe491c101d95eed480f9fe09d960eb33c06bd1115b03f5ad70a644315973b869296eb1cc9b8be45940b0acce4a0dd9b7a"


def fetch(path, url, digest, algorithm="sha256"):
    if not path.exists():
        print("Baixando", path.name, flush=True)
        with urlopen(url, timeout=90) as response:
            data = response.read()
        if hashlib.new(algorithm, data).hexdigest() != digest:
            raise ValueError(f"Download inválido: {path}")
        path.write_bytes(data)
    if hashlib.new(algorithm, path.read_bytes()).hexdigest() != digest:
        raise ValueError(f"Arquivo alterado: {path}. Mova-o antes de repetir.")


def engine():
    if os.getenv("GODOT"):
        return os.environ["GODOT"]
    if sys.platform != "win32":
        return "godot"
    archive = TOOLS / (NAME + ".exe.zip")
    fetch(archive, "https://github.com/godotengine/godot-builds/releases/download/4.8-stable/" + archive.name, BUILD, "sha512")
    with ZipFile(archive) as package:
        for suffix in (".exe", "_console.exe"):
            name = NAME + suffix
            target = TOOLS / name
            if not target.exists():
                package.extract(name, TOOLS)
            if target.read_bytes() != package.read(name):
                raise ValueError(f"Executável alterado: {target}")
    return str(TOOLS / (NAME + "_console.exe"))


def main():
    parser = argparse.ArgumentParser()
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--capture", action="store_true")
    modes.add_argument("--smoke", action="store_true")
    modes.add_argument("--prepare", action="store_true")
    parser.add_argument("--view", choices=("chase", "street", "shop", "near", "far", "junction"), default="chase")
    parser.add_argument("--surface", choices=("dry", "damp", "wet"), default="wet")
    parser.add_argument("--ssr", action="store_true")
    args = parser.parse_args()
    if args.smoke and (args.view != "chase" or args.surface != "wet" or args.ssr):
        parser.error("Use --smoke sem opções de cena.")
    for folder in (TOOLS, ASSETS):
        folder.mkdir(parents=True, exist_ok=True)
    binary = engine()
    subprocess.run([binary, "--version"], check=True)
    for name, spec in json.loads((HERE / "materials.json").read_text()).items():
        fetch(ASSETS / name, spec["url"], spec["sha256"])
    if not HATCH.is_file():
        subprocess.run(["node", "build.cjs"], cwd=HATCH.parent, check=True)
    shutil.copyfile(HATCH, CACHE / "hatch.glb")
    if args.prepare:
        return
    options = [binary, "--path", str(HERE), "--resolution", "1920x1080" if args.capture else "1280x720"]
    if args.capture:
        options.extend(["--borderless", "--position", "0,0", "--fixed-fps", "60", "--quit-after", "100"])
    if args.smoke:
        options.extend(["--quit-after", "1500"])
    options.extend(["--", args.view, args.surface])
    if args.ssr:
        options.append("ssr")
    if args.smoke:
        options.append("smoke")
    if args.capture:
        options.append("capture")
    suffix = "" if args.surface == "wet" else "-" + args.surface
    result = CACHE / (args.view + suffix + ("-ssr" if args.ssr else "") + ".png")
    previous = result.stat().st_mtime_ns if result.exists() else None
    if args.smoke:
        test = subprocess.run(options, check=True, timeout=90, capture_output=True)
        print(test.stdout.decode("mbcs" if sys.platform == "win32" else "utf8", "replace").strip())
        if b"OK:" not in test.stdout or b"ERROR" in test.stderr:
            raise RuntimeError(test.stderr.decode("utf8", "replace"))
        return
    subprocess.run(options, check=True, timeout=125 if args.capture else None)
    if args.capture and result.stat().st_mtime_ns == previous:
        raise RuntimeError("A captura não foi atualizada.")


if __name__ == "__main__":
    main()
