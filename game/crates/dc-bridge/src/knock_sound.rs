//! `DcKnockSound`: the noise of what a car knocks off the sidewalk.

use std::thread::JoinHandle;

use dc_audio::{Knock, knock};
use dc_world::PropKind;
use godot::classes::AudioStreamWav;
use godot::prelude::*;

use crate::car_sound::wav;

/// The samples of what each kind of thing sounds like.
type Sounds = Vec<(PropKind, Vec<i16>)>;

/// Starts to make all of them when created, on a thread of its own.
#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct DcKnockSound {
    making: Option<JoinHandle<Sounds>>,
    streams: Vec<(PropKind, Gd<AudioStreamWav>)>,
}

#[godot_api]
impl IRefCounted for DcKnockSound {
    fn init(_base: Base<RefCounted>) -> Self {
        let making = std::thread::spawn(|| {
            PropKind::ALL
                .into_iter()
                .filter_map(|kind| Some((kind, knock(sound_of(kind)?, 1))))
                .collect()
        });
        Self {
            making: Some(making),
            streams: Vec::new(),
        }
    }
}

#[godot_api]
impl DcKnockSound {
    /// By `dc_world::PropKind`; null for what never flies.
    #[func]
    fn stream(&mut self, kind: i64) -> Option<Gd<AudioStreamWav>> {
        if let Some(made) = self.making.take().and_then(|m| m.join().ok()) {
            let streams = made.iter().map(|(kind, sound)| (*kind, wav(sound, false)));
            self.streams = streams.collect();
        }
        let found = self.streams.iter().find(|(k, _)| *k as i64 == kind);
        found.map(|(_, stream)| stream.clone())
    }
}

impl Drop for DcKnockSound {
    fn drop(&mut self) {
        // Quitting unloads this library: see DcCarSound.
        if let Some(pending) = self.making.take() {
            let _ = pending.join();
        }
    }
}

fn sound_of(kind: PropKind) -> Option<Knock> {
    match kind {
        PropKind::Bin => Some(Knock::Bin),
        PropKind::Bags => Some(Knock::Bags),
        // Folding tables are sheet metal, like the signs.
        PropKind::Sign | PropKind::Table | PropKind::NamePost | PropKind::BusTotem => {
            Some(Knock::Sign)
        }
        PropKind::Phone => Some(Knock::Phone),
        PropKind::Cone => Some(Knock::Cone),
        PropKind::StreetLight
        | PropKind::TrafficLight
        | PropKind::GardenLamp
        | PropKind::Lantern
        | PropKind::Column
        | PropKind::AvenueLight
        | PropKind::OldLamp
        | PropKind::TripleLamp => Some(Knock::Phone),
        PropKind::Railing => Some(Knock::Sign),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_that_flies_makes_a_noise() {
        for kind in PropKind::ALL {
            let flies = kind.loose().or(kind.breaks()).is_some();
            assert_eq!(sound_of(kind).is_some(), flies, "{kind:?}");
        }
    }
}
