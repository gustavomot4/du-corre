//! `DcGuitar`: the songs of the buskers, for whoever places them in the street.

use std::thread::JoinHandle;

use godot::prelude::*;

/// Samples handed over at a time.
const PIECE: usize = 200_000;

/// Plays one song at a time, off the main thread.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcGuitar {
    pending: Option<JoinHandle<Vec<i16>>>,
    /// The song just played, and how much of it was taken.
    song: Vec<i16>,
    taken: usize,
}

#[godot_api]
impl DcGuitar {
    /// Starts playing a song. False when there is no such song or another one is
    /// still being made.
    #[func]
    fn make(&mut self, id: GString) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let song = match dc_music::song(&id.to_string()) {
            Some(Ok(song)) => song,
            Some(Err(error)) => {
                godot_error!("DcGuitar: {id}: {error}");
                return false;
            }
            None => return false,
        };
        self.pending = Some(std::thread::spawn(move || dc_music::play(&song)));
        true
    }

    /// The next piece of the song asked with `make`, 16 bits and stereo: a whole
    /// song is megabytes, too much to hand over in one frame. Empty while it is
    /// not ready, and after the end.
    #[func]
    fn piece(&mut self) -> PackedByteArray {
        if let Some(pending) = self.pending.take_if(|p| p.is_finished()) {
            match pending.join() {
                Ok(song) => (self.song, self.taken) = (song, 0),
                Err(_) => godot_error!("DcGuitar: could not play the song"),
            }
        }
        let end = (self.taken + PIECE).min(self.song.len());
        let piece = &self.song[self.taken..end];
        let bytes: Vec<u8> = piece.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.taken = end;
        PackedByteArray::from(bytes)
    }

    /// Whether there is more to come from `piece`, now or later.
    #[func]
    fn is_playing(&self) -> bool {
        self.pending.is_some() || self.taken < self.song.len()
    }
}

impl Drop for DcGuitar {
    fn drop(&mut self) {
        // Quitting unloads this library: see DcCarSound.
        if let Some(pending) = self.pending.take() {
            let _ = pending.join();
        }
    }
}
