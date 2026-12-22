//! Traffic lights. Every junction has a plan of its own, and what its lights
//! show follows from the clock alone: the drivers, whoever is on foot, the
//! police and `signal_lens.gdshader` work it out by themselves and agree.
//!
//! No two cycles are alike: a few seconds go from one way to the other.

use crate::codec::{DecodeError, Reader, Writer};

/// At the end of its turn each way gets this much yellow, s, and then this much
/// in which nobody goes.
const YELLOW_S: f32 = 3.5;
const CLEAR_S: f32 = 1.5;
/// The turn of the first way grows or shrinks by up to this much, s.
pub const SWAY_S: u8 = 4;
/// No turn is shorter than this, s.
const LEAST_S: u8 = 12;
/// Lights that sleep blink yellow between these hours.
const SMALL_HOURS: [f32; 2] = [0.5, 5.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Go,
    Hurry,
    Stop,
    /// Yellow, on and off: everybody goes, with care.
    Blink,
}

/// How the lights of one junction take turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    pub cycle_s: u8,
    /// Its cycle starts this much before the clock's, s.
    pub lead_s: u8,
    /// Of the cycle, what belongs to the first way, s.
    pub first_s: u8,
    /// Says how each cycle differs from the one before.
    pub seed: u8,
    /// Only blinks in the small hours.
    pub sleeps: bool,
}

/// One light: its junction's plan and which of the two ways it is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Phase {
    pub timing: Timing,
    pub second: bool,
}

/// Whether the lights of quiet junctions sleep at `hour`, 0..24.
pub fn small_hours(hour: f32) -> bool {
    (SMALL_HOURS[0]..SMALL_HOURS[1]).contains(&hour.rem_euclid(24.0))
}

impl Timing {
    /// The seconds the first way has in cycle `n`.
    fn first(&self, n: i64) -> f32 {
        let mut h = (n as u32)
            .wrapping_mul(0x9E37_79B1)
            .wrapping_add(u32::from(self.seed).wrapping_mul(0x85EB_CA77));
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 13;
        let sway = f32::from((h % u32::from(2 * SWAY_S + 1)) as u8) - f32::from(SWAY_S);
        f32::from(self.first_s) + sway
    }

    /// Which cycle it is at `clock` seconds, and how far into it, s.
    fn now(&self, clock: f64) -> (i64, f32) {
        let cycle = f64::from(self.cycle_s.max(1));
        let t = clock + f64::from(self.lead_s);
        ((t / cycle).floor() as i64, t.rem_euclid(cycle) as f32)
    }

    /// Whether both ways have time enough in every cycle.
    pub fn is_fair(&self) -> bool {
        let least = LEAST_S + SWAY_S;
        self.first_s >= least && self.cycle_s >= self.first_s.saturating_add(least)
    }
}

impl Phase {
    /// What it shows at `clock` seconds; `late` in the small hours.
    pub fn signal(&self, clock: f64, late: bool) -> Signal {
        if late && self.timing.sleeps {
            return Signal::Blink;
        }
        let (n, t) = self.timing.now(clock);
        let first = self.timing.first(n);
        let end = if self.second {
            f32::from(self.timing.cycle_s)
        } else {
            first
        };
        if (self.second && t < first) || t >= end - CLEAR_S {
            Signal::Stop
        } else if t >= end - CLEAR_S - YELLOW_S {
            Signal::Hurry
        } else {
            Signal::Go
        }
    }

    /// How much longer cars will be held at `clock`, s; 0 while they may go.
    pub fn red_left(&self, clock: f64, late: bool) -> f32 {
        if self.signal(clock, late) != Signal::Stop {
            return 0.0;
        }
        let (n, t) = self.timing.now(clock);
        let first = self.timing.first(n);
        let cycle = f32::from(self.timing.cycle_s);
        match self.second {
            false => cycle - t,
            true if t < first => first - t,
            true => cycle - t + self.timing.first(n + 1),
        }
    }

    pub(crate) fn encode(phase: Option<&Self>, out: &mut Writer) {
        let Some(phase) = phase else {
            out.u8(0);
            return;
        };
        out.u8(1 + u8::from(phase.second));
        let t = phase.timing;
        for v in [t.cycle_s, t.lead_s, t.first_s, t.seed, u8::from(t.sleeps)] {
            out.u8(v);
        }
    }

    pub(crate) fn decode(input: &mut Reader) -> Result<Option<Self>, DecodeError> {
        let second = match input.u8()? {
            0 => return Ok(None),
            1 => false,
            2 => true,
            _ => return Err(DecodeError::Invalid("traffic light")),
        };
        let timing = Timing {
            cycle_s: input.u8()?,
            lead_s: input.u8()?,
            first_s: input.u8()?,
            seed: input.u8()?,
            sleeps: input.u8()? != 0,
        };
        if !timing.is_fair() {
            return Err(DecodeError::Invalid("traffic light"));
        }
        Ok(Some(Self { timing, second }))
    }

