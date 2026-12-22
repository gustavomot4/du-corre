//! Packs every sheet under `game/data/parts` into the library, so the game
//! ships its parts and a new file needs no code.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let root = Path::new(&env::var("CARGO_MANIFEST_DIR").map_err(io::Error::other)?)
        .join("../../data/parts");
    println!("cargo::rerun-if-changed={}", root.display());
    let mut out = String::from("&[\n");
    for folder in sorted(&root)?.into_iter().filter(|p| p.is_dir()) {
        println!("cargo::rerun-if-changed={}", folder.display());
        for file in sorted(&folder)? {
            if file.extension().is_none_or(|e| e != "toml") {
                continue;
            }
            println!("cargo::rerun-if-changed={}", file.display());
            let name = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().into_owned());
            let id = format!(
                "{}/{}",
                name(&folder).unwrap_or_default(),
                name(&file).unwrap_or_default()
            );
            let text = fs::read_to_string(&file)?;
            let _ = writeln!(out, "    ({id:?}, {text:?}),");
        }
    }
    out.push(']');
    let to = PathBuf::from(env::var("OUT_DIR").map_err(io::Error::other)?).join("parts.rs");
    fs::write(to, out)
}

fn sorted(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = fs::read_dir(folder)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    found.sort();
    Ok(found)
}
