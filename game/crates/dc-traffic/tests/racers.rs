//! Who races in the street, among the traffic: they get ahead of everybody, go
//! through a red light now and then, touch nobody and stop when called.
//!
//! `cargo test -p dc-traffic --test racers -- --nocapture` tells how it went.

use std::collections::{HashMap, HashSet};

use dc_traffic::{Body, CarView, KINDS, Racer, Settings, Traffic};

use dc_world::Signal;

mod town;

use town::{AVENUE, Kind, STRETCH_M, STRETCHES, TWO_LANES, TWO_WAY, town};

const TICK_S: f32 = 1.0 / 60.0;

fn racer(kind: usize) -> Racer {
    let [power_wkg, launch_mps2] = Racer::sprint(110.0, 6.2);
    Racer {
        kind,
        launch_mps2,
        power_wkg,
        top_mps: 57.0,
        gears_mps: vec![14.0, 24.0, 35.0, 46.0, 58.0],
        idle_rpm: 900.0,
        redline_rpm: 7000.0,
    }
}

fn bystander(x: f32) -> Body {
    Body {
        at: [x, 0.0, 40.0],
        heading: [1.0, 0.0],
        speed: 0.0,
        slide: 0.0,
        turn: 0.0,
    }
}

fn open(kind: &Kind, seed: u64) -> Traffic {
    let (graph, lights) = town(kind);
    let settings = Settings {
        seed,
        ..Settings::default()
    };
    let mut traffic = Traffic::new(&graph, &lights, settings);
    traffic.set_racers(vec![racer(0), racer(8), racer(14)], 2);
    traffic
}

fn overlap(a: &CarView, b: &CarView) -> bool {
    let (way, k, o) = (a.pose.heading(), &KINDS[a.kind], &KINDS[b.kind]);
    let gap = [
        b.pose.front[0] - a.pose.front[0],
        b.pose.front[2] - a.pose.front[2],
    ];
    let along = gap[0] * way[0] + gap[1] * way[1];
    let across = gap[1] * way[0] - gap[0] * way[1];
    let same = b.pose.heading()[0] * way[0] + b.pose.heading()[1] * way[1] > 0.9;
    same && along < k.nose_m + o.tail_m - 0.15
        && along > -(k.tail_m + o.nose_m - 0.15)
        && across.abs() < k.half_width_m + o.half_width_m - 0.12
}

#[derive(Debug, Default)]
struct Life {
    kmh: f32,
    others_kmh: f32,
    /// Seconds with a racer in the street, and with nobody but the rest.
    seen_s: f32,
    reds: usize,
    stops: usize,
    touched: usize,
    limiter: usize,
    fastest_kmh: f32,
}

fn watch(kind: &Kind, seed: u64, minutes: f32, hour: f32) -> Life {
    let mut traffic = open(kind, seed);
    traffic.set_hour(hour, hour > 19.0);
    let lights = town(kind).1;
    let body = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
    let mut life = Life::default();
    let mut was: HashMap<u32, f32> = HashMap::new();
    let mut touched = HashSet::new();
    let (mut there, mut rest) = (0.0f32, 0.0f32);
    for _ in 0..(minutes * 3600.0) as usize {
        traffic.update(TICK_S, &body);
        let cars: Vec<CarView> = traffic.cars().collect();
        let racers: Vec<&CarView> = cars.iter().filter(|c| c.racer.is_some()).collect();
        assert!(racers.len() <= 2);
        for car in &cars {
            if car.racer.is_none() {
                life.others_kmh += car.speed * 3.6;
                rest += 1.0;
            }
        }
        for car in racers {
            there += 1.0;
            life.kmh += car.speed * 3.6;
            life.fastest_kmh = life.fastest_kmh.max(car.speed * 3.6);
            let loud = car.racer.is_some_and(|r| r.rpm >= 7000.0);
            life.limiter += usize::from(loud && car.speed < 0.5);
            for other in cars.iter().filter(|o| o.id != car.id) {
                if overlap(car, other) {
                    touched.insert((car.id, other.id));
                }
            }
            // Eastwards over the stop line of a crossing.
            let x = car.pose.front[0];
            if car.pose.heading()[0] > 0.95 && car.pose.front[2].abs() < kind.width_m * 0.5 {
                let before = *was.get(&car.id).unwrap_or(&x);
                for k in 1..STRETCHES {
                    let line = k as f32 * STRETCH_M - 8.0;
                    if before < line && x >= line {
                        let light = lights
                            .iter()
                            .find(|l| l.facing == [-1.0, 0.0] && (l.at[0] - line).abs() < 1.0);
                        let shows = light.map(|l| l.phase.signal(traffic.clock(), false));
                        let red = shows == Some(Signal::Stop);
                        life.reds += usize::from(red);
                        life.stops += usize::from(!red);
                    }
                }
            }
            was.insert(car.id, x);
        }
    }
    life.seen_s = there * TICK_S;
    life.kmh /= there.max(1.0);
    life.others_kmh /= rest.max(1.0);
    life.touched = touched.len();
    life
}

