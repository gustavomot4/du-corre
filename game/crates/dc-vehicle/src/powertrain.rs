//! Engine, clutch and gearbox.
//!
//! The engine is not a separate spinning mass: with the clutch closed its
//! speed is the driven wheels' speed times the gear ratio. At pull-away an
//! automatic clutch slips and holds the engine at a launch speed, which is how
//! a driver feathers the clutch, and opens below idle so the engine never
//! stalls. This keeps the drivetrain stable at the physics rate while still
//! giving real torque, gears and engine braking.

use crate::boost::Push;
use crate::spec::{EngineSpec, GearboxSpec};

const RAD_S_TO_RPM: f32 = 60.0 / core::f32::consts::TAU;

/// Throttle below this counts as "off".
const THROTTLE_OFF: f32 = 0.02;

/// Minimum time between two automatic shifts, s.
const AUTO_SHIFT_COOLDOWN_S: f32 = 0.35;

/// Below this speed the car counts as stopped for the automatic reverse, m/s.
const STOPPED_MPS: f32 = 0.6;

/// How long the car must sit stopped with the brake held before the
/// automatic engages reverse, s. Without it, stopping at a light with the
/// brake (all-or-nothing on a keyboard) would start reversing at once.
const REVERSE_HOLD_S: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShiftMode {
    #[default]
    Automatic,
    Manual,
}

/// What the driver asks for in one physics step. Values outside their range
/// are clamped; NaN counts as zero.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Controls {
    /// 0..1
    pub throttle: f32,
    /// 0..1
    pub brake: f32,
    /// -1..1, positive turns left.
    pub steer: f32,
    /// 0..1
    pub handbrake: f32,
    /// Pressed this step (manual mode, or forces a shift in automatic).
    pub shift_up: bool,
    pub shift_down: bool,
    /// Pressed this step: switches automatic and manual.
    pub toggle_shift_mode: bool,
    /// Held: opens the bottle, in a car that has one.
    pub nitro: bool,
}

impl Controls {
    pub fn sanitized(self) -> Self {
        let unit = |v: f32| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        Self {
            throttle: unit(self.throttle),
            brake: unit(self.brake),
            steer: if self.steer.is_finite() {
                self.steer.clamp(-1.0, 1.0)
            } else {
                0.0
            },
            handbrake: unit(self.handbrake),
            ..self
        }
    }
}

/// Gearbox state. Gear -1 is reverse, 0 neutral, 1.. forward gears.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gearbox {
    pub gear: i32,
    pub mode: ShiftMode,
    shift_timer: f32,
    cooldown: f32,
    reverse_hold: f32,
    /// Automatic only: the car came to rest with nobody on the pedals, and
    /// stays there until somebody is. No slope takes it away.
    pub parked: bool,
}

impl Default for Gearbox {
    fn default() -> Self {
        Self {
            gear: 1,
            mode: ShiftMode::Automatic,
            shift_timer: 0.0,
            cooldown: 0.0,
            reverse_hold: 0.0,
            parked: false,
        }
    }
}

/// Throttle and brake after the gearbox decides what the pedals mean (in
/// automatic reverse, the brake pedal drives backwards).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pedals {
    pub throttle: f32,
    pub brake: f32,
}

impl Gearbox {
    /// First gear, ready to pull away, in the given mode.
    pub fn with_mode(mode: ShiftMode) -> Self {
        Self {
            mode,
            ..Self::default()
        }
    }

    /// Straight into the gear for driven wheels turning at `omega`, rad/s:
    /// the lowest one that keeps the engine under the cruising up-shift.
    pub fn pick_gear(&mut self, spec: &GearboxSpec, omega: f32) {
        let limit = 0.5 * (spec.auto_up_rpm[0] + spec.auto_up_rpm[1]);
        let top = spec.ratios.len() as i32;
        self.gear = 1;
        while self.gear < top && self.wheel_rpm(spec, omega.abs()) > limit {
            self.gear += 1;
        }
    }

    /// Gear ratio including the final drive, signed: negative in reverse,
    /// zero in neutral or while a shift is in progress.
    pub fn total_ratio(&self, spec: &GearboxSpec) -> f32 {
        if self.shift_timer > 0.0 {
            return 0.0;
        }
        self.engaged_ratio(spec)
    }

    /// Like `total_ratio`, but ignoring a shift in progress.
    fn engaged_ratio(&self, spec: &GearboxSpec) -> f32 {
        match self.gear {
            g if g < 0 => -spec.reverse * spec.final_drive,
            0 => 0.0,
            g => {
                let index = (g as usize - 1).min(spec.ratios.len() - 1);
                spec.ratios[index] * spec.final_drive
            }
        }
    }

