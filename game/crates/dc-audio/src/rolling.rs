//! What the car sounds like just by moving: road, cobble and wind.

use crate::dsp::{Biquad, OnePole, finish_loop, render_ring};
use crate::noise::{Rng, Wobble};
use crate::{Loop, RATE};

/// Speed the road loop was made for. At another speed, pitch it gently.
pub const ROAD_ROLL_MPS: f32 = 16.0;
/// Speed the cobble loop was made for. Its pitch is `speed / COBBLE_ROLL_MPS`,
/// because the stones really go by faster.
pub const COBBLE_ROLL_MPS: f32 = 10.0;
/// Speed the wind loop was made for.
pub const WIND_MPS: f32 = 30.0;

const LOOP_S: f32 = 4.0;
const SETTLE_S: f32 = 0.1;
/// The three loops sound equally loud at the same gain.
const LEVEL_DB: f32 = -20.0;

/// Tyres rolling on asphalt: the hum of the tread around 700 Hz over the low
/// rumble that comes through the body.
pub fn road_roll(seed: u32) -> Loop {
    let len = (LOOP_S * RATE) as usize;
    let mut rng = Rng::new(seed, 30);
    let white = rng.white(len);
    let patch = Wobble::new(&mut rng, len, 9.0);

    let mut rumble = Biquad::bandpass(95.0, 0.6);
    let mut tread = Biquad::bandpass(680.0, 0.65);
    let mut dull = OnePole::new(1_500.0);
    let mut cut = Biquad::highpass(40.0, 0.7);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let noise = white[index] * (1.0 + 0.16 * patch.at(index));
        cut.run(dull.run(2.4 * rumble.run(noise) + tread.run(noise)))
    });
    finish_loop(samples, LEVEL_DB)
}

/// Paralelepípedo at [`COBBLE_ROLL_MPS`]. Each stone knocks the front wheels and,
/// a wheelbase later, the rear ones. Rows are uneven, so the rumble has a beat
/// and never becomes a tone.
pub fn cobble_roll(seed: u32) -> Loop {
    const STONE_M: f32 = 0.17;
    const WHEELBASE_M: f32 = 2.49;
    let len = (LOOP_S * RATE) as usize;
    let mut rng = Rng::new(seed, 31);
    let mut knocks = vec![0.0_f32; len];
    let rows = (LOOP_S * COBBLE_ROLL_MPS / STONE_M) as usize;
    let spacing = len as f32 / rows as f32;
    let rear = (WHEELBASE_M / COBBLE_ROLL_MPS * RATE) as usize;
    let sag = Wobble::new(&mut rng, len, 6.0);
    for side in 0..2 {
        for row in 0..rows {
            let at = (row as f32 + 0.5 * side as f32 + 0.16 * rng.bell()) * spacing;
            let at = at.rem_euclid(len as f32) as usize % len;
            // Now and then a stone stands proud or is missing.
            let proud = if rng.unit() < 0.10 { 1.3 } else { 0.0 };
            let force = (0.55 + 0.25 * rng.bell() + proud) * (1.0 + 0.5 * sag.at(at));
            knocks[at] += force.max(0.0);
            knocks[(at + rear) % len] += 0.8 * force.max(0.0);
        }
    }
    let white = rng.white(len);

    let mut strike = OnePole::new(420.0);
    let mut hop = Biquad::bandpass(74.0, 1.8);
    let mut panel = Biquad::bandpass(165.0, 1.6);
    let mut slap = Biquad::bandpass(430.0, 1.0);
    let mut scuff = OnePole::new(35.0);
    let mut grit = Biquad::bandpass(900.0, 0.6);
    let mut cut = Biquad::highpass(38.0, 0.7);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let knock = strike.run(knocks[index] * 40.0);
        let contact = scuff.run(knocks[index] * 40.0);
        let sum = 2.2 * hop.run(knock)
            + 1.5 * panel.run(knock)
            + 1.1 * slap.run(knock)
            + 1.3 * grit.run(white[index]) * (0.05 + contact);
        cut.run((1.6 * sum).tanh())
    });
    finish_loop(samples, LEVEL_DB)
}

/// Air over the body: broad noise that swells in gusts, with a faint hollow
/// tone around the mirrors.
pub fn wind(seed: u32) -> Loop {
    let len = (LOOP_S * 1.25 * RATE) as usize;
    let mut rng = Rng::new(seed, 32);
    let white = rng.white(len);
    let gust = Wobble::new(&mut rng, len, 1.6);
    let flutter = Wobble::new(&mut rng, len, 14.0);

    let mut wide = OnePole::new(330.0);
    let mut soft = OnePole::new(2_400.0);
    let mut hollow = Biquad::bandpass(560.0, 1.6);
    let mut cut = Biquad::highpass(70.0, 0.6);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, |index| {
        let push = 1.0 + 0.24 * gust.at(index) + 0.10 * flutter.at(index);
        let air = white[index] * push;
        let tone = hollow.run(air) * (0.35 + 0.25 * gust.at(index));
        cut.run(soft.run(2.0 * wide.run(air) + tone))
    });
    finish_loop(samples, LEVEL_DB)
}
