#!/usr/bin/env python3
"""Assembles an ephemeral Godot 4.8 project in generated/avenue-drive/project/
combining Codex's visual avenue (art/lab/) with the Rust/Jolt DcCar bridge
(game/), without modifying any file inside art/ (D-035)."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LAB = ROOT / "art/lab"
GAME = ROOT / "game"
GODOT_GAME = GAME / "godot"
CACHE = ROOT / "generated/lab"
CAR_MODEL = CACHE / "corca-road.glb"
CAR_GENERATOR = ROOT / "art/cars/coachwork/build.cjs"
DRIVE_ROOT = ROOT / "generated/avenue-drive"
PROJECT = DRIVE_ROOT / "project"
# Same name as the game, so both share the player's settings file.
PROJECT_NAME = "Du Corre"

DIAGNOSTIC_SWITCHES = (
    "no-drops",
    "dry-floor",
    "no-volfog",
    "no-shadows",
    "no-trees",
    "no-traffic",
    "no-ssao",
    "no-glow",
)

GAME_FOLDERS = ("camera", "cars", "feedback", "hud", "menu", "shared")
GAME_SUFFIXES = (".gd", ".tscn", ".tres", ".gdshader", ".gdshaderinc")

ADAPTER_FILES = (
    "avenue_colliders.gd",
    "avenue_drive.gd",
    "avenue_drive.tscn",
    "avenue_smoke.gd",
)

SCENE_BY_FLAG = {
    "night": "res://night.tscn",
    "streetscape": "res://streetscape.tscn",
    "district": "res://district.tscn",
    "bakery": "res://bakery.tscn",
    "block": "res://block.tscn",
    "baseline": "res://lab.tscn",
}


def godot_binary() -> str:
    if os.getenv("GODOT"):
        return os.environ["GODOT"]
    if sys.platform == "win32":
        return str(CACHE / "tools/Godot_v4.8-stable_win64_console.exe")
    return "godot"


def bridge_library(profile: str = "debug") -> Path:
    target = GAME / "target" / profile
    if sys.platform == "win32":
        return target / "dc_bridge.dll"
    if sys.platform == "darwin":
        return target / "libdc_bridge.dylib"
    return target / "libdc_bridge.so"


def ensure_lab_cache(force: bool = False) -> None:
    needed = [
        CACHE / "hatch.glb",
        CACHE / "materials/asphalt_02_diff_2k.jpg",
        CACHE / "materials/concrete_wall_004_diff_2k.jpg",
    ]
    if sys.platform == "win32" and not os.getenv("GODOT"):
        needed.append(Path(godot_binary()))
    if force or not all(p.is_file() for p in needed):
        subprocess.run([sys.executable, str(LAB / "run.py"), "--prepare"], check=True)


def ensure_car_model() -> bool:
    """Generates the meshes of the game's cars when missing or older than their sources.
    Without Node the game falls back to the placeholder body."""
    folders = (CAR_GENERATOR.parent, CAR_GENERATOR.parents[1] / "hatch-v3")
    sources = [source for folder in folders for source in (*folder.glob("*.cjs"), *folder.glob("*.js"))]
    newest = max(source.stat().st_mtime for source in sources)
    if CAR_MODEL.is_file() and CAR_MODEL.stat().st_mtime >= newest:
        return True
    node = shutil.which("node")
    if node is None:
        print("Node não encontrado: o carro abre com a carroceria provisória.", file=sys.stderr)
        return CAR_MODEL.is_file()
    subprocess.run([node, str(CAR_GENERATOR)], check=True)
    return True


def ensure_bridge(force_build: bool = False) -> None:
    if force_build or not bridge_library("debug").is_file():
        subprocess.run(["cargo", "build", "-p", "dc-bridge"], cwd=GAME, check=True)


def gdextension_text() -> str:
    # From generated/avenue-drive/project/ (3 levels deep), ../../../game/target
    # reaches the shared Cargo build directory without copying binaries.
    rel = "res://../../../game/target"
    return "\n".join([
        "[configuration]",
        "",
        'entry_symbol = "gdext_rust_init"',
        'compatibility_minimum = "4.7"',
        "reloadable = true",
        "",
        "[libraries]",
        "",
        f'windows.debug.x86_64 = "{rel}/debug/dc_bridge.dll"',
        f'windows.release.x86_64 = "{rel}/release/dc_bridge.dll"',
        f'linux.debug.x86_64 = "{rel}/debug/libdc_bridge.so"',
        f'linux.release.x86_64 = "{rel}/release/libdc_bridge.so"',
        f'macos.debug = "{rel}/debug/libdc_bridge.dylib"',
        f'macos.release = "{rel}/release/libdc_bridge.dylib"',
        "",
    ])


def merged_project_godot() -> str:
    """Preserves art/lab's [display] and [rendering] sections while adding Jolt
    120 Hz physics and the Vao UI theme from game/godot."""
    sections: dict[str, list[str]] = {}
    current = None
    for line in (LAB / "project.godot").read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            current = stripped[1:-1]
            sections.setdefault(current, [])
        elif current is not None and stripped:
            sections[current].append(line)
    out = [
        "config_version=5",
        "",
        "[application]",
        "",
        f'config/name="{PROJECT_NAME}"',
        'run/main_scene="res://avenue_drive.tscn"',
        'config/features=PackedStringArray("4.8", "Forward Plus")',
        "",
        "[display]",
        "",
        *sections.get("display", []),
        "",
        "[gui]",
        "",
        'theme/custom="res://shared/theme/vao_theme.tres"',
        "",
        "[physics]",
        "",
        "common/physics_ticks_per_second=120",
        "common/physics_interpolation=true",
        '3d/physics_engine="Jolt Physics"',
        "",
        "[rendering]",
        "",
        *sections.get("rendering", []),
        "",
    ]
    return "\n".join(out)


def build_project() -> list[str]:
    PROJECT.mkdir(parents=True, exist_ok=True)
    for entry in PROJECT.iterdir():
        if entry.name == ".godot":
            continue
        if entry.is_dir():
            shutil.rmtree(entry)
        else:
            entry.unlink()

    copied: list[str] = []
    for src in sorted(LAB.iterdir()):
        if src.is_file() and src.suffix in (".gd", ".tscn", ".gdshader"):
            shutil.copyfile(src, PROJECT / src.name)
            copied.append(src.name)

    game_files = sorted(
        path.relative_to(GODOT_GAME).as_posix()
        for folder in GAME_FOLDERS
        for path in (GODOT_GAME / folder).rglob("*")
        if path.suffix in GAME_SUFFIXES
    )
    for rel_path in game_files:
        dst = PROJECT / rel_path
        dst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(GODOT_GAME / rel_path, dst)
        copied.append(rel_path)

    for name in ADAPTER_FILES:
        shutil.copyfile(HERE / "adapter" / name, PROJECT / name)
        copied.append(name)

    (PROJECT / "dc.gdextension").write_text(gdextension_text(), encoding="utf-8", newline="\n")
    (PROJECT / "project.godot").write_text(merged_project_godot(), encoding="utf-8", newline="\n")

    godot_cache = PROJECT / ".godot"
    godot_cache.mkdir(parents=True, exist_ok=True)
    (godot_cache / "extension_list.cfg").write_text(
        "res://dc.gdextension\n", encoding="utf-8", newline="\n"
    )
    return copied


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Dirigir o hatch Rust/Jolt na avenida Noite Paulista (V07 e anteriores)."
    )
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--prepare", action="store_true", help="Montar o projeto sem abrir janela.")
    modes.add_argument("--smoke", action="store_true", help="Rodar a prova sem janela a 120 Hz.")

    scenes = parser.add_mutually_exclusive_group()
    scenes.add_argument("--night", action="store_true", help="Noite Paulista V07 (padrão).")
    scenes.add_argument("--streetscape", action="store_true", help="Mobiliário e vegetação V06.")
    scenes.add_argument("--district", action="store_true", help="Arquitetura da avenida V05.")
    scenes.add_argument("--bakery", action="store_true", help="Padaria V04.")
    scenes.add_argument("--block", action="store_true", help="Quarteirão V03.")
    scenes.add_argument("--baseline", action="store_true", help="Cena base V02.")

    parser.add_argument("--surface", choices=("wet", "damp", "dry"), default="wet")
    parser.add_argument("--day", action="store_true", help="Começar de dia (V05+).")
    parser.add_argument("--lamps", choices=("mixed", "led", "sodium"), default="mixed")
    parser.add_argument("--no-patrol", action="store_true", help="Começar sem a viatura na V07.")
    parser.add_argument("--unlit", action="store_true", help="Apagar a padaria no início (V07).")
    parser.add_argument("--steady", action="store_true", help="Fixar o giroflex da viatura (V07).")
    parser.add_argument("--shop", choices=("open", "closing", "closed"), default="open")
    parser.add_argument("--ssr", action="store_true", help="Ligar reflexos em espaço de tela.")
    parser.add_argument(
        "--diagnostic",
        action="append",
        choices=DIAGNOSTIC_SWITCHES,
        default=[],
        help="Chave de diagnóstico da bancada visual.",
    )
    parser.add_argument("--resolution", default="1280x720", help="Resolução da janela (LxA).")
    parser.add_argument("--fullscreen", action="store_true", help="Abrir em tela cheia.")
    parser.add_argument("--build", action="store_true", help="Recompilar dc-bridge antes de abrir.")
    return parser.parse_args(argv)


def selected_scene_key(args: argparse.Namespace) -> str:
    for key in ("streetscape", "district", "bakery", "block", "baseline", "night"):
        if getattr(args, key):
            return key
    return "night"


def build_command(binary: str, args: argparse.Namespace) -> list[str]:
    scene_key = selected_scene_key(args)
    cmd = [binary, "--path", PROJECT.as_posix()]
    if args.smoke:
        cmd.extend(["--headless", "--fixed-fps", "120", "--quit-after", "3600"])
    else:
        if args.fullscreen:
            cmd.append("--fullscreen")
        else:
            cmd.extend(["--resolution", args.resolution])

    user_args = [
        f"scene={SCENE_BY_FLAG[scene_key]}",
        f"version={scene_key}",
        f"cache={CACHE.as_posix()}/",
        f"surface={args.surface}",
        f"lamps={args.lamps}",
        f"shop={args.shop}",
        f"day={int(args.day)}",
        f"patrol={int(not args.no_patrol)}",
        f"bakery={int(not args.unlit)}",
        f"steady={int(args.steady)}",
        f"ssr={int(args.ssr)}",
        f"drive_smoke={int(args.smoke)}",
    ]
    if args.diagnostic:
        user_args.append("diag=" + ",".join(args.diagnostic))
    cmd.extend(["--", *user_args])
    return cmd


def check_smoke_output(returncode: int, stdout: str, stderr: str) -> bool:
    combined = f"{stdout}\n{stderr}"
    if returncode != 0:
        return False
    if "SCRIPT ERROR" in combined or "ERROR:" in combined:
        return False
    return "OK: Paulista avenue drive" in stdout


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    ensure_lab_cache(force=False)
    ensure_car_model()
    ensure_bridge(force_build=args.build)
    build_project()
    if args.prepare:
        print(f"OK: projeto montado em {PROJECT}")
        return 0
    binary = godot_binary()
    cmd = build_command(binary, args)
    if not args.smoke:
        return subprocess.run(cmd, check=False).returncode
    proc = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if proc.stdout:
        sys.stdout.write(proc.stdout)
    if proc.stderr:
        sys.stderr.write(proc.stderr)
    return 0 if check_smoke_output(proc.returncode, proc.stdout, proc.stderr) else 1


if __name__ == "__main__":
    sys.exit(main())
