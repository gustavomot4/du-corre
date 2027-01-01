//! How people move their bodies. Left alone they keep to their line. When a car
//! comes they see it, run aside in time, catch their breath, look at who did
//! that and walk back; a car standing in the way is walked around. Whatever
//! happens, they only ever move by their own speed, which takes time to change:
//! nobody is put somewhere else from one picture to the next.

use super::{Person, STROLL};
use crate::geometry::{Point, direction, distance, dot, right};
use crate::sim::Body;

/// A car is noticed this long before it arrives, by the slowest and by the
/// quickest, s.
const NOTICED_S: [f32; 2] = [1.1, 1.9];
/// From the side of a passing car, with shoulder room, to where one is safe, m.
const ROOM_M: f32 = 0.6;
/// The driver may still swerve: what one leaves for that, m/s² and at most m.
const SWERVE: f32 = 2.0;
const SWERVE_M: f32 = 0.7;
/// Half the size of a moving car, with shoulder room, m.
const MOVING_HALF: [f32; 2] = [2.35, 1.25];
/// The same of one that stands or crawls.
const STANDING_HALF: [f32; 2] = [2.55, 1.28];
/// Slower than this a car is only an obstacle, m/s.
const CRAWL: f32 = 2.2;
/// A car that bends its way is taken to go on so for this long, s.
const BENDS_S: f32 = 0.7;
/// What tyres can bend a way, m/s².
const GRIP: f32 = 12.0;
/// From a quick step aside to a sprint, m/s.
const HASTE: [f32; 2] = [1.9, 7.2];
/// How hard one speeds up when walking, and the least and most when running
/// for it, m/s².
const EASY: f32 = 6.5;
const HARD: [f32; 2] = [9.0, 30.0];
/// With the car already there: a leap, m/s and m/s².
pub(crate) const LEAP: f32 = 8.6;
const LEAP_PUSH: f32 = 60.0;
/// Nobody runs further than this from their line, m.
const LEAP_M: f32 = 3.4;
/// Further than this from their line, people walk back to it, m.
const LOST_M: f32 = 6.0;
/// Breath is caught for this long, s.
const FEAR_S: [f32; 2] = [0.9, 2.4];
/// Closer than this in time, it was a close call, s.
const CLOSE_S: f32 = 0.55;
/// People keep this far from each other when not on a line, m.
const ELBOW_ROOM_M: f32 = 0.55;
/// Turning on the heels, rad/s, and how soon a turn gets going, per second.
const TURN: f32 = 8.0;
const TURN_IN: f32 = 20.0;
/// The body tips over its feet into a change of pace: at most, rad, and how
/// soon, per second.
const TIPS: f32 = 0.18;
const TIPS_IN: f32 = 9.0;
/// While someone is off the line, their place on it goes at this share of the
/// pace.
pub(super) const LAG: f32 = 0.55;
/// Someone walking looks this far ahead for things in the way, m.
const LOOKS_M: f32 = 2.4;

/// Where the plans of a person put them right now.
#[derive(Debug, Clone, Copy)]
pub(super) struct Goal {
    pub at: Point,
    /// Along the line.
    pub way: [f32; 2],
    /// Where they would look.
    pub look: [f32; 2],
    pub pace: f32,
    pub stays: bool,
}

/// A car as those on foot see it: where it goes, which is not where its nose
/// points when it slides, and how wide a strip it takes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Coming {
    car: Body,
    /// Along the way it goes, unit vector, and how fast, m/s.
    way: [f32; 2],
    speed: f32,
    /// To the right, 1/m.
    bend: f32,
    /// Half of what it takes along that way and across it, m.
    half: [f32; 2],
}

