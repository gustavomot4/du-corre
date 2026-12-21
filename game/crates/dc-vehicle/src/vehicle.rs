//! One car: state plus the physics step.
//!
//! The step is a pure function of the state, the driver's controls and what
//! the wheel rays found. It returns forces in the car frame; the bridge turns
//! them into world forces on the rigid body. Nothing here knows about Godot.

use dc_core::frame::{FORWARD, RIGHT, UP, Vec3};

use crate::powertrain::{self, Controls, Gearbox, Pedals, ShiftMode};
use crate::spec::{VehicleSpec, WHEEL_COUNT, WheelSetup};
use crate::tire::{TireInput, TireState};

/// Tyre and wheel-spin substeps per physics step: 120 Hz × 4 = 480 Hz.
pub const SUBSTEPS: u32 = 4;

/// Air density at sea level, kg/m³.
const AIR_DENSITY: f32 = 1.225;

/// Longest step accepted, s. Longer steps mean the game hitched; refusing
/// them is safer than letting stiff springs explode.
const MAX_STEP_S: f32 = 0.05;

/// Bump stop rate, as a multiple of the spring.
const BUMP_STOP_FACTOR: f32 = 10.0;

/// Throttle available in reverse. Full throttle would reach the reverse
/// gear's redline (about 50 km/h) in three seconds, too much for manoeuvring.
const REVERSE_THROTTLE: f32 = 0.5;

/// Ray cast down from `origin` (car frame) along -Y, `length` metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelRay {
    pub origin: Vec3,
    pub length: f32,
}

/// What a wheel ray found, filled in by the bridge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelContact {
    pub hit: bool,
    /// Distance from the ray origin to the ground, m.
    pub distance: f32,
    /// Velocity of the car body at the contact point, car frame, m/s.
    pub velocity: Vec3,
    /// Surface grip (1 = dry asphalt).
    pub grip: f32,
}

impl WheelContact {
    pub const AIRBORNE: Self = Self {
        hit: false,
        distance: 0.0,
        velocity: Vec3::ZERO,
        grip: 1.0,
    };
}

/// A force in the car frame and where it acts, also in the car frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AppliedForce {
    pub force: Vec3,
    pub point: Vec3,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StepOutput {
    pub wheels: [AppliedForce; WHEEL_COUNT],
    pub drag: AppliedForce,
}

/// Where to draw a wheel, car frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WheelPose {
    pub center: Vec3,
    /// Steer angle around +Y, positive to the left.
    pub steer_rad: f32,
    /// Accumulated roll angle, positive when rolling forwards. In Godot this
    /// is a rotation of `-spin_rad` around the wheel's +X axis.
    pub spin_rad: f32,
    pub in_contact: bool,
    /// Combined slip over peak slip (above 1 the tyre slides).
    pub slip: f32,
    /// Normal load, N.
    pub load: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Telemetry {
    /// Speed along the car's forward axis, m/s (negative backwards).
    pub forward_speed: f32,
    pub rpm: f32,
    pub gear: i32,
    pub mode: ShiftMode,
    pub shifting: bool,
    /// Driver steer after smoothing, -1..1.
    pub steer: f32,
    pub pedals_throttle: f32,
    pub pedals_brake: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StepError {
    InvalidTimeStep(f32),
    NonFiniteInput,
}

impl core::fmt::Display for StepError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidTimeStep(dt) => {
                write!(f, "time step must be in (0, {MAX_STEP_S}] s, got {dt}")
            }
            Self::NonFiniteInput => write!(f, "body velocity or contact is not finite"),
        }
    }
}

impl std::error::Error for StepError {}

#[derive(Debug, Clone)]
pub struct Vehicle {
    spec: VehicleSpec,
    wheels: [WheelSetup; WHEEL_COUNT],
    steer: f32,
    omega: [f32; WHEEL_COUNT],
    tires: [TireState; WHEEL_COUNT],
    gearbox: Gearbox,
    poses: [WheelPose; WHEEL_COUNT],
    telemetry: Telemetry,
}

