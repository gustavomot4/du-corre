//! `DcCarSound`: plays the synthesised sounds of `dc-audio` for one car.
//!
//! The loops are computed off the main thread when the car appears, then live
//! in Godot's mixer. Each frame only gains and pitches change. The engine uses
//! the idea of VDrift's `src/carsound.cpp` (GPL-3.0-or-later): loops at fixed
//! rpm, crossfaded and pitched, with load and overrun versions.

use std::thread::JoinHandle;

use dc_audio::{EngineVoice, Loop, SAMPLE_RATE, mix_engine};
use godot::classes::audio_stream_wav::{Format, LoopMode};
use godot::classes::{AudioServer, AudioStreamPlayer, AudioStreamWav, INode, Node};
use godot::prelude::*;

use crate::car::{DcCar, TyreTrace};

/// Gain that counts as silence, so that the decibels stay finite.
pub(crate) const SILENCE: f32 = 1.0e-4;
/// The pedal moves in one step; air and fuel take a moment to follow.
const LOAD_RISE_S: f32 = 0.045;
const LOAD_FALL_S: f32 = 0.09;
/// Tyres and wind fade over this time, against clicks and chatter.
const FADE_S: f32 = 0.06;
/// A horn starts and stops with its button.
const HORN_FADE_S: f32 = 0.012;
const HORN_GAIN: f32 = 0.55;
/// Fuel cut of the rev limiter: short enough to stutter, not to die.
const LIMITER_CUT_S: f32 = 0.055;
/// Horizontal jolt of a crash, m/s²: tyres alone cannot reach the first value.
const CRASH_FROM: f32 = 26.0;
const CRASH_FULL: f32 = 170.0;
/// Vertical jolt of a bump, a kerb or a landing, m/s².
const BUMP_FROM: f32 = 9.0;
const BUMP_FULL: f32 = 60.0;
const HIT_GAP_S: f32 = 0.14;
const POP_GAIN: f32 = 0.5;
const HISS_GAIN: f32 = 0.34;
/// The mixer rounds each step a little, so in time the engine loops drift apart.
/// Restarting them together lines them up again; a gear change hides it.
const REALIGN_S: f32 = 120.0;

/// What the car is doing, as far as the ear is concerned.
#[derive(Debug, Clone, Copy, Default)]
pub struct SoundState {
    pub rpm: f32,
    pub idle_rpm: f32,
    pub redline_rpm: f32,
    pub throttle: f32,
    pub gear: i32,
    pub shifting: bool,
    pub speed_mps: f32,
    /// Vertical and horizontal parts of the last jolt, m/s².
    pub bump: f32,
    pub crash: f32,
    pub tyres: [TyreTrace; 4],
    pub horn: bool,
    /// Turbo pressure and flow of the nitrous, 0..=1.
    pub boost: f32,
    pub nitro: f32,
    /// Pops of the exhaust and hisses of the relief valve so far, and how hard
    /// the last of each was.
    pub pops: (u32, f32),
    pub hisses: (u32, f32),
}

/// Gain and pitch of one looping voice.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Voice {
    gain: f32,
    pitch: f32,
}

/// Index of each rolling and sliding loop in [`Levels::loops`].
#[derive(Debug, Clone, Copy)]
enum Track {
    SquealFront,
    SquealRear,
    Scrub,
    Road,
    Cobble,
    Wind,
    Horn,
    Turbo,
    Nitro,
}

const TRACKS: usize = 9;

/// Everything that sounds this frame. Pure numbers, tested without an engine.
#[derive(Debug, Clone, Default)]
struct Levels {
    /// Smoothed engine load, 0..=1.
    load: f32,
    limiter_s: f32,
    clock_s: f32,
    /// How close to idle, 0..=1.
    idling: f32,
    engine: f32,
    loops: [Voice; TRACKS],
}

