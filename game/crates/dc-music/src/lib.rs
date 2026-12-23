//! The soundtrack of Du Corre.
//!
//! A song is a text file in `game/data/music`: tempo, instruments, riffs and the
//! order of its parts. This crate reads it and plays it with synthesised
//! instruments, no recorded samples, always the same for the same file. The
//! voices are laid on top by `tools/music`, which reads the same files; without
//! them the game plays what this crate renders.
//!
//! The drums, the 808, the cowbell and the low brass began as the instruments
//! Antigravity wrote for the first three songs, kept because the owner liked them.

mod baile;
mod drums;
mod effects;
mod instrument;
mod keys;
mod mixer;
mod score;
mod space;
mod tones;

pub use mixer::{Recording, Tape, level_db, master, play};
pub use score::{Mood, MusicError, Song};

/// Every song that ships with the game, as (id, text).
const SHEETS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/songs.rs"));

/// Reads every song of the game, in order of id.
pub fn catalog() -> Result<Vec<Song>, MusicError> {
    SHEETS
        .iter()
        .map(|(id, text)| Song::from_toml(id, text))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_song_can_be_read_and_every_moment_has_a_choice() -> Result<(), MusicError> {
        let songs = catalog()?;
        for mood in Mood::ALL {
            let fitting = songs.iter().filter(|song| song.fits(mood)).count();
            assert!(fitting >= 2, "{mood:?} has {fitting} songs");
        }
        Ok(())
    }
}