#[test]
fn they_get_ahead_of_everybody_and_hardly_touch_anybody() {
    for kind in [AVENUE, TWO_LANES, TWO_WAY] {
        let mut reds = 0;
        for (seed, hour) in [(1, 22.0), (2, 1.0), (3, 18.0)] {
            let life = watch(&kind, seed, 6.0, hour);
            println!("{} at {hour} h: {life:.1?}", kind.name);
            assert!(life.seen_s > 60.0, "nobody came: {life:?}");
            assert!(life.limiter > 60, "too quiet: {life:?}");
            // Now and then somebody closes the door on them.
            assert!(life.touched as f32 <= 2.0 + life.seen_s / 120.0, "{life:?}");
            // With one lane there is nowhere to pass.
            if !std::ptr::eq(kind.name, TWO_WAY.name) {
                assert!(life.kmh > life.others_kmh * 1.2, "{life:?}");
            }
            reds += life.reds;
        }
        assert!(
            reds >= if kind.one_way { 9 } else { 1 },
            "{reds} red lights"
        );
    }
}

#[test]
fn called_one_stops_and_waits_and_then_goes_on() {
    let mut traffic = open(&AVENUE, 4);
    let body = bystander(500.0);
    let (mut called, mut still) = (None, 0);
    for _ in 0..60 * 60 * 5 {
        traffic.update(TICK_S, &body);
        let fast = |c: &CarView| c.racer.is_some() && c.speed > 12.0;
        let one = traffic.cars().find(fast);
        if let (None, Some(car)) = (called, one) {
            assert!(traffic.call(car.id, true));
            called = Some(car.id);
        }
        let Some(car) = called.and_then(|id| traffic.cars().find(|c| c.id == id)) else {
            continue;
        };
        still += usize::from(car.speed < 0.05);
        if still > 200 {
            assert_eq!(car.blink, 2);
            break;
        }
    }
    assert!(still > 200, "it never stopped");
    let id = called.unwrap_or_default();
    traffic.call(id, false);
    for _ in 0..60 * 40 {
        traffic.update(TICK_S, &body);
        if traffic.cars().any(|c| c.id == id && c.speed > 10.0) {
            return;
        }
    }
    panic!("it stayed there");
}

/// Calls everybody who barely has a way to race along and tells, of those who stopped, how
/// many still had one there, and how many did not. The last ones never found a place.
fn who_keeps_the_word(kind: &Kind, seed: u64, length_m: f32) -> [usize; 3] {
    let mut traffic = open(kind, seed);
    traffic.set_hour(22.0, true);
    let body = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
    let mut kept = [0; 3];
    let mut called: Option<(u32, usize, usize)> = None;
    for tick in 0..60 * 60 * 12 {
        traffic.update(TICK_S, &body);
        let Some((id, since, still)) = called else {
            let racers = traffic.cars().filter(|c| c.racer.is_some());
            let fast: Vec<u32> = racers.filter(|c| c.speed > 9.0).map(|c| c.id).collect();
            // The street is only just long enough.
            let just = |id: &u32| {
                let has = |length_m: f32| traffic.course(*id, length_m).is_some();
                has(length_m) && !has(length_m + 50.0)
            };
            let one = fast.into_iter().find(just);
            if let Some(id) = one {
                assert!(traffic.call(id, true));
                called = Some((id, tick, 0));
            }
            continue;
        };
        let car = traffic.cars().find(|c| c.id == id);
        let waits = car.is_some_and(|c| c.racer.is_some_and(|r| r.waits));
        let still = if waits { still + 1 } else { 0 };
        called = Some((id, since, still));
        // As long as the game gives it: see SETTLES_S, in street_race.gd.
        if still > 30 || car.is_none() || tick - since > 60 * 75 {
            let holds = traffic.course(id, length_m).is_some();
            kept[if still <= 30 { 2 } else { usize::from(!holds) }] += 1;
            traffic.take_out(id);
            called = None;
        }
    }
    kept
}