impl Vehicle {
    /// Builds a car at rest. The spec must already be valid
    /// ([`VehicleSpec::from_toml`] validates it).
    pub fn new(spec: VehicleSpec) -> Self {
        let wheels = spec.wheels();
        let mut vehicle = Self {
            spec,
            wheels,
            steer: 0.0,
            omega: [0.0; WHEEL_COUNT],
            tires: [TireState::default(); WHEEL_COUNT],
            gearbox: Gearbox::default(),
            poses: [WheelPose::default(); WHEEL_COUNT],
            telemetry: Telemetry::default(),
        };
        vehicle.reset();
        vehicle
    }

    /// Back to rest: wheels stopped, first gear, mode kept.
    pub fn reset(&mut self) {
        let mode = self.gearbox.mode;
        self.steer = 0.0;
        self.omega = [0.0; WHEEL_COUNT];
        self.tires = [TireState::default(); WHEEL_COUNT];
        self.gearbox = Gearbox::with_mode(mode);
        for (pose, wheel) in self.poses.iter_mut().zip(&self.wheels) {
            *pose = WheelPose {
                center: wheel.rest_center,
                ..WheelPose::default()
            };
        }
        self.telemetry = Telemetry {
            rpm: self.spec.engine.idle_rpm,
            gear: self.gearbox.gear,
            mode,
            ..Telemetry::default()
        };
    }

    pub fn spec(&self) -> &VehicleSpec {
        &self.spec
    }

    pub fn wheel_setups(&self) -> &[WheelSetup; WHEEL_COUNT] {
        &self.wheels
    }

    pub fn wheel_rays(&self) -> [WheelRay; WHEEL_COUNT] {
        self.wheels.map(|w| WheelRay {
            origin: w.ray_origin,
            length: w.ray_length,
        })
    }

    pub fn wheel_poses(&self) -> &[WheelPose; WHEEL_COUNT] {
        &self.poses
    }

    pub fn telemetry(&self) -> &Telemetry {
        &self.telemetry
    }

    /// Advances the car by `dt_s` seconds.
    ///
    /// `body_velocity` is the velocity of the centre of mass in the car frame.
    pub fn step(
        &mut self,
        controls: &Controls,
        body_velocity: Vec3,
        contacts: &[WheelContact; WHEEL_COUNT],
        dt_s: f32,
    ) -> Result<StepOutput, StepError> {
        if !(dt_s > 0.0 && dt_s <= MAX_STEP_S) {
            return Err(StepError::InvalidTimeStep(dt_s));
        }
        if !body_velocity.is_finite()
            || contacts
                .iter()
                .any(|c| !c.velocity.is_finite() || !c.distance.is_finite() || !c.grip.is_finite())
        {
            return Err(StepError::NonFiniteInput);
        }
        let controls = controls.sanitized();
        let forward_speed = body_velocity.dot(FORWARD);

        let pedals = {
            // Shift on road speed, not wheel spin: a spinning front wheel at
            // launch would otherwise make the automatic upshift too early and
            // then hunt between gears.
            let road_rad_s = forward_speed / self.driven_radius();
            let road_rpm = self.gearbox.wheel_rpm(&self.spec.gearbox, road_rad_s);
            self.gearbox.update(
                &self.spec.gearbox,
                &controls,
                forward_speed,
                road_rpm,
                self.spec.engine.redline_rpm,
                dt_s,
            )
        };

        let pedals = if self.gearbox.gear < 0 {
            Pedals {
                throttle: pedals.throttle * REVERSE_THROTTLE,
                ..pedals
            }
        } else {
            pedals
        };
        let steer_angle = self.update_steering(controls.steer, forward_speed, dt_s);
        let loads = self.suspension(contacts);

        let mut output = StepOutput::default();
        let (long, lat, rpm) =
            self.tire_substeps(&pedals, &controls, contacts, &loads, steer_angle, dt_s);

        for i in 0..WHEEL_COUNT {
            let wheel = &self.wheels[i];
            let contact = &contacts[i];
            let steer = if wheel.steered { steer_angle } else { 0.0 };
            let in_contact = contact.hit && contact.distance <= wheel.ray_length;
            let center = if in_contact {
                wheel.ray_origin - UP * (contact.distance - wheel.radius).max(0.0)
            } else {
                wheel.ray_origin - UP * (wheel.ray_length - wheel.radius)
            };
            let spin = (self.poses[i].spin_rad + self.omega[i] * dt_s) % core::f32::consts::TAU;
            self.poses[i] = WheelPose {
                center,
                steer_rad: steer,
                spin_rad: spin,
                in_contact,
                slip: self.poses[i].slip,
                load: loads[i],
            };
            if in_contact {
                let forward = FORWARD.rotated_y(steer);
                let right = RIGHT.rotated_y(steer);
                output.wheels[i] = AppliedForce {
                    force: UP * loads[i] + forward * long[i] + right * lat[i],
                    point: center - UP * wheel.radius,
                };
            }
        }

        let drag_k = 0.5 * AIR_DENSITY * self.spec.drag_area_m2;
        output.drag = AppliedForce {
            force: body_velocity * (-drag_k * body_velocity.length()),
            point: self.spec.center_of_mass(),
        };

        self.telemetry = Telemetry {
            forward_speed,
            rpm,
            gear: self.gearbox.gear,
            mode: self.gearbox.mode,
            shifting: self.gearbox.is_shifting(),
            steer: self.steer,
            pedals_throttle: pedals.throttle,
            pedals_brake: pedals.brake,
        };
        Ok(output)
    }

