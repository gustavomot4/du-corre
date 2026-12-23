//! `world.toml`: what a generated map contains and who to credit.

use serde::{Deserialize, Serialize};

use crate::block::BlockId;

/// Where a car can start: on the road, facing along it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    pub name: String,
    pub position: [f32; 3],
    /// Around +Y from -Z, positive to the left, radians.
    pub yaw: f32,
}

/// What kind of place it is, as far as cars left along the kerb go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kerbs {
    /// Offices and car parks: a few cars by day, hardly any at night.
    #[default]
    Centre,
    /// Well-off homes, each with its own garage.
    Homes,
    /// The outskirts, where the street is the garage.
    Outskirts,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    /// Shown in the credits; the map data's licence requires it.
    pub attribution: Vec<String>,
    pub origin_lat: f64,
    pub origin_lon: f64,
    /// Altitude of y = 0, metres above sea level.
    pub base_altitude_m: f32,
    #[serde(default)]
    pub kerbs: Kerbs,
    /// Blocks on disk: `blocks/<x>_<z>.dcb` in full, `far/<x>_<z>.dcb` simplified.
    pub blocks: Vec<[i32; 2]>,
    /// Only in `far/`: what one sees over the walls where the map ends.
    #[serde(default)]
    pub beyond: Vec<[i32; 2]>,
    pub spawns: Vec<Spawn>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestError {
    Parse(String),
    Invalid(&'static str),
}

impl core::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Parse(why) => write!(f, "world.toml: {why}"),
            Self::Invalid(what) => write!(f, "world.toml: {what}"),
        }
    }
}

impl std::error::Error for ManifestError {}

impl Manifest {
    pub fn from_toml(text: &str) -> Result<Self, ManifestError> {
        let manifest: Self =
            toml::from_str(text).map_err(|e| ManifestError::Parse(e.to_string()))?;
        if manifest.attribution.is_empty() {
            return Err(ManifestError::Invalid("attribution is required"));
        }
        if manifest.blocks.is_empty() || manifest.spawns.is_empty() {
            return Err(ManifestError::Invalid("needs blocks and a spawn"));
        }
        Ok(manifest)
    }

    pub fn to_toml(&self) -> Result<String, ManifestError> {
        toml::to_string(self).map_err(|e| ManifestError::Parse(e.to_string()))
    }

    pub fn block_ids(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.blocks.iter().map(|[x, z]| BlockId { x: *x, z: *z })
    }

    pub fn beyond_ids(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.beyond.iter().map(|[x, z]| BlockId { x: *x, z: *z })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Manifest {
        Manifest {
            name: "Paulista".to_owned(),
            attribution: vec!["© colaboradores do OpenStreetMap (ODbL)".to_owned()],
            origin_lat: -23.56,
            origin_lon: -46.65,
            base_altitude_m: 800.0,
            kerbs: Kerbs::Outskirts,
            beyond: vec![[1, 0]],
            blocks: vec![[0, 0], [-1, 2]],
            spawns: vec![Spawn {
                name: "Av. Paulista".to_owned(),
                position: [1.0, 2.0, 3.0],
                yaw: 0.5,
            }],
        }
    }

    #[test]
    fn survives_a_round_trip_and_requires_credit() {
        let text = sample().to_toml().unwrap_or_default();
        assert_eq!(Manifest::from_toml(&text), Ok(sample()));
        let mut silent = sample();
        silent.attribution.clear();
        let text = silent.to_toml().unwrap_or_default();
        assert!(Manifest::from_toml(&text).is_err());
    }
}
