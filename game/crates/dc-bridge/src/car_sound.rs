//! `DcCarSound`: plays the synthesised sounds of `dc-audio` for one car.
//!
//! The loops are computed off the main thread when the car appears, then live
//! in Godot's mixer. Each frame only gains and pitches change, as
//! `dc_audio::Performance` says. The engine uses the idea of VDrift's
//! `src/carsound.cpp` (GPL-3.0-or-later): loops at fixed rpm, crossfaded and
//! pitched, with load and overrun versions.

use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use dc_audio::{Bank, EngineVoice, Moment, Performance, SAMPLE_RATE, Shot, Track, mix_engine};
use godot::classes::audio_stream_wav::{Format, LoopMode};
use godot::classes::{AudioServer, AudioStreamPlayer, AudioStreamWav, INode, Node};
use godot::prelude::*;

use crate::car::DcCar;

/// Gain that counts as silence, so that the decibels stay finite.
pub(crate) const SILENCE: f32 = 1.0e-4;
/// The mixer rounds each step a little, so in time the engine loops drift apart.
/// Restarting them together lines them up again; a gear change hides it.
const REALIGN_S: f32 = 120.0;
/// Handing the sounds of a car to the engine takes about this much of each frame,
/// for whoever turns up in the middle of a drive.
const HAND_OVER: Duration = Duration::from_micros(800);

/// One engine rpm: its loaded and its overrun loop.
struct EngineLayer {
    rpm: f32,
    players: [Gd<AudioStreamPlayer>; 2],
}

struct Players {
    engine: Vec<EngineLayer>,
    /// One for each of [`Track::ALL`].
    loops: Vec<Gd<AudioStreamPlayer>>,
    /// One for each of [`Shot::ALL`].
    shots: Vec<Gd<AudioStreamPlayer>>,
}

/// The sound of the car the player drives, or of a rival. The listener is always
/// beside the first, so nothing here has a place in the world.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct DcCarSound {
    /// The `DcCar` to listen to.
    #[export]
    car_path: NodePath,
    /// Exhaust: 0 is stock, 1 a loud aftermarket one.
    #[export(range = (0.0, 1.0))]
    #[init(val = 0.35)]
    exhaust: f32,
    /// Same seed, same car: change it to tell two cars apart.
    #[export]
    #[init(val = 3)]
    seed: u32,
    /// Audio bus to play on. The sounds have no place in the world, so whoever
    /// uses them for a car further away turns down and pans a bus of its own.
    #[export]
    #[init(val = StringName::from("World"))]
    bus: StringName,
    car: Option<Gd<DcCar>>,
    pending: Option<JoinHandle<Bank>>,
    /// The sounds just made, and those of them that the engine already has.
    handing: Option<(Bank, Vec<Gd<AudioStreamWav>>)>,
    players: Option<Players>,
    /// What `players` sound like, to notice another engine or exhaust.
    voice: Option<EngineVoice>,
    now: Option<Performance>,
    last_gear: i32,
    since_aligned_s: f32,
    base: Base<Node>,
}

#[godot_api]
impl INode for DcCarSound {
    fn ready(&mut self) {
        self.car = self.base().try_get_node_as::<DcCar>(&self.car_path);
        if self.car.is_none() {
            godot_error!("DcCarSound: car_path does not point at a DcCar");
            self.base_mut().set_process(false);
        }
    }

    fn process(&mut self, delta: f64) {
        let Some(car) = self.car.clone().filter(|car| car.is_instance_valid()) else {
            return;
        };
        if self.players.is_none() && !self.load_bank(&car) {
            return;
        }
        if self.voice != self.voice_of(&car) {
            // Another engine or exhaust: silence, then its own sound.
            self.silence();
            return;
        }
        let Some(state) = car.bind().sound_state() else {
            return;
        };
        self.play(&state, delta as f32);
    }

    fn exit_tree(&mut self) {
        // Quitting unloads this library: a thread still inside it would crash
        // the game on the way out.
        if let Some(pending) = self.pending.take() {
            let _ = pending.join();
        }
    }
}

#[godot_api]
impl DcCarSound {
    /// Whether the sounds are ready and playing.
    #[func]
    fn is_sounding(&self) -> bool {
        self.players.is_some()
    }

