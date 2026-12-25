//! Engine loops: combustion pulses in firing order through pipes and a muffler.
//!
//! Each loop holds a whole number of engine cycles (two turns). Every firing
//! pushes a gas pulse, a little different from the previous one, into the
//! exhaust; the pipes and the muffler colour it with resonances that stay put
//! while the rpm moves, which is what tells an engine from a siren. Intake roar,
//! gas hiss, rasp and valve ticking are layered on top at the levels of
//! [`Recipe`].

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::dsp::{Biquad, OnePole, Pipe, finish_loop, render_ring};
use crate::noise::Rng;
use crate::{Loop, RATE};

/// Neighbouring layers are at most this far apart, so a layer is never pitched
/// further than this.
const LAYER_RATIO: f32 = 1.2;
/// Long enough that the ear does not catch the repetition.
const LOOP_S: f32 = 1.6;
/// How long the pipes take to forget how they started.
const SETTLE_S: f32 = 0.15;
/// Level of every loaded loop. The peaks of the lumpiest one still fit.
const ON_LEVEL_DB: f32 = -17.0;
/// An overrun loop is this much quieter, at idle and at the redline.
const OFF_DROP_DB: [f32; 2] = [6.0, 8.5];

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
    pub seed: u32,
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
                        .map(|&rpm| Firing::new(voice, rpm).layer())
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
            seed: self.seed,
        }
    }
}

/// How the parts of the sound add up. Levels are relative to the exhaust note.
struct Recipe {
    muffler_hz: f32,
    rasp: f32,
    hiss: f32,
    intake: f32,
    ticks: f32,
    /// How hard the sum is pushed into saturation.
    drive: f32,
    top_hz: f32,
}

impl Recipe {
    fn of(voice: &EngineVoice, revs: f32, loaded: bool) -> Self {
        let recipe = if loaded { Self::on } else { Self::off };
        let plain = recipe(voice.character, revs);
        // Long pipes and a big box keep the top of the note; a small box lets it by.
        let bright = 0.62f32.powf(voice.depth);
        Self {
            muffler_hz: plain.muffler_hz * bright,
            rasp: plain.rasp * bright,
            intake: plain.intake * (1.0 + 0.3 * voice.depth),
            ticks: plain.ticks * voice.ticks,
            ..plain
        }
    }

    fn on(character: f32, revs: f32) -> Self {
        Self {
            muffler_hz: 380.0 + 380.0 * revs + 600.0 * character,
            rasp: (0.17 + 0.42 * character) * (0.5 + 0.9 * revs),
            hiss: (0.10 + 0.12 * character) * (0.6 + 0.9 * revs),
            intake: 0.42 - 0.12 * character,
            ticks: 0.012 + 0.022 * revs,
            drive: 0.35 + 0.35 * character,
            top_hz: 4_200.0 + 1_300.0 * revs,
        }
    }

    fn off(character: f32, revs: f32) -> Self {
        Self {
            muffler_hz: 240.0 + 50.0 * revs + 220.0 * character,
            rasp: (0.03 + 0.12 * character) * (0.4 + 0.6 * revs),
            hiss: (0.05 + 0.04 * character) * (0.6 + 0.6 * revs),
            intake: 0.06,
            ticks: 0.022 + 0.034 * revs,
            drive: 0.2,
            top_hz: 3_200.0 + 1_000.0 * revs,
        }
    }
}

/// One loop length worth of engine: when each cylinder fires and how strongly.
struct Firing<'a> {
    voice: &'a EngineVoice,
    rpm: f32,
    /// 0 at idle, 1 at the redline.
    revs: f32,
    len: usize,
    /// Start of each firing in samples, and its strength loaded and on overrun.
    pulses: Vec<Pulse>,
    period: f32,
    rng: Rng,
}

struct Pulse {
    at: f32,
    on: f32,
    off: f32,
    /// Unburnt gas popping in the exhaust, only on overrun.
    burble: f32,
}

