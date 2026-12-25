//! Packs every sheet under `game/data/parts` and `game/data/cars` into the
//! library, so the game ships them and a new file needs no code.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// Lists the cars instead of being one.
const SHOWROOM: &str = "showroom";

fn main() -> io::Result<()> {
    let data =
        Path::new(&env::var("CARGO_MANIFEST_DIR").map_err(io::Error::other)?).join("../../data");
    pack_parts(&data.join("parts"))?;
    pack_cars(&data.join("cars"))
}

fn pack_cars(root: &Path) -> io::Result<()> {
    println!("cargo::rerun-if-changed={}", root.display());
    let mut out = String::from("&[\n");
    for file in sorted(root)? {
        let id = stem(&file);
        if file.extension().is_none_or(|e| e != "toml") || id == SHOWROOM {
            continue;
        }
        println!("cargo::rerun-if-changed={}", file.display());
        let text = fs::read_to_string(&file)?;
        let _ = writeln!(out, "    ({id:?}, {text:?}),");
    }
    write_list(out, "cars.rs")
}

fn pack_parts(root: &Path) -> io::Result<()> {
    println!("cargo::rerun-if-changed={}", root.display());
    let mut out = String::from("&[\n");
    for folder in sorted(root)?.into_iter().filter(|p| p.is_dir()) {
        println!("cargo::rerun-if-changed={}", folder.display());
        for file in sorted(&folder)? {
            if file.extension().is_none_or(|e| e != "toml") {
                continue;
            }
            println!("cargo::rerun-if-changed={}", file.display());
            let id = format!("{}/{}", stem(&folder), stem(&file));
            let text = fs::read_to_string(&file)?;
            let _ = writeln!(out, "    ({id:?}, {text:?}),");
        }
    }
    write_list(out, "parts.rs")
}

fn write_list(mut list: String, name: &str) -> io::Result<()> {
    list.push(']');
    fs::write(
        PathBuf::from(env::var("OUT_DIR").map_err(io::Error::other)?).join(name),
        list,
    )
}

fn stem(path: &Path) -> String {
    let name = path.file_stem().map(|s| s.to_string_lossy().into_owned());
    name.unwrap_or_default()
}

fn sorted(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = fs::read_dir(folder)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    found.sort();
    Ok(found)
}
