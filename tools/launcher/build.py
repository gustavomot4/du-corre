"""Monta uma instalação Windows a partir da main já sincronizada, fora da árvore de trabalho."""

import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib


HERE = Path(__file__).resolve().parent
GAME = Path("game")
EXE = Path("runtime/bin/Du Corre.exe")
RAW = ("paulista.osm", "centro.osm", "copernicus_s24_w047.tif")
TOOLS = Path("lab/tools")
# O gerador do mapa e o que ele embute ao compilar.
MAP_CODE = ("tools/osm-import", "game/crates/dc-world", "game/data/shops.toml",
            "game/godot/world/road_boards.gd")
# O que está nessas pastas e não entra no programa.
NOT_BUILT = re.compile(r"\.(md|py)$|/examples/|[/_]tests\.rs$")
FAILED = "failed.json"
MAP_READY = "map.json"
# Vezes que a mesma versão pode falhar antes de o iniciador desistir dela.
TRIES = 2
# O Windows encerrou o programa: sessão fechada, computador desligado ou Ctrl+C.
STOPPED = (0x40010004, 0xC000013A)


class MapRejected(Exception):
    """O mapa não passou no verificador. Refazer com os mesmos dados dá o mesmo mapa."""


def say(message):
    try:
        print(message, flush=True)
    except OSError:
        # Fecharam a janela do iniciador. O preparo termina sem ela.
        sys.stdout = open(os.devnull, "w", encoding="utf8")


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
    paths = ["game", "art/cars", "art/brand", "tools/loading"]
    trees = git("rev-parse", *["HEAD:" + p for p in paths]).splitlines()
    recipe = hashlib.sha256()
    for name in ("build.py", "windows.cfg"):
        recipe.update((HERE / name).read_bytes().replace(b"\r\n", b"\n"))
    return {"trees": trees, "map": digest(map_files()), "local": inputs(data),
            "recipe": recipe.hexdigest()}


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
    # O que a oficina vende para dentro de qualquer carro sai num arquivo só.
    meshes = ["common-cabin"]
    for car in catalog["car"]:
        name = "corca" if car["id"] == "hatch" else car["id"]
        parts = ("road", "street", "cabin", "kit") if car.get("for_sale", True) else ("road", "street")
        meshes += [f"{name}-{part}" for part in parts]
    for name in meshes:
        path = out / f"{name}.glb"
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


def map_files():
    """O que entra no mapa: o caminho e o conteúdo, como o Git os guarda."""
    lines = git("ls-tree", "-r", "HEAD", "--", *MAP_CODE).splitlines()
    files = {path: about for about, path in (line.split("\t") for line in lines)}
    return {path: about for path, about in files.items() if not NOT_BUILT.search(path)}


def digest(*parts):
    return hashlib.sha256(json.dumps(parts, sort_keys=True).encode()).hexdigest()


