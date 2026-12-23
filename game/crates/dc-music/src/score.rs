//! How a song is written.
//!
//! ```toml
//! title = "Nome"
//! artist = "Quem toca"
//! moods = ["menu", "street"]     # menu, street, race, chase, party
//! bpm = 128
//! form = ["intro", "hook", "hook"]
//!
//! [track.kick]
//! voice = "kick"                 # an instrument, see `instrument.rs`
//! gain = 0.9
//! shape = { tune_hz = 45 }       # what that instrument lets you change
//! riff.main = "X.....x.. x......"
//!
//! [track.bass]
//! voice = "bass"
//! riff.main = "D1:5 .:1 D1:4 D1:4 ~D2 ~Eb1"
//!
//! [part.hook]
//! bars = 8
//! play = { kick = "main", bass = "main" }
//! end = { kick = "roll" }        # what changes in the last bar
//! ```
//!
//! A riff is a line of sixteenths that repeats until the part ends. Drums use one
//! character each: `X` full, `x` firm, `o` soft, `,` a ghost, `H` and `h` the other
//! sound of the same drum (open hat, high skin), `r` two quick hits, `t` three, `.`
//! silence. Melodies use words: `D3` a note, `D3:4` one that lasts four, `D3+F3` two
//! at once, `~D3` slides from the last, `D3!` hits harder, `D3,` softer and `.:4`
//! four of silence. Spaces between drum hits and `|` are only for the reader.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::instrument::{Hit, MOST_NOTES, Voice};

pub(crate) const STEPS_PER_BAR: usize = 16;

/// Which moment of the game a song is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mood {
    /// Title screen and garage.
    Menu,
    /// Driving with nothing to win or lose.
    Street,
    Race,
    /// With the police behind.
    Chase,
    /// Coming out of a bar or of a street party: only the beat, no voices.
    Party,
    /// Somebody with a guitar on the pavement.
    Busker,
}

impl Mood {
    pub const ALL: [Mood; 6] = [
        Mood::Menu,
        Mood::Street,
        Mood::Race,
        Mood::Chase,
        Mood::Party,
        Mood::Busker,
    ];

    /// Name in the files and in the scripts.
    pub fn name(self) -> &'static str {
        match self {
            Mood::Menu => "menu",
            Mood::Street => "street",
            Mood::Race => "race",
            Mood::Chase => "chase",
            Mood::Party => "party",
            Mood::Busker => "busker",
        }
    }
}

#[derive(Debug)]
pub enum MusicError {
    File { song: String, why: toml::de::Error },
    Score { song: String, what: String },
}

impl fmt::Display for MusicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { song, why } => write!(f, "{song}: {why}"),
            Self::Score { song, what } => write!(f, "{song}: {what}"),
        }
    }
}

impl std::error::Error for MusicError {}

/// What the whole song goes through.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Finish {
    /// Sixteenths between the repeats of the echo.
    pub echo_steps: f32,
    /// How much of each repeat makes the next.
    pub echo_back: f32,
    /// Seconds the room rings.
    pub room_s: f32,
    /// How hard the whole mix is pushed.
    pub drive: f32,
    /// Lift of everything above the sub, dB.
    pub lean: f32,
    /// Lift of everything above the middle, dB.
    pub bright: f32,
}

