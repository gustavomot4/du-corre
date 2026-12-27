//! Vehicle data, read from TOML (`game/data/cars/*.toml`).
//!
//! The spec holds what a designer tunes. Everything the simulation derives
//! from it (spring rates, wheel positions, static loads) is computed once in
//! [`VehicleSpec::validate`] so a bad file fails at load time, never mid-drive.

// `!(a > b)` is deliberate below: it also rejects NaN, which `a <= b` would let through.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dc_core::frame::{UP, Vec3};
use serde::Deserialize;

use crate::body::BodySpec;
use crate::boost::{NitroSpec, TurboSpec};

/// Standard gravity, m/s².
pub const GRAVITY: f32 = 9.81;

/// Wheel order used everywhere in the crate: front left, front right, rear
/// left, rear right.
pub const WHEEL_COUNT: usize = 4;

const MAX_LOWERING_M: f32 = 0.08;
/// Past this the tyre rides on its edge and the wheel comes out of the arch.
const MAX_CAMBER_DEG: f32 = 8.0;
/// Height of cargo in the boot, m; it sits over the rear axle.
const BOOT_HEIGHT_M: f32 = 0.65;
/// A wheel always moves a little on screen, m.
const MIN_CLEARANCE_M: f32 = 0.004;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleSpec {
    pub name: String,
    pub mass_kg: f32,
    pub center_of_mass: [f32; 3],
    pub inertia_kg_m2: [f32; 3],
    pub drag_area_m2: f32,
    pub rolling_resistance: f32,
    /// How much closer to the road the body sits than drawn, m. Negative
    /// raises it.
    #[serde(default)]
    pub lowering_m: f32,
    pub engine: EngineSpec,
    #[serde(default)]
    pub turbo: Option<TurboSpec>,
    #[serde(default)]
    pub nitro: Option<NitroSpec>,
    pub gearbox: GearboxSpec,
    pub steering: SteeringSpec,
    pub tire: TireSpec,
    #[serde(default)]
    pub assists: AssistsSpec,
    pub front: AxleSpec,
    pub rear: AxleSpec,
    /// Where lamps, glass, mirrors and plates are.
    pub body: BodySpec,
    #[serde(default)]
    pub sound: SoundSpec,
}

/// What the engine sounds like, for dc-audio. The rest comes from `EngineSpec`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SoundSpec {
    pub cylinders: u8,
    /// -1 thin, 0 a small family car, 1 slow and full-bodied.
    pub depth: f32,
    /// How much the valves are heard; 1 is usual.
    pub ticks: f32,
    /// How unlike each other the cylinders are: 0 purrs, 1 growls and limps.
    pub growl: f32,
    /// How much it is heard breathing in; 1 is usual.
    pub intake: f32,
    /// No two engines are quite alike.
    pub seed: u32,
}

