//! Tyres that slide. A tread block grips, bends and lets go hundreds of times a
//! second; how it does that depends on which way the wheel is dragged, so there
//! is one loop for each: sideways, locked, spinning, and on water.
//!
//! What a slide does to pitch and level is in `performance`.

use std::f32::consts::TAU;

use crate::dsp::{Biquad, OnePole, finish_loop, render_ring};
use crate::noise::{Rng, Wobble};
use crate::{Loop, RATE};

const LOOP_S: f32 = 3.0;
const SETTLE_S: f32 = 0.05;
/// All of them sound equally loud at the same gain.
const LEVEL_DB: f32 = -18.0;
const HARMONICS: usize = 6;

/// One part of the contact patch sticking and slipping at an audible rate. Its
/// phase closes on the loop, however much the pitch wanders inside it.
struct Tread {
    phase: Vec<f32>,
    /// Swell of each harmonic: they come and go on their own.
    swells: [Wobble; HARMONICS],
    /// The whole patch lets go now and then, and another takes over.
    hold: Wobble,
    level: f32,
}

/// How a family of treads behaves.
struct Drag {
    /// Slow bends, quick shivers and grit of the pitch, as shares of it.
    bends: [f32; 3],
    /// Level of each harmonic after the first over the one before.
    bite: f32,
    /// How much each patch comes and goes.
    restless: f32,
}

impl Tread {
    fn new(rng: &mut Rng, len: usize, freq_hz: f32, level: f32, drag: &Drag) -> Self {
        let wobbles = [2.3, 17.0, 210.0].map(|rate| Wobble::new(rng, len, rate));
        let mut turned = 0.0_f64;
        let mut phase: Vec<f64> = (0..len)
            .map(|index| {
                let bend: f32 = wobbles
                    .iter()
                    .zip(drag.bends)
                    .map(|(wobble, size)| size * wobble.at(index))
                    .sum();
                turned += f64::from(freq_hz * (1.0 + bend) / RATE);
                turned
            })
            .collect();
        let close = turned.round() / turned;
        // Each tread starts elsewhere in its swing. In step, they would pull
        // together once per loop, a beat the ear learns.
        let start = f64::from(rng.unit());
        for turns in &mut phase {
            *turns = (*turns * close + start).fract();
        }
        Self {
            phase: phase.iter().map(|&turns| turns as f32 * TAU).collect(),
            swells: [6.0, 9.0, 11.0, 13.0, 15.0, 16.0].map(|rate| Wobble::new(rng, len, rate)),
            hold: Wobble::new(rng, len, 3.1),
            level,
        }
    }

    fn at(&self, index: usize, drag: &Drag) -> f32 {
        let phase = self.phase[index];
        let mut sum = 0.0;
        let mut share = 1.0;
        for (order, swell) in self.swells.iter().enumerate() {
            let swell = (0.75 + 0.55 * swell.at(index)).max(0.0);
            sum += share * swell * ((order + 1) as f32 * phase + 0.7 * order as f32).sin();
            share *= drag.bite;
        }
        let hold = (1.0 + drag.restless * self.hold.at(index)).max(0.0);
        self.level * hold * sum
    }
}

fn treads(rng: &mut Rng, len: usize, notes: &[(f32, f32)], drag: &Drag) -> Vec<Tread> {
    notes
        .iter()
        .map(|&(freq_hz, level)| Tread::new(rng, len, freq_hz, level, drag))
        .collect()
}

fn lap() -> (usize, usize) {
    ((LOOP_S * RATE) as usize, (SETTLE_S * RATE) as usize)
}

/// Dragged sideways on dry asphalt: a howl of several voices that never settle,
/// over the hiss of rubber being torn.
pub fn tyre_howl(seed: u32) -> Loop {
    const DRAG: Drag = Drag {
        bends: [0.060, 0.028, 0.055],
        bite: 0.52,
        restless: 0.55,
    };
    let (len, settle) = lap();
    let mut rng = Rng::new(seed, 20);
    let notes = [(668.0, 1.0), (893.0, 0.8), (1_148.0, 0.55), (752.0, 0.5)];
    let voices = treads(&mut rng, len, &notes, &DRAG);
    let white = rng.white(len);
    let chatter = Wobble::new(&mut rng, len, 120.0);
    let surge = Wobble::new(&mut rng, len, 5.0);

    let mut tear = Biquad::bandpass(1_500.0, 0.6);
    // The carcass answers here whatever the treads do.
    let mut body = Biquad::bandpass(840.0, 1.4);
    let mut wall = Biquad::bandpass(1_900.0, 1.8);
    let mut cut = Biquad::highpass(330.0, 0.7);
    let mut top = Biquad::lowpass(4_600.0, 0.6);
    let samples = render_ring(len, settle, |index| {
        let rough = (1.0 + 0.45 * chatter.at(index)) * (1.0 + 0.22 * surge.at(index));
        let tone: f32 = voices.iter().map(|tread| tread.at(index, &DRAG)).sum();
        let raw = rough * (tone + 1.3 * tear.run(white[index]));
        let pushed = (0.6 * raw).tanh();
        top.run(cut.run(pushed + 0.6 * body.run(pushed) + 0.35 * wall.run(pushed)))
    });
    finish_loop(samples, LEVEL_DB)
}

