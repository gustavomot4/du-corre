//! `DcCar`: a Godot rigid body driven by the `dc-vehicle` model.
//!
//! Each physics step the node casts one ray per wheel, hands the contacts and
//! the body velocity to the model, applies the forces it returns and poses
//! the wheel nodes. Jolt keeps collisions and the rigid body; the car's
//! behaviour lives in Rust (docs/arquitetura.md, "Física do carro").

use dc_audio::{EngineVoice, Moment, Tread};
use dc_core::frame::{FORWARD, RIGHT, Vec3};
use dc_police::Chaser;
use dc_vehicle::{
    Autopilot, AutopilotTuning, Controls, Damage, Driver, DriverView, Handicap, Hit, Other, Route,
    ShiftMode, SpeedPlan, Vehicle, VehicleSpec, WHEEL_COUNT, WheelContact, WheelPose,
};
use godot::classes::node::PhysicsInterpolationMode;
use godot::classes::rigid_body_3d::{CenterOfMassMode, DampMode, FreezeMode};
use godot::classes::{
    FileAccess, IRigidBody3D, Input, Node3D, Object, PhysicsDirectBodyState3D,
    PhysicsRayQueryParameters3D, RigidBody3D,
};
use godot::prelude::*;

use crate::blow::{MOST_CONTACTS, blows_since};
use crate::garage::DcGarage;
use crate::input;
use crate::traffic::DcTraffic;

/// Built-in car, so the game and the CI run without reading files outside
/// the Godot project.
const DEFAULT_SPEC: &str = include_str!("../../../data/cars/hatch.toml");

/// Wheel nodes the car looks for among its children, in model order.
const WHEEL_NODES: [&str; WHEEL_COUNT] = ["WheelFL", "WheelFR", "WheelRL", "WheelRR"];

/// Optional brake calipers of a detailed body. They follow the wheel's travel
/// and steering but do not spin with the disc.
const CALIPER_NODES: [&str; WHEEL_COUNT] = [
    "Body/CaliperFL",
    "Body/CaliperFR",
    "Body/CaliperRL",
    "Body/CaliperRR",
];

/// Optional flat shadow that grounds the car where the sun does not reach. It
/// lies on the plane through the four tyre contacts, frame of `Body`.
const CONTACT_SHADOW_NODE: &str = "Body/ContactShadow";

/// Height of the contact shadow above the road, m, to avoid z-fighting.
const CONTACT_SHADOW_LIFT_M: f32 = 0.005;

/// Collider metadata key for surface grip (1 = dry asphalt).
pub(crate) const GRIP_META: &str = "dc_grip";

/// Collider metadata key for how rough a surface feels, 0 (smooth asphalt)
/// to 1 (dirt track). Only presentation reads it: camera shake and rumble.
pub(crate) const ROUGHNESS_META: &str = "dc_roughness";

/// How long a hit stays readable by slower, per-frame listeners.
const HIT_HOLD_S: f32 = 0.02;

/// A smooth surface below this grip holds water; at the second value it streams.
const WET_FROM_GRIP: f32 = 0.92;
const WET_FULL_GRIP: f32 = 0.7;

/// Between these roughness values a slippery surface turns from wet to loose
/// (grass, dirt).
const LOOSE_FROM_ROUGHNESS: f32 = 0.3;
const LOOSE_FULL_ROUGHNESS: f32 = 0.5;

/// Time constant of the smoothed body acceleration, s. Long enough to hide
/// the contact noise of a single physics step, short enough for a braking
/// dive to show at once.
const ACCEL_SMOOTHING_S: f32 = 0.08;

/// How a race is driven: braking planned for `pace` 1, m/s², and top speed.
const RACE_BRAKE_MPS2: f32 = 6.5;
const RACE_TOP_MPS: f32 = 190.0 / 3.6;
/// Half the length and the width of a car, for its driver among others, m.
const HALF_M: [f32; 2] = [2.0, 0.86];
/// A gliding car is carried this far above its route, m.
const GLIDE_LIFT_M: f32 = 0.05;

/// Of each blow, what a load does not feel: scraping along a wall, m/s.
const SCRAPE_MPS: f32 = 0.3;

/// How far a wheel with its suspension ruined leans in and points out, rad.
const BENT_CAMBER_RAD: f32 = 0.13;
const BENT_TOE_RAD: f32 = 0.05;

/// What a tyre leaves behind: read by the marks, the smoke and the sound.
#[derive(Debug, Clone, Copy, Default)]
pub struct TyreTrace {
    pub touching: bool,
    /// Contact point in the world.
    pub point: Vector3,
    /// How fast the tread rubs over the ground, m/s. Zero while it grips.
    pub slide_mps: f32,
    /// Normal load over the static load.
    pub load: f32,
    /// Water on the surface, 0..=1.
    pub wet: f32,
    /// Grass or dirt, 0..=1.
    pub loose: f32,
    /// Roughness of the surface, 0..=1.
    pub rough: f32,
}

/// A car that somebody else moves about, as the traffic does with who races in it: what
/// has to be seen and heard of it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shown {
    pub speed_mps: f32,
    /// Front wheels, positive to the left, rad, and how far all have rolled, m.
    pub steer_rad: f32,
    pub rolled_m: f32,
    pub braking: bool,
    pub rpm: f32,
    pub gear: i32,
    pub shifting: bool,
    pub throttle: f32,
    /// Bangs in the exhaust so far.
    pub pops: u32,
}

#[derive(GodotClass)]
#[class(init, base = RigidBody3D)]
pub struct DcCar {
    /// Reads the keyboard and controller. Turn off for scripts, which call
    /// `set_controls`. An autopilot (`follow_route`) overrides both.
    #[export]
    #[init(val = true)]
    player_controlled: bool,
    /// Enables the simcade driving assists configured in the car's TOML.
    #[export]
    #[init(val = true)]
    assists_enabled: bool,
    /// Vehicle TOML (`res://` or absolute path). Empty uses the built-in
    /// hatch.
    #[export]
    spec_path: GString,
    /// Crashes dent the body.
    #[export]
    #[init(val = true)]
    takes_damage: bool,
    /// They also reach the engine and the wheels.
    #[export]
    #[init(val = true)]
    mechanical_damage: bool,
    damage: Damage,
    crashed_mps: f32,
    vehicle: Option<Vehicle>,
    controls: Controls,
    autopilot: Option<Autopilot>,
    /// The car the autopilot leaves room for: see `mind`.
    minded: Option<InstanceId>,
    /// The traffic an autopilot races among: see `race_among`.
    among: Option<Gd<DcTraffic>>,
    /// Drives a police car, before anybody else: see `DcPolice`.
    chaser: Option<Chaser>,
    last_view: Option<DriverView>,
    /// Velocity after the last step, in the world, m/s.
    solved_velocity: Option<Vector3>,
    feel: Feel,
    wheels: [Option<Gd<Node3D>>; WHEEL_COUNT],
    calipers: [Option<Gd<Node3D>>; WHEEL_COUNT],
    contact_shadow: Option<Gd<Node3D>>,
    tyres: [TyreTrace; WHEEL_COUNT],
    /// The same tyres as the ear needs them.
    treads: [Tread; WHEEL_COUNT],
    /// Engine and exhaust to synthesise. Kept apart from the vehicle so that
    /// trying a part on does not restart the sound.
    voice: Option<EngineVoice>,
    /// The car without its cargo, while it carries some.
    unladen: Option<VehicleSpec>,
    /// Waiting for a start: see `hold`.
    held: bool,
    /// Speed while the car slides along its route without physics: see `glide`.
    gliding: Option<f32>,
    /// Moved about from outside, without physics: see `show_as`.
    shown: Option<Shown>,
    /// Pops of the exhaust and hisses of the turbo so far, and how hard the
    /// last of each was. The sound counts them.
    pops: (u32, f32),
    hisses: (u32, f32),
    /// The horn is being pressed, and the headlights are on high beam.
    honking: bool,
    high_beam: bool,
    /// Whose hands are on the wheel, when several people play: see `sit`.
    wheel: input::Wheel,
    /// What the wheels ask the ground, kept from one step to the next.
    wheel_ray: Option<Gd<PhysicsRayQueryParameters3D>>,
    base: Base<RigidBody3D>,
}

