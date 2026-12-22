//! Traffic in bulk: cars that keep to their lane, stop for each other, for red
//! lights and for the player. No physics here; `dc-bridge` draws them and gives
//! a body to the few close enough to be hit.

mod chance;
mod geometry;
mod kinds;
mod lanes;
mod parking;
mod sim;

pub use geometry::{Point, Pose};
pub use kinds::{KINDS, Kind};
pub use lanes::{Lane, LaneNet, Light, Signal, signal, takes_second_half};
pub use parking::Spots;
pub use sim::{Body, CarView, Doing, Settings, Traffic};
