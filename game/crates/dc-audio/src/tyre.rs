//! Sliding tyres: the squeal of dry asphalt and the scrub of everything else.

use std::f32::consts::TAU;

use crate::dsp::{Biquad, OnePole, finish_loop, render_ring};
use crate::noise::{Rng, Wobble};
use crate::{Loop, RATE};

const LOOP_S: f32 = 3.0;
const SETTLE_S: f32 = 0.05;
/// Both loops sound equally loud at the same gain.
const LEVEL_DB: f32 = -18.0;

/// A tread sticking and slipping at an audible rate. Its phase closes on the
/// loop, however much the pitch wanders inside it.
struct Tread {
    phase: Vec<f32>,
    /// Swell of each harmonic: they come and go on their own.
    swells: [Wobble; 4],
    level: f32,
}

impl Tread {
    fn new(rng: &mut Rng, len: usize, freq_hz: f32, level: f32) -> Self {
        let drift = Wobble::new(rng, len, 3.0);
        let waver = Wobble::new(rng, len, 23.0);
        let grit = Wobble::new(rng, len, 190.0);
        let mut turned = 0.0_f64;
        let mut phase: Vec<f64> = (0..len)
            .map(|index| {
                let bend = 0.055 * drift.at(index) + 0.022 * waver.at(index);
                let step = freq_hz * (1.0 + bend + 0.06 * grit.at(index)) / RATE;
                turned += f64::from(step);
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
            swells: [6.0, 9.0, 11.0, 13.0].map(|rate| Wobble::new(rng, len, rate)),
            level,
        }
    }

    fn at(&self, index: usize) -> f32 {
        const HARMONICS: [f32; 4] = [1.0, 0.50, 0.24, 0.10];
        let phase = self.phase[index];
        let mut sum = 0.0;
        for (order, (swell, share)) in self.swells.iter().zip(HARMONICS).enumerate() {
            let swell = (0.72 + 0.55 * swell.at(index)).max(0.0);
            sum += share * swell * ((order + 1) as f32 * phase + 0.7 * order as f32).sin();
        }
        self.level * sum
    }
}

/// Rubber sliding on dry asphalt. Several treads grip and let go at rates that
/// never settle, over the hiss of the rubber being torn.
pub fn tyre_squeal(seed: u32) -> Loop {
    let len = (LOOP_S * RATE) as usize;
    let mut rng = Rng::new(seed, 20);
    let treads = [(668.0, 1.0), (905.0, 0.75), (1_130.0, 0.50), (742.0, 0.45)]
        .map(|(freq_hz, level)| Tread::new(&mut rng, len, freq_hz, level));
    let white = rng.white(len);
    let chatter = Wobble::new(&mut rng, len, 130.0);
    let surge = Wobble::new(&mut rng, len, 5.0);

    let mut tear = Biquad::bandpass(1_250.0, 0.8);
    let mut body = Biquad::bandpass(840.0, 1.6);
    let mut cut = Biquad::highpass(320.0, 0.7);
    let mut top = Biquad::lowpass(2_900.0, 0.6);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let rough = (1.0 + 0.55 * chatter.at(index)) * (1.0 + 0.22 * surge.at(index));
        let tone: f32 = treads.iter().map(|tread| tread.at(index)).sum();
        let raw = rough * (tone + 1.5 * tear.run(white[index]));
        let pushed = (0.6 * raw).tanh();
        top.run(cut.run(pushed + 0.6 * body.run(pushed)))
    });
    finish_loop(samples, LEVEL_DB)
}

/// Low rubbing of a tyre sliding where it cannot squeal: wet ground, cobble,
/// grass and dirt.
pub fn tyre_scrub(seed: u32) -> Loop {
    let len = (LOOP_S * RATE) as usize;
    let mut rng = Rng::new(seed, 21);
    let white = rng.white(len);
    let grain = Wobble::new(&mut rng, len, 45.0);
    let drag = Wobble::new(&mut rng, len, 7.0);

    let mut rub = Biquad::bandpass(190.0, 0.8);
    let mut skin = Biquad::bandpass(520.0, 0.6);
    let mut dull = OnePole::new(1_100.0);
    let mut cut = Biquad::highpass(55.0, 0.7);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let push = (1.0 + 0.55 * grain.at(index)) * (1.0 + 0.30 * drag.at(index));
        let noise = white[index] * push;
        cut.run(dull.run(1.3 * rub.run(noise) + skin.run(noise)))
    });
    finish_loop(samples, LEVEL_DB)
}
