//! `osm-import`: OpenStreetMap and an elevation model in, map blocks out.

mod adverts;
mod atlas;
mod avenue;
mod border;
mod build;
mod buildings;
mod decks;
mod dem;
mod dressing;
mod error;
mod far;
mod field;
mod geo;
mod graph;
mod ground;
mod iron;
mod kiosks;
mod landmarks;
mod lettering;
mod life;
mod markings;
mod mesh;
mod osm;
mod paving;
mod plan;
mod plates;
mod poly;
mod preview;
mod props;
#[cfg(test)]
mod shop_tests;
mod shrink;
mod signals;
mod signs;
mod station;
mod streets;
mod style;
mod terrain;
#[cfg(test)]
mod tests;
mod tidy;
mod trades;
mod trench;
mod verify;
mod walks;
mod wires;
mod woods;
mod yards;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use dc_world::{Block, BlockId, Manifest};
use error::{ImportError, Result};
use rayon::prelude::*;

const USAGE: &str = "\
osm-import build   [--osm FILE,FILE...] [--dem FILE] [--out FOLDER] [--check]
                   [--blocks X0,X1,Z0,Z1]
osm-import preview [--out FOLDER] [--png FILE] [--kind top|height|eye] [--far]
                   [--at X,Z] [--size METRES] [--yaw DEGREES] [--pitch DEGREES] [--up METRES]
osm-import verify  [--out FOLDER]";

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

const OUT: &str = "generated/world/paulista";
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

fn build_command(words: &[String]) -> Result<()> {
    let a = Arguments::parse(words, &["osm", "dem", "out", "blocks"], &["check"])?;
    let region = if a.has("blocks") {
        let [x0, x1, z0, z1] = a.numbers("blocks", [0.0; 4])?.map(|v| v as i32);
        geo::Region::new(x0, x1, z0, z1)
    } else {
        plan::REGION
    };
    let options = build::Options {
        osm: a.0.get("osm").map_or_else(
            || PIECES.map(PathBuf::from).to_vec(),
            |list| list.split(',').map(PathBuf::from).collect(),
        ),
        dem: a.path("dem", "generated/world/raw/copernicus_s24_w047.tif"),
        out: a.path("out", OUT),
        region,
    };
    let world = build::run(&options)?;
    let files = build::files(&world)?;
    print!("{}", build::summary(&world, &files));
    if a.has("check") {
        let differ = build::differences(&files, &options.out);
        println!(
            "compared with {}: {} file(s) differ",
            options.out.display(),
            differ.len()
        );
        return match differ.len() {
            0 => Ok(()),
            n => Err(ImportError::Failed(n)),
        };
    }
    build::write(&files, &options.out)?;
    println!("written to {}", options.out.display());
    Ok(())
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
        Some((c, rest)) if c == "preview" => preview_command(rest),
        Some((c, rest)) if c == "verify" => {
            let a = Arguments::parse(rest, &["out"], &[])?;
            verify::run(&a.path("out", OUT))
        }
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
