//! One car: state plus the physics step.
//!
//! The step is a pure function of the state, the driver's controls and what
//! the wheel rays found. It returns forces in the car frame; the bridge turns
//! them into world forces on the rigid body. Nothing here knows about Godot.

use dc_core::frame::{FORWARD, RIGHT, UP, Vec3};

use crate::boost::{Backfire, Booster, Push};
use crate::damage::Handicap;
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

/// Brake that keeps a car left alone where it is, up to the steepest street.
const PARKED_BRAKE: f32 = 0.45;
/// Throttle available in reverse. Full throttle would reach the reverse
/// gear's redline (about 50 km/h) in three seconds, too much for manoeuvring.
const REVERSE_THROTTLE: f32 = 0.5;

/// Envelope rates for progressive pedal onset and quick release, 1/s.
const THROTTLE_APPLY_RATE: f32 = 6.2;
const THROTTLE_RELEASE_RATE: f32 = 14.0;
const BRAKE_APPLY_RATE: f32 = 8.0;
const BRAKE_RELEASE_RATE: f32 = 16.0;

/// The handbrake opens a slide only above this speed, m/s, fully 3 m/s later.
/// Below it the car is manoeuvring, not drifting.
const SLIDE_FROM_MPS: f32 = 5.0;

/// How fast a slide opens on the handbrake and closes off the throttle, 1/s.
const SLIDE_OPEN_RATE: f32 = 9.0;
const SLIDE_CLOSE_RATE: f32 = 2.6;

/// Below this body slip angle, rad, there is no slide left to hold.
const SLIDE_MIN_ANGLE: f32 = 0.12;

/// Above this angle, rad, the slide is a spin and the help lets go.
const SLIDE_LOST_ANGLE: f32 = 1.45;

/// Yaw rate asked per radian of slide angle error, 1/s, and its limits, rad/s.
/// Closing is slower than opening: straightening fast is what throws the tail
/// to the other side.
const SLIDE_ANGLE_GAIN: f32 = 3.2;
const SLIDE_MAX_OPENING: f32 = 1.3;
const SLIDE_MAX_CLOSING: f32 = 0.8;

/// Share of the sideways brake relief already given by full steer, so opening
/// a slide does not cost as much speed as a straight-line pull.
const SLIDE_ENTRY_RELIEF: f32 = 0.6;

/// A limited-slip differential holds the wheels together with this much before
/// any torque goes through it, N·m, fully locked.
const DIFF_PRELOAD_NM: f32 = 90.0;
/// And with this share of the torque that does.
const DIFF_TORQUE_BIAS: f32 = 1.4;

/// Leaning wheels put the outer tyre flat on the road in a corner and take
/// from it on a straight: grip per degree in each case.
const CAMBER_CORNER: f32 = 0.026;
const CAMBER_STRAIGHT: f32 = 0.006;

/// Share of the full slide angle kept with the steering released.
const SLIDE_NEUTRAL_SHARE: f32 = 0.5;

/// Holding the lever this long, s, with the steering in, stops being a drift
/// and becomes a spin turn, fully after the second value and at this yaw rate
/// on top of the path, rad/s.
const SPIN_TURN_AFTER_S: f32 = 0.9;
const SPIN_TURN_FADE_S: f32 = 0.25;
const SPIN_TURN_RATE: f32 = 3.0;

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
    /// Water on it, 0..=1: how much of the tyre's own wet grip counts.
    pub wet: f32,
}

