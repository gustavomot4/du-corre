//! `osm-import`: OpenStreetMap and an elevation model in, map blocks out.

mod adverts;
mod airport;
mod anhembi;
mod area;
mod arena;
mod atlas;
mod autodrome;
mod avenue;
mod banks;
mod barriers;
mod beds;
mod bento;
mod boards;
mod border;
mod build;
mod buildings;
mod canal;
mod canopy;
mod college;
mod decks;
mod dem;
mod dressing;
mod error;
mod far;
mod field;
mod geo;
mod graph;
mod graves;
mod ground;
mod guides;
mod iron;
mod julio;
mod kiosks;
mod kit;
mod landmarks;
mod lettering;
mod life;
mod luz;
mod madalena;
mod marginal;
mod market;
mod markings;
mod mesh;
mod old_town;
mod osm;
mod paving;
mod pitches;
mod plan;
mod plates;
mod platforms;
mod poly;
mod power;
mod preview;
mod props;
mod quercia;
mod rails;
mod ramps;
mod river;
mod roadside;
mod sambadrome;
mod sculpt;
mod se_square;
mod seam;
#[cfg(test)]
mod shop_tests;
mod shrink;
mod signals;
mod signs;
mod station;
mod stayed;
mod storefront;
mod street_art;
mod streets;
mod style;
mod terrain;
#[cfg(test)]
mod tests;
mod tidy;
mod tracks;
mod trades;
mod trains;
mod trench;
mod typology;
mod typology_dress;
#[cfg(test)]
mod typology_tests;
mod venue;
mod verify;
mod walks;
mod watch_towers;
mod wires;
mod woods;
mod yards;

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use area::{Area, Atlas};
use dc_world::{Areas, Block, BlockId, CITY_FILE, Manifest};
use error::{ImportError, Result};
use osm::Osm;
use rayon::prelude::*;
use seam::Seam;

const USAGE: &str = "\
osm-import areas
osm-import build   [--area ID,ID...] [--osm FILE,FILE...] [--dem FILE] [--world FOLDER]
                   [--without ID,ID...] [--missing] [--check]
                   [--blocks X0,X1,Z0,Z1 --out FOLDER]
osm-import inputs  [--osm FILE,FILE...] [--dem FILE] [--without ID,ID...]
osm-import seam    --area ID --with ID [--osm FILE,FILE...] [--dem FILE]
osm-import autodrome [--dem FILE] [--out FOLDER]
osm-import preview [--out FOLDER] [--png FILE] [--kind top|height|eye] [--far]
                   [--at X,Z] [--size METRES] [--yaw DEGREES] [--pitch DEGREES] [--up METRES]
osm-import verify  [--world FOLDER [--borders] | --out FOLDER]

The areas are those of tools/osm-import/areas (--areas FOLDER), and `paulista`.
Without --area, `build` makes the ones that are ready, but for those of --without.
With --missing it leaves alone those the world already has. `inputs` tells what each
of them is made from, for whoever wants to know which ones a change concerns.";

/// `--name value` pairs; a flag without a value is empty.
struct Arguments(BTreeMap<String, String>);

impl Arguments {
    fn parse(words: &[String], known: &[&str], flags: &[&str]) -> Result<Self> {
        let mut out = BTreeMap::new();
        let mut words = words.iter();
        while let Some(word) = words.next() {
            let name = word.strip_prefix("--").unwrap_or_default();
            let value = if flags.contains(&name) {
                String::new()
            } else if known.contains(&name) {
                words
                    .next()
                    .ok_or_else(|| ImportError::Usage(format!("--{name} needs a value")))?
                    .clone()
            } else {
                return Err(ImportError::Usage(format!(
                    "unknown argument {word}\n{USAGE}"
                )));
            };
            out.insert(name.to_owned(), value);
        }
        Ok(Self(out))
    }

    fn path(&self, name: &str, default: &str) -> PathBuf {
        PathBuf::from(self.0.get(name).map_or(default, String::as_str))
    }

    fn numbers<const N: usize>(&self, name: &str, default: [f32; N]) -> Result<[f32; N]> {
        let Some(text) = self.0.get(name) else {
            return Ok(default);
        };
        let list: Vec<f32> = text
            .split(',')
            .filter_map(|v| v.trim().parse().ok())
            .collect();
        list.try_into()
            .map_err(|_| ImportError::Usage(format!("--{name} needs {N} number(s)")))
    }

    fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }
}

