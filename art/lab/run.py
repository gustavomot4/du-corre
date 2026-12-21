"""Laboratório isolado. Usa Python padrão e mantém downloads e importações em generated/."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from urllib.request import urlopen
from zipfile import ZipFile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CACHE = ROOT / "generated/lab"
TOOLS = CACHE / "tools"
ASSETS = CACHE / "materials"
HATCH = ROOT / "art/cars/hatch-v3/hatch.glb"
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


SWITCHES = ("no-drops", "dry-floor", "no-volfog", "no-shadows", "no-trees", "no-traffic", "no-ssao", "no-glow")
VIEWS = ("chase", "street", "shop", "near", "far", "junction", "right", "left", "garage")
DETAILS = ("front", "window", "coffee", "bread", "awning")
ANGLES = ("avenue", "bar", "counter", "workshop", "tires", "residential", "townhouses", "crossing", "skyline", "return", "farther", "mural", "corner")
STREET_VIEWS = ("stop", "route", "line", "transformer", "span", "understory", "pruning", "rail", "boulevard", "commute")
STREET_BASE = ("chase", "street", "avenue", "return")
NIGHT_VIEWS = ("driver", "walker", "patrol", "turn", "drizzle", "graphite", "zebra", "reflection")
NIGHT_STILLS = (*STREET_BASE, "stop", "commute", "line", "boulevard", *NIGHT_VIEWS,
                "chase-led", "chase-sodium", "chase-mixed", "chase-quiet",
                "driver-quiet", "patrol-red", "patrol-blue", "driver-gray",
                "chase-no-glow", "chase-no-ssao", "chase-no-shadows", "chase-no-volfog",
                "shop", "shop-no-probe", "street-ssr", "driver-day-dry")
ROUND = CACHE / "rounds"


def main():
    parser = argparse.ArgumentParser()
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--capture", action="store_true")
    modes.add_argument("--smoke", action="store_true")
    modes.add_argument("--prepare", action="store_true")
    modes.add_argument("--review", action="store_true", help="Capturar a rodada em uma única janela pequena.")
    parser.add_argument("--frames", action="store_true", help="Incluir o passeio da cena a 30 frames/s em --review.")
    scenes = parser.add_mutually_exclusive_group()
    scenes.add_argument("--night", action="store_true", help="Abrir a Noite Paulista V07.")
    parser.add_argument("--lamps", choices=("led", "sodium", "mixed"), default="mixed")
    parser.add_argument("--no-patrol", action="store_true", help="Ocultar só a viatura na V07.")
    parser.add_argument("--unlit", action="store_true", help="Apagar as luzes da padaria na V07.")
    parser.add_argument("--steady", action="store_true", help="Manter fixa a luz da viatura na V07.")
    scenes.add_argument("--streetscape", action="store_true", help="Mobiliário, fiação e vegetação da V06.")
    scenes.add_argument("--bakery", action="store_true", help="Usar a padaria V04.")
    parser.add_argument("--day", action="store_true")
    parser.add_argument("--gray", action="store_true")
    scenes.add_argument("--block", action="store_true", help="Usar o quarteirão V03.")
    scenes.add_argument("--baseline", action="store_true", help="Usar a cena de referência V02.")
    parser.add_argument("--shop", choices=("open", "closing", "closed"), default="open")
    parser.add_argument("--view", choices=VIEWS + DETAILS + ANGLES + STREET_VIEWS + NIGHT_VIEWS, default="chase")
    parser.add_argument("--surface", choices=("dry", "damp", "wet"), default="wet")
    parser.add_argument("--ssr", action="store_true")
    parser.add_argument("--diagnostic", action="append", choices=SWITCHES, default=[])
    args = parser.parse_args()
    bakery = not (args.block or args.baseline)
    district = bakery and not args.bakery
    lighting = args.lamps != "mixed" or args.no_patrol or args.unlit or args.steady
    if (args.view in NIGHT_VIEWS or lighting) and not args.night:
        parser.error("Os ajustes de iluminação noturna e as vistas da V07 exigem --night.")
    if lighting and (args.smoke or args.review or args.prepare):
        parser.error("Escolha a iluminação na cena interativa ou em uma captura avulsa.")
    if args.view in STREET_VIEWS and not (args.streetscape or args.night):
        parser.error("As vistas de mobiliário e vegetação exigem --streetscape ou --night.")
    if not district and (args.view in ANGLES or args.day or args.gray):
        parser.error("As vistas de arquitetura e os modos dia e cinza exigem V05 ou posterior.")
    if (args.day or args.gray) and (args.smoke or args.review):
        parser.error("Os modos --day e --gray são para uma vista individual.")
    if not bakery and (args.view in DETAILS or args.shop != "open"):
        parser.error("Detalhes e expediente da padaria estão disponíveis a partir da V04.")
    if (args.smoke or args.review) and args.shop != "open":
        parser.error("Use --shop open na revisão ou nos testes. A revisão da V04 inclui os três expedientes.")
    if args.diagnostic and (args.review or args.capture or args.prepare):
        parser.error("Use --diagnostic na cena interativa ou com --smoke.")
    if args.frames and not args.review:
        parser.error("Use --frames em conjunto com --review.")
    if args.baseline and (args.review or args.view not in VIEWS[:6]):
        parser.error("A cena de referência tem seis vistas e não oferece --review.")
    if (args.smoke or args.review) and (args.view != "chase" or args.surface != "wet" or args.ssr):
        parser.error("Use --smoke ou --review sem opções de cena.")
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
    options = [binary, "--path", str(HERE)]
    if args.night:
        options.append("res://night.tscn")
    elif args.streetscape:
        options.append("res://streetscape.tscn")
    elif args.baseline:
        options.append("res://lab.tscn")
    elif args.block:
        options.append("res://block.tscn")
    if args.bakery:
        options.append("res://bakery.tscn")
    if args.smoke:
        options.extend(["--headless", "--fixed-fps", "60", "--quit-after", "1500"])
    else:
        options.extend(["--resolution", "640x360" if args.review or args.capture else "1280x720"])
    if args.capture or args.review:
        limit = 4200 if args.frames else 3200 if args.review else 1750
        options.extend(["--fixed-fps", "30" if args.frames else "60", "--quit-after", str(limit)])
    options.extend(["--", args.view, args.surface, *args.diagnostic])
    if args.night:
        options.append("lamps-" + args.lamps)
        for active, flag in ((args.no_patrol, "no-patrol"), (args.unlit, "unlit"), (args.steady, "steady")):
            if active:
                options.append(flag)
    if args.day:
        options.append("day")
    if args.gray:
        options.append("gray")
    if args.shop != "open":
        options.append(args.shop)
    if args.ssr:
        options.append("ssr")
    if args.smoke:
        options.append("smoke")
    if args.capture or args.review:
        options.append("capture")
    if args.review:
        options.append("review")
        if args.frames:
            options.append("frames")
        version = "V07" if args.night else "V06" if args.streetscape else "V05" if district else "V04" if bakery else "V03"
        review = ROUND / version / "after"
        review.mkdir(parents=True, exist_ok=True)
        if args.night:
            names = NIGHT_STILLS
        elif args.streetscape:
            names = [*STREET_BASE, *STREET_VIEWS]
            names.extend(f"{view}-day-dry" for view in STREET_VIEWS)
        elif district:
            names = ["chase", "street", "shop", "garage", *ANGLES, "residential-gray", "townhouses-gray"]
            names.extend(f"{view}-day-dry" for view in ANGLES if view not in ("counter", "tires"))
        elif bakery:
            names = ["chase", "street", "shop", "garage", *DETAILS]
            names.extend(f"{view}-{mode}" for mode in ("closing", "closed") for view in ("shop", "front"))
        else:
            names = [*VIEWS]
            names.extend(f"{side}-{tag}" for side in ("right", "left") for tag in ("curve", "grade"))
        results = [review / f"{name}.png" for name in names]
    elif args.capture:
        suffix = ("-day" if args.day else "") + ("-gray" if args.gray else "")
        if args.shop != "open":
            suffix += "-" + args.shop
        if args.surface != "wet":
            suffix += "-" + args.surface
        folder = ROUND / "V07" if args.night else ROUND / "V06" if args.streetscape else CACHE
        folder.mkdir(parents=True, exist_ok=True)
        results = [folder / (args.view + suffix + ("-ssr" if args.ssr else "") + ".png")]
    else:
        results = []
    if not (args.smoke or results):
        subprocess.run(options, check=True)
        return
    if args.frames:
        results.extend(review.parent / "frames" / f"{i:03}.jpg" for i in range(360))
    previous = {path: path.stat().st_mtime_ns if path.exists() else None for path in results}
    # Em GPUs integradas, a compilação inicial dos materiais pode levar mais de um minuto.
    timeout = 1200 if args.frames else 600 if args.review else 300 if args.capture else 125
    test = subprocess.run(options, timeout=timeout, capture_output=True)
    log = test.stdout + test.stderr
    print(log.decode("mbcs" if sys.platform == "win32" else "utf8", "replace").replace("\r", "").strip())
    test.check_returncode()
    if b"ERROR" in log or (args.smoke and b"OK:" not in test.stdout):
        raise RuntimeError("O Godot relatou erro ou o teste ficou incompleto.")
    if args.smoke and args.block and not args.diagnostic:
        from plan import draw
        draw(ROUND / "V03")
    for path, old_time in previous.items():
        if not path.is_file() or path.stat().st_mtime_ns == old_time:
            raise RuntimeError(f"A captura não foi atualizada: {path}")
        with path.open("rb") as frame:
            if path.suffix == ".jpg":
                frame.seek(-2, 2)
                if frame.read(2) != b"\xff\xd9":
                    raise RuntimeError(f"Quadro incompleto: {path}")
            elif struct.unpack(">II", frame.read(24)[16:24]) != (1920, 1080):
                raise RuntimeError(f"Resolução incorreta: {path}")


if __name__ == "__main__":
    main()
