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
        key = {"local": {"world/raw/" + name: [1, 1] for name in build.RAW}, "recipe": "build 1"}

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

    def test_a_version_that_cannot_work_is_not_built_at_every_opening(self):
        key = {"local": {"world/raw/" + name: [1, 1] for name in build.RAW}, "trees": ["old"],
               "recipe": "build 1"}

        def fake_world(folder, data, active):
            (folder / "generated/world").mkdir(parents=True)
            (folder / "generated/world/city.toml").write_text("map")

        def fake_export(folder, data, film):
            (folder / build.EXE).parent.mkdir(parents=True)
            (folder / build.EXE).write_bytes(b"ok")
            (folder / "generated/loading").mkdir(exist_ok=True)
            return True

        def tree(*args):
            return git.map if "HEAD:tools/osm-import" in args else "same"

        def opening(error=None):
            if error is None:
                return build.build(self.home, self.home)
            with self.assertRaises(error):
                build.build(self.home, self.home)

        with (patch.object(build, "git", side_effect=tree) as git,
              patch.object(build, "fingerprint", return_value=key) as fingerprint,
              patch.object(build, "world", side_effect=fake_world) as world,
              patch.object(build, "cars"), patch.object(build, "assets"),
              patch.object(build, "export", side_effect=fake_export) as export):
            git.map = "map 1"
            opening()
            # O mapa reprova uma vez. Nem outra versão do jogo o refaz igual.
            git.map = "map 2"
            fingerprint.return_value = dict(key, trees=["new map"])
            world.side_effect = build.MapRejected
            opening(build.MapRejected)
            opening(SystemExit)
            fingerprint.return_value = dict(key, trees=["new map and car"])
            opening(SystemExit)
            self.assertEqual((world.call_count, export.call_count), (2, 1))
            fingerprint.return_value = dict(key, recipe="build 2")
            opening(build.MapRejected)
            opening(SystemExit)
            self.assertEqual((world.call_count, export.call_count), (3, 1))
            self.assertEqual((self.home / "current.txt").read_text(), "A")
            # O conserto do mapa entra. O que falha depois dele não o refaz.
            git.map = "map 3"
            world.side_effect = fake_world
            export.side_effect = subprocess.CalledProcessError(build.STOPPED[0], "godot")
            opening(subprocess.CalledProcessError)
            export.side_effect = RuntimeError
            opening(RuntimeError)
            opening(RuntimeError)
            opening(SystemExit)
            self.assertEqual((world.call_count, export.call_count), (4, 4))
            fingerprint.return_value = dict(key, trees=["fixed"])
            export.side_effect = fake_export
            opening()
            self.assertEqual((world.call_count, export.call_count), (4, 5))
            self.assertEqual((self.home / "B/generated/world/city.toml").read_text(), "map")
            self.assertEqual((self.home / "current.txt").read_text(), "B")
            self.assertFalse((self.home / build.FAILED).exists())
            self.assertFalse((self.home / "B" / build.MAP_READY).exists())
            # Uma instalação estragada se conserta mesmo com uma falha guardada.
            build.write_info(self.home, {"map": [[git.map, [[1, 1]] * 3], "build 1"]}, build.FAILED)
            (self.home / "B" / build.EXE).unlink()
            opening()
            self.assertEqual((self.home / "current.txt").read_text(), "A")

    @unittest.skipUnless(os.name == "nt", "o iniciador é do Windows")
    def test_two_openings_do_not_build_in_the_same_folder(self):
        with build.alone(self.home), self.assertRaisesRegex(SystemExit, "andamento"):
            build.alone(self.home)
        build.alone(self.home).close()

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
            with self.assertRaises(build.MapRejected):
                build.world(self.home, self.home, self.home / "old")

    def test_offline_keeps_pointer(self):
        (self.home / "launcher.json").write_text('{"paths":[]}')
        (self.home / "current.txt").write_text("A")
        with patch.object(os, "environ", os.environ.copy()), patch.object(update, "sync", side_effect=TimeoutError):
            self.assertEqual(update.update(self.home), 1)
        self.assertEqual((self.home / "current.txt").read_text(), "A")


if __name__ == "__main__":
    unittest.main()
