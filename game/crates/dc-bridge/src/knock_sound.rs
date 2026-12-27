//! `DcKnockSound`: the noise of what a car knocks off the sidewalk.

use dc_audio::{Knock, knock};
use dc_world::PropKind;
use godot::classes::AudioStreamWav;
use godot::prelude::*;

use crate::car_sound::wav;

/// Makes all of them when created, which takes a few milliseconds: do it while
/// the city loads.
#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct DcKnockSound {
    streams: Vec<(PropKind, Gd<AudioStreamWav>)>,
}

#[godot_api]
impl IRefCounted for DcKnockSound {
    fn init(_base: Base<RefCounted>) -> Self {
        let streams = PropKind::ALL
            .into_iter()
            .filter_map(|kind| Some((kind, wav(&knock(sound_of(kind)?, 1), false))))
            .collect();
        Self { streams }
    }
}

#[godot_api]
impl DcKnockSound {
    /// By `dc_world::PropKind`; null for what never flies.
    #[func]
    fn stream(&self, kind: i64) -> Option<Gd<AudioStreamWav>> {
        let found = self.streams.iter().find(|(k, _)| *k as i64 == kind);
        found.map(|(_, stream)| stream.clone())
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