impl<'a> Firing<'a> {
    fn new(voice: &'a EngineVoice, target_rpm: f32) -> Self {
        let cycle = 120.0 * f64::from(RATE) / f64::from(target_rpm);
        let cycles = (f64::from(LOOP_S * RATE) / cycle).ceil();
        let len = (cycles * cycle).round();
        let rpm = (120.0 * f64::from(RATE) * cycles / len) as f32;
        let revs = ((target_rpm - voice.idle_rpm) / (voice.redline_rpm - voice.idle_rpm)).max(0.0);

        // Header pipes of unequal length and cylinders that never fill alike:
        // the source of the uneven growl below the firing frequency.
        let mut build = Rng::new(voice.seed, 1);
        let uneven = 1.0 + 0.6 * voice.depth;
        let cylinders: Vec<(f32, f32)> = (0..voice.cylinders)
            .map(|_| {
                let (header, fill) = (build.unit(), build.signed());
                (header * 0.000_32 * uneven, 1.0 + 0.15 * uneven * fill)
            })
            .collect();

        let mut rng = Rng::new(voice.seed, 100 + target_rpm as u32);
        let count = cycles as usize * cylinders.len();
        let period = len as f32 / count as f32;
        let lumpy = 1.0 - revs;
        let pulses = (0..count)
            .map(|index| {
                let (header_s, fill) = cylinders[index % cylinders.len()];
                let swing = rng.bell();
                let pops = revs > 0.2 && rng.unit() < 0.10 + 0.10 * voice.character;
                Pulse {
                    at: (index as f32 + 0.012 * rng.bell()) * period + header_s * RATE,
                    on: fill * (1.0 + (0.035 + 0.045 * lumpy) * swing),
                    off: fill * (1.0 + (0.20 - 0.06 * lumpy) * swing),
                    burble: if pops { 0.4 + 0.8 * rng.unit() } else { 0.0 },
                }
            })
            .collect();
        Self {
            voice,
            rpm,
            revs,
            len: len as usize,
            pulses,
            period,
            rng,
        }
    }

    fn layer(mut self) -> EngineLayer {
        let white = self.rng.white(self.len);
        // Blow-down lasts partly a fixed time and partly a crank angle, so the
        // pulses are short and separate at idle and merge into a note later.
        let degree_s = 1.0 / (6.0 * self.rpm);
        let rise = 0.000_12 + 4.0 * degree_s;
        let fall = (0.000_9 + 20.0 * degree_s) * 1.6f32.powf(self.voice.depth);
        let gas_on = self.gas(rise, fall, 0.0, |pulse| pulse.on);
        let mut gas_off = self.gas(rise * 1.4, fall, 0.0, |pulse| pulse.off);
        let pops = self.gas(0.000_5, 0.003, 0.45, |pulse| pulse.burble);
        for (gas, pop) in gas_off.iter_mut().zip(&pops) {
            *gas += pop;
        }
        // Air rushes in half a stroke after the exhaust opens.
        let intake = self.gas(rise * 2.0, fall * 1.3, 0.5, |pulse| pulse.on);
        let ticks = self.ticks();

        let on = Recipe::of(self.voice, self.revs, true);
        let off = Recipe::of(self.voice, self.revs, false);
        let drop = OFF_DROP_DB[0] + (OFF_DROP_DB[1] - OFF_DROP_DB[0]) * self.revs;
        EngineLayer {
            rpm: self.rpm,
            on: self.blend(&on, &gas_on, &intake, &ticks, &white, ON_LEVEL_DB),
            off: self.blend(&off, &gas_off, &intake, &ticks, &white, ON_LEVEL_DB - drop),
        }
    }

    /// Adds one pulse per firing to an empty ring: fast rise, exponential fall.
    /// `lag` delays them all by a fraction of the firing period.
    fn gas(
        &self,
        rise_s: f32,
        fall_s: f32,
        lag: f32,
        strength: impl Fn(&Pulse) -> f32,
    ) -> Vec<f32> {
        let mut ring = vec![0.0; self.len];
        let (rise, fall) = (1.0 / (rise_s * RATE), 1.0 / (fall_s * RATE));
        let (rise_step, fall_step) = ((-rise).exp(), (-fall).exp());
        let reach = ((7.0 / fall) as usize).min(self.len);
        for pulse in &self.pulses {
            let level = strength(pulse);
            if level == 0.0 {
                continue;
            }
            let at = (pulse.at + lag * self.period).rem_euclid(self.len as f32);
            let first = at.ceil();
            let mut rising = (-(first - at) * rise).exp();
            let mut falling = level * (-(first - at) * fall).exp();
            let mut index = first as usize % self.len;
            for _ in 0..reach {
                ring[index] += (1.0 - rising) * (1.0 - rising) * falling;
                rising *= rise_step;
                falling *= fall_step;
                index += 1;
                if index == self.len {
                    index = 0;
                }
            }
        }
        ring
    }

