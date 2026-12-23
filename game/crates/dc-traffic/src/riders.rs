//! Whoever rides a bicycle along the lane in the middle of the avenue: keeps to
//! the right, waits at the lights and swerves out of the way of a car.

use dc_world::signals::small_hours;
use dc_world::{Halt, LifeMap, Signal};

use crate::chance::Chance;
use crate::geometry::{Line, Point, direction, distance, dot, right};
use crate::sim::Body;

/// Lane for each rider by day and by night, both ways together, m.
const SPACING_M: [f32; 2] = [34.0, 95.0];
/// They live within this distance of the player, m.
const REACH_M: f32 = 165.0;
/// New ones start further than this, m.
const UNSEEN_M: f32 = 110.0;
const MOST: usize = 26;
/// From the line in the middle of the lane, m.
const KEEP_RIGHT_M: f32 = 0.72;
/// Between two riders one behind the other, wheel to wheel, m.
const GAP_M: f32 = 2.6;
const SPEEDS: [f32; 2] = [3.6, 6.6];
const PUSH: f32 = 0.9;
const BRAKE: f32 = 2.2;
/// Nobody swerves further than this from the lane, m, nor faster, m/s.
const LEAP_M: f32 = 2.8;
const RUN: f32 = 5.6;
/// Half the size of the player's car, with shoulder room, m.
const CAR_HALF: [f32; 2] = [2.35, 1.25];
/// Nobody pedals for this long after a scare, s.
const SHAKEN_S: f32 = 1.4;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RiderView {
    pub id: u32,
    pub style: u32,
    /// On the ground, in the middle of the bicycle.
    pub at: Point,
    pub heading: [f32; 2],
    pub speed: f32,
    /// Metres done, for the wheels and the pedals.
    pub rolled: f32,
    /// To the right, radians.
    pub lean: f32,
}

#[derive(Debug, Clone)]
struct Rider {
    id: u32,
    style: u32,
    ride: usize,
    s: f32,
    way: f32,
    wish: f32,
    speed: f32,
    rolled: f32,
    lean: f32,
    leap: [f32; 2],
    shaken_s: f32,
    at: Point,
    heading: [f32; 2],
}

struct Track {
    line: Line,
    halts: Vec<Halt>,
}

pub struct Riders {
    tracks: Vec<Track>,
    chance: Chance,
    riders: Vec<Rider>,
    night: bool,
    late: bool,
    filled: bool,
    next_id: u32,
}

impl Riders {
    pub fn new(life: &LifeMap, seed: u64) -> Self {
        let tracks = life.rides.iter().map(|r| Track {
            line: Line::new(r.points.clone()),
            halts: r.halts.clone(),
        });
        Self {
            tracks: tracks.collect(),
            chance: Chance::new(seed),
            riders: Vec::new(),
            night: false,
            late: false,
            filled: false,
            next_id: 0,
        }
    }

    pub fn set_hour(&mut self, hour: f32, night: bool) {
        self.late = small_hours(hour);
        self.night = night;
    }

    pub fn clear(&mut self) {
        self.riders.clear();
        self.filled = false;
    }