impl Coming {
    pub(crate) fn new(car: &Body) -> Self {
        let side = right(car.heading);
        let vel = [0, 1].map(|k| car.heading[k] * car.speed + side[k] * car.slide);
        let speed = vel[0].hypot(vel[1]);
        let way = if speed > 0.5 {
            vel.map(|v| v / speed)
        } else {
            car.heading
        };
        let (along, across) = (dot(way, car.heading).abs(), dot(way, side).abs());
        let most = GRIP / speed.max(1.0);
        Self {
            car: *car,
            way,
            speed,
            bend: car.turn.clamp(-most, most) / speed.max(1.0),
            half: [
                MOVING_HALF[0] * along + MOVING_HALF[1] * across,
                MOVING_HALF[1] * along + MOVING_HALF[0] * across,
            ],
        }
    }

    /// How far along its way the car passes `at`, and how far to the right of
    /// that way this is, m.
    fn meets(&self, at: Point) -> [f32; 2] {
        let to = [at[0] - self.car.at[0], at[2] - self.car.at[2]];
        let (x, y) = (dot(to, self.way), dot(to, right(self.way)));
        if self.bend.abs() < 1e-3 || x <= 0.0 {
            return [x, y];
        }
        // As if it always bent to the right.
        let (sign, r) = (self.bend.signum(), 1.0 / self.bend.abs());
        let y = y * sign;
        let angle = x.atan2(r - y);
        let most = self.speed * BENDS_S / r;
        if angle < most {
            return [angle * r, (r - x.hypot(r - y)) * sign];
        }
        // And from there straight on.
        let (s, c) = most.sin_cos();
        let (x, y) = (x - r * s, y - r * (1.0 - c));
        [most * r + x * c + y * s, (y * c - x * s) * sign]
    }
}

pub(crate) struct Danger {
    /// Where to run, unit vector, how fast, m/s, and how hard, m/s².
    pub way: [f32; 2],
    pub speed: f32,
    pub push: f32,
    close: bool,
    /// The car is already there.
    under: bool,
}

/// Moves a person for a moment. `others` are the places of everybody, and
/// `own` is which one is theirs.
pub(super) fn go(
    person: &mut Person,
    dt: f32,
    goal: &Goal,
    cars: &[Coming],
    others: &[Point],
    own: usize,
) {
    let danger = cars
        .iter()
        .filter_map(|car| danger(person, goal, car))
        .max_by(|a, b| a.push.total_cmp(&b.push));
    if let Some(danger) = &danger {
        let quick = (person.style >> 9 & 15) as f32 / 15.0;
        person.fear_s = FEAR_S[0] + (FEAR_S[1] - FEAR_S[0]) * quick;
        person.close_call |= danger.close;
        person.away = danger.way;
        person.watching = None;
    } else if person.fear_s <= 0.0 {
        person.close_call = false;
        person.away = [0.0; 2];
    }
    let bodies = cars.iter().map(|c| &c.car);
    let blocked = bodies.clone().any(|car| in_the_way(person, goal, car));
    let lost = distance(person.at, goal.at) > LOST_M;
    person.free |= danger.is_some() || blocked || lost;
    let before = person.vel;
    let mut tips = [0.0; 2];
    if person.free {
        roam(person, dt, goal, danger, bodies, others, own);
        tips = [0, 1].map(|k| (person.vel[k] - before[k]) / dt.max(1e-3) / 9.81 * 0.3);
        let back = distance(person.at, goal.at) < 0.22;
        person.free = person.fear_s > 0.0 || blocked || !back;
    } else {
        follow(person, dt, goal);
    }
    let size = tips[0].hypot(tips[1]);
    let share = (TIPS / size.max(1e-4)).min(1.0);
    let ease = (dt * TIPS_IN).min(1.0);
    person.lean = [0, 1].map(|k| person.lean[k] + (tips[k] * share - person.lean[k]) * ease);
    let to = [goal.at[0] - person.at[0], goal.at[2] - person.at[2]];
    person.behind_m = if person.free { dot(to, goal.way) } else { 0.0 };
    person.astray_m = to[0].hypot(to[1]);
}

