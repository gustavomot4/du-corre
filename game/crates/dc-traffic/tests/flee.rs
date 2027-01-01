//! Cars driven the way players drive, over sidewalks full of people: nobody may
//! jump out of the way, however fast the car comes, nor be left under it.
//! `cargo test -p dc-traffic --test flee -- --nocapture` prints what each run
//! measured, and `FLEE_TRACE=<folder>` writes where everybody was.

use std::collections::HashMap;
use std::fmt::Write;

use dc_traffic::{Act, Body, CrowdSettings, People, PersonView};
use dc_world::{Walk, WalkMap};

/// What tyres give, m/s².
const GRIP: f32 = 11.0;

/// An avenue along x: sidewalks at z = -9 and z = 9, kerbs at z = -6 and 6.
fn avenue() -> WalkMap {
    let line = |z: f32| Walk {
        points: (-60..=60).map(|k| [k as f32 * 10.0, 0.15, z]).collect(),
        kerb_m: 5.0,
    };
    WalkMap {
        walks: vec![line(-9.0), line(9.0)],
        crossings: Vec::new(),
        lively: Vec::new(),
    }
}

struct Car {
    at: [f32; 2],
    /// Where it goes, radians from x towards z.
    course: f32,
    speed: f32,
    /// The nose against the course.
    slip: f32,
    turn: f32,
    /// Of the nose.
    spin: f32,
}

impl Car {
    fn step(&mut self, dt: f32, turn: f32, slip: f32) {
        // A wheel takes a moment to turn.
        let most = GRIP / self.speed.max(1.0);
        self.turn += (turn.clamp(-most, most) - self.turn) * (dt * 7.0).min(1.0);
        let before = self.slip;
        self.slip += (slip - self.slip) * (dt * 4.0).min(1.0);
        self.spin = self.turn + (self.slip - before) / dt;
        self.course += self.turn * dt;
        self.at[0] += self.course.cos() * self.speed * dt;
        self.at[1] += self.course.sin() * self.speed * dt;
    }

    /// Steers for a line along x at `z`.
    fn towards(&self, z: f32) -> f32 {
        let gain = (GRIP / self.speed.max(4.0)).min(1.2);
        let off = z - self.at[1];
        let want = (off * 0.16 * gain.min(1.0)).clamp(-0.5, 0.5);
        ((want - self.course) * 5.0).clamp(-gain, gain)
    }

    fn body(&self) -> Body {
        let nose = self.course + self.slip;
        Body {
            at: [self.at[0], 0.1, self.at[1]],
            heading: [nose.cos(), nose.sin()],
            speed: self.speed * self.slip.cos(),
            slide: -self.speed * self.slip.sin(),
            turn: self.spin,
        }
    }
}

#[derive(Debug, Default)]
struct Seen {
    /// Fastest anybody moved between two pictures, m/s.
    fastest: f32,
    /// Hardest change of pace, m/s².
    hardest: f32,
    /// Most anybody turned between two pictures, degrees.
    sharpest: f32,
    /// Times somebody moved as no person can.
    jumps: u32,
    scared: u32,
    /// Pictures of somebody running, and those of them going where they do not face.
    ran: u32,
    skated: u32,
    /// Of those who ran, what the one in the middle and the tenth from the top
    /// reached: m/s and m/s².
    pace: [f32; 2],
    push: [f32; 2],
    /// Somebody inside the bodywork: seconds of all together, and the longest.
    under_s: f32,
    longest_s: f32,
    people: usize,
    worst: Option<PersonView>,
}

/// Faster than this is no run any more, m/s.
const INHUMAN: f32 = 9.5;

