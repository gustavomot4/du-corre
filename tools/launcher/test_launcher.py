"""Testes locais do iniciador. Git e pastas temporárias, sem GitHub nem GPU."""

from contextlib import chdir
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from types import SimpleNamespace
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
        key = {"local": {"world/raw/" + name: [1, 1] for name in build.RAW}, "recipe": "build 1",
               "map": "map 1"}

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
              patch.object(build, "world", return_value={}), patch.object(build, "cars"),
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
               "recipe": "build 1", "map": "map 1"}

        def fake_world(folder, *_):
            (folder / "generated/world").mkdir(parents=True, exist_ok=True)
            (folder / "generated/world/city.toml").write_text("map")
            return {"paulista": "mark"}

        def fake_export(folder, data, film):
            (folder / build.EXE).parent.mkdir(parents=True)
            (folder / build.EXE).write_bytes(b"ok")
            (folder / "generated/loading").mkdir(exist_ok=True)
            return True

        def opening(error=None):
            if error is None:
                return build.build(self.home, self.home)
            with self.assertRaises(error):
                build.build(self.home, self.home)

        with (patch.object(build, "git", return_value="same"),
              patch.object(build, "fingerprint", return_value=key) as fingerprint,
              patch.object(build, "world", side_effect=fake_world) as world,
              patch.object(build, "cars"), patch.object(build, "assets"),
              patch.object(build, "export", side_effect=fake_export) as export):
            opening()
            # O mapa reprova uma vez. Nem outra versão do jogo o refaz igual.
            key["map"] = "map 2"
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
            key["map"] = "map 3"
            fingerprint.return_value = dict(key, trees=["fixed map"])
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
            build.write_info(self.home, {"map": [["map 3", [[1, 1]] * 3], "build 1"]}, build.FAILED)
            (self.home / "B" / build.EXE).unlink()
            opening()
            self.assertEqual((self.home / "current.txt").read_text(), "A")
            self.assertEqual(build.read_info(self.home / "A")["areas"], {"paulista": "mark"})

    def test_the_update_goes_on_without_the_window(self):
        code = "import build; build.say('um'); input(); build.say('dois'); build.say('três')"
        child = subprocess.Popen([sys.executable, "-X", "utf8", "-c", code], cwd=build.HERE,
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE)
        self.assertEqual(child.stdout.readline().strip(), b"um")
        child.stdout.close()
        child.stdin.write(b"\n")
        child.stdin.close()
        self.assertEqual((child.wait(20), child.stderr.read()), (0, b""))
        child.stderr.close()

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

    def city(self, broken=()):
        """Um gerador de mentira: três áreas em fila, cada uma com o recorte das vizinhas."""
        row = ["paulista", "radial", "itaquera"]
        maps = {name: self.home / f"{name}.osm" for name in row}
        for name, path in maps.items():
            path.write_text(name)
        city = SimpleNamespace(maps=maps, built=[], broken=set(broken), beside={},
                               code={"main.rs": "blob 1", "own.py": "blob 1"})

        def there(args):
            left_out = args[args.index("--without") + 1].split(",") if "--without" in args else []
            return [name for name in row if name not in left_out]

        def told(command, **_):
            areas = {}
            for name in there(command):
                near = [n for n in there(command) if abs(row.index(n) - row.index(name)) < 2]
                files = [maps[n].as_posix() for n in near]
                areas[name] = {"files": files, "beside": city.beside.get(name, "")}
            return "".join(f"[{name}]\nfiles = {json.dumps(area['files'])}\n"
                           f"beside = {json.dumps(area['beside'])}\n" for name, area in areas.items())

        def importer(program, *args, **_):
            if args[0] == "build" and program != "cargo":
                out = Path(args[args.index("--world") + 1])
                missing = [name for name in there(args) if not (out / name).exists()]
                city.built.append(missing)
                for name in missing:
                    (out / name).mkdir()
                    (out / name / "world.toml").write_text(maps[name].read_text())
                (out / "city.toml").write_text(f"areas = {json.dumps(there(args))}")
            elif args[0] == "verify" and any(Path(a).name in city.broken for a in args[1:]):
                raise subprocess.CalledProcessError(1, "verify")

        for patched in (patch.object(build, "run", side_effect=importer),
                        patch.object(build.subprocess, "check_output", side_effect=told),
                        patch.object(build, "map_files", side_effect=lambda: city.code)):
            patched.start()
            self.addCleanup(patched.stop)
        return city

    def test_a_broken_area_stays_out_and_the_first_one_may_not(self):
        city = self.city(broken=["itaquera"])
        areas = build.world(self.home, self.home, self.home / "old", {}, {})
        # A vizinha fecha a divisa com ela. A outra ponta da fila não muda.
        self.assertEqual(city.built, [["paulista", "radial", "itaquera"], ["radial"]])
        self.assertEqual(list(areas), ["paulista", "radial"])
        self.assertFalse((self.home / "generated/world/itaquera").exists())
        city.broken.add("paulista")
        with self.assertRaises(build.MapRejected):
            build.world(self.home, self.home, self.home / "old", {}, {})

    def test_only_the_areas_that_changed_are_made_again(self):
        city = self.city()
        everything = ["paulista", "radial", "itaquera"]
        versions = [self.home / "version 0"]
        areas = [build.world(versions[0], self.home, self.home / "old", {}, {})]

        def update():
            versions.append(self.home / f"version {len(versions)}")
            areas.append(build.world(versions[-1], self.home, versions[-2], {}, areas[-1]))
            for name in everything:
                made = versions[-1] / "generated/world" / name / "world.toml"
                self.assertEqual(made.read_text(), city.maps[name].read_text())
            return city.built[-1]

        self.assertEqual(city.built, [everything])
        self.assertEqual(update(), [])
        city.maps["itaquera"].write_text("itaquera, corrected")
        self.assertEqual(update(), ["radial", "itaquera"])
        city.beside["paulista"] = "shut"
        self.assertEqual(update(), ["paulista"])
        # O código, e um arquivo que nenhuma área diz que lê, valem para todas.
        for name in city.code:
            city.code = dict(city.code, **{name: "blob 2"})
            self.assertEqual(update(), everything)
        # Uma tentativa que parou depois do mapa também serve de ponto de partida.
        city.maps["paulista"].write_text("paulista, corrected")
        build.world(versions[-1], self.home, versions[0], areas[-1], areas[0])
        self.assertEqual(city.built[-1], ["paulista", "radial"])

    def test_the_map_is_made_from_what_the_launcher_watches(self):
        with chdir(build.HERE.parents[1]):
            watched = build.map_files()
            for text in ("tools/osm-import/README.md", "tools/osm-import/src/tests.rs"):
                self.assertNotIn(text, watched)
            for made in ("tools/osm-import/src/main.rs", "tools/osm-import/Cargo.lock",
                         "tools/osm-import/areas/mixes.toml", "game/data/shops.toml"):
                self.assertIn(made, watched)
            for crate in ("tools/osm-import", "game/crates/dc-world"):
                for path in Path(crate, "src").rglob("*.rs"):
                    source = path.read_text("utf8")
                    # O arquivo que fica de fora só existe para os testes.
                    if build.NOT_BUILT.search(path.as_posix()):
                        home = path.parent.with_suffix(".rs")
                        parent = home if home.exists() else path.with_name("main.rs")
                        self.assertIn(f"#[cfg(test)]\nmod {path.stem};", parent.read_text("utf8"))
                        continue
                    source = source.split("\n#[cfg(test)]\nmod tests {")[0]
                    for name in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"', source):
                        name = os.path.relpath(path.parent / name).replace(os.sep, "/")
                        self.assertIn(name, watched, path)

    def test_offline_keeps_pointer(self):
        (self.home / "launcher.json").write_text('{"paths":[]}')
        (self.home / "current.txt").write_text("A")
        with patch.object(os, "environ", os.environ.copy()), patch.object(update, "sync", side_effect=TimeoutError):
            self.assertEqual(update.update(self.home), 1)
        self.assertEqual((self.home / "current.txt").read_text(), "A")


if __name__ == "__main__":
    unittest.main()
