//! Rain, in the street and on the roof of the car, and the wiper that clears it.

use std::f32::consts::PI;

use crate::dsp::{Biquad, OnePole, finish_loop, finish_shot, render_ring};
use crate::noise::{Rng, Wobble};
use crate::{Loop, RATE};

const LOOP_S: f32 = 5.0;
const SETTLE_S: f32 = 0.1;
/// Same level as the other loops of the car: the caller only sets the gain.
const LEVEL_DB: f32 = -20.0;
/// How long one stroke of the wiper sounds.
pub const WIPE_S: f32 = 0.62;

/// Drops falling at `per_s`, as impulses on a ring. Most are light, a few heavy.
fn drops(rng: &mut Rng, len: usize, per_s: f32) -> Vec<f32> {
    let mut ring = vec![0.0; len];
    for _ in 0..(len as f32 / RATE * per_s) as usize {
        let at = (rng.unit() * len as f32) as usize % len;
        ring[at] += (0.15 + 0.85 * rng.unit().powi(4)) * rng.signed().signum();
    }
    ring
}

/// Rain on asphalt and leaves, heard in the open: an even hiss with a patter of
/// closer drops on top.
pub fn rain_street(seed: u32) -> Loop {
    let len = (LOOP_S * RATE) as usize;
    let mut rng = Rng::new(seed, 50);
    let white = rng.white(len);
    let close = drops(&mut rng, len, 420.0);
    let sheet = Wobble::new(&mut rng, len, 0.8);

    let mut floor = Biquad::highpass(500.0, 0.6);
    let mut air = OnePole::new(5_200.0);
    let mut splash = Biquad::bandpass(2_900.0, 0.8);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let hiss = air.run(floor.run(white[index])) * (1.0 + 0.12 * sheet.at(index));
        hiss + 5.0 * splash.run(close[index])
    });
    finish_loop(samples, LEVEL_DB)
}

/// The same rain from inside: every drop drums on sheet metal, dulled by the
/// lining, over the hiss that gets through the glass.
pub fn rain_roof(seed: u32) -> Loop {
    let len = (LOOP_S * RATE) as usize;
    let mut rng = Rng::new(seed, 51);
    let white = rng.white(len);
    let hits = drops(&mut rng, len, 230.0);
    let sheet = Wobble::new(&mut rng, len, 0.8);

    let mut low = Biquad::bandpass(190.0, 3.0);
    let mut middle = Biquad::bandpass(430.0, 2.6);
    let mut high = Biquad::bandpass(1_150.0, 1.6);
    let mut wash = OnePole::new(620.0);
    let mut dull = OnePole::new(2_600.0);
    let mut cut = Biquad::highpass(70.0, 0.7);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let hit = hits[index];
        let drum = 14.0 * low.run(hit) + 9.0 * middle.run(hit) + 2.6 * high.run(hit);
        let through = 0.55 * wash.run(white[index]) * (1.0 + 0.15 * sheet.at(index));
        cut.run(dull.run(drum + through))
    });
    finish_loop(samples, LEVEL_DB)
}

/// One stroke of the wiper: the rubber drags over wet glass, faster in the
/// middle, and the arm knocks softly as it turns back.
pub fn wiper_stroke(seed: u32) -> Vec<i16> {
    let mut rng = Rng::new(seed, 52);
    let len = (WIPE_S * RATE) as usize;
    let mut slow = Biquad::bandpass(420.0, 1.1);
    let mut fast = Biquad::bandpass(980.0, 1.3);
    let mut knock = Biquad::bandpass(145.0, 3.5);
    let turn = (len as f32 * 0.86) as usize;
    let samples: Vec<f32> = (0..len)
        .map(|index| {
            let along = index as f32 / turn as f32;
            let pace = (PI * along.min(1.0)).sin();
            let white = rng.signed();
            let drag = slow.run(white) * pace + 0.8 * fast.run(white) * pace * pace;
            let hit = if index == turn { 30.0 } else { 0.0 };
            drag + knock.run(hit)
        })
        .collect();
    finish_shot(&samples, 0.5)
}