impl Levels {
    fn update(&mut self, car: &SoundState, dt_s: f32) {
        if car.redline_rpm > 0.0 && car.rpm >= car.redline_rpm * 0.995 {
            self.limiter_s = LIMITER_CUT_S;
        }
        self.limiter_s = (self.limiter_s - dt_s).max(0.0);
        // The driver lifts to change gear, even with the key held down.
        let cut = car.shifting || self.limiter_s > 0.0;
        let load = if cut { 0.0 } else { car.throttle };
        let time = if load > self.load {
            LOAD_RISE_S
        } else {
            LOAD_FALL_S
        };
        self.load += (load - self.load) * blend(dt_s, time);
        let revs = (car.rpm / car.redline_rpm.max(1.0)).clamp(0.0, 1.0);
        self.engine = 0.5 + 0.4 * revs;
        self.idling = (1.0 - (car.rpm - car.idle_rpm) / 400.0).clamp(0.0, 1.0);
        self.clock_s = (self.clock_s + dt_s) % 1_000.0;

        let speed = car.speed_mps.abs();
        let [fl, fr, rl, rr] = car.tyres;
        let pair = |a: f32, b: f32| (0.5 * (a * a + b * b)).sqrt();
        let cry = |tyre: TyreTrace| rubbing(&tyre) * (1.0 - tyre.wet) * (1.0 - tyre.loose);
        let rub = |tyre: TyreTrace| rubbing(&tyre) * tyre.wet.max(tyre.loose);
        let squeal = |a: TyreTrace, b: TyreTrace, detune: f32| Voice {
            gain: 0.42 * pair(cry(a), cry(b)),
            pitch: detune * (1.06 - 0.02 * a.slide_mps.max(b.slide_mps)).clamp(0.8, 1.06),
        };
        let mean = |of: fn(&TyreTrace) -> f32| car.tyres.iter().map(of).sum::<f32>() / 4.0;
        let ground = mean(|tyre| if tyre.touching { 1.0 } else { 0.0 });
        let stones = mean(|tyre| tyre.rough * (1.0 - tyre.loose));
        let soft = mean(|tyre| tyre.loose);
        let water = mean(|tyre| tyre.wet);

        let mut next = [Voice::default(); TRACKS];
        next[Track::SquealFront as usize] = squeal(fl, fr, 1.0);
        next[Track::SquealRear as usize] = squeal(rl, rr, 0.94);
        next[Track::Scrub as usize] = Voice {
            gain: 0.5 * pair(rub(fl).max(rub(fr)), rub(rl).max(rub(rr)))
                + 0.22 * soft * (speed / 20.0).min(1.0),
            pitch: 0.85 + 0.25 * (speed / 30.0).min(1.0),
        };
        next[Track::Road as usize] = Voice {
            gain: ground * (0.17 + 0.12 * water) * (speed / 25.0).min(1.2),
            pitch: 0.75 + speed / 64.0 + 0.25 * water,
        };
        next[Track::Cobble as usize] = Voice {
            gain: 0.75 * stones * (speed / 9.0).min(1.0),
            pitch: (speed / dc_audio::COBBLE_ROLL_MPS).clamp(0.3, 2.2),
        };
        next[Track::Wind as usize] = Voice {
            gain: 0.45 * (speed / 50.0).min(1.3).powi(2),
            pitch: 0.8 + speed / 150.0,
        };
        next[Track::Horn as usize] = Voice {
            gain: if car.horn { HORN_GAIN } else { 0.0 },
            pitch: 1.0,
        };
        next[Track::Turbo as usize] = Voice {
            gain: 0.5 * car.boost.powf(1.5) * (0.4 + 0.6 * self.load),
            pitch: 0.55 + 0.45 * car.boost,
        };
        next[Track::Nitro as usize] = Voice {
            gain: 0.6 * car.nitro,
            pitch: 1.0,
        };
        let smooth = blend(dt_s, FADE_S);
        let snap = blend(dt_s, HORN_FADE_S);
        for (index, (now, next)) in self.loops.iter_mut().zip(next).enumerate() {
            let k = if index == Track::Horn as usize {
                snap
            } else {
                smooth
            };
            now.gain += (next.gain - now.gain) * k;
            now.pitch = next.pitch;
        }
    }

    /// No engine holds its speed exactly, least of all at idle. It also hides
    /// that the loops repeat.
    fn wobble(&self) -> f32 {
        let drift = (1.9 * self.clock_s).sin() + 0.7 * (4.3 * self.clock_s + 1.0).sin();
        1.0 + (0.002 + 0.007 * self.idling) * drift
    }

