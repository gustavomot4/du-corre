//! Everything that can stop the importer, with enough context to act on it.

use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("OpenStreetMap XML: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("OpenStreetMap data: {0}")]
    Osm(&'static str),
    #[error("elevation model: {0}")]
    Tiff(#[from] tiff::TiffError),
    #[error("elevation model: {0}")]
    Dem(&'static str),
    #[error("{path}: {source}")]
    Decode {
        path: PathBuf,
        source: dc_world::DecodeError,
    },
    #[error(transparent)]
    Manifest(#[from] dc_world::ManifestError),
    #[error("places.toml: {0}")]
    Places(String),
    #[error("image: {0}")]
    Png(#[from] png::EncodingError),
    #[error("no street called {0:?} in the map; cannot place a spawn on it")]
    MissingStreet(String),
    #[error("{path}: {what}")]
    Area { path: PathBuf, what: String },
    #[error("no area called {0:?}; there are {1}")]
    NoArea(String, String),
    #[error("{0}")]
    City(String),
    #[error("{0} and {1} both have the block {2}")]
    Shared(String, String, String),
    #[error("{0} is missing: `osm-import seam` makes it, once")]
    NoSeam(PathBuf),
    #[error(transparent)]
    Shops(#[from] dc_world::ShopsError),
    #[error("shops.toml has no market {0:?}")]
    NoMarket(&'static str),
    #[error("areas/mixes.toml has no mix {0:?}")]
    NoMix(String),
    #[error("areas/mixes.toml: {0}")]
    Mixes(String),
    #[error("thread pool: {0}")]
    Threads(#[from] rayon::ThreadPoolBuildError),
    #[error("{0}")]
    Usage(String),
    #[error("{0} check(s) failed")]
    Failed(usize),
}

impl ImportError {
    pub fn io(path: &Path) -> impl FnOnce(std::io::Error) -> Self + '_ {
        move |source| Self::Io {
            path: path.to_owned(),
            source,
        }
    }
}

pub type Result<T> = std::result::Result<T, ImportError>;
