//! What makes one driver different from the next, and one hour from another.

use crate::chance::Chance;
use crate::kinds::Kind;

/// The four kinds of driver anybody meets on the way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Manner {
    /// All day, a long gap ahead, and never through a yellow light.
    Careful,
    Usual,
    /// Always late: close behind, first off the line, quick on the horn.
    Quick,
    /// Sews through the lanes: any gap will do, and no turn signal.
    Weaver,
    /// Out to race, in a car made for it: see `racer.rs`.
    Racer,
}

/// Usual braking, m/s².
pub(crate) const BRAKE: f32 = 2.3;

/// How somebody drives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temper {
    pub manner: Manner,
    /// Part of the usual speed they go at.
    pub pace: f32,
    /// Picking up speed, and slowing down for what is ahead, m/s².
    pub pull: f32,
    pub brake: f32,
    /// Kept to whoever is ahead, s and m.
    pub headway_s: f32,
    pub gap_m: f32,
    /// From the car ahead moving to theirs moving, s.
    pub react_s: f32,
    /// Braking they accept rather than go through a yellow light, m/s².
    pub nerve: f32,
    /// What a freer lane must be worth to them, m/s².
    pub itch: f32,
    /// Braking they put others through for it, m/s².
    pub rude: f32,
    /// How fast they change lanes, and between which gaps, as parts of what is
    /// usual.
    pub swerve: f32,
    pub squeeze: f32,
    /// How long they put up with something, as a part of what is usual.
    pub patience: f32,
}

impl Temper {
    /// Late at night there are fewer drivers, and more of them in a hurry.
    pub fn draw(chance: &mut Chance, kind: &Kind, hour: f32) -> Self {
        let night = !(5.5..21.0).contains(&hour);
        // Whoever carries people or papers behaves.
        let steady = kind.bus || kind.pace < 1.0;
        let (careful, quick, weaver) = match (steady, night) {
            (true, _) => (0.30, 0.0, 0.0),
            (false, false) => (0.20, 0.22, 0.11),
            (false, true) => (0.14, 0.27, 0.18),
        };
        let pick = chance.share();
        let manner = if pick < weaver {
            Manner::Weaver
        } else if pick < weaver + quick {
            Manner::Quick
        } else if pick < weaver + quick + careful {
            Manner::Careful
        } else {
            Manner::Usual
        };
        Self::of(manner, chance, kind)
    }

    pub fn of(manner: Manner, chance: &mut Chance, kind: &Kind) -> Self {
        // From all the time in the world, 0, to none at all, 1.
        let hurry = match manner {
            Manner::Careful => chance.between(0.0, 0.22),
            Manner::Usual => chance.between(0.32, 0.68),
            Manner::Quick => chance.between(0.85, 1.0),
            Manner::Weaver | Manner::Racer => 1.0,
        };
        let mix = |calm: f32, rushed: f32| calm + (rushed - calm) * hurry;
        let usual = Self {
            manner,
            pace: mix(0.80, 1.34) * kind.pace,
            pull: mix(1.8, 2.8),
            brake: BRAKE,
            headway_s: mix(1.55, 0.75),
            gap_m: mix(2.8, 1.15),
            react_s: mix(0.8, 0.15) * chance.between(0.7, 1.3),
            nerve: mix(4.2, 1.8),
            itch: mix(0.30, 0.03),
            rude: mix(1.0, 1.8),
            swerve: mix(0.75, 1.35),
            squeeze: mix(1.25, 0.8),
            patience: mix(1.7, 0.45),
        };
        match manner {
            Manner::Weaver => Self {
                pace: chance.between(1.38, 1.52) * kind.pace,
                pull: 3.3,
                headway_s: 0.65,
                itch: 0.02,
                rude: 3.2,
                swerve: 2.4,
                squeeze: 0.42,
                ..usual
            },
            Manner::Racer => Self {
                pace: chance.between(1.45, 1.6),
                brake: 4.6,
                headway_s: 0.6,
                react_s: 0.06,
                nerve: 1.3,
                itch: 0.01,
                rude: 3.2,
                swerve: 2.6,
                squeeze: 0.42,
                patience: 0.3,
                ..usual
            },
            // Stays in lane unless it makes a real difference.
            Manner::Careful => Self {
                itch: 1.2,
                squeeze: 1.5,
                ..usual
            },
            _ => usual,
        }
    }

    /// Whether others are told about the next move.
    pub fn signals(&self) -> bool {
        !matches!(self.manner, Manner::Weaver | Manner::Racer)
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

    fn drawn(kind: usize, hour: f32) -> Vec<Temper> {
        let mut chance = Chance::new(3);
        (0..1000)
            .map(|_| Temper::draw(&mut chance, &KINDS[kind], hour))
            .collect()
    }

    fn part(all: &[Temper], manner: Manner) -> f32 {
        all.iter().filter(|t| t.manner == manner).count() as f32 / all.len() as f32
    }

    #[test]
    fn there_is_every_kind_of_driver_and_none_is_blind() {
        let day = drawn(0, 15.0);
        for t in &day {
            assert!((0.7..1.55).contains(&t.pace), "{t:?}");
            assert!(t.headway_s >= 0.6 && t.gap_m > 1.1 && t.react_s > 0.1);
        }
        assert!((0.15..0.33).contains(&part(&day, Manner::Careful)));
        assert!((0.05..0.14).contains(&part(&day, Manner::Weaver)));
        let night = drawn(0, 23.0);
        assert!(part(&night, Manner::Weaver) > part(&day, Manner::Weaver));
        // A bus with passengers does not sew through the traffic.
        let bus = KINDS.iter().position(|k| k.bus).unwrap_or_default();
        assert_eq!(part(&drawn(bus, 23.0), Manner::Weaver), 0.0);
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
