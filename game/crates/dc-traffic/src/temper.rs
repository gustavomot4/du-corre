//! What makes one driver different from the next, and one hour from another.

use crate::chance::Chance;
use crate::kinds::Kind;

/// How somebody drives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temper {
    /// Part of the usual speed they go at.
    pub pace: f32,
    /// Kept to whoever is ahead, s and m.
    pub headway_s: f32,
    pub gap_m: f32,
    /// From the car ahead moving to theirs moving, s.
    pub react_s: f32,
    /// Braking they accept rather than go through a yellow light, m/s².
    pub nerve: f32,
    /// What a freer lane must be worth to them, m/s².
    pub itch: f32,
}

impl Temper {
    /// Most people are alike; some are in a hurry and some have all day.
    pub fn draw(chance: &mut Chance, kind: &Kind) -> Self {
        let hurry = (chance.share() + chance.share() + chance.share()) / 3.0;
        let hurry = if chance.share() < 0.12 { 1.0 } else { hurry };
        let mix = |calm: f32, rushed: f32| calm + (rushed - calm) * hurry;
        Self {
            pace: mix(0.74, 1.30) * kind.pace,
            headway_s: mix(1.75, 0.80),
            gap_m: mix(2.5, 1.15),
            react_s: mix(1.3, 0.15) * chance.between(0.7, 1.3),
            nerve: mix(4.2, 1.8),
            itch: mix(1.3, 0.15),
        }
    }
}

/// How busy the streets are at `hour`, as a part of the fullest: (hour, part).
const DAY: [(f32, f32); 11] = [
    (0.0, 0.42),
    (3.0, 0.16),
    (5.0, 0.24),
    (7.5, 1.0),
    (9.5, 0.92),
    (11.5, 0.72),
    (15.0, 0.74),
    (18.0, 1.0),
    (19.5, 0.95),
    (22.0, 0.70),
    (24.0, 0.42),
];

/// The part of the traffic that is out at `hour`, 0..24.
pub fn bustle(hour: f32) -> f32 {
    let hour = hour.rem_euclid(24.0);
    DAY.windows(2)
        .find(|w| hour <= w[1].0)
        .map_or(DAY[0].1, |w| {
            let t = (hour - w[0].0) / (w[1].0 - w[0].0);
            w[0].1 + (w[1].1 - w[0].1) * t
        })
}

/// Traffic comes in waves: a slow swell around 1 that never repeats soon.
pub fn swell(clock: f64) -> f32 {
    let wave = |period: f64, shift: f64| (std::f64::consts::TAU * (clock / period + shift)).sin();
    (1.0 + 0.13 * wave(97.0, 0.1) + 0.10 * wave(61.0, 0.6)) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::KINDS;

    #[test]
    fn drivers_differ_and_none_is_reckless() {
        let mut chance = Chance::new(3);
        let all: Vec<Temper> = (0..500)
            .map(|_| Temper::draw(&mut chance, &KINDS[0]))
            .collect();
        for t in &all {
            assert!((0.7..1.35).contains(&t.pace), "{t:?}");
            assert!(t.headway_s >= 0.8 && t.gap_m > 1.1 && t.react_s > 0.1);
        }
        let quick = all.iter().filter(|t| t.pace > 1.15).count();
        let slow = all.iter().filter(|t| t.pace < 0.92).count();
        assert!(quick > 50 && slow > 50, "{quick} {slow}");
    }

    #[test]
    fn rush_hour_is_full_and_the_small_hours_are_empty() {
        assert!(bustle(3.0) < 0.2 && bustle(7.5) > 0.99 && bustle(18.0) > 0.99);
        assert!((bustle(24.0) - bustle(0.0)).abs() < 1e-5);
        for k in 0..240 {
            assert!((0.1..=1.0).contains(&bustle(k as f32 * 0.1)));
            assert!((0.75..1.25).contains(&swell(f64::from(k) * 7.0)));
        }
    }
}