    /// What the shader of the lenses needs, in numbers that survive as half
    /// floats: cycle, lead, first turn, and the rest together.
    pub fn for_lens(&self) -> [f32; 4] {
        let t = self.timing;
        let rest = u16::from(t.seed) + 256 * u16::from(self.second) + 512 * u16::from(t.sleeps);
        [
            f32::from(t.cycle_s),
            f32::from(t.lead_s),
            f32::from(t.first_s),
            f32::from(rest),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIMING: Timing = Timing {
        cycle_s: 52,
        lead_s: 17,
        first_s: 30,
        seed: 9,
        sleeps: true,
    };
    const BOTH: [Phase; 2] = [
        Phase {
            timing: TIMING,
            second: false,
        },
        Phase {
            timing: TIMING,
            second: true,
        },
    ];

    #[test]
    fn two_ways_are_never_open_together_and_each_gets_its_turn() {
        let mut seen = [[0; 3]; 2];
        for k in 0..40_000 {
            let clock = f64::from(k) * 0.05;
            let now = BOTH.map(|p| p.signal(clock, false));
            assert!(now.contains(&Signal::Stop), "{clock}: {now:?}");
            for (way, signal) in now.into_iter().enumerate() {
                seen[way][signal as usize] += 1;
            }
        }
        // Green, yellow and red all show; the first way has more green.
        assert!(seen.iter().flatten().all(|n| *n > 1_000), "{seen:?}");
        assert!(seen[0][0] > seen[1][0], "{seen:?}");
    }

    #[test]
    fn the_red_ends_when_it_says() {
        for phase in BOTH {
            for k in 0..4_000 {
                let clock = f64::from(k) * 0.25;
                let left = phase.red_left(clock, false);
                if left > 0.0 {
                    let then = clock + f64::from(left);
                    assert_eq!(phase.signal(then - 0.01, false), Signal::Stop, "{clock}");
                    assert_eq!(phase.signal(then + 0.01, false), Signal::Go, "{clock}");
                }
            }
        }
    }

    #[test]
    fn cycles_differ_from_each_other() {
        let turns: std::collections::BTreeSet<i32> =
            (0..30).map(|n| TIMING.first(n) as i32).collect();
        assert!(turns.len() > 5, "{turns:?}");
        let (low, high) = (turns.first(), turns.last());
        assert!(low >= Some(&26) && high <= Some(&34), "{turns:?}");
    }

    /// `signal_lens.gdshader` works out the same thing on the card, with the
    /// same steps as here.
    #[test]
    fn the_lens_shows_what_the_drivers_obey() {
        for seed in [0, 7, 255] {
            for mut phase in BOTH {
                let second = phase.second;
                phase.timing.seed = seed;
                let [cycle, lead, first, rest] = phase.for_lens();
                let rest = rest as u32;
                assert_eq!(rest & 256 != 0, second);
                for k in 0..4000_u32 {
                    let clock = k as f32 * 0.7;
                    let n = ((clock + lead) / cycle).floor();
                    let t = clock + lead - n * cycle;
                    let mut h = (n as i32 as u32)
                        .wrapping_mul(0x9E37_79B1)
                        .wrapping_add((rest & 255).wrapping_mul(0x85EB_CA77));
                    h ^= h >> 15;
                    h = h.wrapping_mul(0x2C1B_3C6D);
                    h ^= h >> 13;
                    let first = first + (h % 9) as f32 - 4.0;
                    let end = if second { cycle } else { first };
                    let shown = if t >= end - 1.5 || second && t < first {
                        Signal::Stop
                    } else if t >= end - 5.0 {
                        Signal::Hurry
                    } else {
                        Signal::Go
                    };
                    // On the very instant it changes either will do.
                    let near = |d: f32| phase.signal(f64::from(clock + d), false);
                    assert!(
                        [near(0.0), near(0.01), near(-0.01)].contains(&shown),
                        "{clock} s"
                    );
                }
            }
        }
    }

    #[test]
    fn quiet_junctions_only_blink_in_the_small_hours() {
        assert!(small_hours(3.0) && !small_hours(21.5) && !small_hours(0.0));
        for phase in BOTH {
            assert_eq!(phase.signal(4.0, true), Signal::Blink);
            assert_eq!(phase.red_left(4.0, true), 0.0);
        }
        let awake = Phase {
            timing: Timing {
                sleeps: false,
                ..TIMING
            },
            second: true,
        };
        assert_eq!(awake.signal(4.0, true), awake.signal(4.0, false));
    }

    #[test]
    fn a_plan_survives_the_file_and_an_unfair_one_does_not() {
        for phase in [None, Some(BOTH[0]), Some(BOTH[1])] {
            let mut out = Writer::default();
            Phase::encode(phase.as_ref(), &mut out);
            assert_eq!(Phase::decode(&mut Reader::raw(&out.0)), Ok(phase));
        }
        let mut out = Writer::default();
        let mut wrong = BOTH[0];
        wrong.timing.first_s = 45;
        Phase::encode(Some(&wrong), &mut out);
        assert!(Phase::decode(&mut Reader::raw(&out.0)).is_err());
    }
}
