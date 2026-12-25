//! Writes every surface as raw RGBA, for looking at them outside the game:
//! `cargo run --release -p dc-surfaces --example show -- <folder> <side>`.

use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    let mut arguments = std::env::args().skip(1);
    let folder = PathBuf::from(arguments.next().unwrap_or_else(|| ".".into()));
    let side = arguments
        .next()
        .and_then(|side| side.parse::<usize>().ok())
        .filter(|side| side.is_power_of_two())
        .unwrap_or(1024);
    let start = std::time::Instant::now();
    let made = dc_surfaces::sheets(side);
    println!("{} surfaces in {:?}", made.len(), start.elapsed());
    for (one, finish) in made.iter().zip(dc_surfaces::Finish::ALL) {
        let whole = side * side * dc_surfaces::TEXEL;
        std::fs::write(folder.join(format!("{finish:?}.rgba")), &one[..whole])?;
    }
    Ok(())
}