#[test]
fn whoever_takes_a_race_has_room_for_it_where_they_stop() {
    for kind in [AVENUE, TWO_LANES, TWO_WAY] {
        for length_m in [250.0, 450.0] {
            let mut all = [0; 3];
            for seed in 1..5 {
                let found = who_keeps_the_word(&kind, seed, length_m);
                all = std::array::from_fn(|k| all[k] + found[k]);
            }
            println!("{} {length_m} m: {all:?}", kind.name);
            assert!(all[0] > 8, "{}: too few called, {all:?}", kind.name);
            assert_eq!(all[1], 0, "{} {length_m} m: {all:?}", kind.name);
            assert!(all[2] * 30 <= all[0], "{} {length_m} m: {all:?}", kind.name);
        }
    }
}

#[test]
fn called_in_a_queue_they_stay_until_the_road_opens() {
    let (mut shut, mut opened) = (0, 0);
    for seed in 1..4 {
        let mut traffic = open(&AVENUE, seed);
        let body = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
        let mut called: Option<(u32, usize)> = None;
        for tick in 0..60 * 60 * 10 {
            traffic.update(TICK_S, &body);
            let Some((id, since)) = called else {
                let waits =
                    |c: &CarView| c.racer.is_some() && c.speed < 0.05 && is_within(&traffic, c);
                let queues: Vec<u32> = traffic.cars().filter(waits).map(|c| c.id).collect();
                let one = queues
                    .into_iter()
                    .find(|id| !traffic.is_open_ahead(*id, 3.0));
                if let Some(id) = one {
                    assert!(traffic.call(id, true));
                    called = Some((id, tick));
                    shut += 1;
                }
                continue;
            };
            let cars: Vec<CarView> = traffic.cars().collect();
            let Some(car) = cars.iter().find(|c| c.id == id) else {
                panic!("it went away");
            };
            assert!(car.speed < 0.3, "it did not stay: {} m/s", car.speed);
            if !traffic.is_open_ahead(id, 3.0) {
                assert!(tick - since < 60 * 75, "the road never opened");
                continue;
            }
            // By the end of the count there is nobody a car length ahead of it.
            for _ in 0..60 * 3 {
                traffic.update(TICK_S, &body);
            }
            let cars: Vec<CarView> = traffic.cars().collect();
            let Some(car) = cars.iter().find(|c| c.id == id) else {
                panic!("it went away");
            };
            // The avenue is straight, even if the racer stopped a little askew.
            let (way, [x, y, z]) = (car.pose.heading()[0].signum(), car.pose.front);
            let ahead = |m: f32| CarView {
                pose: dc_traffic::Pose {
                    front: [x + way * m, y, z],
                    rear: [x + way * (m - 2.6), y, z],
                },
                ..*car
            };
            for other in cars.iter().filter(|o| o.id != id) {
                assert!(!overlap(&ahead(4.0), other), "{other:?} is in the way");
            }
            opened += 1;
            traffic.take_out(id);
            called = None;
        }
    }
    println!("{shut} called in a queue, {opened} got an open road");
    assert!(opened > 8 && shut - opened <= 3, "{shut} {opened}");
}

/// Whether a car on the avenue leaves room for who goes by in the lane beside.
fn is_within(traffic: &Traffic, car: &CarView) -> bool {
    let lanes = traffic.net().lanes.iter();
    let avenue = lanes.filter(|l| !l.turn && l.class == AVENUE.class);
    let away = avenue.filter_map(|l| Some((l.line.nearest(car.pose.front, 0.0)?.distance, l)));
    let own = away.min_by(|a, b| a.0.total_cmp(&b.0));
    own.is_some_and(|(m, lane)| m + KINDS[car.kind].half_width_m < lane.width_m * 0.5 + 0.2)
}