#[godot_api]
impl IRigidBody3D for DcCar {
    fn ready(&mut self) {
        input::ensure_actions();
        // motion_blur.gd looks for them by this name.
        self.base_mut().add_to_group("cars");
        let text = if self.spec_path.is_empty() {
            GString::from(DEFAULT_SPEC)
        } else {
            FileAccess::get_file_as_string(&self.spec_path)
        };
        let spec = match VehicleSpec::from_toml(&text.to_string()) {
            Ok(spec) => spec,
            Err(error) => {
                godot_error!("DcCar: {}: {error}", self.describe_spec());
                return;
            }
        };
        self.voice = Some(voice_of(&spec, 0.0));
        self.fit(spec);
        let base = self.base().clone();
        for (slot, name) in self.wheels.iter_mut().zip(WHEEL_NODES) {
            *slot = base
                .get_node_or_null(name)
                .and_then(|n| n.try_cast::<Node3D>().ok());
        }
        self.find_body_parts();
        if self.wheels.iter().any(Option::is_none) {
            godot_warn!("DcCar: missing wheel nodes; expected children {WHEEL_NODES:?}");
        }
        self.pose_wheels();
    }

    fn physics_process(&mut self, delta: f64) {
        if self.vehicle.is_none() || self.shown.is_some() {
            return;
        }
        if let Some(speed) = self.gliding {
            self.glide_on(speed, delta as f32);
            return;
        }
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.set_assists_enabled(self.assists_enabled);
        }
        let view = self.driver_view();
        self.last_view = Some(view);
        let others = self.others();
        let minded = self.minded.and_then(whereabouts);
        let mut controls = if let Some(chaser) = self.chaser.as_mut() {
            chaser.controls(&view, delta as f32)
        } else if let Some(autopilot) = self.autopilot.as_mut() {
            autopilot.mind(minded);
            if let Some(others) = others {
                autopilot.see(others);
            }
            autopilot.controls(&view, delta as f32)
        } else if self.player_controlled {
            let pad = Input::singleton();
            self.honking = pad.is_action_pressed(&self.wheel.horn);
            if pad.is_action_just_pressed(&self.wheel.high_beam) {
                self.high_beam = !self.high_beam;
            }
            if pad.is_action_just_pressed(&self.wheel.reset) {
                self.reset_car();
                return;
            }
            read_player_controls(&self.wheel)
        } else {
            self.controls
        };
        if self.held {
            // The driver may rev the engine, and nothing else.
            controls = Controls {
                throttle: controls.throttle,
                handbrake: 1.0,
                ..Controls::default()
            };
        }
        self.step(&controls, delta as f32);
        // One-shot buttons from `set_controls` count for a single step.
        self.controls.shift_up = false;
        self.controls.shift_down = false;
        self.controls.toggle_shift_mode = false;
    }

    fn integrate_forces(&mut self, state: Option<Gd<PhysicsDirectBodyState3D>>) {
        let Some(state) = state else {
            return;
        };
        let velocity = state.get_linear_velocity();
        let before = self.solved_velocity.replace(velocity).unwrap_or(velocity);
        let moved = self.gliding.is_some() || self.shown.is_some();
        if self.takes_damage && !moved && state.get_contact_count() > 0 {
            self.feel_hits(&state, before);
        }
    }
}

#[godot_api]
impl DcCar {
    /// The state of the car changed; see `damage_report`. `crash` is false when
    /// it was only repaired or put back as it was.
    #[signal]
    fn damaged(crash: bool);

    /// The body touched something hard at `at`, which pushes towards `push`, both
    /// in the world. It took `speed` m/s off the car and slid by at `slide` m/s.
    #[signal]
    fn struck(at: Vector3, push: Vector3, speed: f64, slide: f64);

    /// Fuel burnt in the exhaust pipe, 0..1: time for a flame.
    #[signal]
    fn popped(force: f64);

    /// A blow at `point`, pushing towards `push`, both in the car's frame, that
    /// takes `speed` m/s off the car. For scripts and tests: real crashes come
    /// from the physics.
    #[func]
    fn take_hit(&mut self, point: Vector3, push: Vector3, speed: f64) {
        self.bear(&[Hit {
            point: to_core(point),
            half: Vec3::ZERO,
            push: to_core(push.normalized_or_zero()),
            speed_mps: speed as f32,
            scrape_mps: 0.0,
        }]);
    }

    /// What is wrong with the car. `engine` and each of `wheels` go from 0, as
    /// new, to 1. `lamps_out` runs front left, front right, rear left and rear
    /// right; `lost` left mirror, right mirror, front plate and rear plate.
    /// `cracks` has windscreen, rear window, left and right doors: where they
    /// start, with w = 1 if the glass is broken.
    #[func]
    fn damage_report(&self) -> VarDictionary {
        let damage = &self.damage;
        let flags =
            |on: &[bool]| -> PackedInt32Array { on.iter().map(|f| i32::from(*f)).collect() };
        let cracks: PackedVector4Array = (0..4)
            .map(|pane| {
                damage
                    .crack(pane)
                    .map_or(Vector4::ZERO, |at| Vector4::new(at.x, at.y, at.z, 1.0))
            })
            .collect();
        vdict! {
            "engine" => damage.engine(),
            "wheels" => &PackedFloat32Array::from(damage.wheels()),
            "lamps_out" => &flags(&damage.lamps_out()),
            "lost" => &flags(&damage.lost()),
            "cracks" => &cracks,
            "mechanical" => damage.mechanical(),
            "bodywork" => damage.bodywork(),
        }
    }

    /// How far the body has moved at a point of the car, m.
    #[func]
    fn damage_shift(&self, point: Vector3) -> Vector3 {
        to_godot(self.damage.shift_at(to_core(point)))
    }

