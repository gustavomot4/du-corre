"""Unit tests for report.py. Fixtures live in temporary directories only."""
import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import report  # noqa: E402

HEADER = "index,time_ms,frame_ms,gpu_ms,render_cpu_ms,draw_calls\n"

BASE_META = {
    "schema": 1, "rodada": "t", "scenario": "x", "round": 1, "mode": "real",
    "requested": {"width": 1920, "height": 1080, "vsync": False, "max_fps": 0,
                  "scale_3d": 1.0, "view": "chase", "tour": False, "rain": True,
                  "warmup_s": 10, "duration_s": 60, "shader_cache": "warm"},
    "observed": {"display_driver": "windows", "rendering_driver": "vulkan",
                 "rendering_method": "forward_plus", "adapter_name": "RX 6600",
                 "adapter_vendor": "AMD", "api_version": "1.3", "godot_version": "4.8",
                 "window_size": [1920, 1080], "viewport_size": [1920, 1080],
                 "window_mode": "windowed", "vsync_mode": "disabled", "scale_3d": 1.0,
                 "focus_lost_count": 0, "rain_emitting": True, "wetness": 1.0,
                 "tour_starts": 0},
    "phases_ms": {"engine_to_adapter_ready": 1, "scene_build": 2, "first_frame": 3,
                  "warmup": 4, "measure": 5},
    "memory_bytes": {"video_mem_used": 1048576, "texture_mem_used": 1, "buffer_mem_used": 2,
                     "static_mem": 3},
    "host": {"os": "Windows", "cpu": "Ryzen 5 5500", "ram_bytes": 17179869184,
             "gpu": "RX 6600", "gpu_driver": "x", "display_refresh_hz": 60,
             "display_resolution": [1920, 1080]},
    "git": {"revision": "abc", "dirty": []}, "copied_files": {},
    "command": ["godot"], "exit_code": 0, "engine_errors": [],
}


def write_csv(path, frame_ms, gpu=None):
    lines, t = [HEADER.rstrip("\n")], 0.0
    for i, f in enumerate(frame_ms):
        t += f
        g = gpu[i] if gpu else 1.5
        lines.append(f"{i},{t:.4f},{f:.4f},{g:.4f},0.5000,100")
    Path(path).write_text("\n".join(lines) + "\n", encoding="utf-8")


def make_round(d, scenario, rnd, frames, gpu=None, meta_patch=None, warm=None):
    tag = f"{scenario}-r{rnd}"
    write_csv(d / f"{tag}-frames.csv", frames, gpu)
    write_csv(d / f"{tag}-warmup.csv", warm if warm is not None else [10.0] * 5)
    meta = copy.deepcopy(BASE_META)
    meta.update(scenario=scenario, round=rnd)
    for path, value in (meta_patch or {}).items():
        cur = meta
        keys = path.split(".")
        for k in keys[:-1]:
            cur = cur[k]
        cur[keys[-1]] = value
    (d / f"{tag}-meta.json").write_text(json.dumps(meta), encoding="utf-8")


def make_manifest(d, scenarios, rounds=1, mode="real"):
    (d / "manifest.json").write_text(json.dumps({
        "schema": 1, "rodada": "t", "mode": mode, "scenarios": scenarios, "rounds": rounds,
        "warmup_s": 10, "duration_s": 60, "shader_cache": "warm",
        "requested_resolution": [1920, 1080], "command": ["bench.py"]}), encoding="utf-8")


def good_frames():
    return [10.0] * 99 + [50.0]


def load_one(d, **kw):
    return report.load_round(d, "x", 1, kw.get("min_seconds", 0.5), kw.get("min_frames", 50))


