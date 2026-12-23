//! `DcGuitar`: the songs of the buskers, for whoever places them in the street.

use std::thread::JoinHandle;

use godot::classes::AudioStreamWav;
use godot::classes::audio_stream_wav::LoopMode;
use godot::prelude::*;

use crate::car_sound::wav;

/// Plays one song at a time, off the main thread.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcGuitar {
    pending: Option<JoinHandle<Vec<i16>>>,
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

    /// The song asked with `make`, once, going round and round. Null while it is
    /// not ready.
    #[func]
    fn made(&mut self) -> Option<Gd<AudioStreamWav>> {
        let pending = self.pending.take()?;
        if !pending.is_finished() {
            self.pending = Some(pending);
            return None;
        }
        match pending.join() {
            Ok(samples) => {
                let mut stream = wav(&samples, false);
                stream.set_stereo(true);
                stream.set_loop_mode(LoopMode::FORWARD);
                stream.set_loop_end(samples.len() as i32 / 2);
                Some(stream)
            }
            Err(_) => {
                godot_error!("DcGuitar: could not play the song");
                None
            }
        }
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