    /// Gains of the loaded and the overrun loop, equal in power.
    fn engine_gains(&self) -> [f32; 2] {
        let angle = self.load.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
        [self.engine * angle.sin(), self.engine * angle.cos()]
    }
}

fn blend(dt_s: f32, time_s: f32) -> f32 {
    1.0 - (-dt_s / time_s).exp()
}

/// How loudly a tyre complains, 0..=1.
fn rubbing(tyre: &TyreTrace) -> f32 {
    if !tyre.touching {
        return 0.0;
    }
    ((tyre.slide_mps - 1.0) / 6.0).clamp(0.0, 1.0).sqrt() * tyre.load.clamp(0.0, 1.0)
}

/// Strength of a hit inside its range, 0 below it.
fn hit(jolt: f32, from: f32, full: f32) -> f32 {
    ((jolt - from) / (full - from)).clamp(0.0, 1.0)
}

struct Bank {
    engine: Vec<dc_audio::EngineLayer>,
    loops: [Loop; 8],
    clunk: Vec<i16>,
    impact: Vec<i16>,
    pop: Vec<i16>,
    hiss: Vec<i16>,
}

impl Bank {
    fn new(voice: &EngineVoice) -> Self {
        let seed = voice.seed;
        Self {
            engine: dc_audio::engine_layers(voice),
            loops: [
                dc_audio::tyre_squeal(seed),
                dc_audio::tyre_scrub(seed),
                dc_audio::road_roll(seed),
                dc_audio::cobble_roll(seed),
                dc_audio::wind(seed),
                dc_audio::horn(),
                dc_audio::turbo_whistle(seed),
                dc_audio::nitro_rush(seed),
            ],
            clunk: dc_audio::shift_clunk(seed),
            impact: dc_audio::impact(seed),
            pop: dc_audio::exhaust_pop(seed),
            hiss: dc_audio::blow_off(seed),
        }
    }
}

/// One engine rpm: its loaded and its overrun loop.
struct EngineLayer {
    rpm: f32,
    players: [Gd<AudioStreamPlayer>; 2],
}

struct Players {
    engine: Vec<EngineLayer>,
    loops: Vec<Gd<AudioStreamPlayer>>,
    clunk: Gd<AudioStreamPlayer>,
    impact: Gd<AudioStreamPlayer>,
    pop: Gd<AudioStreamPlayer>,
    hiss: Gd<AudioStreamPlayer>,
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
    players: Option<Players>,
    /// What `players` sound like, to notice another engine or exhaust.
    voice: Option<EngineVoice>,
    levels: Levels,
    last_gear: i32,
    /// Pops and hisses already played.
    heard: [u32; 2],
    since_hit_s: f32,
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
        let dt_s = delta as f32;
        self.levels.update(&state, dt_s);
        self.since_hit_s += dt_s;
        self.since_aligned_s += dt_s;
        self.play_hits(&state);
        if let Some(players) = self.players.as_mut() {
            players.apply(&self.levels, state.rpm);
        }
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

