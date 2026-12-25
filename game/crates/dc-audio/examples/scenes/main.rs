//! Renders the standard scenes of every car the way the game would play them:
//! the real physics drives, the same rules choose the sounds and a mixer like
//! Godot's adds them up. For listening and for spectrograms.
//!
//! `cargo run --release -p dc-audio --example scenes -- [car] [scene] [--csv]`
//!
//! WAVs go to `generated/audio/scenes/`. With `--csv`, so do the moments.

mod drive;
mod mixer;
mod script;
mod stage;

use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::Instant;
use std::{env, error, fs};

use dc_audio::Moment;
use dc_tuning::Slot;

const CARS: [&str; 4] = ["seta", "hatch", "gole", "saideira"];
type Kit = (&'static str, &'static [(Slot, &'static str)]);
const KITS: [Kit; 3] = [
    ("original", &[]),
    ("esportivo", &[(Slot::Exhaust, "exhaust/sport-muffler")]),
    (
        "turbo",
        &[
            (Slot::Exhaust, "exhaust/straight-pipe"),
            (Slot::Turbo, "turbo/backyard"),
            (Slot::Ecu, "ecu/popcorn"),
        ],
    ),
];

fn main() -> Result<(), Box<dyn error::Error>> {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../generated/audio/scenes");
    fs::create_dir_all(&folder)?;
    let wanted: Vec<String> = env::args().skip(1).collect();
    let csv = wanted.iter().any(|word| word == "--csv");
    let asked = |known: &str, all: &[&str]| {
        let mut named = wanted.iter().filter(|word| all.contains(&word.as_str()));
        named.clone().next().is_none() || named.any(|word| word == known)
    };
    let scenes = script::SCENES.map(|scene| scene.name);
    let kits = KITS.map(|(name, _)| name);
    for car in CARS.into_iter().filter(|car| asked(car, &CARS)) {
        for (kit, parts) in KITS.into_iter().filter(|(kit, _)| asked(kit, &kits)) {
            let ride = drive::ride(car, parts)?;
            let start = Instant::now();
            let mut stage = stage::Stage::new(ride.voice());
            let made = start.elapsed();
            for scene in script::SCENES
                .iter()
                .filter(|scene| asked(scene.name, &scenes))
            {
                let moments = (scene.play)(&ride);
                let name = format!("{car}-{kit}-{}", scene.name);
                if csv {
                    fs::write(folder.join(format!("{name}.csv")), table(&ride, &moments))?;
                }
                let start = Instant::now();
                let sound = stage.play(&moments);
                let share = start.elapsed().as_secs_f32() * 60.0 / moments.len() as f32;
                let peak = sound.iter().fold(0.0f32, |top, s| top.max(s.abs()));
                println!(
                    "{name}: peak {:.1} dBFS, {:.2} % of a core for {} loops, made in {made:.0?}",
                    20.0 * peak.max(1e-6).log10(),
                    100.0 * share,
                    stage.voices(),
                );
                mixer::save(&folder.join(format!("{name}.wav")), &sound)?;
            }
        }
    }
    Ok(())
}

/// One line per moment, for plotting and for older versions of the sound.
fn table(ride: &drive::Ride, moments: &[Moment]) -> String {
    let sound = &ride.spec.sound;
    let mut text = format!(
        "# {} {} {} {} {}\n",
        sound.cylinders, ride.noise, sound.depth, sound.ticks, sound.seed
    );
    for m in moments {
        let _ = write!(
            text,
            "{},{},{},{},{},{},{},{},{},{},{},{},{}",
            m.rpm,
            m.idle_rpm,
            m.redline_rpm,
            m.throttle,
            m.brake,
            m.gear,
            u8::from(m.shifting),
            m.speed_mps,
            m.boost,
            m.pops.0,
            m.pops.1,
            m.hisses.0,
            m.hisses.1
        );
        for t in &m.treads {
            let _ = write!(
                text,
                ",{},{},{},{},{},{}",
                t.slide_mps, t.load, t.wet, t.roll_mps, t.along_mps, t.across_mps
            );
        }
        text.push('\n');
    }
    text
}