/// Along the line, at the pace of the day.
fn follow(person: &mut Person, dt: f32, goal: &Goal) {
    let look = match person.watching {
        Some(spot) => direction(person.at, spot),
        None => goal.look,
    };
    turn(person, look, TURN, dt);
    let before = person.at;
    // Changing from one line to another is a walk, not a jump.
    let gap = distance(person.at, goal.at);
    let hurry = if goal.stays {
        STROLL
    } else {
        goal.pace.max(0.8) * 1.35
    };
    let most = hurry * dt;
    let share = if gap < most { 1.0 } else { most / gap };
    for k in 0..3 {
        person.at[k] += (goal.at[k] - person.at[k]) * share;
    }
    // The feet follow the body, never the other way round.
    let speed = gap * share / dt.max(1e-3);
    person.vel = [0, 2].map(|k| (person.at[k] - before[k]) / dt.max(1e-3));
    person.speed += (speed - person.speed) * (dt * 14.0).min(1.0);
    step_out(person, person.speed, dt);
}

/// Off the line: running, standing in shock, or on the way back.
fn roam<'a>(
    person: &mut Person,
    dt: f32,
    goal: &Goal,
    danger: Option<Danger>,
    cars: impl Iterator<Item = &'a Body> + Clone,
    others: &[Point],
    own: usize,
) {
    let (mut want, push) = match &danger {
        Some(danger) => (danger.way.map(|v| v * danger.speed), danger.push),
        None if person.fear_s > 0.0 => ([0.0; 2], EASY * 1.6),
        None => (walk_back(person, goal, cars), EASY),
    };
    for (k, other) in others.iter().enumerate() {
        let away = [person.at[0] - other[0], person.at[2] - other[2]];
        let gap = away[0].hypot(away[1]);
        if k != own && gap < ELBOW_ROOM_M && gap > 0.01 {
            let nudge = (1.0 - gap / ELBOW_ROOM_M) / gap;
            want = match &danger {
                // Running for it, nobody slows down for the others.
                Some(danger) => {
                    let side = right(danger.way);
                    let aside = dot(away, side) * nudge * 2.0;
                    [0, 1].map(|k| want[k] + side[k] * aside)
                }
                None => [0, 1].map(|k| want[k] + away[k] * nudge),
            };
        }
    }
    // A wall may be close: one stops in time for it, unless the car is there.
    let out = [person.at[0] - goal.at[0], person.at[2] - goal.at[2]];
    let far = out[0].hypot(out[1]);
    let outward = dot(out, want) / far.max(0.01);
    if danger.as_ref().is_some_and(|d| !d.under) && outward > 0.0 {
        let most = (2.0 * push * 0.7 * (LEAP_M - far).max(0.0)).sqrt();
        want = want.map(|v| v * (most / outward).min(1.0));
    }
    let change = [want[0] - person.vel[0], want[1] - person.vel[1]];
    let share = (push * dt / change[0].hypot(change[1]).max(1e-4)).min(1.0);
    person.vel = [0, 1].map(|k| person.vel[k] + change[k] * share);
    person.at[0] += person.vel[0] * dt;
    person.at[2] += person.vel[1] * dt;
    person.at[1] += (goal.at[1] - person.at[1]).clamp(-1.5 * dt, 1.5 * dt);
    let speed = person.vel[0].hypot(person.vel[1]);
    person.speed = speed;
    if speed > 0.35 {
        turn(person, person.vel.map(|v| v / speed), TURN * 1.3, dt);
    } else if let Some(spot) = person.watching {
        let look = direction(person.at, spot);
        turn(person, look, TURN * 0.7, dt);
    } else {
        person.spin = 0.0;
    }
    step_out(person, speed, dt);
}