    /// Current gain of a voice, for tests: "engine", "load", "squeal",
    /// "scrub", "road", "cobble", "wind", "horn", "turbo" or "nitro".
    #[func]
    fn level(&self, voice: GString) -> f64 {
        let loops = &self.levels.loops;
        let gain = match voice.to_string().as_str() {
            "engine" => self.levels.engine,
            "load" => self.levels.load,
            "squeal" => loops[Track::SquealFront as usize]
                .gain
                .max(loops[Track::SquealRear as usize].gain),
            "scrub" => loops[Track::Scrub as usize].gain,
            "road" => loops[Track::Road as usize].gain,
            "cobble" => loops[Track::Cobble as usize].gain,
            "wind" => loops[Track::Wind as usize].gain,
            "horn" => loops[Track::Horn as usize].gain,
            "turbo" => loops[Track::Turbo as usize].gain,
            "nitro" => loops[Track::Nitro as usize].gain,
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
        voice.seed = self.seed;
        Some(voice)
    }

    fn silence(&mut self) {
        self.players = None;
        for mut player in self.base().get_children().iter_shared() {
            player.queue_free();
        }
    }

    /// Starts the synthesis once, then collects it. True when ready.
    fn load_bank(&mut self, car: &Gd<DcCar>) -> bool {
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
                self.players = Some(self.build(&bank));
                true
            }
            Err(_) => {
                godot_error!("DcCarSound: the synthesis failed; the car stays silent");
                self.base_mut().set_process(false);
                false
            }
        }
    }

    fn build(&mut self, bank: &Bank) -> Players {
        let [squeal, scrub, road, cobble, wind, horn, turbo, nitro] = &bank.loops;
        let loops = [
            squeal, squeal, scrub, road, cobble, wind, horn, turbo, nitro,
        ];
        let engine = bank
            .engine
            .iter()
            .map(|layer| EngineLayer {
                rpm: layer.rpm,
                players: [&layer.on, &layer.off].map(|sound| {
                    let mut player = self.player();
                    player.set_stream(&wav(&sound.samples, true));
                    player
                }),
            })
            .collect();
        let starts = [0.0, 1.4, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let mut players = Players {
            engine,
            loops: loops
                .into_iter()
                .zip(starts)
                .map(|(sound, start)| {
                    let mut player = self.player();
                    player.set_stream(&wav(&sound.samples, true));
                    player.play_ex().from_position(start).done();
                    player
                })
                .collect(),
            clunk: self.shot(&bank.clunk),
            impact: self.shot(&bank.impact),
            pop: self.shot(&bank.pop),
            hiss: self.shot(&bank.hiss),
        };
        players.start_engine();
        players
    }

    fn shot(&mut self, samples: &[i16]) -> Gd<AudioStreamPlayer> {
        let mut player = self.player();
        player.set_stream(&wav(samples, false));
        player.set_max_polyphony(3);
        player
    }

    fn player(&mut self) -> Gd<AudioStreamPlayer> {
        let mut player = AudioStreamPlayer::new_alloc();
        player.set_bus(&self.bus);
        player.set_volume_linear(SILENCE);
        self.base_mut().add_child(&player);
        player
    }

    fn play_hits(&mut self, state: &SoundState) {
        let Some(players) = self.players.as_mut() else {
            return;
        };
        if state.gear != self.last_gear {
            self.last_gear = state.gear;
            players.clunk.set_volume_linear(0.3);
            players.clunk.play();
            if self.since_aligned_s > REALIGN_S {
                self.since_aligned_s = 0.0;
                players.start_engine();
            }
        }
        let events = [
            (state.pops, &mut players.pop, POP_GAIN),
            (state.hisses, &mut players.hiss, HISS_GAIN),
        ];
        for (((count, force), player, most), heard) in events.into_iter().zip(&mut self.heard) {
            if count == *heard {
                continue;
            }
            *heard = count;
            player.set_volume_linear(most * force);
            // No two pops are alike, and a weaker one is thinner.
            player.set_pitch_scale(1.25 - 0.3 * force + 0.03 * (count % 5) as f32);
            player.play();
        }
        let crash = hit(state.crash, CRASH_FROM, CRASH_FULL);
        let bump = hit(state.bump, BUMP_FROM, BUMP_FULL);
        if self.since_hit_s < HIT_GAP_S || crash.max(bump) <= 0.0 {
            return;
        }
        self.since_hit_s = 0.0;
        // A bump is the suspension bottoming: lower and softer than metal.
        let (gain, pitch) = if crash > 0.0 {
            (0.35 + 0.65 * crash.sqrt(), 1.08 - 0.2 * crash)
        } else {
            (0.12 + 0.4 * bump, 0.62)
        };
        players.impact.set_volume_linear(gain);
        players.impact.set_pitch_scale(pitch);
        players.impact.play();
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

    fn apply(&mut self, levels: &Levels, rpm: f32) {
        let gains = levels.engine_gains();
        let rpms: Vec<f32> = self.engine.iter().map(|layer| layer.rpm).collect();
        let mix = mix_engine(&rpms, rpm);
        let turning = rpm * levels.wobble();
        let mut server = AudioServer::singleton();
        server.lock();
        for (index, layer) in self.engine.iter_mut().enumerate() {
            let share: f32 = mix
                .iter()
                .filter(|m| m.index == index)
                .map(|m| m.gain)
                .sum();
            for (player, gain) in layer.players.iter_mut().zip(gains) {
                player.set_pitch_scale((turning / layer.rpm).max(0.01));
                player.set_volume_linear((share * gain).max(SILENCE));
            }
        }
        server.unlock();
        for (player, voice) in self.loops.iter_mut().zip(levels.loops) {
            player.set_volume_linear(voice.gain.max(SILENCE));
            player.set_pitch_scale(voice.pitch.max(0.01));
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    const DT_S: f32 = 1.0 / 60.0;

    fn rolling(speed_mps: f32) -> SoundState {
        let tyre = TyreTrace {
            touching: true,
            load: 1.0,
            ..TyreTrace::default()
        };
        SoundState {
            rpm: 3_000.0,
            idle_rpm: 850.0,
            redline_rpm: 6_400.0,
            throttle: 0.5,
            gear: 2,
            speed_mps,
            tyres: [tyre; 4],
            ..SoundState::default()
        }
    }

    fn settled(state: &SoundState) -> Levels {
        let mut levels = Levels::default();
        for _ in 0..90 {
            levels.update(state, DT_S);
        }
        levels
    }

    fn gain(levels: &Levels, track: Track) -> f32 {
        levels.loops[track as usize].gain
    }

    #[test]
    fn a_parked_car_only_idles() {
        let levels = settled(&rolling(0.0));
        assert!(levels.loops.iter().all(|voice| voice.gain < 1e-3));
        assert!(levels.engine > 0.4);
    }

    #[test]
    fn sliding_squeals_on_dry_and_scrubs_on_wet() {
        let mut state = rolling(15.0);
        state.tyres[2].slide_mps = 8.0;
        state.tyres[3].slide_mps = 8.0;
        let dry = settled(&state);
        assert!(gain(&dry, Track::SquealRear) > 0.3);
        assert!(gain(&dry, Track::SquealFront) < 1e-3);
        assert!(gain(&dry, Track::Scrub) < 1e-3);
        for tyre in &mut state.tyres {
            tyre.wet = 1.0;
        }
        let wet = settled(&state);
        assert!(gain(&wet, Track::SquealRear) < 1e-3);
        assert!(gain(&wet, Track::Scrub) > 0.2);
    }

    #[test]
    fn wind_and_road_grow_with_speed() {
        let (slow, fast) = (settled(&rolling(10.0)), settled(&rolling(40.0)));
        for track in [Track::Road, Track::Wind] {
            assert!(gain(&fast, track) > 1.8 * gain(&slow, track));
        }
    }

    #[test]
    fn the_horn_starts_and_stops_with_the_button() {
        let mut state = rolling(0.0);
        let mut levels = settled(&state);
        state.horn = true;
        for _ in 0..4 {
            levels.update(&state, DT_S);
        }
        assert!(gain(&levels, Track::Horn) > 0.95 * HORN_GAIN);
        state.horn = false;
        for _ in 0..4 {
            levels.update(&state, DT_S);
        }
        assert!(gain(&levels, Track::Horn) < 0.05 * HORN_GAIN);
    }

    #[test]
    fn load_drops_while_changing_gear_and_on_the_limiter() {
        let mut state = rolling(15.0);
        state.throttle = 1.0;
        let mut levels = settled(&state);
        assert!(levels.load > 0.95);
        state.shifting = true;
        for _ in 0..12 {
            levels.update(&state, DT_S);
        }
        assert!(levels.load < 0.2, "{}", levels.load);
        state.shifting = false;
        state.rpm = state.redline_rpm;
        assert!(settled(&state).load < 0.1);
    }

    #[test]
    fn load_and_overrun_share_constant_power() {
        for step in 0..=10 {
            let levels = Levels {
                load: step as f32 / 10.0,
                engine: 0.8,
                ..Levels::default()
            };
            let [on, off] = levels.engine_gains();
            assert!((on.hypot(off) - 0.8).abs() < 1e-5);
        }
    }
}
