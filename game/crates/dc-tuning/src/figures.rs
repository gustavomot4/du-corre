//! What a car can do, in the numbers a driver compares. They come from a short
//! run of the same engine, gears and tyres the game drives, on flat dry
//! asphalt, so a part never promises what the car will not do.

use dc_vehicle::VehicleSpec;
use dc_vehicle::powertrain::full_throttle_torque;
use dc_vehicle::spec::GRAVITY;
use dc_vehicle::tire::peak_force;

const AIR_DENSITY: f32 = 1.2;
const WATTS_PER_CV: f32 = 735.5;
const RPM_PER_RAD_S: f32 = 60.0 / core::f32::consts::TAU;
const STEP_S: f32 = 0.005;
/// A soaked street in the game keeps this much of the dry grip.
const SOAKED: f32 = 0.7;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Figures {
    pub power_cv: f32,
    pub power_rpm: f32,
    pub torque_nm: f32,
    pub torque_rpm: f32,
    pub mass_kg: f32,
    /// 0 to 100 km/h, s.
    pub sprint_s: f32,
    pub top_kmh: f32,
    /// 100 km/h to 0, m.
    pub stop_m: f32,
    /// Most the car corners at, in g, on dry and on soaked asphalt.
    pub corner_dry_g: f32,
    pub corner_wet_g: f32,
}

impl Figures {
    pub fn of(spec: &VehicleSpec) -> Self {
        let engine = &spec.engine;
        let mut out = Self {
            mass_kg: spec.mass_kg,
            ..Self::default()
        };
        let mut rpm = engine.idle_rpm;
        while rpm <= engine.redline_rpm {
            let torque = full_throttle_torque(engine, rpm);
            let power = torque * rpm / RPM_PER_RAD_S / WATTS_PER_CV;
            if torque > out.torque_nm {
                (out.torque_nm, out.torque_rpm) = (torque, rpm);
            }
            if power > out.power_cv {
                (out.power_cv, out.power_rpm) = (power, rpm);
            }
            rpm += 25.0;
        }
        (out.sprint_s, out.top_kmh) = flat_out(spec);
        out.stop_m = stop_from(spec, 100.0 / 3.6);
        out.corner_dry_g = corner(spec, 1.0);
        out.corner_wet_g = corner(spec, SOAKED * spec.tire.wet_grip);
        out
    }
}

/// Load on each axle, N, with the car pulling at `accel` m/s² (negative
/// while braking).
fn axle_loads(spec: &VehicleSpec, accel: f32) -> [f32; 2] {
    let wheelbase = spec.rear.z_m - spec.front.z_m;
    let (front, rear) = spec.static_wheel_loads();
    let height = spec.center_of_mass[1] - spec.lowering_m;
    let shift = spec.mass_kg * accel * height / wheelbase;
    [
        (2.0 * front - shift).max(0.0),
        (2.0 * rear + shift).max(0.0),
    ]
}

/// Most force an axle passes to the ground, N.
fn axle_grip(spec: &VehicleSpec, axle: usize, load: f32, grip: f32) -> f32 {
    let (front, rear) = spec.static_wheel_loads();
    let (nominal, scale) = if axle == 0 {
        (front, spec.front.grip_scale)
    } else {
        (rear, spec.rear.grip_scale)
    };
    2.0 * peak_force(&spec.tire, load / 2.0, nominal, grip * scale)
}

fn resistance(spec: &VehicleSpec, speed: f32) -> f32 {
    0.5 * AIR_DENSITY * spec.drag_area_m2 * speed * speed
        + spec.rolling_resistance * spec.mass_kg * GRAVITY
}

/// Weight that the wheels add when they have to be spun up too, kg.
fn spinning_mass(spec: &VehicleSpec) -> f32 {
    [&spec.front, &spec.rear]
        .into_iter()
        .map(|a| 2.0 * a.wheel_inertia_kg_m2 / (a.radius_m * a.radius_m))
        .sum()
}

