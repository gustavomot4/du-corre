//! Somebody who drives well, at a speed no street was made for, goes down one
//! with lights on the way. Whether they get through is up to the others: a gap
//! has to be there, also where everybody waits for the green.
//!
//! `cargo test -p dc-traffic --test weave -- --nocapture` tells how each went.

use std::collections::{HashMap, HashSet};

use dc_traffic::{Body, CarView, Doing, KINDS, Light, Manner, Settings, Spots, Traffic};
use dc_world::{Phase, Street, StreetClass, StreetGraph, Timing};

const TICK_S: f32 = 1.0 / 60.0;
/// Between two crossings, m, and how many stretches there are.
const STRETCH_M: f32 = 170.0;
const STRETCHES: usize = 7;
/// Half the size of the car, m.
const HALF_M: [f32; 2] = [2.0, 0.83];
/// Sideways it gains this much, m/s², and goes no wider than this (tangent).
const SIDE_MPS2: f32 = 7.0;
const WIDEST: f32 = 0.16;
const BRAKE_MPS2: f32 = 8.0;
const PULL_MPS2: f32 = 4.0;
/// How far ahead it is thought through, s, and room left to a door, m.
const AHEAD_S: f32 = 2.2;
const ROOM_M: f32 = 0.12;
/// A bus is seen over the others, from further away, s, and is longer than this
/// from its middle, m.
const BUS_AHEAD_S: f32 = 4.0;
const BUS_HALF_M: f32 = 4.0;

struct Kind {
    name: &'static str,
    class: StreetClass,
    width_m: f32,
    one_way: bool,
    bus_lane: bool,
}

/// A carriageway of the Paulista, with its real width and its bus lane, a street
/// like the Augusta, and one with cars left along the kerb and a single lane between.
const AVENUE: Kind = Kind {
    name: "avenue",
    class: StreetClass::Primary,
    width_m: 11.8,
    one_way: true,
    bus_lane: true,
};
const TWO_LANES: Kind = Kind {
    name: "two lanes",
    class: StreetClass::Secondary,
    width_m: 7.0,
    one_way: true,
    bus_lane: false,
};
const TWO_WAY: Kind = Kind {
    name: "two-way",
    class: StreetClass::Secondary,
    width_m: 9.9,
    one_way: false,
    bus_lane: false,
};

const ONE_LANE: Kind = Kind {
    name: "one lane",
    class: StreetClass::Tertiary,
    width_m: 7.2,
    one_way: true,
    bus_lane: false,
};

fn town(kind: &Kind) -> (StreetGraph, Vec<Light>) {
    let street = |class, width_m, one_way, nodes: [u32; 2], ends: [[f32; 2]; 2]| Street {
        name: String::new(),
        class,
        width_m,
        one_way,
        bus_lane: false,
        start_node: nodes[0],
        end_node: nodes[1],
        points: ends.iter().map(|p| [p[0], 0.0, p[1]]).collect(),
    };
    let mut streets = Vec::new();
    let mut lights = Vec::new();
    for k in 0..STRETCHES as u32 {
        let x = k as f32 * STRETCH_M;
        let along = [[x, 0.0], [x + STRETCH_M, 0.0]];
        streets.push(Street {
            bus_lane: kind.bus_lane,
            ..street(kind.class, kind.width_m, kind.one_way, [k, k + 1], along)
        });
        if k == 0 {
            continue;
        }
        for (side, node) in [(-1.0, 100), (1.0, 200)] {
            let ends = [[x, 0.0], [x, side * 150.0]];
            let across = StreetClass::Secondary;
            streets.push(street(across, 7.0, false, [k, node + k], ends));
        }
        let phase = |second| Phase {
            timing: Timing {
                cycle_s: 52,
                lead_s: (k * 19 % 52) as u8,
                first_s: 27,
                seed: k as u8,
                sleeps: false,
            },
            second,
        };
        let kerb = kind.width_m * 0.5 + 0.5;
        let mut light = |at: [f32; 2], facing, second| {
            lights.push(Light {
                at: [at[0], 0.0, at[1]],
                facing,
                phase: phase(second),
            });
        };
        light([x - 8.0, kerb], [-1.0, 0.0], false);
        if kind.width_m > 9.0 && kind.one_way {
            light([x - 8.0, -kerb], [-1.0, 0.0], false);
        }
        if !kind.one_way {
            light([x + 8.0, -kerb], [1.0, 0.0], false);
        }
        light([x - 4.0, -kerb - 4.0], [0.0, -1.0], true);
        light([x + 4.0, kerb + 4.0], [0.0, 1.0], true);
    }
    (StreetGraph { streets }, lights)
}

