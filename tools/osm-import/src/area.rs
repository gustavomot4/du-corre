//! The areas the city is made in. Paulista and the centre are in `plan.rs`,
//! with the shrinking between them; every other one is a folder in `areas/`,
//! where it says what it is, stays where and as large as it is in the real city
//! and brings its piece of OpenStreetMap along.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::canal;
use crate::error::{ImportError, Result};
use crate::geo::{P2, Rect, Region};
use crate::graph::{self, Wish};
use crate::plan;
use crate::shrink::{Greens, Lawn, Place, Plan, Row, Slide, Stretch};
use crate::typology::{Known, Quarter, Quarters};

/// The folder of the area that was here first.
pub const FIRST: &str = "paulista";
const FILE: &str = "area.toml";
/// Its piece of OpenStreetMap, packed.
const MAP: &str = "map.osm.gz";
/// Lawns, squares and trees that OpenStreetMap does not have, in its own format.
const OWN: &str = "own.osm";
/// The bare ground of an area that was surveyed from the air, finer than the
/// elevation model the others share.
const RELIEF: &str = "relief.tif";
const CROWNS: &str = "crowns.png";
/// Around an area everything keeps its real size too, m.
const AROUND_M: f64 = 2000.0;

/// `area.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Told {
    name: String,
    /// Part of the city. Until then it is only built when asked for, and the
    /// others keep their borders closed to it.
    ready: bool,
    /// Rows of blocks: z, and the first and the last x. A row with a hole in it
    /// comes twice.
    rows: Vec<[i32; 3]>,
    /// OpenStreetMap ways that would end in mid air or lead nowhere, and points that
    /// lose what the map says of them.
    #[serde(default)]
    gone: Vec<i64>,
    /// Streets that climb to a bridge before the map says so.
    #[serde(default)]
    raised: Vec<Stretch>,
    /// Streets that go down to a tunnel before it starts.
    #[serde(default)]
    sunk: Vec<Stretch>,
    /// The tunnels one can drive through; the others are left out.
    #[serde(default)]
    tunnels: Vec<i64>,
    /// Footways round a square, the floor of which they are.
    #[serde(default)]
    paved: Vec<i64>,
    /// Their ramps and the streets above them are drawn too near to each other.
    #[serde(default)]
    room: bool,
    /// The parks behind a railing, by OpenStreetMap area.
    #[serde(default)]
    railed: Vec<i64>,
    /// Where the trees are not as thick as elsewhere; the first that holds counts.
    #[serde(default, rename = "lawn")]
    lawns: Vec<Lawn>,
    /// The river, the railways, the power lines and the green boards are built.
    #[serde(default)]
    works: bool,
    /// The banks of that river are slabs of concrete.
    #[serde(default)]
    lined: bool,
    /// Between the end of a centre that was made smaller and the real places.
    slide: Option<Drawn>,
    /// Rows of palms.
    #[serde(default, rename = "palms")]
    palms: Vec<Row>,
    /// Parts of the border where the two sides show different places, since the
    /// centre is shrunk: x0, z0, x1, z1. Nobody passes there.
    #[serde(default)]
    shut: Vec<[f64; 4]>,
    /// Its railways, if they are built.
    rails: Option<Railways>,
    /// Rivers between walls of concrete, below the streets on their banks.
    #[serde(default, rename = "canal")]
    canals: Vec<canal::Ask>,
    /// The green boards alone, where `works` is not asked for.
    #[serde(default)]
    boards: bool,
    /// The football pitches and the flights of steps are built.
    #[serde(default)]
    pitches: bool,
    /// The stairs, footbridges, fuel stations and tolls of `roadside.rs`.
    #[serde(default)]
    roadside: bool,
    #[serde(default, rename = "spawn")]
    spawns: Vec<Wish>,
    /// Which ordinary buildings it has, one of `areas/mixes.toml`, and where it
    /// has others.
    mix: Option<String>,
    #[serde(default, rename = "quarter")]
    quarters: Vec<Quarter>,
    /// Ordinary buildings that must be of some kind, beside those people know.
    #[serde(default, rename = "building")]
    known: Vec<Known>,
}

