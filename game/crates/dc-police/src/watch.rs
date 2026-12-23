//! What a patrol makes of what it sees. Suspicion grows with every offence and
//! fades when the player behaves, so slowing down in time is always a way out.
//! This is a game about driving fast: going fast, sliding and red lights alone
//! only make them look. It takes somebody hurt by it to reach for the siren.

use crate::offence::{Offence, Tally};

/// Over the limit by this much nobody bothers, as a ratio.
const TOLERATED: f32 = 1.8;
/// Suspicion per second for each time over the limit, and at most.
const SPEEDING_PER_S: f32 = 1.1;
const SPEEDING_MOST: f32 = 1.2;
const WRONG_WAY_PER_S: f32 = 0.22;
/// Creeping the wrong way out of a garage is fine, m/s.
const WRONG_WAY_MPS: f32 = 6.0;
const RECKLESS_PER_S: f32 = 0.5;
/// Tyres rubbing slower than this are only a brisk corner, m/s.
const SLIDE_MPS: f32 = 3.5;
const RED_LIGHT: f32 = 0.35;
/// For a crash: at the lightest and per m/s it took.
const CRASH: f32 = 0.1;
const CRASH_PER_MPS: f32 = 0.07;
const LIGHTEST_CRASH_MPS: f32 = 1.0;
/// What is only driving, and how far all of it together can get.
const ONLY_DRIVING: [Offence; 3] = [Offence::Speeding, Offence::Reckless, Offence::RedLight];
const OVERLOOKED: f32 = 0.6;
/// Good behaviour takes this much away each second.
const FORGET_PER_S: f32 = 0.14;
/// Full attention up to here, m, fading to little at the second distance.
const CLOSE_M: f32 = 25.0;
const FAR_M: f32 = 95.0;
const FAR_SHARE: f32 = 0.35;
/// In the ticket, whatever made at least this much of the suspicion.
const WORTH_WRITING: f32 = 0.25;

/// What the player is doing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Doings {
    pub speed_mps: f32,
    /// What traffic does on this street, m/s; 0 when off the streets.
    pub limit_mps: f32,
    pub wrong_way: bool,
    /// How fast the rear tyres rub sideways or spin, m/s.
    pub slide_mps: f32,
    /// Since the last look: speed that crashes took, m/s, whether a red light
    /// was left behind and whether the police was hit.
    pub crashed_mps: f32,
    pub ran_light: bool,
    pub rammed: bool,
}

/// The eyes of the police on the player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Watch {
    by: [f32; Offence::ALL.len()],
}

impl Watch {
    /// From 0, minding their own business, to 1, reaching for the siren.
    pub fn suspicion(&self) -> f32 {
        self.by.iter().sum::<f32>().min(1.0)
    }

    /// What weighs the most so far.
    pub fn reason(&self) -> Option<Offence> {
        Offence::ALL
            .into_iter()
            .filter(|o| self.by[o.index()] > 0.0)
            .max_by(|a, b| self.by[a.index()].total_cmp(&self.by[b.index()]))
    }

    /// One look of `dt_s`, from `away_m`, or `None` when nobody can see.
    pub fn look(&mut self, doings: &Doings, away_m: Option<f32>, dt_s: f32) {
        let mut minding = false;
        if doings.rammed {
            // This one they feel, wherever they were looking.
            self.by[Offence::Ramming.index()] += 1.0;
            minding = true;
        }
        if let Some(away) = away_m {
            let far = ((away - CLOSE_M) / (FAR_M - CLOSE_M)).clamp(0.0, 1.0);
            let attention = 1.0 + (FAR_SHARE - 1.0) * far;
            for (offence, amount) in seen(doings, dt_s) {
                self.by[offence.index()] += amount * attention;
                minding = true;
            }
        }
        if !minding {
            let total: f32 = self.by.iter().sum();
            let left = (total - FORGET_PER_S * dt_s).max(0.0);
            let share = if total > 0.0 { left / total } else { 0.0 };
            for part in &mut self.by {
                *part *= share;
            }
        }
    }

    /// Nobody starts a chase only because somebody drives fast. During one it all
    /// goes on the ticket.
    pub fn overlook(&mut self) {
        let driving: f32 = ONLY_DRIVING.iter().map(|o| self.by[o.index()]).sum();
        if driving > OVERLOOKED {
            for offence in ONLY_DRIVING {
                self.by[offence.index()] *= OVERLOOKED / driving;
            }
        }
    }

    /// Writes down whatever is proven by now and starts over on it. Says whether
    /// the ticket grew.
    pub fn take_proven(&mut self, tally: &mut Tally) -> bool {
        let mut any = false;
        for offence in Offence::ALL {
            let part = &mut self.by[offence.index()];
            if *part >= 1.0 {
                *part = 0.0;
                any |= tally.add(offence);
            }
        }
        any
    }

    /// Everything that made them turn the siren on, wiping the slate.
    pub fn take_all(&mut self, tally: &mut Tally) {
        let worst = self.reason();
        for offence in Offence::ALL {
            if self.by[offence.index()] >= WORTH_WRITING || worst == Some(offence) {
                tally.add(offence);
            }
        }
        self.forget();
    }

