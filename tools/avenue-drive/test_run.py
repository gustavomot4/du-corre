#!/usr/bin/env python3
"""Unit tests for tools/avenue-drive/run.py (stdlib only, no GPU window)."""
import hashlib
import importlib.util
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("avenue_drive_run", HERE / "run.py")
RUN = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(RUN)


def tree_hashes(folder: Path) -> dict[str, str]:
    out: dict[str, str] = {}
    for path in sorted(folder.iterdir()):
        if path.is_file():
            out[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
    return out


class AvenueDriveLauncherTests(unittest.TestCase):
    def test_defaults_select_night_v07_wet(self) -> None:
        args = RUN.parse_args([])
        self.assertEqual(RUN.selected_scene_key(args), "night")
        self.assertEqual(args.surface, "wet")
        self.assertEqual(args.lamps, "mixed")
        self.assertFalse(args.day)
        self.assertFalse(args.smoke)

    def test_merged_project_godot_preserves_lab_rendering_and_jolt_physics(self) -> None:
        text = RUN.merged_project_godot()
        self.assertIn('run/main_scene="res://avenue_drive.tscn"', text)
        self.assertIn('3d/physics_engine="Jolt Physics"', text)
        self.assertIn("common/physics_ticks_per_second=120", text)
        self.assertIn('theme/custom="res://shared/theme/vao_theme.tres"', text)
        self.assertIn('renderer/rendering_method="forward_plus"', text)
        self.assertIn("anti_aliasing/quality/use_taa=true", text)

    def test_gdextension_points_to_game_target(self) -> None:
        ext = RUN.gdextension_text()
        self.assertIn('entry_symbol = "gdext_rust_init"', ext)
        self.assertIn("res://../../../game/target/debug/dc_bridge.dll", ext)
        self.assertIn("res://../../../game/target/debug/libdc_bridge.so", ext)
        self.assertIn("res://../../../game/target/debug/libdc_bridge.dylib", ext)

    def test_smoke_command_uses_headless_120hz_and_avoids_raw_smoke_switch(self) -> None:
        args = RUN.parse_args(["--smoke", "--streetscape", "--surface", "damp"])
        cmd = RUN.build_command("godot", args)
        self.assertIn("--headless", cmd)
        self.assertIn("120", cmd)
        sep = cmd.index("--")
        user_args = cmd[sep + 1 :]
        # Never pass bare "smoke" so art/lab's own static smoke_test() does not hijack quit().
        self.assertNotIn("smoke", user_args)
        self.assertIn("drive_smoke=1", user_args)
        self.assertIn("scene=res://streetscape.tscn", user_args)
        self.assertIn("surface=damp", user_args)

    def test_build_project_never_modifies_art_lab(self) -> None:
        before = tree_hashes(RUN.LAB)
        copied = RUN.build_project()
        after = tree_hashes(RUN.LAB)
        self.assertEqual(before, after)
        self.assertIn("night.gd", copied)
        self.assertIn("cars/test_hatch.tscn", copied)
        self.assertIn("avenue_drive.gd", copied)
        # The HUD loads its looks, shaders and menu by path, so all must be there.
        for name in ("hud/gauges/cup_gauge.gd", "hud/map/streets.gdshader", "menu/pause_menu.tscn"):
            self.assertIn(name, copied)
        for name in ("cars/cabin/cabin.gd", "cars/cabin/window_light.gdshaderinc"):
            self.assertIn(name, copied)
        ext_list = (RUN.PROJECT / ".godot/extension_list.cfg").read_text(encoding="utf-8")
        self.assertEqual(ext_list.strip(), "res://dc.gdextension")

    def test_car_model_paths_agree(self) -> None:
        # The generator, this launcher and the game must name the same file.
        relative = RUN.CAR_MODEL.relative_to(RUN.ROOT).as_posix()
        folder, name = relative.rsplit("/", 1)
        generator = RUN.CAR_GENERATOR.read_text(encoding="utf-8")
        self.assertIn(f'"../../../{folder}"', generator)
        from_project = folder.removeprefix("generated/")
        scripts = {"cars/car_model.gd": name, "cars/cabin/cabin.gd": "hatch-cabin.glb"}
        for path, model in scripts.items():
            self.assertIn(f'"{model}"', generator)
            script = (RUN.GODOT_GAME / path).read_text(encoding="utf-8")
            self.assertIn(f"res://../../{folder}/{model}", script)
            self.assertIn(f"res://../../{from_project}/{model}", script)

    def test_check_smoke_output_rejects_script_errors_and_missing_marker(self) -> None:
        self.assertTrue(RUN.check_smoke_output(0, "OK: Paulista avenue drive (max 50.0 km/h)\n", ""))
        self.assertFalse(RUN.check_smoke_output(0, "no marker printed\n", ""))
        self.assertFalse(
            RUN.check_smoke_output(0, "OK: Paulista avenue drive\n", "SCRIPT ERROR: Parse Error\n")
        )
        self.assertFalse(RUN.check_smoke_output(1, "OK: Paulista avenue drive\n", ""))


if __name__ == "__main__":
    sys.exit(unittest.main())