/// Where a car is, how it is turned and where it goes: middle, half sizes along
/// x and z, and velocity.
struct Box2 {
    at: [f32; 2],
    half: [f32; 2],
    going: [f32; 2],
}

impl Box2 {
    fn of(car: &CarView) -> Self {
        let k = &KINDS[car.kind];
        let way = car.pose.heading();
        let back = (k.nose_m - k.tail_m) * 0.5;
        let long = (k.nose_m + k.tail_m) * 0.5;
        Self {
            at: [
                car.pose.front[0] + way[0] * back,
                car.pose.front[2] + way[1] * back,
            ],
            half: [
                way[0].abs() * long + way[1].abs() * k.half_width_m,
                way[1].abs() * long + way[0].abs() * k.half_width_m,
            ],
            going: [way[0] * car.speed, way[1] * car.speed],
        }
    }

    fn touches(&self, after: f32, at: [f32; 2], room: f32) -> bool {
        (0..2).all(|k| {
            let there = self.at[k] + self.going[k] * after;
            (there - at[k]).abs() < self.half[k] + HALF_M[k] + room * k as f32
        })
    }
}

/// A car in every place at the kerb.
fn parked(graph: &StreetGraph, traffic: &Traffic) -> Vec<CarView> {
    let mut spots = Spots::build(graph, &[]).keep_clear(traffic.net());
    spots.settle(|_| 9.0, None, |_| false);
    let taken = (0..spots.all.len() as u32).filter(|s| spots.is_taken(*s));
    let car = |spot: u32| CarView {
        id: u32::MAX - spot,
        kind: spots.look(spot).0,
        style: 0,
        pose: spots.all[spot as usize],
        speed: 0.0,
        driven_m: 0.0,
        steer: 0.0,
        braking: false,
        aside_m: 0.0,
        blink: 0,
        manner: Manner::Usual,
        held_up_s: 0.0,
        still_s: 0.0,
        doing: Doing::Driving,
    };
    taken.map(car).collect()
}

struct Runner {
    at: [f32; 2],
    side: f32,
    speed: f32,
    /// Where it is going, across the street, m.
    aim: f32,
    stuck_s: f32,
}

impl Runner {
    fn slide(&self, at: &mut [f32; 2], side: &mut f32, aim: f32, dt: f32) {
        let gap = aim - at[1];
        // As fast as still lets it straighten up in the room there is.
        let most = (2.0 * SIDE_MPS2 * 0.7 * gap.abs()).sqrt();
        let wish = gap.signum() * most.min(self.speed * WIDEST);
        *side += (wish - *side).clamp(-SIDE_MPS2 * dt, SIDE_MPS2 * dt);
        at[0] += self.speed * dt;
        at[1] += *side * dt;
    }

    /// Seconds until it hits something on the way to `aim`.
    fn free_for(&self, aim: f32, cars: &[Box2]) -> f32 {
        const STEP_S: f32 = 0.05;
        let (mut at, mut side, mut t) = (self.at, self.side, 0.0);
        while t < BUS_AHEAD_S {
            self.slide(&mut at, &mut side, aim, STEP_S);
            t += STEP_S;
            let near = t < AHEAD_S;
            // Whether it goes on or stops at the light, nobody follows a bus.
            let bus = |c: &Box2| !near && c.half[0] > BUS_HALF_M && c.touches(0.0, at, ROOM_M);
            if cars
                .iter()
                .any(|c| near && c.touches(t, at, ROOM_M) || bus(c))
            {
                return t;
            }
        }
        BUS_AHEAD_S
    }

    fn drive(&mut self, cars: &[Box2], half_street: f32, top: f32) {
        let edge = half_street - HALF_M[1] - 0.25;
        let steps = (edge * 2.0 / 0.15) as i32;
        let worth = |aim: f32| {
            let free = self.free_for(aim, cars);
            (
                free - 0.05 * (aim - self.at[1]).abs() - 0.08 * (aim - self.aim).abs(),
                free,
            )
        };
        let mut chosen = self.aim;
        let (mut best, mut free) = worth(chosen);
        for k in 0..=steps {
            let aim = -edge + k as f32 * 0.15;
            let (value, t) = worth(aim);
            if value > best {
                (best, free, chosen) = (value, t, aim);
            }
        }
        self.aim = chosen;
        let push = if free < 1.3 { -BRAKE_MPS2 } else { PULL_MPS2 };
        self.speed = (self.speed + push * TICK_S).clamp(0.0, top);
        self.stuck_s = if self.speed < 1.0 {
            self.stuck_s + TICK_S
        } else {
            0.0
        };
        let (mut at, mut side) = (self.at, self.side);
        self.slide(&mut at, &mut side, self.aim, TICK_S);
        (self.at, self.side) = (at, side);
    }
}