/// The velocity that leads back to the line, around whatever stands there.
fn walk_back<'a>(person: &Person, goal: &Goal, cars: impl Iterator<Item = &'a Body>) -> [f32; 2] {
    let moves = goal.pace > 0.0;
    let from = [person.at[0], person.at[2]];
    let ahead = if moves { 0.9 } else { 0.0 };
    let to = [0, 1].map(|k| goal.at[k * 2] + goal.way[k] * ahead);
    let most = if moves { goal.pace * 1.3 } else { 1.35 };
    // Falls in with the place on the line, which goes slowly meanwhile.
    let drift = goal.pace * LAG;
    let mut want = [0, 1].map(|k| goal.way[k] * drift + (goal.at[k * 2] - from[k]) * 1.8);
    for car in cars {
        if !level(person.at, car) || car.speed.abs() > CRAWL {
            continue;
        }
        let (mut start, mut end) = (local(from, car), local(to, car));
        let side = right(car.heading);
        let there = |p: [f32; 2]| [0, 1].map(|k| car.heading[k] * p[0] + side[k] * p[1]);
        // Rubbing along the bodywork: out first.
        let deep = [0, 1].map(|k| STANDING_HALF[k] - start[k].abs());
        if deep[0] > 0.0 && deep[1] > 0.0 {
            let k = usize::from(deep[1] < deep[0]);
            let mut out = [0.0; 2];
            out[k] = start[k].signum();
            start[k] = out[k] * STANDING_HALF[k];
            let push = there(out);
            want = [0, 1].map(|k| want[k] + push[k] * 1.2);
        }
        if !crosses(start, end) {
            continue;
        }
        let inside = |p: [f32; 2]| p[0].abs() < STANDING_HALF[0] && p[1].abs() < STANDING_HALF[1];
        if !moves && inside(end) {
            // Their place is under a car.
            return [0.0; 2];
        }
        // What counts is where the line comes out on the other side.
        let way = [dot(goal.way, car.heading), dot(goal.way, side)];
        for _ in 0..14 {
            if inside(end) {
                end = [0, 1].map(|k| end[k] + way[k] * 0.5);
            }
        }
        let corner = [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]]
            .map(|c: [f32; 2]| {
                [
                    c[0] * STANDING_HALF[0] * 1.05,
                    c[1] * STANDING_HALF[1] * 1.08,
                ]
            })
            .into_iter()
            .filter(|c| !crosses(start, *c) && gap(start, *c) > 0.25)
            .min_by(|a, b| {
                let length = |c: &[f32; 2]| {
                    let round = if crosses(*c, end) { 1.5 } else { 0.0 };
                    gap(start, *c) + gap(*c, end) + round
                };
                length(a).total_cmp(&length(b))
            });
        if let Some(corner) = corner {
            let way = there([corner[0] - start[0], corner[1] - start[1]]);
            let far = way[0].hypot(way[1]).max(0.05);
            want = way.map(|v| v / far * most);
        }
    }
    let size = want[0].hypot(want[1]);
    want.map(|v| v * (most / size.max(1e-4)).min(1.0))
}

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn level(at: Point, car: &Body) -> bool {
    (at[1] - car.at[1]).abs() < 3.0
}

/// Ahead of the middle of the car and to its right.
fn local(p: [f32; 2], car: &Body) -> [f32; 2] {
    let to = [p[0] - car.at[0], p[1] - car.at[2]];
    [dot(to, car.heading), dot(to, right(car.heading))]
}

/// Whether the way from `a` to `b` goes through a standing car.
fn crosses(a: [f32; 2], b: [f32; 2]) -> bool {
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for k in 0..2 {
        let half = STANDING_HALF[k] - 0.01;
        let way = b[k] - a[k];
        if way.abs() < 1e-5 {
            if a[k].abs() >= half {
                return false;
            }
            continue;
        }
        let (one, two) = ((-half - a[k]) / way, (half - a[k]) / way);
        from = from.max(one.min(two));
        to = to.min(one.max(two));
    }
    from < to
}

/// A standing car between a person and where they are going.
fn in_the_way(person: &Person, goal: &Goal, car: &Body) -> bool {
    if car.speed.abs() > CRAWL || !level(person.at, car) {
        return false;
    }
    let from = [person.at[0], person.at[2]];
    if gap(from, [car.at[0], car.at[2]]) > 7.0 {
        return false;
    }
    let ahead = if goal.pace > 0.0 { LOOKS_M } else { 0.0 };
    let to = [
        goal.at[0] + goal.way[0] * ahead,
        goal.at[2] + goal.way[1] * ahead,
    ];
    crosses(local(from, car), local(to, car))
}