    pub fn riders(&self) -> impl Iterator<Item = RiderView> + '_ {
        self.riders.iter().map(|r| RiderView {
            id: r.id,
            style: r.style,
            at: r.at,
            heading: r.heading,
            speed: r.speed,
            rolled: r.rolled,
            lean: r.lean,
        })
    }

    pub fn update(&mut self, dt: f32, clock: f64, player: &Body, loose: &[Body]) {
        let dt = dt.clamp(0.0, 0.1);
        self.renew(player);
        let before: Vec<(usize, f32, f32)> =
            self.riders.iter().map(|r| (r.ride, r.way, r.s)).collect();
        for (i, rider) in self.riders.iter_mut().enumerate() {
            let track = &self.tracks[rider.ride];
            let ahead = before
                .iter()
                .enumerate()
                .filter(|(k, (ride, way, _))| *k != i && *ride == rider.ride && *way == rider.way)
                .map(|(_, (.., s))| (s - rider.s) * rider.way - GAP_M)
                .filter(|gap| *gap > -GAP_M)
                .fold(f32::MAX, f32::min);
            let light = held_at(track, rider, clock, self.late);
            step(rider, track, dt, ahead.min(light));
            let mut chased = swerve(rider, dt, player);
            for car in loose {
                chased |= swerve(rider, dt, car);
            }
            if !chased {
                let far = rider.leap[0].hypot(rider.leap[1]);
                let less = (1.0 - dt * 1.2 / far.max(0.01)).max(0.0);
                rider.leap = rider.leap.map(|v| v * less);
            }
        }
    }

    fn renew(&mut self, player: &Body) {
        let tracks = &self.tracks;
        self.riders.retain(|r| {
            let length = tracks[r.ride].line.length();
            distance(r.at, player.at) < REACH_M + 20.0 && r.s > 0.0 && r.s < length
        });
        let spacing = SPACING_M[usize::from(self.night)];
        let mut wanted = 0.0;
        let mut spans = Vec::new();
        for (ride, track) in self.tracks.iter().enumerate() {
            let Some(near) = track.line.nearest(player.at, 0.0) else {
                continue;
            };
            if near.distance < REACH_M {
                let half = (REACH_M.powi(2) - near.distance.powi(2)).sqrt();
                let from = (near.along - half).max(1.0);
                let to = (near.along + half).min(track.line.length() - 1.0);
                if to > from {
                    wanted += (to - from) / spacing;
                    spans.push((ride, from, to));
                }
            }
        }
        let wanted = (wanted.round() as usize).min(MOST);
        let tries = if self.filled { 1 } else { wanted * 4 };
        for _ in 0..tries {
            if self.riders.len() >= wanted || spans.is_empty() {
                break;
            }
            let (ride, from, to) = spans[self.chance.next() as usize % spans.len()];
            let s = self.chance.between(from, to);
            let line = &self.tracks[ride].line;
            let at = line.at(s);
            let hidden = if self.filled { UNSEEN_M } else { 8.0 };
            let way = if self.chance.share() < 0.5 { 1.0 } else { -1.0 };
            let close = |r: &Rider| r.ride == ride && r.way == way && (r.s - s).abs() < 6.0;
            if distance(at, player.at) < hidden || self.riders.iter().any(close) {
                continue;
            }
            self.next_id = self.next_id.wrapping_add(1);
            let wish = self.chance.between(SPEEDS[0], SPEEDS[1]);
            self.riders.push(Rider {
                id: self.next_id,
                style: self.chance.next() as u32,
                ride,
                s,
                way,
                wish,
                speed: wish,
                rolled: self.chance.between(0.0, 50.0),
                lean: 0.0,
                leap: [0.0; 2],
                shaken_s: 0.0,
                at,
                heading: line.heading(s).map(|v| v * way),
            });
        }
        self.filled = true;
    }
}

/// Distance to the line of a closed light, m.
fn held_at(track: &Track, rider: &Rider, clock: f64, late: bool) -> f32 {
    let end = usize::from(rider.way < 0.0);
    track
        .halts
        .iter()
        .map(|h| ((h.before[end] - rider.s) * rider.way, h))
        .filter(|(gap, _)| *gap > -0.3 && *gap < 60.0)
        .filter(|(gap, h)| match h.phase.signal(clock, late) {
            Signal::Go | Signal::Blink => false,
            // Too late to stop for it.
            Signal::Hurry => rider.speed.powi(2) / (2.0 * BRAKE) < *gap,
            Signal::Stop => true,
        })
        .map(|(gap, _)| gap.max(0.0))
        .fold(f32::MAX, f32::min)
}

fn step(rider: &mut Rider, track: &Track, dt: f32, room: f32) {
    // As fast as still lets one stop in the room there is.
    let safe = (2.0 * BRAKE * 0.7 * (room - 0.25).max(0.0)).sqrt();
    let goal = if rider.shaken_s > 0.0 {
        0.0
    } else {
        rider.wish.min(safe)
    };
    let change = (goal - rider.speed).clamp(-BRAKE * 1.6 * dt, PUSH * dt);
    rider.speed = (rider.speed + change).max(0.0);
    rider.shaken_s = (rider.shaken_s - dt).max(0.0);
    let moved = rider.speed * dt;
    rider.s += moved * rider.way;
    rider.rolled = (rider.rolled + moved) % 1000.0;
    let line = &track.line;
    let s = rider.s.clamp(0.0, line.length());
    let way = line.heading(s).map(|v| v * rider.way);
    let blend =
        [0, 1].map(|k| rider.heading[k] + (way[k] - rider.heading[k]) * (dt * 4.0).min(1.0));
    let size = blend[0].hypot(blend[1]);
    let heading = if size > 0.05 {
        blend.map(|v| v / size)
    } else {
        way
    };
    let turn = dot(right(rider.heading), heading) / dt.max(1e-3);
    let lean = (turn * rider.speed / 9.81).clamp(-0.35, 0.35);
    rider.lean += (lean - rider.lean) * (dt * 5.0).min(1.0);
    rider.heading = heading;
    let at = line.at(s);
    let side = right(way);
    rider.at = [
        at[0] + side[0] * KEEP_RIGHT_M + rider.leap[0],
        at[1],
        at[2] + side[1] * KEEP_RIGHT_M + rider.leap[1],
    ];
}

