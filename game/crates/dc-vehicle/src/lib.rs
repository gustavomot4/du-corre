//! Vehicle model of Du Corre: engine, gearbox, brakes, suspension and tyres.
//!
//! The model is a pure step function (controls and wheel contacts in, forces
//! out), so it runs and is tested without Godot. Collision and the rigid body
//! stay with the engine's physics (Jolt); `dc-bridge` casts the wheel rays and
//! applies the forces. See `docs/arquitetura.md`, "Física do carro".

pub mod body;
pub mod bodywork;
pub mod boost;
pub mod damage;
pub mod driver;
pub mod powertrain;
pub mod route;
pub mod spec;
pub mod tire;
pub mod vehicle;

pub use body::{BodySpec, Pane, Space};
pub use bodywork::{Coarse, Panel, Shape};
pub use boost::{NitroSpec, TurboSpec};
pub use damage::{Damage, Handicap, Hit, Mark};
pub use dc_core::frame;
pub use driver::{Aim, Autopilot, AutopilotTuning, Driver, DriverView, Other};
pub use powertrain::{Controls, ShiftMode};
pub use route::{Route, RouteError, SpeedPlan};
pub use spec::{AssistsSpec, SpecError, VehicleSpec, WHEEL_COUNT};
pub use vehicle::{
    AppliedForce, StepError, StepOutput, Telemetry, Vehicle, WheelContact, WheelPose, WheelRay,
};
