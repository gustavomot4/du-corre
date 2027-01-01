//! Who races in the street. A racer drives among the others with the engine of
//! a real car behind the pedal: full throttle out of every light, a red one now
//! and then when nobody comes, and the limiter for company while it waits. The
//! numbers come from the garage of that racer (`dc_tuning::Figures`).

use crate::chance::Chance;

/// What a racer's car does.
#[derive(Debug, Clone, PartialEq)]
pub struct Racer {
    /// Index in `KINDS`.
    pub kind: usize,
    /// The most the tyres hold off the line, m/s².
    pub launch_mps2: f32,
    /// Power at the wheels over mass, W/kg.
    pub power_wkg: f32,
    pub top_mps: f32,
    /// Speed at the limiter in each gear, m/s.
    pub gears_mps: Vec<f32>,
    pub idle_rpm: f32,
    pub redline_rpm: f32,
}

const HUNDRED_MPS: f32 = 100.0 / 3.6;

impl Racer {
    /// `power_wkg` and `launch_mps2` that get from 0 to 100 km/h in `sprint_s`,
    /// with the engine giving `power_wkg` at best.
    pub fn sprint(power_wkg: f32, sprint_s: f32) -> [f32; 2] {
        // Constant pull up to v = P / a, constant power from there on:
        // t = v₁₀₀² / 2P + P / 2a².
        let least = HUNDRED_MPS * HUNDRED_MPS / (2.0 * sprint_s.max(1.0));
        let power = power_wkg.max(least * 1.08);
        let left = sprint_s - HUNDRED_MPS * HUNDRED_MPS / (2.0 * power);
        [power, (power / (2.0 * left.max(0.05))).sqrt()]
    }

    /// Flat out at `speed`, m/s².
    pub fn pull(&self, speed: f32) -> f32 {
        let air = 1.0 - (speed / self.top_mps.max(1.0)).powi(3);
        self.launch_mps2.min(self.power_wkg / speed.max(1.0)) * air.max(0.0)
    }
}

/// How somebody racing looks from outside, besides where the car is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RacerView {
    /// Which of the racers.
    pub who: usize,
    pub rpm: f32,
    /// 0 is neutral.
    pub gear: i32,
    pub shifting: bool,
    pub throttle: f32,
    /// Bangs in the exhaust so far.
    pub pops: u32,
    /// Somebody called it to race: it stops and waits.
    pub called: bool,
    /// Called, and stands where it will stay.
    pub waits: bool,
}

/// Rises to the limiter and falls back in neutral in about so long, s.
const RISE_S: f32 = 0.34;
const FALL_S: f32 = 0.75;
/// The limiter cuts for so long, s, and it drops by so much of the red line.
const CUT_S: f32 = 0.055;
const SHIFT_S: f32 = 0.14;
/// Clutch slipping off the line keeps the engine at least here.
const SLIP: f32 = 0.62;
/// Of the bangs the limiter could give, the ones it gives.
const POPS: f32 = 0.35;
/// Between two shows at a light, s; how many stabs of throttle; and how long it
/// may sit on the limiter, s.
const SHOW_S: [f32; 2] = [0.5, 2.6];
const STABS: [f32; 2] = [1.0, 4.0];
const SITS_S: [f32; 2] = [0.7, 1.9];
/// Changes gear at this part of the red line with the pedal down, and at this
/// one without a hurry; goes back a gear under the last.
const UP_HARD: f32 = 0.985;
const UP_CALM: f32 = 0.52;
const DOWN: f32 = 0.34;

/// The engine that is heard: what the pedal and the gearbox make of it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Revs {
    pub rpm: f32,
    pub gear: usize,
    pub throttle: f32,
    pub pops: u32,
    pub shift_s: f32,
    cut_s: f32,
    /// The show at the light: what comes next, s, and what is left of the stab
    /// or of the time on the limiter, s.
    next_s: f32,
    stab_s: f32,
    stabs: u32,
}

impl Revs {
    pub fn new(racer: &Racer) -> Self {
        Self {
            rpm: racer.idle_rpm,
            gear: 1,
            throttle: 0.0,
            pops: 0,
            shift_s: 0.0,
            cut_s: 0.0,
            next_s: 0.4,
            stab_s: 0.0,
            stabs: 0,
        }
    }

