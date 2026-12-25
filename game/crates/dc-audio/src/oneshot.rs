//! Sounds played once: the gear going in, the body hitting something and what
//! stood on the sidewalk flying off.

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

/// The driveline taking the engine's pull back after a gear change: mounts,
/// shafts and joints wind up all at once, and something loose answers.
pub fn driveline_shove(seed: u32) -> Vec<i16> {
    let mut rng = Rng::new(seed, 43);
    let mut modes: Vec<Mode> = [
        (52.0, 0.060, 1.0),
        (79.0, 0.045, 0.8),
        (136.0, 0.026, 0.45),
        (318.0, 0.012, 0.22),
    ]
    .into_iter()
    .map(|(freq_hz, fall_s, level)| Mode {
        at_s: 0.0,
        freq_hz: freq_hz * (1.0 + 0.05 * rng.signed()),
        fall_s,
        level,
    })
    .collect();
    for _ in 0..3 {
        modes.push(Mode {
            at_s: 0.02 + 0.07 * rng.unit(),
            freq_hz: 900.0 + 900.0 * rng.unit(),
            fall_s: 0.004,
            level: 0.10 * (0.4 + 0.6 * rng.unit()),
        });
    }
    let mut dull = OnePole::new(2_200.0);
    let mut cut = Biquad::highpass(34.0, 0.7);
    let samples: Vec<f32> = (0..(0.24 * RATE) as usize)
        .map(|index| cut.run(dull.run((1.4 * strike(&modes, index as f32 / RATE)).tanh())))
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

/// What a car can knock off the sidewalk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Knock {
    /// Hollow plastic, with something loose inside.
    Bin,
    /// Soft and heavy, with the rustle of the plastic.
    Bags,
    /// A steel pole and its plate, which ring.
    Sign,
    /// Fibreglass that cracks, and the bell of the telephone.
    Phone,
    /// Rubber.
    Cone,
}

/// What one of them sounds like.
struct Recipe {
    /// Frequency, fall and level of each tone.
    tones: &'static [(f32, f32, f32)],
    /// Centre, fall and level of the noise.
    noise: (f32, f32, f32),
    /// When it lands again, s, and how hard.
    bounces: &'static [(f32, f32)],
}

impl Knock {
    fn recipe(self) -> Recipe {
        match self {
            Self::Bin => Recipe {
                tones: &[
                    (142.0, 0.045, 1.0),
                    (287.0, 0.030, 0.7),
                    (455.0, 0.022, 0.5),
                    (820.0, 0.012, 0.25),
                ],
                noise: (1_100.0, 0.030, 0.7),
                bounces: &[(0.33, 0.5), (0.47, 0.3), (0.56, 0.18)],
            },
            Self::Bags => Recipe {
                tones: &[(74.0, 0.060, 1.0), (118.0, 0.040, 0.5)],
                noise: (2_300.0, 0.110, 1.1),
                bounces: &[(0.38, 0.35)],
            },
            Self::Sign => Recipe {
                tones: &[
                    (98.0, 0.040, 0.7),
                    (412.0, 0.260, 0.42),
                    (1_087.0, 0.200, 0.34),
                    (1_893.0, 0.150, 0.24),
                    (3_120.0, 0.090, 0.15),
                    (4_430.0, 0.050, 0.08),
                ],
                noise: (2_000.0, 0.012, 0.6),
                bounces: &[(0.42, 0.55), (0.61, 0.35), (0.72, 0.2)],
            },
            Self::Phone => Recipe {
                tones: &[
                    (96.0, 0.060, 1.0),
                    (233.0, 0.040, 0.6),
                    (610.0, 0.024, 0.35),
                    (2_093.0, 0.300, 0.09),
                    (2_637.0, 0.240, 0.07),
                ],
                noise: (1_500.0, 0.060, 1.2),
                bounces: &[(0.36, 0.45), (0.52, 0.25)],
            },
            Self::Cone => Recipe {
                tones: &[(126.0, 0.035, 1.0), (241.0, 0.020, 0.4)],
                noise: (700.0, 0.018, 0.4),
                bounces: &[(0.30, 0.4), (0.44, 0.22)],
            },
        }
    }
}

/// A thing thrown by a car: the blow and then landing on the road.
pub fn knock(what: Knock, seed: u32) -> Vec<i16> {
    let mut rng = Rng::new(seed, 50 + what as u32);
    let Recipe {
        tones,
        noise,
        bounces,
    } = what.recipe();
    let blows: Vec<(f32, f32)> = std::iter::once((0.0, 1.0))
        .chain(bounces.iter().copied())
        .collect();
    let mut modes = Vec::new();
    for (at_s, force) in &blows {
        for (freq_hz, fall_s, level) in tones {
            modes.push(Mode {
                at_s: *at_s,
                // It lands on another corner each time.
                freq_hz: freq_hz * (1.0 + 0.05 * rng.signed()),
                fall_s: *fall_s,
                level: level * force * (0.8 + 0.2 * rng.unit()),
            });
        }
    }
    let (center_hz, fall_s, noise_level) = noise;
    let mut rough = Biquad::bandpass(center_hz, 0.6);
    let mut dull = OnePole::new(5_200.0);
    let mut cut = Biquad::highpass(45.0, 0.7);
    let samples: Vec<f32> = (0..(1.0 * RATE) as usize)
        .map(|index| {
            let time_s = index as f32 / RATE;
            let scrape: f32 = blows
                .iter()
                .filter(|(at_s, _)| time_s >= *at_s)
                .map(|(at_s, force)| {
                    let since = time_s - at_s;
                    force * (1.0 - (-since / 0.000_8).exp()) * (-since / fall_s).exp()
                })
                .sum();
            let sum = strike(&modes, time_s) + noise_level * rough.run(rng.signed() * scrape);
            cut.run(dull.run((1.2 * sum).tanh()))
        })
        .collect();
    finish_shot(&samples, 0.6)
}
