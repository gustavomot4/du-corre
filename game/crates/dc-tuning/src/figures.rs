//! What a car can do, in the numbers a driver compares. They come from a short
//! run of the same engine, gears and tyres the game drives, on flat dry
//! asphalt, so a part never promises what the car will not do.

use dc_vehicle::VehicleSpec;
use dc_vehicle::boost::{Booster, Push};
use dc_vehicle::powertrain::full_throttle_torque;
use dc_vehicle::spec::GRAVITY;
use dc_vehicle::tire::peak_force;
use dc_vehicle::vehicle::camber_grip;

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
    /// The same flat out on a long bend, with the air pushing it down.
    pub corner_fast_g: f32,
    /// What the bottle adds while it lasts, and how long that is.
    pub nitro_cv: f32,
    pub nitro_s: f32,
    /// 0 to 100 km/h with a full bottle open from the start, s.
    pub sprint_nitro_s: f32,
    /// How much the wheel that grips gets of what the other throws away, 0..=1.
    pub diff_lock: f32,
    /// How far each end of the body went down from where the factory left it, m.
    pub lowering_m: [f32; 2],
    /// How stiff each end is.
    pub spring_hz: [f32; 2],
}

/// Speed of the long bend, m/s.
const FAST_MPS: f32 = 160.0 / 3.6;
/// How much the bottle counts in the rating: it is not there on every run.
const RATED_NITRO: f32 = 0.5;
/// The rating goes from 100, slower than anything on sale, to 999. Each pair is
/// the figure that gives nothing and the one that gives everything. Only the
/// sprint still counts past that, or a strong car would gain nothing from a
/// bigger bottle.
const RATED_SPRINT_S: (f32, f32) = (11.0, 4.0);
/// What the slowest sprint imaginable takes away. A van or a lorry's diesel goes
/// under 100, and still gains from every part that makes it quicker.
const RATED_CRAWL: f32 = 0.25;
const RATED_TOP_KMH: (f32, f32) = (165.0, 265.0);
const RATED_CORNER_G: (f32, f32) = (1.15, 1.95);
const RATED_STOP_M: (f32, f32) = (40.0, 24.0);

/// Full-throttle torque with the turbo at the pressure it reaches at `rpm`,
/// N·m.
pub fn torque_at(spec: &VehicleSpec, rpm: f32) -> f32 {
    let boost = spec.turbo.map_or(0.0, |turbo| {
        let [from, full] = turbo.spool_rpm;
        turbo.torque_gain * ((rpm - from) / (full - from)).clamp(0.0, 1.0)
    });
    full_throttle_torque(&spec.engine, rpm) * (1.0 + boost)
}

/// What a dynamometer draws: [rpm, N·m, cv] from idle to the limiter.
pub fn dyno(spec: &VehicleSpec, points: usize) -> Vec<[f32; 3]> {
    let (from, to) = (spec.engine.idle_rpm, spec.engine.redline_rpm - 1.0);
    (0..points)
        .map(|i| {
            let rpm = from + (to - from) * i as f32 / (points.max(2) - 1) as f32;
            let torque = torque_at(spec, rpm);
            [rpm, torque, torque * rpm / RPM_PER_RAD_S / WATTS_PER_CV]
        })
        .collect()
}

