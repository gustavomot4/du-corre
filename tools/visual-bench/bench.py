#!/usr/bin/env python3
"""Capture half of the visual bench: runs the lab scene through a thin adapter
in a throwaway Godot project and records per-frame timings (stdlib only)."""
import argparse
import hashlib
import importlib.util
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LAB = ROOT / "art/lab"
CACHE = ROOT / "generated/lab"
BENCH_ROOT = ROOT / "generated/visual-bench"
# Deeper than art/lab, so the lab's own relative cache path does not resolve here;
# the adapter always passes the absolute cache= argument instead.
PROJECT = BENCH_ROOT / "project"
USERDIR_NOTE = BENCH_ROOT / "userdir.txt"
LAB_FILES = ("lab.gd", "lab.tscn", "wet.gdshader", "drainage.gd")
ADAPTER_FILES = ("bench.gd", "bench.tscn")
# The drivable avenue is another project: the lab scenes plus the game's car.
DRIVE_PROJECT = BENCH_ROOT / "drive"
DRIVE_FILES = (*ADAPTER_FILES, "bench_drive.gd")
DRIVE_SCENE = "res://night.tscn"
# The generated city is the game itself, opened by the bench.
CITY_PROJECT = BENCH_ROOT / "city"
CITY_FILES = (*ADAPTER_FILES, "bench_city.gd")
CITY_MAP = ROOT / "generated/world/paulista"
CITY_STREETS = {"paulista": "Avenida Paulista", "augusta": "Rua Augusta"}
GAME = ROOT / "game"
RESERVED = ("project", "drive", "city")
PROJECT_NAME = "Du Corre | visual-bench"
WIDTH, HEIGHT = 1920, 1080
SCENARIO = re.compile(r"^(chase|street|shop|tour|drive|paulista|augusta)-(rain|dry)(?:-s(\d{1,3}))?$")
DEFAULTS = {"quick": (2.0, 1, 8.0), "real": (10.0, 3, 60.0)}
OBSERVED_KEYS = ("display_driver", "rendering_driver", "rendering_method", "adapter_name",
                 "adapter_vendor", "api_version", "godot_version", "window_size", "viewport_size",
                 "window_mode", "vsync_mode", "scale_3d", "focus_lost_count", "rain_emitting",
                 "wetness", "tour_starts")
PHASE_KEYS = ("engine_to_adapter_ready", "scene_build", "first_frame", "warmup", "measure")
MEMORY_KEYS = ("video_mem_used", "texture_mem_used", "buffer_mem_used", "static_mem")
UNAVAILABLE = "indisponível"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def godot_binary():
    if os.getenv("GODOT"):
        return os.environ["GODOT"]
    return str(CACHE / "tools/Godot_v4.8-stable_win64_console.exe")


def parse_scenario(name):
    m = SCENARIO.match(name)
    if not m:
        raise ValueError(f"Cenário inválido: {name!r}. Use "
                         "<chase|street|shop|tour|drive|paulista|augusta>-<rain|dry>[-s<pct>].")
    camera, weather, pct = m.groups()
    scale = 1.0
    if pct is not None:
        scale = int(pct) / 100.0
        if not 0.25 <= scale <= 2.0:
            raise ValueError(f"Escala fora do intervalo 25..200 em {name!r}.")
    return {"view": "chase" if camera == "tour" else camera, "tour": camera == "tour",
            "project": "drive" if camera == "drive" else "city" if camera in CITY_STREETS else "lab",
            "rain": weather == "rain", "scale_3d": scale}


def lab_project_godot():
    """Copy the lab's [display] and [rendering] sections untouched; only the bench
    overrides change, so rendering cost matches what the artist sees."""
    sections, current = {}, None
    for line in (LAB / "project.godot").read_text(encoding="utf-8").splitlines():
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            current = stripped[1:-1]
            sections.setdefault(current, [])
        elif current is not None and stripped:
            sections[current].append(line)
    display = [l for l in sections.get("display", []) if not l.strip().startswith("window/vsync/vsync_mode=")]
    display.append("window/vsync/vsync_mode=0")
    # Godot 4.8 has no --borderless flag (it is silently ignored), and a titled
    # 1920x1080 window gets clamped to ~1920x1061 with a 1853x1043 render target.
    display = [l for l in display if not l.strip().startswith("window/size/borderless=")]
    display.append("window/size/borderless=true")
    out = ["config_version=5", "", "[application]", "",
           f'config/name="{PROJECT_NAME}"', 'run/main_scene="res://bench.tscn"', "",
           "[display]", "", *display, "", "[rendering]", "", *sections.get("rendering", []), ""]
    return "\n".join(out)