fn swerve(rider: &mut Rider, dt: f32, car: &Body) -> bool {
    let danger = escape(&mut rider.at, &mut rider.leap, dt, car);
    if let Some(away) = danger {
        rider.shaken_s = SHAKEN_S;
        let blend = [0, 1].map(|k| rider.heading[k] + away[k] * dt * 5.0);
        rider.heading = direction([0.0; 3], [blend[0], 0.0, blend[1]]);
    }
    danger.is_some()
}

/// Moves whoever is in the way of a car to the side, and out of it whatever
/// happens. Tells which way they run, if the car is coming.
fn escape(at: &mut Point, leap: &mut [f32; 2], dt: f32, car: &Body) -> Option<[f32; 2]> {
    let to = [at[0] - car.at[0], at[2] - car.at[2]];
    let side = right(car.heading);
    let (along, across) = (dot(to, car.heading), dot(to, side));
    let level = (at[1] - car.at[1]).abs() < 3.0;
    let going = along * car.speed.signum();
    let danger = level
        && car.speed.abs() > 2.2
        && across.abs() < 1.9
        && going > -1.0
        && going < car.speed.abs() * 1.25 + 2.5;
    let away = if across == 0.0 { 1.0 } else { across.signum() };
    if danger && leap[0].hypot(leap[1]) < LEAP_M {
        for k in 0..2 {
            leap[k] += side[k] * away * RUN * dt;
        }
    }
    let inside = level && along.abs() < CAR_HALF[0] && across.abs() < CAR_HALF[1];
    if inside {
        let push = (CAR_HALF[1] - across.abs()) * away;
        for k in 0..2 {
            leap[k] += side[k] * push;
            at[k * 2] += side[k] * push;
        }
    }
    danger.then(|| side.map(|v| v * away))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::tests::phase;
    use crate::people::tests::PARKED;
    use dc_world::Ride;

    fn avenue() -> LifeMap {
        LifeMap {
            rides: vec![Ride {
                points: vec![[-300.0, 0.0, 0.0], [300.0, 0.0, 0.0]],
                halts: vec![Halt {
                    before: [292.0, 308.0],
                    phase: phase(false),
                }],
            }],
            ..LifeMap::default()
        }
    }

    fn run(riders: &mut Riders, seconds: f32, player: &Body, mut each: impl FnMut(&Riders, f64)) {
        for k in 0..(seconds * 30.0) as usize {
            let clock = k as f64 / 30.0;
            riders.update(1.0 / 30.0, clock, player, &[]);
            each(riders, clock);
        }
    }

    #[test]
    fn they_keep_right_wait_at_the_light_and_do_not_touch() {
        let mut riders = Riders::new(&avenue(), 5);
        let (mut crossed, mut waited) = (0, 0);
        run(&mut riders, 150.0, &PARKED, |all, clock| {
            let list: Vec<RiderView> = all.riders().collect();
            for (i, one) in list.iter().enumerate() {
                // Heading +x, the right side is +z.
                assert!(one.at[2] * one.heading[0].signum() > 0.5, "{one:?}");
                let inside = one.at[0].abs() < 7.0;
                if inside && one.speed > 0.5 {
                    crossed += 1;
                    let red = phase(false).red_left(clock, false);
                    let start = phase(false).red_left(clock - 4.0, false);
                    assert!(red == 0.0 || start == 0.0, "{one:?} at {clock:.1} s");
                }
                waited += usize::from(one.speed < 0.05);
                for other in &list[i + 1..] {
                    if one.heading[0] * other.heading[0] > 0.0 {
                        assert!(distance(one.at, other.at) > 1.7, "{one:?} {other:?}");
                    }
                }
            }
        });
        assert!(crossed > 100 && waited > 100, "{crossed} {waited}");
    }

    #[test]
    fn fewer_ride_at_night() {
        let mut day = Riders::new(&avenue(), 5);
        let mut night = Riders::new(&avenue(), 5);
        night.set_hour(21.0, true);
        day.update(0.1, 0.0, &PARKED, &[]);
        night.update(0.1, 0.0, &PARKED, &[]);
        assert!(day.riders().count() > 2 * night.riders().count());
        assert!(night.riders().count() > 0);
    }

    #[test]
    fn a_car_down_the_lane_hits_nobody() {
        let mut riders = Riders::new(&avenue(), 9);
        let mut car = Body {
            at: [-140.0, 0.0, 0.4],
            heading: [1.0, 0.0],
            speed: 15.0,
        };
        for k in 0..540 {
            car.at[0] += car.speed / 30.0;
            riders.update(1.0 / 30.0, f64::from(k) / 30.0, &car, &[]);
            for one in riders.riders() {
                let to = [one.at[0] - car.at[0], one.at[2] - car.at[2]];
                assert!(to[0].abs() > 1.9 || to[1].abs() > 0.83, "{one:?} {car:?}");
            }
        }
    }
}