const WORLD: &str = "generated/world";
const OUT: &str = "generated/world/paulista";
const AUTODROME: &str = "generated/world/autodrome";
const AREAS: &str = "tools/osm-import/areas";
const DEM: &str = "generated/world/raw/copernicus_s24_w047.tif";
/// OpenStreetMap for the first area, which is not in the repository.
const PIECES: [&str; 2] = [
    "generated/world/raw/paulista.osm",
    "generated/world/raw/centro.osm",
];

pub fn load(out: &Path, folder: &str, ids: &[BlockId]) -> Result<Vec<Block>> {
    ids.par_iter()
        .map(|id| {
            let path = out.join(folder).join(format!("{}.dcb", id.name()));
            let bytes = std::fs::read(&path).map_err(ImportError::io(&path))?;
            Block::decode(&bytes).map_err(|source| ImportError::Decode { path, source })
        })
        .collect()
}

pub fn manifest(out: &Path) -> Result<Manifest> {
    let path = out.join("world.toml");
    let text = std::fs::read_to_string(&path).map_err(ImportError::io(&path))?;
    Ok(Manifest::from_toml(&text)?)
}

/// OpenStreetMap for the first area.
fn pieces(a: &Arguments) -> Vec<PathBuf> {
    a.0.get("osm").map_or_else(
        || PIECES.map(PathBuf::from).to_vec(),
        |list| list.split(',').map(PathBuf::from).collect(),
    )
}

/// Everything the build of an area reads. `Inputs` tells the same.
fn sources<'a>(
    a: &Arguments,
    atlas: &Atlas,
    area: &'a Area,
    beside: &[&Area],
) -> Result<build::Options<'a>> {
    let mut osm = atlas.maps(area, beside)?;
    let mut own = None;
    if area.id == area::FIRST {
        let mut ids = HashSet::new();
        for path in pieces(a) {
            let text = area::unpacked(&path)?;
            ids.extend(Osm::ways_in(&text));
            osm.push(text);
        }
        own = Some(ids);
    }
    let shut = beside.iter().copied().chain([area]);
    Ok(build::Options {
        area,
        region: area
            .region
            .open_to(beside.iter().map(|b| b.region).collect())
            .shut_in(shut.flat_map(|a| a.shut.iter().copied()).collect()),
        osm,
        own,
        dem: a.path("dem", DEM),
        seams: Vec::new(),
    })
}

/// What an area is made from, beside the program itself.
#[derive(serde::Serialize)]
struct Inputs {
    files: Vec<String>,
    /// All that it takes from the neighbours but their files: where they are and
    /// what is shut between the two. The rest of their `area.toml` is their own.
    beside: String,
}

impl Inputs {
    fn of(a: &Arguments, atlas: &Atlas, area: &Area) -> Self {
        let beside = atlas.neighbours(area);
        let mut files = atlas.files(area, &beside);
        files.push(a.path("dem", DEM));
        if area.id == area::FIRST {
            files.extend(pieces(a));
        }
        let about = |b: &&Area| format!("{} {:?} {:?}", b.id, b.region, b.shut);
        Self {
            files: files
                .iter()
                .map(|path| path.to_string_lossy().replace('\\', "/"))
                .collect(),
            beside: beside.iter().map(about).collect::<Vec<_>>().join("; "),
        }
    }
}

fn inputs_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(words, &["areas", "without", "osm", "dem"], &[])?;
    let atlas = atlas(&a)?;
    let all: BTreeMap<&str, Inputs> = atlas
        .ready()
        .map(|area| (area.id.as_str(), Inputs::of(&a, &atlas, area)))
        .collect();
    let text = toml::to_string(&all).map_err(|e| ImportError::City(e.to_string()))?;
    print!("{text}");
    Ok(())
}

/// The areas, as if those of `--without` were not ready.
fn atlas(a: &Arguments) -> Result<Atlas> {
    let mut atlas = Atlas::read(&a.path("areas", AREAS))?;
    for id in a.0.get("without").iter().flat_map(|list| list.split(',')) {
        atlas.leave_out(id)?;
    }
    Ok(atlas)
}

/// Says which areas are there, for the game.
fn write_city(atlas: &Atlas, world: &Path) -> Result<()> {
    let there = atlas
        .ready()
        .filter(|a| world.join(&a.id).join("world.toml").is_file());
    let city = Areas {
        areas: there.map(|a| a.id.clone()).collect(),
    };
    let path = world.join(CITY_FILE);
    let text = city.to_toml().map_err(ImportError::City)?;
    std::fs::write(&path, text).map_err(ImportError::io(&path))
}