def build_project():
    PROJECT.mkdir(parents=True, exist_ok=True)
    # Keep .godot/ so a warm run really reuses the import and shader caches.
    for entry in PROJECT.iterdir():
        if entry.name == ".godot":
            continue
        if entry.is_dir():
            shutil.rmtree(entry)
        else:
            entry.unlink()
    copied = {}
    for name in LAB_FILES:
        shutil.copyfile(LAB / name, PROJECT / name)
        copied[name] = sha256(PROJECT / name)
    for name in ADAPTER_FILES:
        shutil.copyfile(HERE / "adapter" / name, PROJECT / name)
        copied[name] = sha256(PROJECT / name)
    (PROJECT / "project.godot").write_text(lab_project_godot(), encoding="utf-8", newline="\n")
    copied["project.godot (gerado)"] = sha256(PROJECT / "project.godot")
    return copied


def import_project(project):
    """The very first import of a project with the bridge may crash on the way
    out; the second one tells whether something is really wrong."""
    command = [godot_binary(), "--headless", "--path", project.as_posix(), "--import"]
    if subprocess.run(command, capture_output=True, timeout=180).returncode != 0:
        subprocess.run(command, check=True, capture_output=True, timeout=180)


def build_drive_project():
    """The avenue as `tools/avenue-drive` builds it, opened by the bench instead.
    The bridge is the optimised one: a debug build would measure rustc, not the game."""
    spec = importlib.util.spec_from_file_location("avenue", ROOT / "tools/avenue-drive/run.py")
    avenue = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(avenue)
    subprocess.run(["cargo", "build", "--release", "-p", "dc-bridge"], cwd=avenue.GAME, check=True)
    avenue.PROJECT = DRIVE_PROJECT
    copied = {}
    names = avenue.build_project()
    for name in DRIVE_FILES:
        shutil.copyfile(HERE / "adapter" / name, DRIVE_PROJECT / name)
        names.append(name)
    library = DRIVE_PROJECT / "dc.gdextension"
    library.write_text(library.read_text(encoding="utf-8").replace("/debug/", "/release/"),
                       encoding="utf-8", newline="\n")
    settings = DRIVE_PROJECT / "project.godot"
    lines = [l for l in settings.read_text(encoding="utf-8").splitlines()
             if not l.startswith(("window/vsync/vsync_mode=", "window/size/borderless=", "config/name="))]
    text = "\n".join(lines).replace("res://avenue_drive.tscn", "res://bench.tscn")
    text = text.replace("[application]\n", f'[application]\n\nconfig/name="{PROJECT_NAME}"')
    text = text.replace("[display]\n", "[display]\n\nwindow/vsync/vsync_mode=0\nwindow/size/borderless=true")
    settings.write_text(text + "\n", encoding="utf-8", newline="\n")
    for name in (*names, "project.godot", "dc.gdextension"):
        copied[name] = sha256(DRIVE_PROJECT / name)
    copied["dc-bridge (release)"] = sha256(avenue.bridge_library("release"))
    import_project(DRIVE_PROJECT)
    return copied


def build_city_project():
    """The game as it is, with the optimised bridge and the bench as main scene."""
    if not (CITY_MAP / "world.toml").is_file():
        raise SystemExit(f"Falta o mapa em {CITY_MAP}. Gere com tools/osm-import.")
    subprocess.run(["cargo", "build", "--release", "-p", "dc-bridge"], cwd=GAME, check=True)
    CITY_PROJECT.mkdir(parents=True, exist_ok=True)
    # Keep .godot/ so a warm run really reuses the import and shader caches.
    for entry in CITY_PROJECT.iterdir():
        if entry.name == ".godot":
            continue
        if entry.is_dir():
            shutil.rmtree(entry)
        else:
            entry.unlink()
    shutil.copytree(GAME / "godot", CITY_PROJECT, dirs_exist_ok=True,
                    ignore=shutil.ignore_patterns(".godot", "tests"))
    for name in CITY_FILES:
        shutil.copyfile(HERE / "adapter" / name, CITY_PROJECT / name)
    library = CITY_PROJECT / "dc.gdextension"
    text = library.read_text(encoding="utf-8").replace("/debug/", "/release/")
    library.write_text(text.replace("res://../target", "res://../../../game/target"),
                       encoding="utf-8", newline="\n")
    settings = CITY_PROJECT / "project.godot"
    text = settings.read_text(encoding="utf-8")
    text = re.sub(r'^config/name=.*$', f'config/name="{PROJECT_NAME}"', text, flags=re.M)
    text = re.sub(r'^run/main_scene=.*$', 'run/main_scene="res://bench.tscn"', text, flags=re.M)
    text += "\n[display]\n\nwindow/vsync/vsync_mode=0\nwindow/size/borderless=true\n"
    settings.write_text(text, encoding="utf-8", newline="\n")
    copied = {p.relative_to(CITY_PROJECT).as_posix(): sha256(p)
              for p in sorted(CITY_PROJECT.rglob("*")) if p.is_file() and ".godot" not in p.parts}
    copied["mapa: world.toml"] = sha256(CITY_MAP / "world.toml")
    copied["mapa: streets.bin"] = sha256(CITY_MAP / "streets.bin")
    import_project(CITY_PROJECT)
    return copied