fn drive(
    name: &str,
    fps: f32,
    spacing_m: f32,
    speed: f32,
    plan: impl Fn(&Car, f32) -> (f32, f32),
) -> Seen {
    let settings = CrowdSettings {
        spacing_m,
        ..CrowdSettings::default()
    };
    let mut people = People::new(&avenue(), settings);
    let mut car = Car {
        at: [-190.0, -2.0],
        course: 0.0,
        speed,
        slip: 0.0,
        turn: 0.0,
        spin: 0.0,
    };
    let dt = 1.0 / fps;
    let mut clock = 0.0;
    let mut seen = Seen::default();
    let mut before: HashMap<u32, (PersonView, Option<[f32; 2]>)> = HashMap::new();
    let mut under: HashMap<u32, f32> = HashMap::new();
    let mut scared: HashMap<u32, [f32; 2]> = HashMap::new();
    let trace = std::env::var("FLEE_TRACE").ok();
    let mut log = String::new();
    while car.at[0] < 260.0 && clock < 60.0 {
        let (turn, slip) = plan(&car, clock);
        car.step(dt, turn, slip);
        let body = car.body();
        people.update(dt, f64::from(clock), &body, &[], &[]);
        clock += dt;
        seen.people = seen.people.max(people.people().count());
        let side = [-body.heading[1], body.heading[0]];
        if trace.is_some() {
            let _ = writeln!(
                log,
                "c {clock:.4} {} {} {} {}",
                body.at[0], body.at[2], body.heading[0], body.heading[1]
            );
        }
        for one in people.people() {
            let to = [one.at[0] - body.at[0], one.at[2] - body.at[2]];
            let along = to[0] * body.heading[0] + to[1] * body.heading[1];
            let across = to[0] * side[0] + to[1] * side[1];
            if trace.is_some() && along.abs() < 60.0 {
                let _ = writeln!(
                    log,
                    "p {} {} {} {} {} {}",
                    one.id, one.at[0], one.at[2], one.heading[0], one.heading[1], one.speed
                );
            }
            let time = under.entry(one.id).or_default();
            if along.abs() < 2.0 && across.abs() < 0.8 {
                *time += dt;
                seen.under_s += dt;
                seen.longest_s = seen.longest_s.max(*time);
            } else {
                *time = 0.0;
            }
            let mut moves = None;
            if let Some((old, was)) = before.get(&one.id) {
                let vel = [0, 2].map(|k| (one.at[k] - old.at[k]) / dt);
                moves = Some(vel);
                let fast = vel[0].hypot(vel[1]);
                if fast > seen.fastest {
                    (seen.fastest, seen.worst) = (fast, Some(one));
                }
                if fast > 1.5 && one.act == Act::Fleeing {
                    let ahead = (vel[0] * one.heading[0] + vel[1] * one.heading[1]) / fast;
                    seen.ran += 1;
                    seen.skated += u32::from(ahead < 0.5);
                }
                seen.jumps += u32::from(fast > INHUMAN);
                if let Some(was) = was
                    && one.act == Act::Fleeing
                {
                    let change = (vel[0] - was[0]).hypot(vel[1] - was[1]) / dt;
                    seen.hardest = seen.hardest.max(change);
                    let most = scared.entry(one.id).or_default();
                    *most = [most[0].max(fast), most[1].max(change)];
                }
                let cos = old.heading[0] * one.heading[0] + old.heading[1] * one.heading[1];
                seen.sharpest = seen.sharpest.max(cos.clamp(-1.0, 1.0).acos().to_degrees());
            }
            before.insert(one.id, (one, moves));
        }
    }
    seen.scared = scared.len() as u32;
    [seen.pace, seen.push] = [0, 1].map(|k| {
        let mut all: Vec<f32> = scared.values().map(|most| most[k]).collect();
        all.sort_by(f32::total_cmp);
        [2, 10].map(|part| {
            all.get(all.len() - 1 - all.len() / part)
                .copied()
                .unwrap_or(0.0)
        })
    });
    println!(
        "{name:<26} {:>3.0} km/h {:>3} people {:>3} scared | {:>5.1} m/s ({:>4.2} m a frame) {:>6.0} m/s² {:>5.1}° | typical {:>3.1}, {:>3.1} m/s {:>3.0}, {:>4.0} m/s² | {:>3} jumps | skates {:>2.0} % | under {:.2} s, longest {:.2}",
        speed * 3.6,
        seen.people,
        seen.scared,
        seen.fastest,
        seen.fastest * dt,
        seen.hardest,
        seen.sharpest,
        seen.pace[0],
        seen.pace[1],
        seen.push[0],
        seen.push[1],
        seen.jumps,
        100.0 * seen.skated as f32 / seen.ran.max(1) as f32,
        seen.under_s,
        seen.longest_s
    );
    if let Some(folder) = trace {
        let file = format!("{folder}/{}-{:.0}.txt", name.replace(' ', "-"), speed * 3.6);
        if let Err(error) = std::fs::write(&file, log) {
            println!("{file}: {error}");
        }
    }
    seen
}

fn all(spacing_m: f32, fps: f32) -> Vec<Seen> {
    let mut list = Vec::new();
    for speed in [6.0, 12.0, 20.0, 32.0, 50.0, 70.0] {
        // Up on the sidewalk and along it, back and up again.
        list.push(drive(
            "on and off the sidewalk",
            fps,
            spacing_m,
            speed,
            |car, _| {
                let z = if car.at[0].rem_euclid(150.0) < 90.0 {
                    -9.0
                } else {
                    -2.0
                };
                (car.towards(z), 0.0)
            },
        ));
        // Close to the kerb, one wheel over it now and then.
        list.push(drive(
            "along the kerb",
            fps,
            spacing_m,
            speed,
            |car, clock| (car.towards(-7.0 + (clock * 1.7).sin()), 0.0),
        ));
    }
    for speed in [9.0, 15.0, 24.0] {
        // Sideways, the tail sweeping the sidewalk.
        list.push(drive("sideways", fps, spacing_m, speed, |car, clock| {
            let slip = if (clock * 0.7).sin() > 0.0 { 0.9 } else { -0.9 };
            (car.towards(-8.0), slip)
        }));
    }
    list
}

#[test]
fn nobody_jumps() {
    for (spacing, fps) in [(7.5, 60.0), (2.6, 60.0), (7.5, 30.0)] {
        println!("one person every {spacing} m, {fps} pictures a second");
        for seen in all(spacing, fps) {
            assert!(seen.scared > 5, "nobody ran: {seen:?}");
            assert!(seen.jumps == 0, "{seen:?}");
            assert!(seen.hardest < 75.0 && seen.sharpest < 25.0, "{seen:?}");
            assert!(seen.longest_s < 0.2, "{seen:?}");
        }
    }
}
