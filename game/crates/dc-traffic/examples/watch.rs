//! Watches the traffic of a generated map from one spot, without the game: how
//! fast it flows, who is stuck, who touches whom and what the lights do to
//! somebody who drives down an avenue.
//!
//! cargo run --release -p dc-traffic --example watch -- <map> <x> <z> <hour> <minutes>

use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::path::PathBuf;

use dc_traffic::{Body, KINDS, Light, Places, Settings, Spots, Traffic, parked_share};
use dc_world::{Block, Manifest, StreetGraph, WalkMap};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let folder = PathBuf::from(args.next().ok_or("which map?")?);
    let mut number = |or: f32| args.next().map_or(Ok(or), |a| a.parse::<f32>());
    let (x, z) = (number(0.0)?, number(0.0)?);
    let (hour, minutes) = (number(18.0)?, number(4.0)?);
    let manifest = Manifest::from_toml(&std::fs::read_to_string(folder.join("world.toml"))?)?;
    let graph = StreetGraph::decode(&std::fs::read(folder.join("streets.bin"))?)?;
    let walks = WalkMap::decode(&std::fs::read(folder.join("walks.bin"))?)?;
    let (mut lights, mut places) = (Vec::new(), Places::default());
    for id in manifest.block_ids() {
        if let Ok(bytes) = std::fs::read(folder.join(format!("blocks/{}.dcb", id.name()))) {
            let block = Block::decode(&bytes)?;
            lights.extend(Light::of_block(&block));
            places.add_block(&block);
        }
    }
    places.lively = walks.lively;
    println!(
        "{} lights, {} bus stops",
        lights.len(),
        places.bus_stops.len()
    );
    let mut spots = Spots::build(&graph, &places.lively);
    spots.settle(
        |bars| parked_share(manifest.kerbs, hour, bars),
        None,
        |_| false,
    );
    println!(
        "{} of {} places at the kerb are taken",
        (0..spots.all.len() as u32)
            .filter(|s| spots.is_taken(*s))
            .count(),
        spots.all.len()
    );
    let mut traffic = Traffic::new(&graph, &lights, Settings::default()).with_places(&places);
    let night = !(6.5..18.5).contains(&hour);
    traffic.set_hour(hour, night);
    let height = graph
        .streets
        .iter()
        .flat_map(|s| &s.points)
        .min_by(|a, b| {
            let d = |p: &[f32; 3]| (p[0] - x).hypot(p[2] - z);
            d(a).total_cmp(&d(b))
        })
        .map_or(0.0, |p| p[1]);
    // On a roof, where nobody has to stop for them.
    let watcher = Body {
        at: [x, height + 40.0, z],
        heading: [1.0, 0.0],
        speed: 0.0,
    };
    let steps = (minutes * 60.0 * 30.0) as usize;
    let (mut moving, mut standing, mut speed) = (0_u64, 0_u64, 0.0_f64);
    let mut stuck: HashMap<u32, f32> = HashMap::new();
    let mut touching: HashMap<(u32, u32), f32> = HashMap::new();
    let mut blinks: BTreeMap<i8, std::collections::HashSet<u32>> = BTreeMap::new();
    type Manners = BTreeMap<String, (std::collections::HashSet<u32>, (f64, f64), u32)>;
    let mut manners = Manners::new();
    let mut aside: HashMap<u32, f32> = HashMap::new();
    let (mut most, mut least, mut parked, mut left) = (0, usize::MAX, 0, 0);
    let began = std::time::Instant::now();
    for step in 0..steps {
        traffic.update(1.0 / 30.0, &watcher);
        for spot in traffic.park_and_leave(1.0 / 30.0, &watcher, &mut spots, |_| false) {
            if spots.is_taken(spot) {
                parked += 1;
            } else {
                left += 1;
            }
        }
        if step % 6 != 0 {
            continue;
        }
        let cars: Vec<_> = traffic.cars().collect();
        (most, least) = (most.max(cars.len()), least.min(cars.len()));
        for (i, car) in cars.iter().enumerate() {
            if car.speed > 0.5 {
                moving += 1;
            } else {
                standing += 1;
            }
            speed += f64::from(car.speed);
            let of = manners.entry(format!("{:?}", car.manner)).or_default();
            of.0.insert(car.id);
            if car.speed > 2.0 {
                of.1 = (of.1.0 + f64::from(car.speed), of.1.1 + 1.0);
            }
            let before = aside.insert(car.id, car.aside_m.abs());
            of.2 += u32::from(car.aside_m.abs() > 1.5 && before.is_some_and(|b| b <= 1.5));
            blinks.entry(car.blink).or_default().insert(car.id);
            let longest = stuck.entry(car.id).or_default();
            *longest = longest.max(car.still_s);
            for other in &cars[i + 1..] {
                let near = |a: [f32; 3], b: [f32; 3]| {
                    (a[0] - b[0]).hypot(a[2] - b[2]) < 1.35 && (a[1] - b[1]).abs() < 2.0
                };
                let spots = |c: &dc_traffic::CarView| {
                    let tail = KINDS[c.kind].tail_m - KINDS[c.kind].axles_m;
                    let h = c.pose.heading();
                    let end = [
                        c.pose.rear[0] - h[0] * (tail - 0.6),
                        c.pose.rear[1],
                        c.pose.rear[2] - h[1] * (tail - 0.6),
                    ];
                    [c.pose.front, c.pose.middle(), c.pose.rear, end]
                };
                if spots(car)
                    .iter()
                    .any(|p| spots(other).iter().any(|q| near(*p, *q)))
                {
                    *touching.entry((car.id, other.id)).or_default() += 0.2;
                    if touching[&(car.id, other.id)] < 0.3 {
                        println!("{:.1} s: {:?} {:?}", traffic.clock(), car.pose, other.pose);
                    }
                }
            }
        }
    }
    let all = (moving + standing).max(1) as f64;
    println!(
        "{least}..{most} cars, {:.1} km/h on average, {:.0} % standing, {:.2} ms per step",
        speed / all * 3.6,
        standing as f64 / all * 100.0,
        began.elapsed().as_secs_f64() * 1000.0 / steps as f64,
    );
    println!("{parked} parked, {left} left their place");
    for (manner, (count, sum, changes)) in &manners {
        println!(
            "  {manner}: {} cars, {:.1} km/h while moving, {changes} lane changes",
            count.len(),
            sum.0 / sum.1.max(1.0) * 3.6
        );
    }
    for (blink, who) in &blinks {
        println!("  blinking {blink}: {} cars", who.len());
    }
    let mut stuck: Vec<_> = stuck.into_iter().filter(|(_, s)| *s > 60.0).collect();
    stuck.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("{} stood for over a minute", stuck.len());
    for (id, s) in stuck.iter().take(6) {
        println!("  {s:.0} s: {}", traffic.explain(*id));
    }
    let mut touching: Vec<_> = touching.into_iter().filter(|(_, s)| *s > 0.3).collect();
    touching.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("{} pairs touched", touching.len());
    for ((a, b), s) in touching.iter().take(4) {
        println!(
            "  {s:.1} s: {}\n         {}",
            traffic.explain(*a),
            traffic.explain(*b)
        );
    }
    // Somebody going at 50 km/h down the longest avenue, setting off at any time.
    for way in ["Avenida Paulista", "Rua Augusta", "Rua da Consolação"] {
        let points: Vec<_> = graph
            .streets
            .iter()
            .filter(|s| s.name == way)
            .flat_map(|s| &s.points)
            .collect();
        let Some(first) = points.iter().min_by(|a, b| a[0].total_cmp(&b[0])) else {
            continue;
        };
        let Some(last) = points.iter().max_by(|a, b| a[0].total_cmp(&b[0])) else {
            continue;
        };
        let long = (last[0] - first[0]).hypot(last[2] - first[2]);
        let axis = [(last[0] - first[0]) / long, (last[2] - first[2]) / long];
        for sign in [1.0, -1.0] {
            let mut row: Vec<(f32, _)> = lights
                .iter()
                .filter(|l| {
                    let along = l.facing[0] * axis[0] + l.facing[1] * axis[1];
                    let near = |p: &&&[f32; 3]| (p[0] - l.at[0]).hypot(p[2] - l.at[2]) < 24.0;
                    along * sign < -0.85 && points.iter().any(|p| near(&p))
                })
                .map(|l| {
                    let to = [l.at[0] - first[0], l.at[2] - first[2]];
                    ((to[0] * axis[0] + to[1] * axis[1]) * sign, l.phase)
                })
                .collect();
            row.sort_by(|a, b| a.0.total_cmp(&b.0));
            row.dedup_by(|a, b| (a.0 - b.0).abs() < 30.0);
            // Drives at 50 km/h and waits where it has to.
            let mut stops: BTreeMap<usize, usize> = BTreeMap::new();
            let mut waited = 0.0;
            for start in 0..240 {
                let (mut clock, mut at, mut count) = (f64::from(start), row[0].0, 0);
                for (s, p) in &row {
                    (clock, at) = (clock + f64::from(*s - at) / 13.9, *s);
                    let red = f64::from(p.red_left(clock, false));
                    if red > 0.0 {
                        // Pulling away costs some time too.
                        (clock, count) = (clock + red + 3.0, count + 1);
                        waited += red;
                    }
                }
                *stops.entry(count).or_default() += 1;
            }
            println!(
                "{way} {sign:+}: {} lights, {:.0} s of red on average; stops -> starts {stops:?}",
                row.len(),
                waited / 240.0
            );
            for (s, p) in &row {
                let t = p.timing;
                let open = (-f64::from(t.lead_s)).rem_euclid(f64::from(t.cycle_s));
                let way = if p.second { "b" } else { "" };
                print!("{s:.0}m:{}/{}@{open:.0}{way} ", t.first_s, t.cycle_s);
            }
            println!();
        }
    }
    Ok(())
}