    pub fn is_shifting(&self) -> bool {
        self.shift_timer > 0.0
    }

    fn shift_to(&mut self, gear: i32, spec: &GearboxSpec) {
        let top = spec.ratios.len() as i32;
        let gear = gear.clamp(-1, top);
        if gear != self.gear {
            self.gear = gear;
            self.shift_timer = spec.shift_time_s;
            self.cooldown = AUTO_SHIFT_COOLDOWN_S;
        }
    }

    /// Decides gear changes for this step and maps the pedals.
    ///
    /// `forward_speed` is the car's speed along its forward axis (m/s,
    /// negative when rolling backwards); `wheel_rpm` is the engine speed that
    /// road speed imposes in the current gear.
    pub fn update(
        &mut self,
        spec: &GearboxSpec,
        controls: &Controls,
        forward_speed: f32,
        wheel_rpm: f32,
        redline_rpm: f32,
        dt_s: f32,
    ) -> Pedals {
        self.shift_timer = (self.shift_timer - dt_s).max(0.0);
        self.cooldown = (self.cooldown - dt_s).max(0.0);

        if controls.toggle_shift_mode {
            self.mode = match self.mode {
                ShiftMode::Automatic => ShiftMode::Manual,
                ShiftMode::Manual => ShiftMode::Automatic,
            };
        }
        let stopped = forward_speed.abs() < STOPPED_MPS;
        if controls.shift_up {
            let next = if self.gear < 0 { 0 } else { self.gear + 1 };
            self.shift_to(next, spec);
        } else if controls.shift_down
            && self.downshift_allowed(spec, wheel_rpm, redline_rpm, stopped)
        {
            self.shift_to(self.gear - 1, spec);
        }

        match self.mode {
            ShiftMode::Manual => {
                self.parked = false;
                Pedals {
                    throttle: controls.throttle,
                    brake: controls.brake,
                }
            }
            ShiftMode::Automatic => {
                let wants_forward = controls.throttle > THROTTLE_OFF;
                let wants_back = controls.brake > THROTTLE_OFF && !wants_forward;
                self.reverse_hold = if wants_back && stopped {
                    self.reverse_hold + dt_s
                } else {
                    0.0
                };
                self.parked = !wants_forward && !wants_back && (stopped || self.parked);
                let hold_done = self.reverse_hold >= REVERSE_HOLD_S;
                if self.gear < 0 {
                    if wants_forward && forward_speed > -STOPPED_MPS {
                        self.shift_to(1, spec);
                    }
                } else if hold_done || (self.gear == 0 && wants_back) {
                    self.shift_to(-1, spec);
                } else if self.gear == 0 && wants_forward {
                    self.shift_to(1, spec);
                } else if self.gear > 0 && self.cooldown <= 0.0 && !self.is_shifting() {
                    // Holding the brake alongside the throttle must not ask
                    // for an aggressive kickdown mid-braking.
                    let net_throttle = (controls.throttle * (1.0 - controls.brake)).max(0.0);
                    self.auto_shift(spec, net_throttle, wheel_rpm);
                }
                if self.gear < 0 {
                    // Reverse: the brake pedal drives, the throttle brakes.
                    Pedals {
                        throttle: controls.brake,
                        brake: controls.throttle,
                    }
                } else {
                    Pedals {
                        throttle: controls.throttle,
                        brake: controls.brake,
                    }
                }
            }
        }
    }

    /// A manual downshift is refused when the lower gear would overrev the
    /// engine, or when it would select reverse while the car still rolls.
    fn downshift_allowed(
        &self,
        spec: &GearboxSpec,
        wheel_rpm: f32,
        redline_rpm: f32,
        stopped: bool,
    ) -> bool {
        match self.gear {
            g if g >= 2 => {
                let lower = spec.ratios[(g - 2) as usize];
                let current = spec.ratios[(g - 1) as usize];
                wheel_rpm * lower / current < redline_rpm
            }
            0 => stopped,
            _ => true,
        }
    }

    fn auto_shift(&mut self, spec: &GearboxSpec, throttle: f32, wheel_rpm: f32) {
        let lerp = |pair: [f32; 2]| pair[0] + (pair[1] - pair[0]) * throttle;
        let up = lerp(spec.auto_up_rpm);
        let down = lerp(spec.auto_down_rpm);
        let top = spec.ratios.len() as i32;
        if wheel_rpm > up && self.gear < top {
            self.shift_to(self.gear + 1, spec);
        } else if wheel_rpm < down && self.gear > 1 {
            // Only drop a gear if the lower one will not overrev.
            let lower_ratio = spec.ratios[(self.gear - 2) as usize];
            let current_ratio = spec.ratios[(self.gear - 1) as usize];
            if wheel_rpm * lower_ratio / current_ratio < up {
                self.shift_to(self.gear - 1, spec);
            }
        }
    }

