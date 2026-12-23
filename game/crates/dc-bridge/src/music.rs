//! The songs of the game, for whoever plays them.
//!
//! The studio in `tools/music` leaves finished songs, with voices, outside the
//! repository. When one is missing, this node plays its sheet with instruments
//! only, so a fresh copy of the project still has music.

use std::thread::JoinHandle;

use dc_music::{Mood, Recording, Song};
use godot::classes::AudioStreamWav;
use godot::prelude::*;

use crate::car_sound::wav;

/// Knows every song and makes one at a time, off the main thread.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcMusic {
    songs: Vec<Song>,
    pending: Option<JoinHandle<Recording>>,
}

#[godot_api]
impl DcMusic {
    /// Every song: `id`, `title`, `artist`, `moods`, `length` and `drop`, the
    /// second where the song takes off.
    #[func]
    fn songs(&mut self) -> Array<VarDictionary> {
        self.read();
        self.songs
            .iter()
            .map(|song| {
                let moods: PackedStringArray = song
                    .moods
                    .iter()
                    .map(|mood| GString::from(name(*mood)))
                    .collect();
                vdict! {
                    "id" => song.id.as_str(),
                    "title" => song.title.as_str(),
                    "artist" => song.artist.as_str(),
                    "moods" => &moods,
                    "length" => song.length_s(),
                    "drop" => song.drop_s(),
                }
            })
            .collect()
    }

    /// Starts playing the sheet of a song. False when there is no such song or
    /// another one is still being made.
    #[func]
    fn make(&mut self, id: GString) -> bool {
        self.read();
        let id = id.to_string();
        let Some(song) = self.songs.iter().find(|song| song.id == id) else {
            return false;
        };
        if self.pending.is_some() {
            return false;
        }
        let song = song.clone();
        self.pending = Some(std::thread::spawn(move || {
            dc_music::master(&dc_music::play(&song))
        }));
        true
    }

    /// The song asked with `make`, once. Null while it is not ready.
    #[func]
    fn made(&mut self) -> Option<Gd<AudioStreamWav>> {
        let pending = self.pending.take()?;
        if !pending.is_finished() {
            self.pending = Some(pending);
            return None;
        }
        match pending.join() {
            Ok(recording) => {
                let mut stream = wav(&recording.samples, false);
                stream.set_stereo(true);
                Some(stream)
            }
            Err(_) => {
                godot_error!("DcMusic: could not make the song");
                None
            }
        }
    }

    fn read(&mut self) {
        if self.songs.is_empty() {
            match dc_music::catalog() {
                Ok(songs) => self.songs = songs,
                Err(error) => godot_error!("DcMusic: {error}"),
            }
        }
    }
}

impl Drop for DcMusic {
    fn drop(&mut self) {
        // Quitting unloads this library: see DcCarSound.
        if let Some(pending) = self.pending.take() {
            let _ = pending.join();
        }
    }
}

const fn name(mood: Mood) -> &'static str {
    match mood {
        Mood::Menu => "menu",
        Mood::Street => "street",
        Mood::Race => "race",
        Mood::Chase => "chase",
    }
}