impl WheelContact {
    pub const AIRBORNE: Self = Self {
        hit: false,
        distance: 0.0,
        velocity: Vec3::ZERO,
        grip: 1.0,
        wet: 0.0,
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
    /// How fast the tread rubs over the ground, m/s. Zero while it grips: it
    /// drives smoke, marks and squeal.
    pub slide_mps: f32,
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
    /// Angle of the front wheels, radians, positive to the left.
    pub steer_rad: f32,
    /// How far the handbrake lever is up, 0..1.
    pub handbrake: f32,
    pub pedals_throttle: f32,
    pub pedals_brake: f32,
    /// Brake lamp intensity, 0..=1.
    pub brake_light: f32,
    /// True when reverse gear is engaged.
    pub reverse_light: bool,
    /// Turbo pressure, 0..=1 of its full one.
    pub boost: f32,
    /// Pressure the relief valve just let go, 0 in every other step.
    pub hiss: f32,
    /// What is left of the nitrous, 0..=1, and how hard it flows.
    pub bottle: f32,
    pub nitro: f32,
    /// How hard the exhaust popped in this step, 0 for silence.
    pub pop: f32,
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
    assists_enabled: bool,
    /// What crashes took from it. Survives a reset: only a repair helps.
    handicap: Handicap,
    steer: f32,
    throttle_pedal: f32,
    brake_pedal: f32,
    omega: [f32; WHEEL_COUNT],
    tires: [TireState; WHEEL_COUNT],
    gearbox: Gearbox,
    booster: Booster,
    backfire: Backfire,
    /// While in neutral by `park`: how the driver shifts otherwise.
    parked: Option<ShiftMode>,
    /// How much of a handbrake slide is on, 0..=1. Outlives the handbrake, so
    /// the rear grips back progressively instead of snapping straight.
    slide: f32,
    /// How long the handbrake has been held, s.
    lever_s: f32,
    /// Slide angle of the body this step, rad (see `slide_angle`).
    body_slip: f32,
    /// Turn rate of the velocity vector, rad/s, positive to the left.
    course_rate: f32,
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
            assists_enabled: true,
            handicap: Handicap::NONE,
            steer: 0.0,
            throttle_pedal: 0.0,
            brake_pedal: 0.0,
            omega: [0.0; WHEEL_COUNT],
            tires: [TireState::default(); WHEEL_COUNT],
            gearbox: Gearbox::default(),
            booster: Booster::default(),
            backfire: Backfire::default(),
            parked: None,
            slide: 0.0,
            lever_s: 0.0,
            body_slip: 0.0,
            course_rate: 0.0,
            poses: [WheelPose::default(); WHEEL_COUNT],
            telemetry: Telemetry::default(),
        };
        vehicle.reset();
        vehicle
    }

    pub fn assists_enabled(&self) -> bool {
        self.assists_enabled
    }

    pub fn set_assists_enabled(&mut self, enabled: bool) {
        self.assists_enabled = enabled;
    }

    pub fn set_handicap(&mut self, handicap: Handicap) {
        self.handicap = handicap;
    }

    /// Back to rest: wheels stopped, first gear, mode kept.
    pub fn reset(&mut self) {
        let mode = self.parked.take().unwrap_or(self.gearbox.mode);
        self.steer = 0.0;
        self.throttle_pedal = 0.0;
        self.brake_pedal = 0.0;
        self.omega = [0.0; WHEEL_COUNT];
        self.tires = [TireState::default(); WHEEL_COUNT];
        self.gearbox = Gearbox::with_mode(mode);
        // The bottle stays as it was: a reset is not a refill.
        self.booster = Booster::with_bottle(self.booster.bottle);
        self.slide = 0.0;
        self.lever_s = 0.0;
        self.body_slip = 0.0;
        self.course_rate = 0.0;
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
            bottle: self.booster.bottle,
            ..Telemetry::default()
        };
    }

    /// Neutral, in the driver's hands: the engine revs and the car stays.
    pub fn park(&mut self) {
        self.parked.get_or_insert(self.gearbox.mode);
        self.gearbox = Gearbox::with_mode(ShiftMode::Manual);
        self.gearbox.gear = 0;
    }

    /// First gear after `park`, shifting the way the driver had chosen.
    pub fn engage(&mut self) {
        if let Some(mode) = self.parked.take() {
            self.gearbox = Gearbox::with_mode(mode);
        }
    }

    /// As if it had been driving straight at `speed_mps` for a while: wheels
    /// turning and the right gear in.
    pub fn roll_at(&mut self, speed_mps: f32) {
        self.reset();
        for (omega, wheel) in self.omega.iter_mut().zip(&self.wheels) {
            *omega = speed_mps / wheel.radius;
        }
        let radius = self.driven_radius();
        self.gearbox
            .pick_gear(&self.spec.gearbox, speed_mps / radius);
        self.telemetry.gear = self.gearbox.gear;
    }

    /// The wheels of a car that is only shown: turned by `steer_rad` and rolled
    /// `rolled_m`, on a flat road. Returns how high above the road the car stands
    /// with them, m.
    pub fn stand_as(&mut self, steer_rad: f32, rolled_m: f32) -> f32 {
        let mut stands = 0.0;
        for (i, (pose, wheel)) in self.poses.iter_mut().zip(&self.wheels).enumerate() {
            stands += (wheel.radius - wheel.rest_center.y) / WHEEL_COUNT as f32;
            pose.center = wheel.rest_center;
            pose.steer_rad = if i < 2 { steer_rad } else { 0.0 };
            pose.spin_rad = rolled_m / wheel.radius;
            pose.in_contact = true;
        }
        stands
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
            || contacts.iter().any(|c| {
                !c.velocity.is_finite()
                    || ![c.distance, c.grip, c.wet].iter().all(|v| v.is_finite())
            })
        {
            return Err(StepError::NonFiniteInput);
        }
        let mut contacts = contacts.map(|c| WheelContact {
            grip: c.grip * (1.0 + (self.spec.tire.wet_grip - 1.0) * c.wet.clamp(0.0, 1.0)),
            ..c
        });
        for (contact, left) in contacts.iter_mut().zip(self.handicap.grip) {
            contact.grip *= left;
        }
        let contacts = &contacts;
        let controls = controls.sanitized();
        let forward_speed = body_velocity.dot(FORWARD);

        let raw_pedals = {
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

        let (mut pedals, brake_light) =
            self.shape_pedals(raw_pedals, &controls, forward_speed, dt_s);
        if self.gearbox.parked {
            pedals.brake = pedals.brake.max(PARKED_BRAKE);
        }
        let steer_angle =
            self.update_steering(controls.steer, forward_speed, body_velocity, contacts, dt_s)
                + self.handicap.pull_rad;
        let loads = self.suspension(contacts);
        self.update_slide(&controls, raw_pedals.throttle, body_velocity, dt_s);

        let pulling = self.gearbox.gear != 0 && !self.gearbox.is_shifting();
        let nitro = self.spec.nitro.as_ref();
        let nitro = nitro.map(|nitro| (nitro, nitro.torque_in(&self.spec.engine)));
        let push = self.booster.step(
            (self.spec.turbo.as_ref(), nitro),
            (pedals.throttle, self.telemetry.rpm, pulling),
            controls.nitro && self.gearbox.gear > 0,
            dt_s,
        );

        let mut output = StepOutput::default();
        let (long, lat, rpm) = self.tire_substeps(
            &pedals,
            push,
            &controls,
            contacts,
            &loads,
            steer_angle,
            dt_s,
        );
        let stab_force =
            self.stability_couple(&controls, forward_speed, steer_angle, contacts, &loads)
                + self.slide_couple(&controls, contacts, &loads);
        let com = self.spec.center_of_mass();
        let roll_ratio = if self.assists_enabled {
            self.spec.assists.roll_center_ratio
        } else {
            0.0
        };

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
            // The mesh tyre is rigid: past the arch clearance the rest of the
            // travel reads as tyre squash instead of a wheel through the body.
            let highest = wheel.rest_center.y + wheel.arch_clearance;
            self.poses[i] = WheelPose {
                center: Vec3::new(center.x, center.y.min(highest), center.z),
                steer_rad: steer,
                spin_rad: spin,
                in_contact,
                slip: self.poses[i].slip,
                slide_mps: self.poses[i].slide_mps,
                load: loads[i],
            };
            if in_contact {
                let forward = FORWARD.rotated_y(steer);
                let right = RIGHT.rotated_y(steer);
                let yaw_assist = if i < 2 { stab_force } else { -stab_force };
                let contact_point = center - UP * wheel.radius;
                // Raising the horizontal force application point towards the
                // virtual roll centre trims roll and pitch dive without
                // changing total linear force or yaw authority.
                let force_point = contact_point + UP * ((com.y - contact_point.y) * roll_ratio);
                output.wheels[i] = AppliedForce {
                    force: UP * loads[i] + forward * long[i] + right * lat[i] + RIGHT * yaw_assist,
                    point: force_point,
                };
            }
        }

        let drag_k = 0.5 * AIR_DENSITY * self.spec.drag_area_m2;
        let downforce_area = if self.assists_enabled {
            self.spec.assists.downforce_area_m2
        } else {
            0.0
        };
        let v_fwd = forward_speed.max(0.0);
        let downforce = 0.5 * AIR_DENSITY * downforce_area * v_fwd * v_fwd;
        let aero_z = self.spec.front.z_m
            + (self.spec.rear.z_m - self.spec.front.z_m) * self.spec.assists.downforce_rear_share;
        output.drag = AppliedForce {
            force: body_velocity * (-drag_k * body_velocity.length()) - UP * downforce,
            point: Vec3::new(com.x, com.y, if downforce > 0.0 { aero_z } else { com.z }),
        };

        self.track_course(&output, body_velocity, dt_s);

        let prev_rpm = self.telemetry.rpm.max(self.spec.engine.idle_rpm);
        let rpm_alpha = 1.0 - (-dt_s / 0.035).exp();
        let display_rpm = if self.gearbox.is_shifting() && self.gearbox.gear > 0 {
            let road_rad_s = forward_speed.max(0.0) / self.driven_radius();
            let target_rpm = self
                .gearbox
                .wheel_rpm(&self.spec.gearbox, road_rad_s)
                .clamp(self.spec.engine.idle_rpm, self.spec.engine.redline_rpm);
            prev_rpm + (target_rpm - prev_rpm) * rpm_alpha
        } else {
            rpm
        };

        let pop = self.backfire.step(
            self.spec.engine.backfire,
            pedals.throttle,
            display_rpm / self.spec.engine.redline_rpm,
            self.gearbox.is_shifting(),
            dt_s,
        );

        self.telemetry = Telemetry {
            forward_speed,
            rpm: display_rpm,
            gear: self.gearbox.gear,
            mode: self.parked.unwrap_or(self.gearbox.mode),
            shifting: self.gearbox.is_shifting(),
            steer: self.steer,
            steer_rad: steer_angle,
            handbrake: controls.handbrake.clamp(0.0, 1.0),
            pedals_throttle: pedals.throttle,
            pedals_brake: pedals.brake,
            brake_light,
            reverse_light: self.gearbox.gear < 0,
            boost: self.booster.pressure,
            hiss: self.booster.hiss,
            bottle: self.booster.bottle,
            nitro: self.booster.flow,
            pop,
        };
        Ok(output)
    }

    /// Applies progressive ease-in pedal curves ("soft at the start, stronger
    /// towards the end") and trims overlapping engine power when braking at
    /// speed so the engine and front ABS never fight each other.
    fn shape_pedals(
        &mut self,
        raw: Pedals,
        controls: &Controls,
        forward_speed: f32,
        dt_s: f32,
    ) -> (Pedals, f32) {
        let a = &self.spec.assists;
        let curve = if self.assists_enabled {
            a.pedal_curve
        } else {
            0.0
        };
        let override_strength = if self.assists_enabled {
            a.brake_override
        } else {
            0.0
        };

        if curve > 0.0 {
            self.throttle_pedal = slew(
                self.throttle_pedal,
                raw.throttle,
                THROTTLE_APPLY_RATE,
                THROTTLE_RELEASE_RATE,
                dt_s,
            );
            self.brake_pedal = slew(
                self.brake_pedal,
                raw.brake,
                BRAKE_APPLY_RATE,
                BRAKE_RELEASE_RATE,
                dt_s,
            );
        } else {
            self.throttle_pedal = raw.throttle;
            self.brake_pedal = raw.brake;
        }

        let mut throttle = ease_in_pedal(self.throttle_pedal, curve);
        let brake = ease_in_pedal(self.brake_pedal, curve);

        if self.gearbox.gear >= 0 && override_strength > 0.0 && brake > 0.0 {
            let speed_fade = ((forward_speed - 2.5) / 5.5).clamp(0.0, 1.0);
            let cut = (override_strength * brake * 1.15).clamp(0.0, 1.0);
            throttle *= 1.0 - speed_fade * cut;
        }
        if self.gearbox.gear < 0 {
            throttle *= REVERSE_THROTTLE;
        }

        // Brake lamps respond to whichever pedal slows the car (foot brake in
        // forward/stopped, throttle pedal when braking in automatic reverse).
        let lamp_source = if self.gearbox.gear < 0 {
            raw.brake
        } else {
            raw.brake.max(if forward_speed.abs() < 1.0 {
                controls.brake
            } else {
                0.0
            })
        };
        let brake_light = ((lamp_source - 0.02) / 0.25).clamp(0.0, 1.0);

        (Pedals { throttle, brake }, brake_light)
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
    ///
    /// With steering assists active at speed, full stick requests peak tyre
    /// cornering slip instead of saturating into terminal understeer, while
    /// preserving full rack lock for low-speed turns and counter-steering.
    fn update_steering(
        &mut self,
        target: f32,
        forward_speed: f32,
        body_velocity: Vec3,
        contacts: &[WheelContact; WHEEL_COUNT],
        dt_s: f32,
    ) -> f32 {
        let s = &self.spec.steering;
        let kmh = forward_speed.abs() * 3.6;
        let speed_t = (kmh / s.high_speed_kmh).clamp(0.0, 1.0);
        let returning = target.abs() < self.steer.abs() || target * self.steer < 0.0;
        let turn_rate = if self.assists_enabled {
            s.rate * (1.0 - 0.58 * speed_t)
        } else {
            s.rate
        };
        let rate = if returning { s.return_rate } else { turn_rate };
        let max_change = rate * dt_s;
        self.steer += (target - self.steer).clamp(-max_change, max_change);

        let max_rad = s.max_angle_deg.to_radians();
        let high_rad = s.high_speed_angle_deg.to_radians();
        let raw_angle = self.steer * (max_rad + (high_rad - max_rad) * speed_t);

        let a = &self.spec.assists;
        if !self.assists_enabled || (a.steer_limit <= 0.0 && a.counter_steer <= 0.0) {
            return raw_angle;
        }

        let (front_v, front_grip) = self.axle_motion(0..2, body_velocity, contacts);
        let v_fwd = front_v.dot(FORWARD);
        let fade = ((v_fwd - 3.0) / 5.0).clamp(0.0, 1.0);
        if fade <= 0.0 {
            return raw_angle;
        }

        let align_angle = (-front_v.dot(RIGHT)).atan2(v_fwd.max(1.0));
        let peak_lat_rad = self.spec.tire.peak_slip_angle_deg.to_radians();
        let grip_factor = front_grip.clamp(0.55, 1.15);
        let window_mult = 1.32 - 0.28 * speed_t;
        let grip_window = peak_lat_rad * window_mult * grip_factor;

        // Progressive soft-knee at high speed: short keyboard taps place the
        // car gently, while holding the key still reaches full cornering grip.
        let fine_blend = 0.55 * speed_t * a.steer_limit;
        let shaped_steer =
            self.steer * (1.0 - fine_blend) + self.steer * self.steer.abs() * fine_blend;

        // Interpolates smoothly from `counter_steer * align_angle` at neutral
        // stick to `align_angle ± grip_window` at full stick.
        let neutral = align_angle * a.counter_steer;
        let assisted = (neutral
            + shaped_steer * grip_window
            + (1.0 - a.counter_steer) * align_angle * shaped_steer.abs())
        .clamp(-max_rad, max_rad);
        let blend = fade * a.steer_limit.max(a.counter_steer);
        raw_angle + (assisted - raw_angle) * blend
    }

    fn axle_motion(
        &self,
        indices: core::ops::Range<usize>,
        fallback_velocity: Vec3,
        contacts: &[WheelContact; WHEEL_COUNT],
    ) -> (Vec3, f32) {
        let mut vel_sum = Vec3::ZERO;
        let mut grip_sum = 0.0f32;
        let mut count = 0u32;
        for i in indices {
            let c = &contacts[i];
            if c.hit && c.distance <= self.wheels[i].ray_length {
                vel_sum += c.velocity;
                grip_sum += c.grip;
                count += 1;
            }
        }
        if count == 0 {
            (fallback_velocity, 1.0)
        } else {
            let inv = 1.0 / count as f32;
            (vel_sum * inv, grip_sum * inv)
        }
    }

    /// Stabilising lateral force per wheel (`+` on front, `-` on rear: zero net
    /// side force, pure yaw couple) that damps excess oversteer yaw rate at
    /// speed while staying silent during initial turn-in and handbrake slides.
    fn stability_couple(
        &self,
        controls: &Controls,
        forward_speed: f32,
        steer_angle: f32,
        contacts: &[WheelContact; WHEEL_COUNT],
        loads: &[f32; WHEEL_COUNT],
    ) -> f32 {
        let stab = self.spec.assists.stability;
        if !self.assists_enabled || stab <= 0.0 || forward_speed < 6.0 {
            return 0.0;
        }
        let loose = controls.handbrake.max(self.slide_strength());
        let slide_fade = (1.0 - loose * 2.5).clamp(0.0, 1.0);
        if slide_fade <= 0.0 {
            return 0.0;
        }
        let front_grounded =
            (0..2).any(|i| contacts[i].hit && contacts[i].distance <= self.wheels[i].ray_length);
        let rear_grounded =
            (2..4).any(|i| contacts[i].hit && contacts[i].distance <= self.wheels[i].ray_length);
        if !front_grounded || !rear_grounded {
            return 0.0;
        }
        let (front_v, front_grip) = self.axle_motion(0..2, Vec3::ZERO, contacts);
        let (rear_v, rear_grip) = self.axle_motion(2..4, Vec3::ZERO, contacts);
        let wheelbase = (self.spec.rear.z_m - self.spec.front.z_m).max(0.5);
        let actual_yaw = (rear_v.dot(RIGHT) - front_v.dot(RIGHT)) / wheelbase;

        let max_lat_g = self.spec.tire.friction * front_grip.min(rear_grip) * 1.25;
        let max_yaw = max_lat_g * crate::spec::GRAVITY / forward_speed;
        let desired_yaw =
            ((forward_speed / wheelbase) * steer_angle.tan()).clamp(-max_yaw, max_yaw);
        let yaw_error = actual_yaw - desired_yaw;

        // Only intervene when the car rotates past the requested yaw rate or
        // swings the wrong way (pendulum / lift-off oversteer), never resisting
        // initial turn-in.
        let over_rotating =
            actual_yaw * desired_yaw < 0.0 || actual_yaw.abs() > desired_yaw.abs() + 0.06;
        if !over_rotating {
            return 0.0;
        }

        let speed_fade = ((forward_speed - 6.0) / 8.0).clamp(0.0, 1.0);
        let axle_force = yaw_error * stab * 3800.0 * speed_fade * slide_fade;
        let front_cap = (loads[0] + loads[1]) * self.spec.tire.friction * front_grip * 0.28;
        let rear_cap = (loads[2] + loads[3]) * self.spec.tire.friction * rear_grip * 0.28;
        let cap = front_cap.min(rear_cap);
        axle_force.clamp(-cap, cap) * 0.5
    }

    /// Opens the slide on the handbrake and lets it fade afterwards: slowly on
    /// the throttle, quickly when the driver lifts or the car is straight.
    fn update_slide(&mut self, controls: &Controls, throttle: f32, velocity: Vec3, dt_s: f32) {
        let a = &self.spec.assists;
        let speed = velocity.dot(FORWARD).hypot(velocity.dot(RIGHT));
        let fast = ((speed - SLIDE_FROM_MPS) / 3.0).clamp(0.0, 1.0);
        self.body_slip = slide_angle(velocity);
        self.lever_s = if controls.handbrake > 0.1 {
            self.lever_s + dt_s
        } else {
            0.0
        };
        // A light pull already breaks the tail loose, so it needs the same help.
        let pulled = (controls.handbrake * 2.5).min(1.0) * fast;
        if pulled >= self.slide {
            self.slide = slew(self.slide, pulled, SLIDE_OPEN_RATE, SLIDE_CLOSE_RATE, dt_s);
            return;
        }
        let sliding = ((self.body_slip.abs() - SLIDE_MIN_ANGLE) / 0.15).clamp(0.0, 1.0);
        // Steering into the turn asks for more; letting go asks to straighten.
        let into = (self.steer * self.body_slip.signum()).clamp(0.0, 1.0);
        let held = throttle * sliding * fast * (0.65 + 0.35 * into);
        let rate = SLIDE_CLOSE_RATE + (1.0 / a.slide_hold_s - SLIDE_CLOSE_RATE) * held;
        self.slide = (self.slide - rate * dt_s).max(pulled);
    }

    /// Slide assist in effect, 0..=1.
    fn slide_strength(&self) -> f32 {
        // Past sideways without the lever the car is simply spinning: let it
        // come around instead of dragging it back.
        let lost = self.body_slip.abs() > SLIDE_LOST_ANGLE && self.spin_turn() <= 0.0;
        if !self.assists_enabled || lost {
            return 0.0;
        }
        // Full help for most of the slide, then a fade back to plain grip.
        (self.slide * 1.6).min(1.0) * self.spec.assists.slide_control
    }

    /// How much of a spin turn the driver is asking for, 0..=1.
    fn spin_turn(&self) -> f32 {
        let held = ((self.lever_s - SPIN_TURN_AFTER_S) / SPIN_TURN_FADE_S).clamp(0.0, 1.0);
        held * (self.steer * self.body_slip.signum()).clamp(0.0, 1.0)
    }

    /// Yaw couple (same convention as `stability_couple`) that holds the slide
    /// at the angle the steering asks for. It aims for the turn rate of the
    /// path plus a correction, so it neither spins the car nor straightens it.
    fn slide_couple(
        &self,
        controls: &Controls,
        contacts: &[WheelContact; WHEEL_COUNT],
        loads: &[f32; WHEEL_COUNT],
    ) -> f32 {
        let strength = self.slide_strength();
        if strength <= 0.0 {
            return 0.0;
        }
        let angle = self.body_slip;
        // Until the tail is out, the steering decides which way it goes.
        let side = if angle.abs() > SLIDE_MIN_ANGLE {
            angle.signum()
        } else if self.steer.abs() > 0.1 {
            self.steer.signum()
        } else {
            return 0.0;
        };
        let into = self.steer * side;
        let share = if into >= 0.0 {
            SLIDE_NEUTRAL_SHARE + (1.0 - SLIDE_NEUTRAL_SHARE) * into
        } else {
            SLIDE_NEUTRAL_SHARE * (1.0 + into)
        };
        // The lever may push the tail past the asked angle: ease it back only
        // gently until the driver lets go.
        let wanted = self.spec.assists.slide_angle_deg.to_radians() * share;
        let error = wanted - angle * side;
        let easing = if error < 0.0 {
            1.0 - 0.65 * controls.handbrake
        } else {
            1.0
        };
        let correction =
            (SLIDE_ANGLE_GAIN * error * easing).clamp(-SLIDE_MAX_CLOSING, SLIDE_MAX_OPENING);
        let spin = self.spin_turn();
        let correction = correction + (SPIN_TURN_RATE - correction) * spin;
        let wanted_yaw = self.course_rate + correction * side;

        let (front_v, front_grip) = self.axle_motion(0..2, Vec3::ZERO, contacts);
        let (rear_v, rear_grip) = self.axle_motion(2..4, Vec3::ZERO, contacts);
        let wheelbase = (self.spec.rear.z_m - self.spec.front.z_m).max(0.5);
        let yaw = (rear_v.dot(RIGHT) - front_v.dot(RIGHT)) / wheelbase;
        let force = (yaw - wanted_yaw) * self.spec.inertia_kg_m2[1] / (0.10 * wheelbase);
        let front_cap = (loads[0] + loads[1]) * self.spec.tire.friction * front_grip;
        let rear_cap = (loads[2] + loads[3]) * self.spec.tire.friction * rear_grip;
        let cap = front_cap.min(rear_cap) * 0.45;
        force.clamp(-cap, cap) * 0.5 * strength
    }

    /// Remembers how fast the path is turning, from the forces just computed.
    fn track_course(&mut self, output: &StepOutput, velocity: Vec3, dt_s: f32) {
        let total = output
            .wheels
            .iter()
            .fold(output.drag.force, |sum, w| sum + w.force);
        let (along, across) = (velocity.dot(FORWARD), velocity.dot(RIGHT));
        let speed_sq = along * along + across * across;
        let rate = if speed_sq > 9.0 {
            (across * total.dot(FORWARD) - along * total.dot(RIGHT))
                / (self.spec.mass_kg * speed_sq)
        } else {
            0.0
        };
        self.course_rate += (rate - self.course_rate) * (dt_s / 0.06).min(1.0);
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
    #[allow(clippy::too_many_arguments)]
    fn tire_substeps(
        &mut self,
        pedals: &Pedals,
        push: Push,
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
        let mut rub_max = [0.0f32; WHEEL_COUNT];
        let mut rpm = self.spec.engine.idle_rpm;
        let slide = self.slide_strength();
        let slide_grip = 1.0 - slide * (1.0 - self.spec.assists.slide_grip);
        // A locked tyre only drags. Once the car is sideways, letting the rear
        // wheels turn a little keeps the speed and some side grip.
        let sideways = ((self.body_slip.abs() - 0.2) / 0.35)
            .max(self.steer.abs() * SLIDE_ENTRY_RELIEF)
            .clamp(0.0, 1.0);
        let handbrake = controls.handbrake * (1.0 - 0.75 * slide * sideways);
        let lean = self.camber_grip(loads);

        for _ in 0..SUBSTEPS {
            let ratio = self.gearbox.total_ratio(&self.spec.gearbox);
            let engine = powertrain::engine(
                &self.spec.engine,
                pedals.throttle,
                push,
                ratio,
                self.driven_mean_omega(),
            );
            rpm = engine.rpm;
            let locking = self.locking_torque(engine.axle_torque / driven_count, h);
            for i in 0..WHEEL_COUNT {
                let wheel = self.wheels[i];
                let contact = &contacts[i];
                let steer = if wheel.steered { steer_angle } else { 0.0 };
                let forward = FORWARD.rotated_y(steer);
                let right = RIGHT.rotated_y(steer);
                let v_long = contact.velocity.dot(forward);
                let v_lat = contact.velocity.dot(right);
                let wheel_speed = self.omega[i] * wheel.radius;
                let force = self.tires[i].step(
                    &self.spec.tire,
                    &TireInput {
                        v_long,
                        v_lat,
                        wheel_speed,
                        load: loads[i],
                        nominal_load: wheel.static_load,
                        grip: contact.grip
                            * lean[i]
                            * wheel.grip_scale
                            * if wheel.steered { 1.0 } else { slide_grip },
                        spin_mass: wheel.inertia / (wheel.radius * wheel.radius),
                    },
                    h,
                );
                let rolling =
                    -self.spec.rolling_resistance * loads[i] * (v_long / 0.5).clamp(-1.0, 1.0);
                long_sum[i] += force.long + rolling;
                lat_sum[i] += force.lat;
                slip_max[i] = slip_max[i].max(force.slip);
                // Below the grip peak the slip is the carcass flexing.
                let rubbing = ((force.slip - 0.9) / 0.4).clamp(0.0, 1.0);
                rub_max[i] = rub_max[i].max(rubbing * (v_long - wheel_speed).hypot(v_lat));

                let mut drive = if wheel.driven {
                    // Damage takes from the pull, not from the engine braking.
                    engine
                        .axle_torque
                        .min(engine.axle_torque * self.handicap.power)
                        / driven_count
                } else {
                    0.0
                };
                let mut foot_brake = pedals.brake * wheel.brake_nm;
                if self.assists_enabled {
                    let a = &self.spec.assists;
                    let peak_slip = self.spec.tire.peak_slip_ratio;
                    if a.traction_control > 0.0 && self.gearbox.gear > 0 && drive > 0.0 {
                        let ref_v = v_long.abs().max(3.5);
                        let spin_slip = (wheel_speed - v_long.max(0.0)) / ref_v;
                        let threshold = peak_slip * 1.25;
                        if spin_slip > threshold {
                            let excess =
                                ((spin_slip - threshold) / (peak_slip * 1.6)).clamp(0.0, 1.0);
                            drive *= 1.0 - a.traction_control * 0.85 * excess;
                        }
                    }
                    if a.abs > 0.0 && foot_brake > 0.0 && v_long.abs() > 2.5 {
                        let brake_slip =
                            ((v_long.abs() - wheel_speed.abs()) / v_long.abs()).max(0.0);
                        let threshold = peak_slip * 0.95;
                        if brake_slip > threshold {
                            let excess =
                                ((brake_slip - threshold) / (peak_slip * 0.75)).clamp(0.0, 1.0);
                            foot_brake *= 1.0 - a.abs * excess;
                        }
                    }
                }
                drive += locking[i];
                let brake = foot_brake + handbrake * wheel.handbrake_nm;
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
            self.poses[i].slide_mps = rub_max[i];
        }
        (long_sum.map(|v| v / n), lat_sum.map(|v| v / n), rpm)
    }
}

impl Vehicle {
    /// Torque a limited-slip differential moves from the faster wheel of each
    /// axle to the slower one: a clutch, which can stop the difference but not
    /// reverse it. `per_wheel` is the engine's torque at each driven wheel.
    fn locking_torque(&self, per_wheel: f32, h: f32) -> [f32; WHEEL_COUNT] {
        let mut moved = [0.0; WHEEL_COUNT];
        for (left, right) in [(0, 1), (2, 3)] {
            let wheel = &self.wheels[left];
            if wheel.diff_lock <= 0.0 {
                continue;
            }
            let limit = wheel.diff_lock * (DIFF_PRELOAD_NM + DIFF_TORQUE_BIAS * per_wheel.abs());
            let even = 0.5 * wheel.inertia * (self.omega[left] - self.omega[right]) / h;
            let torque = even.clamp(-limit, limit);
            moved[left] = -torque;
            moved[right] = torque;
        }
        moved
    }

    /// Grip each wheel gains or loses by leaning.
    fn camber_grip(&self, loads: &[f32; WHEEL_COUNT]) -> [f32; WHEEL_COUNT] {
        core::array::from_fn(|i| {
            let other = i ^ 1;
            let share = (loads[i] - loads[other]) / (loads[i] + loads[other]).max(1.0);
            camber_grip(self.wheels[i].camber_deg, share)
        })
    }
}

/// Grip of a wheel leaning in by `camber_deg` over an upright one. `share` is
/// how much more of the axle's weight it carries than its pair, -1..=1: the
/// outer wheel of a corner gains and the inner one loses.
pub fn camber_grip(camber_deg: f32, share: f32) -> f32 {
    1.0 + camber_deg * (CAMBER_CORNER * share - CAMBER_STRAIGHT)
}

/// Angle between the car's nose and its velocity, rad: positive with the nose
/// to the left of the path, as in a left-hand slide.
fn slide_angle(velocity: Vec3) -> f32 {
    velocity.dot(RIGHT).atan2(velocity.dot(FORWARD).max(0.01))
}

fn slew(current: f32, target: f32, apply_rate: f32, release_rate: f32, dt_s: f32) -> f32 {
    let rate = if target > current {
        apply_rate
    } else {
        release_rate
    };
    let step = rate * dt_s;
    current + (target - current).clamp(-step, step)
}

fn ease_in_pedal(x: f32, curve: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * ((1.0 - curve) + curve * x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boost::{NitroSpec, TurboSpec};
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
            ..WheelContact::AIRBORNE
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

    /// Flat-ground harness: integrates the velocity and the yaw of a level car
    /// from the horizontal forces, enough to see a slide open and close.
    struct Skid {
        vehicle: Vehicle,
        velocity: Vec3,
        yaw_rate: f32,
    }

    impl Skid {
        fn at_kmh(kmh: f32) -> Self {
            let mut vehicle = hatch();
            let speed = kmh / 3.6;
            for (omega, wheel) in vehicle.omega.iter_mut().zip(&vehicle.wheels) {
                *omega = speed / wheel.radius;
            }
            Self {
                vehicle,
                velocity: FORWARD * speed,
                yaw_rate: 0.0,
            }
        }

        fn drive(&mut self, seconds: f32, controls: &Controls) {
            for _ in 0..(seconds / DT).round() as u32 {
                self.tick(controls);
            }
        }

        fn tick(&mut self, controls: &Controls) {
            let com = self.vehicle.spec().center_of_mass();
            let mut contacts = level_contacts(&self.vehicle, self.velocity);
            for (contact, wheel) in contacts.iter_mut().zip(self.vehicle.wheel_setups()) {
                let arm = wheel.ray_origin - com;
                contact.velocity += UP.cross(Vec3::new(arm.x, 0.0, arm.z)) * self.yaw_rate;
            }
            let out = match self.vehicle.step(controls, self.velocity, &contacts, DT) {
                Ok(out) => out,
                Err(error) => panic!("step failed: {error}"),
            };
            let mut force = out.drag.force;
            let mut torque = 0.0;
            for wheel in &out.wheels {
                force += wheel.force;
                torque += (wheel.point - com).cross(wheel.force).dot(UP);
            }
            force.y = 0.0;
            self.velocity += force * (DT / self.vehicle.spec().mass_kg);
            let turn = self.yaw_rate * DT;
            self.yaw_rate += torque / self.vehicle.spec().inertia_kg_m2[1] * DT;
            // The velocity stays put in the world while the car frame turns.
            self.velocity = self.velocity.rotated_y(-turn);
        }

        fn angle_deg(&self) -> f32 {
            let v = self.velocity;
            v.dot(RIGHT).atan2(v.dot(FORWARD)).to_degrees()
        }
    }

    const HANDBRAKE_LEFT: Controls = Controls {
        throttle: 0.0,
        brake: 0.0,
        steer: 1.0,
        handbrake: 1.0,
        shift_up: false,
        shift_down: false,
        toggle_shift_mode: false,
        nitro: false,
    };

    /// The hatch after a change to its sheet.
    fn changed(change: impl FnOnce(&mut VehicleSpec)) -> Vehicle {
        let mut spec = hatch().spec().clone();
        change(&mut spec);
        assert_eq!(spec.validate(), Ok(()));
        Vehicle::new(spec)
    }

    fn time_to_kmh(vehicle: Vehicle, kmh: f32, controls: &Controls) -> f32 {
        let mut run = Run {
            vehicle,
            ..Run::new()
        };
        while run.speed < kmh / 3.6 && run.time < 40.0 {
            run.tick(controls);
        }
        run.time
    }

    const TURBO: TurboSpec = TurboSpec {
        torque_gain: 0.6,
        spool_rpm: [2000.0, 3600.0],
        lag_s: 0.7,
        peak_bar: 0.9,
    };

    #[test]
    fn a_turbo_and_a_bottle_both_shorten_the_run() {
        let button = Controls {
            nitro: true,
            ..full_throttle()
        };
        let stock = time_to_kmh(hatch(), 140.0, &full_throttle());
        // The button does nothing in a car without a bottle.
        assert_eq!(stock, time_to_kmh(hatch(), 140.0, &button));
        let blown = changed(|spec| spec.turbo = Some(TURBO));
        let turbo = time_to_kmh(blown, 140.0, &full_throttle());
        assert!(turbo < stock * 0.85, "{turbo} vs {stock}");
        let bottled = || {
            changed(|spec| {
                spec.nitro = Some(NitroSpec {
                    engine_share: 0.1,
                    torque_nm: 50.0,
                    seconds: 5.0,
                    refill_s: 40.0,
                });
            })
        };
        assert_eq!(stock, time_to_kmh(bottled(), 140.0, &full_throttle()));
        let shot = time_to_kmh(bottled(), 140.0, &button);
        assert!(shot < stock * 0.95, "{shot} vs {stock}");
    }

    #[test]
    fn a_bottle_gives_a_big_engine_more_and_a_small_one_enough() {
        let nitro = NitroSpec {
            engine_share: 0.5,
            torque_nm: 60.0,
            seconds: 4.0,
            refill_s: 40.0,
        };
        let engine = |scale: f32| {
            let mut engine = hatch().spec().engine.clone();
            for at in &mut engine.torque_curve {
                at[1] *= scale;
            }
            engine
        };
        let peak = engine(1.0).peak_nm();
        assert_eq!(nitro.torque_in(&engine(0.5)), 60.0);
        assert!((nitro.torque_in(&engine(2.0)) - peak).abs() < 0.1);
    }

    /// Wheel speeds, rad/s, after pulling away with the left front on ice.
    fn split_road(vehicle: &mut Vehicle) -> [f32; 2] {
        vehicle.set_assists_enabled(false);
        let mut speed = 0.0;
        for _ in 0..240 {
            let velocity = FORWARD * speed;
            let mut contacts = level_contacts(vehicle, velocity);
            contacts[0].grip = 0.15;
            let out = match vehicle.step(&full_throttle(), velocity, &contacts, DT) {
                Ok(out) => out,
                Err(error) => panic!("step failed: {error}"),
            };
            let push: f32 = out.wheels.iter().map(|w| w.force.dot(FORWARD)).sum();
            speed += push / vehicle.spec().mass_kg * DT;
        }
        [vehicle.omega[0], vehicle.omega[1]]
    }

    #[test]
    fn a_limited_slip_differential_feeds_the_wheel_that_grips() {
        let [icy, dry] = split_road(&mut hatch());
        assert!(icy > 3.0 * dry, "open: {icy} and {dry}");
        let [held, fed] = split_road(&mut changed(|spec| spec.front.diff_lock = 0.8));
        assert!(held < 0.7 * icy && fed > 1.4 * dry, "locked: {held}, {fed}");
        // Locked solid it stays calm, without chattering between the wheels.
        let [a, b] = split_road(&mut changed(|spec| spec.front.diff_lock = 1.0));
        assert!((a - b).abs() < 0.8 * a, "{a} and {b}");
    }

    #[test]
    fn camber_helps_in_corners_and_costs_on_the_straight() {
        let leaning = changed(|spec| {
            spec.front.camber_deg = 2.5;
            spec.rear.camber_deg = 2.5;
        });
        let straight = leaning.camber_grip(&[3000.0; 4]);
        assert!(straight.iter().all(|grip| (0.95..1.0).contains(grip)));
        let [inner, outer, ..] = leaning.camber_grip(&[1200.0, 4200.0, 1200.0, 3600.0]);
        assert!(outer > 1.01 && inner < 0.99, "{inner} {outer}");
        assert_eq!(hatch().camber_grip(&[1200.0, 4200.0, 0.0, 0.0]), [1.0; 4]);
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
    fn a_car_left_alone_on_a_slope_stays_there() {
        for grade in [-0.12_f32, 0.12] {
            let mut run = Run::new();
            let idle = Controls::default();
            for _ in 0..(120 * 5) {
                run.tick(&idle);
                run.speed -= 9.81 * grade * DT;
            }
            assert!(
                run.distance.abs() < 0.15,
                "rolled {:.2} m on a slope of {grade}",
                run.distance
            );
            // Off it goes as soon as somebody wants to.
            for _ in 0..(120 * 3) {
                run.tick(&full_throttle());
                run.speed -= 9.81 * grade * DT;
            }
            assert!(run.speed > 4.0, "still at {} m/s", run.speed);
        }
    }

    #[test]
    fn a_car_left_alone_still_coasts() {
        let mut run = Run::new();
        run.speed = 8.0;
        for _ in 0..120 {
            run.tick(&Controls::default());
        }
        assert!(run.speed > 6.0, "down to {} m/s", run.speed);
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
    fn drawn_wheel_stops_at_the_arch_while_the_spring_keeps_pushing() {
        let mut vehicle = hatch();
        let setup = vehicle.wheel_setups()[0];
        assert!(setup.arch_clearance < setup.bump_travel);
        let mut step_at = |rise: f32| {
            let mut contacts = level_contacts(&vehicle, Vec3::ZERO);
            contacts[0].distance -= rise;
            match vehicle.step(&Controls::default(), Vec3::ZERO, &contacts, DT) {
                Ok(_) => vehicle.wheel_poses()[0],
                Err(error) => panic!("{error}"),
            }
        };
        let below = step_at(setup.arch_clearance - 0.01);
        let at_limit = step_at(setup.arch_clearance);
        let beyond = step_at(setup.bump_travel - 0.005);
        let top = setup.rest_center.y + setup.arch_clearance;
        assert!((below.center.y - (top - 0.01)).abs() < 1e-4, "{below:?}");
        assert!((beyond.center.y - top).abs() < 1e-4, "{beyond:?}");
        assert!(beyond.load > at_limit.load && at_limit.load > below.load);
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

    #[test]
    fn steering_assist_countersteers_into_a_slide_and_limits_high_speed_plow() {
        let mut vehicle = hatch();
        // Sliding sideways to the right (+X) at 25 m/s: hands-off steering
        // should automatically counter-steer right (negative angle).
        let slide_v = FORWARD * 25.0 + RIGHT * 8.0;
        let contacts = level_contacts(&vehicle, slide_v);
        let _ = vehicle.step(&Controls::default(), slide_v, &contacts, DT);
        let counter = vehicle.wheel_poses()[0].steer_rad;
        assert!(
            counter < -0.10,
            "expected right counter-steer into a right slide, got {counter:.3} rad"
        );

        // Straight at 30 m/s with full left keyboard lock: assisted wheel angle
        // stays near the tyre grip window instead of saturating to 35 deg.
        let mut assisted_car = hatch();
        let mut raw_car = hatch();
        raw_car.set_assists_enabled(false);
        let fast_v = FORWARD * 30.0;
        let fast_contacts = level_contacts(&assisted_car, fast_v);
        let full_left = Controls {
            steer: 1.0,
            ..Controls::default()
        };
        for _ in 0..120 {
            let _ = assisted_car.step(&full_left, fast_v, &fast_contacts, DT);
            let _ = raw_car.step(&full_left, fast_v, &fast_contacts, DT);
        }
        let assisted_deg = assisted_car.wheel_poses()[0].steer_rad.to_degrees();
        assert!(
            (8.0..15.0).contains(&assisted_deg),
            "assisted high-speed steer {assisted_deg:.1} deg should sit near peak grip"
        );
    }

    #[test]
    fn abs_keeps_wheels_rolling_under_foot_brake_while_handbrake_locks_rear() {
        let mut vehicle = hatch();
        let fast_v = FORWARD * 28.0;
        let contacts = level_contacts(&vehicle, fast_v);
        // Prime wheel spin to match road speed first.
        for _ in 0..60 {
            let _ = vehicle.step(&Controls::default(), fast_v, &contacts, DT);
        }
        // Full foot brake: ABS keeps front wheels spinning above 70% of road speed.
        let slam_brake = Controls {
            brake: 1.0,
            ..Controls::default()
        };
        for _ in 0..30 {
            let _ = vehicle.step(&slam_brake, fast_v, &contacts, DT);
        }
        let front_wheel_v = vehicle.omega[0] * vehicle.wheel_setups()[0].radius;
        assert!(
            front_wheel_v > 19.0,
            "ABS should prevent front lockup at 28 m/s, wheel speed was {front_wheel_v:.1} m/s"
        );

        // Full handbrake: bypasses ABS and locks the rear wheels for slides.
        let pull_handbrake = Controls {
            handbrake: 1.0,
            ..Controls::default()
        };
        for _ in 0..30 {
            let _ = vehicle.step(&pull_handbrake, fast_v, &contacts, DT);
        }
        assert!(
            vehicle.omega[2].abs() < 1.0,
            "handbrake should lock rear wheel, omega was {:.2}",
            vehicle.omega[2]
        );
    }

    #[test]
    fn stability_assist_opposes_excess_oversteer_yaw() {
        let mut assisted = hatch();
        let mut raw = hatch();
        raw.set_assists_enabled(false);
        let speed_v = FORWARD * 32.0;
        // Front sweeping left (-X), rear swinging out right (+X): left oversteer spin.
        let mut contacts = level_contacts(&assisted, speed_v);
        contacts[0].velocity = speed_v - RIGHT * 1.5;
        contacts[1].velocity = speed_v - RIGHT * 1.5;
        contacts[2].velocity = speed_v + RIGHT * 2.5;
        contacts[3].velocity = speed_v + RIGHT * 2.5;

        let out_assisted = match assisted.step(&Controls::default(), speed_v, &contacts, DT) {
            Ok(out) => out,
            Err(error) => panic!("{error}"),
        };
        let out_raw = match raw.step(&Controls::default(), speed_v, &contacts, DT) {
            Ok(out) => out,
            Err(error) => panic!("{error}"),
        };
        let yaw_torque = |out: &StepOutput| -> f32 {
            out.wheels
                .iter()
                .map(|w| w.point.cross(w.force).dot(UP))
                .sum()
        };
        // Restoring clockwise (-Y) yaw moment must be more negative with assists on.
        assert!(
            yaw_torque(&out_assisted) < yaw_torque(&out_raw) - 1000.0,
            "assisted yaw torque {:.0} vs raw {:.0}",
            yaw_torque(&out_assisted),
            yaw_torque(&out_raw)
        );
    }

    #[test]
    fn handbrake_tap_holds_a_slide_on_the_throttle() {
        for kmh in [50.0, 70.0, 90.0] {
            let mut skid = Skid::at_kmh(kmh);
            skid.drive(0.45, &HANDBRAKE_LEFT);
            let into_the_turn = Controls {
                steer: 1.0,
                ..full_throttle()
            };
            for _ in 0..100 {
                skid.tick(&into_the_turn);
                let angle = skid.angle_deg();
                assert!((12.0..60.0).contains(&angle), "{kmh} km/h: {angle:.0} deg");
            }
        }
    }

    #[test]
    fn letting_go_ends_the_slide_without_swinging_to_the_other_side() {
        for kmh in [50.0, 70.0, 90.0] {
            let mut skid = Skid::at_kmh(kmh);
            skid.drive(0.45, &HANDBRAKE_LEFT);
            let mut furthest = 0.0f32;
            for _ in 0..240 {
                skid.tick(&Controls::default());
                furthest = furthest.min(skid.angle_deg());
            }
            assert!(skid.angle_deg().abs() < 3.0, "{:.1} deg", skid.angle_deg());
            assert!(furthest > -8.0, "{kmh} km/h: swung to {furthest:.0} deg");
        }
    }

    #[test]
    fn holding_the_handbrake_turns_the_drift_into_a_spin_turn() {
        let mut skid = Skid::at_kmh(60.0);
        let mut widest = 0.0f32;
        for _ in 0..240 {
            skid.tick(&HANDBRAKE_LEFT);
            if skid.velocity.length() > 1.0 {
                widest = widest.max(skid.angle_deg());
            }
        }
        assert!(widest > 110.0, "only {widest:.0} deg");
    }

    #[test]
    fn slide_mirrors_left_and_right_and_stays_off_below_drift_speed() {
        let right = Controls {
            steer: -1.0,
            ..HANDBRAKE_LEFT
        };
        let (mut a, mut b) = (Skid::at_kmh(60.0), Skid::at_kmh(60.0));
        a.drive(0.6, &HANDBRAKE_LEFT);
        b.drive(0.6, &right);
        assert!((a.angle_deg() + b.angle_deg()).abs() < 0.5);

        let mut parking = Skid::at_kmh(15.0);
        parking.drive(0.5, &HANDBRAKE_LEFT);
        assert_eq!(parking.vehicle.slide_strength(), 0.0);
    }

    #[test]
    fn tyres_rub_only_when_they_let_go() {
        let rubbing = |skid: &Skid| skid.vehicle.wheel_poses().map(|p| p.slide_mps);
        let mut cruising = Skid::at_kmh(60.0);
        cruising.drive(0.5, &Controls::default());
        assert_eq!(rubbing(&cruising), [0.0; WHEEL_COUNT]);

        let mut sliding = Skid::at_kmh(60.0);
        sliding.drive(0.5, &HANDBRAKE_LEFT);
        let [_, _, left, right] = rubbing(&sliding);
        assert!(left > 3.0 && right > 3.0, "{left} {right}");
    }

    #[test]
    fn a_wet_road_tells_a_good_tyre_from_a_bad_one() {
        let side_force = |wet_grip: f32, wet: f32| {
            let mut spec = hatch().spec().clone();
            spec.tire.wet_grip = wet_grip;
            let mut vehicle = Vehicle::new(spec);
            // Sliding sideways enough to use all the grip there is.
            let velocity = FORWARD * 20.0 + Vec3::new(8.0, 0.0, 0.0);
            let contacts = level_contacts(&vehicle, velocity).map(|c| WheelContact {
                grip: 0.7,
                wet,
                ..c
            });
            let mut force = 0.0;
            for _ in 0..60 {
                force = match vehicle.step(&Controls::default(), velocity, &contacts, DT) {
                    Ok(out) => out.wheels.iter().map(|w| w.force.x.abs()).sum(),
                    Err(error) => panic!("step failed: {error}"),
                };
            }
            force
        };
        let stock = side_force(1.0, 1.0);
        assert!(side_force(1.2, 1.0) > stock * 1.1);
        assert!(side_force(0.75, 1.0) < stock * 0.85);
        assert!(
            (side_force(1.2, 0.0) - stock).abs() < 1.0,
            "the road is dry"
        );
    }

    #[test]
    fn a_lowered_body_moves_down_around_the_same_wheels() {
        let stock = hatch();
        let mut spec = stock.spec().clone();
        spec.lowering_m = 0.03;
        let low = Vehicle::new(spec);
        for (a, b) in stock.wheel_setups().iter().zip(low.wheel_setups()) {
            assert!((b.rest_center.y - a.rest_center.y - 0.03).abs() < 1e-5);
            assert!((a.arch_clearance - b.arch_clearance - 0.03).abs() < 1e-5);
        }
        let mut spec = stock.spec().clone();
        spec.lowering_m = 0.2;
        assert!(spec.validate().is_err());
    }

    #[test]
    fn one_end_of_the_body_can_sit_lower_than_the_other() {
        let stock = hatch();
        let mut spec = stock.spec().clone();
        spec.rear.lowering_m = 0.05;
        assert!(spec.validate().is_ok());
        let low = Vehicle::new(spec.clone());
        let rise =
            |i: usize| low.wheel_setups()[i].rest_center.y - stock.wheel_setups()[i].rest_center.y;
        assert!(rise(0).abs() < 1e-5 && (rise(2) - 0.05).abs() < 1e-5);
        spec.rear.lowering_m = 0.2;
        assert!(spec.validate().is_err());
    }

    #[test]
    fn cargo_sinks_the_back_and_softens_the_ride() {
        let empty = hatch().spec().clone();
        let spec = empty.loaded(300.0);
        assert!(spec.validate().is_ok());
        assert!((spec.mass_kg - empty.mass_kg - 300.0).abs() < 0.01);
        assert!(spec.lowering_m > 0.01 && spec.lowering_m < 0.05);
        assert!(spec.center_of_mass[2] > empty.center_of_mass[2] + 0.1);
        // The same springs under more weight.
        let rate = |s: &VehicleSpec, load: f32| load * s.rear.ride_frequency_hz.powi(2);
        let before = rate(&empty, empty.static_wheel_loads().1);
        let after = rate(&spec, spec.static_wheel_loads().1);
        assert!((after / before - 1.0).abs() < 0.001);
        assert_eq!(empty.loaded(0.0).lowering_m, empty.lowering_m);
    }

    #[test]
    fn a_parked_car_revs_without_moving() {
        let mut run = Run::new();
        run.vehicle.park();
        for _ in 0..240 {
            run.tick(&full_throttle());
        }
        assert!(run.speed.abs() < 0.01, "{}", run.speed);
        assert!(run.vehicle.telemetry().rpm > 5000.0);
        assert_eq!(run.vehicle.telemetry().gear, 0);
        run.vehicle.engage();
        for _ in 0..240 {
            run.tick(&full_throttle());
        }
        assert!(run.speed > 3.0, "{}", run.speed);
    }

    #[test]
    fn parking_twice_still_goes_back_to_the_automatic() {
        let mut run = Run::new();
        run.vehicle.park();
        run.vehicle.reset();
        run.vehicle.park();
        run.vehicle.park();
        run.vehicle.engage();
        for _ in 0..1200 {
            run.tick(&full_throttle());
        }
        assert!(run.vehicle.telemetry().gear > 1, "stuck in first");
    }

    #[test]
    fn a_car_put_down_rolling_keeps_its_speed() {
        let mut run = Run::new();
        run.vehicle.roll_at(25.0);
        run.speed = 25.0;
        assert!(run.vehicle.telemetry().gear >= 3);
        for _ in 0..60 {
            run.tick(&Controls::default());
        }
        assert!((23.0..25.5).contains(&run.speed), "{}", run.speed);
    }

    #[test]
    fn pedal_curve_is_gentle_on_light_trigger_pulls_and_builds_faster_at_the_end() {
        let settle_pedal = |trigger: f32| -> f32 {
            let mut vehicle = hatch();
            let v = FORWARD * 15.0;
            let contacts = level_contacts(&vehicle, v);
            let c = Controls {
                throttle: trigger,
                ..Controls::default()
            };
            for _ in 0..40 {
                let _ = vehicle.step(&c, v, &contacts, DT);
            }
            vehicle.telemetry().pedals_throttle
        };
        let t25 = settle_pedal(0.25);
        let t50 = settle_pedal(0.50);
        let t75 = settle_pedal(0.75);
        let t100 = settle_pedal(1.00);
        // Gentle start: 25% trigger delivers well under 25% torque, and each
        // equal quarter of trigger travel adds more torque than the previous one.
        assert!(t25 < 0.16, "25% trigger too aggressive: {t25:.3}");
        let d1 = t25;
        let d2 = t50 - t25;
        let d3 = t75 - t50;
        let d4 = t100 - t75;
        assert!(
            d1 < d2 && d2 < d3 && d3 < d4,
            "expected increasing slope: {d1:.3} < {d2:.3} < {d3:.3} < {d4:.3}"
        );
        assert!(
            (t100 - 1.0).abs() < 1e-3,
            "full trigger must reach 1.0, got {t100}"
        );
    }

    #[test]
    fn high_speed_brake_and_throttle_overlap_cuts_engine_fight_and_lights_lamps() {
        let mut vehicle = hatch();
        let fast_v = FORWARD * 35.0;
        let contacts = level_contacts(&vehicle, fast_v);
        let both = Controls {
            throttle: 1.0,
            brake: 1.0,
            ..Controls::default()
        };
        for _ in 0..40 {
            let _ = vehicle.step(&both, fast_v, &contacts, DT);
        }
        let tel = *vehicle.telemetry();
        assert!(
            tel.pedals_throttle < 0.05,
            "full brake at 126 km/h should override overlapping throttle, got {:.3}",
            tel.pedals_throttle
        );
        assert!(tel.pedals_brake > 0.95, "{tel:?}");
        assert!(tel.brake_light > 0.95, "{tel:?}");
        assert!(!tel.reverse_light, "{tel:?}");
    }
}
