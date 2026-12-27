//! The whole city, put together from the areas it was made in. Each area is a
//! folder of its own, written by `tools/osm-import`, and `city.toml` beside them
//! says which ones there are. Opening any of them opens all: the streets, the
//! people and the names are joined here, once, and the blocks are found in the
//! folder they belong to when the car gets there.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::block::{Block, BlockId, PropKind};
use crate::codec::DecodeError;
use crate::fixtures::Fixtures;
use crate::life::LifeMap;
use crate::manifest::Manifest;
use crate::names::{MOST_NAMES, NamePlates, NameTable};
use crate::places::PlaceMap;
use crate::ring::Detail;
use crate::streets::{Street, StreetGraph};
use crate::walks::{Walk, WalkMap};

pub const CITY_FILE: &str = "city.toml";
/// Two cut ends closer than this are the same place, m.
const SAME_M: f32 = 0.6;

/// `city.toml`: the folders beside it that make one city.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Areas {
    pub areas: Vec<String>,
}

impl Areas {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| format!("{CITY_FILE}: {e}"))
    }

    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(self).map_err(|e| e.to_string())
    }
}

/// Where each block is on disk.
#[derive(Debug, Clone, Default)]
pub struct Shelves {
    folders: Vec<PathBuf>,
    of: HashMap<BlockId, usize>,
    /// From the number of a name in its area to the one in the whole city.
    names: Vec<Vec<u16>>,
}

impl Shelves {
    /// One folder with everything, `blocks/` and `far/`.
    pub fn single(folder: &Path) -> Self {
        Self {
            folders: vec![folder.to_owned()],
            ..Self::default()
        }
    }

    pub fn path(&self, id: BlockId, detail: Detail) -> PathBuf {
        let kind = match detail {
            Detail::Full => "blocks",
            Detail::Far => "far",
        };
        let folder = self.of.get(&id).copied().unwrap_or(0);
        let folder = self.folders.get(folder).map_or(Path::new(""), |f| f);
        folder.join(kind).join(format!("{}.dcb", id.name()))
    }

    /// Makes the labels of a block say the same in the names of the city.
    pub fn relabel(&self, block: &mut Block) {
        let shelf = self.of.get(&block.id).copied().unwrap_or(0);
        let Some(names) = self.names.get(shelf) else {
            return;
        };
        let new = |name: u16| {
            let none = MOST_NAMES as u16;
            names.get(usize::from(name)).copied().unwrap_or(none)
        };
        for prop in &mut block.props {
            match prop.kind {
                PropKind::NamePost => {
                    let mut plates = NamePlates::from_labels(prop.labels);
                    plates.names = plates.names.map(new);
                    prop.labels = plates.labels();
                }
                PropKind::Column => prop.labels[0] = new(prop.labels[0]),
                _ => {}
            }
        }
    }
}

/// The areas, before anything but their lists was read.
#[derive(Debug, Clone)]
pub struct City {
    /// Of all of them together.
    pub manifest: Manifest,
    areas: Vec<(PathBuf, Manifest)>,
}

fn read(folder: &Path, name: &str) -> Result<Vec<u8>, String> {
    let path = folder.join(name);
    std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
}

fn text(folder: &Path, name: &str) -> Result<String, String> {
    String::from_utf8(read(folder, name)?).map_err(|e| format!("{name}: {e}"))
}

impl City {
    /// `folder` is one of the areas, whose starting points come first. Alone,
    /// without a `city.toml` that names it, it is the whole map.
    pub fn open(folder: &Path) -> Result<Self, String> {
        let one = |folder: PathBuf| -> Result<(PathBuf, Manifest), String> {
            let manifest = Manifest::from_toml(&text(&folder, "world.toml")?);
            Ok((folder, manifest.map_err(|e| e.to_string())?))
        };
        let mut areas = vec![one(folder.to_owned())?];
        let own = folder.file_name().and_then(|n| n.to_str());
        let beside = folder.parent().unwrap_or(Path::new(""));
        if let Some(own) = own.filter(|_| beside.join(CITY_FILE).exists()) {
            let list = Areas::from_toml(&text(beside, CITY_FILE)?)?.areas;
            if list.iter().any(|name| name == own) {
                for name in list.iter().filter(|name| *name != own) {
                    areas.push(one(beside.join(name))?);
                }
            }
        }
        Ok(Self {
            manifest: together(&areas),
            areas,
        })
    }

