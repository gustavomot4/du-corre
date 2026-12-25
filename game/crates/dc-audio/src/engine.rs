//! Engine loops: what each cylinder does, stroke by stroke, sent through the
//! exhaust and the intake.
//!
//! Each loop holds a whole number of engine cycles (two turns). Under load every
//! exhaust stroke opens with a hard burst of hot gas and ends with the piston
//! pushing out the rest; with the throttle closed the burst is gone and only the
//! pushing is left, which is why an engine changes its voice, not just its level,
//! when the driver lifts. The gas runs through [`Exhaust`], whose resonances stay
//! put while the rpm moves: that tells an engine from a siren. Intake, valve gear
//! and combustion knock are layered on top at the levels of [`Recipe`].

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use crate::dsp::{Biquad, OnePole, Pipe, finish_loop, render_ring};
use crate::exhaust::{Exhaust, Plumbing};
use crate::noise::Rng;
use crate::{Loop, RATE};

/// Neighbouring layers are at most this far apart, so a layer is never pitched
/// further than this.
const LAYER_RATIO: f32 = 1.2;
/// Long enough that the ear does not catch the repetition.
const LOOP_S: f32 = 2.0;
/// How long the pipes take to forget how they started.
const SETTLE_S: f32 = 0.3;
/// Level of every loaded loop. The peaks of the lumpiest one still fit.
const ON_LEVEL_DB: f32 = -17.0;
/// An overrun loop is this much quieter, at idle and at the redline.
const OFF_DROP_DB: [f32; 2] = [6.6, 8.5];

/// One rpm of the engine, loaded and on overrun. Both loops have the same length
/// and fire at the same instants, so any mix of the two adds up.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineLayer {
    /// Exact rpm of the loops, for the pitch calculation.
    pub rpm: f32,
    pub on: Loop,
    pub off: Loop,
}

/// What makes one engine sound different from another.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineVoice {
    pub idle_rpm: f32,
    pub redline_rpm: f32,
    pub cylinders: u8,
    /// 0 is a stock exhaust, 1 a loud aftermarket one.
    pub character: f32,
    /// How big its cylinders sound: 0 is a small family car, 1 a slow, full-bodied
    /// engine and -1 a thin one.
    pub depth: f32,
    /// How much the valves are heard; 1 is usual.
    pub ticks: f32,
    /// How unlike each other the cylinders are: 0 purrs, 1 growls and limps.
    pub growl: f32,
    /// How much the engine is heard breathing in; 1 is usual.
    pub intake: f32,
    /// How readily fuel burns in the pipe, 0..=1: it cracks on the overrun and
    /// on the limiter.
    pub crackle: f32,
    pub seed: u32,
}

impl Default for EngineVoice {
    fn default() -> Self {
        Self {
            idle_rpm: 850.0,
            redline_rpm: 6_400.0,
            cylinders: 4,
            character: 0.35,
            depth: 0.0,
            ticks: 1.0,
            growl: 0.4,
            intake: 1.0,
            crackle: 0.0,
            seed: 0,
        }
    }
}

/// A layer to play now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerMix {
    pub index: usize,
    pub gain: f32,
    pub pitch: f32,
}

