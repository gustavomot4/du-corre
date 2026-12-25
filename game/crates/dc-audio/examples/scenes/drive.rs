//! A car on flat ground, driven by a script: the real physics of `dc-vehicle`,
//! without Godot, told as the moments the sound listens to.

use dc_audio::{EngineVoice, Moment, Tread};
use dc_core::frame::{FORWARD, RIGHT, UP, Vec3};
use dc_tuning::{CarModel, Catalog, Garage, Slot};
use dc_vehicle::{Controls, Vehicle, VehicleSpec, WheelContact};

const DT_S: f32 = 1.0 / 120.0;
/// Sixty moments per second, as many as frames in the game.
pub const FRAME_S: f32 = 2.0 * DT_S;

/// A car with some parts on, and how loud its exhaust is.
pub struct Ride {
    pub spec: VehicleSpec,
    pub noise: f32,
}

impl Ride {
    /// The voice the game gives it: the scene has a slightly loud exhaust of its
    /// own, on top of the one installed.
    pub fn voice(&self) -> EngineVoice {
        let (sound, engine) = (&self.spec.sound, &self.spec.engine);
        EngineVoice {
            idle_rpm: engine.idle_rpm,
            redline_rpm: engine.redline_rpm,
            cylinders: sound.cylinders,
            character: 1.0 - (1.0 - 0.35) * (1.0 - self.noise),
            depth: sound.depth,
            ticks: sound.ticks,
            growl: sound.growl,
            intake: sound.intake,
            crackle: engine.backfire,
            seed: sound.seed,
        }
    }
}

pub fn ride(car: &str, parts: &[(Slot, &str)]) -> Result<Ride, String> {
    let catalog = Catalog::shipped().map_err(|error| format!("{error:?}"))?;
    let mut garage =
        Garage::new(catalog, CarModel::shipped()?, car).ok_or(format!("no car called {car}"))?;
    for (slot, part) in parts {
        garage
            .install(*slot, Some(part))
            .map_err(|error| format!("{part}: {error:?}"))?;
    }
    Ok(Ride {
        spec: garage.spec().map_err(|error| format!("{error:?}"))?,
        noise: garage.look().exhaust_noise,
    })
}

/// What the script sees when it decides.
pub struct View {
    pub time_s: f32,
    pub rpm: f32,
    pub redline: f32,
    pub gear: i32,
    pub speed_mps: f32,
}

pub struct Start {
    pub speed_mps: f32,
    pub parked: bool,
    pub assists: bool,
    pub wet: bool,
    pub manual: bool,
}

impl Default for Start {
    fn default() -> Self {
        Self {
            speed_mps: 0.0,
            parked: false,
            assists: true,
            wet: false,
            manual: false,
        }
    }
}

pub fn drive(
    ride: &Ride,
    start: &Start,
    seconds: f32,
    mut script: impl FnMut(&View) -> Controls,
) -> Vec<Moment> {
    let spec = ride.spec.clone();
    let (mass, yaw_inertia, com) = (spec.mass_kg, spec.inertia_kg_m2[1], spec.center_of_mass());
    let abs = if start.assists { spec.assists.abs } else { 0.0 };
    let mut car = Vehicle::new(spec);
    car.set_assists_enabled(start.assists);
    if start.parked {
        car.park();
    } else {
        car.roll_at(start.speed_mps);
    }
    let mut velocity = FORWARD * start.speed_mps;
    let mut yaw_rate = 0.0_f32;
    let mut moments = Vec::new();
    let mut pops = (0, 0.0);
    let mut hisses = (0, 0.0);
    let mut first = true;
    for step in 0..(seconds / DT_S) as usize {
        let telemetry = *car.telemetry();
        let mut controls = script(&View {
            time_s: step as f32 * DT_S,
            rpm: telemetry.rpm,
            redline: car.spec().engine.redline_rpm,
            gear: telemetry.gear,
            speed_mps: velocity.dot(FORWARD),
        });
        controls.toggle_shift_mode = first && start.manual;
        first = false;
        let before = car.wheel_poses().map(|pose| pose.spin_rad);
        let contacts = car.wheel_setups().map(|wheel| {
            let arm = wheel.ray_origin - com;
            WheelContact {
                hit: true,
                distance: wheel.bump_travel + wheel.radius,
                velocity: velocity + UP.cross(Vec3::new(arm.x, 0.0, arm.z)) * yaw_rate,
                grip: if start.wet { 0.6 } else { 1.0 },
                wet: if start.wet { 1.0 } else { 0.0 },
            }
        });
        let Ok(output) = car.step(&controls, velocity, &contacts, DT_S) else {
            break;
        };
        let mut force = output.drag.force;
        let mut torque = 0.0;
        for wheel in &output.wheels {
            force += wheel.force;
            torque += (wheel.point - com).cross(wheel.force).dot(UP);
        }
        force.y = 0.0;
        velocity += force * (DT_S / mass);
        let turn = yaw_rate * DT_S;
        yaw_rate += torque / yaw_inertia * DT_S;
        velocity = velocity.rotated_y(-turn);

        let now = *car.telemetry();
        for (event, force) in [(&mut pops, now.pop), (&mut hisses, now.hiss)] {
            if force > 0.0 {
                *event = (event.0 + 1, force);
            }
        }
        if step % 2 == 0 {
            continue;
        }
        let mut treads = [Tread::default(); 4];
        for (index, tread) in treads.iter_mut().enumerate() {
            let (pose, setup) = (car.wheel_poses()[index], car.wheel_setups()[index]);
            *tread = Tread {
                touching: true,
                slide_mps: pose.slide_mps,
                load: pose.load / setup.static_load.max(1.0),
                wet: contacts[index].wet,
                ..Tread::default()
            };
            tread.follow(
                pose.spin_rad - before[index],
                setup.radius,
                contacts[index]
                    .velocity
                    .dot(FORWARD.rotated_y(pose.steer_rad)),
                contacts[index]
                    .velocity
                    .dot(RIGHT.rotated_y(pose.steer_rad)),
                DT_S,
            );
        }
        moments.push(Moment {
            rpm: now.rpm,
            idle_rpm: car.spec().engine.idle_rpm,
            redline_rpm: car.spec().engine.redline_rpm,
            throttle: now.pedals_throttle,
            brake: now.pedals_brake,
            abs,
            gear: now.gear,
            shifting: now.shifting,
            speed_mps: now.forward_speed,
            treads,
            boost: now.boost,
            nitro: now.nitro,
            pops,
            hisses,
            ..Moment::default()
        });
    }
    moments
}