    fn driven_radius(&self) -> f32 {
        self.wheels
            .iter()
            .find(|w| w.driven)
            .map_or(self.wheels[0].radius, |w| w.radius)
    }

    fn driven_mean_omega(&self) -> f32 {
        let (sum, count) = self
            .wheels
            .iter()
            .zip(&self.omega)
            .filter(|(w, _)| w.driven)
            .fold((0.0, 0u32), |(s, n), (_, o)| (s + o, n + 1));
        if count == 0 { 0.0 } else { sum / count as f32 }
    }

    /// Smooths the driver's steer and returns the wheel angle, radians.
    fn update_steering(&mut self, target: f32, forward_speed: f32, dt_s: f32) -> f32 {
        let s = &self.spec.steering;
        let returning = target.abs() < self.steer.abs() || target * self.steer < 0.0;
        let rate = if returning { s.return_rate } else { s.rate };
        let max_change = rate * dt_s;
        self.steer += (target - self.steer).clamp(-max_change, max_change);

        let kmh = forward_speed.abs() * 3.6;
        let t = (kmh / s.high_speed_kmh).clamp(0.0, 1.0);
        let max_deg = s.max_angle_deg + (s.high_speed_angle_deg - s.max_angle_deg) * t;
        self.steer * max_deg.to_radians()
    }

    /// Spring, damper, bump stop and anti-roll bars. Returns each wheel's
    /// normal load, N.
    fn suspension(&self, contacts: &[WheelContact; WHEEL_COUNT]) -> [f32; WHEEL_COUNT] {
        let mut compression = [0.0f32; WHEEL_COUNT];
        let mut loads = [0.0f32; WHEEL_COUNT];
        let mut grounded = [false; WHEEL_COUNT];
        for i in 0..WHEEL_COUNT {
            let wheel = &self.wheels[i];
            let contact = &contacts[i];
            if !contact.hit || contact.distance > wheel.ray_length {
                continue;
            }
            grounded[i] = true;
            let free_length = wheel.bump_travel + wheel.static_compression;
            let below_top = contact.distance - wheel.radius;
            compression[i] = (free_length - below_top).clamp(0.0, free_length);
            let rate = -contact.velocity.dot(UP);
            let damper = if rate > 0.0 {
                wheel.damper_bump
            } else {
                wheel.damper_rebound
            };
            let mut force = wheel.spring * compression[i] + damper * rate;
            if below_top < 0.0 {
                force += wheel.spring * BUMP_STOP_FACTOR * -below_top;
            }
            loads[i] = force.max(0.0);
        }
        for (left, right) in [(0, 1), (2, 3)] {
            if grounded[left] && grounded[right] {
                let bar = self.wheels[left].anti_roll * (compression[left] - compression[right]);
                loads[left] = (loads[left] + bar).max(0.0);
                loads[right] = (loads[right] - bar).max(0.0);
            }
        }
        loads
    }

