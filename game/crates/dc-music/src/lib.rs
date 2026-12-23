//! The guitar of whoever plays on the pavement.
//!
//! The soundtrack is recorded, but none of its songs is somebody alone with a
//! guitar. These are text files in `game/data/music`, read by `sheet.rs` and
//! played on synthesised strings, always the same for the same file.

mod guitar;
mod player;
mod room;
mod sheet;

pub use player::play;
pub use sheet::{SheetError, Song};

/// Every song of the buskers, as (id, text).
pub const SHEETS: [(&str, &str); 2] = [
    (
        "violao-calcada",
        include_str!("../../../data/music/violao-calcada.toml"),
    ),
    (
        "violao-ladeira",
        include_str!("../../../data/music/violao-ladeira.toml"),
    ),
];

/// Reads a song of the buskers. `None` when there is none with this id.
pub fn song(id: &str) -> Option<Result<Song, SheetError>> {
    let (_, text) = SHEETS.iter().find(|(known, _)| *known == id)?;
    Some(Song::from_toml(text))
}