    /// Current gain of a voice, for tests: "engine", "load", "limiter",
    /// "squeal" (any tyre on dry ground), "lock", "spin", "hiss", "scrub",
    /// "brake", "abs", "road", "cobble", "wind", "horn", "turbo" or "nitro".
    #[func]
    fn level(&self, voice: GString) -> f64 {
        let Some(now) = self.now.as_ref() else {
            return 0.0;
        };
        let most = |tracks: &[Track]| {
            tracks
                .iter()
                .map(|&track| now.voice(track).gain)
                .fold(0.0, f32::max)
        };
        let gain = match voice.to_string().as_str() {
            "engine" => now.engine,
            "load" => now.load,
            "limiter" => most(&[Track::Limiter]),
            "squeal" => most(&[Track::HowlFront, Track::HowlRear, Track::Lock, Track::Spin]),
            "lock" => most(&[Track::Lock]),
            "spin" => most(&[Track::Spin]),
            "hiss" => most(&[Track::Hiss]),
            "scrub" => most(&[Track::Scrub]),
            "brake" => most(&[Track::BrakeRub]),
            "abs" => most(&[Track::Abs]),
            "road" => most(&[Track::Road]),
            "cobble" => most(&[Track::Cobble]),
            "wind" => most(&[Track::Wind]),
            "horn" => most(&[Track::Horn]),
            "turbo" => most(&[Track::Turbo]),
            "nitro" => most(&[Track::Nitro]),
            other => {
                godot_error!("DcCarSound: no voice called {other}");
                0.0
            }
        };
        f64::from(gain)
    }

    /// The car's engine with this node's exhaust on top of the installed one.
    fn voice_of(&self, car: &Gd<DcCar>) -> Option<EngineVoice> {
        let mut voice = car.bind().engine_voice()?;
        voice.character = 1.0 - (1.0 - self.exhaust) * (1.0 - voice.character);
        // Two cars of a kind are still two cars.
        voice.seed = voice.seed.wrapping_mul(97).wrapping_add(self.seed);
        Some(voice)
    }

    fn silence(&mut self) {
        self.players = None;
        self.handing = None;
        self.now = None;
        for mut player in self.base().get_children().iter_shared() {
            player.queue_free();
        }
    }

    /// Starts the synthesis once, then collects it, a little per frame. True when
    /// ready.
    fn load_bank(&mut self, car: &Gd<DcCar>) -> bool {
        if let Some((bank, mut streams)) = self.handing.take() {
            let start = Instant::now();
            while let Some(stream) = stream(&bank, streams.len()) {
                streams.push(stream);
                if start.elapsed() > HAND_OVER {
                    self.handing = Some((bank, streams));
                    return false;
                }
            }
            self.players = Some(self.build(&bank, streams));
            self.now = self.voice.as_ref().map(Performance::new);
            return true;
        }
        let Some(pending) = self.pending.take() else {
            let Some(voice) = self.voice_of(car) else {
                return false;
            };
            self.voice = Some(voice.clone());
            self.pending = Some(std::thread::spawn(move || Bank::new(&voice)));
            return false;
        };
        if !pending.is_finished() {
            self.pending = Some(pending);
            return false;
        }
        match pending.join() {
            Ok(bank) => {
                self.handing = Some((bank, Vec::new()));
                false
            }
            Err(_) => {
                godot_error!("DcCarSound: the synthesis failed; the car stays silent");
                self.base_mut().set_process(false);
                false
            }
        }
    }

    /// The players of what `stream` tells, in its order.
    fn build(&mut self, bank: &Bank, streams: Vec<Gd<AudioStreamWav>>) -> Players {
        let mut all = streams.into_iter().map(|stream| {
            let mut player = self.player();
            player.set_stream(&stream);
            player
        });
        let mut engine = Vec::new();
        for layer in &bank.engine {
            if let (Some(on), Some(off)) = (all.next(), all.next()) {
                engine.push(EngineLayer {
                    rpm: layer.rpm,
                    players: [on, off],
                });
            }
        }
        let mut loops: Vec<_> = all.by_ref().take(Track::ALL.len()).collect();
        let mut shots: Vec<_> = all.collect();
        for (player, track) in loops.iter_mut().zip(Track::ALL) {
            player.play_ex().from_position(track.starts_s()).done();
        }
        for player in &mut shots {
            player.set_max_polyphony(3);
        }
        let mut players = Players {
            engine,
            loops,
            shots,
        };
        players.start_engine();
        players
    }