fn build_command(words: &[String]) -> Result<()> {
    let known = [
        "area", "areas", "without", "osm", "dem", "world", "out", "blocks",
    ];
    let a = Arguments::parse(words, &known, &["check", "missing"])?;
    let atlas = atlas(&a)?;
    let world = a.path("world", WORLD);
    let mut areas: Vec<&Area> = match a.0.get("area") {
        Some(list) => list
            .split(',')
            .map(|id| atlas.find(id))
            .collect::<Result<_>>()?,
        None if a.has("blocks") => vec![atlas.find(area::FIRST)?],
        None => atlas.ready().collect(),
    };
    if a.has("out") && areas.len() > 1 {
        return Err(ImportError::Usage("--out is for one area".to_owned()));
    }
    if a.has("missing") {
        areas.retain(|area| !world.join(&area.id).join("world.toml").is_file());
    }
    let mut differ = 0;
    for area in areas {
        let beside = atlas.neighbours(area);
        let mut options = sources(&a, &atlas, area, &beside)?;
        if a.has("blocks") {
            let [x0, x1, z0, z1] = a.numbers("blocks", [0.0; 4])?.map(|v| v as i32);
            options.region = geo::Region::new(x0, x1, z0, z1);
        } else {
            options.seams = beside
                .iter()
                .map(|b| Seam::read(&atlas.seam(area, b)))
                .collect::<Result<_>>()?;
        }
        let out = a.0.get("out").map_or(world.join(&area.id), PathBuf::from);
        println!("== {} ({})", area.name, area.id);
        let made = build::run(options)?;
        let files = build::files(&made)?;
        print!("{}", build::summary(&made, &files));
        if a.has("check") {
            let list = build::differences(&files, &out);
            println!(
                "compared with {}: {} file(s) differ",
                out.display(),
                list.len()
            );
            differ += list.len();
            continue;
        }
        build::write(&files, &out)?;
        println!("written to {}", out.display());
    }
    match differ {
        0 if a.has("check") || a.has("out") => Ok(()),
        0 => write_city(&atlas, &world),
        n => Err(ImportError::Failed(n)),
    }
}

/// The track of Interlagos without the city around it: seconds instead of minutes.
fn autodrome_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(words, &["dem", "out"], &[])?;
    let out = a.path("out", AUTODROME);
    let world = autodrome::alone(&a.path("dem", DEM))?;
    let files = build::files(&world)?;
    print!("{}", build::summary(&world, &files));
    build::write(&files, &out)?;
    println!("written to {}", out.display());
    Ok(())
}

/// Writes down the heights of a border as one of its sides has them.
fn seam_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(words, &["area", "with", "areas", "osm", "dem"], &[])?;
    let atlas = Atlas::read(&a.path("areas", AREAS))?;
    let one = |name: &str| {
        let id = a.0.get(name);
        let id = id.ok_or_else(|| ImportError::Usage(format!("--{name} needs an area")))?;
        atlas.find(id)
    };
    let (area, other) = (one("area")?, one("with")?);
    let border = area.region.open_to(vec![other.region]);
    if border.seams().is_empty() {
        let what = format!("{} and {} have no border in common", area.id, other.id);
        return Err(ImportError::Usage(what));
    }
    let mut beside = atlas.neighbours(area);
    beside.retain(|b| b.id != other.id);
    let mut options = sources(&a, &atlas, area, &[&beside[..], &[other]].concat())?;
    for b in beside {
        options.seams.push(Seam::read(&atlas.seam(area, b))?);
    }
    let seam = Seam::take(&build::ground_of(options)?, border);
    let path = atlas.seam(area, other);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(ImportError::io(folder))?;
    }
    std::fs::write(&path, seam.to_text()).map_err(ImportError::io(&path))?;
    println!("{} heights written to {}", seam.len(), path.display());
    Ok(())
}

fn areas_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(words, &["areas"], &[])?;
    let atlas = Atlas::read(&a.path("areas", AREAS))?;
    for area in &atlas.areas {
        let r = area.region;
        let beside: Vec<_> = atlas.neighbours(area).iter().map(|b| &*b.id).collect();
        println!(
            "{}: {}, {}, {} blocks in x {}..{} and z {}..{}, beside: {}",
            area.id,
            area.name,
            if area.ready { "ready" } else { "not ready" },
            r.blocks().count(),
            r.x0,
            r.x1,
            r.z0,
            r.z1,
            beside.join(", ")
        );
    }
    Ok(())
}

