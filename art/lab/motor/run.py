"""Hatch 03 na avenida. Só a montagem descartável recebe a ficha da V08."""
import argparse
import importlib.util
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("avenue", ROOT / "tools/avenue-drive/run.py")
avenue = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(avenue)
PROJECT = ROOT / "generated/lab-v08/project"
ROUND = avenue.CACHE / "rounds/V08"
PAIRS = "frente perfil traseira tres-quartos".split()
STREET = "dia distancia noite chuva capo lanterna freio seta re roda gotas".split()


def trial_spec(text):
    for field, values in {
        "half_track_m": ("0.732", "0.732"),
        "z_m": ("-1.245", "1.245"),
        "radius_m": ("0.290", "0.290"),
        "bump_travel_m": ("0.048", "0.048"),
    }.items():
        pattern = rf"(?m)^({field}\s*=\s*)-?\d+\.\d+"
        if len(re.findall(pattern, text)) != len(values):
            raise ValueError(f"Conferir os dois eixos de hatch.toml ({field})")
        it = iter(values)
        text = re.sub(pattern, lambda m: m[1] + next(it), text)
    return text


def prepare(args):
    avenue.ensure_lab_cache()
    avenue.ensure_bridge(force_build=args.build)
    source = ROOT / "art/cars/hatch-v3/hatch.glb"
    if source.read_bytes() != (avenue.CACHE / "hatch.glb").read_bytes():
        raise RuntimeError("Cache de estúdio divergente. Execute python art/lab/run.py --prepare.")
    subprocess.run(["node", str(ROOT / "art/cars/hatch-v3/road.cjs")], check=True)
    # O adaptador esvazia seu destino. Só reutilizar nossa própria montagem.
    marker = PROJECT / ".godot/v08"
    if PROJECT.resolve() != PROJECT or (PROJECT.exists() and not marker.is_file()):
        raise RuntimeError(f"Destino ocupado ou redirecionado: {PROJECT}")
    avenue.PROJECT = PROJECT
    avenue.build_project()
    marker.touch()
    for src in HERE.iterdir():
        if src.suffix in (".gd", ".tscn", ".gdshader"):
            shutil.copyfile(src, PROJECT / src.name)
    scene = PROJECT / "avenue_drive.tscn"
    src = scene.read_text(encoding="utf-8")
    assert src.count("res://avenue_drive.gd") == 1
    scene.write_text(src.replace("res://avenue_drive.gd", "res://drive08.gd"), encoding="utf-8")
    original = (ROOT / "game/data/cars/hatch.toml").read_text(encoding="utf-8")
    (PROJECT / "v08.toml").write_text(trial_spec(original), encoding="utf-8")
    for name in ("before", "after", "frames"):
        (ROUND / name).mkdir(parents=True, exist_ok=True)


def verify(options, started):
    paths = []
    if not options.street_only:
        paths += [ROUND / d / (key + ".png") for key in PAIRS for d in ("before", "after")]
    if not options.studio_only:
        paths += [ROUND / "after" / (key + ".png") for key in STREET]
    if options.frames:
        paths += [ROUND / "frames" / f"{i:03d}.jpg" for i in range(360)]
    for path in paths:
        if path.stat().st_mtime_ns < started:
            raise ValueError(f"Captura antiga: {path}")
        with path.open("rb") as image:
            header = image.read(24)
            if path.suffix == ".png":
                if header[:8] != b"\x89PNG\r\n\x1a\n" or header[16:] != bytes.fromhex("0000078000000438"):
                    raise ValueError(f"Esperado PNG 1920×1080: {path}")
            else:
                image.seek(-2, 2)
                if not header.startswith(b"\xff\xd8") or image.read() != b"\xff\xd9":
                    raise ValueError(f"JPEG incompleto: {path}")
    print(f"OK: {len(paths)} capturas V08 em {ROUND}")


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, epilog="Aceita também as opções de tools/avenue-drive.")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--review", action="store_true", help="Estúdio e avenida em 1080p.")
    modes.add_argument("--studio-only", action="store_true")
    modes.add_argument("--street-only", action="store_true")
    parser.add_argument("--frames", action="store_true", help="Gravar também 12 s da avenida a 30 qps.")
    opts, rest = parser.parse_known_args(argv)
    args = avenue.parse_args(rest)
    review = opts.review or opts.street_only or opts.studio_only
    if (review and (args.prepare or args.smoke or args.fullscreen)) or (opts.frames and not (opts.review or opts.street_only)):
        parser.error("Use --review [--frames] ou --street-only [--frames] em janela.")
    if review:
        args.resolution = "640x360"
    prepare(args)
    if args.prepare:
        print(PROJECT)
        return 0
    cmd = avenue.build_command(avenue.godot_binary(), args)
    if review:
        i = cmd.index("--")
        scene = "avenue_drive" if opts.street_only else "studio08"
        cmd[i:i] = ["--fixed-fps", "30", "--quit-after", "1500", f"res://{scene}.tscn"]
        cmd.append("review")
        if opts.frames:
            cmd.append("frames")
        if opts.studio_only:
            cmd.append("studio_only")
    elif not args.smoke:
        return subprocess.call(cmd)
    started = time.time_ns()
    proc = subprocess.run(cmd, capture_output=True, encoding="utf-8", errors="replace", timeout=1200)
    print(proc.stdout, proc.stderr)
    if proc.returncode:
        print(f"Godot terminou com código {proc.returncode}")
    if args.smoke:
        if not avenue.check_smoke_output(proc.returncode, proc.stdout, proc.stderr) or "OK: V08 rig" not in proc.stdout:
            return 1
    if review:
        log = proc.stdout + proc.stderr
        if proc.returncode or "ERROR:" in log or "SCRIPT ERROR" in log or "OK: V08 review" not in proc.stdout:
            return 1
        verify(opts, started)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
