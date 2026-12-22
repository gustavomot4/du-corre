//! Making a living in Du Corre: money, respect, deliveries by day, street races
//! by night, track days, and the file it is all saved in.
//!
//! Knows nothing about Godot. The streets come from `dc-world`; whoever calls
//! says where the car is.

mod career;
mod chance;
mod delivery;
mod dispatch;
mod money;
mod race;
mod track_day;

pub use career::{Career, CareerError, Period, Purchase, Repair, Weather};
pub use delivery::{
    CarState, Cargo, CargoKind, DeliveryEvent, DeliveryOffer, DeliveryRun, Receipt, Trip,
};
pub use dispatch::{Course, Dispatch, Grid};
pub use money::reais;
pub use race::{RaceEvent, RaceOffer, RaceRun, Rival};
pub use track_day::{Medal, TrackDay, TrackEvent};
