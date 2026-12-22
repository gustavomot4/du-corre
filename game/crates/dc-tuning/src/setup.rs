//! What the player put on a car, as it is saved.

use std::collections::BTreeMap;

use dc_vehicle::Damage;
use serde::{Deserialize, Serialize};

use crate::part::Slot;

/// Goes up when the file changes shape; older ones are brought along in
/// `Setup::from_toml`.
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub version: u32,
    /// Name of the car's sheet.
    pub car: String,
    /// Id of a `Paint`.
    pub paint: String,
    /// Part id by slot key. A slot that is not here has the original part.
    #[serde(default)]
    pub parts: BTreeMap<String, String>,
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
            parts: BTreeMap::new(),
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

    /// Fails on text that is not a saved garage or comes from a newer game.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let setup: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        if setup.version > VERSION {
            return Err(format!(
                "saved by a newer version of the game ({} > {VERSION})",
                setup.version
            ));
        }
        Ok(setup)
    }

    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|e| e.to_string())
    }
}

/// A colour of the paint shop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub id: &'static str,
    pub name: &'static str,
    /// sRGB, 0xRRGGBB.
    pub hex: u32,
}

impl Paint {
    /// The first one is the factory colour.
    pub const ALL: [Self; 12] = [
        Self::new("farol", "VERMELHO FAROL", 0xdf_42_25),
        Self::new("vinho", "VINHO BIXIGA", 0x6e_1a_26),
        Self::new("sodio", "LARANJA SÓDIO", 0xe0_7a_1c),
        Self::new("ipe", "AMARELO IPÊ", 0xe8_b8_1e),
        Self::new("trianon", "VERDE TRIANON", 0x1f_5a_3a),
        Self::new("giroflex", "AZUL GIROFLEX", 0x1f_5f_d6),
        Self::new("marginal", "AZUL MARGINAL", 0x1b_2c_4f),
        Self::new("areia", "BEGE AREIA", 0xc4_b0_8a),
        Self::new("garoa", "PRATA GAROA", 0xa9_b0_b8),
        Self::new("concreto", "CINZA CONCRETO", 0x5b_5f_63),
        Self::new("padaria", "BRANCO PADARIA", 0xe9_e6_dc),
        Self::new("asfalto", "PRETO ASFALTO", 0x14_15_18),
    ];

    const fn new(id: &'static str, name: &'static str, hex: u32) -> Self {
        Self { id, name, hex }
    }

    /// The factory colour if there is no such id.
    pub fn find(id: &str) -> &'static Self {
        Self::ALL
            .iter()
            .find(|p| p.id == id)
            .unwrap_or(&Self::ALL[0])
    }
}