    /// Runs the tyres, brakes and drivetrain at the substep rate. Returns the
    /// mean longitudinal and lateral force per wheel and the engine speed.
    fn tire_substeps(
        &mut self,
        pedals: &Pedals,
        controls: &Controls,
        contacts: &[WheelContact; WHEEL_COUNT],
        loads: &[f32; WHEEL_COUNT],
        steer_angle: f32,
        dt_s: f32,
    ) -> ([f32; WHEEL_COUNT], [f32; WHEEL_COUNT], f32) {
        let h = dt_s / SUBSTEPS as f32;
        let driven_count = self.wheels.iter().filter(|w| w.driven).count().max(1) as f32;
        let mut long_sum = [0.0f32; WHEEL_COUNT];
        let mut lat_sum = [0.0f32; WHEEL_COUNT];
        let mut slip_max = [0.0f32; WHEEL_COUNT];
        let mut rpm = self.spec.engine.idle_rpm;

        for _ in 0..SUBSTEPS {
            let ratio = self.gearbox.total_ratio(&self.spec.gearbox);
            let engine = powertrain::engine(
                &self.spec.engine,
                pedals.throttle,
                ratio,
                self.driven_mean_omega(),
            );
            rpm = engine.rpm;
            for i in 0..WHEEL_COUNT {
                let wheel = self.wheels[i];
                let contact = &contacts[i];
                let steer = if wheel.steered { steer_angle } else { 0.0 };
                let forward = FORWARD.rotated_y(steer);
                let right = RIGHT.rotated_y(steer);
                let v_long = contact.velocity.dot(forward);
                let force = self.tires[i].step(
                    &self.spec.tire,
                    &TireInput {
                        v_long,
                        v_lat: contact.velocity.dot(right),
                        wheel_speed: self.omega[i] * wheel.radius,
                        load: loads[i],
                        nominal_load: wheel.static_load,
                        grip: contact.grip,
                        spin_mass: wheel.inertia / (wheel.radius * wheel.radius),
                    },
                    h,
                );
                let rolling =
                    -self.spec.rolling_resistance * loads[i] * (v_long / 0.5).clamp(-1.0, 1.0);
                long_sum[i] += force.long + rolling;
                lat_sum[i] += force.lat;
                slip_max[i] = slip_max[i].max(force.slip);

                let drive = if wheel.driven {
                    engine.axle_torque / driven_count
                } else {
                    0.0
                };
                let brake = pedals.brake * wheel.brake_nm + controls.handbrake * wheel.handbrake_nm;
                let free = self.omega[i] + h * (drive - force.long * wheel.radius) / wheel.inertia;
                let brake_change = h * brake / wheel.inertia;
                self.omega[i] = if free.abs() <= brake_change {
                    0.0
                } else {
                    free - free.signum() * brake_change
                };
            }
        }
        let n = SUBSTEPS as f32;
        for i in 0..WHEEL_COUNT {
            self.poses[i].slip = slip_max[i];
        }
        (long_sum.map(|v| v / n), lat_sum.map(|v| v / n), rpm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::GRAVITY;

    const HATCH: &str = include_str!("../../../data/cars/hatch.toml");
    const DT: f32 = 1.0 / 120.0;

    fn hatch() -> Vehicle {
        match VehicleSpec::from_toml(HATCH) {
            Ok(spec) => Vehicle::new(spec),
            Err(error) => panic!("hatch.toml: {error}"),
        }
    }

    /// Contacts of a car sitting level at its static ride height, every
    /// point moving with `velocity`.
    fn level_contacts(vehicle: &Vehicle, velocity: Vec3) -> [WheelContact; WHEEL_COUNT] {
        vehicle.wheel_setups().map(|w| WheelContact {
            hit: true,
            distance: w.bump_travel + w.radius,
            velocity,
            grip: 1.0,
        })
    }

    /// Straight-line point-mass harness: integrates forward speed only.
    struct Run {
        vehicle: Vehicle,
        speed: f32,
        distance: f32,
        time: f32,
    }

    impl Run {
        fn new() -> Self {
            Self {
                vehicle: hatch(),
                speed: 0.0,
                distance: 0.0,
                time: 0.0,
            }
        }

        fn tick(&mut self, controls: &Controls) -> StepOutput {
            let velocity = FORWARD * self.speed;
            let contacts = level_contacts(&self.vehicle, velocity);
            let out = match self.vehicle.step(controls, velocity, &contacts, DT) {
                Ok(out) => out,
                Err(error) => panic!("step failed: {error}"),
            };
            let force: f32 = out.wheels.iter().map(|w| w.force.dot(FORWARD)).sum::<f32>()
                + out.drag.force.dot(FORWARD);
            self.speed += force / self.vehicle.spec().mass_kg * DT;
            self.distance += self.speed * DT;
            self.time += DT;
            out
        }
    }

    fn full_throttle() -> Controls {
        Controls {
            throttle: 1.0,
            ..Controls::default()
        }
    }

    #[test]
    fn static_loads_hold_the_car_up() {
        let mut run = Run::new();
        let out = run.tick(&Controls::default());
        let up: f32 = out.wheels.iter().map(|w| w.force.dot(UP)).sum();
        let weight = run.vehicle.spec().mass_kg * GRAVITY;
        assert!((up - weight).abs() < 1.0, "up {up} weight {weight}");
    }

    #[test]
    fn parked_car_stays_parked() {
        let mut run = Run::new();
        for _ in 0..600 {
            run.tick(&Controls::default());
        }
        assert!(run.speed.abs() < 1e-3, "{}", run.speed);
        assert!(run.distance.abs() < 1e-3, "{}", run.distance);
    }

    #[test]
    fn zero_to_hundred_is_a_plausible_hatch_time() {
        let mut run = Run::new();
        while run.speed < 100.0 / 3.6 && run.time < 30.0 {
            run.tick(&full_throttle());
        }
        eprintln!("hatch: 0-100 km/h in {:.2} s", run.time);
        assert!(
            (8.5..14.0).contains(&run.time),
            "0-100 km/h in {:.2} s",
            run.time
        );
        assert!(
            run.vehicle.telemetry().gear >= 3,
            "{:?}",
            run.vehicle.telemetry()
        );
    }

    #[test]
    fn top_speed_is_drag_limited() {
        let mut run = Run::new();
        for _ in 0..(120 * 120) {
            run.tick(&full_throttle());
        }
        let kmh = run.speed * 3.6;
        eprintln!("hatch: top speed {kmh:.1} km/h");
        assert!((165.0..200.0).contains(&kmh), "top speed {kmh:.1} km/h");
        assert_eq!(run.vehicle.telemetry().gear, 5);
    }

    #[test]
    fn brakes_from_hundred_in_a_plausible_distance() {
        let mut run = Run::new();
        while run.speed < 100.0 / 3.6 {
            run.tick(&full_throttle());
        }
        let start = run.distance;
        let brake = Controls {
            brake: 1.0,
            ..Controls::default()
        };
        let mut ticks = 0;
        while run.speed > 0.1 && ticks < 120 * 10 {
            run.tick(&brake);
            ticks += 1;
        }
        let distance = run.distance - start;
        eprintln!("hatch: 100-0 km/h in {distance:.1} m");
        assert!(
            (32.0..52.0).contains(&distance),
            "100-0 km/h in {distance:.1} m"
        );
    }

    #[test]
    fn holding_the_brake_at_a_standstill_reverses_and_throttle_returns() {
        let mut run = Run::new();
        let brake = Controls {
            brake: 1.0,
            ..Controls::default()
        };
        for _ in 0..(120 * 3) {
            run.tick(&brake);
        }
        assert_eq!(run.vehicle.telemetry().gear, -1);
        assert!(
            run.speed < -2.0,
            "should roll backwards, speed {}",
            run.speed
        );
        let reverse_kmh = -run.speed * 3.6;
        assert!(
            reverse_kmh < 45.0,
            "reverse too fast: {reverse_kmh:.1} km/h"
        );

        // Throttle while reversing brakes first, then pulls away in first.
        for _ in 0..(120 * 4) {
            run.tick(&full_throttle());
        }
        assert!(run.vehicle.telemetry().gear >= 1);
        assert!(
            run.speed > 2.0,
            "should drive forwards again, speed {}",
            run.speed
        );
    }

    #[test]
    fn suspension_pushes_harder_when_compressed_and_lets_go_at_full_droop() {
        let mut vehicle = hatch();
        let setup = vehicle.wheel_setups()[0];
        let load_at = |vehicle: &mut Vehicle, distance: f32| {
            let mut contacts = level_contacts(vehicle, Vec3::ZERO);
            contacts[0].distance = distance;
            match vehicle.step(&Controls::default(), Vec3::ZERO, &contacts, DT) {
                Ok(_) => vehicle.wheel_poses()[0].load,
                Err(error) => panic!("{error}"),
            }
        };
        let rest = setup.bump_travel + setup.radius;
        let at_rest = load_at(&mut vehicle, rest);
        let compressed = load_at(&mut vehicle, rest - 0.04);
        let extended = load_at(&mut vehicle, rest + 0.04);
        let full_droop = load_at(&mut vehicle, setup.ray_length);
        assert!(
            compressed > at_rest && at_rest > extended,
            "{compressed} {at_rest} {extended}"
        );
        assert!(
            full_droop < 1.0,
            "spring should be unloaded at full droop: {full_droop}"
        );
        assert!(
            (at_rest - setup.static_load).abs() < setup.static_load * 0.2,
            "rest load {at_rest} vs static {}",
            setup.static_load
        );
    }

    #[test]
    fn same_inputs_give_the_same_result() {
        let drive = |seed: f32| {
            let mut run = Run::new();
            for i in 0..1200 {
                let t = i as f32 * DT;
                run.tick(&Controls {
                    throttle: (t * 0.7 + seed).sin().abs(),
                    steer: (t * 0.3).sin(),
                    ..Controls::default()
                });
            }
            (run.speed, run.distance, run.vehicle.telemetry().rpm)
        };
        assert_eq!(drive(0.1), drive(0.1));
    }

    #[test]
    fn rejects_bad_steps() {
        let mut vehicle = hatch();
        let contacts = level_contacts(&vehicle, Vec3::ZERO);
        let controls = Controls::default();
        assert_eq!(
            vehicle.step(&controls, Vec3::ZERO, &contacts, 0.0),
            Err(StepError::InvalidTimeStep(0.0))
        );
        assert_eq!(
            vehicle.step(&controls, Vec3::new(f32::NAN, 0.0, 0.0), &contacts, DT),
            Err(StepError::NonFiniteInput)
        );
    }

    #[test]
    fn airborne_wheels_push_nothing() {
        let mut vehicle = hatch();
        let contacts = [WheelContact::AIRBORNE; WHEEL_COUNT];
        let out = match vehicle.step(&full_throttle(), Vec3::ZERO, &contacts, DT) {
            Ok(out) => out,
            Err(error) => panic!("{error}"),
        };
        assert!(out.wheels.iter().all(|w| w.force == Vec3::ZERO));
        assert!(vehicle.wheel_poses().iter().all(|p| !p.in_contact));
    }

    #[test]
    fn positive_steer_turns_the_front_wheels_left() {
        let mut vehicle = hatch();
        let contacts = level_contacts(&vehicle, Vec3::ZERO);
        let left = Controls {
            steer: 1.0,
            ..Controls::default()
        };
        for _ in 0..120 {
            let _ = vehicle.step(&left, Vec3::ZERO, &contacts, DT);
        }
        let poses = vehicle.wheel_poses();
        assert!(poses[0].steer_rad > 0.5, "{:?}", poses[0]);
        assert_eq!(poses[2].steer_rad, 0.0);
    }

    #[test]
    fn hatch_spec_is_valid_and_rejects_nonsense() {
        assert!(VehicleSpec::from_toml(HATCH).is_ok());
        let broken = HATCH.replace("mass_kg = 950.0", "mass_kg = -1.0");
        assert!(matches!(
            VehicleSpec::from_toml(&broken),
            Err(crate::spec::SpecError::Invalid(_))
        ));
        let typo = HATCH.replace("mass_kg", "mas_kg");
        assert!(matches!(
            VehicleSpec::from_toml(&typo),
            Err(crate::spec::SpecError::Parse(_))
        ));
    }
}