#[derive(Debug, Default)]
struct Outcome {
    km: f32,
    hours: f32,
    /// Cars it touched.
    hits: usize,
    /// Times it stood with no way out.
    stuck: usize,
    /// Red lights with somebody waiting that it went by, and those it had to
    /// slow down to half its speed for.
    queues: usize,
    held: usize,
}

impl Outcome {
    fn kmh(&self) -> f32 {
        self.km / self.hours
    }

    fn hits_per_km(&self) -> f32 {
        self.hits as f32 / self.km
    }
}

/// Goes down the whole street once for each seed, at up to `top_kmh`, around the
/// others if it `looks`.
fn rush(kind: &Kind, top_kmh: f32, seeds: u64, looks: bool) -> Outcome {
    let mut all = Outcome::default();
    let (graph, lights) = town(kind);
    let top = top_kmh / 3.6;
    for seed in 1..=seeds {
        let settings = Settings {
            seed,
            ..Settings::default()
        };
        let mut traffic = Traffic::new(&graph, &lights, settings);
        let parked = parked(&graph, &traffic);
        let mut body = Body {
            at: [40.0, 0.0, 40.0],
            heading: [1.0, 0.0],
            speed: 0.0,
        };
        for _ in 0..(20 + 7 * (seed as usize % 9)) * 60 {
            traffic.update(TICK_S, &body);
        }
        let mut runner = Runner {
            at: [60.0, if kind.one_way { 1.7 } else { 1.8 }],
            side: 0.0,
            speed: top * 0.5,
            aim: 1.7,
            stuck_s: 0.0,
        };
        let mut forgiven: Vec<(u32, f32)> = Vec::new();
        let mut hit = HashSet::new();
        let end = (STRETCHES as f32 - 0.3) * STRETCH_M;
        let mut slowest = [f32::INFINITY; STRETCHES];
        let mut waiting = [0; STRETCHES];
        while runner.at[0] < end {
            forgiven.retain_mut(|(_, left)| {
                *left -= TICK_S;
                *left > 0.0
            });
            let near: Vec<(u32, Box2)> = traffic
                .cars()
                .chain(parked.iter().copied())
                .filter(|c| (c.pose.front[0] - runner.at[0]).abs() < 130.0)
                .filter(|c| forgiven.iter().all(|(id, _)| *id != c.id))
                .map(|c| (c.id, Box2::of(&c)))
                .collect();
            for (id, _) in near.iter().filter(|(_, b)| b.touches(0.0, runner.at, 0.0)) {
                forgiven.push((*id, 1.5));
                all.hits += usize::from(hit.insert(*id));
                runner.speed *= 0.6;
            }
            if runner.stuck_s > 5.0 {
                // Nothing for it but to wait: goes on as if they were not there.
                runner.stuck_s = 0.0;
                all.stuck += 1;
                let close = near
                    .iter()
                    .filter(|(_, b)| (b.at[0] - runner.at[0]).abs() < 60.0);
                forgiven.extend(close.map(|(id, _)| (*id, 4.0)));
            }
            let driving = near.iter().filter(|(id, _)| *id < u32::MAX / 2).count();
            let (_, boxes): (Vec<u32>, Vec<Box2>) = near.into_iter().unzip();
            let stretch = (runner.at[0] / STRETCH_M) as usize;
            let line = (stretch + 1) as f32 * STRETCH_M - 8.0;
            if (line - 45.0..line).contains(&runner.at[0]) {
                let standing = boxes[..driving].iter().filter(|b| {
                    b.going[0].abs() < 0.5
                        && b.half[0] > 1.5
                        && (line - 45.0..line).contains(&b.at[0])
                });
                waiting[stretch] = waiting[stretch].max(standing.count());
                slowest[stretch] = slowest[stretch].min(runner.speed);
            }
            if looks {
                runner.drive(&boxes, kind.width_m * 0.5, top);
            } else {
                runner.drive(&[], kind.width_m * 0.5, top);
            }
            body = Body {
                at: [runner.at[0], 0.0, runner.at[1]],
                heading: [1.0, 0.0],
                speed: runner.speed,
            };
            traffic.update(TICK_S, &body);
            all.hours += TICK_S / 3600.0;
        }
        all.km += (end - 60.0) / 1000.0;
        for k in 1..STRETCHES - 1 {
            if waiting[k] > 2 {
                all.queues += 1;
                all.held += usize::from(slowest[k] < top * 0.5);
            }
        }
    }
    all
}