impl Default for SoundSpec {
    fn default() -> Self {
        Self {
            cylinders: 4,
            depth: 0.0,
            ticks: 1.0,
            growl: 0.4,
            intake: 1.0,
            seed: 0,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngineSpec {
    pub idle_rpm: f32,
    pub redline_rpm: f32,
    pub launch_rpm: f32,
    pub torque_curve: Vec<[f32; 2]>,
    pub engine_brake_nm: f32,
    pub engine_brake_nm_per_krpm: f32,
    pub driveline_efficiency: f32,
    /// How eagerly the exhaust pops when the driver lifts (0..=1).
    #[serde(default)]
    pub backfire: f32,
}

impl EngineSpec {
    /// The most it gives by itself, at full throttle and at its best speed, N·m.
    pub fn peak_nm(&self) -> f32 {
        self.torque_curve
            .iter()
            .fold(0.0, |most, at| at[1].max(most))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearboxSpec {
    pub ratios: Vec<f32>,
    pub reverse: f32,
    pub final_drive: f32,
    pub shift_time_s: f32,
    pub auto_up_rpm: [f32; 2],
    pub auto_down_rpm: [f32; 2],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SteeringSpec {
    pub max_angle_deg: f32,
    pub high_speed_angle_deg: f32,
    pub high_speed_kmh: f32,
    pub rate: f32,
    pub return_rate: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TireSpec {
    pub friction: f32,
    pub peak_slip_ratio: f32,
    pub peak_slip_angle_deg: f32,
    pub shape: f32,
    pub load_sensitivity: f32,
    pub relaxation_length_m: f32,
    /// Grip on a soaked road over what the surface alone would leave.
    #[serde(default = "default_one")]
    pub wet_grip: f32,
}

/// Optional simcade driving layers (docs/arquitetura.md, "Física do carro").
/// All zero reproduces the unassisted tyre and chassis model.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct AssistsSpec {
    /// Caps excess front slip angle when steering into a turn at speed (0..=1).
    pub steer_limit: f32,
    /// Aligns front wheels towards the velocity vector during a slide (0..=1).
    pub counter_steer: f32,
    /// Damps excess oversteer yaw rate when off the handbrake (0..=1).
    pub stability: f32,
    /// Modulates foot-brake slip so the car keeps steering under braking (0..=1).
    pub abs: f32,
    /// Trims driven-wheel spin excess on launch and tight exits (0..=1).
    pub traction_control: f32,
    /// Aerodynamic downforce factor (`Cl × area`, m²).
    pub downforce_area_m2: f32,
    /// Fraction of downforce over the rear axle (0..=1).
    pub downforce_rear_share: f32,
    /// Fraction of CoM height above the road where horizontal tyre forces act (0..=1).
    pub roll_center_ratio: f32,
    /// Progressive ease-in curve on throttle and brake pedals (0 linear .. 1 quadratic):
    /// soft at the start of the trigger pull and stronger towards full travel.
    pub pedal_curve: f32,
    /// How strongly braking trims overlapping throttle once moving forward (0..=1).
    pub brake_override: f32,
    /// How firmly a handbrake slide is held at the angle the driver asks for
    /// (0..=1). Zero leaves the handbrake as a plain rear lock.
    pub slide_control: f32,
    /// Slide angle at full steer into the turn, degrees.
    pub slide_angle_deg: f32,
    /// Rear grip while sliding, as a fraction of the normal grip (0..=1).
    pub slide_grip: f32,
    /// Time a slide takes to fade on the throttle after the handbrake, s.
    pub slide_hold_s: f32,
}

impl Default for AssistsSpec {
    fn default() -> Self {
        Self {
            steer_limit: 0.0,
            counter_steer: 0.0,
            stability: 0.0,
            abs: 0.0,
            traction_control: 0.0,
            downforce_area_m2: 0.0,
            downforce_rear_share: 0.5,
            roll_center_ratio: 0.0,
            pedal_curve: 0.0,
            brake_override: 0.0,
            slide_control: 0.0,
            slide_angle_deg: 35.0,
            slide_grip: 1.0,
            slide_hold_s: 1.0,
        }
    }
}

fn default_one() -> f32 {
    1.0
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AxleSpec {
    pub half_track_m: f32,
    pub z_m: f32,
    pub radius_m: f32,
    pub wheel_inertia_kg_m2: f32,
    pub driven: bool,
    pub steered: bool,
    #[serde(default = "default_one")]
    pub grip_scale: f32,
    pub brake_nm: f32,
    pub handbrake_nm: f32,
    pub ride_frequency_hz: f32,
    pub damping_bump: f32,
    pub damping_rebound: f32,
    /// Travel above static ride height in the physics. The ray has no separate
    /// tyre spring, so this is suspension plus tyre squash.
    pub bump_travel_m: f32,
    /// How far the wheel may rise on screen before its rigid mesh would cut
    /// into the wheel arch. Only the pose uses it, never the forces.
    pub arch_clearance_m: f32,
    pub anti_roll_n_per_m: f32,
    /// How firmly the differential keeps both wheels at the same speed
    /// (0 open ..= 1 welded). Only a driven axle has one.
    #[serde(default)]
    pub diff_lock: f32,
    /// How far the top of the wheels leans in, degrees.
    #[serde(default)]
    pub camber_deg: f32,
    /// How much closer to the road this end of the body sits, on top of the
    /// `lowering_m` of the whole car, m.
    #[serde(default)]
    pub lowering_m: f32,
}

/// Why a spec was refused. The message names the field, so a designer can fix
/// the TOML without reading code.
#[derive(Debug, Clone, PartialEq)]
pub enum SpecError {
    Parse(String),
    Invalid(String),
}

impl core::fmt::Display for SpecError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "TOML could not be read: {message}"),
            Self::Invalid(message) => write!(f, "invalid vehicle data: {message}"),
        }
    }
}

impl std::error::Error for SpecError {}

/// One wheel with everything the step needs, derived from its axle.
#[derive(Debug, Clone, Copy)]
pub struct WheelSetup {
    /// Wheel centre at static ride height, car frame.
    pub rest_center: Vec3,
    /// Top of the suspension ray: wheel centre at full bump.
    pub ray_origin: Vec3,
    /// Ray length from `ray_origin` down to the tyre bottom at full droop.
    pub ray_length: f32,
    pub radius: f32,
    pub inertia: f32,
    pub driven: bool,
    pub steered: bool,
    pub grip_scale: f32,
    pub brake_nm: f32,
    pub handbrake_nm: f32,
    /// Spring rate, N/m.
    pub spring: f32,
    /// Spring compression at static load, m. The spring is unloaded at full
    /// droop, so this is also the droop travel below static.
    pub static_compression: f32,
    pub bump_travel: f32,
    /// Limit of the drawn wheel above static ride height, m.
    pub arch_clearance: f32,
    /// Damper rates, N·s/m.
    pub damper_bump: f32,
    pub damper_rebound: f32,
    pub anti_roll: f32,
    /// Static load on this wheel, N.
    pub static_load: f32,
    pub diff_lock: f32,
    /// Lean of the top of the wheel towards the car, degrees.
    pub camber_deg: f32,
    pub is_left: bool,
}

impl VehicleSpec {
    pub fn from_toml(text: &str) -> Result<Self, SpecError> {
        let spec: Self = toml::from_str(text).map_err(|e| SpecError::Parse(e.to_string()))?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn center_of_mass(&self) -> Vec3 {
        let [x, y, z] = self.center_of_mass;
        Vec3::new(x, y, z)
    }

    /// Bolts something on at `at` (m, frame of the car). The springs are taken
    /// to be chosen for the new weight, as a workshop would.
    pub fn add_mass(&mut self, kg: f32, at: [f32; 3]) {
        let old = self.mass_kg;
        let new = old + kg;
        if kg == 0.0 || new <= 0.0 {
            return;
        }
        for (i, place) in at.into_iter().enumerate() {
            self.center_of_mass[i] = (self.center_of_mass[i] * old + place * kg) / new;
            self.inertia_kg_m2[i] *= new / old;
        }
        self.mass_kg = new;
    }

    /// The same car carrying `kg` of cargo in the boot. The springs stay what
    /// they were, so the car sinks and answers more slowly.
    pub fn loaded(&self, kg: f32) -> Self {
        let mut spec = self.clone();
        let empty = self.static_wheel_loads();
        spec.add_mass(kg.max(0.0), [0.0, BOOT_HEIGHT_M, self.rear.z_m]);
        let full = spec.static_wheel_loads();
        let mut sinks = 0.0;
        for (axle, empty, full) in [
            (&mut spec.front, empty.0, full.0),
            (&mut spec.rear, empty.1, full.1),
        ] {
            let omega = core::f32::consts::TAU * axle.ride_frequency_hz;
            sinks += GRAVITY / (omega * omega) * (full / empty - 1.0);
            axle.ride_frequency_hz *= (empty / full).sqrt();
        }
        // The model keeps the body level: both axles share the difference.
        spec.lowering_m = (spec.lowering_m + 0.5 * sinks).min(MAX_LOWERING_M);
        spec
    }

    /// Checks every number a designer can get wrong. Called by `from_toml`;
    /// call it again after editing a spec in code.
    pub fn validate(&self) -> Result<(), SpecError> {
        positive("mass_kg", self.mass_kg)?;
        for (i, value) in self.inertia_kg_m2.iter().enumerate() {
            positive(&format!("inertia_kg_m2[{i}]"), *value)?;
        }
        finite_all("center_of_mass", &self.center_of_mass)?;
        non_negative("drag_area_m2", self.drag_area_m2)?;
        non_negative("rolling_resistance", self.rolling_resistance)?;
        if !(self.lowering_m.abs() <= MAX_LOWERING_M) {
            return invalid("lowering_m would put the body through the road or the wheels");
        }

        let e = &self.engine;
        positive("engine.idle_rpm", e.idle_rpm)?;
        if !(e.redline_rpm > e.idle_rpm) {
            return invalid("engine.redline_rpm must be above idle_rpm");
        }
        if !(e.launch_rpm >= e.idle_rpm && e.launch_rpm < e.redline_rpm) {
            return invalid("engine.launch_rpm must be between idle_rpm and redline_rpm");
        }
        if e.torque_curve.len() < 2 {
            return invalid("engine.torque_curve needs at least two [rpm, torque] points");
        }
        for pair in e.torque_curve.windows(2) {
            if !(pair[1][0] > pair[0][0]) {
                return invalid("engine.torque_curve rpm values must increase");
            }
        }
        for point in &e.torque_curve {
            non_negative("engine.torque_curve torque", point[1])?;
        }
        non_negative("engine.engine_brake_nm", e.engine_brake_nm)?;
        non_negative(
            "engine.engine_brake_nm_per_krpm",
            e.engine_brake_nm_per_krpm,
        )?;
        if !(e.driveline_efficiency > 0.0 && e.driveline_efficiency <= 1.0) {
            return invalid("engine.driveline_efficiency must be in (0, 1]");
        }
        unit_interval("engine.backfire", e.backfire)?;
        if let Some(turbo) = &self.turbo {
            positive("turbo.torque_gain", turbo.torque_gain)?;
            positive("turbo.lag_s", turbo.lag_s)?;
            positive("turbo.peak_bar", turbo.peak_bar)?;
            if !(turbo.spool_rpm[0] >= 0.0 && turbo.spool_rpm[1] > turbo.spool_rpm[0]) {
                return invalid("turbo.spool_rpm must be two increasing speeds");
            }
        }
        if let Some(nitro) = &self.nitro {
            positive("nitro.engine_share", nitro.engine_share)?;
            positive("nitro.torque_nm", nitro.torque_nm)?;
            positive("nitro.seconds", nitro.seconds)?;
            positive("nitro.refill_s", nitro.refill_s)?;
        }

        let g = &self.gearbox;
        if g.ratios.is_empty() {
            return invalid("gearbox.ratios needs at least one gear");
        }
        for ratio in &g.ratios {
            positive("gearbox.ratios", *ratio)?;
        }
        positive("gearbox.reverse", g.reverse)?;
        positive("gearbox.final_drive", g.final_drive)?;
        non_negative("gearbox.shift_time_s", g.shift_time_s)?;
        for i in 0..2 {
            if !(g.auto_down_rpm[i] < g.auto_up_rpm[i]) {
                return invalid("gearbox.auto_down_rpm must stay below auto_up_rpm");
            }
        }

        let s = &self.steering;
        positive("steering.max_angle_deg", s.max_angle_deg)?;
        positive("steering.high_speed_angle_deg", s.high_speed_angle_deg)?;
        positive("steering.high_speed_kmh", s.high_speed_kmh)?;
        positive("steering.rate", s.rate)?;
        positive("steering.return_rate", s.return_rate)?;

        let t = &self.tire;
        positive("tire.friction", t.friction)?;
        positive("tire.peak_slip_ratio", t.peak_slip_ratio)?;
        if !(t.peak_slip_angle_deg > 0.0 && t.peak_slip_angle_deg < 45.0) {
            return invalid("tire.peak_slip_angle_deg must be in (0, 45)");
        }
        if !(t.shape > 1.0 && t.shape < 2.0) {
            return invalid("tire.shape must be in (1, 2)");
        }
        if !(t.load_sensitivity >= 0.0 && t.load_sensitivity < 1.0) {
            return invalid("tire.load_sensitivity must be in [0, 1)");
        }
        positive("tire.relaxation_length_m", t.relaxation_length_m)?;
        positive("tire.wet_grip", t.wet_grip)?;

        let a = &self.assists;
        unit_interval("assists.steer_limit", a.steer_limit)?;
        unit_interval("assists.counter_steer", a.counter_steer)?;
        unit_interval("assists.stability", a.stability)?;
        unit_interval("assists.abs", a.abs)?;
        unit_interval("assists.traction_control", a.traction_control)?;
        non_negative("assists.downforce_area_m2", a.downforce_area_m2)?;
        unit_interval("assists.downforce_rear_share", a.downforce_rear_share)?;
        unit_interval("assists.roll_center_ratio", a.roll_center_ratio)?;
        unit_interval("assists.pedal_curve", a.pedal_curve)?;
        unit_interval("assists.brake_override", a.brake_override)?;
        unit_interval("assists.slide_control", a.slide_control)?;
        positive("assists.slide_angle_deg", a.slide_angle_deg)?;
        unit_interval("assists.slide_grip", a.slide_grip)?;
        positive("assists.slide_hold_s", a.slide_hold_s)?;

        if let Some(fault) = self.body.fault() {
            return invalid(&format!("body: {fault}"));
        }
        for (name, axle) in [("front", &self.front), ("rear", &self.rear)] {
            positive(&format!("{name}.half_track_m"), axle.half_track_m)?;
            positive(&format!("{name}.radius_m"), axle.radius_m)?;
            positive(
                &format!("{name}.wheel_inertia_kg_m2"),
                axle.wheel_inertia_kg_m2,
            )?;
            positive(&format!("{name}.grip_scale"), axle.grip_scale)?;
            non_negative(&format!("{name}.brake_nm"), axle.brake_nm)?;
            non_negative(&format!("{name}.handbrake_nm"), axle.handbrake_nm)?;
            positive(&format!("{name}.ride_frequency_hz"), axle.ride_frequency_hz)?;
            non_negative(&format!("{name}.damping_bump"), axle.damping_bump)?;
            non_negative(&format!("{name}.damping_rebound"), axle.damping_rebound)?;
            positive(&format!("{name}.bump_travel_m"), axle.bump_travel_m)?;
            positive(&format!("{name}.arch_clearance_m"), axle.arch_clearance_m)?;
            non_negative(&format!("{name}.anti_roll_n_per_m"), axle.anti_roll_n_per_m)?;
            finite_all(&format!("{name}.z_m"), &[axle.z_m])?;
            unit_interval(&format!("{name}.diff_lock"), axle.diff_lock)?;
            if !(axle.camber_deg.abs() <= MAX_CAMBER_DEG) {
                return invalid("camber_deg would put the wheels on their edge");
            }
            if !(axle.lowering_m.abs() <= MAX_LOWERING_M) {
                return invalid("lowering_m would put one end of the body through the road");
            }
        }
        if !(self.front.z_m < self.rear.z_m) {
            return invalid("front.z_m must be ahead (more negative) than rear.z_m");
        }
        let com_z = self.center_of_mass[2];
        if !(com_z > self.front.z_m && com_z < self.rear.z_m) {
            return invalid("center_of_mass z must sit between the axles");
        }
        if !(self.front.driven || self.rear.driven) {
            return invalid("at least one axle must be driven");
        }
        Ok(())
    }

    /// Static load on one wheel of each axle, N: (front, rear).
    pub fn static_wheel_loads(&self) -> (f32, f32) {
        let wheelbase = self.rear.z_m - self.front.z_m;
        let front_share = (self.rear.z_m - self.center_of_mass[2]) / wheelbase;
        let weight = self.mass_kg * GRAVITY;
        (
            weight * front_share * 0.5,
            weight * (1.0 - front_share) * 0.5,
        )
    }

    /// The four wheels, in [`WHEEL_COUNT`] order.
    pub fn wheels(&self) -> [WheelSetup; WHEEL_COUNT] {
        let (front_load, rear_load) = self.static_wheel_loads();
        let make = |axle: &AxleSpec, load: f32, is_left: bool| {
            let corner_mass = load / GRAVITY;
            let omega = core::f32::consts::TAU * axle.ride_frequency_hz;
            let spring = corner_mass * omega * omega;
            let static_compression = load / spring;
            let critical = 2.0 * (spring * corner_mass).sqrt();
            let x = if is_left {
                -axle.half_track_m
            } else {
                axle.half_track_m
            };
            // The car frame moves with the body, so a lower body has its wheels
            // higher up in it, with less room left in the arches.
            let sunk = self.lowering_m + axle.lowering_m;
            let rest_center = Vec3::new(x, axle.radius_m + sunk, axle.z_m);
            let arch_clearance = (axle.arch_clearance_m - sunk).max(MIN_CLEARANCE_M);
            WheelSetup {
                rest_center,
                ray_origin: rest_center + UP * axle.bump_travel_m,
                ray_length: axle.bump_travel_m + static_compression + axle.radius_m,
                radius: axle.radius_m,
                inertia: axle.wheel_inertia_kg_m2,
                driven: axle.driven,
                steered: axle.steered,
                grip_scale: axle.grip_scale,
                brake_nm: axle.brake_nm,
                handbrake_nm: axle.handbrake_nm,
                spring,
                static_compression,
                bump_travel: axle.bump_travel_m,
                arch_clearance,
                damper_bump: critical * axle.damping_bump,
                damper_rebound: critical * axle.damping_rebound,
                anti_roll: axle.anti_roll_n_per_m,
                static_load: load,
                diff_lock: if axle.driven { axle.diff_lock } else { 0.0 },
                camber_deg: axle.camber_deg,
                is_left,
            }
        };
        [
            make(&self.front, front_load, true),
            make(&self.front, front_load, false),
            make(&self.rear, rear_load, true),
            make(&self.rear, rear_load, false),
        ]
    }
}

fn invalid(message: &str) -> Result<(), SpecError> {
    Err(SpecError::Invalid(message.to_owned()))
}

fn positive(name: &str, value: f32) -> Result<(), SpecError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(SpecError::Invalid(format!(
            "{name} must be a positive number, got {value}"
        )))
    }
}

fn non_negative(name: &str, value: f32) -> Result<(), SpecError> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(SpecError::Invalid(format!(
            "{name} must be zero or more, got {value}"
        )))
    }
}

fn unit_interval(name: &str, value: f32) -> Result<(), SpecError> {
    if value.is_finite() && (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(SpecError::Invalid(format!(
            "{name} must be in [0, 1], got {value}"
        )))
    }
}

fn finite_all(name: &str, values: &[f32]) -> Result<(), SpecError> {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(SpecError::Invalid(format!("{name} must be finite numbers")))
    }
}
