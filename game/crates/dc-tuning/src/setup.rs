//! What the player put on a car, as it is saved.

use std::collections::BTreeMap;

use dc_vehicle::Damage;
use serde::{Deserialize, Serialize};

use crate::knob::Knob;
use crate::paint::{Paint, Tint};
use crate::part::{Slot, current_id};

/// Goes up when the file changes shape; older ones are brought along in
/// `Setup::update`. Version 2 brought the other colours, the fine tuning and
/// the turbo on a shelf of its own; version 3, more than one car.
const VERSION: u32 = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub version: u32,
    /// Name of the car's sheet.
    pub car: String,
    /// Id of the `Paint` of the body.
    pub paint: String,
    /// Colours of everything else, by the key of its `Tint`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tints: BTreeMap<String, String>,
    /// Part id by slot key. A slot that is not here has the original part.
    #[serde(default)]
    pub parts: BTreeMap<String, String>,
    /// Steps by the key of its `Knob`. One that is not here is where the part
    /// came.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tuning: BTreeMap<String, i32>,
    /// What crashes did to it since the last repair.
    #[serde(default, skip_serializing_if = "Damage::is_none")]
    pub damage: Damage,
}

impl Setup {
    /// The car as it left the factory.
    pub fn stock(car: &str) -> Self {
        Self {
            version: VERSION,
            car: car.to_owned(),
            paint: Paint::ALL[0].id.to_owned(),
            tints: BTreeMap::new(),
            parts: BTreeMap::new(),
            tuning: BTreeMap::new(),
            damage: Damage::default(),
        }
    }

    pub fn part(&self, slot: Slot) -> Option<&str> {
        self.parts.get(slot.key()).map(String::as_str)
    }

    /// `None` puts the original back.
    pub fn put(&mut self, slot: Slot, part: Option<&str>) {
        match part {
            Some(id) => {
                self.parts.insert(slot.key().to_owned(), id.to_owned());
            }
            None => {
                self.parts.remove(slot.key());
            }
        }
    }

    /// The colour the player chose, or the one it has without a choice; `None`
    /// is the material it came in.
    pub fn tint(&self, tint: Tint) -> Option<&'static Paint> {
        let body = Paint::find(&self.paint);
        if tint == Tint::Body {
            return Some(body);
        }
        self.tints
            .get(tint.key())
            .and_then(|id| tint.find(id))
            .or_else(|| tint.default_for(body))
    }

    /// `None`, or a colour that does not exist, goes back to the original.
    pub fn set_tint(&mut self, tint: Tint, id: Option<&str>) {
        let found = id.and_then(|id| tint.find(id));
        if tint == Tint::Body {
            self.paint = found.unwrap_or(&Paint::ALL[0]).id.to_owned();
        } else if let Some(paint) = found {
            self.tints
                .insert(tint.key().to_owned(), paint.id.to_owned());
        } else {
            self.tints.remove(tint.key());
        }
    }

    pub fn step(&self, knob: Knob) -> i32 {
        let (least, most) = knob.range();
        self.tuning
            .get(knob.key())
            .map_or(0, |step| (*step).clamp(least, most))
    }

    pub fn turn(&mut self, knob: Knob, step: i32) {
        let (least, most) = knob.range();
        match step.clamp(least, most) {
            0 => self.tuning.remove(knob.key()),
            step => self.tuning.insert(knob.key().to_owned(), step),
        };
    }

    /// Brings a file of an older game along.
    pub fn update(&mut self) {
        for (slot, id) in std::mem::take(&mut self.parts) {
            let id = current_id(&id);
            // A part that changed shelf takes its new place.
            let shelf = id.split('/').next().unwrap_or(&slot);
            self.parts.insert(shelf.to_owned(), id.to_owned());
        }
        self.version = VERSION;
    }
}

/// Every car the player keeps: the one being driven and the others, as they were
/// parked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    #[serde(flatten)]
    pub car: Setup,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parked: Vec<Setup>,
}

impl Fleet {
    pub fn all(&self) -> impl Iterator<Item = &Setup> {
        std::iter::once(&self.car).chain(&self.parked)
    }

    /// Brings a file of an older game along. A car is kept once.
    pub fn update(&mut self) {
        self.car.update();
        let mut seen = vec![self.car.car.clone()];
        self.parked.retain_mut(|setup| {
            setup.update();
            let new = !seen.contains(&setup.car);
            seen.push(setup.car.clone());
            new
        });
    }

    /// Fails on text that is not a saved garage or comes from a newer game.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let mut fleet: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        if fleet.car.version > VERSION {
            return Err(format!(
                "saved by a newer version of the game ({} > {VERSION})",
                fleet.car.version
            ));
        }
        fleet.update();
        Ok(fleet)
    }

    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|e| e.to_string())
    }
}
