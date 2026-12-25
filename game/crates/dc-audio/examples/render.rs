//! Writes every sound to `generated/audio/` as WAV, plus two excerpts mixed the
//! way the game mixes them, for inspection by ear or by spectrogram.
//!
//! `cargo run --release -p dc-audio --example render`

use std::f32::consts::{FRAC_PI_2, TAU};
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::{fs, io};

use dc_audio::{EngineLayer, EngineVoice, Loop, SAMPLE_RATE, mix_engine};

const RATE: f32 = SAMPLE_RATE as f32;
/// The game changes gains and pitches once per frame.
const FRAME: usize = SAMPLE_RATE as usize / 60;

fn main() -> io::Result<()> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../generated/audio");
    fs::create_dir_all(&folder)?;

    let start = Instant::now();
    let voice = EngineVoice {
        idle_rpm: 850.0,
        redline_rpm: 6_400.0,
        cylinders: 4,
        character: 0.35,
        depth: 0.0,
        ticks: 1.0,
        seed: 3,
    };
    let layers = dc_audio::engine_layers(&voice);
    let engine_ms = start.elapsed().as_secs_f32() * 1e3;
    let loops = [
        ("squeal", dc_audio::tyre_squeal(1)),
        ("scrub", dc_audio::tyre_scrub(1)),
        ("road", dc_audio::road_roll(1)),
        ("cobble", dc_audio::cobble_roll(1)),
        ("wind", dc_audio::wind(1)),
        ("chatter", dc_audio::chatter(3)),
        ("horn", dc_audio::horn()),
    ];
    let clunk = dc_audio::shift_clunk(1);
    let hit = dc_audio::impact(1);
    let total_ms = start.elapsed().as_secs_f32() * 1e3;

    let mut bytes = 2 * (clunk.len() + hit.len());
    for layer in &layers {
        bytes += 2 * (layer.on.samples.len() + layer.off.samples.len());
        let rpm = layer.rpm.round();
        save(
            &folder.join(format!("engine_{rpm:04}_on.wav")),
            &layer.on.samples,
        )?;
        save(
            &folder.join(format!("engine_{rpm:04}_off.wav")),
            &layer.off.samples,
        )?;
    }
    for (name, sound) in &loops {
        bytes += 2 * sound.samples.len();
        save(&folder.join(format!("{name}.wav")), &sound.samples)?;
    }
    save(&folder.join("shift_clunk.wav"), &clunk)?;
    save(&folder.join("impact.wav"), &hit)?;
    for what in [
        dc_audio::Knock::Bin,
        dc_audio::Knock::Bags,
        dc_audio::Knock::Sign,
        dc_audio::Knock::Phone,
        dc_audio::Knock::Cone,
    ] {
        let name = format!("knock_{what:?}.wav").to_lowercase();
        save(&folder.join(name), &dc_audio::knock(what, 1))?;
    }
    println!(
        "{} engine layers in {engine_ms:.0} ms, everything in {total_ms:.0} ms, {:.2} MB",
        layers.len(),
        bytes as f32 / 1e6
    );

    let [(_, squeal), _, (_, road), _, (_, wind), ..] = &loops;
    // Players started together, and players that drifted apart.
    for (name, spread) in [("sweep", 0.0), ("sweep_drifted", 0.37)] {
        let excerpt = sweep(&layers, spread, road, wind, &clunk);
        save(&folder.join(format!("{name}.wav")), &excerpt)?;
    }
    save(&folder.join("glide.wav"), &glide(&layers, 0.0))?;
    save(&folder.join("glide_drifted.wav"), &glide(&layers, 0.37))?;
    save(&folder.join("drift.wav"), &drift(&layers, squeal, road))
}

/// A looping player, like Godot's: gain is ramped inside a frame.
struct Player<'a> {
    samples: &'a [i16],
    position: f64,
    gain: f32,
}