fn danger(person: &Person, goal: &Goal, coming: &Coming) -> Option<Danger> {
    let quick = (person.style >> 13 & 15) as f32 / 15.0;
    let first = person.style & 64 == 0;
    let begun = Begun {
        away: person.away,
        vel: person.vel,
        home: [goal.at[0], goal.at[2]],
    };
    threat(person.at, quick, first, &begun, coming)
}

/// What someone in the way of a car was already doing about it.
pub(crate) struct Begun {
    /// Where they run to, if they do.
    pub away: [f32; 2],
    pub vel: [f32; 2],
    /// They do not run further than the leap from here.
    pub home: [f32; 2],
}

/// What a car makes somebody do: nothing, a step aside, a run or a leap, so much
/// more the later they see it. `quick`, 0..1, is who sees it first, and `first`
/// the side taken when both are as good.
pub(crate) fn threat(
    at: Point,
    quick: f32,
    first: bool,
    begun: &Begun,
    coming: &Coming,
) -> Option<Danger> {
    let speed = coming.speed;
    if !level(at, &coming.car) {
        return None;
    }
    if speed > 0.4
        && let Some(leap) = leap(at, begun, coming)
    {
        return Some(leap);
    }
    let notices = NOTICED_S[0] + (NOTICED_S[1] - NOTICED_S[0]) * quick;
    let [along, across] = coming.meets(at);
    let arrives = (along - coming.half[0]).max(0.0) / speed.max(CRAWL);
    if speed < CRAWL || along < -coming.half[0] - 0.3 || arrives > notices {
        return None;
    }
    let clear = coming.half[1] + ROOM_M + (SWERVE * arrives * arrives).min(SWERVE_M);
    if across.abs() > clear {
        return None;
    }
    // One keeps running to the side one began with, unless the car is there.
    let side = right(coming.way);
    let began = dot(side, begun.away);
    let sign = if began.abs() > 0.3 && across.abs() < 0.8 {
        began.signum()
    } else if across.abs() > 0.05 {
        across.signum()
    } else if first {
        1.0
    } else {
        -1.0
    };
    // With no room there and time enough, to the other one.
    let out = [at[0] - begun.home[0], at[2] - begun.home[1]];
    let ends = |sign: f32| {
        let left = clear - across * sign + 0.1;
        gap([0, 1].map(|k| out[k] + side[k] * sign * left), [0.0; 2])
    };
    let sign = if ends(sign) > LEAP_M && ends(-sign) < LEAP_M && arrives > CLOSE_S {
        -sign
    } else {
        sign
    };
    // Out of its way in time, whatever that takes, and then further with no hurry.
    let must = (coming.half[1] + 0.15 - across * sign).max(0.0);
    let left = clear - across * sign + 0.1;
    let soon = arrives.max(0.12);
    let calm = arrives.max(0.6);
    Some(Danger {
        way: side.map(|v| v * sign),
        speed: (must * 1.9 / soon)
            .max(left * 1.7 / calm)
            .clamp(HASTE[0], HASTE[1]),
        push: (must * 3.8 / (soon * soon)).clamp(HARD[0], HARD[1]),
        close: arrives < CLOSE_S,
        under: false,
    })
}

/// The quickest way out for somebody the car has reached.
fn leap(at: Point, begun: &Begun, coming: &Coming) -> Option<Danger> {
    let car = &coming.car;
    let place = local([at[0], at[2]], car);
    if place[0].abs() >= MOVING_HALF[0] || place[1].abs() >= MOVING_HALF[1] {
        return None;
    }
    let goes = [car.speed, car.slide];
    let axes = [car.heading, right(car.heading)];
    let (time, way) = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)]
        .map(|(k, sign): (usize, f32)| {
            let deep = MOVING_HALF[k] - place[k] * sign;
            let way = axes[k].map(|v| v * sign);
            // Out of the way first, and only then past the nose or the tail.
            let speed = LEAP * 0.5 + dot(begun.vel, way).clamp(0.0, LEAP) * 0.5;
            let gains = speed - goes[k] * sign;
            (if gains > 0.3 { deep / gains } else { f32::MAX }, way)
        })
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let crawls = coming.speed < CRAWL;
    Some(Danger {
        way,
        speed: if crawls || time > 1.0 {
            (coming.speed + 1.2).min(LEAP)
        } else {
            LEAP
        },
        push: if crawls { HARD[1] } else { LEAP_PUSH },
        close: !crawls,
        under: true,
    })
}