    pub fn shelves(&self, names: &NameTable) -> Result<Shelves, String> {
        let mut out = Shelves::default();
        for (n, (folder, manifest)) in self.areas.iter().enumerate() {
            // Whoever has a block in full keeps it, whatever others saw of it.
            for id in manifest.block_ids() {
                out.of.insert(id, n);
            }
            out.folders.push(folder.clone());
            out.names.push(if self.areas.len() > 1 {
                let own = self.names_of(folder)?;
                let number = |t: &String| names.find(t).unwrap_or(MOST_NAMES as u16);
                own.texts().iter().map(number).collect()
            } else {
                Vec::new()
            });
        }
        if self.areas.len() == 1 {
            out.names.clear();
        }
        for (n, (_, manifest)) in self.areas.iter().enumerate() {
            for id in manifest.beyond_ids() {
                out.of.entry(id).or_insert(n);
            }
        }
        Ok(out)
    }

    fn names_of(&self, folder: &Path) -> Result<NameTable, String> {
        NameTable::decode(&read(folder, "names.bin")?).map_err(|e| format!("names.bin: {e}"))
    }

    fn each<T>(
        &self,
        name: &str,
        decode: impl Fn(&[u8]) -> Result<T, DecodeError>,
    ) -> Result<Vec<T>, String> {
        let one = |folder: &Path| {
            decode(&read(folder, name)?)
                .map_err(|e| format!("{}: {e}", folder.join(name).display()))
        };
        self.areas.iter().map(|(folder, _)| one(folder)).collect()
    }

    /// What the plates at the corners say.
    pub fn names(&self) -> Result<NameTable, String> {
        let all = self.each("names.bin", NameTable::decode)?;
        Ok(NameTable::new(
            all.iter().flat_map(|t| t.texts().iter().cloned()),
        ))
    }

    pub fn streets(&self) -> Result<StreetGraph, String> {
        Ok(join_streets(self.each("streets.bin", StreetGraph::decode)?))
    }

    pub fn walks(&self) -> Result<WalkMap, String> {
        Ok(join_walks(self.each("walks.bin", WalkMap::decode)?))
    }

    pub fn fixtures(&self) -> Result<Fixtures, String> {
        let all = self.each("fixtures.bin", Fixtures::decode)?;
        Ok(Fixtures {
            blocks: all.into_iter().flat_map(|f| f.blocks).collect(),
        })
    }

    pub fn life(&self) -> Result<LifeMap, String> {
        let mut out = LifeMap::default();
        for life in self.each("life.bin", LifeMap::decode)? {
            out.gatherings.extend(life.gatherings);
            out.sources.extend(life.sources);
            out.rides.extend(life.rides);
            out.shown.extend(life.shown);
            out.posts.extend(life.posts);
        }
        Ok(out)
    }

    /// A map of before the big map has none, and an invented one may not.
    pub fn places(&self) -> Result<PlaceMap, String> {
        let mut out = PlaceMap::default();
        let mut known = HashSet::new();
        for (folder, _) in &self.areas {
            if !folder.join("places.toml").exists() {
                continue;
            }
            let map = PlaceMap::from_toml(&text(folder, "places.toml")?)
                .map_err(|e| format!("places.toml: {e}"))?;
            // A district on both sides of a border is written once.
            let new = map.places.into_iter();
            out.places
                .extend(new.filter(|p| known.insert((p.kind, p.name.clone()))));
            out.outlines.extend(map.outlines);
        }
        Ok(out)
    }
}

fn together(areas: &[(PathBuf, Manifest)]) -> Manifest {
    let mut out = areas[0].1.clone();
    for (_, m) in &areas[1..] {
        out.blocks.extend(&m.blocks);
        out.beyond.extend(&m.beyond);
        out.spawns.extend(m.spawns.iter().cloned());
        for line in &m.attribution {
            if !out.attribution.contains(line) {
                out.attribution.push(line.clone());
            }
        }
    }
    let mut known = HashSet::new();
    out.blocks.retain(|id| known.insert(*id));
    out.beyond.retain(|id| known.insert(*id));
    out
}

fn away([ax, _, az]: [f32; 3], [bx, _, bz]: [f32; 3]) -> f32 {
    (ax - bx).hypot(az - bz)
}