/// Speed at the limiter in each gear, km/h.
pub fn gear_speeds(spec: &VehicleSpec) -> Vec<f32> {
    let axle = if spec.front.driven {
        &spec.front
    } else {
        &spec.rear
    };
    spec.gearbox
        .ratios
        .iter()
        .map(|ratio| {
            let turns = spec.engine.redline_rpm / (ratio * spec.gearbox.final_drive);
            turns / RPM_PER_RAD_S * axle.radius_m * 3.6
        })
        .collect()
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
            let torque = torque_at(spec, rpm);
            let power = torque * rpm / RPM_PER_RAD_S / WATTS_PER_CV;
            if torque > out.torque_nm {
                (out.torque_nm, out.torque_rpm) = (torque, rpm);
            }
            if power > out.power_cv {
                (out.power_cv, out.power_rpm) = (power, rpm);
            }
            rpm += 25.0;
        }
        (out.sprint_s, out.top_kmh) = flat_out(spec, false);
        out.stop_m = stop_from(spec, 100.0 / 3.6);
        out.corner_dry_g = corner(spec, 1.0, 0.0);
        out.corner_wet_g = corner(spec, SOAKED * spec.tire.wet_grip, 0.0);
        out.corner_fast_g = corner(spec, 1.0, FAST_MPS);
        out.sprint_nitro_s = out.sprint_s;
        if let Some(nitro) = spec.nitro {
            let torque = nitro.torque_in(&spec.engine);
            out.nitro_cv = torque * out.power_rpm / RPM_PER_RAD_S / WATTS_PER_CV;
            out.nitro_s = nitro.seconds;
            out.sprint_nitro_s = flat_out(spec, true).0;
        }
        out.diff_lock = spec.front.diff_lock.max(spec.rear.diff_lock);
        let axles = [&spec.front, &spec.rear];
        out.lowering_m = axles.map(|axle| spec.lowering_m + axle.lowering_m);
        out.spring_hz = axles.map(|axle| axle.ride_frequency_hz);
        out
    }

    /// One number for the whole car, up to 999. Under 100 only what takes
    /// forever to get going.
    pub fn rating(&self) -> u32 {
        let share =
            |value: f32, (none, all): (f32, f32)| ((value - none) / (all - none)).clamp(0.0, 1.0);
        let (slow, quick) = RATED_SPRINT_S;
        let dash = |seconds: f32| {
            if seconds > slow {
                RATED_CRAWL * (slow / seconds - 1.0)
            } else {
                (seconds - slow) / (quick - slow)
            }
        };
        let sprint =
            (1.0 - RATED_NITRO) * dash(self.sprint_s) + RATED_NITRO * dash(self.sprint_nitro_s);
        let sum = 0.38 * sprint
            + 0.20 * share(self.top_kmh, RATED_TOP_KMH)
            + 0.27
                * share(
                    0.5 * (self.corner_dry_g + self.corner_fast_g),
                    RATED_CORNER_G,
                )
            + 0.15 * share(self.stop_m, RATED_STOP_M);
        (100.0 + 899.0 * sum.min(1.0)).max(1.0).round() as u32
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

/// Seconds to 100 km/h and the top speed, km/h, with a full bottle or without it.
fn flat_out(spec: &VehicleSpec, bottle: bool) -> (f32, f32) {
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
    let push = |gear: usize, speed: f32, blown: Push| {
        let rpm = rpm_in(gear, speed).max(engine.launch_rpm);
        if rpm > engine.redline_rpm {
            return 0.0;
        }
        (blown.gain * full_throttle_torque(engine, rpm) + blown.extra_nm)
            * gears[gear]
            * spec.gearbox.final_drive
            * engine.driveline_efficiency
            / radius
    };
    let mass = spec.mass_kg + spinning_mass(spec);
    let (mut speed, mut accel, mut gear) = (0.0_f32, 0.0_f32, 0);
    let (mut time, mut shifting) = (0.0_f32, 0.0_f32);
    let mut sprint = f32::INFINITY;
    let mut booster = Booster::default();
    while time < 120.0 {
        let rpm = rpm_in(gear, speed).max(engine.launch_rpm);
        let nitro = spec.nitro.as_ref().filter(|_| bottle);
        let nitro = nitro.map(|nitro| (nitro, nitro.torque_in(engine)));
        let blown = booster.step(
            (spec.turbo.as_ref(), nitro),
            (1.0, rpm, shifting <= 0.0),
            bottle,
            STEP_S,
        );
        if gear + 1 < gears.len()
            && shifting <= 0.0
            && (push(gear + 1, speed, blown) > push(gear, speed, blown)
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
            push(gear, speed, blown).min(grip)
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
/// wheels, whose tyres then grip less per newton. The air helps at speed.
fn corner(spec: &VehicleSpec, grip: f32, speed: f32) -> f32 {
    let a = &spec.assists;
    let air = 0.5 * AIR_DENSITY * a.downforce_area_m2 * speed * speed;
    let share = [1.0 - a.downforce_rear_share, a.downforce_rear_share];
    let (front, rear) = spec.static_wheel_loads();
    let height = spec.center_of_mass[1] - spec.lowering_m;
    let mut accel = GRAVITY;
    for _ in 0..12 {
        let axles = [(front, &spec.front, share[0]), (rear, &spec.rear, share[1])];
        let limit = axles.map(|(load, axle, share)| {
            let shift = (load / GRAVITY) * accel * height / axle.half_track_m;
            let pressed = load + 0.5 * air * share;
            let lean = {
                let moved = shift.min(pressed) / pressed;
                [moved, -moved].map(|share| camber_grip(axle.camber_deg, share))
            };
            let side = |l: f32, gain: f32| {
                peak_force(&spec.tire, l.max(0.0), load, gain * grip * axle.grip_scale)
            };
            (side(pressed + shift, lean[0]) + side(pressed - shift, lean[1]))
                / (2.0 * load / GRAVITY)
        });
        // On a fast bend the driver can lean on the axle that still holds.
        let first = limit[0].min(limit[1]);
        accel = if speed > 0.0 {
            0.5 * first + 0.25 * (limit[0] + limit[1])
        } else {
            first
        };
    }
    accel / GRAVITY
}
