//! Parts and what they do to a car.
//!
//! A car is its chassis sheet plus one part per slot; the result is a plain
//! `VehicleSpec`, so the simulation does not know that parts exist. Parts are
//! text files (`game/data/parts/<slot>/<part>.toml`) packed into the library, and
//! so are the cars (`game/data/cars`).
//! `Garage` is what a screen talks to: it lists, compares, installs and
//! saves, and knows nothing about Godot.

mod catalog;
mod figures;
mod garage;
mod knob;
mod paint;
mod part;
mod setup;
mod showroom;

pub use catalog::Catalog;
pub use figures::{Figures, dyno, gear_speeds, torque_at};
pub use garage::{CarLook, Garage};
pub use knob::Knob;
pub use paint::{Paint, Tint};
pub use part::{Group, Look, Part, PartError, Slot, current_id};
pub use setup::{Fleet, Setup};
pub use showroom::CarModel;
