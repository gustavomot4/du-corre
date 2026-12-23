//! Packs every song under `game/data/music` into the library, so the game ships
//! its soundtrack and a new song needs no code.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").map_err(io::Error::other)?)
        .join("../../data/music");
    println!("cargo::rerun-if-changed={}", folder.display());
    let mut files = fs::read_dir(&folder)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.sort();
    let mut out = String::from("&[\n");
    for file in files {
        println!("cargo::rerun-if-changed={}", file.display());
        let id = file.file_stem().unwrap_or_default().to_string_lossy();
        let _ = writeln!(out, "    ({id:?}, {:?}),", fs::read_to_string(&file)?);
    }
    out.push(']');
    let to = PathBuf::from(env::var("OUT_DIR").map_err(io::Error::other)?).join("songs.rs");
    fs::write(to, out)
}
