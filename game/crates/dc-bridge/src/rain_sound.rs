//! The node that lets the rain be heard: in the street, or drumming on the roof
//! when the player sits inside the car.

use std::thread::JoinHandle;

use dc_audio::Loop;
use godot::classes::AudioStreamPlayer;
use godot::prelude::*;

use crate::car_sound::{SILENCE, wav};

/// Gain of the street and of the roof, heard in the open.
const OUTSIDE: [f32; 2] = [0.24, 0.0];
/// The same, heard from the driver's seat.
const INSIDE: [f32; 2] = [0.05, 0.34];
const WIPE_GAIN: f32 = 0.16;
/// Time the rain takes to follow the weather or the camera, s.
const FADE_S: f32 = 0.18;

struct Bank {
    street: Loop,
    roof: Loop,
    wipe: Vec<i16>,
}

struct Players {
    loops: [Gd<AudioStreamPlayer>; 2],
    wipe: Gd<AudioStreamPlayer>,
}

/// Rain with no place in the world: it is everywhere around the listener.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct DcRainSound {
    /// How hard it rains, 0..1.
    #[export(range = (0.0, 1.0))]
    rain: f32,
    /// Whether the listener is inside the car.
    #[var]
    inside: bool,
    #[export]
    #[init(val = 5)]
    seed: u32,
    gains: [f32; 2],
    pending: Option<JoinHandle<Bank>>,
    players: Option<Players>,
    base: Base<Node>,
}

#[godot_api]
impl INode for DcRainSound {
    fn process(&mut self, delta: f64) {
        if self.players.is_none() && (self.rain <= 0.0 || !self.load()) {
            return;
        }
        let place = if self.inside { INSIDE } else { OUTSIDE };
        let blend = 1.0 - (-delta as f32 / FADE_S).exp();
        for (gain, full) in self.gains.iter_mut().zip(place) {
            *gain += (full * self.rain - *gain) * blend;
        }
        let gains = self.gains;
        if let Some(players) = self.players.as_mut() {
            for (player, gain) in players.loops.iter_mut().zip(gains) {
                player.set_volume_linear(gain.max(SILENCE));
            }
        }
    }

    fn exit_tree(&mut self) {
        // Quitting unloads this library: see DcCarSound.
        if let Some(pending) = self.pending.take() {
            let _ = pending.join();
        }
    }
}

#[godot_api]
impl DcRainSound {
    /// Plays one stroke of the wipers. Heard only from inside.
    #[func]
    fn wipe(&mut self) {
        if !self.inside {
            return;
        }
        if let Some(players) = self.players.as_mut() {
            players.wipe.play();
        }
    }

    /// Current gain of the street and of the roof, for tests.
    #[func]
    fn levels(&self) -> Vector2 {
        Vector2::new(self.gains[0], self.gains[1])
    }

    /// Makes the sounds off the main thread the first time it rains. True once
    /// they play.
    fn load(&mut self) -> bool {
        let Some(pending) = self.pending.take() else {
            let seed = self.seed;
            self.pending = Some(std::thread::spawn(move || Bank {
                street: dc_audio::rain_street(seed),
                roof: dc_audio::rain_roof(seed),
                wipe: dc_audio::wiper_stroke(seed),
            }));
            return false;
        };
        if !pending.is_finished() {
            self.pending = Some(pending);
            return false;
        }
        let Ok(bank) = pending.join() else {
            godot_error!("DcRainSound: could not make the rain");
            self.base_mut().set_process(false);
            return false;
        };
        let loops = [&bank.street, &bank.roof].map(|sound| {
            let mut player = self.player(&sound.samples, true, SILENCE);
            player.play();
            player
        });
        let wipe = self.player(&bank.wipe, false, WIPE_GAIN);
        self.players = Some(Players { loops, wipe });
        true
    }

    fn player(&mut self, samples: &[i16], looping: bool, gain: f32) -> Gd<AudioStreamPlayer> {
        let mut player = AudioStreamPlayer::new_alloc();
        player.set_stream(&wav(samples, looping));
        // The street, as opposed to the music: shared/sound/buses.gd.
        player.set_bus("World");
        player.set_volume_linear(gain);
        self.base_mut().add_child(&player);
        player
    }
}