/// `shrink::Slide`, as it is written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Drawn {
    z: P2,
    by: Vec<[f64; 3]>,
}

/// What the map does not say about the railways of an area.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Railways {
    /// Buildings of OpenStreetMap that are a roof over the tracks.
    #[serde(default)]
    pub halls: Vec<i64>,
    /// Those of them with a broad band of red sheets round the roof.
    #[serde(default)]
    pub red: Vec<i64>,
}

pub struct Area {
    pub id: String,
    pub name: String,
    pub ready: bool,
    pub region: Region,
    pub plan: Plan,
    pub spawns: Vec<Wish>,
    pub quarters: Quarters,
    pub shut: Vec<Rect>,
    pub rails: Option<Railways>,
    pub canals: Vec<canal::Ask>,
    pub boards: bool,
    pub pitches: bool,
    pub roadside: bool,
    /// Its own ground, if it was measured.
    pub relief: Option<PathBuf>,
    /// Its trees, if somebody measured them.
    pub crowns: Option<PathBuf>,
    /// Where its extract is, if it has one in the repository.
    map: Option<PathBuf>,
}

impl Area {
    fn first() -> Result<Self> {
        Ok(Self {
            id: FIRST.to_owned(),
            name: "Paulista".to_owned(),
            ready: true,
            region: plan::REGION,
            plan: plan::CITY,
            spawns: graph::first_spawns(),
            quarters: Quarters::first()?,
            shut: Vec::new(),
            rails: None,
            canals: Vec::new(),
            boards: false,
            pitches: false,
            roadside: false,
            relief: None,
            crowns: None,
            map: None,
        })
    }

    fn read(folder: &Path, id: &str) -> Result<Self> {
        let path = folder.join(id).join(FILE);
        let text = std::fs::read_to_string(&path).map_err(ImportError::io(&path))?;
        let bad = |what: String| ImportError::Area {
            path: path.clone(),
            what,
        };
        let told: Told = toml::from_str(&text).map_err(|e| bad(e.to_string()))?;
        let region = Region::of_rows(&told.rows)
            .ok_or_else(|| bad("rows need a block, and the first x before the last".to_owned()))?;
        // Lives as long as the program, which reads each area once.
        let whole = Place {
            from: region.rect().grown(AROUND_M),
            by: [0.0; 2],
        };
        Ok(Self {
            id: id.to_owned(),
            name: told.name,
            ready: told.ready,
            region,
            plan: Plan {
                places: Vec::leak(vec![whole]),
                streets: &[],
                gone: Vec::leak(told.gone),
                works: told.works,
                raised: Vec::leak(told.raised),
                sunk: Vec::leak(told.sunk),
                tunnels: Vec::leak(told.tunnels),
                paved: Vec::leak(told.paved),
                room: told.room,
                lined: told.lined,
                slide: told.slide.map(|s| Slide {
                    z: s.z,
                    by: Vec::leak(s.by),
                }),
                greens: Some(Greens {
                    railed: Vec::leak(told.railed),
                    lawns: Vec::leak(told.lawns),
                    palms: Vec::leak(told.palms),
                }),
            },
            spawns: told.spawns,
            quarters: Quarters::of(told.mix.as_deref(), &told.quarters)?.knowing(&told.known)?,
            shut: told
                .shut
                .iter()
                .map(|[x0, z0, x1, z1]| Rect {
                    min: [*x0, *z0],
                    max: [*x1, *z1],
                })
                .collect(),
            rails: told.rails,
            canals: told.canals,
            boards: told.boards || told.works,
            pitches: told.pitches,
            roadside: told.roadside,
            relief: Some(folder.join(id).join(RELIEF)).filter(|path| path.is_file()),
            crowns: Some(folder.join(id).join(CROWNS)).filter(|path| path.is_file()),
            map: Some(folder.join(id).join(MAP)),
        })
    }
}

/// All of them, the first one first and the others by name.
pub struct Atlas {
    pub areas: Vec<Area>,
    folder: PathBuf,
}

