"""The song and the film agree on where everything falls. No screen, no Godot."""

import re
import unittest
from pathlib import Path

import mix
import numpy as np
import song

import dsp

REEL = Path(__file__).resolve().parents[2] / "game/godot/loading/reel.gd"


class LoadingTest(unittest.TestCase):
    def setUp(self):
        self.reel = REEL.read_text("utf8")

    def test_film_and_sound_have_the_same_shots(self):
        shots = re.findall(r'"from": ([\d.]+),\s*"beats": ([\d.]+)', self.reel)
        self.assertEqual([(float(a), float(b)) for a, b in shots],
                         [(float(a), float(b)) for a, b, _, _ in mix.SHOTS])

    def test_picture_jumps_on_the_kick(self):
        hits = re.search(r"for hit: float in \[([\d., ]+)\]", self.reel)[1]
        self.assertEqual([float(hit) for hit in hits.split(",")], song.KICKS)

    def test_song_repeats_and_fits(self):
        first, second = song.song(), song.song()
        self.assertTrue(np.array_equal(first, second))
        self.assertLess(np.abs(first).max(), 0.85)
        self.assertAlmostEqual(len(first) / dsp.RATE, 36 * song.BEAT_S, places=3)


if __name__ == "__main__":
    unittest.main()