fn tell(kind: &Kind, top: f32, o: &Outcome) {
    println!(
        "{} at {top} km/h: {:.0} km/h on average, {:.1} hits/km, stuck {}, held at {} of {} queues",
        kind.name,
        o.kmh(),
        o.hits_per_km(),
        o.stuck,
        o.held,
        o.queues
    );
}

#[test]
fn who_drives_well_goes_through_the_queues_at_speed() {
    for kind in [AVENUE, TWO_LANES, TWO_WAY] {
        for top in [90.0, 130.0] {
            let o = rush(&kind, top, 12, true);
            tell(&kind, top, &o);
            assert!(o.queues > 5, "nobody waited at the lights: {o:?}");
            assert!(o.held * 5 <= o.queues, "the queues close the street: {o:?}");
            assert!(o.kmh() > top * 0.85, "{o:?}");
            assert!(o.hits_per_km() < 1.0, "{o:?}");
        }
    }
}

/// One car at a time fits there, so between the lights it is slower.
#[test]
fn a_narrow_street_opens_before_its_lights() {
    let o = rush(&ONE_LANE, 90.0, 12, true);
    tell(&ONE_LANE, 90.0, &o);
    assert!(o.queues > 5 && o.held * 3 <= o.queues, "{o:?}");
    assert!(o.kmh() > 55.0, "{o:?}");
}

/// The way is there for who looks for it, not for who only goes ahead.
#[test]
fn who_does_not_steer_runs_into_somebody() {
    let o = rush(&AVENUE, 130.0, 6, false);
    tell(&AVENUE, 130.0, &o);
    assert!(o.hits_per_km() > 2.0, "{o:?}");
}

/// How a street moves with nobody in a hurry on it.
#[derive(Debug, Default)]
struct Life {
    kmh: f32,
    /// Times a car goes to another lane, per car and minute.
    changes: f32,
    /// Slowest and fastest tenth on the move, km/h.
    paces: [f32; 2],
}

fn watch(kind: &Kind, minutes: f32, hour: f32) -> Life {
    let (graph, lights) = town(kind);
    let mut traffic = Traffic::new(&graph, &lights, Settings::default());
    traffic.set_hour(hour, false);
    let body = Body {
        at: [STRETCH_M * STRETCHES as f32 * 0.5, 0.0, 40.0],
        heading: [1.0, 0.0],
        speed: 0.0,
    };
    let mut life = Life::default();
    let mut seen = 0.0;
    let mut paces = Vec::new();
    let mut across: HashMap<u32, f32> = HashMap::new();
    for tick in 0..(minutes * 3600.0) as usize {
        traffic.update(TICK_S, &body);
        if tick < 1200 || tick % 15 != 0 {
            continue;
        }
        let along: Vec<CarView> = traffic
            .cars()
            .filter(|c| c.pose.heading()[0] > 0.95 && c.pose.front[2].abs() < kind.width_m * 0.5)
            .collect();
        for car in &along {
            seen += 1.0;
            life.kmh += car.speed * 3.6;
            let far = (car.pose.front[0].rem_euclid(STRETCH_M) - 85.0).abs() < 35.0;
            if far && car.speed > 3.0 {
                paces.push(car.speed * 3.6);
            }
            let old = across.entry(car.id).or_insert(car.pose.front[2]);
            if (car.pose.front[2] - *old).abs() > 2.2 {
                life.changes += 1.0;
                *old = car.pose.front[2];
            }
        }
    }
    life.changes /= seen * 0.25 / 60.0;
    life.kmh /= seen;
    paces.sort_by(f32::total_cmp);
    life.paces = [0.1, 0.9].map(|p| paces[(paces.len() as f32 * p) as usize]);
    life
}

#[test]
fn the_street_moves_and_nobody_drives_like_the_next() {
    for kind in [AVENUE, TWO_LANES] {
        let life = watch(&kind, 8.0, 18.0);
        println!("{}: {life:.1?}", kind.name);
        // On the avenue cars have three lanes to choose from: the fourth is for buses.
        assert!(life.kmh > 17.0 && life.changes > 0.45, "{life:?}");
        assert!(life.paces[1] > life.paces[0] * 2.0, "{life:?}");
    }
}