    /// `pedal` is how much of what the car can do it asks for, 0..=1. `shows` is
    /// for who stands and wants to be heard.
    pub fn update(
        &mut self,
        dt: f32,
        racer: &Racer,
        speed: f32,
        pedal: f32,
        shows: bool,
        chance: &mut Chance,
    ) {
        self.shift_s = (self.shift_s - dt).max(0.0);
        self.cut_s = (self.cut_s - dt).max(0.0);
        if speed < 0.4 && pedal < 0.05 {
            self.gear = 1;
            self.throttle = if shows { self.show(dt, chance) } else { 0.0 };
            let red = racer.redline_rpm;
            let up = self.throttle > 0.0 && self.cut_s <= 0.0;
            let rate = if up {
                (red - racer.idle_rpm) / RISE_S * self.throttle
            } else {
                -(red - racer.idle_rpm) / FALL_S
            };
            self.rpm = (self.rpm + rate * dt).max(racer.idle_rpm);
            self.limit(red, chance);
            return;
        }
        self.throttle = if self.shift_s > 0.0 { 0.0 } else { pedal };
        let gears = racer.gears_mps.len().max(1);
        let at = |gear: usize| {
            let most = racer
                .gears_mps
                .get(gear - 1)
                .copied()
                .unwrap_or(HUNDRED_MPS);
            speed / most.max(1.0) * racer.redline_rpm
        };
        let red = racer.redline_rpm;
        if self.shift_s <= 0.0 {
            let up = UP_CALM + (UP_HARD - UP_CALM) * pedal;
            if at(self.gear) > red * up && self.gear < gears {
                self.gear += 1;
                self.shift_s = SHIFT_S;
                if pedal > 0.8 && chance.share() < 0.6 {
                    self.pops = self.pops.wrapping_add(1);
                }
            } else if self.gear > 1 && at(self.gear) < red * (DOWN + 0.3 * pedal) {
                let lower = at(self.gear - 1);
                if lower < red * up * 0.92 {
                    self.gear -= 1;
                    self.shift_s = SHIFT_S * 0.7;
                }
            }
        }
        let slips = if self.gear == 1 { SLIP * pedal } else { 0.0 };
        let wanted = at(self.gear).max(red * slips).max(racer.idle_rpm);
        self.rpm += (wanted - self.rpm) * (dt * 14.0).min(1.0);
        self.limit(red, chance);
    }

    fn limit(&mut self, red: f32, chance: &mut Chance) {
        if self.rpm >= red {
            self.rpm = red;
            if self.cut_s <= 0.0 {
                self.cut_s = CUT_S;
                if chance.share() < POPS {
                    self.pops = self.pops.wrapping_add(1);
                }
            }
        }
    }

    /// Stabs at the throttle a few times, sits on the limiter, and rests.
    fn show(&mut self, dt: f32, chance: &mut Chance) -> f32 {
        if self.stab_s > 0.0 {
            self.stab_s -= dt;
            return 1.0;
        }
        self.next_s -= dt;
        if self.next_s > 0.0 {
            return 0.0;
        }
        if self.stabs == 0 {
            self.stabs = chance.between(STABS[0], STABS[1]) as u32;
            self.next_s = chance.between(SHOW_S[0], SHOW_S[1]);
            self.stab_s = if chance.share() < 0.45 {
                chance.between(SITS_S[0], SITS_S[1])
            } else {
                0.0
            };
        } else {
            self.stabs -= 1;
            self.stab_s = chance.between(0.16, 0.34);
            self.next_s = chance.between(0.16, 0.3);
        }
        1.0
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn quick(kind: usize) -> Racer {
        let [power_wkg, launch_mps2] = Racer::sprint(95.0, 7.0);
        Racer {
            kind,
            launch_mps2,
            power_wkg,
            top_mps: 56.0,
            gears_mps: vec![14.0, 24.0, 35.0, 46.0, 58.0],
            idle_rpm: 900.0,
            redline_rpm: 7000.0,
        }
    }

    #[test]
    fn it_takes_as_long_to_a_hundred_as_the_garage_says() {
        for (power, sprint) in [(60.0, 12.0), (95.0, 7.0), (180.0, 4.4), (40.0, 9.0)] {
            let [power_wkg, launch_mps2] = Racer::sprint(power, sprint);
            let racer = Racer {
                power_wkg,
                launch_mps2,
                top_mps: 1e6,
                ..quick(0)
            };
            let (mut v, mut t) = (0.0, 0.0);
            while v < HUNDRED_MPS {
                v += racer.pull(v) * 0.01;
                t += 0.01;
            }
            assert!((t - sprint).abs() < 0.15, "{t} for {sprint}");
        }
    }

    #[test]
    fn waiting_it_goes_up_to_the_limiter_and_cuts() {
        let racer = quick(0);
        let (mut revs, mut chance) = (Revs::new(&racer), Chance::new(5));
        let (mut top, mut cuts, mut rests) = (0.0f32, 0, 0);
        for _ in 0..60 * 20 {
            revs.update(1.0 / 60.0, &racer, 0.0, 0.0, true, &mut chance);
            top = top.max(revs.rpm);
            cuts += usize::from(revs.rpm >= racer.redline_rpm);
            rests += usize::from(revs.rpm < 1500.0);
        }
        assert!(
            top == racer.redline_rpm && cuts > 20 && rests > 60,
            "{cuts} {rests}"
        );
        assert!(revs.pops > 3, "{}", revs.pops);
        for _ in 0..240 {
            revs.update(1.0 / 60.0, &racer, 0.0, 0.0, false, &mut chance);
        }
        assert_eq!(revs.rpm, racer.idle_rpm);
    }

    #[test]
    fn flat_out_it_goes_through_the_gears() {
        let racer = quick(0);
        let (mut revs, mut chance) = (Revs::new(&racer), Chance::new(5));
        let mut v = 0.0;
        let mut gears = vec![1];
        for _ in 0..60 * 25 {
            v += racer.pull(v) / 60.0;
            revs.update(1.0 / 60.0, &racer, v, 1.0, false, &mut chance);
            if gears.last() != Some(&revs.gear) {
                gears.push(revs.gear);
            }
            assert!((racer.idle_rpm..=racer.redline_rpm).contains(&revs.rpm));
        }
        assert_eq!(gears, [1, 2, 3, 4, 5]);
    }
}