    /// What crashes may do from now on: dent the body, and also reach the engine
    /// and the wheels. Without the second, what they already suffered stops
    /// counting while driving.
    #[func]
    fn set_damage_mode(&mut self, dents: bool, mechanical: bool) {
        self.takes_damage = dents;
        self.mechanical_damage = mechanical;
        let handicap = self.handicap();
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.set_handicap(handicap);
        }
    }

    /// Looks again for what follows the wheels inside `Body`. Call it after changing
    /// the meshes there.
    #[func]
    fn find_body_parts(&mut self) {
        let base = self.base().clone();
        let find = |name: &str| base.get_node_or_null(name)?.try_cast::<Node3D>().ok();
        self.calipers = CALIPER_NODES.map(find);
        self.contact_shadow = find(CONTACT_SHADOW_NODE);
    }

    /// As good as new.
    #[func]
    fn repair(&mut self) {
        self.set_damage(Damage::default());
    }

    /// Hands the wheel to one of the people at this computer: `keys`, `pad0`, `pad1`...
    /// or empty for whoever plays alone. Their other actions are called the same way,
    /// as in `dc_camera@pad1`. False for a seat there is no such thing as.
    #[func]
    fn sit(&mut self, seat: GString) -> bool {
        let seat = seat.to_string();
        let known = input::ensure_seat(&seat);
        if known {
            self.wheel = input::Wheel::of(&seat);
        } else {
            godot_error!("DcCar: there is no seat called {seat}");
        }
        known
    }

    /// Controls for AI and tests (ignored while `player_controlled`).
    #[func]
    fn set_controls(&mut self, throttle: f64, brake: f64, steer: f64, handbrake: f64) {
        self.controls = Controls {
            throttle: throttle as f32,
            brake: brake as f32,
            steer: steer as f32,
            handbrake: handbrake as f32,
            ..self.controls
        };
    }

    /// Hands the car to the autopilot along `points` (global positions, in
    /// driving order). A closed route loops back to its first point; an open
    /// one ends with the car held still. Returns false if the route is
    /// unusable or the car has not loaded.
    #[func]
    fn follow_route(&mut self, points: PackedVector3Array, closed: bool) -> bool {
        self.drive_along(&points, closed, SpeedPlan::default())
    }

    /// Like `follow_route`, in a hurry: `pace` 1 is as fast as `follow_route`
    /// takes bends, and `grip` is what the weather leaves of the road's.
    #[func]
    fn race_route(&mut self, points: PackedVector3Array, pace: f64, grip: f64) -> bool {
        self.drive_along(&points, false, in_a_hurry(pace * grip))
    }

    /// The same round and round a closed track.
    #[func]
    fn race_laps(&mut self, points: PackedVector3Array, pace: f64, grip: f64) -> bool {
        self.drive_along(&points, true, in_a_hurry(pace * grip))
    }

    /// Like `race_route`, on a street with traffic: it finds its way between the cars.
    /// `room` has, for each point, how far from it the middle of the car may go, to the
    /// left in x and to the right in y, m.
    #[func]
    fn race_among(
        &mut self,
        traffic: Gd<DcTraffic>,
        points: PackedVector3Array,
        room: PackedVector2Array,
        pace: f64,
        grip: f64,
    ) -> bool {
        if !self.drive_along(&points, false, in_a_hurry(pace * grip)) {
            return false;
        }
        let Some(autopilot) = self.autopilot.as_mut() else {
            return false;
        };
        let mut gone = 0.0;
        let mut last = None;
        let mut widths = Vec::with_capacity(room.len());
        for (at, room) in points.as_slice().iter().zip(room.as_slice()) {
            gone += last.map_or(0.0, |last: Vector3| last.distance_to(*at));
            last = Some(*at);
            widths.push((gone, [room.x, room.y]));
        }
        autopilot.race_among(HALF_M, widths);
        self.among = Some(traffic);
        true
    }

    /// The autopilot leaves room for this car from now on, instead of leaning on it.
    #[func]
    fn mind(&mut self, other: Gd<RigidBody3D>) {
        self.minded = Some(other.instance_id());
    }

    /// Where the car is along its route, m (-1 without one).
    #[func]
    fn route_distance(&self) -> f64 {
        self.autopilot
            .as_ref()
            .and_then(Autopilot::distance)
            .map_or(-1.0, f64::from)
    }

    /// Puts cargo in the boot, or takes it out with zero. The car starts again
    /// from rest, so call it with the car stopped.
    #[func]
    fn carry(&mut self, kg: f64) {
        let current = || self.vehicle.as_ref().map(|v| v.spec().clone());
        let Some(empty) = self.unladen.clone().or_else(current) else {
            return;
        };
        if kg > 0.0 {
            let loaded = empty.loaded(kg as f32);
            self.fit(loaded);
            self.unladen = Some(empty);
        } else if self.unladen.is_some() {
            self.fit(empty);
        }
    }

    /// Caps the autopilot's speed between two distances along its route.
    #[func]
    fn limit_route_speed(&mut self, start_m: f64, end_m: f64, kmh: f64) -> bool {
        self.autopilot.as_mut().is_some_and(|a| {
            a.limit_speed(start_m as f32, end_m as f32, (kmh / 3.6) as f32)
                .is_ok()
        })
    }

    /// Gives the car back to the player or to `set_controls`.
    #[func]
    fn stop_autopilot(&mut self) {
        self.autopilot = None;
    }

    #[func]
    fn has_autopilot(&self) -> bool {
        self.autopilot.is_some()
    }

    /// Length of the autopilot's route, m (0 without one).
    #[func]
    fn route_length(&self) -> f64 {
        self.autopilot
            .as_ref()
            .map_or(0.0, |a| f64::from(a.route().length()))
    }

    /// Distance along the route nearest to a global point, m (-1 without a
    /// route).
    #[func]
    fn route_distance_of(&self, point: Vector3) -> f64 {
        self.autopilot.as_ref().map_or(-1.0, |a| {
            f64::from(a.route().closest_distance(to_core(point), None))
        })
    }

    /// Distance driven along the route since the autopilot took over, m. A
    /// full lap of a closed route equals `route_length`.
    #[func]
    fn route_progress(&self) -> f64 {
        self.autopilot
            .as_ref()
            .map_or(0.0, |a| f64::from(a.progress()))
    }

    /// Horizontal distance from the car to its route, m.
    #[func]
    fn route_offset(&self) -> f64 {
        match (self.autopilot.as_ref(), self.last_view.as_ref()) {
            (Some(a), Some(view)) => f64::from(a.off_route(view)),
            _ => 0.0,
        }
    }

    /// True once an open route is finished and the car stands still.
    #[func]
    fn route_arrived(&self) -> bool {
        match (self.autopilot.as_ref(), self.last_view.as_ref()) {
            (Some(a), Some(view)) => a.arrived(view),
            _ => false,
        }
    }

    /// Puts on everything a garage has for this car. It starts again from rest,
    /// so call it with the car parked.
    #[func]
    fn wear(&mut self, garage: Gd<DcGarage>) -> bool {
        let Some((spec, noise)) = garage.bind().car() else {
            return false;
        };
        let damage = garage.bind().damage().cloned().unwrap_or_default();
        self.voice = Some(voice_of(&spec, noise));
        self.fit(spec);
        self.set_damage(damage);
        true
    }

    /// Puts another car of the garage in the place of this one, to be looked at.
    #[func]
    fn try_car(&mut self, garage: Gd<DcGarage>, car: GString) -> bool {
        let Some((spec, noise, damage)) = garage.bind().car_of(&car.to_string()) else {
            return false;
        };
        self.voice = Some(voice_of(&spec, noise));
        self.fit(spec);
        self.set_damage(damage);
        true
    }

    /// Like `wear`, with `part` in `slot` instead of what is there (empty for
    /// the original). The engine keeps its sound until the part is bought.
    #[func]
    fn try_on(&mut self, garage: Gd<DcGarage>, slot: GString, part: GString) -> bool {
        let Some(spec) = garage.bind().car_with(&slot, &part) else {
            return false;
        };
        self.fit(spec);
        true
    }

    /// Leaves the car in neutral, so that the throttle only revs the engine.
    /// `reset_car` puts it back in gear.
    #[func]
    fn park(&mut self) {
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.park();
        }
    }

    /// Keeps the car on the grid, in neutral, until called with false: then it
    /// is in first gear and off it goes.
    #[func]
    fn hold(&mut self, on: bool) {
        self.held = on;
        if let Some(vehicle) = self.vehicle.as_mut() {
            if on {
                vehicle.park();
            } else {
                vehicle.engage();
            }
        }
    }

    /// While `on`, a car on autopilot follows its route at the planned speed
    /// without touching the ground, for where the ground is not loaded. Off, it
    /// is put down rolling. Does nothing without a route.
    #[func]
    fn glide(&mut self, on: bool) {
        if on == self.gliding.is_some() || self.autopilot.is_none() {
            return;
        }
        let speed = self.base().get_linear_velocity().length();
        let rolling = self.gliding.take();
        if on {
            self.gliding = Some(speed);
            let mut base = self.base_mut();
            base.set_freeze_mode(FreezeMode::KINEMATIC);
            base.set_freeze_enabled(true);
            return;
        }
        let speed = rolling.unwrap_or(0.0);
        let forward = -self.base().get_global_transform().basis.col_c();
        let mut base = self.base_mut();
        base.set_freeze_enabled(false);
        base.set_linear_velocity(forward * speed);
        base.set_angular_velocity(Vector3::ZERO);
        drop(base);
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.roll_at(speed);
        }
        self.feel = Feel::default();
        self.solved_velocity = None;
    }

    #[func]
    fn is_gliding(&self) -> bool {
        self.gliding.is_some()
    }

    /// Requests a gear change on the next step: +1 up, -1 down.
    #[func]
    fn shift(&mut self, direction: i64) {
        self.controls.shift_up = direction > 0;
        self.controls.shift_down = direction < 0;
    }

    /// Puts the car back on its wheels where it is, stopped, facing the way it
    /// was heading.
    #[func]
    fn reset_car(&mut self) {
        let transform = self.base().get_global_transform();
        let forward = -transform.basis.col_c();
        let heading = (-forward.x).atan2(-forward.z);
        let basis = Basis::from_euler(EulerOrder::YXZ, Vector3::new(0.0, heading, 0.0));
        let origin = transform.origin + Vector3::UP * 0.5;
        let mut base = self.base_mut();
        base.set_global_transform(Transform3D::new(basis, origin));
        base.set_linear_velocity(Vector3::ZERO);
        base.set_angular_velocity(Vector3::ZERO);
        // A teleport, not motion: do not blend from the old pose.
        base.reset_physics_interpolation();
        drop(base);
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.reset();
        }
        // The teleport's jump in velocity is not something the driver felt.
        self.feel = Feel::default();
        self.solved_velocity = None;
    }

    /// Forward speed in km/h, negative when reversing.
    #[func]
    fn speed_kmh(&self) -> f64 {
        if let Some(shown) = &self.shown {
            return f64::from(shown.speed_mps * 3.6);
        }
        self.telemetry()
            .map_or(0.0, |t| f64::from(t.forward_speed * 3.6))
    }

    #[func]
    fn rpm(&self) -> f64 {
        if let Some(shown) = &self.shown {
            return f64::from(shown.rpm);
        }
        self.telemetry().map_or(0.0, |t| f64::from(t.rpm))
    }

    /// Engine speed where the limiter cuts, from the car's spec. 0 before the
    /// spec is loaded.
    #[func]
    fn redline_rpm(&self) -> f64 {
        self.vehicle
            .as_ref()
            .map_or(0.0, |v| f64::from(v.spec().engine.redline_rpm))
    }

    /// Current gear: -1 reverse, 0 neutral, 1.. forward.
    #[func]
    fn gear(&self) -> i64 {
        self.telemetry().map_or(0, |t| i64::from(t.gear))
    }

    /// Gear as shown to the player: R, N, 1, 2...
    #[func]
    fn gear_label(&self) -> GString {
        match self.gear() {
            g if g < 0 => "R".into(),
            0 => "N".into(),
            g => GString::from(g.to_string().as_str()),
        }
    }

    #[func]
    fn is_automatic(&self) -> bool {
        self.telemetry()
            .is_none_or(|t| t.mode == ShiftMode::Automatic)
    }

    /// Wheels touching the ground.
    #[func]
    fn wheels_in_contact(&self) -> i64 {
        self.vehicle.as_ref().map_or(0, |v| {
            v.wheel_poses().iter().filter(|p| p.in_contact).count() as i64
        })
    }

    /// Highest tyre slip over the grip peak (above 1 a tyre is sliding).
    #[func]
    fn max_slip(&self) -> f64 {
        self.vehicle.as_ref().map_or(0.0, |v| {
            f64::from(v.wheel_poses().iter().map(|p| p.slip).fold(0.0, f32::max))
        })
    }

    /// Whether a tyre (0 to 3: front left, front right, rear left, rear right)
    /// is on the ground.
    #[func]
    fn tyre_touching(&self, wheel: i64) -> bool {
        self.tyre(wheel).touching
    }

    /// Where the tyre meets the ground, in the world.
    #[func]
    fn tyre_point(&self, wheel: i64) -> Vector3 {
        self.tyre(wheel).point
    }

    /// How fast the tread rubs over the ground, m/s. Zero while it grips.
    #[func]
    fn tyre_slide(&self, wheel: i64) -> f64 {
        f64::from(self.tyre(wheel).slide_mps)
    }

    /// Load on the tyre over its load at rest.
    #[func]
    fn tyre_load(&self, wheel: i64) -> f64 {
        f64::from(self.tyre(wheel).load)
    }

    /// Water under the tyre, 0..1, from the surface's grip.
    #[func]
    fn tyre_wet(&self, wheel: i64) -> f64 {
        f64::from(self.tyre(wheel).wet)
    }

    /// Grass or dirt under the tyre, 0..1, from the surface's roughness.
    #[func]
    fn tyre_loose(&self, wheel: i64) -> f64 {
        f64::from(self.tyre(wheel).loose)
    }

    /// Body acceleration in the car's frame (x right, y up, z back), m/s²,
    /// smoothed over a few steps. Hard braking reads as positive z.
    #[func]
    fn acceleration(&self) -> Vector3 {
        self.feel.smooth
    }

    /// How much the body's acceleration jumps away from the smoothed value,
    /// m/s²: kerbs, bumps, landings and hits.
    #[func]
    fn jolt(&self) -> f64 {
        f64::from(self.feel.jolt)
    }

    /// Mean roughness of the surfaces under the grounded wheels, 0..1.
    #[func]
    fn surface_roughness(&self) -> f64 {
        f64::from(self.feel.roughness)
    }

    /// Effective throttle after trigger shaping and brake override, 0..1.
    #[func]
    fn throttle_pedal(&self) -> f64 {
        self.telemetry()
            .map_or(0.0, |t| f64::from(t.pedals_throttle))
    }

    /// Effective foot brake after trigger shaping, 0..1.
    #[func]
    fn brake_pedal(&self) -> f64 {
        self.telemetry().map_or(0.0, |t| f64::from(t.pedals_brake))
    }

    /// Angle of the front wheels, radians, positive to the left.
    #[func]
    fn steer_angle(&self) -> f64 {
        self.telemetry().map_or(0.0, |t| f64::from(t.steer_rad))
    }

    /// How far the handbrake lever is up, 0..1.
    #[func]
    fn handbrake_lever(&self) -> f64 {
        self.telemetry().map_or(0.0, |t| f64::from(t.handbrake))
    }

    /// Brake light intensity, 0..1.
    #[func]
    fn brake_light(&self) -> f64 {
        if let Some(shown) = &self.shown {
            return if shown.braking { 1.0 } else { 0.0 };
        }
        self.telemetry().map_or(0.0, |t| f64::from(t.brake_light))
    }

    /// True while reverse gear is engaged.
    #[func]
    fn reverse_light(&self) -> bool {
        self.telemetry().is_some_and(|t| t.reverse_light)
    }

    /// Presses or lets go of the horn. The player's own button rules while the
    /// car is `player_controlled`.
    #[func]
    fn has_turbo(&self) -> bool {
        self.sheet().is_some_and(|spec| spec.turbo.is_some())
    }

    /// Pressure of the turbo, 0..1 of its full one.
    #[func]
    fn boost(&self) -> f64 {
        self.telemetry().map_or(0.0, |t| f64::from(t.boost))
    }

    /// Full pressure of the turbo, bar; 0 without one.
    #[func]
    fn boost_bar(&self) -> f64 {
        let turbo = self.sheet().and_then(|spec| spec.turbo);
        turbo.map_or(0.0, |turbo| f64::from(turbo.peak_bar))
    }

    #[func]
    fn has_nitro(&self) -> bool {
        self.sheet().is_some_and(|spec| spec.nitro.is_some())
    }

    /// What is left in the bottle, 0..1.
    #[func]
    fn nitro_left(&self) -> f64 {
        self.telemetry().map_or(0.0, |t| f64::from(t.bottle))
    }

    /// How hard the nitrous is flowing, 0..1.
    #[func]
    fn nitro_flow(&self) -> f64 {
        self.telemetry().map_or(0.0, |t| f64::from(t.nitro))
    }

    /// The button of the nitrous, for scripts.
    #[func]
    fn squeeze(&mut self, on: bool) {
        self.controls.nitro = on;
    }

    #[func]
    fn honk(&mut self, on: bool) {
        self.honking = on;
    }

    #[func]
    pub fn is_honking(&self) -> bool {
        self.honking
    }

    /// Changes between high and low beam.
    #[func]
    fn raise_beam(&mut self, high: bool) {
        self.high_beam = high;
    }

    #[func]
    pub fn is_high_beam(&self) -> bool {
        self.high_beam
    }

    /// True once the vehicle data loaded and the car is simulating.
    #[func]
    fn is_ready_to_drive(&self) -> bool {
        self.vehicle.is_some()
    }
}

