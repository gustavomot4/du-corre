//! Everything one car can sound like, computed once when it appears.

use crate::{EngineLayer, EngineVoice, Loop};

/// A loop that is always turning, heard or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Track {
    Limiter,
    HowlFront,
    HowlRear,
    Lock,
    Spin,
    Hiss,
    Scrub,
    BrakeRub,
    Abs,
    Road,
    Cobble,
    Wind,
    Horn,
    Turbo,
    Nitro,
}

impl Track {
    pub const ALL: [Self; 15] = [
        Self::Limiter,
        Self::HowlFront,
        Self::HowlRear,
        Self::Lock,
        Self::Spin,
        Self::Hiss,
        Self::Scrub,
        Self::BrakeRub,
        Self::Abs,
        Self::Road,
        Self::Cobble,
        Self::Wind,
        Self::Horn,
        Self::Turbo,
        Self::Nitro,
    ];

    /// Where in the loop to start, s: the two axles share one and must not sing
    /// the same bar.
    pub fn starts_s(self) -> f32 {
        if self == Self::HowlRear { 1.6 } else { 0.0 }
    }
}

/// How many different pops an exhaust has.
pub const POPS: usize = 3;

/// A sound played once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Clunk,
    Shove,
    Impact,
    Hiss,
    Pop(u8),
}

impl Shot {
    pub const ALL: [Self; 4 + POPS] = [
        Self::Clunk,
        Self::Shove,
        Self::Impact,
        Self::Hiss,
        Self::Pop(0),
        Self::Pop(1),
        Self::Pop(2),
    ];

    pub fn index(self) -> usize {
        match self {
            Self::Clunk => 0,
            Self::Shove => 1,
            Self::Impact => 2,
            Self::Hiss => 3,
            Self::Pop(which) => 4 + usize::from(which) % POPS,
        }
    }
}

pub struct Bank {
    pub engine: Vec<EngineLayer>,
    loops: Vec<Loop>,
    shots: Vec<Vec<i16>>,
}

impl Bank {
    pub fn new(voice: &EngineVoice) -> Self {
        let seed = voice.seed;
        let (engine, (loops, shots)) = std::thread::scope(|scope| {
            // The rest takes about as long as the engine, which spreads itself.
            let rest = scope.spawn(|| {
                let loops = Track::ALL.map(|track| match track {
                    Track::Limiter => crate::limiter_loop(voice),
                    Track::HowlFront => crate::tyre_howl(seed),
                    // Shares the loop of the front axle.
                    Track::HowlRear => Loop {
                        samples: Vec::new(),
                    },
                    Track::Lock => crate::tyre_lock(seed),
                    Track::Spin => crate::tyre_spin(seed),
                    Track::Hiss => crate::tyre_hiss(seed),
                    Track::Scrub => crate::tyre_scrub(seed),
                    Track::BrakeRub => crate::brake_rub(seed),
                    Track::Abs => crate::abs_hammer(seed),
                    Track::Road => crate::road_roll(seed),
                    Track::Cobble => crate::cobble_roll(seed),
                    Track::Wind => crate::wind(seed),
                    Track::Horn => crate::horn(),
                    Track::Turbo => crate::turbo_whistle(seed),
                    Track::Nitro => crate::nitro_rush(seed),
                });
                let shots = Shot::ALL.map(|shot| match shot {
                    Shot::Clunk => crate::shift_clunk(seed),
                    Shot::Shove => crate::driveline_shove(seed),
                    Shot::Impact => crate::impact(seed),
                    Shot::Hiss => crate::blow_off(seed),
                    Shot::Pop(which) => {
                        let own = seed.wrapping_mul(31).wrapping_add(u32::from(which));
                        crate::exhaust_pop(own, voice.character)
                    }
                });
                (loops.to_vec(), shots.to_vec())
            });
            let engine = crate::engine_layers(voice);
            match rest.join() {
                Ok(rest) => (engine, rest),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        });
        Self {
            engine,
            loops,
            shots,
        }
    }

    pub fn track(&self, track: Track) -> &[i16] {
        let track = if track == Track::HowlRear {
            Track::HowlFront
        } else {
            track
        };
        &self.loops[track as usize].samples
    }

    pub fn shot(&self, shot: Shot) -> &[i16] {
        &self.shots[shot.index()]
    }
}