/// Streets cut by the border of two areas are one street again.
fn join_streets(graphs: Vec<StreetGraph>) -> StreetGraph {
    let mut streets: Vec<Street> = Vec::new();
    // The ends that nobody else touches, by area: only a border leaves two such
    // ends in one place.
    let mut loose: Vec<(usize, u32, [f32; 3])> = Vec::new();
    let mut next = 0;
    for (area, graph) in graphs.into_iter().enumerate() {
        let first = next;
        let mut ends: BTreeMap<u32, (usize, [f32; 3])> = BTreeMap::new();
        for mut street in graph.streets {
            street.start_node += first;
            street.end_node += first;
            next = next.max(street.start_node + 1).max(street.end_node + 1);
            let points = [street.points.first(), street.points.last()];
            for (node, p) in [street.start_node, street.end_node].into_iter().zip(points) {
                let end = ends.entry(node).or_insert((0, [0.0; 3]));
                *end = (end.0 + 1, p.copied().unwrap_or_default());
            }
            streets.push(street);
        }
        let single = ends.into_iter().filter(|(_, (count, _))| *count == 1);
        loose.extend(single.map(|(node, (_, at))| (area, node, at)));
    }
    let mut same: HashMap<u32, u32> = HashMap::new();
    for (a, b) in pairs(&loose, |l| (l.0, l.2)) {
        same.insert(loose[b].1, loose[a].1);
    }
    for street in &mut streets {
        for node in [&mut street.start_node, &mut street.end_node] {
            *node = same.get(node).copied().unwrap_or(*node);
        }
    }
    for node in same
        .into_values()
        .collect::<std::collections::BTreeSet<_>>()
    {
        let mut here = (0..streets.len())
            .filter(|i| streets[*i].start_node == node || streets[*i].end_node == node);
        if let (Some(a), Some(b), None) = (here.next(), here.next(), here.next())
            && let Some(whole) = spliced(&streets[a], &streets[b], node)
        {
            streets[a] = whole;
            streets.swap_remove(b);
        }
    }
    StreetGraph { streets }
}

/// Two stretches that meet at a node as one, if they are the same street.
fn spliced(a: &Street, b: &Street, node: u32) -> Option<Street> {
    let alike = a.name == b.name
        && a.class == b.class
        && a.one_way == b.one_way
        && a.bus_lane == b.bus_lane
        && (a.width_m - b.width_m).abs() < 0.6;
    let turned = |s: &Street| {
        let mut s = s.clone();
        s.points.reverse();
        std::mem::swap(&mut s.start_node, &mut s.end_node);
        s
    };
    let (first, second) = match (a.end_node == node, b.start_node == node) {
        (true, true) => (a.clone(), b.clone()),
        (false, false) => (b.clone(), a.clone()),
        // Head to head: only a street for both ways can be turned around.
        _ if a.one_way => return None,
        (true, false) => (a.clone(), turned(b)),
        (false, true) => (turned(a), b.clone()),
    };
    if !alike || first.end_node != node || second.start_node != node {
        return None;
    }
    let mut points = first.points;
    points.extend(second.points.into_iter().skip(1));
    Some(Street {
        points,
        end_node: second.end_node,
        width_m: (a.width_m + b.width_m) / 2.0,
        ..first
    })
}

/// Which items of different areas are in the same place, each one at most once.
fn pairs<T>(items: &[T], of: impl Fn(&T) -> (usize, [f32; 3])) -> Vec<(usize, usize)> {
    let cell = |p: [f32; 3]| ((p[0] / 4.0).floor() as i32, (p[2] / 4.0).floor() as i32);
    let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let mut taken = vec![false; items.len()];
    let mut out = Vec::new();
    for (k, item) in items.iter().enumerate() {
        let (area, at) = of(item);
        let (x, z) = cell(at);
        let near = (x - 1..=x + 1).flat_map(|x| (z - 1..=z + 1).map(move |z| (x, z)));
        let mate = near
            .filter_map(|c| cells.get(&c))
            .flatten()
            .filter(|i| !taken[**i])
            .map(|i| (*i, of(&items[*i])))
            .filter(|(_, (other, p))| *other != area && away(*p, at) < SAME_M)
            .min_by(|a, b| away(a.1.1, at).total_cmp(&away(b.1.1, at)));
        if let Some((mate, _)) = mate {
            taken[mate] = true;
            taken[k] = true;
            out.push((mate, k));
        }
        cells.entry((x, z)).or_default().push(k);
    }
    out
}

