//! The map as data: 256 m blocks written by `tools/osm-import` and read by the
//! game. Knows nothing about Godot or OpenStreetMap (docs/arquitetura.md,
//! "Mundo e carregamento em blocos").
//!
//! World frame: metres, X east, Y up, Z south (so -Z is north), origin at the
//! manifest's latitude and longitude, Y zero at its base altitude.

mod ahead;
pub mod block;
mod bustle;
pub mod city;
mod codec;
pub mod fixtures;
mod grid;
mod labels;
pub mod lamps;
pub mod life;
pub mod loader;
pub mod manifest;
mod moment;
pub mod names;
mod path;
pub mod places;
pub mod priority;
mod reach;
pub mod ring;
mod roads;
pub mod shops;
pub mod signals;
pub mod streets;
pub mod walks;

pub use ahead::Chokepoint;
pub use block::{
    BLANK, BLOCK_SIZE_M, Block, BlockId, Collider, GATE_HALF_M, Loose, Mesh, NO_LABEL, Post, Prop,
    PropKind, Surface,
};
pub use bustle::Bustle;
pub use city::{Areas, CITY_FILE, City, Shelves};
pub use codec::DecodeError;
pub use fixtures::Fixtures;
pub use grid::Grid;
pub use labels::StreetLabel;
pub use lamps::LampMap;
pub use life::{Company, Gathering, Halt, LifeMap, Ride, Source, Spot, Tune, When};
pub use loader::{LoadError, Loaded, Loader};
pub use manifest::{Kerbs, Manifest, ManifestError, Spawn};
pub use moment::{Moment, Weekday};
pub use names::{Face, NamePlates, NameTable};
pub use places::{Outline, OutlineKind, Place, PlaceKind, PlaceMap};
pub use priority::{Right, RightOfWay};
pub use reach::{Drive, Reach, Stop};
pub use ring::{Detail, Ring, Step, Watcher};
pub use roads::Roads;
pub use shops::{Brand, Market, Room, Shops, ShopsError, Tone, Trade};
pub use signals::{Phase, Signal, Timing};
pub use streets::{PARKED_M, Street, StreetClass, StreetGraph};
pub use walks::{Crossing, Walk, WalkMap};