impl Default for Finish {
    fn default() -> Self {
        Self {
            echo_steps: 3.0,
            echo_back: 0.28,
            room_s: 1.3,
            drive: 1.0,
            lean: 3.5,
            bright: 5.0,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Track {
    pub voice: Voice,
    pub gain: f32,
    /// -1 left, 1 right.
    #[serde(default)]
    pub pan: f32,
    /// How far each kick pushes it down, 0..1.
    #[serde(default)]
    pub duck: f32,
    #[serde(default)]
    pub echo: f32,
    #[serde(default)]
    pub room: f32,
    /// Played behind the beat, ms.
    #[serde(default)]
    pub late_ms: f32,
    /// How uneven the hand is: timing and strength, 0..1.
    #[serde(default)]
    pub loose: f32,
    #[serde(default)]
    pub transpose: i8,
    #[serde(default)]
    pub shape: BTreeMap<String, f32>,
    riff: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    bars: usize,
    #[serde(default)]
    play: BTreeMap<String, String>,
    #[serde(default)]
    end: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
struct Sheet {
    title: String,
    artist: String,
    moods: Vec<Mood>,
    bpm: f32,
    #[serde(default)]
    seed: u32,
    #[serde(default)]
    swing: f32,
    form: Vec<String>,
    /// Bars into the song where a chase or a race may begin it.
    #[serde(default)]
    drop_bar: usize,
    #[serde(default)]
    finish: Finish,
    track: BTreeMap<String, Track>,
    part: BTreeMap<String, Part>,
}

/// One stroke of a riff, in sixteenths.
#[derive(Debug, Clone, PartialEq)]
struct Stroke {
    step: f32,
    steps: f32,
    notes: [u8; MOST_NOTES],
    count: u8,
    strength: f32,
    slide: bool,
    second: bool,
}

/// A song, checked and ready to be played.
#[derive(Debug, Clone)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub moods: Vec<Mood>,
    pub bpm: f32,
    pub(crate) seed: u32,
    pub(crate) finish: Finish,
    pub(crate) bars: usize,
    drop_bar: usize,
    pub(crate) tracks: Vec<(String, Track, Vec<Hit>)>,
}

impl Song {
    pub fn from_toml(id: &str, text: &str) -> Result<Self, MusicError> {
        let sheet: Sheet = toml::from_str(text).map_err(|why| MusicError::File {
            song: id.into(),
            why,
        })?;
        Self::build(id, sheet).map_err(|what| MusicError::Score {
            song: id.into(),
            what,
        })
    }

    pub fn fits(&self, mood: Mood) -> bool {
        self.moods.contains(&mood)
    }

    pub fn length_s(&self) -> f32 {
        self.bars as f32 * self.bar_s()
    }

    /// Where the song is already at full strength, s.
    pub fn drop_s(&self) -> f32 {
        self.drop_bar as f32 * self.bar_s()
    }

    /// Names of the tracks, in the order they are mixed.
    pub fn tracks(&self) -> impl Iterator<Item = &str> {
        self.tracks.iter().map(|(name, _, _)| name.as_str())
    }

    /// The same song with one track alone, to judge its level.
    pub fn solo(&self, track: &str) -> Self {
        let mut alone = self.clone();
        alone.tracks.retain(|(name, _, _)| name == track);
        alone
    }

    fn bar_s(&self) -> f32 {
        240.0 / self.bpm
    }

    fn build(id: &str, sheet: Sheet) -> Result<Self, String> {
        if !(50.0..=200.0).contains(&sheet.bpm) {
            return Err(format!("{} bpm", sheet.bpm));
        }
        let step_s = 15.0 / sheet.bpm;
        let mut riffs = BTreeMap::new();
        for (name, track) in &sheet.track {
            track
                .voice
                .check(&track.shape)
                .map_err(|what| format!("track {name}: {what}"))?;
            for (riff, line) in &track.riff {
                let read = if track.voice.is_drum() {
                    read_drums(line)
                } else {
                    read_melody(line)
                };
                let (strokes, steps) = read.map_err(|what| format!("{name}.{riff}: {what}"))?;
                if steps == 0 || steps % STEPS_PER_BAR != 0 {
                    return Err(format!("{name}.{riff} has {steps} sixteenths"));
                }
                riffs.insert((name.as_str(), riff.as_str()), (strokes, steps));
            }
        }

        let mut lines: BTreeMap<&str, Vec<Hit>> = BTreeMap::new();
        let mut bar = 0;
        for name in &sheet.form {
            let part = sheet
                .part
                .get(name)
                .ok_or_else(|| format!("no part called {name}"))?;
            for track in part.play.keys().chain(part.end.keys()) {
                if !sheet.track.contains_key(track) {
                    return Err(format!("part {name} plays {track}, which does not exist"));
                }
            }
            for track in sheet.track.keys() {
                let line = lines.entry(track).or_default();
                let turn = part.end.get(track);
                let full = part.bars - usize::from(turn.is_some());
                for (riff, from, to) in [(part.play.get(track), 0, full), (turn, full, part.bars)] {
                    let Some(riff) = riff.filter(|riff| *riff != "-") else {
                        continue;
                    };
                    let (strokes, steps) = riffs
                        .get(&(track.as_str(), riff.as_str()))
                        .ok_or_else(|| format!("part {name}: {track} has no riff {riff}"))?;
                    let span = (from * STEPS_PER_BAR, to * STEPS_PER_BAR);
                    lay(
                        line,
                        strokes,
                        *steps,
                        span,
                        bar * STEPS_PER_BAR,
                        step_s,
                        sheet.swing,
                    );
                }
            }
            bar += part.bars;
        }
        if sheet.drop_bar >= bar {
            return Err(format!("drops at bar {} of {bar}", sheet.drop_bar));
        }

        let mut hits: BTreeMap<String, Vec<Hit>> = lines
            .into_iter()
            .map(|(name, line)| (name.to_owned(), line))
            .collect();
        Ok(Self {
            id: id.into(),
            title: sheet.title,
            artist: sheet.artist,
            moods: sheet.moods,
            bpm: sheet.bpm,
            seed: sheet.seed,
            finish: sheet.finish,
            bars: bar,
            drop_bar: sheet.drop_bar,
            tracks: sheet
                .track
                .into_iter()
                .map(|(name, track)| {
                    let mut line = hits.remove(&name).unwrap_or_default();
                    for note in line.iter_mut().flat_map(|hit| hit.notes.iter_mut()) {
                        *note = note.saturating_add_signed(track.transpose);
                    }
                    (name, track, line)
                })
                .collect(),
        })
    }
}

/// Repeats a riff over the sixteenths `span` of a part that starts at `origin`.
fn lay(
    line: &mut Vec<Hit>,
    strokes: &[Stroke],
    steps: usize,
    span: (usize, usize),
    origin: usize,
    step_s: f32,
    swing: f32,
) {
    let (from, to) = span;
    let mut lap = 0;
    while from + lap * steps < to {
        for stroke in strokes {
            let step = (from + lap * steps) as f32 + stroke.step;
            if step >= to as f32 {
                break;
            }
            // Swing holds back the second sixteenth of each pair.
            let held = if (stroke.step as usize) % 2 == 1 {
                swing
            } else {
                0.0
            };
            line.push(Hit {
                at_s: (origin as f32 + step + held) * step_s,
                gate_s: (stroke.steps * step_s).min((to as f32 - step) * step_s),
                notes: stroke.notes,
                count: stroke.count,
                strength: stroke.strength,
                slide: stroke.slide,
                second: stroke.second,
            });
        }
        lap += 1;
    }
}

fn read_drums(line: &str) -> Result<(Vec<Stroke>, usize), String> {
    let mut strokes = Vec::new();
    let mut step = 0;
    for mark in line.chars() {
        let (strength, second, times) = match mark {
            '|' | ' ' | '\n' => continue,
            '.' => {
                step += 1;
                continue;
            }
            'X' => (1.0, false, 1),
            'x' => (0.8, false, 1),
            'o' => (0.55, false, 1),
            ',' => (0.3, false, 1),
            'H' => (1.0, true, 1),
            'h' => (0.65, true, 1),
            'r' => (0.6, false, 2),
            't' => (0.6, false, 3),
            _ => return Err(format!("{mark:?} is not a drum hit")),
        };
        for turn in 0..times {
            strokes.push(Stroke {
                step: step as f32 + turn as f32 / times as f32,
                steps: 1.0 / times as f32,
                notes: [60; MOST_NOTES],
                count: 1,
                strength,
                slide: false,
                second,
            });
        }
        step += 1;
    }
    Ok((strokes, step))
}

fn read_melody(line: &str) -> Result<(Vec<Stroke>, usize), String> {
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
            let (what, slide) = match what.strip_prefix('~') {
                Some(rest) => (rest, true),
                None => (what, false),
            };
            let (what, strength) = match (what.strip_suffix('!'), what.strip_suffix(',')) {
                (Some(rest), _) => (rest, 1.0),
                (_, Some(rest)) => (rest, 0.6),
                _ => (what, 0.86),
            };
            let mut notes = [0; MOST_NOTES];
            let mut count = 0;
            for name in what.split('+') {
                let slot = notes
                    .get_mut(count)
                    .ok_or_else(|| format!("{word} has more than {MOST_NOTES} notes"))?;
                *slot = read_note(name).ok_or_else(|| format!("{name:?} is not a note"))?;
                count += 1;
            }
            strokes.push(Stroke {
                step: step as f32,
                steps: steps as f32,
                notes,
                count: count as u8,
                strength,
                slide,
                second: false,
            });
        }
        step += steps;
    }
    Ok((strokes, step))
}

/// `C4` is 60. Sharps are `#`, flats are `b`.
fn read_note(name: &str) -> Option<u8> {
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
        moods = ["race"]
        bpm = 120
        swing = 0.2
        form = ["a", "b"]
        drop_bar = 2
        [track.kick]
        voice = "kick"
        gain = 1.0
        riff.main = "X... x... X... x..."
        riff.roll = "rrrr rrrr tttt tttt"
        [track.bass]
        voice = "bass"
        gain = 1.0
        riff.main = "D1:4 .:4 F#1!:4 ~Eb1:4"
        [part.a]
        bars = 2
        play = { kick = "main" }
        end = { kick = "roll" }
        [part.b]
        bars = 1
        play = { bass = "main" }
    "#;

    #[test]
    fn a_song_becomes_strokes_in_time() -> Result<(), MusicError> {
        let song = Song::from_toml("prova", SONG)?;
        assert_eq!(song.bars, 3);
        assert_eq!(song.length_s(), 6.0);
        assert_eq!(song.drop_s(), 4.0);
        let line = |name: &str| {
            song.tracks
                .iter()
                .find(|(track, _, _)| track == name)
                .map(|(_, _, line)| line.clone())
                .unwrap_or_default()
        };
        let kick = line("kick");
        assert_eq!(kick.len(), 4 + 8 * 2 + 8 * 3);
        assert_eq!(kick[1].at_s, 0.5);
        let bass = line("bass");
        let notes: Vec<u8> = bass.iter().map(|hit| hit.notes[0]).collect();
        assert_eq!(notes, [26, 30, 27]);
        assert_eq!(bass[0].at_s, 4.0);
        assert!(bass[2].slide && bass[1].strength > bass[0].strength);
        Ok(())
    }

    #[test]
    fn mistakes_say_where_they_are() {
        for (wrong, right, clue) in [
            ("X... x... X... x...", "X... x... X...", "12 sixteenths"),
            ("F#1!:4", "H1:4", "not a note"),
            (
                "play = { bass = \"main\" }",
                "play = { bas = \"main\" }",
                "bas",
            ),
            (
                "form = [\"a\", \"b\"]",
                "form = [\"c\"]",
                "no part called c",
            ),
            (
                "voice = \"bass\"\n",
                "voice = \"bass\"\nshape = { nope = 1 }\n",
                "nope",
            ),
        ] {
            let said = Song::from_toml("prova", &SONG.replace(wrong, right))
                .map_or_else(|error| error.to_string(), |_| "nothing".into());
            assert!(said.contains(clue), "{said}");
        }
    }
}