impl DcCar {
    /// What the car's sound needs each frame. `None` before the spec loads.
    pub fn sound_state(&self) -> Option<Moment> {
        let vehicle = self.vehicle.as_ref()?;
        let telemetry = vehicle.telemetry();
        let spec = vehicle.spec();
        if let Some(shown) = &self.shown {
            let rolls = Tread {
                touching: true,
                load: 1.0,
                ..Tread::default()
            };
            return Some(Moment {
                rpm: shown.rpm,
                idle_rpm: spec.engine.idle_rpm,
                redline_rpm: spec.engine.redline_rpm,
                throttle: shown.throttle,
                brake: 0.0,
                abs: 0.0,
                gear: shown.gear,
                shifting: shown.shifting,
                speed_mps: shown.speed_mps,
                bump: 0.0,
                crash: 0.0,
                treads: [rolls; WHEEL_COUNT],
                horn: self.honking,
                boost: 0.0,
                nitro: 0.0,
                pops: self.pops,
                hisses: self.hisses,
            });
        }
        Some(Moment {
            rpm: telemetry.rpm,
            idle_rpm: spec.engine.idle_rpm,
            redline_rpm: spec.engine.redline_rpm,
            throttle: telemetry.pedals_throttle,
            brake: telemetry.pedals_brake,
            abs: if vehicle.assists_enabled() {
                spec.assists.abs
            } else {
                0.0
            },
            gear: telemetry.gear,
            shifting: telemetry.shifting,
            speed_mps: telemetry.forward_speed,
            bump: self.feel.bump,
            crash: self.feel.crash,
            treads: self.treads,
            horn: self.honking,
            boost: telemetry.boost,
            nitro: telemetry.nitro,
            pops: self.pops,
            hisses: self.hisses,
        })
    }

