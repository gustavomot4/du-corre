//! Watches traffic on a generated map for a while and says how it flows:
//! `cargo run --release -p dc-traffic --example rush -- <map folder> [seconds]`.

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use dc_traffic::{Body, Doing, KINDS, Light, Settings, Traffic};
use dc_world::{Block, Manifest, StreetGraph};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("map folder?")?;
    let seconds: f32 = args.next().map_or(Ok(180.0), |s| s.parse())?;
    let folder = Path::new(&folder);
    let manifest = Manifest::from_toml(&std::fs::read_to_string(folder.join("world.toml"))?)?;
    let graph = StreetGraph::decode(&std::fs::read(folder.join("streets.bin"))?)
        .map_err(|e| e.to_string())?;
    let start = Instant::now();
    let mut lights = Vec::new();
    for id in manifest.block_ids() {
        let Ok(bytes) = std::fs::read(folder.join("blocks").join(id.name() + ".dcb")) else {
            continue;
        };
        let block = Block::decode(&bytes).map_err(|e| e.to_string())?;
        lights.extend(Light::of_block(&block));
    }
    println!("{} lights in {:?}", lights.len(), start.elapsed());
    let start = Instant::now();
    let mut traffic = Traffic::new(&graph, &lights, Settings::default());
    let stops: usize = traffic.net().lanes.iter().map(|l| l.stops.len()).sum();
    let lanes = traffic.net().lanes.len();
    println!("{lanes} lanes, {stops} stop lines in {:?}", start.elapsed());
    for spawn in &manifest.spawns {
        let player = Body {
            at: [spawn.position[0], spawn.position[1], spawn.position[2]],
            heading: [-spawn.yaw.sin(), -spawn.yaw.cos()],
            speed: 0.0,
        };
        traffic.clear();
        let start = Instant::now();
        let steps = (seconds * 60.0) as usize;
        let (mut moving, mut speed, mut seen, mut clashes) = (0usize, 0.0, 0usize, 0usize);
        let mut still: HashMap<u32, f32> = HashMap::new();
        let mut worst = (0.0f32, None);
        for _ in 0..steps {
            traffic.update(1.0 / 60.0, &player);
            let cars: Vec<_> = traffic.cars().collect();
            for (i, car) in cars.iter().enumerate() {
                seen += 1;
                speed += car.speed;
                moving += usize::from(car.speed > 1.0);
                let wait = still.entry(car.id).or_default();
                *wait = if car.speed < 0.2 && car.doing == Doing::Driving {
                    *wait + 1.0 / 60.0
                } else {
                    0.0
                };
                if *wait > worst.0 {
                    worst = (*wait, Some(*car));
                }
                if *wait > 60.0 && *wait < 60.02 {
                    println!("  stuck {}: {}", car.id, traffic.explain(car.id));
                }
                for other in &cars[i + 1..] {
                    let near = |a: [f32; 3], b: [f32; 3]| {
                        (a[0] - b[0]).hypot(a[2] - b[2]) < 1.3 && (a[1] - b[1]).abs() < 2.5
                    };
                    let (p, q) = (car.pose, other.pose);
                    let clash = [p.front, p.middle(), p.rear]
                        .iter()
                        .any(|a| [q.front, q.middle(), q.rear].iter().any(|b| near(*a, *b)));
                    clashes += usize::from(clash);
                    if clash && clashes % 200 == 1 {
                        println!(
                            "  clash {}\n    and {}",
                            traffic.explain(car.id),
                            traffic.explain(other.id)
                        );
                    }
                }
            }
        }
        let count = seen as f32 / steps as f32;
        println!(
            "{}: {count:.0} cars, {:.1} km/h on average, {:.0}% moving, {clashes} clashing pairs over {steps} steps, {:.0} us a step",
            spawn.name,
            speed / seen.max(1) as f32 * 3.6,
            100.0 * moving as f32 / seen.max(1) as f32,
            start.elapsed().as_secs_f64() * 1e6 / steps as f64,
        );
        if let (wait, Some(car)) = worst {
            println!(
                "  longest wait {wait:.0} s: {} at {:?}",
                KINDS[car.kind].name, car.pose.front
            );
        }
    }
    Ok(())
}
