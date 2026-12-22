//! Parts and what they do to a car.
//!
//! A car is its chassis sheet plus one part per slot; the result is a plain
//! `VehicleSpec`, so the simulation does not know that parts exist. Parts are
//! text files (`game/data/parts/<slot>/<part>.toml`) packed into the library.
//! `Garage` is what a screen talks to: it lists, compares, installs and
//! saves, and knows nothing about Godot.

mod catalog;
mod figures;
mod garage;
mod part;
mod setup;

pub use catalog::Catalog;
pub use figures::Figures;
pub use garage::Garage;
pub use part::{Look, Part, PartError, Slot};
pub use setup::{Paint, Setup};
