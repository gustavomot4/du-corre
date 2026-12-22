//! The map as data: 256 m blocks written by `tools/osm-import` and read by the
//! game. Knows nothing about Godot or OpenStreetMap (docs/arquitetura.md,
//! "Mundo e carregamento em blocos").
//!
//! World frame: metres, X east, Y up, Z south (so -Z is north), origin at the
//! manifest's latitude and longitude, Y zero at its base altitude.

pub mod block;
mod codec;
pub mod manifest;
pub mod streets;

pub use block::{BLOCK_SIZE_M, Block, BlockId, Collider, Mesh, Prop, PropKind, Surface};
pub use codec::DecodeError;
pub use manifest::{Manifest, ManifestError, Spawn};
pub use streets::{Street, StreetClass, StreetGraph};
