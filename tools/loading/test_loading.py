"""The song and the film agree on where everything falls. No screen, no Godot."""

import re
import struct
import tempfile
import unittest
from pathlib import Path

import make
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

    def test_every_picture_of_the_film_is_found_again(self):
        with tempfile.TemporaryDirectory() as room:
            pictures = []
            for i, text in enumerate([b"one", b"second", b"the third"]):
                pictures.append(Path(room, f"{i}.jpg"))
                pictures[-1].write_bytes(text)
            film = Path(room, "film.jpgs")
            make.pack(pictures, film)
            whole = film.read_bytes()
            self.assertEqual(whole[:4], b"DCF1")
            count, = struct.unpack_from("<I", whole, 4)
            ends = struct.unpack_from(f"<{count}q", whole, 8)
            body = whole[8 + 8 * count:]
            self.assertEqual(body[ends[0]:ends[1]], b"second")
            self.assertEqual(ends[-1], len(body))


if __name__ == "__main__":
    unittest.main()
