//! Brakes: pads rubbing on the discs, and the valves of the ABS at work.

use std::f32::consts::TAU;

use crate::dsp::{Biquad, OnePole, finish_loop, render_ring};
use crate::noise::{Rng, Wobble};
use crate::{Loop, RATE};

/// Speed the rubbing was made for: the disc really goes round slower or faster.
pub const BRAKE_RUB_MPS: f32 = 6.0;
/// Turns of a wheel in the loop, at that speed.
const TURNS: f32 = 13.0;
const WHEEL_M: f32 = 0.29 * TAU;
/// Strokes of the ABS in a second.
pub const ABS_HZ: f32 = 11.0;
const SETTLE_S: f32 = 0.05;
const LEVEL_DB: f32 = -22.0;

/// Pads on discs that are never quite flat: a dry hiss that comes and goes with
/// each turn, and a thin squeak in part of it.
pub fn brake_rub(seed: u32) -> Loop {
    let len = (TURNS * WHEEL_M / BRAKE_RUB_MPS * RATE) as usize;
    let mut rng = Rng::new(seed, 25);
    let white = rng.white(len);
    let grain = Wobble::new(&mut rng, len, 40.0);
    let mood = Wobble::new(&mut rng, len, 1.7);
    let waver = Wobble::new(&mut rng, len, 9.0);
    let turn = TURNS / len as f32 * TAU;
    let squeak = (2_380.0 * len as f32 / RATE).round() / len as f32 * TAU;
    let (high, low) = (rng.unit() * TAU, rng.unit() * TAU);

    let mut dust = Biquad::bandpass(3_300.0, 0.6);
    let mut pad = Biquad::bandpass(1_250.0, 0.8);
    let mut dull = OnePole::new(6_500.0);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let at = index as f32;
        let warp = 1.0 + 0.40 * (turn * at + high).sin() + 0.16 * (2.0 * turn * at + low).sin();
        let noise = white[index] * warp * (1.0 + 0.25 * grain.at(index));
        let thin = (0.9 * mood.at(index) * warp).max(0.0).powi(2);
        let bend = 5.0 * waver.at(index);
        let tone = (squeak * at + bend).sin() + 0.35 * (2.0 * (squeak * at + bend)).sin();
        dull.run(dust.run(noise) + 0.6 * pad.run(noise) + 0.13 * thin * tone)
    });
    finish_loop(samples, LEVEL_DB)
}

/// The ABS letting go and biting again: a dull hammering under the pedal.
pub fn abs_hammer(seed: u32) -> Loop {
    const STROKES: usize = 22;
    let len = (STROKES as f32 / ABS_HZ * RATE) as usize;
    let mut rng = Rng::new(seed, 26);
    let mut taps = vec![0.0_f32; len];
    for stroke in 0..STROKES {
        let force = 0.75 + 0.25 * rng.signed();
        for (late, share) in [(0.0, 1.0), (0.45, 0.55)] {
            let at = (stroke as f32 + late + 0.03 * rng.signed()) / STROKES as f32;
            taps[(at.rem_euclid(1.0) * len as f32) as usize % len] += force * share;
        }
    }
    let white = rng.white(len);
    let mut floor = Biquad::bandpass(88.0, 2.0);
    let mut pump = Biquad::bandpass(235.0, 2.4);
    let mut valve = Biquad::bandpass(1_350.0, 1.6);
    let mut open = OnePole::new(70.0);
    let mut soft = OnePole::new(900.0);
    let mut dull = OnePole::new(1_800.0);
    let samples = render_ring(len, (4.0 * SETTLE_S * RATE) as usize, |index| {
        let tap = soft.run(60.0 * taps[index]);
        let flow = open.run(60.0 * taps[index]);
        dull.run(
            3.0 * floor.run(tap)
                + 2.0 * pump.run(tap)
                + 0.8 * valve.run(tap)
                + 0.10 * white[index] * flow,
        )
    });
    finish_loop(samples, LEVEL_DB)
}
