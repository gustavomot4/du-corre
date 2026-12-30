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