/// A wheel that stopped turning while the car did not: lower and hoarser, with
/// the whole tyre juddering on its suspension.
pub fn tyre_lock(seed: u32) -> Loop {
    const DRAG: Drag = Drag {
        bends: [0.035, 0.040, 0.110],
        bite: 0.50,
        restless: 0.30,
    };
    let (len, settle) = lap();
    let mut rng = Rng::new(seed, 22);
    let notes = [(560.0, 1.0), (611.0, 0.8), (845.0, 0.5)];
    let voices = treads(&mut rng, len, &notes, &DRAG);
    let white = rng.white(len);
    let judder = Wobble::new(&mut rng, len, 74.0);
    let hop = Wobble::new(&mut rng, len, 26.0);

    let mut tear = Biquad::bandpass(820.0, 0.5);
    let mut rubbing = Biquad::bandpass(260.0, 0.9);
    let mut body = Biquad::bandpass(690.0, 1.2);
    let mut cut = Biquad::highpass(170.0, 0.7);
    let mut top = Biquad::lowpass(3_400.0, 0.6);
    let samples = render_ring(len, settle, |index| {
        let rough = (1.0 + 0.75 * judder.at(index)) * (1.0 + 0.35 * hop.at(index));
        let tone: f32 = voices.iter().map(|tread| tread.at(index, &DRAG)).sum();
        let noise = 2.3 * tear.run(white[index]) + 1.6 * rubbing.run(white[index]);
        let pushed = (0.6 * rough.max(0.05) * (0.85 * tone + noise)).tanh();
        top.run(cut.run(pushed + 0.6 * body.run(pushed)))
    });
    finish_loop(samples, LEVEL_DB)
}

/// A driven wheel spinning on the spot: higher, ripping, and hopping.
pub fn tyre_spin(seed: u32) -> Loop {
    const DRAG: Drag = Drag {
        bends: [0.045, 0.050, 0.090],
        bite: 0.60,
        restless: 0.40,
    };
    let (len, settle) = lap();
    let mut rng = Rng::new(seed, 23);
    let notes = [(792.0, 1.0), (1_010.0, 0.75), (1_290.0, 0.45)];
    let voices = treads(&mut rng, len, &notes, &DRAG);
    let white = rng.white(len);
    let rip = Wobble::new(&mut rng, len, 165.0);
    // Whole hops in the loop, so that they meet at the seam.
    let hops = (15.0 * LOOP_S).round() / len as f32 * TAU;
    let sway = Wobble::new(&mut rng, len, 4.0);

    let mut tear = Biquad::bandpass(1_900.0, 0.5);
    let mut body = Biquad::bandpass(980.0, 1.3);
    let mut cut = Biquad::highpass(360.0, 0.7);
    let mut top = Biquad::lowpass(5_200.0, 0.6);
    let samples = render_ring(len, settle, |index| {
        let hop = 1.0 + 0.30 * (hops * index as f32 + 1.5 * sway.at(index)).sin();
        let rough = (1.0 + 0.60 * rip.at(index)) * hop;
        let tone: f32 = voices.iter().map(|tread| tread.at(index, &DRAG)).sum();
        let pushed = (0.6 * rough * (tone + 1.9 * tear.run(white[index]))).tanh();
        top.run(cut.run(pushed + 0.6 * body.run(pushed)))
    });
    finish_loop(samples, LEVEL_DB)
}

/// Sliding on water: no rubber sings through the film, it only hisses and throws
/// spray at the arches.
pub fn tyre_hiss(seed: u32) -> Loop {
    let (len, settle) = lap();
    let mut rng = Rng::new(seed, 24);
    let white = rng.white(len);
    let drops = rng.white(len);
    let swell = Wobble::new(&mut rng, len, 6.0);
    let spray = Wobble::new(&mut rng, len, 55.0);

    let mut film = Biquad::bandpass(3_100.0, 0.45);
    let mut sheet = Biquad::bandpass(1_150.0, 0.7);
    let mut arch = Biquad::bandpass(330.0, 0.8);
    let mut top = OnePole::new(7_500.0);
    let samples = render_ring(len, settle, |index| {
        let push = 1.0 + 0.22 * swell.at(index);
        let slap = (0.4 + 0.9 * spray.at(index)).max(0.0);
        let noise = white[index] * push;
        top.run(
            film.run(noise) + 0.7 * sheet.run(noise) + 1.1 * arch.run(drops[index] * push * slap),
        )
    });
    finish_loop(samples, LEVEL_DB)
}

/// Low rubbing of a tyre sliding where it cannot squeal: cobble, grass and dirt.
pub fn tyre_scrub(seed: u32) -> Loop {
    let (len, settle) = lap();
    let mut rng = Rng::new(seed, 21);
    let white = rng.white(len);
    let grain = Wobble::new(&mut rng, len, 45.0);
    let drag = Wobble::new(&mut rng, len, 7.0);

    let mut rub = Biquad::bandpass(190.0, 0.8);
    let mut skin = Biquad::bandpass(520.0, 0.6);
    let mut dull = OnePole::new(1_100.0);
    let mut cut = Biquad::highpass(55.0, 0.7);
    let samples = render_ring(len, settle, |index| {
        let push = (1.0 + 0.55 * grain.at(index)) * (1.0 + 0.30 * drag.at(index));
        let noise = white[index] * push;
        cut.run(dull.run(1.3 * rub.run(noise) + skin.run(noise)))
    });
    finish_loop(samples, LEVEL_DB)
}