    /// The engine as the synthesis wants it, from the car's spec.
    pub fn engine_voice(&self) -> Option<EngineVoice> {
        self.voice.clone()
    }

    pub fn damage(&self) -> &Damage {
        &self.damage
    }

    fn sheet(&self) -> Option<&VehicleSpec> {
        self.vehicle.as_ref().map(Vehicle::spec)
    }

    fn set_damage(&mut self, damage: Damage) {
        if damage == self.damage {
            return;
        }
        self.damage = damage;
        self.suffer(false);
    }

    /// Lets the damage act on the driving and tells who draws it.
    fn suffer(&mut self, crash: bool) {
        let handicap = self.handicap();
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.set_handicap(handicap);
        }
        self.signals().damaged().emit(crash);
    }

    fn handicap(&self) -> Handicap {
        if self.mechanical_damage {
            self.damage.handicap()
        } else {
            Handicap::NONE
        }
    }

    fn bear(&mut self, hits: &[Hit]) {
        let only_looks = !self.mechanical_damage;
        let mut marked = false;
        for hit in hits {
            self.crashed_mps += (hit.speed_mps - SCRAPE_MPS).max(0.0);
            if let Some(car) = self.vehicle.as_ref().map(Vehicle::spec) {
                marked |= self.damage.take(hit, car, only_looks);
            }
            let place = self.base().get_global_transform();
            let at = place * to_godot(hit.point);
            let push = place.basis * to_godot(hit.push);
            let (speed, slide) = (f64::from(hit.speed_mps), f64::from(hit.scrape_mps));
            self.signals().struck().emit(at, push, speed, slide);
        }
        if marked {
            self.suffer(true);
        }
    }

    /// Lets this step's blows do their damage.
    /// `before` is the velocity a step ago, in the world.
    fn feel_hits(&mut self, state: &Gd<PhysicsDirectBodyState3D>, before: Vector3) {
        let mass = self.base().get_mass();
        let hits: Vec<Hit> = blows_since(state, mass, before)
            .iter()
            .map(|blow| Hit {
                point: to_core(blow.middle()),
                half: to_core((blow.high - blow.low) * 0.5),
                push: to_core(blow.push),
                speed_mps: blow.speed,
                scrape_mps: blow.slide,
            })
            .collect();
        if !hits.is_empty() {
            self.bear(&hits);
        }
    }

    pub fn tyres(&self) -> &[TyreTrace; WHEEL_COUNT] {
        &self.tyres
    }

    fn tyre(&self, wheel: i64) -> TyreTrace {
        usize::try_from(wheel)
            .ok()
            .and_then(|i| self.tyres.get(i).copied())
            .unwrap_or_default()
    }

    fn describe_spec(&self) -> String {
        if self.spec_path.is_empty() {
            "built-in hatch".to_owned()
        } else {
            self.spec_path.to_string()
        }
    }

    fn telemetry(&self) -> Option<&dc_vehicle::Telemetry> {
        self.vehicle.as_ref().map(Vehicle::telemetry)
    }

    fn glide_on(&mut self, speed: f32, delta: f32) {
        let Some(pilot) = self.autopilot.as_mut() else {
            self.gliding = None;
            self.base_mut().set_freeze_enabled(false);
            return;
        };
        let (at, facing, speed) = pilot.glide(speed, delta);
        self.gliding = Some(speed);
        let facing = to_godot(facing);
        let basis = if facing.length_squared() > 0.5 {
            Basis::looking_at(facing)
        } else {
            self.base().get_global_transform().basis
        };
        let origin = to_godot(at) + Vector3::UP * GLIDE_LIFT_M;
        self.base_mut()
            .set_global_transform(Transform3D::new(basis, origin));
        self.last_view = Some(self.driver_view());
    }

    fn driver_view(&self) -> DriverView {
        let transform = self.base().get_global_transform();
        DriverView {
            position: to_core(transform.origin),
            forward: to_core(-transform.basis.col_c()),
            right: to_core(transform.basis.col_a()),
            velocity: to_core(self.base().get_linear_velocity()),
        }
    }

    /// Whether the car has loaded.
    pub fn is_ready(&self) -> bool {
        self.vehicle.is_some()
    }

    /// The driver of a police car. The first call puts it at the wheel.
    pub fn chaser(&mut self) -> Option<&mut Chaser> {
        let spec = self.vehicle.as_ref()?.spec();
        Some(self.chaser.get_or_insert_with(|| Chaser::new(spec)))
    }

    /// Puts the car on the road at `at`, already going at `speed_mps`.
    pub fn launch(&mut self, at: Transform3D, speed_mps: f32) {
        let velocity = -at.basis.col_c() * speed_mps;
        let mut base = self.base_mut();
        base.set_global_transform(at);
        base.set_linear_velocity(velocity);
        base.set_angular_velocity(Vector3::ZERO);
        base.reset_physics_interpolation();
        drop(base);
        if let Some(vehicle) = self.vehicle.as_mut() {
            vehicle.roll_at(speed_mps);
        }
        self.feel = Feel::default();
        self.solved_velocity = None;
    }

    /// Somebody else moves the car from now on, and it does not even touch the ground:
    /// it stands at `at`, on its wheels, looks and sounds as told, and touches nothing.
    pub fn show_as(&mut self, at: Transform3D, now: Shown) {
        let was = self.shown.replace(now);
        if was.is_none() {
            let mut base = self.base_mut();
            base.set_freeze_mode(FreezeMode::KINEMATIC);
            base.set_freeze_enabled(true);
            base.set_physics_interpolation_mode(PhysicsInterpolationMode::OFF);
            // Whoever moves it knows what it runs into, and has a body for that.
            base.set_collision_layer(0);
            base.set_collision_mask(0);
            drop(base);
            self.feel = Feel::default();
        }
        let Some(vehicle) = self.vehicle.as_mut() else {
            return;
        };
        let stands = vehicle.stand_as(now.steer_rad, now.rolled_m);
        let at = at.translated_local(Vector3::UP * stands);
        self.base_mut().set_global_transform(at);
        self.pose_wheels();
        if was.is_some_and(|was| was.pops != now.pops) {
            self.pops = (self.pops.0.wrapping_add(1), 0.8);
            self.signals().popped().emit(0.8);
        }
    }

    /// The car drives itself again, from where it is and as fast as it was going.
    pub fn let_drive(&mut self) {
        let Some(shown) = self.shown.take() else {
            return;
        };
        let at = self.base().get_global_transform();
        let mut base = self.base_mut();
        base.set_physics_interpolation_mode(PhysicsInterpolationMode::INHERIT);
        base.set_freeze_enabled(false);
        drop(base);
        self.launch(at, shown.speed_mps);
    }

    pub fn is_shown(&self) -> bool {
        self.shown.is_some()
    }

    /// Where the others on the road are, for an autopilot that races among them.
    fn others(&self) -> Option<Vec<Other>> {
        if !self.autopilot.as_ref()?.is_among() {
            return None;
        }
        let seen = self.among.as_ref().filter(|t| t.is_instance_valid())?;
        let at = self.base().get_global_position();
        Some(seen.bind().others_near(at, self.base().instance_id()))
    }

    /// What the cargo feels: horizontal acceleration and roughness, m/s².
    pub fn ride(&self) -> (f32, f32) {
        let a = self.feel.smooth;
        (a.x.hypot(a.z), self.feel.jolt)
    }

    /// Speed all the crashes so far took from the car, m/s.
    pub fn crashed_mps(&self) -> f32 {
        self.crashed_mps
    }

    fn drive_along(&mut self, points: &PackedVector3Array, closed: bool, plan: SpeedPlan) -> bool {
        let Some(vehicle) = self.vehicle.as_ref() else {
            return false;
        };
        let points: Vec<Vec3> = points.as_slice().iter().map(|&p| to_core(p)).collect();
        match Route::new(&points, closed, plan) {
            Ok(route) => {
                self.autopilot = Some(Autopilot::new(
                    route,
                    vehicle.spec(),
                    AutopilotTuning::default(),
                ));
                true
            }
            Err(error) => {
                godot_error!("DcCar: unusable route: {error}");
                false
            }
        }
    }

    /// Turns this body into the car of `spec`, at rest.
    fn fit(&mut self, spec: VehicleSpec) {
        self.configure_body(&spec);
        self.autopilot = None;
        self.chaser = None;
        self.unladen = None;
        let mut vehicle = Vehicle::new(spec);
        vehicle.set_assists_enabled(self.assists_enabled);
        vehicle.set_handicap(self.handicap());
        self.vehicle = Some(vehicle);
        self.pose_wheels();
    }

    fn configure_body(&mut self, spec: &VehicleSpec) {
        let com = to_godot(spec.center_of_mass());
        let [ix, iy, iz] = spec.inertia_kg_m2;
        let mut base = self.base_mut();
        base.set_mass(spec.mass_kg);
        base.set_center_of_mass_mode(CenterOfMassMode::CUSTOM);
        base.set_center_of_mass(com);
        base.set_inertia(Vector3::new(ix, iy, iz));
        // A parked car must keep reacting to its springs and to hits.
        base.set_can_sleep(false);
        base.set_max_contacts_reported(MOST_CONTACTS);
        // The model already has drag and rolling resistance; Godot's default
        // damping would act as a hidden brake on top of them.
        base.set_linear_damp_mode(DampMode::REPLACE);
        base.set_linear_damp(0.0);
        base.set_angular_damp_mode(DampMode::REPLACE);
        base.set_angular_damp(0.0);
    }

    fn step(&mut self, controls: &Controls, dt_s: f32) {
        let transform = self.base().get_global_transform();
        let basis = transform.basis;
        let to_local = basis.transposed();
        let linear = self.base().get_linear_velocity();
        let angular = self.base().get_angular_velocity();
        let Some(vehicle) = self.vehicle.as_ref() else {
            return;
        };
        let com_global = transform * to_godot(vehicle.spec().center_of_mass());
        let rays = vehicle.wheel_rays();

        let Some(mut space) = self
            .base()
            .get_world_3d()
            .and_then(|world| world.get_direct_space_state())
        else {
            return;
        };
        let query = self.wheel_ray.take().or_else(|| {
            let mut exclude = Array::<Rid>::new();
            exclude.push(self.base().get_rid());
            let mut query = PhysicsRayQueryParameters3D::new_gd();
            query.set_exclude(&exclude);
            // Wheels roll on the ground, not up the bonnet of another car.
            query.set_collision_mask(crate::traffic::GROUND_LAYER);
            Some(query)
        });
        let Some(mut query) = query else {
            return;
        };

        let down = -basis.col_b();
        let mut contacts = [WheelContact::AIRBORNE; WHEEL_COUNT];
        let mut roughness = (0.0, 0.0);
        let mut tyres = [TyreTrace::default(); WHEEL_COUNT];
        for ((contact, tyre), ray) in contacts.iter_mut().zip(&mut tyres).zip(rays) {
            let from = transform * to_godot(ray.origin);
            let to = from + down * ray.length;
            query.set_from(from);
            query.set_to(to);
            let hit = space.intersect_ray(&query);
            let Some(position) = hit.get("position").and_then(|v| v.try_to::<Vector3>().ok())
            else {
                continue;
            };
            let point_velocity = linear + angular.cross(position - com_global);
            let collider = hit
                .get("collider")
                .and_then(|v| v.try_to::<Gd<Object>>().ok());
            let rough = collider
                .as_ref()
                .map_or(0.0, |c| meta_f32(c, ROUGHNESS_META, 0.0));
            let grip = collider
                .as_ref()
                .map_or(1.0, |c| meta_f32(c, GRIP_META, 1.0));
            roughness.0 += rough;
            roughness.1 += 1.0;
            *tyre = TyreTrace::on_ground(position, grip, rough);
            *contact = WheelContact {
                hit: true,
                distance: (position - from).length(),
                velocity: to_core(to_local * point_velocity),
                grip,
                wet: tyre.wet,
            };
        }
        self.wheel_ray = Some(query);
        self.feel.update(
            to_local * linear,
            if roughness.1 > 0.0 {
                roughness.0 / roughness.1
            } else {
                0.0
            },
            dt_s,
        );

        let body_velocity = to_core(to_local * linear);
        let Some(vehicle) = self.vehicle.as_mut() else {
            return;
        };
        let turned = vehicle.wheel_poses().map(|pose| pose.spin_rad);
        let output = match vehicle.step(controls, body_velocity, &contacts, dt_s) {
            Ok(output) => output,
            Err(error) => {
                godot_error!("DcCar: step rejected: {error}");
                return;
            }
        };

        for ((tyre, pose), wheel) in tyres
            .iter_mut()
            .zip(vehicle.wheel_poses())
            .zip(vehicle.wheel_setups())
        {
            tyre.slide_mps = pose.slide_mps;
            tyre.load = pose.load / wheel.static_load.max(1.0);
        }
        for (index, tread) in self.treads.iter_mut().enumerate() {
            let (pose, tyre) = (vehicle.wheel_poses()[index], tyres[index]);
            let velocity = contacts[index].velocity;
            *tread = Tread {
                touching: tyre.touching,
                slide_mps: tyre.slide_mps,
                load: tyre.load,
                wet: tyre.wet,
                loose: tyre.loose,
                rough: tyre.rough,
                ..Tread::default()
            };
            tread.follow(
                pose.spin_rad - turned[index],
                vehicle.wheel_setups()[index].radius,
                velocity.dot(FORWARD.rotated_y(pose.steer_rad)),
                velocity.dot(RIGHT.rotated_y(pose.steer_rad)),
                dt_s,
            );
        }
        self.tyres = tyres;
        let (pop, hiss) = (vehicle.telemetry().pop, vehicle.telemetry().hiss);
        for (event, force) in [(&mut self.pops, pop), (&mut self.hisses, hiss)] {
            if force > 0.0 {
                *event = (event.0.wrapping_add(1), force);
            }
        }
        if pop > 0.0 {
            self.signals().popped().emit(f64::from(pop));
        }

        let mut base = self.base_mut();
        for applied in output.wheels.iter().chain(std::iter::once(&output.drag)) {
            if applied.force == Vec3::ZERO {
                continue;
            }
            let force = basis * to_godot(applied.force);
            let offset = basis * to_godot(applied.point);
            base.apply_force_ex(force).position(offset).done();
        }
        drop(base);
        self.pose_wheels();
    }

    fn pose_wheels(&mut self) {
        let Some(vehicle) = self.vehicle.as_ref() else {
            return;
        };
        let poses = *vehicle.wheel_poses();
        let place = |node: &mut Option<Gd<Node3D>>, basis: Basis, center: Vec3| {
            if let Some(node) = node.as_mut() {
                node.set_transform(Transform3D::new(basis, to_godot(center)));
            }
        };
        let bent = self.damage.wheels();
        let setups = vehicle.wheel_setups();
        let nodes = self.wheels.iter_mut().zip(&mut self.calipers);
        for ((((wheel, caliper), pose), bent), setup) in nodes.zip(poses).zip(bent).zip(setups) {
            // Spin around the axle (X) first, then lean, then steer around Y. A
            // bent wheel leans its top into the car and points outwards.
            let side = pose.center.x.signum();
            let steer = pose.steer_rad - side * bent * BENT_TOE_RAD;
            let hub = Basis::from_axis_angle(Vector3::UP, steer)
                * Basis::from_axis_angle(
                    Vector3::BACK,
                    side * (bent * BENT_CAMBER_RAD + setup.camber_deg.to_radians()),
                );
            let spin = Basis::from_axis_angle(Vector3::RIGHT, -pose.spin_rad);
            place(wheel, hub * spin, pose.center);
            place(caliper, hub, pose.center);
        }
        if let Some(shadow) = self.contact_shadow.as_mut() {
            let ground = ground_under(&poses, vehicle.wheel_setups()[0].radius);
            shadow.set_visible(ground.is_some());
            if let Some(ground) = ground {
                shadow.set_transform(ground);
            }
        }
    }
}