    fn player(&mut self) -> Gd<AudioStreamPlayer> {
        let mut player = AudioStreamPlayer::new_alloc();
        player.set_bus(&self.bus);
        player.set_volume_linear(SILENCE);
        self.base_mut().add_child(&player);
        player
    }

    fn play(&mut self, state: &Moment, dt_s: f32) {
        let (Some(now), Some(players)) = (self.now.as_mut(), self.players.as_mut()) else {
            return;
        };
        now.update(state, dt_s);
        self.since_aligned_s += dt_s;
        if state.gear != self.last_gear {
            self.last_gear = state.gear;
            if self.since_aligned_s > REALIGN_S {
                self.since_aligned_s = 0.0;
                players.start_engine();
            }
        }
        for hit in now.hits() {
            let player = &mut players.shots[hit.shot.index()];
            player.set_volume_linear(hit.gain);
            player.set_pitch_scale(hit.pitch);
            player.play();
        }
        players.apply(now);
    }
}

impl Players {
    /// Every engine loop always turns, heard or not, and they all start and
    /// change speed between the same two mixing steps. That keeps their firings
    /// together: layers out of step cancel each other, with holes of 10 dB in
    /// the note.
    fn start_engine(&mut self) {
        let mut server = AudioServer::singleton();
        server.lock();
        for player in self.engine.iter_mut().flat_map(|l| &mut l.players) {
            player.play();
        }
        server.unlock();
    }

    fn apply(&mut self, now: &Performance) {
        let gains = now.engine_gains();
        let rpm = now.engine_rpm();
        let rpms: Vec<f32> = self.engine.iter().map(|layer| layer.rpm).collect();
        let mix = mix_engine(&rpms, rpm);
        let mut server = AudioServer::singleton();
        server.lock();
        for (index, layer) in self.engine.iter_mut().enumerate() {
            let share: f32 = mix
                .iter()
                .filter(|m| m.index == index)
                .map(|m| m.gain)
                .sum();
            for (player, gain) in layer.players.iter_mut().zip(gains) {
                player.set_pitch_scale((rpm / layer.rpm).max(0.01));
                player.set_volume_linear((share * gain).max(SILENCE));
            }
        }
        for (player, track) in self.loops.iter_mut().zip(Track::ALL) {
            let voice = now.voice(track);
            player.set_volume_linear(voice.gain.max(SILENCE));
            player.set_pitch_scale(voice.pitch.max(0.01));
            // Its loop starts at a cut: the first thing heard is the silence.
            if track == Track::Limiter && now.limiter_starts() {
                player.play();
            }
        }
        server.unlock();
    }
}

/// Each sound of a car: the engine, loaded and overrun, then the loops and the
/// shots. `None` past the last one.
fn stream(bank: &Bank, index: usize) -> Option<Gd<AudioStreamWav>> {
    if let Some(layer) = bank.engine.get(index / 2) {
        let sound = [&layer.on, &layer.off][index % 2];
        return Some(wav(&sound.samples, true));
    }
    let index = index - bank.engine.len() * 2;
    if let Some(track) = Track::ALL.get(index) {
        return Some(wav(bank.track(*track), true));
    }
    let shot = Shot::ALL.get(index - Track::ALL.len())?;
    Some(wav(bank.shot(*shot), false))
}

pub(crate) fn wav(samples: &[i16], looping: bool) -> Gd<AudioStreamWav> {
    // The mixer interpolates with the sample after the loop's end. Without the
    // start repeated there, every lap clicks.
    let guard = samples.iter().take(if looping { 4 } else { 0 });
    let bytes: Vec<u8> = samples
        .iter()
        .chain(guard)
        .flat_map(|s| s.to_le_bytes())
        .collect();
    let mut stream = AudioStreamWav::new_gd();
    stream.set_format(Format::FORMAT_16_BITS);
    stream.set_mix_rate(SAMPLE_RATE as i32);
    stream.set_stereo(false);
    stream.set_data(&PackedByteArray::from(bytes));
    if looping {
        stream.set_loop_mode(LoopMode::FORWARD);
        stream.set_loop_begin(0);
        stream.set_loop_end(samples.len() as i32);
    }
    stream
}
