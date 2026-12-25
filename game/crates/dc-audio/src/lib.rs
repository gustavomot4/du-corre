//! Synthesised sounds of Du Corre: engine, tyres, road, wind, rain, horn and one-shots.
//!
//! Pure Rust, no engine and no recorded samples: every sound is computed when
//! the car loads, always the same for the same seed. The caller plays the loops
//! with an engine's mixer, changing only pitch and gain.
//!
//! The engine is a set of loops at fixed rpm, each with a loaded (`on`) and an
//! overrun (`off`) version, crossfaded and pitched by [`mix_engine`]. That
//! layout follows VDrift (`src/carsound.cpp`, GPL-3.0-or-later); the synthesis
//! is original.

mod bank;
mod boost;
mod brake;
pub mod dsp;
mod engine;
mod exhaust;
mod horn;
mod moment;
pub mod noise;
mod oneshot;
mod performance;
mod rain;
mod rolling;
mod talk;
mod tyre;

pub use bank::{Bank, POPS, Shot, Track};
pub use boost::{blow_off, exhaust_pop, nitro_rush, turbo_whistle};
pub use brake::{ABS_HZ, BRAKE_RUB_MPS, abs_hammer, brake_rub};
pub use engine::{EngineLayer, EngineVoice, LayerMix, engine_layers, limiter_loop, mix_engine};
pub use horn::horn;
pub use moment::{Moment, Tread};
pub use oneshot::{Knock, driveline_shove, impact, knock, shift_clunk};
pub use performance::{Hit, Performance, Voice};
pub use rain::{WIPE_S, rain_roof, rain_street, wiper_stroke};
pub use rolling::{COBBLE_ROLL_MPS, ROAD_ROLL_MPS, WIND_MPS, cobble_roll, road_roll, wind};
pub use talk::chatter;
pub use tyre::{tyre_hiss, tyre_howl, tyre_lock, tyre_scrub, tyre_spin};

/// Every sound is mono, 16 bits, at this rate.
pub const SAMPLE_RATE: u32 = 44_100;

pub(crate) const RATE: f32 = SAMPLE_RATE as f32;

/// A sound that repeats without a seam: the last sample flows into the first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loop {
    pub samples: Vec<i16>,
}