/// How a race is driven; `share` is that of the usual grip in bends and under braking.
fn in_a_hurry(share: f64) -> SpeedPlan {
    let share = share.clamp(0.2, 2.0) as f32;
    SpeedPlan {
        lateral_mps2: SpeedPlan::default().lateral_mps2 * share,
        brake_mps2: RACE_BRAKE_MPS2 * share,
        max_mps: RACE_TOP_MPS,
    }
}

fn voice_of(spec: &VehicleSpec, exhaust: f32) -> EngineVoice {
    EngineVoice {
        idle_rpm: spec.engine.idle_rpm,
        redline_rpm: spec.engine.redline_rpm,
        cylinders: spec.sound.cylinders,
        character: exhaust,
        depth: spec.sound.depth,
        ticks: spec.sound.ticks,
        growl: spec.sound.growl,
        intake: spec.sound.intake,
        crackle: spec.engine.backfire,
        seed: spec.sound.seed,
    }
}

impl TyreTrace {
    /// Slippery and smooth reads as wet; slippery and rough as loose ground.
    /// Cobbles are rough but still grip, so they are neither.
    fn on_ground(point: Vector3, grip: f32, roughness: f32) -> Self {
        let slippery = ((WET_FROM_GRIP - grip) / (WET_FROM_GRIP - WET_FULL_GRIP)).clamp(0.0, 1.0);
        let rough = ((roughness - LOOSE_FROM_ROUGHNESS)
            / (LOOSE_FULL_ROUGHNESS - LOOSE_FROM_ROUGHNESS))
            .clamp(0.0, 1.0);
        Self {
            touching: true,
            point,
            wet: slippery * (1.0 - rough),
            loose: slippery * rough,
            rough: roughness,
            ..Self::default()
        }
    }
}

