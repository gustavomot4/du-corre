//! What pushes an engine past its own breath: a turbo, which takes time to
//! wake up, and nitrous oxide, which runs out.

use serde::Deserialize;

/// Without a foot on the throttle this share of the pressure is let go in the
/// time the turbo takes to build it.
const DUMP_RATE: f32 = 6.0;
/// Throttle from which the engine breathes enough to spin a turbo or to burn
/// nitrous.
const WORKING_THROTTLE: f32 = 0.35;
/// Pressure let go at once that is worth a hiss, as a share of the full one.
const HISS_FROM: f32 = 0.45;
/// The gas reaches the cylinders and leaves them in about this long, s.
const NITRO_RAMP_S: f32 = 0.12;
/// The bottle opens again only with this much in it, so that holding the
/// button on an empty one does not stutter.
const NITRO_REOPEN: f32 = 0.12;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurboSpec {
    /// Torque at full pressure over what the engine gives without it: 0.5 is
    /// half as much again.
    pub torque_gain: f32,
    /// Nothing happens below the first engine speed; full pressure is possible
    /// from the second one on, rpm.
    pub spool_rpm: [f32; 2],
    /// Time from no pressure to most of it, foot down, s.
    pub lag_s: f32,
    /// Full pressure, bar, for the gauge.
    pub peak_bar: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NitroSpec {
    /// Torque it adds at the engine, N·m.
    pub torque_nm: f32,
    /// How long a full bottle lasts, s.
    pub seconds: f32,
    /// How long an empty one takes to fill while the car is driven, s.
    pub refill_s: f32,
}

/// What both add to the engine in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Push {
    /// Multiplies the torque of the engine.
    pub gain: f32,
    /// Added on top with the foot down, N·m.
    pub extra_nm: f32,
}

impl Push {
    pub const NONE: Self = Self {
        gain: 1.0,
        extra_nm: 0.0,
    };
}

/// State of both, kept by the car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Booster {
    /// Pressure in the turbo, 0..=1 of its full one.
    pub pressure: f32,
    /// What is left in the bottle, 0..=1.
    pub bottle: f32,
    /// How hard the nitrous is flowing, 0..=1.
    pub flow: f32,
    /// Pressure just thrown away by lifting, 0..=1: the hiss of the valve.
    /// Zero in every other step.
    pub hiss: f32,
    spent: bool,
    lifted: bool,
}

impl Default for Booster {
    fn default() -> Self {
        Self {
            pressure: 0.0,
            bottle: 1.0,
            flow: 0.0,
            hiss: 0.0,
            spent: false,
            lifted: true,
        }
    }
}

impl Booster {
    /// At rest, with this much left in the bottle.
    pub fn with_bottle(bottle: f32) -> Self {
        Self {
            bottle,
            ..Self::default()
        }
    }

    /// `pulling` is false while the clutch is open or the car is in neutral.
    pub fn step(
        &mut self,
        (turbo, nitro): (Option<&TurboSpec>, Option<&NitroSpec>),
        (throttle, rpm, pulling): (f32, f32, bool),
        button: bool,
        dt_s: f32,
    ) -> Push {
        let mut push = Push::NONE;
        let foot = if pulling { throttle } else { 0.0 };
        self.hiss = 0.0;
        if let Some(turbo) = turbo {
            let [from, full] = turbo.spool_rpm;
            let breath = ((rpm - from) / (full - from)).clamp(0.0, 1.0);
            let wanted = breath * ((foot - WORKING_THROTTLE) / 0.5).clamp(0.0, 1.0);
            let lifted = foot < WORKING_THROTTLE;
            if lifted && !self.lifted && self.pressure > HISS_FROM {
                self.hiss = self.pressure;
            }
            self.lifted = lifted;
            let rate = if lifted { DUMP_RATE } else { 1.0 } / turbo.lag_s;
            self.pressure += (wanted - self.pressure) * (1.0 - (-dt_s * rate * 2.0).exp());
            push.gain += turbo.torque_gain * self.pressure;
        } else {
            self.pressure = 0.0;
        }
        if let Some(nitro) = nitro {
            self.spent = self.bottle <= 0.0 || (self.spent && self.bottle < NITRO_REOPEN);
            let open = button && !self.spent && foot > WORKING_THROTTLE;
            self.bottle = if open {
                self.bottle - dt_s / nitro.seconds
            } else {
                self.bottle + dt_s / nitro.refill_s
            }
            .clamp(0.0, 1.0);
            let wanted = if open { 1.0 } else { 0.0 };
            self.flow += (wanted - self.flow) * (1.0 - (-dt_s / NITRO_RAMP_S).exp());
            push.extra_nm = nitro.torque_nm * self.flow;
        } else {
            self.flow = 0.0;
        }
        push
    }
}

/// Fuel that burns in the exhaust pipe instead of in the engine: the pops of a
/// remapped engine when the driver lifts, and one more on each gear change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Backfire {
    left_s: f32,
    next_s: f32,
    foot: f32,
    shifting: bool,
    seed: u32,
}