fn verify_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(words, &["world", "out", "areas"], &["borders"])?;
    if a.has("out") {
        return verify::run(&a.path("out", OUT));
    }
    let world = a.path("world", WORLD);
    let path = world.join(CITY_FILE);
    let text = std::fs::read_to_string(&path).map_err(ImportError::io(&path))?;
    let areas = Areas::from_toml(&text).map_err(ImportError::City)?.areas;
    let mut failed = 0;
    let mut note = |done: Result<()>| match done {
        Err(ImportError::Failed(n)) => {
            failed += n;
            Ok(())
        }
        other => other,
    };
    for id in areas.iter().filter(|_| !a.has("borders")) {
        println!("== {id}");
        note(verify::run(&world.join(id)))?;
    }
    let folders: Vec<PathBuf> = areas.iter().map(|id| world.join(id)).collect();
    let atlas = Atlas::read(&a.path("areas", AREAS))?;
    let shut: Vec<_> = atlas.areas.iter().flat_map(|a| a.shut.clone()).collect();
    note(verify::between(&folders, &shut))?;
    match failed {
        0 => Ok(()),
        n => Err(ImportError::Failed(n)),
    }
}

fn preview_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(
        words,
        &["out", "png", "kind", "at", "size", "yaw", "pitch", "up"],
        &["far"],
    )?;
    let out = a.path("out", OUT);
    let png = a.path("png", "generated/world/preview/map.png");
    if let Some(folder) = png.parent() {
        std::fs::create_dir_all(folder).map_err(ImportError::io(folder))?;
    }
    let ids: Vec<BlockId> = manifest(&out)?.block_ids().collect();
    let [x, z] = a.numbers("at", [0.0, 0.0])?;
    let [size] = a.numbers("size", [300.0])?;
    let folder = if a.has("far") { "far" } else { "blocks" };
    let kind = a.0.get("kind").map_or("top", String::as_str);
    let reach = if kind == "eye" { 700.0 } else { size / 2.0 };
    let wanted: Vec<BlockId> = ids
        .into_iter()
        .filter(|id| {
            let (bx, bz) = id.origin();
            bx < x + reach && bx + 256.0 > x - reach && bz < z + reach && bz + 256.0 > z - reach
        })
        .collect();
    let blocks = load(&out, folder, &wanted)?;
    let (west, north) = (x - size / 2.0, z - size / 2.0);
    let (mut image, view) = match kind {
        "top" => {
            let scale = size / 1400.0;
            (
                preview::Image::new(1400, 1400),
                preview::View::Top { west, north, scale },
            )
        }
        "height" => {
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            for m in blocks
                .iter()
                .flat_map(|b| &b.meshes)
                .filter(|m| m.surface == dc_world::Surface::Asphalt)
            {
                for p in &m.positions {
                    (low, high) = (low.min(p[1]), high.max(p[1]));
                }
            }
            println!("heights {low:.1}..{high:.1}");
            let scale = size / 1400.0;
            (
                preview::Image::new(1400, 1400),
                preview::View::Height {
                    west,
                    north,
                    scale,
                    low,
                    high,
                },
            )
        }
        "eye" => {
            let [yaw] = a.numbers("yaw", [0.0])?;
            let [pitch] = a.numbers("pitch", [0.0])?;
            let [up] = a.numbers("up", [1.6])?;
            let ground = verify::ground_at(&blocks, [x, z]).map_or(0.0, |g| g.0);
            (
                preview::Image::new(1280, 720),
                preview::View::Eye {
                    eye: [x, ground + up, z],
                    yaw: yaw.to_radians(),
                    pitch: pitch.to_radians(),
                    focal: 760.0,
                },
            )
        }
        other => return Err(ImportError::Usage(format!("unknown kind {other}\n{USAGE}"))),
    };
    for block in &blocks {
        image.draw(block, &view);
    }
    image.save(&png)?;
    println!("{}", png.display());
    Ok(())
}

fn run() -> Result<()> {
    // Leaves room for whoever is using the machine.
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    rayon::ThreadPoolBuilder::new()
        .num_threads((cores / 2).clamp(1, 6))
        .build_global()?;
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.split_first() {
        Some((c, rest)) if c == "build" => build_command(rest),
        Some((c, rest)) if c == "autodrome" => autodrome_command(rest),
        Some((c, rest)) if c == "preview" => preview_command(rest),
        Some((c, rest)) if c == "verify" => verify_command(rest),
        Some((c, rest)) if c == "seam" => seam_command(rest),
        Some((c, rest)) if c == "areas" => areas_command(rest),
        Some((c, rest)) if c == "inputs" => inputs_command(rest),
        _ => Err(ImportError::Usage(USAGE.to_owned())),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("osm-import: {e}");
            ExitCode::FAILURE
        }
    }
}