    /// Engine speed the driven wheels impose in the engaged gear, rpm.
    pub fn wheel_rpm(&self, spec: &GearboxSpec, wheel_rad_s: f32) -> f32 {
        wheel_rad_s * self.engaged_ratio(spec) * RAD_S_TO_RPM
    }
}

/// Torque at full throttle for an engine speed, by linear interpolation of
/// the curve. Zero at and above the redline (rev limiter).
pub fn full_throttle_torque(spec: &EngineSpec, rpm: f32) -> f32 {
    if rpm >= spec.redline_rpm {
        return 0.0;
    }
    let curve = &spec.torque_curve;
    let first = curve[0];
    let last = curve[curve.len() - 1];
    if rpm <= first[0] {
        return first[1];
    }
    if rpm >= last[0] {
        return last[1];
    }
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if rpm <= b[0] {
            let t = (rpm - a[0]) / (b[0] - a[0]);
            return a[1] + (b[1] - a[1]) * t;
        }
    }
    last[1]
}

/// Result of the engine for one substep.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineOutput {
    pub rpm: f32,
    /// Torque at the driven axle (after gears and losses), N·m, signed like
    /// the wheel spin.
    pub axle_torque: f32,
}

/// Engine and automatic clutch for one substep.
///
/// `ratio` is [`Gearbox::total_ratio`]; `wheel_rad_s` the mean spin of the
/// driven wheels and `push` what a turbo or nitrous adds.
pub fn engine(
    spec: &EngineSpec,
    throttle: f32,
    push: Push,
    ratio: f32,
    wheel_rad_s: f32,
) -> EngineOutput {
    let pushed = |rpm: f32| match full_throttle_torque(spec, rpm) {
        // The limiter cuts everything that burns.
        0.0 => 0.0,
        own => own * push.gain + push.extra_nm,
    };
    let free_rpm = spec.idle_rpm + throttle * (spec.redline_rpm - spec.idle_rpm) * 0.9;
    if ratio == 0.0 {
        return EngineOutput {
            rpm: free_rpm,
            axle_torque: 0.0,
        };
    }
    let coupled_rpm = wheel_rad_s * ratio * RAD_S_TO_RPM;
    let launch_rpm = spec.idle_rpm + throttle * (spec.launch_rpm - spec.idle_rpm);
    let (rpm, engine_torque) = if throttle > THROTTLE_OFF && coupled_rpm < launch_rpm {
        // Clutch slipping: the engine sits at the launch speed and the clutch
        // passes its torque on.
        (launch_rpm, throttle * pushed(launch_rpm))
    } else if coupled_rpm < spec.idle_rpm {
        // Clutch open below idle: no creep, no stall.
        (spec.idle_rpm, 0.0)
    } else {
        let drive = throttle * pushed(coupled_rpm);
        // Past the redline the limiter cuts fuel, so the engine brakes fully.
        let lift = if coupled_rpm >= spec.redline_rpm {
            1.0
        } else {
            1.0 - throttle
        };
        let braking =
            lift * (spec.engine_brake_nm + spec.engine_brake_nm_per_krpm * coupled_rpm / 1000.0);
        (coupled_rpm, drive - braking)
    };
    EngineOutput {
        rpm,
        axle_torque: engine_torque * ratio * spec.driveline_efficiency,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine_spec() -> EngineSpec {
        EngineSpec {
            idle_rpm: 850.0,
            redline_rpm: 6300.0,
            launch_rpm: 2800.0,
            torque_curve: vec![[1000.0, 95.0], [4000.0, 132.0], [6300.0, 100.0]],
            engine_brake_nm: 12.0,
            engine_brake_nm_per_krpm: 5.0,
            driveline_efficiency: 0.9,
            backfire: 0.0,
        }
    }

    fn gearbox_spec() -> GearboxSpec {
        GearboxSpec {
            ratios: vec![3.45, 1.94, 1.29, 0.97, 0.80],
            reverse: 3.33,
            final_drive: 4.07,
            shift_time_s: 0.2,
            auto_up_rpm: [2700.0, 6000.0],
            auto_down_rpm: [1200.0, 3100.0],
        }
    }

    #[test]
    fn torque_curve_interpolates_and_cuts_at_redline() {
        let spec = engine_spec();
        assert_eq!(full_throttle_torque(&spec, 500.0), 95.0);
        assert!((full_throttle_torque(&spec, 2500.0) - 113.5).abs() < 1e-3);
        assert_eq!(full_throttle_torque(&spec, 6300.0), 0.0);
    }

    #[test]
    fn launch_slips_the_clutch_and_drives_forward() {
        let spec = engine_spec();
        let out = engine(&spec, 1.0, Push::NONE, 3.45 * 4.07, 0.0);
        assert_eq!(out.rpm, 2800.0);
        assert!(out.axle_torque > 1000.0, "{out:?}");
    }

    #[test]
    fn lifting_off_brakes_with_the_engine() {
        let out = engine(&engine_spec(), 0.0, Push::NONE, 3.45 * 4.07, 30.0);
        assert!(out.axle_torque < 0.0, "{out:?}");
    }

    #[test]
    fn reverse_drives_backwards() {
        let out = engine(&engine_spec(), 1.0, Push::NONE, -3.33 * 4.07, 0.0);
        assert!(out.axle_torque < 0.0, "{out:?}");
    }

    #[test]
    fn automatic_upshifts_at_high_rpm_and_reverses_when_stopped() {
        let spec = gearbox_spec();
        let mut gearbox = Gearbox::default();
        let full = Controls {
            throttle: 1.0,
            ..Controls::default()
        };
        gearbox.update(&spec, &full, 10.0, 6100.0, 6300.0, 1.0 / 120.0);
        assert_eq!(gearbox.gear, 2);
        assert!(gearbox.is_shifting());

        let mut gearbox = Gearbox::default();
        let brake = Controls {
            brake: 1.0,
            ..Controls::default()
        };
        let first = gearbox.update(&spec, &brake, 0.0, 0.0, 6300.0, 0.2);
        assert_eq!(gearbox.gear, 1, "a short stop must not reverse yet");
        assert_eq!(first.brake, 1.0);
        let pedals = gearbox.update(&spec, &brake, 0.0, 0.0, 6300.0, 0.25);
        assert_eq!(gearbox.gear, -1);
        assert_eq!(pedals.throttle, 1.0);
        assert_eq!(pedals.brake, 0.0);
    }

    #[test]
    fn braking_while_moving_does_not_engage_reverse() {
        let spec = gearbox_spec();
        let mut gearbox = Gearbox::default();
        let brake = Controls {
            brake: 1.0,
            ..Controls::default()
        };
        let pedals = gearbox.update(&spec, &brake, 15.0, 2000.0, 6300.0, 1.0 / 120.0);
        assert_eq!(gearbox.gear, 1);
        assert_eq!(pedals.brake, 1.0);
    }

    #[test]
    fn manual_downshift_that_would_overrev_is_refused() {
        let spec = gearbox_spec();
        let mut gearbox = Gearbox::with_mode(ShiftMode::Manual);
        gearbox.gear = 3;
        let down = Controls {
            shift_down: true,
            ..Controls::default()
        };
        // 5000 rpm in third would be 7500 in second.
        gearbox.update(&spec, &down, 25.0, 5000.0, 6300.0, 0.01);
        assert_eq!(gearbox.gear, 3);
        gearbox.update(&spec, &down, 25.0, 3000.0, 6300.0, 0.01);
        assert_eq!(gearbox.gear, 2);
    }

    #[test]
    fn engine_brakes_above_redline_even_on_throttle() {
        let spec = engine_spec();
        // 1st gear at about 100 km/h: far past the redline.
        let out = engine(&spec, 1.0, Push::NONE, 3.45 * 4.07, 96.0);
        assert!(out.rpm > spec.redline_rpm);
        assert!(out.axle_torque < 0.0, "{out:?}");
    }

    #[test]
    fn manual_mode_walks_through_reverse_and_neutral() {
        let spec = gearbox_spec();
        let mut gearbox = Gearbox::default();
        let toggle = Controls {
            toggle_shift_mode: true,
            ..Controls::default()
        };
        gearbox.update(&spec, &toggle, 0.0, 0.0, 6300.0, 0.01);
        assert_eq!(gearbox.mode, ShiftMode::Manual);
        let down = Controls {
            shift_down: true,
            ..Controls::default()
        };
        gearbox.update(&spec, &down, 0.0, 0.0, 6300.0, 0.01);
        assert_eq!(gearbox.gear, 0);
        gearbox.update(&spec, &down, 0.0, 0.0, 6300.0, 0.01);
        assert_eq!(gearbox.gear, -1);
        gearbox.update(&spec, &down, 0.0, 0.0, 6300.0, 0.01);
        assert_eq!(gearbox.gear, -1, "reverse is the bottom");
    }
}
