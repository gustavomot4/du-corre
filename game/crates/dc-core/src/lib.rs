//! Simulation core of Du Corre.
//!
//! This crate must never depend on Godot: the simulation has to run (and be
//! tested) without an engine, so the bridge is the only place that converts
//! between core types and Godot types.

pub mod frame;
pub mod test_drive;
pub mod weave;
