"""Monta uma instalação Windows a partir da main já sincronizada, fora da árvore de trabalho."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib


HERE = Path(__file__).resolve().parent
GAME = Path("game")
EXE = Path("runtime/bin/Du Corre.exe")
RAW = ("paulista.osm", "centro.osm", "copernicus_s24_w047.tif")
TOOLS = Path("lab/tools")


def say(message):
    print(message, flush=True)


def git(*args):
    return subprocess.check_output(["git", *args], encoding="utf8").strip()


def run(*args, cwd=None, timeout=1800, env=None):
    print(">", *args, file=sys.stderr, flush=True)
    subprocess.run(args, cwd=cwd, check=True, timeout=timeout, env=env,
                   stdout=sys.stderr, stderr=sys.stderr)


def inputs(data):
    # Os arquivos locais são grandes. Só lemos seus metadados na abertura normal.
    files = [data / "world/raw" / name for name in RAW]
    files += sorted((data / "lab/materials").glob("*.jpg"))
    files += sorted((data / "music").glob("*.ogg"))
    files += list((data / "music").glob("songs.json"))
    files += [data / TOOLS / "templates/windows_release_x86_64.exe",
              data / TOOLS / "Godot_v4.8-stable_win64_console.exe",
              data / TOOLS / "Godot_v4.8-stable_win64.exe"]
    return {p.relative_to(data).as_posix(): [p.stat().st_size, p.stat().st_mtime_ns]
            for p in files}


def fingerprint(data):
    paths = ["game", "art/cars", "art/brand", "tools/osm-import", "tools/loading"]
    trees = git("rev-parse", *["HEAD:" + p for p in paths]).splitlines()
    recipe = hashlib.sha256()
    for name in ("build.py", "windows.cfg"):
        recipe.update((HERE / name).read_bytes().replace(b"\r\n", b"\n"))
    return {"trees": trees, "local": inputs(data), "recipe": recipe.hexdigest()}


def valid(folder, info):
    sizes = info.get("sizes", {})
    return EXE.as_posix() in sizes and all(
        (folder / name).is_file() and (folder / name).stat().st_size == size
        for name, size in sizes.items()
    )


def cars(folder):
    say("Montando os carros e as peças…")
    out = folder / "generated/lab"
    out.mkdir(parents=True)
    run("node", "art/cars/coachwork/build.cjs", f"--out={out}")
    catalog = tomllib.loads(Path("game/data/cars/showroom.toml").read_text("utf8"))
    for car in catalog["car"]:
        name = "corca" if car["id"] == "hatch" else car["id"]
        parts = ("road", "street", "cabin", "kit") if car.get("for_sale", True) else ("road", "street")
        for part in parts:
            path = out / f"{name}-{part}.glb"
            with path.open("rb") as mesh:
                if mesh.read(4) != b"glTF":
                    raise ValueError(path)


def check_world(program, out, previous):
    try:
        run(program, "verify", "--out", out)
    except subprocess.CalledProcessError as error:
        # A Paulista instalada já tem três pendências geométricas documentadas.
        # Só reutilizamos esse mapa se cada arquivo gerado for idêntico ao anterior.
        files = [p for p in out.rglob("*") if p.is_file()]
        if error.returncode != 1 or not (out / "world.toml").is_file():
            raise
        old_files = {p.relative_to(previous) for p in previous.rglob("*") if p.is_file()}
        # Uma instalação antiga pode conter blocos que saíram do manifesto.
        extra = old_files - {p.relative_to(out) for p in files}
        if extra:
            manifest = tomllib.loads((out / "world.toml").read_text("utf8"))
            required = {Path(f"blocks/{x}_{z}.dcb") for x, z in manifest["blocks"]}
            if any(p.parent != Path("blocks") or p.suffix != ".dcb" or p in required
                   for p in extra):
                raise
        for path in files:
            old = previous / path.relative_to(out)
            if not old.is_file() or old.read_bytes() != path.read_bytes():
                raise
        say("Mapa idêntico ao instalado. Mantendo…")


def failed_areas(program, out, previous):
    """As áreas que não passaram no verificador. A primeira não pode faltar."""
    areas = tomllib.loads((out / "city.toml").read_text("utf8"))["areas"]
    bad = []
    for area in areas:
        try:
            check_world(program, out / area, previous / area)
        except (OSError, subprocess.SubprocessError):
            if area == areas[0]:
                raise
            bad.append(area)
    if not bad and len(areas) > 1:
        try:
            run(program, "verify", "--borders", "--world", out)
        except subprocess.CalledProcessError:
            bad = areas[1:]
    return bad


def world(folder, data, active):
    say("Construindo e verificando a cidade. Leva alguns minutos…")
    importer = Path("tools/osm-import")
    run("cargo", "build", "--locked", "--release", cwd=importer)
    program = importer / "target/release/osm-import.exe"
    raw = data / "world/raw"
    out = folder / "generated/world"
    left_out = []
    while True:
        # Uma área com defeito fica de fora, e as outras fecham a divisa com ela.
        run(program, "build", "--osm", ",".join(str(raw / name) for name in RAW[:2]),
            "--dem", raw / RAW[2], "--world", out,
            *(["--without", ",".join(left_out)] if left_out else []),
            timeout=2 * 3600)
        bad = failed_areas(program, out, active / "generated/world")
        if not bad:
            return
        say("Ficou de fora por um defeito no mapa: " + ", ".join(bad))
        left_out += bad
        for area in bad:
            shutil.rmtree(out / area)


def assets(folder, data):
    say("Preparando a marca, as ruas e a trilha…")
    run(sys.executable, "-c", "from art.brand.gerar import fonte; fonte()")
    dest = folder / "generated"
    for path in ("generated/fonts/dc-vao.ttf", "art/brand/logo-noite.svg",
                 "art/brand/fonts/archivo-latin-standard-normal.woff2"):
        (folder / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, folder / path)
    shutil.copytree(data / "lab/materials", dest / "lab/materials")
    music = dest / "music"
    music.mkdir()
    listing = data / "music/songs.json"
    if listing.exists():
        shutil.copy2(listing, music)
        for song in json.loads(listing.read_text("utf8")):
            shutil.copy2(listing.parent / (song["id"] + ".ogg"), music)


def godot(program, folder, name, *args, ok=False):
    log = folder / (name + ".log")
    # O teste da versão exportada não deve ler a carreira nem os ajustes pessoais.
    profile = folder / "test-profile"
    profile.mkdir(exist_ok=True)
    run(program, "--headless", "--log-file", log, *args, timeout=300,
        cwd=program.parent, env=dict(os.environ, APPDATA=str(profile)))
    output = log.read_text("utf8", errors="replace")
    if "ERROR:" in output or (ok and "OK: " not in output):
        raise RuntimeError(f"Falha na verificação de {name}. Consulte {log}")


def record(editor, stage, folder):
    """Grava o filme da tela de carregamento. Sem ele o jogo abre com a cortina simples."""
    say("Gravando a tela de carregamento. Uma janela com os carros fica aberta por alguns minutos…")
    out = folder / "generated/loading"
    try:
        run(sys.executable, "tools/loading/make.py", "--godot", editor, "--project", stage,
            "--out", out, env=dict(os.environ, APPDATA=str(folder / "test-profile")))
    except (OSError, subprocess.SubprocessError) as error:
        print(error, file=sys.stderr, flush=True)
        shutil.rmtree(out, ignore_errors=True)
        say("A gravação falhou. O jogo segue com a cortina simples.")
        return False
    return True


def export(folder, data, film):
    say("Compilando o jogo em Rust…")
    run("cargo", "build", "--locked", "--release", "-p", "dc-bridge", cwd=GAME)
    stage = folder / "game/godot"
    shutil.copytree(GAME / "godot", stage, ignore=shutil.ignore_patterns(".godot"))
    shutil.copy2(GAME / "target/release/dc_bridge.dll", stage)
    extension = stage / "dc.gdextension"
    text = extension.read_text("utf8")
    for mode in ("debug", "release"):
        text = text.replace(f"res://../target/{mode}/dc_bridge.dll", "res://dc_bridge.dll")
    extension.write_text(text, "utf8")
    template = data / TOOLS / "templates/windows_release_x86_64.exe"
    preset = (HERE / "windows.cfg").read_text("utf8").replace("@TEMPLATE@", template.as_posix())
    (stage / "export_presets.cfg").write_text(preset, "utf8")
    editor = data / TOOLS / "Godot_v4.8-stable_win64_console.exe"
    say("Verificando o menu e a garagem…")
    godot(editor, folder, "import", "--path", stage, "--import")
    godot(editor, folder, "title", "--path", stage, "--fixed-fps", "120",
          "--script", "res://tests/title.gd", ok=True)
    recorded = film or record(editor, stage, folder)
    say("Exportando e testando o executável…")
    exe = folder / EXE
    exe.parent.mkdir(parents=True)
    godot(editor, folder, "export", "--path", stage, "--export-release", "Windows Desktop", exe)
    for path in (exe, exe.with_suffix(".pck"), exe.parent / "dc_bridge.dll"):
        if not path.stat().st_size:
            raise ValueError(path)
    godot(exe, folder, "start", "--quit-after", "10")
    shutil.rmtree(stage.parent)
    shutil.rmtree(folder / "test-profile")
    return recorded


def read_info(folder):
    path = folder / "version.json"
    return json.loads(path.read_text("utf8")) if path.exists() else {}


def write_info(folder, info):
    temp = folder / "version.tmp"
    temp.write_text(json.dumps(info, indent=2), "utf8")
    temp.replace(folder / "version.json")


def build(home, data):
    pointer = home / "current.txt"
    current = pointer.read_text("utf8").strip() if pointer.exists() else ""
    if current not in ("", "A", "B"):
        raise ValueError(pointer)
    active = home / current
    previous = read_info(active)
    revision = git("rev-parse", "HEAD")
    key = fingerprint(data)
    healthy = valid(active, previous)
    if healthy and previous["inputs"] == key:
        if previous["revision"] != revision:
            write_info(active, dict(previous, revision=revision))
        say("Tudo em dia · " + revision[:7])
        return
    slot = "B" if current == "A" else "A"
    # Nunca apagar uma pasta que não foi criada pelo atualizador.
    target = home / slot
    if target.exists():
        if not (target / ".du-corre").is_file() or target.resolve() != target:
            raise ValueError(target)
        shutil.rmtree(target)
    target.mkdir()
    (target / ".du-corre").touch()
    map_key = [git("rev-parse", "HEAD:tools/osm-import", "HEAD:game/crates/dc-world"),
               [key["local"]["world/raw/" + name] for name in RAW]]
    if healthy and previous.get("map") == map_key:
        shutil.copytree(active / "generated/world", target / "generated/world")
    else:
        world(target, data, active)
    car_key = git("rev-parse", "HEAD:art/cars", "HEAD:game/data/cars")
    if healthy and previous.get("cars") == car_key:
        lab = target / "generated/lab"
        lab.mkdir(parents=True)
        for mesh in (active / "generated/lab").glob("*.glb"):
            shutil.copy2(mesh, lab)
    else:
        cars(target)
    assets(target, data)
    # Uma peça ou um carro novo não pede outra gravação, que leva alguns minutos.
    film_key = git("rev-parse", "HEAD:tools/loading", "HEAD:game/godot/loading",
                   "HEAD:game/crates/dc-audio")
    kept = healthy and previous.get("film") == film_key
    if kept:
        shutil.copytree(active / "generated/loading", target / "generated/loading")
    recorded = export(target, data, kept)
    sizes = {p.relative_to(target).as_posix(): p.stat().st_size
             for root in ("runtime", "generated", "art")
             for p in (target / root).rglob("*") if p.is_file()}
    info = dict(revision=revision, inputs=key, map=map_key, cars=car_key,
                film=film_key if recorded else "", sizes=sizes)
    if not valid(target, info) or fingerprint(data) != key:
        raise RuntimeError("Os arquivos mudaram durante a atualização.")
    write_info(target, info)
    temp = home / "current.tmp"
    temp.write_text(slot, "utf8")
    temp.replace(pointer)
    say("Versão instalada · " + revision[:7])


if __name__ == "__main__":
    build(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
