//! Sounds played once: the gear going in and the body hitting something.

use std::f32::consts::TAU;

use crate::RATE;
use crate::dsp::{Biquad, OnePole, finish_shot};
use crate::noise::Rng;

/// Something struck: a damped tone that starts at `at_s`.
struct Mode {
    at_s: f32,
    freq_hz: f32,
    fall_s: f32,
    level: f32,
}

impl Mode {
    /// Rises over a fraction of a millisecond, so that it never clicks.
    fn at(&self, time_s: f32) -> f32 {
        let since = time_s - self.at_s;
        if since <= 0.0 {
            return 0.0;
        }
        let onset = 1.0 - (-since / 0.000_4).exp();
        self.level * onset * (-since / self.fall_s).exp() * (TAU * self.freq_hz * since).sin()
    }
}

fn strike(modes: &[Mode], time_s: f32) -> f32 {
    modes.iter().map(|mode| mode.at(time_s)).sum()
}

/// The gear engaging: the lever's tap, then the dogs meshing and the driveline
/// taking up its slack.
pub fn shift_clunk(seed: u32) -> Vec<i16> {
    let mut rng = Rng::new(seed, 40);
    let mut modes = Vec::new();
    for (at_s, force) in [(0.0, 0.45), (0.034, 1.0)] {
        for (freq_hz, fall_s, level) in [
            (118.0, 0.026, 1.0),
            (247.0, 0.016, 0.55),
            (610.0, 0.008, 0.30),
            (1_340.0, 0.005, 0.20),
            (2_150.0, 0.003, 0.10),
        ] {
            modes.push(Mode {
                at_s,
                freq_hz: freq_hz * (1.0 + 0.06 * rng.signed()),
                fall_s,
                level: level * force,
            });
        }
    }
    let mut dull = OnePole::new(3_000.0);
    let mut cut = Biquad::highpass(45.0, 0.7);
    let samples: Vec<f32> = (0..(0.17 * RATE) as usize)
        .map(|index| cut.run(dull.run(strike(&modes, index as f32 / RATE))))
        .collect();
    finish_shot(&samples, 0.6)
}

/// The body hitting something: a heavy thud, sheet metal that rings for an
/// instant, the crunch of it folding and a few loose bits settling.
pub fn impact(seed: u32) -> Vec<i16> {
    let mut rng = Rng::new(seed, 41);
    let mut modes = vec![
        Mode {
            at_s: 0.0,
            freq_hz: 68.0,
            fall_s: 0.070,
            level: 1.0,
        },
        Mode {
            at_s: 0.0,
            freq_hz: 113.0,
            fall_s: 0.050,
            level: 0.8,
        },
    ];
    // Panel modes are not harmonic: evenly spread and then shaken by the seed.
    for index in 0..14 {
        let spread = index as f32 / 13.0;
        modes.push(Mode {
            at_s: 0.004 * rng.unit(),
            freq_hz: 210.0 * 9.0_f32.powf(spread) * (1.0 + 0.12 * rng.signed()),
            fall_s: 0.052 - 0.036 * spread,
            level: 0.34 * (1.0 - 0.66 * spread) * (0.6 + 0.4 * rng.unit()),
        });
    }
    for _ in 0..7 {
        modes.push(Mode {
            at_s: 0.05 + 0.20 * rng.unit(),
            freq_hz: 500.0 + 1_300.0 * rng.unit(),
            fall_s: 0.007,
            level: 0.09 * (0.4 + 0.6 * rng.unit()),
        });
    }
    let mut crunch = Biquad::bandpass(780.0, 0.6);
    let mut dull = OnePole::new(2_400.0);
    let mut cut = Biquad::highpass(38.0, 0.7);
    let samples: Vec<f32> = (0..(0.45 * RATE) as usize)
        .map(|index| {
            let time_s = index as f32 / RATE;
            let fold = (1.0 - (-time_s / 0.001).exp()) * (-time_s / 0.045).exp();
            let noise = crunch.run(rng.signed() * fold);
            let sum = strike(&modes, time_s) + 1.5 * noise;
            cut.run(dull.run((1.3 * sum).tanh()))
        })
        .collect();
    finish_shot(&samples, 0.7)
}
