//! How a song is written.
//!
//! ```toml
//! title = "Nome"
//! artist = "Quem toca"
//! bpm = 104
//! seed = 401                     # the unevenness of the hands
//! room_s = 0.6                   # how long the street answers
//! form = ["open", "walk", "walk"]
//!
//! [track.thumb]
//! gain = 0.7
//! shape = { bright = 0.34 }      # see `guitar.rs`
//! riff.main = "A2!:6 .:2 E2:6 .:2"
//!
//! [part.walk]
//! bars = 8
//! play = { thumb = "main" }
//! ```
//!
//! A riff is a line of sixteenths that repeats until the part ends: `D3` a note,
//! `D3:4` one that lasts four, `D3+F3` two at once, `D3!` hits harder, `D3,` softer
//! and `.:4` four of silence. `|` is only for the reader.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::guitar::Shape;

const STEPS_PER_BAR: usize = 16;
/// The widest chord a riff can ask for.
const MOST_NOTES: usize = 5;

#[derive(Debug)]
pub enum SheetError {
    File(toml::de::Error),
    Score(String),
}

impl fmt::Display for SheetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(why) => why.fmt(f),
            Self::Score(what) => what.fmt(f),
        }
    }
}

impl std::error::Error for SheetError {}

/// One stroke of the hand, in seconds.
#[derive(Debug, Clone)]
pub(crate) struct Stroke {
    pub at_s: f32,
    pub notes: Vec<u8>,
    pub strength: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Track {
    pub gain: f32,
    /// -1 left, 1 right.
    #[serde(default)]
    pub pan: f32,
    #[serde(default)]
    pub room: f32,
    /// How uneven the hand is: timing and strength, 0..1.
    #[serde(default)]
    pub loose: f32,
    #[serde(default)]
    pub shape: Shape,
    riff: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    bars: usize,
    play: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheet {
    title: String,
    artist: String,
    bpm: f32,
    seed: u32,
    room_s: f32,
    form: Vec<String>,
    track: BTreeMap<String, Track>,
    part: BTreeMap<String, Part>,
}

/// A song, checked and ready to be played.
#[derive(Debug, Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub length_s: f32,
    pub(crate) seed: u32,
    pub(crate) room_s: f32,
    pub(crate) tracks: Vec<(Track, Vec<Stroke>)>,
}

impl Song {
    pub fn from_toml(text: &str) -> Result<Self, SheetError> {
        let sheet: Sheet = toml::from_str(text).map_err(SheetError::File)?;
        Self::build(sheet).map_err(SheetError::Score)
    }

