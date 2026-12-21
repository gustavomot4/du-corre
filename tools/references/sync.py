"""Biblioteca de leitura do Du Corre. Python 3.11+ e Git, sem instalar os projetos."""

import argparse
from dataclasses import dataclass
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
LIBRARY = HERE.parents[1] / "generated" / "references"


@dataclass(frozen=True)
class Source:
    group: str
    project: str
    revision: str
    license: str
    notices: list[str]
    purpose: str
    files: list[str]

    @property
    def name(self):
        return self.project.split("/")[1]

    @property
    def url(self):
        return f"https://github.com/{self.project}.git"

    def validate(self):
        part = r"[A-Za-z0-9][A-Za-z0-9_.-]*"
        if not re.fullmatch(part, self.group) or not re.fullmatch(f"{part}/{part}", self.project):
            raise ValueError(f"Grupo ou projeto inválido em {self.project}")
        if not re.fullmatch("[a-f0-9]{40}", self.revision):
            raise ValueError(f"Esperado SHA completo em {self.project}")
        if not self.license or not self.files or not self.notices or not self.purpose:
            raise ValueError(f"Ficha incompleta de {self.project}")
        for relative in self.notices + self.files:
            if not all(re.fullmatch(part, item) for item in relative.split("/")):
                raise ValueError(f"Caminho inválido em {self.project} ({relative})")


def catalog(path=HERE / "sources.toml"):
    with path.open("rb") as file:
        sources = [Source(**row) for row in tomllib.load(file)["repo"]]
    names = set()
    for source in sources:
        source.validate()
        key = source.name.casefold()
        if key in names:
            raise ValueError(f"Nome duplicado no catálogo ({source.name})")
        names.add(key)
    if not sources:
        raise ValueError("Catálogo vazio")
    return sources


def git(path, *args):
    # Não buscar objetos ausentes numa consulta local nem iniciar filtros de LFS.
    result = subprocess.run(
        ["git", "-C", str(path), *args],
        env={**os.environ, "GIT_LFS_SKIP_SMUDGE": "1", "GIT_TERMINAL_PROMPT": "0",
             "GIT_NO_LAZY_FETCH": "1", "GIT_OPTIONAL_LOCKS": "0"},
        capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300,
    )
    if result.returncode:
        raise ValueError(result.stderr.strip() or f"git {args[0]} falhou")
    return result.stdout.strip()


def verify(source, path):
    if not (path / ".git").is_dir():
        raise ValueError(f"Clone ausente ou pasta não reconhecida em {path}")
    if git(path, "config", "--get", "remote.origin.url") != source.url:
        raise ValueError("Origem diferente da registrada")
    head = git(path, "rev-parse", "HEAD")
    if head != source.revision:
        raise ValueError(f"Revisão local {head} difere de {source.revision}")
    if git(path, "status", "--porcelain", "--untracked-files=normal"):
        raise ValueError("Há alterações locais. Preserve-as antes de trocar a cópia")
    for relative in source.notices + source.files:
        file = path / relative
        if not file.resolve().is_relative_to(path.resolve()) or not file.is_file():
            raise ValueError(f"Arquivo ausente ou externo ({relative})")
    git(path, "ls-files", "--error-unmatch", "--", *source.notices, *source.files)


def sync(source, library, check_only=False):
    target = library / source.group / source.name
    if target.resolve() != library.resolve() / source.group / source.name:
        raise ValueError(f"Destino redirecionado em {target}")
    if target.exists() or check_only:
        verify(source, target)
        return "OK"

    # O destino final só aparece depois de verificar a cópia. Uma interrupção
    # ou atualização do manifesto nunca autoriza apagar edições de outra pessoa.
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target.parent) as scratch:
        path = Path(scratch) / "repo"
        path.mkdir()
        git(path, "init", "--quiet")
        git(path, "remote", "add", "origin", source.url)
        git(path, "fetch", "--quiet", "--no-tags", "--no-recurse-submodules",
            "--depth=1", "origin", source.revision)
        git(path, "checkout", "--quiet", "--detach", source.revision)
        verify(source, path)
        path.rename(target)
    return "BAIXADO"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--list", action="store_true", help="Exibir guia e caminhos sem precisar dos clones.")
    mode.add_argument("--check", action="store_true", help="Verificar cópias locais sem rede.")
    parser.add_argument("topics", nargs="*", help="Grupos ou nomes de projetos. Sem filtro inclui todos.")
    args = parser.parse_args(argv)
    try:
        sources = catalog()
    except (KeyError, TypeError, ValueError, OSError) as exc:
        parser.error(f"Falha em sources.toml ({exc})")
    wanted = {name.casefold() for name in args.topics}
    unknown = wanted - {key.casefold() for s in sources for key in (s.group, s.name)}
    if unknown:
        parser.error("Filtro desconhecido: " + ", ".join(sorted(unknown)))

    failed = total = 0
    for source in sources:
        if wanted and wanted.isdisjoint((source.group.casefold(), source.name.casefold())):
            continue
        total += 1
        label = f"{source.group}/{source.name} @ {source.revision[:12]}"
        if args.list:
            print(f"{label} ({source.license}) — {source.purpose}")
            print(f"  {LIBRARY / source.group / source.name}")
            for file in source.notices + source.files:
                print(f"    {file}")
            continue
        try:
            print(sync(source, LIBRARY, args.check), label, flush=True)
        except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
            print(f"FALHA {label} — {exc}", file=sys.stderr)
            failed += 1
    if not args.list:
        print(f"{total - failed}/{total} referências verificadas")
    return int(failed > 0)


if __name__ == "__main__":
    raise SystemExit(main())
