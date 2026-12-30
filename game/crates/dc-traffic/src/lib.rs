//! The streets in use: cars that keep to their lane, stop for each other, for
//! red lights and for the player, and people on the sidewalks. No physics
//! here; `dc-bridge` draws them and gives a body to the few close enough to be
//! hit.

mod chance;
mod errands;
mod geometry;
mod kinds;
mod lanes;
mod parking;
mod people;
mod racer;
mod riders;
mod rules;
mod sim;
mod temper;
mod wreck;

pub use errands::Places;
pub use geometry::{Point, Pose};
pub use kinds::{KINDS, Kind, PATROL, kind_of};
pub use lanes::{Lane, LaneNet, Light};
pub use parking::{Spots, parked_share};
pub use people::{Act, CrowdSettings, Dog, People, PersonView, Role};
pub use racer::{Racer, RacerView};
pub use riders::{RiderView, Riders};
pub use rules::Verdict;
pub use sim::{Body, CarView, Course, Doing, Settings, Traffic};
pub use temper::{Manner, Temper};
pub use wreck::{Patch, Wreck};
