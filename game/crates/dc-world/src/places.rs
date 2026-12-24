//! `places.toml`: what the big map shows besides the streets. Names of
//! districts, stations and famous buildings, and the outlines worth drawing.
//! The game adds its own points on top (`game/godot/city_map`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    /// Only a name, written over the streets.
    District,
    Landmark,
    Park,
    Metro,
}

impl PlaceKind {
    /// As the file and the game write it.
    pub fn key(self) -> &'static str {
        match self {
            Self::District => "district",
            Self::Landmark => "landmark",
            Self::Park => "park",
            Self::Metro => "metro",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub kind: PlaceKind,
    pub name: String,
    /// (x, z), m.
    pub at: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutlineKind {
    Green,
    Water,
    /// A famous one; the others would be too many.
    Building,
}

impl OutlineKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Water => "water",
            Self::Building => "building",
        }
    }
}

/// A patch of the map, already cut in triangles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    pub kind: OutlineKind,
    /// (x, z), dm: whole numbers keep the file short.
    pub corners: Vec<[i32; 2]>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaceMap {
    #[serde(default)]
    pub places: Vec<Place>,
    #[serde(default)]
    pub outlines: Vec<Outline>,
}

impl PlaceMap {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip_and_may_be_empty() {
        let map = PlaceMap {
            places: vec![Place {
                kind: PlaceKind::Metro,
                name: "Consolação".to_owned(),
                at: [-467.0, -366.5],
            }],
            outlines: vec![Outline {
                kind: OutlineKind::Green,
                corners: vec![[0, 0], [100, 0], [0, 100]],
            }],
        };
        let text = map.to_toml().unwrap_or_default();
        assert!(text.contains("kind = \"metro\""), "{text}");
        assert_eq!(PlaceMap::from_toml(&text), Ok(map));
        assert_eq!(PlaceMap::from_toml(""), Ok(PlaceMap::default()));
    }

    #[test]
    fn the_keys_are_what_the_file_says() {
        for kind in [
            PlaceKind::District,
            PlaceKind::Landmark,
            PlaceKind::Park,
            PlaceKind::Metro,
        ] {
            let place = Place {
                kind,
                name: String::new(),
                at: [0.0; 2],
            };
            let text = toml::to_string(&place).unwrap_or_default();
            assert!(text.contains(&format!("\"{}\"", kind.key())), "{text}");
        }
    }
}