/// People walk on over the border too.
fn join_walks(maps: Vec<WalkMap>) -> WalkMap {
    let mut out = WalkMap::default();
    let mut from = Vec::new();
    for (area, map) in maps.into_iter().enumerate() {
        from.extend(map.walks.iter().map(|_| area));
        out.walks.extend(map.walks);
        out.crossings.extend(map.crossings);
        out.lively.extend(map.lively);
    }
    // (walk, whether its end, area, place)
    let mut ends: Vec<(usize, bool, usize, [f32; 3])> = Vec::new();
    for (i, walk) in out.walks.iter().enumerate() {
        let (Some(a), Some(b)) = (walk.points.first(), walk.points.last()) else {
            continue;
        };
        if a != b {
            ends.extend([(i, false, from[i], *a), (i, true, from[i], *b)]);
        }
    }
    let met = pairs(&ends, |e| (e.2, e.3));
    // Each walk that was joined to another is where that one is now.
    let mut walks: Vec<Option<Walk>> = std::mem::take(&mut out.walks)
        .into_iter()
        .map(Some)
        .collect();
    let mut home: Vec<usize> = (0..walks.len()).collect();
    for (a, b) in met {
        let find = |mut i: usize| {
            while home[i] != i {
                i = home[i];
            }
            i
        };
        let (i, k) = (find(ends[a].0), find(ends[b].0));
        if i == k {
            continue;
        }
        let near = ends[a].3;
        let (Some(first), Some(second)) = (&walks[i], &walks[k]) else {
            continue;
        };
        if (first.kerb_m - second.kerb_m).abs() > 0.05 {
            continue;
        }
        let touches = |p: Option<&[f32; 3]>| p.is_some_and(|p| away(*p, near) < 2.0 * SAME_M);
        let mut points = first.points.clone();
        if !touches(points.last()) {
            points.reverse();
        }
        let mut rest = second.points.clone();
        if !touches(rest.first()) {
            rest.reverse();
        }
        if !touches(points.last()) || !touches(rest.first()) {
            continue;
        }
        points.extend(rest.into_iter().skip(1));
        walks[i] = Some(Walk {
            points,
            kerb_m: first.kerb_m,
        });
        walks[k] = None;
        home[k] = i;
    }
    out.walks = walks.into_iter().flatten().collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{BLANK, Prop};
    use crate::manifest::{Kerbs, Spawn};
    use crate::streets::StreetClass;

    fn street(name: &str, nodes: [u32; 2], xs: &[f32]) -> Street {
        Street {
            name: name.to_owned(),
            class: StreetClass::Residential,
            width_m: 8.0,
            one_way: false,
            bus_lane: false,
            start_node: nodes[0],
            end_node: nodes[1],
            points: xs.iter().map(|x| [*x, 0.0, 0.0]).collect(),
        }
    }

    fn graph(streets: Vec<Street>) -> StreetGraph {
        StreetGraph { streets }
    }

    #[test]
    fn a_street_cut_by_the_border_of_two_areas_is_whole_again() {
        let west = graph(vec![
            street("Reta", [0, 1], &[-90.0, 0.0]),
            street("Outra", [0, 2], &[-90.0, -200.0]),
        ]);
        // Drawn the other way round.
        let east = graph(vec![
            street("Reta", [7, 3], &[80.0, 0.01]),
            street("Fim", [7, 4], &[80.0, 300.0]),
        ]);
        let city = join_streets(vec![west.clone(), east]);
        assert_eq!(city.streets.len(), 3);
        let whole = city.streets.iter().find(|s| s.name == "Reta");
        let xs: Vec<f32> = whole.iter().flat_map(|s| &s.points).map(|p| p[0]).collect();
        assert_eq!(xs, [-90.0, 0.0, 80.0]);
        // Both ends still meet the streets they met.
        let ends = whole.map_or([0; 2], |s| [s.start_node, s.end_node]);
        for name in ["Outra", "Fim"] {
            let other = city.streets.iter().find(|s| s.name == name);
            assert!(
                other.is_some_and(|o| ends.contains(&o.start_node)),
                "{name}"
            );
        }
        // Alone, an area is left as it is.
        assert_eq!(join_streets(vec![west.clone()]), west);
    }

    #[test]
    fn one_way_streets_only_join_in_their_direction() {
        let one_way = |s: Street| Street { one_way: true, ..s };
        let west = one_way(street("Mão", [0, 1], &[-90.0, 0.0]));
        let on = one_way(street("Mão", [0, 1], &[0.0, 90.0]));
        let against = one_way(street("Mão", [0, 1], &[90.0, 0.0]));
        let count = |other: Street| {
            join_streets(vec![graph(vec![west.clone()]), graph(vec![other])])
                .streets
                .len()
        };
        assert_eq!([count(on), count(against)], [1, 2]);
        // Another name begins at the border: both keep it, and meet there.
        let named = one_way(street("Nova", [0, 1], &[0.0, 90.0]));
        let city = join_streets(vec![graph(vec![west.clone()]), graph(vec![named])]);
        assert_eq!(city.streets[0].end_node, city.streets[1].start_node);
    }

    #[test]
    fn people_walk_over_the_border() {
        let walk = |xs: &[f32], kerb_m| Walk {
            points: xs.iter().map(|x| [*x, 0.0, 0.0]).collect(),
            kerb_m,
        };
        let map = |walks| WalkMap {
            walks,
            ..WalkMap::default()
        };
        // Out over the border and back in on the same line, and one that only
        // ends there.
        let west = map(vec![
            walk(&[-50.0, 0.0], 2.0),
            walk(&[100.0, 180.0], 2.0),
            walk(&[-30.0, 0.0], 3.2),
        ]);
        let east = map(vec![walk(&[100.2, 50.0, 0.1], 2.0)]);
        let city = join_walks(vec![west, east]);
        let mut lengths: Vec<usize> = city.walks.iter().map(|w| w.points.len()).collect();
        lengths.sort_unstable();
        assert_eq!(lengths, [2, 5]);
    }

    fn write(root: &Path, name: &str, x: i32, texts: &[&str]) -> std::io::Result<()> {
        let folder = root.join(name);
        for kind in ["blocks", "far"] {
            std::fs::create_dir_all(folder.join(kind))?;
        }
        let id = BlockId { x, z: 0 };
        let names = NameTable::new(texts.iter().map(|t| (*t).to_owned()));
        let post = Prop {
            kind: PropKind::NamePost,
            position: [1.0, 0.0, 1.0],
            yaw: 0.0,
            scale: 1.0,
            labels: NamePlates {
                names: [names.texts().len() as u16 - 1, MOST_NAMES as u16],
                turn: 1.0,
            }
            .labels(),
            phase: None,
        };
        let block = Block {
            id,
            meshes: Vec::new(),
            colliders: Vec::new(),
            props: vec![post],
        };
        let manifest = Manifest {
            name: name.to_owned(),
            attribution: vec!["quem fez".to_owned()],
            origin_lat: 0.0,
            origin_lon: 0.0,
            base_altitude_m: 0.0,
            kerbs: Kerbs::Centre,
            blocks: vec![[x, 0]],
            beyond: vec![[x - 1, 0], [x + 1, 0]],
            spawns: vec![Spawn {
                name: name.to_owned(),
                position: [0.0; 3],
                yaw: 0.0,
            }],
        };
        std::fs::write(
            folder.join("blocks/").join(id.name() + ".dcb"),
            block.encode(),
        )?;
        std::fs::write(folder.join("names.bin"), names.encode())?;
        std::fs::write(folder.join("fixtures.bin"), Fixtures::of([&block]).encode())?;
        std::fs::write(
            folder.join("world.toml"),
            manifest.to_toml().unwrap_or_default(),
        )
    }

    #[test]
    fn opening_one_area_opens_the_city_it_belongs_to() {
        let root = std::env::temp_dir().join(format!("dc-city-{}", std::process::id()));
        let list = Areas {
            areas: vec!["a".to_owned(), "b".to_owned()],
        };
        let written = write(&root, "a", 0, &["Rua Um", "Rua Z"])
            .and_then(|()| write(&root, "b", 1, &["Av. Dois", "Rua M"]))
            .and_then(|()| write(&root, "alone", 5, &["Só"]))
            .and_then(|()| {
                std::fs::write(root.join(CITY_FILE), list.to_toml().unwrap_or_default())
            });
        assert!(written.is_ok(), "{written:?}");
        let alone = City::open(&root.join("alone")).map(|c| c.manifest.blocks);
        assert_eq!(alone, Ok(vec![[5, 0]]));
        let Ok(city) = City::open(&root.join("b")) else {
            panic!("no city");
        };
        assert_eq!(city.manifest.blocks, [[1, 0], [0, 0]]);
        // What one sees of the other from afar gives way to the real thing.
        assert_eq!(city.manifest.beyond, [[2, 0], [-1, 0]]);
        assert_eq!(city.manifest.spawns[0].name, "b");
        assert_eq!(city.manifest.attribution.len(), 1);
        let names = city.names().unwrap_or_default();
        assert_eq!(names.texts().len(), 4);
        let shelves = city.shelves(&names).unwrap_or_default();
        for (x, text) in [(0, "Rua Z"), (1, "Rua M")] {
            let id = BlockId { x, z: 0 };
            let bytes = std::fs::read(shelves.path(id, Detail::Full)).unwrap_or_default();
            let Ok(mut block) = Block::decode(&bytes) else {
                panic!("block {x}");
            };
            shelves.relabel(&mut block);
            let plates = NamePlates::from_labels(block.props[0].labels);
            assert_eq!(names.get(plates.names[0]), Some(text));
            assert_eq!(plates.names[1], MOST_NAMES as u16);
            assert_ne!(block.props[0].labels, BLANK);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
