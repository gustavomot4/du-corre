//! GDExtension bridge between the Du Corre core and Godot.
//!
//! This is the only crate that knows about Godot. It converts engine types to
//! core types and back, and keeps game logic out of the engine side.

mod blow;
mod bodywork;
mod car;
mod car_sound;
mod career;
mod chatter;
mod circuit;
mod crowd;
mod garage;
mod guitar;
mod input;
mod knock_sound;
mod police;
mod rain_sound;
mod shops;
mod street_racers;
mod street_things;
mod surfaces;
mod traffic;
mod tyre_marks;
mod urban;
mod world;

pub use bodywork::DcBodywork;
pub use car::DcCar;
pub use car_sound::DcCarSound;
pub use career::DcCareer;
pub use chatter::DcChatter;
pub use circuit::DcCircuitRace;
pub use garage::DcGarage;
pub use guitar::DcGuitar;
pub use knock_sound::DcKnockSound;
pub use police::DcPolice;
pub use rain_sound::DcRainSound;
pub use shops::DcShops;
pub use surfaces::DcSurfaces;
pub use traffic::DcTraffic;
pub use tyre_marks::DcTyreMarks;
pub use world::DcWorld;

use dc_core::frame::Vec3;
use dc_core::test_drive::{StepError, TestDrive};
use godot::classes::Input;
use godot::prelude::*;

struct DuCorreExtension;

// SAFETY: the extension registers only classes defined in this crate and does
// not run code before Godot calls the entry symbol.
#[gdextension]
unsafe impl ExtensionLibrary for DuCorreExtension {
    fn on_stage_deinit(stage: InitStage) {
        if stage == InitStage::MainLoop {
            bodywork::finish();
        }
    }
}

/// Phase 0 test body: a node driven by `dc_core::test_drive` to prove that the
/// core, the bridge and the transform contract agree end to end.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct DcTestCube {
    /// Speed at full throttle, in metres per second.
    #[export]
    #[init(val = 4.0)]
    speed_mps: f32,
    /// Turn rate at full steer, in radians per second.
    #[export]
    #[init(val = 1.8)]
    turn_rate_rad_s: f32,
    drive: TestDrive,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for DcTestCube {
    fn ready(&mut self) {
        // Start from where the scene placed the node, so moving it in the
        // editor is respected instead of snapping back to the origin.
        let position = self.base().get_position();
        self.drive.position = Vec3::new(position.x, position.y, position.z);
        self.drive.heading_rad = self.base().get_rotation().y;
    }

    fn physics_process(&mut self, delta: f64) {
        let input = Input::singleton();
        let throttle = input.get_axis("ui_down", "ui_up");
        let steer = input.get_axis("ui_right", "ui_left");
        if let Err(error) = self.step(delta as f32, throttle, steer) {
            godot_error!("DcTestCube: step rejected: {error}");
        }
    }
}

#[godot_api]
impl DcTestCube {
    /// Steps the simulation once and applies the transform. Returns `false`
    /// (and logs the reason) when the core rejects the step, so scripts and
    /// tests can check failures without parsing logs.
    #[func]
    fn drive(&mut self, dt_s: f64, throttle: f64, steer: f64) -> bool {
        match self.step(dt_s as f32, throttle as f32, steer as f32) {
            Ok(()) => true,
            Err(error) => {
                godot_error!("DcTestCube: step rejected: {error}");
                false
            }
        }
    }

    /// Current heading around +Y, in radians.
    #[func]
    fn heading(&self) -> f64 {
        f64::from(self.drive.heading_rad)
    }
}

impl DcTestCube {
    fn step(&mut self, dt_s: f32, throttle: f32, steer: f32) -> Result<(), StepError> {
        self.drive
            .step(dt_s, throttle, steer, self.speed_mps, self.turn_rate_rad_s)?;
        self.apply_transform();
        Ok(())
    }

    fn apply_transform(&mut self) {
        let Vec3 { x, y, z } = self.drive.position;
        let heading = self.drive.heading_rad;
        let mut base = self.base_mut();
        base.set_position(Vector3::new(x, y, z));
        // Only yaw comes from the core; pitch and roll stay as authored.
        let mut rotation = base.get_rotation();
        rotation.y = heading;
        base.set_rotation(rotation);
    }
}
