"""Testes locais do iniciador. Git e pastas temporárias, sem GitHub nem GPU."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import build
import update


class LauncherTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.home = Path(temp.name).resolve()

    def test_sync_only_advances_clean_main(self):
        remote = self.home / "remote"
        source = self.home / "source"

        def git(*args):
            return subprocess.check_output(["git", *args], cwd=self.home)

        def commit(value):
            (remote / "car").write_text(value)
            git("-C", remote, "add", "car")
            git("-C", remote, "-c", "user.name=Test", "-c", "user.email=test@example.org",
                "commit", "-m", value)

        git("init", "-b", "main", remote)
        commit("old")
        git("clone", remote.as_posix(), source)
        commit("new")
        with patch.object(update, "REMOTE", remote.as_posix()):
            update.sync(source, subprocess.DEVNULL)
            self.assertEqual((source / "car").read_text(), "new")
            (source / "car").write_text("local")
            with self.assertRaises(RuntimeError):
                update.sync(source, subprocess.DEVNULL)
            self.assertEqual((source / "car").read_text(), "local")
        with self.assertRaisesRegex(RuntimeError, "Origem"):
            update.sync(source, subprocess.DEVNULL)

    def test_failed_build_keeps_active_version_and_next_open_retries(self):
        pointer = self.home / "current.txt"
        key = {"local": {"world/raw/" + name: [1, 1] for name in build.RAW}}

        def fake_export(folder, data, film):
            (folder / build.EXE).parent.mkdir(parents=True)
            (folder / build.EXE).write_bytes(b"ok")
            (folder / "generated/world").mkdir(parents=True, exist_ok=True)
            if not film:
                (folder / "generated/loading").mkdir()
                (folder / "generated/loading/film.jpgs").write_bytes(b"film")
            return True

        with (patch.object(build, "git", return_value="first") as git,
              patch.object(build, "fingerprint", return_value=key) as fingerprint,
              patch.object(build, "world"), patch.object(build, "cars"),
              patch.object(build, "assets"),
              patch.object(build, "export", side_effect=fake_export) as export):
            build.build(self.home, self.home)
            git.return_value = "docs"
            build.build(self.home, self.home)
            self.assertEqual(export.call_count, 1)
            self.assertEqual(build.read_info(self.home / "A")["revision"], "docs")
            fingerprint.return_value = dict(key, trees=["new car"])
            export.side_effect = RuntimeError("broken")
            with self.assertRaisesRegex(RuntimeError, "broken"):
                build.build(self.home, self.home)
            self.assertEqual(pointer.read_text(), "A")
            self.assertEqual((self.home / "A" / build.EXE).read_bytes(), b"ok")
            export.side_effect = fake_export
            build.build(self.home, self.home)
            self.assertEqual(pointer.read_text(), "B")
            fingerprint.return_value = dict(key, trees=["newer car"])
            build.build(self.home, self.home)
            self.assertEqual(pointer.read_text(), "A")
            # O filme do carregamento veio da versão anterior, sem gravar de novo.
            self.assertTrue(export.call_args.args[2])
            self.assertEqual((self.home / "A/generated/loading/film.jpgs").read_bytes(), b"film")
            (self.home / "A" / build.EXE).unlink()
            build.build(self.home, self.home)
            self.assertEqual(pointer.read_text(), "B")

    def test_game_installs_without_the_loading_film(self):
        out = self.home / "generated/loading"
        out.mkdir(parents=True)
        (out / "film.jpgs").touch()
        error = subprocess.CalledProcessError(1, "make.py")
        with patch.object(build, "run", side_effect=error):
            self.assertFalse(build.record("godot", self.home, self.home))
        self.assertFalse(out.exists())

    def test_reject_unverified_map_change(self):
        old, new = self.home / "old", self.home / "new"
        for root in (old, new):
            root.mkdir()
            (root / "world.toml").write_text("same")
        with patch.object(build, "run", side_effect=subprocess.CalledProcessError(1, "verify")):
            build.check_world("importer", new, old)
            (new / "world.toml").write_text("changed")
            with self.assertRaises(subprocess.CalledProcessError):
                build.check_world("importer", new, old)

    def test_a_broken_area_stays_out_and_the_first_one_may_not(self):
        out = self.home / "generated/world"
        broken, built = {"radial"}, []

        def importer(program, *args, **_):
            if program == "cargo":
                return
            if args[0] == "build":
                out_of_it = args[args.index("--without") + 1].split(",") if "--without" in args else []
                areas = [a for a in ("paulista", "ibirapuera", "radial") if a not in out_of_it]
                built.append(areas)
                for area in areas:
                    (out / area).mkdir(parents=True, exist_ok=True)
                (out / "city.toml").write_text(f"areas = {json.dumps(areas)}")
            elif args[0] == "verify" and any(Path(a).name in broken for a in args[1:]):
                raise subprocess.CalledProcessError(1, "verify")

        with patch.object(build, "run", side_effect=importer):
            build.world(self.home, self.home, self.home / "old")
            self.assertEqual(built, [["paulista", "ibirapuera", "radial"], ["paulista", "ibirapuera"]])
            self.assertFalse((out / "radial").exists())
            broken.add("paulista")
            with self.assertRaises(subprocess.CalledProcessError):
                build.world(self.home, self.home, self.home / "old")

    def test_offline_keeps_pointer(self):
        (self.home / "launcher.json").write_text('{"paths":[]}')
        (self.home / "current.txt").write_text("A")
        with patch.object(os, "environ", os.environ.copy()), patch.object(update, "sync", side_effect=TimeoutError):
            self.assertEqual(update.update(self.home), 1)
        self.assertEqual((self.home / "current.txt").read_text(), "A")


if __name__ == "__main__":
    unittest.main()