impl<'a> Player<'a> {
    fn new(sound: &'a Loop, position: f64) -> Self {
        Self {
            samples: &sound.samples,
            position,
            gain: 0.0,
        }
    }

    fn play(&mut self, out: &mut [f32], gain: f32, pitch: f32) {
        let len = self.samples.len();
        let step = (gain - self.gain) / out.len() as f32;
        for sample in out {
            let index = self.position as usize;
            let t = (self.position - index as f64) as f32;
            let a = f32::from(self.samples[index % len]);
            let b = f32::from(self.samples[(index + 1) % len]);
            self.gain += step;
            *sample += (a + (b - a) * t) / 32_768.0 * self.gain;
            self.position = (self.position + f64::from(pitch)) % len as f64;
        }
        self.gain = gain;
    }
}

struct Engine<'a> {
    rpms: Vec<f32>,
    players: Vec<[Player<'a>; 2]>,
}

impl<'a> Engine<'a> {
    /// `spread` starts each layer that many engine cycles after the previous.
    fn new(layers: &'a [EngineLayer], spread: f64) -> Self {
        let players = layers.iter().enumerate().map(|(index, layer)| {
            let cycle = 120.0 * f64::from(RATE) / f64::from(layer.rpm);
            let at = (index as f64 * spread).fract() * cycle;
            [Player::new(&layer.on, at), Player::new(&layer.off, at)]
        });
        Self {
            rpms: layers.iter().map(|layer| layer.rpm).collect(),
            players: players.collect(),
        }
    }

    fn play(&mut self, out: &mut [f32], rpm: f32, throttle: f32) {
        let load = throttle.clamp(0.0, 1.0) * FRAC_PI_2;
        let revs = ((rpm - 850.0) / 5_550.0).clamp(0.0, 1.0);
        let level = 0.55 + 0.45 * revs;
        let mix = mix_engine(&self.rpms, rpm);
        for (index, [on, off]) in self.players.iter_mut().enumerate() {
            let gain: f32 = mix
                .iter()
                .filter(|m| m.index == index)
                .map(|m| m.gain)
                .sum();
            let pitch = (rpm / self.rpms[index]).clamp(0.02, 4.0);
            on.play(out, level * gain * load.sin(), pitch);
            off.play(out, level * gain * load.cos(), pitch);
        }
    }
}

/// Value at `time_s` of a curve given as (second, value) corners.
fn curve(points: &[(f32, f32)], time_s: f32) -> f32 {
    let next = points.partition_point(|&(at, _)| at <= time_s);
    if next == 0 {
        return points[0].1;
    }
    let (from, a) = points[next - 1];
    points
        .get(next)
        .map_or(a, |&(to, b)| a + (b - a) * (time_s - from) / (to - from))
}

/// Idle, a blip, first to third with two shifts, and overrun back to idle.
fn sweep(layers: &[EngineLayer], spread: f64, road: &Loop, wind: &Loop, clunk: &[i16]) -> Vec<f32> {
    let rpm = [
        (0.0, 850.0),
        (1.5, 850.0),
        (1.9, 3_600.0),
        (2.7, 1_000.0),
        (3.0, 1_000.0),
        (5.0, 6_100.0),
        (5.11, 3_430.0),
        (7.4, 6_100.0),
        (7.51, 4_056.0),
        (9.3, 5_600.0),
        (11.6, 1_100.0),
        (12.0, 850.0),
    ];
    let throttle = [
        (0.0, 0.0),
        (1.5, 0.0),
        (1.55, 0.9),
        (1.9, 0.9),
        (1.95, 0.0),
        (3.0, 0.0),
        (3.1, 1.0),
        (4.98, 1.0),
        (5.0, 0.0),
        (5.11, 0.0),
        (5.16, 1.0),
        (7.38, 1.0),
        (7.4, 0.0),
        (7.51, 0.0),
        (7.56, 1.0),
        (9.3, 1.0),
        (9.4, 0.0),
    ];
    let speed = [
        (3.0, 0.0),
        (5.0, 13.0),
        (7.4, 23.5),
        (9.3, 32.0),
        (12.0, 24.0),
    ];
    let mut out = vec![0.0; (12.0 * RATE) as usize];
    let mut engine = Engine::new(layers, spread);
    let mut rolling = Player::new(road, 0.0);
    let mut air = Player::new(wind, 0.0);
    for (frame, chunk) in out.chunks_mut(FRAME).enumerate() {
        let now = (frame * FRAME) as f32 / RATE;
        engine.play(chunk, curve(&rpm, now), curve(&throttle, now));
        let mps = curve(&speed, now);
        rolling.play(chunk, 0.16 * (mps / 25.0).min(1.0), 0.75 + mps / 64.0);
        air.play(
            chunk,
            0.45 * (mps / 50.0).min(1.0).powi(2),
            0.8 + mps / 150.0,
        );
    }
    for at in [5.03, 7.43] {
        for (sample, &hit) in out[(at * RATE) as usize..].iter_mut().zip(clunk) {
            *sample += 0.35 * f32::from(hit) / 32_768.0;
        }
    }
    out
}

