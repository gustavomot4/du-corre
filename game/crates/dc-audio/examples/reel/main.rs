//! The engines of the loading reel, played by the same voices as in the game.
//!
//! `cargo run --release -p dc-audio --example reel -- <cues.csv> <folder>`
//!
//! The cues come from `game/godot/loading/reel_cues.gd`: a line that starts with `#`
//! opens a shot and names its car and parts, and the ones below it are its moments, one
//! per frame of the game. Each shot becomes one WAV, `shot-<beat>.wav`.

#[path = "../scenes/drive.rs"]
#[allow(dead_code)]
mod drive;
#[path = "../scenes/mixer.rs"]
mod mixer;
#[path = "../scenes/stage.rs"]
#[allow(dead_code)]
mod stage;

use std::path::PathBuf;
use std::{env, error, fs};

use dc_audio::{Moment, Tread};
use dc_tuning::Slot;

struct Shot {
    beat: String,
    car: String,
    parts: Vec<String>,
    lines: Vec<Vec<f32>>,
}

fn main() -> Result<(), Box<dyn error::Error>> {
    let mut words = env::args().skip(1);
    let (Some(cues), Some(folder)) = (words.next(), words.next()) else {
        return Err("reel <cues.csv> <folder>".into());
    };
    let folder = PathBuf::from(folder);
    fs::create_dir_all(&folder)?;
    for shot in read(&fs::read_to_string(cues)?)? {
        let parts: Vec<(Slot, &str)> = shot
            .parts
            .iter()
            .filter_map(|part| Some((Slot::from_key(part.split('/').next()?)?, part.as_str())))
            .collect();
        let ride = drive::ride(&shot.car, &parts)?;
        let moments: Vec<Moment> = shot.lines.iter().map(|line| moment(&ride, line)).collect();
        let mut stage = stage::Stage::new(ride.voice());
        let sound = stage.play(&moments);
        let peak = sound.iter().fold(0.0f32, |top, s| top.max(s.abs()));
        let name = format!("shot-{}.wav", shot.beat);
        println!("{name}: {} peak {peak:.2}", shot.car);
        mixer::save(&folder.join(name), &sound)?;
    }
    Ok(())
}

fn read(text: &str) -> Result<Vec<Shot>, Box<dyn error::Error>> {
    let mut shots: Vec<Shot> = Vec::new();
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("# ") {
            let mut words = head.split_whitespace().map(str::to_owned);
            shots.push(Shot {
                beat: words.next().unwrap_or_default(),
                car: words.next().unwrap_or_default(),
                parts: words.collect(),
                lines: Vec::new(),
            });
        } else if let Some(shot) = shots.last_mut() {
            shot.lines
                .push(line.split(',').map(str::parse).collect::<Result<_, _>>()?);
        }
    }
    Ok(shots)
}

/// revs, throttle, gear, shifting, speed, front and rear tread, boost, nitro, pops.
fn moment(ride: &drive::Ride, line: &[f32]) -> Moment {
    let engine = &ride.spec.engine;
    let at = |index: usize| line.get(index).copied().unwrap_or(0.0);
    let (speed, pops) = (at(4), at(9));
    let tread = |roll: f32| Tread {
        touching: true,
        slide_mps: (roll - speed).abs(),
        load: 1.0,
        roll_mps: roll,
        along_mps: speed,
        ..Tread::default()
    };
    let (front, rear) = (tread(at(5)), tread(at(6)));
    Moment {
        rpm: engine.idle_rpm.max(at(0) * engine.redline_rpm),
        idle_rpm: engine.idle_rpm,
        redline_rpm: engine.redline_rpm,
        throttle: at(1),
        gear: at(2) as i32,
        shifting: at(3) > 0.5,
        speed_mps: speed,
        treads: [front, front, rear, rear],
        boost: at(7),
        nitro: at(8),
        pops: (pops as u32, 1.0),
        ..Moment::default()
    }
}