    fn build(sheet: Sheet) -> Result<Self, String> {
        if !(50.0..=200.0).contains(&sheet.bpm) {
            return Err(format!("{} bpm", sheet.bpm));
        }
        let step_s = 15.0 / sheet.bpm;
        let mut lines: BTreeMap<&str, Vec<Stroke>> = BTreeMap::new();
        let mut start = 0;
        for name in &sheet.form {
            let part = sheet
                .part
                .get(name)
                .ok_or_else(|| format!("no part called {name}"))?;
            let end = start + part.bars * STEPS_PER_BAR;
            for (track, riff) in &part.play {
                let (strokes, steps) = sheet
                    .track
                    .get(track)
                    .and_then(|track| track.riff.get(riff))
                    .ok_or_else(|| format!("part {name}: {track} has no riff {riff}"))
                    .and_then(|line| {
                        read(line).map_err(|what| format!("{track}.{riff}: {what}"))
                    })?;
                let line = lines.entry(track).or_default();
                for lap in (start..end).step_by(steps) {
                    let heard = strokes.iter().filter(|(step, _)| lap + step < end);
                    line.extend(heard.map(|(step, stroke)| Stroke {
                        at_s: (lap + step) as f32 * step_s,
                        ..stroke.clone()
                    }));
                }
            }
            start = end;
        }
        let mut lines: BTreeMap<String, Vec<Stroke>> = lines
            .into_iter()
            .map(|(name, line)| (name.to_owned(), line))
            .collect();
        Ok(Self {
            title: sheet.title,
            artist: sheet.artist,
            length_s: start as f32 * step_s,
            seed: sheet.seed,
            room_s: sheet.room_s,
            tracks: sheet
                .track
                .into_iter()
                .map(|(name, track)| (track, lines.remove(&name).unwrap_or_default()))
                .collect(),
        })
    }
}

/// The strokes of a riff, each with the sixteenth it falls on, and its length in
/// sixteenths.
fn read(line: &str) -> Result<(Vec<(usize, Stroke)>, usize), String> {
    let mut strokes = Vec::new();
    let mut step = 0;
    for word in line.split_whitespace().filter(|word| *word != "|") {
        let (what, steps) = match word.split_once(':') {
            Some((what, steps)) => (
                what,
                steps.parse().map_err(|_| format!("how long is {word}?"))?,
            ),
            None => (word, 1),
        };
        if what != "." {
            let (what, strength) = match (what.strip_suffix('!'), what.strip_suffix(',')) {
                (Some(rest), _) => (rest, 1.0),
                (_, Some(rest)) => (rest, 0.6),
                _ => (what, 0.86),
            };
            let notes = what
                .split('+')
                .map(|name| note(name).ok_or_else(|| format!("{name:?} is not a note")))
                .collect::<Result<Vec<u8>, String>>()?;
            if notes.len() > MOST_NOTES {
                return Err(format!("{word} has more than {MOST_NOTES} notes"));
            }
            strokes.push((
                step,
                Stroke {
                    at_s: 0.0,
                    notes,
                    strength,
                },
            ));
        }
        step += steps;
    }
    if step == 0 || step % STEPS_PER_BAR != 0 {
        return Err(format!("{step} sixteenths do not fill a bar"));
    }
    Ok((strokes, step))
}

/// `C4` is 60. Sharps are `#`, flats are `b`.
fn note(name: &str) -> Option<u8> {
    let mut letters = name.chars();
    let base = match letters.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = letters.as_str();
    let (shift, octave) = match rest.chars().next()? {
        '#' => (1, &rest[1..]),
        'b' => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let octave: i32 = octave.parse().ok()?;
    u8::try_from(12 * (octave + 1) + base + shift).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SONG: &str = r#"
        title = "Prova"
        artist = "Ninguém"
        bpm = 120
        seed = 1
        room_s = 0.5
        form = ["a", "b"]
        [track.thumb]
        gain = 1.0
        riff.main = "A2:8 E2!:8"
        [track.tune]
        gain = 1.0
        riff.main = ".:16 | A4+C#5:4 Bb4,:4 .:8"
        [part.a]
        bars = 1
        play = { thumb = "main" }
        [part.b]
        bars = 3
        play = { thumb = "main", tune = "main" }
    "#;

    #[test]
    fn a_song_becomes_strokes_in_time() -> Result<(), SheetError> {
        let song = Song::from_toml(SONG)?;
        assert_eq!(song.length_s, 8.0);
        let [(_, thumb), (_, tune)] = song.tracks.as_slice() else {
            return Err(SheetError::Score("two tracks were written".into()));
        };
        let times: Vec<f32> = thumb.iter().map(|stroke| stroke.at_s).collect();
        assert_eq!(times, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
        assert_eq!(
            (&thumb[0].notes[..], &thumb[1].notes[..]),
            (&[45][..], &[40][..])
        );
        assert!(thumb[1].strength > thumb[0].strength);
        // The second lap of the tune is cut by the end of the part.
        assert_eq!(tune.len(), 2);
        assert_eq!((tune[0].at_s, &tune[0].notes[..]), (4.0, &[69, 73][..]));
        assert_eq!((tune[1].at_s, &tune[1].notes[..]), (4.5, &[70][..]));
        Ok(())
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (right, wrong, clue) in [
            ("A2:8 E2!:8", "A2:8 E2!:4", "thumb.main: 12 sixteenths"),
            ("A2:8", "H2:8", "not a note"),
            ("{ thumb = \"main\" }", "{ thum = \"main\" }", "thum has no"),
            ("form = [\"a\"", "form = [\"c\"", "no part called c"),
            ("bpm = 120", "bpm = 12", "12 bpm"),
            ("gain = 1.0", "gain = 1.0\nshape = { nope = 1 }", "nope"),
        ] {
            let said = Song::from_toml(&SONG.replacen(right, wrong, 1))
                .map_or_else(|error| error.to_string(), |_| "nothing".into());
            assert!(said.contains(clue), "{said}");
        }
    }
}