/// The pipe goes on popping this long after the driver lifts, s.
const POPPING_S: f32 = 0.9;
/// Share of the redline below which the pipe is too cold to pop.
const POP_FROM_REVS: f32 = 0.5;

impl Default for Backfire {
    fn default() -> Self {
        Self {
            left_s: 0.0,
            next_s: 0.0,
            foot: 0.0,
            shifting: false,
            seed: 0x2F6E_2B1B,
        }
    }
}

impl Backfire {
    /// How hard the pipe pops in this step, 0 for silence. `eager` is how much
    /// the engine is mapped for it and `revs` a share of the redline.
    pub fn step(&mut self, eager: f32, throttle: f32, revs: f32, shifting: bool, dt_s: f32) -> f32 {
        let lifted = self.foot > 0.6 && throttle < 0.2;
        let changed = shifting && !self.shifting && throttle > 0.6;
        self.foot = if throttle > self.foot {
            throttle
        } else {
            // Remembers the foot for a moment: a pedal takes time to come up.
            self.foot + (throttle - self.foot) * (dt_s / 0.12).min(1.0)
        };
        self.shifting = shifting;
        if eager <= 0.0 {
            return 0.0;
        }
        if revs > POP_FROM_REVS && lifted {
            self.left_s = POPPING_S * (0.4 + 0.6 * eager);
            self.next_s = 0.05;
            self.foot = 0.0;
        } else if revs > 0.75 && changed {
            self.left_s = 0.03;
            self.next_s = 0.0;
        }
        if self.left_s <= 0.0 || throttle > 0.6 && !shifting {
            self.left_s = 0.0;
            return 0.0;
        }
        self.left_s -= dt_s;
        self.next_s -= dt_s;
        if self.next_s > 0.0 {
            return 0.0;
        }
        self.next_s = 0.05 + 0.16 * self.draw();
        eager * (0.45 + 0.55 * self.draw()) * ((revs - 0.35) / 0.5).clamp(0.2, 1.0)
    }

    // xorshift: the pops must not repeat, and nobody else needs to know them.
    fn draw(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;
    const TURBO: TurboSpec = TurboSpec {
        torque_gain: 0.6,
        spool_rpm: [2000.0, 3600.0],
        lag_s: 0.8,
        peak_bar: 0.9,
    };
    const NITRO: NitroSpec = NitroSpec {
        torque_nm: 50.0,
        seconds: 4.0,
        refill_s: 30.0,
    };

    fn hold(booster: &mut Booster, pedal: f32, rpm: f32, button: bool, seconds: f32) -> Push {
        let mut push = Push::NONE;
        for _ in 0..(seconds / DT) as u32 {
            push = booster.step((Some(&TURBO), Some(&NITRO)), (pedal, rpm, true), button, DT);
        }
        push
    }

    #[test]
    fn a_turbo_takes_time_and_revs() {
        let mut low = Booster::default();
        assert_eq!(hold(&mut low, 1.0, 1800.0, false, 3.0).gain, 1.0);
        let mut high = Booster::default();
        let early = hold(&mut high, 1.0, 5000.0, false, 0.1).gain;
        let late = hold(&mut high, 1.0, 5000.0, false, 2.0).gain;
        assert!(early < 1.2, "no lag: {early}");
        assert!(late > 1.55, "never arrives: {late}");
    }

    #[test]
    fn lifting_lets_the_pressure_go_with_one_hiss() {
        let mut booster = Booster::default();
        hold(&mut booster, 1.0, 5000.0, false, 2.0);
        let mut hisses = 0;
        for _ in 0..60 {
            booster.step((Some(&TURBO), None), (0.0, 5000.0, true), false, DT);
            hisses += u32::from(booster.hiss > 0.0);
        }
        assert_eq!(hisses, 1);
        assert!(booster.pressure < 0.1, "{}", booster.pressure);
    }

    #[test]
    fn the_bottle_runs_out_and_fills_again() {
        let mut booster = Booster::default();
        assert!(hold(&mut booster, 1.0, 4000.0, true, 1.0).extra_nm > 45.0);
        hold(&mut booster, 1.0, 4000.0, true, 5.0);
        assert!(booster.flow < 0.5, "an empty bottle still pushes");
        hold(&mut booster, 0.0, 1000.0, false, 31.0);
        assert!(booster.bottle > 0.99);
        // No throttle, no gas.
        assert!(hold(&mut booster, 0.0, 4000.0, true, 1.0).extra_nm < 1.0);
    }

    #[test]
    fn only_a_mapped_engine_pops_and_only_when_lifting() {
        let pops = |eager: f32| {
            let mut pipe = Backfire::default();
            let mut heard = [0, 0];
            for tick in 0..360 {
                let throttle = if tick < 240 { 1.0 } else { 0.0 };
                let pop = pipe.step(eager, throttle, 0.9, false, DT);
                heard[usize::from(tick >= 240)] += u32::from(pop > 0.0);
            }
            heard
        };
        assert_eq!(pops(0.0), [0, 0]);
        let [holding, lifting] = pops(1.0);
        assert_eq!(holding, 0);
        assert!((3..=16).contains(&lifting), "{lifting} pops");
    }
}