impl Atlas {
    pub fn read(folder: &Path) -> Result<Self> {
        let mut ids: Vec<String> = Vec::new();
        for entry in std::fs::read_dir(folder).map_err(ImportError::io(folder))? {
            let entry = entry.map_err(ImportError::io(folder))?;
            if entry.path().join(FILE).is_file()
                && let Ok(name) = entry.file_name().into_string()
            {
                ids.push(name);
            }
        }
        ids.sort();
        let mut areas = vec![Area::first()?];
        for id in ids {
            areas.push(Area::read(folder, &id)?);
        }
        let out = Self {
            areas,
            folder: folder.to_owned(),
        };
        out.check()?;
        Ok(out)
    }

    /// No block in two areas, whether they are ready or not.
    fn check(&self) -> Result<()> {
        for (n, a) in self.areas.iter().enumerate() {
            for b in &self.areas[n + 1..] {
                if let Some(id) = a.region.blocks().find(|id| b.region.has(*id)) {
                    return Err(ImportError::Shared(
                        a.id.clone(),
                        b.id.clone(),
                        format!("{}, {}", id.x, id.z),
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn find(&self, id: &str) -> Result<&Area> {
        let known = || self.areas.iter().map(|a| a.id.as_str()).collect::<Vec<_>>();
        self.areas
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(|| ImportError::NoArea(id.to_owned(), known().join(", ")))
    }

    /// As if it was not ready yet.
    pub fn leave_out(&mut self, id: &str) -> Result<()> {
        self.find(id)?;
        for area in self.areas.iter_mut().filter(|a| a.id == id) {
            area.ready = false;
        }
        Ok(())
    }

    pub fn ready(&self) -> impl Iterator<Item = &Area> {
        self.areas.iter().filter(|a| a.ready)
    }

    /// The ready areas that share a border with this one.
    pub fn neighbours(&self, area: &Area) -> Vec<&Area> {
        self.ready()
            .filter(|a| a.id != area.id && a.region.touches(area.region))
            .collect()
    }

    /// What is in OpenStreetMap around this area, as text. The neighbours come
    /// too, always in the same order, so that both sides of a border are made
    /// from the same streets even if one of them was brought up to date.
    pub fn maps(&self, area: &Area, beside: &[&Area]) -> Result<Vec<String>> {
        let files = self.map_files(area, beside);
        files.iter().map(|path| unpacked(path)).collect()
    }

    fn map_files(&self, area: &Area, beside: &[&Area]) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for a in &self.areas {
            if a.id != area.id && !beside.iter().any(|b| b.id == a.id) {
                continue;
            }
            if let Some(path) = &a.map {
                let own = path.with_file_name(OWN);
                out.push(path.clone());
                out.extend(Some(own).filter(|path| path.is_file()));
            }
        }
        out
    }

    /// Every file of the repository that this area is made from. Whoever keeps an
    /// area while none of them changes counts on this list: a new kind of file
    /// belongs here too.
    pub fn files(&self, area: &Area, beside: &[&Area]) -> Vec<PathBuf> {
        let told = area.map.iter().map(|path| path.with_file_name(FILE));
        let measured = area.relief.iter().chain(&area.crowns).cloned();
        let seams = beside.iter().map(|b| self.seam(area, b));
        let mut out: Vec<PathBuf> = told.chain(measured).collect();
        out.extend(self.map_files(area, beside));
        out.extend(seams);
        out
    }

    /// The heights both sides of a border keep to.
    pub fn seam(&self, a: &Area, b: &Area) -> PathBuf {
        let (first, second) = if a.id < b.id { (a, b) } else { (b, a) };
        let name = format!("{}-{}.txt", first.id, second.id);
        self.folder.join("seams").join(name)
    }
}

/// A file of OpenStreetMap, packed or not.
pub fn unpacked(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(ImportError::io(path))?;
    let mut text = String::new();
    if bytes.starts_with(&[0x1f, 0x8b]) {
        flate2::read::GzDecoder::new(&bytes[..])
            .read_to_string(&mut text)
            .map_err(ImportError::io(path))?;
    } else {
        text = String::from_utf8(bytes).map_err(|_| ImportError::Osm("the file is not text"))?;
    }
    Ok(text)
}

/// Where to put a car, for the graph.
pub fn wish(name: &str, street: &str, near: P2, toward: P2) -> Wish {
    Wish {
        name: name.to_owned(),
        street: street.to_owned(),
        near,
        toward,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::collections::HashMap;

    use rayon::prelude::*;

    use super::*;
    use crate::seam::Seam;

    /// What is in the repository must be ready to build.
    #[test]
    fn the_areas_do_not_overlap_and_their_borders_are_written_down() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("areas");
        let atlas = Atlas::read(&folder).unwrap();
        assert_eq!(atlas.areas[0].id, FIRST);
        for area in atlas.ready() {
            assert!(!area.spawns.is_empty(), "{} has no spawn", area.id);
            for other in atlas.neighbours(area) {
                let border = area.region.open_to(vec![other.region]);
                let seam = Seam::read(&atlas.seam(area, other)).unwrap();
                assert!(seam.covers(border), "{} and {}", area.id, other.id);
            }
        }
        assert!(atlas.find("atlantida").is_err());
    }

    /// An area that is not made again when one of its files changes would stay as
    /// it was in the game.
    #[test]
    fn an_area_knows_every_file_it_is_made_from() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("areas");
        let atlas = Atlas::read(&folder).unwrap();
        for area in &atlas.areas {
            let beside = atlas.neighbours(area);
            let files = atlas.files(area, &beside);
            assert!(files.iter().all(|path| path.is_file()), "{files:?}");
            assert_eq!(
                files
                    .iter()
                    .filter(|p| p.starts_with(folder.join("seams")))
                    .count(),
                beside.len()
            );
            if area.id == FIRST {
                continue;
            }
            for entry in std::fs::read_dir(folder.join(&area.id)).unwrap() {
                let path = entry.unwrap().path();
                // The scripts that wrote the others.
                let script = path.extension().is_some_and(|end| end == "py");
                assert!(script || files.contains(&path), "{}", path.display());
            }
            for b in beside.iter().filter_map(|b| b.map.as_ref()) {
                assert!(files.contains(b), "{} without {}", area.id, b.display());
            }
        }
    }

    /// Extracts are read together, and what is in more than one counts once. What
    /// somebody drew by hand needs a number that no neighbour uses for something
    /// else, or the streets of one area turn up in the middle of another.
    #[test]
    fn a_number_means_the_same_in_every_extract() {
        /// Below this the numbers are given out by OpenStreetMap.
        const DRAWN: i64 = 100_000_000_000;
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("areas");
        let atlas = Atlas::read(&folder).unwrap();
        let maps: Vec<_> = atlas.areas.iter().filter(|a| a.map.is_some()).collect();
        let drawn: Vec<Vec<(String, String)>> = maps
            .par_iter()
            .map(|area| {
                let text = unpacked(area.map.as_ref().unwrap()).unwrap();
                let one = |kind: &str| -> Vec<(String, String)> {
                    let start = format!("<{kind} id=\"");
                    let ends = if kind == "node" {
                        [">", ">"]
                    } else {
                        ["<tag", "</"]
                    };
                    let read = |rest: &str| {
                        let (id, rest) = rest.split_once('"')?;
                        let what = ends
                            .iter()
                            .try_fold(rest, |rest, end| rest.split(end).next())?;
                        let drawn = id.parse::<i64>().ok()? >= DRAWN;
                        drawn.then(|| {
                            (
                                format!("{kind} {id}"),
                                what.trim_end_matches('/').to_owned(),
                            )
                        })
                    };
                    text.split(&start).skip(1).filter_map(read).collect()
                };
                [one("node"), one("way"), one("relation")].concat()
            })
            .collect();
        let mut known: HashMap<&str, (&str, &str)> = HashMap::new();
        for (area, list) in maps.iter().zip(&drawn) {
            for (id, what) in list {
                let (first, there) = known.entry(id).or_insert((&area.id, what));
                assert!(*there == what, "{id} in {first} and in {}", area.id);
            }
        }
    }
}