#[test]
fn called_between_two_queues_they_stop_in_one_of_them() {
    let (mut between, mut within) = (0, 0);
    for seed in 1..6 {
        let mut traffic = open(&AVENUE, seed);
        let body = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
        let mut called: Option<(u32, usize, usize)> = None;
        for tick in 0..60 * 60 * 8 {
            traffic.update(TICK_S, &body);
            let Some((id, since, still)) = called else {
                let outside = |c: &CarView| {
                    c.racer.is_some()
                        && !is_within(&traffic, c)
                        && traffic.course(c.id, 250.0).is_some()
                };
                let one = traffic.cars().find(outside).map(|c| c.id);
                if let Some(id) = one {
                    assert!(traffic.call(id, true));
                    called = Some((id, tick, 0));
                    between += 1;
                }
                continue;
            };
            let Some(car) = traffic.cars().find(|c| c.id == id) else {
                called = None;
                continue;
            };
            let still = if car.speed < 0.05 { still + 1 } else { 0 };
            called = Some((id, since, still));
            // A red light on the way is no place to wait in.
            if still > 60 * 50 || still > 60 && is_within(&traffic, &car) {
                within += usize::from(is_within(&traffic, &car));
                traffic.take_out(id);
                called = None;
            }
        }
    }
    println!("{between} called between two queues, {within} stopped in one");
    assert!(within > 8 && between - within <= 5, "{between} {within}");
}

#[test]
fn nobody_takes_the_place_beside_one_who_waits() {
    let (mut all, mut stuck) = (0, 0);
    for seed in 1..6 {
        let mut traffic = open(&AVENUE, seed);
        // The others who race squeeze in where nobody else would.
        traffic.set_racers([0, 8, 14, 0, 8, 14].map(racer).to_vec(), 6);
        traffic.set_hour(18.0, false);
        let body = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
        let mut called = None;
        for _ in 0..60 * 60 * 5 {
            traffic.update(TICK_S, &body);
            let Some(id) = called else {
                called = traffic.cars().find(|c| c.racer.is_some()).map(|c| c.id);
                called.map(|id| traffic.call(id, true));
                continue;
            };
            let Some(car) = traffic.cars().find(|c| c.id == id) else {
                called = None;
                continue;
            };
            let waits = car.racer.is_some_and(|r| r.waits);
            let Some(course) = traffic.course(id, 250.0).filter(|_| waits) else {
                continue;
            };
            let side = if course.room_m[0][1] >= 2.4 {
                2.9
            } else {
                -2.9
            };
            let (way, from) = (car.pose.heading(), car.pose.middle());
            let place = [from[0] - way[1] * side, from[1], from[2] + way[0] * side];
            traffic.save_place(Some(place));
            // How far past the place, and how far off it to a side.
            let off = |c: &CarView| {
                let at = c.pose.middle();
                let gap = [at[0] - place[0], at[2] - place[2]];
                let along = gap[0] * way[0] + gap[1] * way[1];
                [along, (gap[1] * way[0] - gap[0] * way[1]).abs()]
            };
            let is_there = |c: &CarView| off(c)[0].abs() < 5.0 && off(c)[1] < 1.9 && c.id != id;
            // Whoever is there already, or too close to stop, goes on when it can.
            let mut first: HashSet<u32> = HashSet::new();
            let near = |c: &CarView| (-30.0..6.0).contains(&off(c)[0]) && off(c)[1] < 5.0;
            first.extend(traffic.cars().filter(near).map(|c| c.id));
            for _ in 0..60 * 45 {
                traffic.update(TICK_S, &body);
                if !traffic.cars().any(|c| c.id == id) {
                    break;
                }
                for other in traffic.cars().filter(is_there) {
                    let new = !first.contains(&other.id) && other.speed < 0.3;
                    assert!(!new, "seed {seed}: {}", traffic.explain(other.id));
                }
            }
            // Out here whoever is called may be too far from the player to be kept.
            if traffic.cars().any(|c| c.id == id) {
                all += 1;
                stuck += usize::from(traffic.cars().any(|c| is_there(&c)));
            }
            traffic.save_place(None);
            traffic.take_out(id);
            called = None;
        }
    }
    println!("{all} waited, {stuck} with somebody beside them for 45 s");
    assert!(all > 8 && stuck * 8 <= all, "{all} {stuck}");
}