def default_userdir():
    # Godot swaps characters that are invalid in folder names; "|" becomes "-".
    folder = re.sub(r'[\\/:*?"<>|]', "-", PROJECT_NAME)
    if sys.platform == "win32":
        base = Path(os.environ.get("APPDATA", "")) / "Godot/app_userdata"
    elif sys.platform == "darwin":
        base = Path.home() / "Library/Application Support/Godot/app_userdata"
    else:
        base = Path(os.environ.get("XDG_DATA_HOME", Path.home() / ".local/share")) / "godot/app_userdata"
    return base / folder


def bench_userdir():
    if USERDIR_NOTE.is_file():
        noted = Path(USERDIR_NOTE.read_text(encoding="utf-8").strip())
        if noted.name == default_userdir().name:
            return noted
    return default_userdir()


def clear_shader_cache():
    """Delete only the bench project's own shader and pipeline caches. The lab's
    user data and the GPU driver's cache are deliberately left alone."""
    deleted = []
    userdir = bench_userdir()
    if userdir.name != default_userdir().name or "app_userdata" not in userdir.parts:
        raise RuntimeError(f"Pasta de dados inesperada, nada apagado: {userdir}")
    targets = [PROJECT / ".godot/shader_cache", userdir / "shader_cache"]
    vk = userdir / "vulkan"
    if vk.is_dir():
        targets += sorted(vk.glob("pipelines.*.cache"))
    for target in targets:
        if target.is_dir():
            shutil.rmtree(target)
            deleted.append(target.as_posix())
        elif target.is_file():
            target.unlink()
            deleted.append(target.as_posix())
    return deleted


def powershell_json(script):
    try:
        out = subprocess.run(["powershell", "-NoProfile", "-NonInteractive", "-Command", script],
                             capture_output=True, timeout=60, check=True)
        return json.loads(out.stdout.decode("utf-8", "replace") or "null")
    except (OSError, subprocess.SubprocessError, ValueError):
        return None


def as_list(value):
    if value is None:
        return []
    return value if isinstance(value, list) else [value]


def host_info():
    info = {"os": platform.platform(), "cpu": platform.processor() or UNAVAILABLE, "ram_bytes": None,
            "controllers": []}
    if sys.platform != "win32":
        return info
    data = powershell_json(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8;"
        "$v=@(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion,CurrentRefreshRate,"
        "CurrentHorizontalResolution,CurrentVerticalResolution);"
        "$p=@(Get-CimInstance Win32_Processor | Select-Object Name);"
        "$c=Get-CimInstance Win32_ComputerSystem | Select-Object TotalPhysicalMemory;"
        "ConvertTo-Json -Depth 4 -Compress @{v=$v;p=$p;c=$c}")
    if not isinstance(data, dict):
        return info
    cpus = [p.get("Name", "").strip() for p in as_list(data.get("p")) if isinstance(p, dict)]
    if cpus and cpus[0]:
        info["cpu"] = cpus[0]
    ram = (data.get("c") or {}).get("TotalPhysicalMemory")
    info["ram_bytes"] = int(ram) if ram else None
    info["controllers"] = [v for v in as_list(data.get("v")) if isinstance(v, dict)]
    return info


