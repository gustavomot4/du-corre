//! All the parts there are.

use std::collections::BTreeMap;

use crate::part::{Part, PartError, Slot};

/// Written by `build.rs`: the id and the text of every sheet.
const SHEETS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/parts.rs"));

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    parts: BTreeMap<String, Part>,
}

impl Catalog {
    /// The parts that ship with the game.
    pub fn shipped() -> Result<Self, PartError> {
        Self::from_sheets(SHEETS.iter().copied())
    }

    pub fn from_sheets<'a>(
        sheets: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, PartError> {
        let parts = sheets
            .into_iter()
            .map(|(id, text)| Ok((id.to_owned(), Part::from_toml(id, text)?)))
            .collect::<Result<_, PartError>>()?;
        Ok(Self { parts })
    }

    pub fn get(&self, id: &str) -> Option<&Part> {
        self.parts.get(id)
    }

    pub fn all(&self) -> impl Iterator<Item = &Part> {
        self.parts.values()
    }

    /// What fits a slot, in the order of the shelf.
    pub fn of(&self, slot: Slot) -> Vec<&Part> {
        let mut found: Vec<&Part> = self.all().filter(|p| p.slot() == Some(slot)).collect();
        found.sort_by_key(|p| p.order);
        found
    }
}