class Base(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.dir = Path(self._tmp.name)


class StatsTests(unittest.TestCase):
    def test_known_sequence(self):
        s = report.frame_stats(good_frames())
        self.assertEqual(s["n"], 100)
        self.assertAlmostEqual(s["mean"], 10.4)
        self.assertEqual(s["median"], 10.0)
        self.assertEqual(s["p95"], 10.0)
        self.assertEqual(s["p99"], 10.0)
        self.assertEqual(s["worst"], 50.0)
        self.assertAlmostEqual(s["low_1pct_fps"], 20.0)
        self.assertAlmostEqual(s["fps_effective"], 100 / 1.04)
        self.assertAlmostEqual(s["share_over_16_67"], 0.01)
        self.assertAlmostEqual(s["share_over_33_33"], 0.01)

    def test_even_median(self):
        self.assertEqual(report.median([1, 2, 3, 10]), 2.5)
        self.assertEqual(report.frame_stats([4.0, 8.0])["median"], 6.0)

    def test_nearest_rank_percentile(self):
        vals = list(range(1, 101))
        self.assertEqual(report.percentile_nearest_rank(vals, 95), 95)
        self.assertEqual(report.percentile_nearest_rank(vals, 99), 99)

    def test_zero_frame_in_stats(self):
        with self.assertRaises(report.BenchDataError):
            report.frame_stats([10.0, 0.0])

    def test_empty_stats(self):
        with self.assertRaises(report.BenchDataError):
            report.frame_stats([])

    def test_gpu_all_zeros_unavailable(self):
        self.assertFalse(report.timing_stats([0.0, 0.0])["available"])
        t = report.timing_stats([0.0, 2.0, 4.0])
        self.assertTrue(t["available"])
        self.assertEqual(t["median"], 3.0)

    def test_spread(self):
        sp = report.spread([10.0, 11.0, 12.0])
        self.assertEqual((sp["median"], sp["min"], sp["max"]), (11.0, 10.0, 12.0))
        self.assertAlmostEqual(sp["spread_pct"], 2 / 11 * 100)

    def test_compare_noise(self):
        def agg(meds):
            return {"metrics": {"median": report.spread(meds)}, "gpu_median": None}
        base = agg([10.0, 10.2, 10.4])
        inside = report.compare(base, agg([10.3, 10.5, 10.4]))
        self.assertEqual(inside["frame_ms"]["verdict"], "dentro do ruído")
        above = report.compare(base, agg([14.0, 14.1, 14.2]))
        self.assertEqual(above["frame_ms"]["verdict"], "acima do ruído")
        self.assertGreater(above["frame_ms"]["delta_ms"], 0)
        self.assertIsNone(above["gpu_ms"])


class LoadingTests(Base):
    def test_empty_file(self):
        p = self.dir / "e.csv"
        p.write_text("")
        with self.assertRaises(report.BenchDataError):
            report.load_csv(p)

    def test_header_only(self):
        p = self.dir / "h.csv"
        p.write_text(HEADER)
        with self.assertRaises(report.BenchDataError):
            report.load_csv(p)

    def test_missing_column(self):
        p = self.dir / "m.csv"
        p.write_text("index,time_ms,frame_ms\n0,1,1\n")
        with self.assertRaises(report.BenchDataError):
            report.load_csv(p)

    def test_incomplete_row(self):
        p = self.dir / "i.csv"
        p.write_text(HEADER + "0,10,10,1,1,5\n1,20,10\n")
        with self.assertRaises(report.BenchDataError):
            report.load_csv(p)

    def test_non_numeric_and_nan(self):
        for bad in ("abc", "nan", "inf"):
            p = self.dir / "n.csv"
            p.write_text(HEADER + f"0,10,{bad},1,1,5\n")
            with self.assertRaises(report.BenchDataError):
                report.load_csv(p)

    def test_good_round_accepted(self):
        make_round(self.dir, "x", 1, good_frames())
        r = load_one(self.dir)
        self.assertTrue(r["accepted"], r["reason"])
        self.assertEqual(r["warmup"]["n"], 5)

    def test_zero_frame_refused(self):
        make_round(self.dir, "x", 1, [10.0] * 99 + [0.0])
        r = load_one(self.dir)
        self.assertFalse(r["accepted"])
        self.assertIn("zero", r["reason"])

    def test_insufficient_samples(self):
        make_round(self.dir, "x", 1, [10.0] * 20)
        r = load_one(self.dir, min_frames=50)
        self.assertFalse(r["accepted"])
        self.assertIn("insuficientes", r["reason"])
        make_round(self.dir, "x", 1, good_frames())
        r = load_one(self.dir, min_seconds=5)
        self.assertFalse(r["accepted"])

    def test_wrong_resolution(self):
        make_round(self.dir, "x", 1, good_frames(),
                   meta_patch={"observed.viewport_size": [1280, 720]})
        r = load_one(self.dir)
        self.assertFalse(r["accepted"])
        self.assertIn("Resolução", r["reason"])

    def test_headless(self):
        make_round(self.dir, "x", 1, good_frames(),
                   meta_patch={"observed.display_driver": "headless"})
        self.assertIn("janela", load_one(self.dir)["reason"])
        make_round(self.dir, "x", 1, good_frames(), meta_patch={"observed.window_size": None})
        self.assertIn("janela", load_one(self.dir)["reason"])

    def test_vsync_mismatch(self):
        make_round(self.dir, "x", 1, good_frames(),
                   meta_patch={"observed.vsync_mode": "enabled"})
        self.assertIn("VSync", load_one(self.dir)["reason"])
        make_round(self.dir, "x", 1, good_frames(),
                   meta_patch={"requested.vsync": True, "observed.vsync_mode": "disabled"})
        self.assertIn("VSync", load_one(self.dir)["reason"])
        make_round(self.dir, "x", 1, good_frames(),
                   meta_patch={"requested.vsync": True, "observed.vsync_mode": "mailbox"})
        self.assertTrue(load_one(self.dir)["accepted"])

    def test_focus_lost_exit_and_errors(self):
        make_round(self.dir, "x", 1, good_frames(), meta_patch={"observed.focus_lost_count": 1})
        self.assertIn("foco", load_one(self.dir)["reason"])
        make_round(self.dir, "x", 1, good_frames(), meta_patch={"exit_code": 3})
        self.assertIn("código de saída", load_one(self.dir)["reason"])
        make_round(self.dir, "x", 1, good_frames(), meta_patch={"engine_errors": ["boom"]})
        self.assertIn("erro", load_one(self.dir)["reason"])

    def test_missing_meta(self):
        make_round(self.dir, "x", 1, good_frames())
        (self.dir / "x-r1-meta.json").unlink()
        self.assertFalse(load_one(self.dir)["accepted"])


class EndToEndTests(Base):
    def run_cli(self, *extra):
        return report.main([str(self.dir), "--min-seconds", "0.5", "--min-frames", "50", *extra])

    def test_gpu_zero_reported_unavailable(self):
        make_manifest(self.dir, ["x"])
        make_round(self.dir, "x", 1, good_frames(), gpu=[0.0] * 100)
        self.assertEqual(self.run_cli(), 0)
        md = (self.dir / "report.md").read_text(encoding="utf-8")
        self.assertIn("Tempo de GPU por quadro", md)
        self.assertIn(report.UNAVAILABLE, md)
        json.loads((self.dir / "summary.json").read_text(encoding="utf-8"))

    def test_across_rounds_and_comparison(self):
        make_manifest(self.dir, ["a", "b"], rounds=3)
        for r, m in enumerate([10.0, 10.2, 10.4], start=1):
            make_round(self.dir, "a", r, [m] * 100)
        for r, m in enumerate([20.0, 20.1, 20.2], start=1):
            make_round(self.dir, "b", r, [m] * 100)
        self.assertEqual(self.run_cli(), 0)
        s = json.loads((self.dir / "summary.json").read_text(encoding="utf-8"))
        sp = s["scenarios"]["a"]["metrics"]["median"]
        self.assertAlmostEqual(sp["median"], 10.2)
        self.assertAlmostEqual(sp["spread_pct"], 0.4 / 10.2 * 100)
        self.assertEqual(s["comparisons"]["b"]["frame_ms"]["verdict"], "acima do ruído")

    def test_refused_round_exit_2_and_excluded(self):
        make_manifest(self.dir, ["x"], rounds=2)
        make_round(self.dir, "x", 1, good_frames())
        make_round(self.dir, "x", 2, good_frames(), meta_patch={"observed.focus_lost_count": 2})
        self.assertEqual(self.run_cli(), 2)
        s = json.loads((self.dir / "summary.json").read_text(encoding="utf-8"))
        self.assertEqual(s["scenarios"]["x"]["accepted_rounds"], 1)
        self.assertEqual(len(s["refused"]), 1)

    def test_quick_label_and_usage_error(self):
        make_manifest(self.dir, ["x"], mode="quick")
        make_round(self.dir, "x", 1, [10.0] * 300)
        self.assertEqual(report.main([str(self.dir)]), 0)
        md = (self.dir / "report.md").read_text(encoding="utf-8")
        self.assertIn("validação, não é medição", md)
        self.assertEqual(report.main([str(self.dir / "nao-existe")]), 1)


if __name__ == "__main__":
    unittest.main()