def host_for_round(host, adapter_name):
    controllers = host["controllers"]
    pick = next((c for c in controllers if adapter_name and (c.get("Name") or "").strip().lower()
                 == str(adapter_name).strip().lower()), None)
    if pick is None:
        pick = next((c for c in controllers if c.get("CurrentHorizontalResolution")), None)
    out = {"os": host["os"], "cpu": host["cpu"], "ram_bytes": host["ram_bytes"],
           "gpu": UNAVAILABLE, "gpu_driver": UNAVAILABLE, "display_refresh_hz": None,
           "display_resolution": None}
    if pick:
        out["gpu"] = (pick.get("Name") or UNAVAILABLE).strip()
        out["gpu_driver"] = pick.get("DriverVersion") or UNAVAILABLE
        out["display_refresh_hz"] = pick.get("CurrentRefreshRate") or None
        w, h = pick.get("CurrentHorizontalResolution"), pick.get("CurrentVerticalResolution")
        out["display_resolution"] = [w, h] if w and h else None
    return out


def git_info():
    def git(*args):
        return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, check=True).stdout
    try:
        revision = git("rev-parse", "HEAD").decode().strip()
        raw = git("status", "--porcelain=v1", "-uall", "-z").decode("utf-8", "replace")
    except (OSError, subprocess.SubprocessError):
        return {"revision": UNAVAILABLE, "dirty": []}
    dirty, parts, i = [], raw.split("\0"), 0
    while i < len(parts):
        entry = parts[i]
        i += 1
        if len(entry) < 4:
            continue
        status, path = entry[:2], entry[3:]
        if status[0] in "RC":
            i += 1  # -z puts the rename source in the next field.
        full = ROOT / path
        dirty.append({"path": path, "status": status, "sha256": sha256(full) if full.is_file() else None})
    return {"revision": revision, "dirty": dirty}


def run_round(binary, rodada_dir, scenario, rnd, args, mode, host, git, copied):
    spec = parse_scenario(scenario)
    tag = f"{scenario}-r{rnd}"
    deleted = clear_shader_cache() if args.shader_cache == "cold" else []
    adapter_json = rodada_dir / f"{tag}-adapter.json"
    if adapter_json.exists():
        adapter_json.unlink()
    project = {"lab": PROJECT, "drive": DRIVE_PROJECT, "city": CITY_PROJECT}[spec["project"]]
    command = [binary, "--path", project.as_posix(), "--resolution", f"{WIDTH}x{HEIGHT}",
               "--position", "0,0", "--disable-vsync", "--max-fps", "0",
               # Sound is mixed as usual but goes nowhere, so rounds can run at night.
               "--audio-driver", "Dummy",
               "--delta-smoothing", "disable", "--log-file", (rodada_dir / f"{tag}-godot.log").as_posix(),
               "--", spec["view"], f"out={rodada_dir.as_posix()}", f"tag={tag}",
               f"cache={CACHE.as_posix()}/", f"warmup={args.warmup:g}", f"duration={args.duration:g}",
               f"rain={int(spec['rain'])}", f"tour={int(spec['tour'])}", f"scale={spec['scale_3d']:g}"]
    if spec["project"] == "drive":
        command += ["drive=res://avenue_drive.tscn", "driver=res://bench_drive.gd", f"scene={DRIVE_SCENE}",
                    "version=night", f"surface={'wet' if spec['rain'] else 'dry'}"]
    elif spec["project"] == "city":
        command += ["drive=res://world/paulista.tscn", "driver=res://bench_city.gd",
                    f"map={CITY_MAP.as_posix()}", f"route={CITY_STREETS[scenario.split('-')[0]]}",
                    f"weather={'wet' if spec['rain'] else 'dry'}"]
    print(f"[{tag}] Godot em execução ({args.warmup:g} s de aquecimento + {args.duration:g} s)...", flush=True)
    errors = []
    try:
        proc = subprocess.run(command, capture_output=True, timeout=args.warmup + args.duration + 180)
        exit_code = proc.returncode
        stderr = proc.stderr.decode("utf-8", "replace")
    except subprocess.TimeoutExpired as exc:
        exit_code = -1
        stderr = (exc.stderr or b"").decode("utf-8", "replace")
        errors.append("Tempo esgotado: o Godot não terminou a rodada.")
    errors = [l.strip() for l in stderr.splitlines() if "ERROR" in l] + errors

    adapter = {}
    if adapter_json.is_file():
        adapter = json.loads(adapter_json.read_text(encoding="utf-8"))
        adapter_json.unlink()
    else:
        errors.append("O adaptador não gravou seus resultados.")
    if adapter.get("interrupted"):
        errors.append("Rodada interrompida antes do fim da medição (Esc, janela fechada ou queda do motor).")
    if adapter.get("user_data_dir"):
        USERDIR_NOTE.write_text(adapter["user_data_dir"], encoding="utf-8")
    observed = {k: (adapter.get("observed") or {}).get(k) for k in OBSERVED_KEYS}
    meta = {
        "schema": 1, "rodada": rodada_dir.name, "scenario": scenario, "round": rnd, "mode": mode,
        "requested": {"width": WIDTH, "height": HEIGHT, "vsync": False, "max_fps": 0,
                      "scale_3d": spec["scale_3d"], "view": spec["view"], "tour": spec["tour"],
                      "rain": spec["rain"], "warmup_s": args.warmup, "duration_s": args.duration,
                      "shader_cache": args.shader_cache},
        "observed": observed,
        "phases_ms": {k: (adapter.get("phases_ms") or {}).get(k) for k in PHASE_KEYS},
        "memory_bytes": {k: (adapter.get("memory_bytes") or {}).get(k) for k in MEMORY_KEYS},
        "host": host_for_round(host, observed.get("adapter_name")),
        "git": git,
        "copied_files": copied,
        "command": command,
        "exit_code": exit_code,
        "engine_errors": errors,
        "shader_cache_deleted": deleted,
    }
    (rodada_dir / f"{tag}-meta.json").write_text(json.dumps(meta, indent=2, ensure_ascii=False),
                                                encoding="utf-8")
    rows = adapter.get("rows", {})
    print(f"[{tag}] código {exit_code}, {rows.get('measure', 0)} quadros medidos, "
          f"{len(errors)} erro(s) do motor.", flush=True)
    return exit_code == 0 and not errors