    /// Valves landing on their seats: two short metallic taps per firing.
    fn ticks(&mut self) -> Vec<f32> {
        let mut ring = vec![0.0; self.len];
        let reach = (0.005 * RATE) as usize;
        let fall = (-1.0 / (0.000_8 * RATE)).exp();
        for index in 0..self.pulses.len() * 2 {
            let at = (index as f32 * 0.5 + 0.21 + 0.03 * self.rng.signed()) * self.period;
            let turn = TAU * (2_300.0 + 1_100.0 * self.rng.unit()) / RATE;
            let mut level = 0.6 + 0.4 * self.rng.unit();
            for step in 0..reach {
                ring[(at as usize + step) % self.len] += level * (turn * step as f32).sin();
                level *= fall;
            }
        }
        ring
    }

    fn blend(
        &self,
        recipe: &Recipe,
        gas: &[f32],
        intake: &[f32],
        ticks: &[f32],
        white: &[f32],
        level_db: f32,
    ) -> Loop {
        let settle = (SETTLE_S * RATE) as usize;
        let render = |voice: &mut dyn FnMut(usize) -> f32| render_ring(self.len, settle, voice);

        // Downpipe and tailpipe answer from an open end, the muffler box from a
        // closed one. Lengths without a common divisor keep any order of the
        // engine from vanishing between resonances.
        let mut front = Pipe::new(0.009_6, -0.40, 900.0);
        let mut chamber = Pipe::new(0.005_9, 0.26, 1_400.0);
        let mut tail = Pipe::new(0.003_7, -0.32, 2_200.0);
        let mut radiation = OnePole::new(420.0);
        let mut pressure = render(&mut |index| {
            let flow = gas[index];
            let wave = flow - radiation.run(flow);
            tail.run(chamber.run(front.run(wave)))
        });
        level_to_unit(&mut pressure);

        let mut muffler = OnePole::new(recipe.muffler_hz);
        let mut packing = Biquad::lowpass(3.2 * recipe.muffler_hz, 0.6);
        let mut note = render(&mut |index| packing.run(muffler.run(pressure[index])));
        level_to_unit(&mut note);

        let mut rasp_band = Biquad::bandpass(1_450.0, 0.7);
        let mut rasp = render(&mut |index| rasp_band.run((1.8 * pressure[index]).tanh()));
        level_to_unit(&mut rasp);

        let mut hiss_band = Biquad::bandpass(1_000.0, 0.45);
        let mut hiss = render(&mut |index| hiss_band.run(white[index] * gas[index]));
        level_to_unit(&mut hiss);

        // Air box and runners.
        let mut box_band = Biquad::bandpass(215.0, 1.5);
        let mut runner_band = Biquad::bandpass(470.0, 2.2);
        let mut roar = render(&mut |index| {
            let air = intake[index] * (1.0 + 0.5 * white[index]);
            -box_band.run(air) - 0.6 * runner_band.run(air)
        });
        level_to_unit(&mut roar);

        let mut rumble_cut = Biquad::highpass(26.0, 0.7);
        let mut top = Biquad::lowpass(recipe.top_hz, 0.6);
        let mut air_loss = OnePole::new(5_500.0);
        let sum = render(&mut |index| {
            let sum = note[index]
                + recipe.rasp * rasp[index]
                + recipe.hiss * hiss[index]
                + recipe.intake * roar[index]
                + recipe.ticks * 6.0 * ticks[index];
            let pushed = (recipe.drive * sum + 0.08).tanh() / recipe.drive;
            rumble_cut.run(air_loss.run(top.run(pushed)))
        });
        finish_loop(sum, level_db)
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