/// Plane under the four tyres, in the car's frame: origin between the axles,
/// Y along its normal. `None` while any wheel is in the air, when a flat
/// shadow would hang off the road.
fn ground_under(poses: &[WheelPose; WHEEL_COUNT], radius: f32) -> Option<Transform3D> {
    if poses.iter().any(|p| !p.in_contact) {
        return None;
    }
    let [fl, fr, rl, rr] = poses.map(|p| to_godot(p.center));
    let right = (fr + rr - fl - rl).normalized();
    let back = (rl + rr - fl - fr).normalized();
    let up = back.cross(right).normalized();
    let origin = (fl + fr + rl + rr) * 0.25 - up * (radius - CONTACT_SHADOW_LIFT_M);
    let basis = Basis::from_cols(right, up, right.cross(up));
    Some(Transform3D::new(basis, origin))
}

/// Place and velocity of a body, while it exists.
fn whereabouts(id: InstanceId) -> Option<(Vec3, Vec3)> {
    let body = Gd::<RigidBody3D>::try_from_instance_id(id).ok()?;
    Some((
        to_core(body.get_global_position()),
        to_core(body.get_linear_velocity()),
    ))
}

fn read_player_controls(wheel: &input::Wheel) -> Controls {
    let pad = Input::singleton();
    Controls {
        throttle: pad.get_action_strength(&wheel.throttle),
        brake: pad.get_action_strength(&wheel.brake),
        steer: pad.get_action_strength(&wheel.steer_left)
            - pad.get_action_strength(&wheel.steer_right),
        handbrake: pad.get_action_strength(&wheel.handbrake),
        shift_up: pad.is_action_just_pressed(&wheel.shift_up),
        shift_down: pad.is_action_just_pressed(&wheel.shift_down),
        toggle_shift_mode: pad.is_action_just_pressed(&wheel.shift_mode),
        nitro: pad.is_action_pressed(&wheel.nitro),
    }
}

