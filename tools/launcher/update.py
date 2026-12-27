"""Sincroniza apenas o clone privado. O jogo instalado continua disponível sem rede."""

from datetime import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import traceback


REMOTE = "https://github.com/gustavomot4/du-corre.git"


def sync(source, log):
    def git(*args, timeout=30):
        return subprocess.check_output(
            ["git", *args], cwd=source, stderr=log, timeout=timeout,
            encoding="utf8", env=dict(os.environ, GIT_TERMINAL_PROMPT="0", GCM_INTERACTIVE="never")
        ).strip()

    if git("remote", "get-url", "origin") != REMOTE:
        raise RuntimeError("Origem inesperada.")
    if git("branch", "--show-current") != "main" or git("status", "--porcelain"):
        raise RuntimeError("Há alterações no clone do iniciador.")
    git("fetch", "--no-tags", "origin", "refs/heads/main:refs/remotes/origin/main", timeout=20)
    revision = git("rev-parse", "refs/remotes/origin/main")
    git("merge-base", "--is-ancestor", "HEAD", revision)
    git("merge", "--ff-only", revision)
    return revision


def update(home):
    source = home / "source"
    settings = json.loads((home / "launcher.json").read_text("utf8"))
    os.environ["PATH"] = os.pathsep.join(settings["paths"] + [os.environ["PATH"]])
    os.environ.pop("CARGO_TARGET_DIR", None)
    os.environ["PYTHONDONTWRITEBYTECODE"] = "1"
    log_path = home / "update.log"
    if log_path.exists() and log_path.stat().st_size > 4_000_000:
        log_path.replace(home / "previous.log")
    with log_path.open("a", encoding="utf8") as log:
        print(datetime.now().isoformat(), file=log, flush=True)
        try:
            print("Conferindo a versão no GitHub…", flush=True)
            revision = sync(source, log)
            print("main", revision, file=log, flush=True)
            subprocess.run(
                [sys.executable, "-X", "utf8", "tools/launcher/build.py", home, settings["data"]],
                cwd=source, stderr=log, check=True,
            )
        except Exception:
            traceback.print_exc(file=log)
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(update(Path(__file__).resolve().parent))