/// The engine alone, loaded, climbing slowly and evenly through every layer.
fn glide(layers: &[EngineLayer], spread: f64) -> Vec<f32> {
    let mut out = vec![0.0; (12.0 * RATE) as usize];
    let mut engine = Engine::new(layers, spread);
    let frames = out.len() / FRAME;
    for (frame, chunk) in out.chunks_mut(FRAME).enumerate() {
        let rpm = 850.0 * (6_400.0_f32 / 850.0).powf(frame as f32 / frames as f32);
        engine.play(chunk, rpm, 1.0);
    }
    out
}

/// Second gear, tail out, the driver feeding the throttle.
fn drift(layers: &[EngineLayer], squeal: &Loop, road: &Loop) -> Vec<f32> {
    let slide = [
        (0.8, 0.0),
        (1.3, 6.5),
        (2.5, 4.5),
        (3.2, 8.0),
        (4.6, 5.0),
        (5.4, 0.0),
    ];
    let mut out = vec![0.0; (6.0 * RATE) as usize];
    let mut engine = Engine::new(layers, 0.0);
    let mut tyres = [Player::new(squeal, 0.0), Player::new(squeal, 66_000.0)];
    let mut rolling = Player::new(road, 0.0);
    for (frame, chunk) in out.chunks_mut(FRAME).enumerate() {
        let now = (frame * FRAME) as f32 / RATE;
        let rpm = 4_300.0 + 700.0 * (TAU * 0.35 * now).sin();
        engine.play(chunk, rpm, 0.65 + 0.35 * (TAU * 0.8 * now).sin());
        let mps = curve(&slide, now);
        let gain = ((mps - 1.0) / 6.0).clamp(0.0, 1.0).sqrt() * 0.5;
        for (player, detune) in tyres.iter_mut().zip([1.0, 0.94]) {
            player.play(chunk, gain, detune * (1.06 - 0.02 * mps));
        }
        rolling.play(chunk, 0.08, 0.95);
    }
    out
}

trait Sample: Copy {
    fn pcm(self) -> i16;
}

impl Sample for i16 {
    fn pcm(self) -> i16 {
        self
    }
}

impl Sample for f32 {
    fn pcm(self) -> i16 {
        (self * 32_767.0) as i16
    }
}

fn save<S: Sample>(path: &Path, samples: &[S]) -> io::Result<()> {
    let size = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(size as usize + 44);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(size + 36).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16_u32.to_le_bytes());
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    file.extend_from_slice(&2_u16.to_le_bytes());
    file.extend_from_slice(&16_u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&size.to_le_bytes());
    for &sample in samples {
        file.extend_from_slice(&sample.pcm().to_le_bytes());
    }
    fs::write(path, file)
}