/// The loops of an engine, from idle to redline in ascending rpm.
pub fn engine_layers(voice: &EngineVoice) -> Vec<EngineLayer> {
    let voice = voice.sane();
    let span = voice.redline_rpm / voice.idle_rpm;
    let steps = ((span.ln() / LAYER_RATIO.ln()).ceil() as usize).max(1);
    let targets: Vec<f32> = (0..=steps)
        .map(|step| voice.idle_rpm * span.powf(step as f32 / steps as f32))
        .collect();

    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let share = targets.len().div_ceil(workers);
    let voice = &voice;
    std::thread::scope(|scope| {
        let jobs: Vec<_> = targets
            .chunks(share)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|&rpm| Engine::steady(voice, rpm).layer())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        jobs.into_iter()
            .flat_map(|job| match job.join() {
                Ok(layers) => layers,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    })
}

/// The engine held against its limiter at full throttle: the ignition stops, the
/// revs sag, and it catches again with a crack in the pipe, ten or so times a
/// second. It starts at a cut and is made for the redline.
pub fn limiter_loop(voice: &EngineVoice) -> Loop {
    Engine::limited(&voice.sane()).stutter()
}

/// The two layers around `rpm`, crossfaded with constant power, each pitched to
/// `rpm`. Outside the covered range the edge layer plays alone and keeps
/// following the rpm, down to half its pitch and up to one and a half.
///
/// `layers_rpm` is ascending, as [`engine_layers`] returns. With no layers, both
/// gains are zero.
pub fn mix_engine(layers_rpm: &[f32], rpm: f32) -> [LayerMix; 2] {
    let Some(last) = layers_rpm.len().checked_sub(1) else {
        return [LayerMix {
            index: 0,
            gain: 0.0,
            pitch: 1.0,
        }; 2];
    };
    let rpm = if rpm.is_finite() { rpm } else { layers_rpm[0] };
    let above = layers_rpm.partition_point(|&layer| layer <= rpm);
    let low = above.saturating_sub(1).min(last.saturating_sub(1));
    let high = (low + 1).min(last);
    let (from, to) = (layers_rpm[low], layers_rpm[high]);
    let blend = if to > from && rpm > from {
        ((rpm / from).ln() / (to / from).ln()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let layer = |index: usize, gain: f32| LayerMix {
        index,
        gain,
        pitch: (rpm / layers_rpm[index]).clamp(0.5, 1.5),
    };
    let angle = blend * FRAC_PI_2;
    [layer(low, angle.cos()), layer(high, angle.sin())]
}

impl EngineVoice {
    /// The same voice with impossible values replaced, so that a bad car sheet
    /// gives an odd engine instead of a crash.
    fn sane(&self) -> Self {
        let within = |value: f32, low: f32, high: f32| {
            if value.is_finite() {
                value.clamp(low, high)
            } else {
                low
            }
        };
        let idle_rpm = within(self.idle_rpm, 300.0, 4_000.0);
        Self {
            idle_rpm,
            redline_rpm: within(self.redline_rpm, idle_rpm * 1.05, 20_000.0),
            cylinders: self.cylinders.clamp(1, 16),
            character: within(self.character, 0.0, 1.0),
            depth: within(self.depth, -1.0, 1.0),
            ticks: within(self.ticks, 0.0, 4.0),
            growl: within(self.growl, 0.0, 1.0),
            intake: within(self.intake, 0.0, 2.0),
            crackle: within(self.crackle, 0.0, 1.0),
            seed: self.seed,
        }
    }
}

/// How the parts of the sound add up. Levels are relative to the exhaust note.
struct Recipe {
    /// Torn edge of the note, from pressure too high to stay a clean wave.
    rasp: f32,
    /// Gas rushing out of the tailpipe.
    hiss: f32,
    /// Intake: the resonance of its pipes and the air tearing past the valves.
    roar: f32,
    gulp: f32,
    /// Combustion heard through the block, and the valve gear.
    knock: f32,
    ticks: f32,
    /// How hard the sum is pushed into saturation.
    drive: f32,
    top_hz: f32,
}

impl Recipe {
    fn on(voice: &EngineVoice, revs: f32) -> Self {
        let loud = voice.character;
        let bright = 0.72f32.powf(voice.depth);
        Self {
            rasp: (0.10 + 0.42 * loud) * (0.45 + 0.75 * revs) * bright,
            hiss: (0.07 + 0.13 * loud) * (0.5 + 0.9 * revs),
            roar: (0.46 - 0.18 * loud) * voice.intake,
            gulp: (0.10 + 0.12 * revs) * voice.intake,
            knock: 0.085 * (1.0 - 0.45 * revs) * bright,
            ticks: (0.028 + 0.030 * revs) * voice.ticks,
            drive: 0.45 + 0.35 * loud,
            top_hz: (4_600.0 + 2_600.0 * revs + 1_800.0 * loud) * bright,
        }
    }

    fn off(voice: &EngineVoice, revs: f32) -> Self {
        let loud = voice.character;
        let bright = 0.72f32.powf(voice.depth);
        Self {
            rasp: (0.02 + 0.13 * loud) * (0.3 + 0.7 * revs) * bright,
            hiss: (0.035 + 0.05 * loud) * (0.5 + 0.7 * revs),
            roar: 0.05 * voice.intake,
            gulp: 0.02,
            knock: 0.035 * (1.0 - revs) * bright,
            ticks: (0.050 + 0.055 * revs) * voice.ticks,
            drive: 0.25,
            top_hz: (3_400.0 + 1_500.0 * revs + 1_000.0 * loud) * bright,
        }
    }
}

/// How one cylinder differs from an ideal one.
struct Cylinder {
    /// Its gas takes this much longer to the collector, s.
    late_s: f32,
    fill: f32,
    /// Its burst is this much wider or narrower.
    width: f32,
}

/// One exhaust stroke.
struct Stroke {
    /// When its valve opens, in samples, and how long half a turn takes then.
    at: f32,
    half_turn: f32,
    width: f32,
    /// Strength of the burst and of the push behind it, loaded and on overrun.
    on: Gas,
    off: Gas,
    /// Fuel burning in the pipe, with the throttle shut.
    burble: f32,
    /// The same when the ignition comes back on the limiter.
    crack: f32,
}

#[derive(Clone, Copy)]
struct Gas {
    burst: f32,
    push: f32,
}

/// A stretch of engine that repeats: every stroke in it, ready to be heard.
struct Engine<'a> {
    voice: &'a EngineVoice,
    rpm: f32,
    /// 0 at idle, 1 at the redline.
    revs: f32,
    len: usize,
    /// All strokes last the same.
    even: bool,
    strokes: Vec<Stroke>,
    rng: Rng,
}

/// The parts a mix is made of, each at an effective value of 1.
struct Parts {
    note: Vec<f32>,
    rasp: Vec<f32>,
    hiss: Vec<f32>,
    roar: Vec<f32>,
    gulp: Vec<f32>,
    knock: Vec<f32>,
}

impl<'a> Engine<'a> {
    fn cylinders(voice: &EngineVoice) -> Vec<Cylinder> {
        let mut build = Rng::new(voice.seed, 1);
        let growl = voice.growl;
        (0..voice.cylinders)
            .map(|index| {
                // Fired 1-3-4-2, every other charge comes from a middle cylinder,
                // with the shorter way out of a cheap cast manifold.
                let middle = if index % 2 == 1 { -1.0 } else { 1.0 };
                let uneven = 0.35 * middle + build.signed();
                Cylinder {
                    late_s: (0.000_10 + 0.000_60 * growl)
                        * (1.5 + 0.8 * middle + 0.7 * build.signed()),
                    fill: 1.0 + (0.06 + 0.30 * growl) * uneven,
                    width: 1.0 + (0.08 + 0.32 * growl) * build.signed(),
                }
            })
            .collect()
    }

    /// Turning at one speed.
    fn steady(voice: &'a EngineVoice, target_rpm: f32) -> Self {
        let cycle = 120.0 * f64::from(RATE) / f64::from(target_rpm);
        let cycles = (f64::from(LOOP_S * RATE) / cycle).ceil();
        let len = (cycles * cycle).round();
        let rpm = (120.0 * f64::from(RATE) * cycles / len) as f32;
        let revs = ((target_rpm - voice.idle_rpm) / (voice.redline_rpm - voice.idle_rpm)).max(0.0);
        let cylinders = Self::cylinders(voice);
        let mut rng = Rng::new(voice.seed, 100 + target_rpm as u32);
        let count = cycles as usize * cylinders.len();
        let period = len as f32 / count as f32;
        let half_turn = 30.0 * RATE / rpm;
        // At idle the mixture is lean and the charge weak: no two strokes are
        // alike, and now and then one hardly burns.
        let lumpy = (1.0 - 3.0 * revs).max(0.0);
        let popping = if revs > 0.25 {
            0.015 + 0.05 * voice.character + 0.09 * voice.crackle
        } else {
            0.0
        };
        let strokes = (0..count)
            .map(|index| {
                let own = &cylinders[index % cylinders.len()];
                let swing = rng.bell();
                let weak = if rng.unit() < 0.05 * lumpy * (0.4 + voice.growl) {
                    0.45
                } else {
                    1.0
                };
                let burn = own.fill * weak * (1.0 + (0.045 + 0.10 * lumpy) * swing);
                let burble = if rng.unit() < popping {
                    0.4 + 0.9 * rng.unit()
                } else {
                    0.0
                };
                let shake = (0.006 + 0.016 * lumpy) * rng.bell();
                Stroke {
                    at: (index as f32 + shake) * period + own.late_s * RATE,
                    half_turn,
                    width: own.width,
                    on: Gas {
                        burst: burn,
                        push: 0.18 * own.fill,
                    },
                    off: Self::shut(own, lumpy, rng.bell()),
                    burble,
                    crack: 0.0,
                }
            })
            .collect();
        Self {
            voice,
            rpm,
            revs,
            len: len as usize,
            even: true,
            strokes,
            rng,
        }
    }

    /// Throttle closed: next to nothing burnt, so when the valve opens the pipe
    /// blows back into the cylinder before the piston pushes. At idle there is
    /// still a small fire.
    fn shut(own: &Cylinder, lumpy: f32, swing: f32) -> Gas {
        Gas {
            burst: (0.55 * lumpy - 0.16 * (1.0 - lumpy)) * own.fill * (1.0 + 0.28 * swing),
            push: 0.34 * own.fill * (1.0 + 0.10 * swing),
        }
    }

    /// Against the limiter.
    fn limited(voice: &'a EngineVoice) -> Self {
        const SAG: f32 = 0.045;
        let mut rng = Rng::new(voice.seed, 90);
        let cylinders = Self::cylinders(voice);
        // A heavy engine swings slower.
        let bounce_s = 0.092 * (1.0 + 0.16 * voice.depth);
        let mut bounces = Vec::new();
        let mut total_s = 0.0;
        while total_s < LOOP_S {
            let lasts_s = bounce_s * (1.0 + 0.09 * rng.bell().clamp(-2.0, 2.0));
            // When it starts, how long the spark is gone, how long it lasts and
            // how hard it comes back.
            let gone_s = lasts_s * (0.50 + 0.05 * rng.signed());
            bounces.push((total_s, gone_s, lasts_s, 0.55 + 0.45 * rng.unit()));
            total_s += lasts_s;
        }
        let mut strokes: Vec<(f32, f32, f32, f32)> = Vec::new();
        for &(starts_s, gone_s, lasts_s, force) in &bounces {
            let mut since = strokes.last().map_or(0.0, |s| s.0 + s.1) - starts_s;
            let mut fired = 0;
            while since < lasts_s {
                let cut = since < gone_s;
                let rpm = voice.redline_rpm
                    * if cut {
                        1.0 - SAG * since / gone_s
                    } else {
                        1.0 - SAG * (lasts_s - since) / (lasts_s - gone_s)
                    };
                let step_s = 120.0 / (rpm * cylinders.len() as f32);
                // The first charges after a cut are rich and find a pipe full
                // of fuel.
                let burn = match (cut, fired) {
                    (true, _) => 0.0,
                    (false, 0) => 1.45 * force,
                    (false, 1) => 1.25,
                    (false, _) => 1.0,
                };
                let crack = if burn > 0.0 && fired == 0 { force } else { 0.0 };
                fired += u32::from(!cut);
                strokes.push((starts_s + since, step_s, burn, crack));
                since += step_s;
            }
        }
        while !strokes.len().is_multiple_of(cylinders.len()) {
            strokes.pop();
        }
        let ends_s = strokes.last().map_or(LOOP_S, |s| s.0 + s.1);
        let half_turn = 30.0 * RATE / voice.redline_rpm;
        let strokes = strokes
            .iter()
            .enumerate()
            .map(|(index, &(at_s, _, burn, crack))| {
                let own = &cylinders[index % cylinders.len()];
                let still = 0.5 * own.fill;
                Stroke {
                    at: (at_s + own.late_s) * RATE,
                    half_turn,
                    width: own.width,
                    on: Gas {
                        burst: if burn > 0.0 {
                            burn * own.fill * (1.0 + 0.05 * rng.bell())
                        } else {
                            -0.05
                        },
                        push: if burn > 0.0 {
                            0.18 * own.fill
                        } else {
                            0.10 * still
                        },
                    },
                    off: Self::shut(own, 0.0, 0.0),
                    burble: 0.0,
                    crack,
                }
            })
            .collect();
        Self {
            voice,
            rpm: voice.redline_rpm,
            revs: 1.0,
            len: (ends_s * RATE) as usize,
            even: false,
            strokes,
            rng,
        }
    }

    fn layer(mut self) -> EngineLayer {
        let white = self.rng.white(self.len);
        let ticks = self.ticks();
        let crackle = self.voice.character.max(self.voice.crackle);
        let blast = self.blasts(|stroke| (0.5 + 1.1 * crackle) * stroke.burble);
        let on = self.parts(|stroke| stroke.on, &vec![0.0; self.len], &white, 1.0);
        let mut off = self.parts(|stroke| stroke.off, &blast, &white, 0.0);
        for harmonic in 1..=2 {
            march(&mut off.note, &on.note, harmonic * self.strokes.len());
        }
        let drop = OFF_DROP_DB[0] + (OFF_DROP_DB[1] - OFF_DROP_DB[0]) * self.revs;
        let loaded = Recipe::on(self.voice, self.revs);
        let lifted = Recipe::off(self.voice, self.revs);
        EngineLayer {
            rpm: self.rpm,
            on: self.blend(&loaded, &on, &ticks, ON_LEVEL_DB),
            off: self.blend(&lifted, &off, &ticks, ON_LEVEL_DB - drop),
        }
    }

    fn stutter(mut self) -> Loop {
        let white = self.rng.white(self.len);
        let ticks = self.ticks();
        let crackle = 0.45 + 0.75 * self.voice.character + 0.9 * self.voice.crackle;
        let blast = self.blasts(|stroke| crackle * stroke.crack);
        let parts = self.parts(|stroke| stroke.on, &blast, &white, 1.0);
        let recipe = Recipe::on(self.voice, 1.0);
        let mut sound = self.blend(&recipe, &parts, &ticks, ON_LEVEL_DB - 1.0);
        // It is started in the middle of a pull, so it begins where it crosses
        // zero: a wave that appears out of nowhere clicks.
        let samples = &mut sound.samples;
        let quietest = (0..(0.02 * RATE) as usize)
            .min_by_key(|&at| (i32::from(samples[at]).abs(), at))
            .unwrap_or(0);
        samples.rotate_left(quietest);
        sound
    }

    /// The burst of each stroke: fast rise, exponential fall.
    fn bursts(&self, strength: impl Fn(&Stroke) -> f32) -> Vec<f32> {
        // Part of it lasts a fixed time and part a crank angle, so the bursts
        // are short and separate at idle and merge into a note later.
        let sharp = 1.0 - 0.45 * self.voice.character;
        let full = 1.35f32.powf(self.voice.depth);
        let mut ring = vec![0.0; self.len];
        for stroke in &self.strokes {
            let degree = stroke.half_turn / 180.0;
            let rise = sharp * (0.000_12 * RATE + 4.5 * degree);
            let fall = full * stroke.width * (0.000_55 * RATE + 15.0 * degree);
            strike(&mut ring, stroke.at, strength(stroke), rise, fall);
        }
        ring
    }

    fn blasts(&self, strength: impl Fn(&Stroke) -> f32) -> Vec<f32> {
        let mut ring = vec![0.0; self.len];
        for stroke in &self.strokes {
            let force = strength(stroke);
            strike(
                &mut ring,
                stroke.at,
                1.6 * force,
                0.000_10 * RATE,
                0.000_9 * RATE,
            );
            // The pipe swallows after the bang.
            strike(
                &mut ring,
                stroke.at + 0.002 * RATE,
                -0.45 * force,
                0.000_6 * RATE,
                0.003 * RATE,
            );
        }
        ring
    }

    /// Half a sine for as long as a piston takes to go up, `lag` strokes late.
    fn swells(&self, lag: f32, lasts: f32, strength: impl Fn(&Stroke) -> f32) -> Vec<f32> {
        let mut ring = vec![0.0; self.len];
        for stroke in &self.strokes {
            let level = strength(stroke);
            let (from, span) = (stroke.at + lag * stroke.half_turn, lasts * stroke.half_turn);
            let first = from.ceil();
            for step in 0..span as usize {
                let t = (first - from + step as f32) / span;
                let index = (first as i64 + step as i64).rem_euclid(self.len as i64) as usize;
                // Squared at both ends: valves open and close gently.
                let sine = (PI * t.min(1.0)).sin();
                ring[index] += level * sine * sine.sqrt();
            }
        }
        ring
    }

    fn parts(
        &self,
        gas: impl Fn(&Stroke) -> Gas + Copy,
        blast: &[f32],
        white: &[f32],
        throttle: f32,
    ) -> Parts {
        let bursts = self.bursts(|stroke| gas(stroke).burst);
        let pushes = self.swells(0.25, 1.1, |stroke| gas(stroke).push);
        let voice = self.voice;
        let mut build = Rng::new(voice.seed, 2);
        let size = 1.0 + 0.10 * voice.depth + 0.05 * build.signed();
        let mut pipes = Exhaust::new(&Plumbing {
            size,
            open: voice.character,
        });
        // A tailpipe is small: it lets go of the low part of a wave poorly.
        let mut low = OnePole::new(330.0);
        let mut note = self.render(|index| {
            let wave = pipes.run(bursts[index] + pushes[index], blast[index]);
            wave - 0.82 * low.run(wave)
        });
        level_to_unit(&mut note);

        // Pressure that high travels faster than its own trough: the wave leans
        // over and tears.
        let mut edge = Biquad::highpass(420.0, 0.6);
        let mut torn = Biquad::bandpass(1_900.0, 0.45);
        let mut rasp = self.render(|index| {
            let wave = 1.7 * note[index];
            torn.run(edge.run((wave + 0.35 * wave * wave.abs()).tanh()))
        });
        level_to_unit(&mut rasp);

        let mut hiss_band = Biquad::bandpass(1_700.0, 0.35);
        let mut hiss = self.render(|index| {
            let flow = (0.25 + note[index].abs()).min(3.0);
            hiss_band.run(white[index] * flow)
        });
        level_to_unit(&mut hiss);

        // Each cylinder pulls once a cycle, half a cycle after it blew. The pipe
        // from the valve to the air box answers a quarter wave.
        let breath = self.swells(2.1, 1.25, |stroke| {
            1.0 + throttle * (0.85 * stroke.on.burst.max(0.05) - 0.85)
        });
        let mut runner = Pipe::new(0.002_7 * size, -0.72, 2_300.0);
        let mut airbox = Biquad::bandpass(185.0 / size, 0.8);
        let mut mouth = Biquad::bandpass(640.0 / size, 0.8);
        let mut start = Biquad::highpass(150.0, 0.6);
        let mut roar = self.render(|index| {
            let wave = runner.run(start.run(breath[index]));
            1.6 * airbox.run(wave) + wave + 0.9 * mouth.run(wave)
        });
        level_to_unit(&mut roar);
        if self.even {
            for harmonic in 1..=3 {
                march(&mut roar, &note, harmonic * self.strokes.len());
            }
        }
        let mut tearing = Biquad::bandpass(1_150.0, 0.5);
        let mut gulp = self.render(|index| {
            tearing.run(white[(index + self.len / 3) % self.len] * breath[index] * breath[index])
        });
        level_to_unit(&mut gulp);

        let mut knock = self.knocks(|stroke| gas(stroke).burst.max(0.05));
        level_to_unit(&mut knock);
        Parts {
            note,
            rasp,
            hiss,
            roar,
            gulp,
            knock,
        }
    }

    /// Combustion slaps the block a good quarter turn before the valve opens.
    fn knocks(&self, strength: impl Fn(&Stroke) -> f32) -> Vec<f32> {
        const MODES: [(f32, f32, f32); 3] = [
            (830.0, 0.002_6, 1.0),
            (1_480.0, 0.001_8, 0.8),
            (2_650.0, 0.001_1, 0.5),
        ];
        let mut ring = vec![0.0; self.len];
        let mut rng = Rng::new(self.voice.seed, 3);
        for stroke in &self.strokes {
            let force = strength(stroke) * (0.75 + 0.25 * rng.signed());
            let at = stroke.at - 0.75 * stroke.half_turn;
            for (freq_hz, fall_s, level) in MODES {
                let freq_hz = freq_hz * 0.88f32.powf(self.voice.depth);
                ping(&mut ring, at, force * level, freq_hz, fall_s);
            }
        }
        ring
    }

    /// Valves landing on their seats: two short metallic taps per stroke, and
    /// each valve has its own.
    fn ticks(&mut self) -> Vec<f32> {
        let mut ring = vec![0.0; self.len];
        let mut build = Rng::new(self.voice.seed, 4);
        let valves: Vec<(f32, f32)> = (0..self.voice.cylinders as usize * 2)
            .map(|_| {
                (
                    3_000.0 + 2_600.0 * build.unit(),
                    0.45 + 0.75 * build.unit().powi(2),
                )
            })
            .collect();
        for (index, stroke) in self.strokes.iter().enumerate() {
            for half in 0..2 {
                let (freq_hz, level) = valves[(2 * index + half) % valves.len()];
                let late = 0.21 + 0.5 * half as f32 + 0.02 * self.rng.signed();
                let level = level * (0.7 + 0.3 * self.rng.unit());
                let at = stroke.at + late * stroke.half_turn;
                ping(&mut ring, at, level, freq_hz, 0.000_75);
            }
        }
        level_to_unit(&mut ring);
        ring
    }

    fn render(&self, mut voice: impl FnMut(usize) -> f32) -> Vec<f32> {
        render_ring(self.len, (SETTLE_S * RATE) as usize, &mut voice)
    }

    fn blend(&self, recipe: &Recipe, parts: &Parts, ticks: &[f32], level_db: f32) -> Loop {
        let mut rumble_cut = Biquad::highpass(28.0, 0.7);
        let mut chest = Biquad::bandpass(105.0 - 18.0 * self.voice.depth, 0.8);
        let weight = 0.30 + 0.28 * self.voice.depth;
        let mut top = Biquad::lowpass(recipe.top_hz, 0.6);
        let sum = self.render(|index| {
            let sum = parts.note[index]
                + recipe.rasp * parts.rasp[index]
                + recipe.hiss * parts.hiss[index]
                + recipe.roar * parts.roar[index]
                + recipe.gulp * parts.gulp[index]
                + recipe.knock * parts.knock[index]
                + recipe.ticks * ticks[index];
            let full = sum + weight * chest.run(sum);
            let pushed = (recipe.drive * full + 0.10).tanh() / recipe.drive;
            rumble_cut.run(top.run(pushed))
        });
        finish_loop(sum, level_db)
    }
}

/// Turns the line of `ring` that goes round `turns` times into step with the one
/// of `guide`. Intake and exhaust sing the same notes from two mouths, and so do
/// the loaded and the overrun loops: at some speeds they would silence each other.
fn march(ring: &mut [f32], guide: &[f32], turns: usize) {
    let step = std::f64::consts::TAU * turns as f64 / ring.len() as f64;
    let line = |of: &[f32]| {
        let (mut re, mut im) = (0.0, 0.0);
        for (index, &sample) in of.iter().enumerate() {
            let (sin, cos) = (step * index as f64).sin_cos();
            re += f64::from(sample) * cos;
            im += f64::from(sample) * sin;
        }
        let scale = 2.0 / of.len() as f64;
        (re * scale, im * scale)
    };
    let (own, lead) = (line(ring), line(guide));
    let size = own.0.hypot(own.1) / lead.0.hypot(lead.1).max(1e-9);
    let (re, im) = (size * lead.0 - own.0, size * lead.1 - own.1);
    for (index, sample) in ring.iter_mut().enumerate() {
        let (sin, cos) = (step * index as f64).sin_cos();
        *sample += (re * cos + im * sin) as f32;
    }
}

/// Adds a pulse to a ring: fast rise, exponential fall, times in samples.
fn strike(ring: &mut [f32], at: f32, level: f32, rise: f32, fall: f32) {
    if level == 0.0 {
        return;
    }
    let len = ring.len();
    let at = at.rem_euclid(len as f32);
    let (rise, fall) = (1.0 / rise, 1.0 / fall);
    let (rise_step, fall_step) = ((-rise).exp(), (-fall).exp());
    let first = at.ceil();
    let mut rising = (-(first - at) * rise).exp();
    let mut falling = level * (-(first - at) * fall).exp();
    let mut index = first as usize % len;
    for _ in 0..((7.0 / fall) as usize).min(len) {
        ring[index] += (1.0 - rising) * (1.0 - rising) * falling;
        rising *= rise_step;
        falling *= fall_step;
        index += 1;
        if index == len {
            index = 0;
        }
    }
}

/// Adds a short damped tone to a ring.
fn ping(ring: &mut [f32], at: f32, level: f32, freq_hz: f32, fall_s: f32) {
    let len = ring.len();
    let first = at.rem_euclid(len as f32) as usize;
    let turn = TAU * freq_hz / RATE;
    let fall = (-1.0 / (fall_s * RATE)).exp();
    let mut level = level;
    for step in 0..(6.0 * fall_s * RATE) as usize {
        ring[(first + step) % len] += level * (turn * step as f32).sin();
        level *= fall;
    }
}

/// Scales a ring to an effective value of 1, so recipes can speak in ratios.
fn level_to_unit(ring: &mut [f32]) {
    let mean = ring.iter().sum::<f32>() / ring.len() as f32;
    let power = ring.iter().map(|s| (s - mean).powi(2)).sum::<f32>() / ring.len() as f32;
    let gain = 1.0 / power.sqrt().max(1e-9);
    for sample in ring {
        *sample = (*sample - mean) * gain;
    }
}
