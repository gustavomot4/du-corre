//! The horn of a small car of the nineties: two electric discs, a third apart.

use std::f32::consts::TAU;

use crate::dsp::{Biquad, finish_loop, render_ring};
use crate::{Loop, RATE};

/// Every note here is even, so half a second holds whole turns of all of them.
const LOOP_S: f32 = 0.5;
const LEVEL_DB: f32 = -15.0;
/// The two discs, Hz, and how loud the second is.
const NOTES: [(f32, f32); 2] = [(402.0, 1.0), (506.0, 0.85)];
const HARMONICS: u32 = 16;
/// The disc bolted to the membrane rings here and gives the horn its bite, Hz.
const DISC_HZ: f32 = 2_300.0;

/// The horn for as long as it is pressed.
pub fn horn() -> Loop {
    let mut disc = Biquad::bandpass(DISC_HZ, 1.4);
    let mut mouth = Biquad::highpass(320.0, 0.7);
    let mut far = Biquad::lowpass(5_200.0, 0.7);
    let len = (LOOP_S * RATE) as usize;
    let lap = render_ring(len, len, |k| {
        let t = k as f32 / RATE;
        let mut sound = 0.0;
        for (note, level) in NOTES {
            // The membrane hits its core once a turn: a hard edge, not a sine.
            let mut turn = 0.0;
            for h in 1..=HARMONICS {
                turn += (TAU * (note * h as f32 * t).fract()).sin() / h as f32;
            }
            sound += level * (1.6 * turn).tanh();
        }
        far.run(mouth.run(0.7 * sound + 1.5 * disc.run(sound)))
    });
    finish_loop(lap, LEVEL_DB)
}
