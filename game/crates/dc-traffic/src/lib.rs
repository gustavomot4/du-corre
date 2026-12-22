//! The streets in use: cars that keep to their lane, stop for each other, for
//! red lights and for the player, and people on the sidewalks. No physics
//! here; `dc-bridge` draws them and gives a body to the few close enough to be
//! hit.

mod chance;
mod geometry;
mod kinds;
mod lanes;
mod parking;
mod people;
mod rules;
mod sim;
mod wreck;

pub use geometry::{Point, Pose};
pub use kinds::{KINDS, Kind, PATROL};
pub use lanes::{Lane, LaneNet, Light, Signal, signal};
pub use parking::Spots;
pub use people::{Act, CrowdSettings, People, PersonView};
pub use rules::Verdict;
pub use sim::{Body, CarView, Doing, Settings, Traffic};
pub use wreck::{Patch, Wreck};