    pub fn forget(&mut self) {
        *self = Self::default();
    }
}

fn seen(doings: &Doings, dt_s: f32) -> impl Iterator<Item = (Offence, f32)> {
    let mut list = [None; 5];
    if doings.limit_mps > 0.0 {
        let over = doings.speed_mps / doings.limit_mps - TOLERATED;
        let rate = (over * SPEEDING_PER_S).min(SPEEDING_MOST);
        list[0] = (rate > 0.0).then_some((Offence::Speeding, rate * dt_s));
    }
    if doings.wrong_way && doings.speed_mps > WRONG_WAY_MPS {
        list[1] = Some((Offence::WrongWay, WRONG_WAY_PER_S * dt_s));
    }
    if doings.slide_mps > SLIDE_MPS {
        list[2] = Some((Offence::Reckless, RECKLESS_PER_S * dt_s));
    }
    if doings.ran_light {
        list[3] = Some((Offence::RedLight, RED_LIGHT));
    }
    if doings.crashed_mps > LIGHTEST_CRASH_MPS {
        let amount = CRASH + CRASH_PER_MPS * doings.crashed_mps;
        list[4] = Some((Offence::Crash, amount));
    }
    list.into_iter().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.05;

    fn driving(kmh: f32) -> Doings {
        Doings {
            speed_mps: kmh / 3.6,
            limit_mps: 56.0 / 3.6,
            ..Doings::default()
        }
    }

    /// Seconds until they are convinced, up to ten.
    fn patience(doings: &Doings, away: f32) -> f32 {
        let mut watch = Watch::default();
        for tick in 0..200 {
            if watch.suspicion() >= 1.0 {
                return tick as f32 * DT;
            }
            watch.look(doings, Some(away), DT);
            watch.overlook();
        }
        f32::INFINITY
    }

    #[test]
    fn only_driving_fast_is_nobodys_business() {
        let mut watch = Watch::default();
        watch.look(&driving(95.0), Some(10.0), DT);
        assert_eq!(watch.suspicion(), 0.0);
        let wild = Doings {
            slide_mps: 8.0,
            ran_light: true,
            ..driving(180.0)
        };
        assert_eq!(patience(&wild, 10.0), f32::INFINITY);
    }

    #[test]
    fn fast_and_against_the_traffic_is_too_much() {
        let against = |kmh: f32| Doings {
            wrong_way: true,
            ..driving(kmh)
        };
        let (slow, fast) = (
            patience(&against(50.0), 10.0),
            patience(&against(130.0), 10.0),
        );
        assert!((3.5..6.0).contains(&slow), "{slow}");
        assert!((1.0..3.0).contains(&fast), "{fast}");
        assert!(patience(&against(130.0), 90.0) > fast * 2.0);
    }

    #[test]
    fn slowing_down_in_time_makes_them_forget() {
        let mut watch = Watch::default();
        for _ in 0..30 {
            watch.look(&driving(130.0), Some(10.0), DT);
        }
        let worried = watch.suspicion();
        assert!((0.3..1.0).contains(&worried), "{worried}");
        assert_eq!(watch.reason(), Some(Offence::Speeding));
        for _ in 0..200 {
            watch.look(&driving(50.0), Some(10.0), DT);
        }
        assert_eq!(watch.suspicion(), 0.0);
        assert_eq!(watch.reason(), None);
    }

    #[test]
    fn nobody_saw_nothing_happened() {
        let mut watch = Watch::default();
        let awful = Doings {
            ran_light: true,
            crashed_mps: 9.0,
            slide_mps: 8.0,
            ..driving(180.0)
        };
        watch.look(&awful, None, DT);
        assert_eq!(watch.suspicion(), 0.0);
        let rammed = Doings {
            rammed: true,
            ..driving(20.0)
        };
        watch.look(&rammed, None, DT);
        assert_eq!(watch.suspicion(), 1.0);
    }

    #[test]
    fn a_light_and_a_crash_together_are_enough() {
        let mut watch = Watch::default();
        let light = Doings {
            ran_light: true,
            ..driving(40.0)
        };
        // A scratch after it is still nothing, a real crash is not.
        watch.look(&light, Some(15.0), DT);
        assert!(watch.suspicion() < 1.0);
        let crash = Doings {
            crashed_mps: 8.0,
            ..driving(40.0)
        };
        let scratch = Doings {
            crashed_mps: 1.5,
            ..crash
        };
        watch.look(&scratch, Some(15.0), DT);
        assert!(watch.suspicion() < 1.0);
        watch.look(&crash, Some(15.0), DT);
        assert_eq!(watch.suspicion(), 1.0);
        let mut tally = Tally::default();
        watch.take_all(&mut tally);
        assert_eq!(
            (tally.count(Offence::RedLight), tally.count(Offence::Crash)),
            (1, 1)
        );
        assert_eq!(watch.suspicion(), 0.0);
    }
}