def main():
    parser = argparse.ArgumentParser(description="Bancada de tempo de quadro da Noite Paulista.")
    parser.add_argument("--rodada", required=True)
    parser.add_argument("--quick", action="store_true", help="validação curta, não é medição")
    parser.add_argument("--scenarios", default="chase-rain")
    parser.add_argument("--rounds", type=int)
    parser.add_argument("--warmup", type=float)
    parser.add_argument("--duration", type=float)
    parser.add_argument("--shader-cache", choices=("warm", "cold"), default="warm")
    parser.add_argument("--force", action="store_true")
    args = parser.parse_args()

    mode = "quick" if args.quick else "real"
    warmup, rounds, duration = DEFAULTS[mode]
    args.warmup = warmup if args.warmup is None else args.warmup
    args.rounds = rounds if args.rounds is None else args.rounds
    args.duration = duration if args.duration is None else args.duration
    if args.rounds < 1 or args.warmup < 0 or args.duration <= 0:
        parser.error("Use --rounds >= 1, --warmup >= 0 e --duration > 0.")
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", args.rodada) or args.rodada in RESERVED:
        parser.error("Nome de rodada inválido ou reservado (project, drive e city).")
    scenarios = [s.strip() for s in args.scenarios.split(",") if s.strip()]
    try:
        for s in scenarios:
            parse_scenario(s)
    except ValueError as exc:
        parser.error(str(exc))
    if not scenarios or len(set(scenarios)) != len(scenarios):
        parser.error("Informe cenários distintos.")

    rodada_dir = BENCH_ROOT / args.rodada
    if rodada_dir.exists():
        if not args.force:
            parser.error(f"A rodada {rodada_dir} já existe. Use --force para substituir.")
        shutil.rmtree(rodada_dir)
    rodada_dir.mkdir(parents=True)

    subprocess.run([sys.executable, str(LAB / "run.py"), "--prepare"], check=True)
    binary = godot_binary()
    builders = {"lab": build_project, "drive": build_drive_project, "city": build_city_project}
    copies = {kind: builders[kind]() for kind in sorted({parse_scenario(s)["project"] for s in scenarios})}
    host = host_info()
    git = git_info()
    manifest = {"schema": 1, "rodada": args.rodada, "mode": mode, "scenarios": scenarios,
                "rounds": args.rounds, "warmup_s": args.warmup, "duration_s": args.duration,
                "shader_cache": args.shader_cache, "requested_resolution": [WIDTH, HEIGHT],
                "command": sys.argv}
    (rodada_dir / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False),
                                              encoding="utf-8")
    ok = True
    # Rounds outermost so a slow thermal or background drift spreads across scenarios.
    for rnd in range(1, args.rounds + 1):
        for scenario in scenarios:
            copied = copies[parse_scenario(scenario)["project"]]
            ok = run_round(binary, rodada_dir, scenario, rnd, args, mode, host, git, copied) and ok

    report = HERE / "report.py"
    if report.is_file():
        return subprocess.run([sys.executable, str(report), str(rodada_dir)]).returncode
    print("report.py ausente; dados em", rodada_dir)
    return 0 if ok else 2


if __name__ == "__main__":
    sys.exit(main())