/// Seconds to 100 km/h and the top speed, km/h.
fn flat_out(spec: &VehicleSpec) -> (f32, f32) {
    let engine = &spec.engine;
    let gears = &spec.gearbox.ratios;
    let radius = if spec.front.driven {
        spec.front.radius_m
    } else {
        spec.rear.radius_m
    };
    let rpm_in = |gear: usize, speed: f32| {
        speed / radius * gears[gear] * spec.gearbox.final_drive * RPM_PER_RAD_S
    };
    let push = |gear: usize, speed: f32| {
        let rpm = rpm_in(gear, speed).max(engine.launch_rpm);
        if rpm > engine.redline_rpm {
            return 0.0;
        }
        full_throttle_torque(engine, rpm)
            * gears[gear]
            * spec.gearbox.final_drive
            * engine.driveline_efficiency
            / radius
    };
    let mass = spec.mass_kg + spinning_mass(spec);
    let (mut speed, mut accel, mut gear) = (0.0_f32, 0.0_f32, 0);
    let (mut time, mut shifting) = (0.0_f32, 0.0_f32);
    let mut sprint = f32::INFINITY;
    while time < 120.0 {
        if gear + 1 < gears.len()
            && shifting <= 0.0
            && (push(gear + 1, speed) > push(gear, speed)
                || rpm_in(gear, speed) > 0.99 * engine.redline_rpm)
        {
            gear += 1;
            shifting = spec.gearbox.shift_time_s;
        }
        let pull = if shifting > 0.0 {
            0.0
        } else {
            let loads = axle_loads(spec, accel);
            let grip: f32 = [spec.front.driven, spec.rear.driven]
                .into_iter()
                .enumerate()
                .filter(|(_, driven)| *driven)
                .map(|(axle, _)| axle_grip(spec, axle, loads[axle], 1.0))
                .sum();
            push(gear, speed).min(grip)
        };
        shifting -= STEP_S;
        accel = (pull - resistance(spec, speed)) / mass;
        speed = (speed + accel * STEP_S).max(0.0);
        time += STEP_S;
        if speed >= 100.0 / 3.6 {
            sprint = sprint.min(time);
        }
        if time > 5.0 && shifting <= -0.5 && accel < 0.01 {
            break;
        }
    }
    (sprint, speed * 3.6)
}

fn stop_from(spec: &VehicleSpec, from: f32) -> f32 {
    let (mut speed, mut accel, mut distance) = (from, 0.0_f32, 0.0);
    while speed > 0.0 && distance < 500.0 {
        let loads = axle_loads(spec, accel);
        let brakes: f32 = [&spec.front, &spec.rear]
            .into_iter()
            .enumerate()
            .map(|(axle, a)| {
                (2.0 * a.brake_nm / a.radius_m).min(axle_grip(spec, axle, loads[axle], 1.0))
            })
            .sum();
        accel = -(brakes + resistance(spec, speed)) / spec.mass_kg;
        speed += accel * STEP_S;
        distance += speed.max(0.0) * STEP_S;
    }
    distance
}

/// The axle that lets go first sets the limit. Weight moves to the outer
/// wheels, whose tyres then grip less per newton.
fn corner(spec: &VehicleSpec, grip: f32) -> f32 {
    let (front, rear) = spec.static_wheel_loads();
    let height = spec.center_of_mass[1] - spec.lowering_m;
    let mut accel = GRAVITY;
    for _ in 0..12 {
        let limit = [(front, &spec.front), (rear, &spec.rear)].map(|(load, axle)| {
            let shift = (load / GRAVITY) * accel * height / axle.half_track_m;
            let side = |l: f32| peak_force(&spec.tire, l.max(0.0), load, grip * axle.grip_scale);
            (side(load + shift) + side(load - shift)) / (2.0 * load / GRAVITY)
        });
        accel = limit[0].min(limit[1]);
    }
    accel / GRAVITY
}
