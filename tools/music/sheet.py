"""Reads the voices of the songs in `game/data/music`.

The instruments of those files are read by the Rust crate `dc-music`; the grammar of the
notes is the same in both. Short voices are `[[adlib]]`, read by `pads.py`. A line that is
really sung or spoken is written like this:

    [[sing]]
    part = "hook"          # sung every time this part comes
    bars = [0, 4]          # or `bar = 0`, counted from the start of the part
    who = "yoru"           # from cast.toml
    say = "a noite não morre."
    flow = "....x.x.x.x.x-x."        # rap: one x per syllable, on a grid of sixteenths
    notes = "D4:3 Eb4:3 D4:2 A3:8"   # or sung: one note per syllable
    lang = "ja"            # Portuguese when missing
    fx = "afinado"         # instead of the usual effect of who sings
"""

from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass
from pathlib import Path

from pads import Adlib, read_adlib
from singer import Beat

ROOT = Path(__file__).resolve().parents[2]
SONGS = ROOT / "game" / "data" / "music"
CAST = Path(__file__).resolve().parent / "cast.toml"
STEPS_PER_BAR = 16
SEMITONES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
KNOWN = {"part", "bar", "bars", "who", "say", "flow", "notes", "lang", "fx", "gain_db"}


@dataclass
class Line:
    who: str
    say: str
    language: str
    beats: list[Beat]
    """Seconds from the start of the line's first bar."""
    starts_s: list[float]
    """Every moment of the song where the line begins."""
    fx: str | None
    gain_db: float
    sung: bool
    throat: float = 0.0
    """Semitones that the studio adds so that the singer reaches the notes."""


@dataclass
class Song:
    id: str
    title: str
    artist: str
    moods: list[str]
    bpm: float
    length_s: float
    drop_s: float
    lines: list[Line]
    adlibs: list[Adlib]

    @property
    def step_s(self) -> float:
        return 15.0 / self.bpm


def load_cast() -> dict:
    with CAST.open("rb") as file:
        return tomllib.load(file)


def load_songs(ids: list[str] | None = None) -> list[Song]:
    songs = [_read(path) for path in sorted(SONGS.glob("*.toml"))]
    missing = set(ids or []) - {song.id for song in songs}
    if missing:
        raise SystemExit(f"no song called {', '.join(sorted(missing))}")
    return [song for song in songs if not ids or song.id in ids]


def _read(path: Path) -> Song:
    with path.open("rb") as file:
        sheet = tomllib.load(file)
    step_s = 15.0 / sheet["bpm"]
    bar_s = step_s * STEPS_PER_BAR
    at, begins = 0, {}
    for part in sheet["form"]:
        begins.setdefault(part, []).append(at)
        at += sheet["part"][part]["bars"]

    lines = []
    for number, entry in enumerate(sheet.get("sing", []), 1):
        where = f"{path.stem}, line {number} ({entry.get('say', '?')})"
        if unknown := set(entry) - KNOWN:
            raise SystemExit(f"{where}: unknown {', '.join(unknown)}")
        if entry["part"] not in begins:
            raise SystemExit(f"{where}: the song has no part {entry['part']}")
        if ("flow" in entry) == ("notes" in entry):
            raise SystemExit(f"{where}: needs either flow or notes")
        read = _flow if "flow" in entry else _melody
        beats, steps = read(entry.get("flow") or entry["notes"], step_s, sheet.get("swing", 0.0))
        bars = entry.get("bars", [entry.get("bar", 0)])
        room = sheet["part"][entry["part"]]["bars"] - max(bars)
        if steps % STEPS_PER_BAR or steps > room * STEPS_PER_BAR:
            raise SystemExit(f"{where}: {steps} sixteenths with {room} bars left")
        lines.append(
            Line(
                who=entry["who"],
                say=entry["say"],
                language=entry.get("lang", "pt-br"),
                beats=beats,
                starts_s=[(b + bar) * bar_s for b in begins[entry["part"]] for bar in bars],
                fx=entry.get("fx"),
                gain_db=entry.get("gain_db", 0.0),
                sung="notes" in entry,
            )
        )
    bars_of = {name: part["bars"] for name, part in sheet["part"].items()}
    adlibs = [
        read_adlib(
            entry,
            f"{path.stem}, adlib {number}",
            begins,
            bars_of,
            bar_s,
            lambda text: _melody(text, 1.0, 0.0),
        )
        for number, entry in enumerate(sheet.get("adlib", []), 1)
    ]
    return Song(
        id=path.stem,
        title=sheet["title"],
        artist=sheet["artist"],
        moods=sheet["moods"],
        bpm=sheet["bpm"],
        length_s=at * bar_s,
        drop_s=sheet.get("drop_bar", 0) * bar_s,
        lines=lines,
        adlibs=adlibs,
    )


def _flow(text: str, step_s: float, swing: float) -> tuple[list[Beat], int]:
    marks = re.sub(r"[\s|]", "", text)
    if wrong := set(marks) - set("x.-"):
        raise SystemExit(f"{wrong} in a flow: {text}")
    hits = [at for at, mark in enumerate(marks) if mark == "x"]
    beats = []
    for at, after in zip(hits, [*hits[1:], len(marks)]):
        held = 1
        while at + held < len(marks) and marks[at + held] == "-":
            held += 1
        # Talk runs on until the next syllable, unless there is time to breathe.
        steps = after - at if after - at <= 3 and after < len(marks) else min(held + 1, after - at)
        start = at + (swing if at % 2 else 0.0)
        beats.append(Beat(start * step_s, (at + steps) * step_s))
    return beats, len(marks)


def _melody(text: str, step_s: float, _swing: float) -> tuple[list[Beat], int]:
    beats, at = [], 0
    for word in text.replace("|", " ").split():
        what, _, steps = word.partition(":")
        steps = int(steps or 1)
        if what != ".":
            beats.append(Beat(at * step_s, (at + steps) * step_s, note_hz(what.strip("~!,"))))
        at += steps
    return beats, at


def note_hz(name: str) -> float:
    found = re.fullmatch(r"([A-G])([#b]?)(-?\d)", name)
    if not found:
        raise SystemExit(f"{name!r} is not a note")
    letter, shift, octave = found.groups()
    midi = 12 * (int(octave) + 1) + SEMITONES[letter] + {"#": 1, "b": -1, "": 0}[shift]
    return 440.0 * 2.0 ** ((midi - 69) / 12.0)