def content(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def map_areas(told):
    """A marca de cada área, que só muda quando muda algo de que ela é feita.

    `told` é a resposta de `osm-import inputs`. O que nenhuma área diz que lê conta
    para todas: na dúvida, o mapa é refeito.
    """
    contents = {path: content(path) for path in {p for area in told.values() for p in area["files"]}}
    common = {path: about for path, about in map_files().items() if path not in contents}
    return {name: digest(common, area["beside"], [[p, contents[p]] for p in area["files"]])
            for name, area in told.items()}


def world(folder, data, active, ready, installed):
    """Refaz só as áreas que mudaram. As outras vêm de `ready`, o mapa que uma
    tentativa anterior terminou nesta pasta, ou de `installed`, o da versão ativa."""
    say("Vendo o que mudou no mapa…")
    importer = Path("tools/osm-import")
    run("cargo", "build", "--locked", "--release", cwd=importer)
    program = importer / "target/release/osm-import.exe"
    raw = data / "world/raw"
    out = folder / "generated/world"
    out.mkdir(parents=True, exist_ok=True)
    left_out = []
    while True:
        # Uma área com defeito fica de fora, e as outras fecham a divisa com ela.
        options = ["--osm", ",".join(str(raw / name) for name in RAW[:2]), "--dem", raw / RAW[2],
                   *(["--without", ",".join(left_out)] if left_out else [])]
        areas = map_areas(tomllib.loads(
            subprocess.check_output([program, "inputs", *options], encoding="utf8")))
        for path in [p for p in out.iterdir() if p.is_dir()]:
            if path.name not in areas or ready.get(path.name) != areas[path.name]:
                shutil.rmtree(path)
        for name, mark in areas.items():
            if installed.get(name) == mark and not (out / name).exists():
                shutil.copytree(active / "generated/world" / name, out / name)
        missing = [name for name in areas if not (out / name).exists()]
        say(f"Refazendo {len(missing)} de {len(areas)} áreas do mapa. "
            "São uns 2 a 3 minutos por área…" if missing else "Conferindo o mapa…")
        run(program, "build", *options, "--world", out, "--missing", timeout=2 * 3600)
        ready = areas
        try:
            bad = failed_areas(program, out, active / "generated/world")
        except subprocess.CalledProcessError as error:
            if error.returncode in STOPPED:
                raise
            raise MapRejected("A primeira área não passou no verificador.") from error
        if not bad:
            return areas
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


def read_info(folder, name="version.json"):
    path = folder / name
    return json.loads(path.read_text("utf8")) if path.exists() else {}


def write_info(folder, info, name="version.json"):
    temp = folder / "version.tmp"
    temp.write_text(json.dumps(info, indent=2), "utf8")
    temp.replace(folder / name)


def alone(home):
    """Um preparo por vez: fechar o iniciador não encerra o que ele já começou."""
    lock = (home / "build.lock").open("a")
    if os.name == "nt":
        import msvcrt
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError:
            lock.close()
            raise SystemExit("Outra atualização está em andamento.") from None
    return lock


def clear(target):
    """Esvazia a pasta do preparo, menos o mapa que uma tentativa anterior terminou."""
    kept = (target / "generated/world").is_dir() and read_info(target, MAP_READY)
    stays = {".du-corre"} | ({MAP_READY, "generated"} if kept else set())
    paths = [p for p in target.iterdir() if p.name not in stays]
    if kept:
        paths += [p for p in (target / "generated").iterdir() if p.name != "world"]
    for path in paths:
        if path.is_dir():
            shutil.rmtree(path)
        else:
            path.unlink()
    return kept or {}


def remember(home, error, key, map_recipe):
    """Guarda a falha, para a próxima abertura não repetir um preparo que dá no mesmo."""
    if isinstance(error, MapRejected):
        write_info(home, {"map": map_recipe}, FAILED)
    elif getattr(error, "returncode", None) not in STOPPED:
        failed = read_info(home, FAILED)
        times = failed["times"] if failed.get("inputs") == key else 0
        write_info(home, {"inputs": key, "times": times + 1}, FAILED)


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
    map_key = [key["map"], [key["local"]["world/raw/" + name] for name in RAW]]
    # Um conserto no próprio preparo também merece outra tentativa.
    map_recipe = [map_key, key["recipe"]]
    failed = read_info(home, FAILED)
    if healthy and (failed.get("map") == map_recipe
                    or failed.get("inputs") == key and failed["times"] >= TRIES):
        raise SystemExit(f"A versão {revision[:7]} já falhou e nada mudou desde então. "
                         f"Para tentar de novo, apague {home / FAILED}")
    try:
        prepare(home, data, current, previous if healthy else {}, revision, key, map_key)
    except Exception as error:
        remember(home, error, key, map_recipe)
        raise
    (home / FAILED).unlink(missing_ok=True)
    say("Versão instalada · " + revision[:7])


def prepare(home, data, current, previous, revision, key, map_key):
    """Monta a versão nova na pasta livre e só no fim aponta para ela."""
    active = home / current
    slot = "B" if current == "A" else "A"
    # Nunca apagar uma pasta que não foi criada pelo atualizador.
    target = home / slot
    if target.exists():
        if not (target / ".du-corre").is_file() or target.resolve() != target:
            raise ValueError(target)
    else:
        target.mkdir()
        (target / ".du-corre").touch()
    ready = clear(target)
    installed = previous.get("areas", {})
    if ready.get("map") == map_key:
        say("Aproveitando o mapa que já estava pronto…")
        areas = ready["areas"]
    elif previous.get("map") == map_key:
        if ready:
            shutil.rmtree(target / "generated/world")
        shutil.copytree(active / "generated/world", target / "generated/world")
        areas = installed
    else:
        # Daqui até o fim da verificação, o que está na pasta não é um mapa pronto.
        (target / MAP_READY).unlink(missing_ok=True)
        areas = world(target, data, active, ready.get("areas", {}), installed)
        write_info(target, {"map": map_key, "areas": areas}, MAP_READY)
    car_key = git("rev-parse", "HEAD:art/cars", "HEAD:game/data/cars")
    if previous.get("cars") == car_key:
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
    kept = previous.get("film") == film_key
    if kept:
        shutil.copytree(active / "generated/loading", target / "generated/loading")
    recorded = export(target, data, kept)
    sizes = {p.relative_to(target).as_posix(): p.stat().st_size
             for root in ("runtime", "generated", "art")
             for p in (target / root).rglob("*") if p.is_file()}
    info = dict(revision=revision, inputs=key, map=map_key, areas=areas, cars=car_key,
                film=film_key if recorded else "", sizes=sizes)
    if not valid(target, info) or fingerprint(data) != key:
        raise RuntimeError("Os arquivos mudaram durante a atualização.")
    (target / MAP_READY).unlink(missing_ok=True)
    write_info(target, info)
    temp = home / "current.tmp"
    temp.write_text(slot, "utf8")
    temp.replace(home / "current.txt")


if __name__ == "__main__":
    HOME = Path(sys.argv[1]).resolve()
    LOCK = alone(HOME)
    build(HOME, Path(sys.argv[2]).resolve())