#[test]
fn nobody_races_from_behind_a_wreck() {
    let mut traffic = open(&AVENUE, 2);
    let body = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
    let mut seen = 0;
    for _ in 0..60 * 60 * 6 {
        traffic.update(TICK_S, &body);
        let racers: Vec<CarView> = traffic.cars().filter(|c| c.racer.is_some()).collect();
        for racer in racers {
            if traffic.course(racer.id, 250.0).is_none() || !is_within(&traffic, &racer) {
                continue;
            }
            // The avenue is straight, even if the racer is changing lanes.
            let (way, from) = ([racer.pose.heading()[0].signum(), 0.0], racer.pose.front);
            let ahead = |c: &CarView| {
                let middle = c.pose.middle();
                let gap = [middle[0] - from[0], middle[2] - from[2]];
                let along = gap[0] * way[0] + gap[1] * way[1];
                let across = gap[1] * way[0] - gap[0] * way[1];
                (8.0..50.0).contains(&along) && (across + racer.aside_m).abs() < 0.5
            };
            let Some(other) = traffic.cars().find(ahead) else {
                continue;
            };
            traffic.loosen(other.id);
            assert!(traffic.course(racer.id, 250.0).is_none(), "{racer:?}");
            traffic.take_out(other.id);
            assert!(traffic.course(racer.id, 250.0).is_some(), "{racer:?}");
            seen += 1;
        }
    }
    println!("{seen} wrecks ahead of a racer");
    assert!(seen > 5, "{seen}");
}

/// The player shows up right ahead of a fast racer, too close even for the hardest
/// braking, and calls or not. Whether it got hit, if there was anybody to call.
fn is_hit(seed: u64, calls: bool) -> Option<bool> {
    let mut traffic = open(&AVENUE, seed);
    let aside = bystander(STRETCH_M * STRETCHES as f32 * 0.5);
    for _ in 0..60 * 60 * 2 {
        traffic.update(TICK_S, &aside);
        let fast = |c: &CarView| c.racer.is_some() && c.speed > 19.0;
        let Some(racer) = traffic.cars().find(fast) else {
            continue;
        };
        if !traffic.is_open_ahead(racer.id, 0.0) {
            continue;
        }
        let (way, from) = (racer.pose.heading(), racer.pose.front);
        let away = 3.0 + racer.speed * 1.15;
        let (x, z) = (from[0] + way[0] * away, from[2] + way[1] * away);
        let body = Body {
            at: [x, 0.0, z],
            heading: way,
            speed: 0.0,
            slide: 0.0,
            turn: 0.0,
        };
        if calls {
            assert!(traffic.call(racer.id, true));
        }
        for _ in 0..60 * 6 {
            traffic.update(TICK_S, &body);
            let Some(car) = traffic.cars().find(|c| c.id == racer.id) else {
                break;
            };
            let (way, k) = (car.pose.heading(), &KINDS[car.kind]);
            let gap = [x - car.pose.front[0], z - car.pose.front[2]];
            let along = gap[0] * way[0] + gap[1] * way[1];
            let across = (gap[1] * way[0] - gap[0] * way[1]).abs();
            if (-k.tail_m - 1.9..k.nose_m + 1.9).contains(&along) && across < k.half_width_m + 0.8 {
                return Some(true);
            }
        }
        return Some(false);
    }
    None
}

#[test]
fn called_too_late_to_stop_they_go_around_as_ever() {
    let hits = |calls: bool| {
        let all: Vec<bool> = (1..25).filter_map(|seed| is_hit(seed, calls)).collect();
        (all.iter().filter(|hit| **hit).count(), all.len())
    };
    let (called, left_alone) = (hits(true), hits(false));
    println!("hit, of all: {called:?} called, {left_alone:?} left alone");
    assert!(called.1 > 12, "{called:?}");
    assert!(called.0 <= left_alone.0, "{called:?} {left_alone:?}");
}

#[test]
fn there_is_a_way_to_race_along() {
    let mut traffic = open(&AVENUE, 2);
    let body = bystander(500.0);
    let mut found = 0;
    for _ in 0..60 * 60 * 4 {
        traffic.update(TICK_S, &body);
        for car in traffic.cars().filter(|c| c.racer.is_some()) {
            let Some(course) = traffic.course(car.id, 450.0) else {
                continue;
            };
            found += 1;
            assert_eq!(course.points.len(), course.room_m.len());
            let mut long = 0.0;
            for pair in course.points.windows(2) {
                let step = (pair[1][0] - pair[0][0]).hypot(pair[1][2] - pair[0][2]);
                assert!(step < 200.0, "{pair:?}");
                long += step;
            }
            assert!(long > 590.0, "{long}");
            let wide = course.room_m.iter().filter(|r| r[0] + r[1] > 5.0).count();
            assert!(wide * 3 > course.room_m.len(), "{:?}", course.room_m);
        }
    }
    assert!(found > 0);
}