/// Turns towards `to`, at most at `most` rad/s. A turn starts and ends softly.
fn turn(person: &mut Person, to: [f32; 2], most: f32, dt: f32) {
    let side = right(person.heading);
    let angle = dot(side, to).atan2(dot(person.heading, to));
    let want = (angle * 9.0).clamp(-most, most);
    person.spin += (want - person.spin) * (dt * TURN_IN).min(1.0);
    let (s, c) = (person.spin * dt).sin_cos();
    let turned = [0, 1].map(|k| person.heading[k] * c + side[k] * s);
    let size = turned[0].hypot(turned[1]).max(1e-4);
    person.heading = turned.map(|v| v / size);
}

fn step_out(person: &mut Person, speed: f32, dt: f32) {
    person.gait = (person.gait + speed * dt / (0.9 + 0.33 * speed)) % 64.0;
}

/// A dog on a leash, a little ahead and to the left of who holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dog {
    pub at: Point,
    pub heading: [f32; 2],
    pub speed: f32,
    pub gait: f32,
    vel: [f32; 2],
}

const LEASH_M: f32 = 1.45;

impl Dog {
    pub(super) fn beside(at: Point, heading: [f32; 2]) -> Self {
        Self {
            at: Self::place(at, heading),
            heading,
            speed: 0.0,
            gait: 0.0,
            vel: [0.0; 2],
        }
    }

    fn place(at: Point, heading: [f32; 2]) -> Point {
        let side = right(heading);
        [
            at[0] + heading[0] * 0.62 - side[0] * 0.5,
            at[1],
            at[2] + heading[1] * 0.62 - side[1] * 0.5,
        ]
    }

    pub(super) fn follow(&mut self, at: Point, heading: [f32; 2], speed: f32, dt: f32) {
        let to = Self::place(at, heading);
        let gap = [to[0] - self.at[0], to[2] - self.at[2]];
        let far = gap[0].hypot(gap[1]);
        let rests = speed < 0.2 && far < 0.45;
        let want = if rests {
            [0.0; 2]
        } else {
            [0, 1].map(|k| heading[k] * speed + gap[k] * 2.6)
        };
        let ease = (dt * 9.0).min(1.0);
        self.vel = [0, 1].map(|k| self.vel[k] + (want[k] - self.vel[k]) * ease);
        let mut next = [
            self.at[0] + self.vel[0] * dt,
            at[1],
            self.at[2] + self.vel[1] * dt,
        ];
        let away = distance(next, at);
        if away > LEASH_M {
            for k in [0, 2] {
                next[k] = at[k] + (next[k] - at[k]) * LEASH_M / away;
            }
        }
        let moved = distance(next, self.at) / dt.max(1e-3);
        self.at = next;
        self.speed += (moved - self.speed) * (dt * 8.0).min(1.0);
        self.gait = (self.gait + self.speed * dt / (0.42 + 0.12 * self.speed)) % 64.0;
        if self.speed > 0.3 {
            let size = self.vel[0].hypot(self.vel[1]).max(1e-3);
            let ease = (dt * 6.0).min(1.0);
            let blend =
                [0, 1].map(|k| self.heading[k] + (self.vel[k] / size - self.heading[k]) * ease);
            let size = blend[0].hypot(blend[1]);
            if size > 0.05 {
                self.heading = blend.map(|v| v / size);
            }
        }
    }
}
