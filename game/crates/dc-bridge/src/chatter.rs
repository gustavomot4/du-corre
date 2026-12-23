//! The murmur of people talking, for whoever places it in the street.

use std::thread::JoinHandle;

use dc_audio::Loop;
use godot::classes::AudioStreamWav;
use godot::prelude::*;

use crate::car_sound::wav;

/// Makes the murmur off the main thread, once.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcChatter {
    pending: Option<JoinHandle<Loop>>,
}

#[godot_api]
impl DcChatter {
    #[func]
    fn make(&mut self, seed: u32) {
        if self.pending.is_none() {
            self.pending = Some(std::thread::spawn(move || dc_audio::chatter(seed)));
        }
    }

    /// The murmur, once. Null while it is not ready.
    #[func]
    fn made(&mut self) -> Option<Gd<AudioStreamWav>> {
        let pending = self.pending.take()?;
        if !pending.is_finished() {
            self.pending = Some(pending);
            return None;
        }
        match pending.join() {
            Ok(sound) => Some(wav(&sound.samples, true)),
            Err(_) => {
                godot_error!("DcChatter: could not make the murmur");
                None
            }
        }
    }
}

impl Drop for DcChatter {
    fn drop(&mut self) {
        // Quitting unloads this library: see DcCarSound.
        if let Some(pending) = self.pending.take() {
            let _ = pending.join();
        }
    }
}