fn meta_f32(collider: &Gd<Object>, key: &str, default: f32) -> f32 {
    if collider.has_meta(key) {
        collider.get_meta(key).try_to::<f32>().unwrap_or(default)
    } else {
        default
    }
}

/// What the driver feels through the seat, for the camera and the rumble.
/// Derived from the body's velocity, so gravity at rest reads as zero.
#[derive(Default)]
struct Feel {
    last_velocity: Option<Vector3>,
    smooth: Vector3,
    jolt: f32,
    /// Vertical and horizontal parts of the jolt, unweighted, m/s².
    bump: f32,
    crash: f32,
    roughness: f32,
}

impl Feel {
    /// `velocity` is the body velocity in the car's frame.
    fn update(&mut self, velocity: Vector3, roughness: f32, dt_s: f32) {
        self.roughness = roughness;
        let Some(last) = self.last_velocity.replace(velocity) else {
            return;
        };
        if dt_s <= 0.0 {
            return;
        }
        let raw = (velocity - last) / dt_s;
        if !raw.is_finite() {
            return;
        }
        let k = 1.0 - (-dt_s / ACCEL_SMOOTHING_S).exp();
        self.smooth += (raw - self.smooth) * k;
        let diff = raw - self.smooth;
        // Road impacts act mostly along Y (kerbs, bumps, landings) or sharp
        // collisions; normal pedal transitions along Z on smooth tarmac must
        // not register as road jolts.
        let weighted = Vector3::new(diff.x * 0.45, diff.y, diff.z * 0.25);
        self.jolt = weighted.length();
        // A hit may last one physics step: hold it until a frame has seen it.
        let hold = (-dt_s / HIT_HOLD_S).exp();
        self.bump = diff.y.abs().max(self.bump * hold);
        self.crash = diff.x.hypot(diff.z).max(self.crash * hold);
    }
}

pub(crate) fn to_godot(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

pub(crate) fn to_core(v: Vector3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}
