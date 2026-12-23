//! How people move their bodies. Left alone they keep to their line. When a car
//! comes they see it, run aside in time, catch their breath, look at who did
//! that and walk back; a car standing in the way is walked around.

use super::{Person, RUN, STROLL};
use crate::geometry::{Point, direction, distance, dot, right};
use crate::sim::Body;

/// A car is noticed this long before it arrives, by the slowest and by the
/// quickest, s.
const NOTICED_S: [f32; 2] = [1.0, 1.7];
/// From the middle of a passing car to where one is safe, m.
const CLEAR_M: f32 = 1.85;
/// Half the size of a moving car, with shoulder room, m.
const MOVING_HALF: [f32; 2] = [2.35, 1.25];
/// The same of one that stands or crawls.
const STANDING_HALF: [f32; 2] = [2.55, 1.28];
/// Slower than this a car is only an obstacle, m/s.
const CRAWL: f32 = 2.2;
const SPRINT: f32 = 8.5;
/// How hard one speeds up when walking and when running for it, m/s².
const EASY: f32 = 6.5;
const HARD: f32 = 34.0;
/// Nobody runs further than this from their line, m.
const LEAP_M: f32 = 3.4;
/// Breath is caught for this long, s.
const FEAR_S: [f32; 2] = [0.9, 2.4];
/// Closer than this in time, it was a close call, s.
const CLOSE_S: f32 = 0.55;
/// People keep this far from each other when not on a line, m.
const ELBOW_ROOM_M: f32 = 0.55;
/// Turning on the heels, rad/s.
const TURN: f32 = 8.0;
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

struct Danger {
    way: [f32; 2],
    speed: f32,
    close: bool,
}

/// Moves a person for a moment. `others` are the places of everybody, and
/// `own` is which one is theirs.
pub(super) fn go<'a>(
    person: &mut Person,
    dt: f32,
    goal: &Goal,
    cars: impl Iterator<Item = &'a Body> + Clone,
    others: &[Point],
    own: usize,
) {
    let danger = cars
        .clone()
        .filter_map(|car| danger(person, car))
        .max_by(|a, b| a.speed.total_cmp(&b.speed));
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
    let blocked = cars.clone().any(|car| in_the_way(person, goal, car));
    if danger.is_some() || blocked {
        if !person.free {
            person.vel = person.heading.map(|v| v * person.speed);
        }
        person.free = true;
    }
    if person.free {
        roam(person, dt, goal, danger, cars.clone(), others, own);
        let back = distance(person.at, goal.at) < 0.22;
        person.free = person.fear_s > 0.0 || blocked || !back;
    } else {
        follow(person, dt, goal);
    }
    // Whatever happens, nobody is run over.
    for car in cars {
        if let Some(push) = overlap(person.at, car, MOVING_HALF)
            && car.speed.abs() > 0.4
        {
            person.at[0] += push[0];
            person.at[2] += push[1];
            if !person.free {
                person.vel = [0.0; 2];
                person.free = true;
            }
            person.fear_s = person.fear_s.max(FEAR_S[0]);
            person.close_call |= car.speed.abs() > CRAWL;
        }
    }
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
    turn(person, look, TURN * dt);
    // Changing from one line to another is a walk, not a jump.
    let gap = distance(person.at, goal.at);
    let hurry = if goal.stays {
        STROLL
    } else {
        goal.pace.max(0.8) * 1.35
    };
    let most = hurry * dt;
    let share = if gap < most || gap > 6.0 {
        1.0
    } else {
        most / gap
    };
    for k in 0..3 {
        person.at[k] += (goal.at[k] - person.at[k]) * share;
    }
    // The feet follow the body, never the other way round.
    let moved = if gap > 6.0 { 0.0 } else { gap * share };
    let speed = moved / dt.max(1e-3);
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
        Some(danger) => (danger.way.map(|v| v * danger.speed), HARD),
        None if person.fear_s > 0.0 => ([0.0; 2], EASY * 1.6),
        None => (walk_back(person, goal, cars), EASY),
    };
    if danger.is_none() && person.fear_s <= 0.0 {
        for (k, other) in others.iter().enumerate() {
            let away = [person.at[0] - other[0], person.at[2] - other[2]];
            let gap = away[0].hypot(away[1]);
            if k != own && gap < ELBOW_ROOM_M && gap > 0.01 {
                let nudge = (1.0 - gap / ELBOW_ROOM_M) / gap;
                want = [0, 1].map(|k| want[k] + away[k] * nudge);
            }
        }
    }
    // A wall may be close: beyond the leap only a car itself pushes.
    let out = [person.at[0] - goal.at[0], person.at[2] - goal.at[2]];
    if danger.is_some() && out[0].hypot(out[1]) > LEAP_M && dot(out, want) > 0.0 {
        want = [0.0; 2];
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
        turn(person, person.vel.map(|v| v / speed), TURN * 1.4 * dt);
    } else if let Some(spot) = person.watching {
        let look = direction(person.at, spot);
        turn(person, look, TURN * 0.7 * dt);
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

fn danger(person: &Person, car: &Body) -> Option<Danger> {
    let speed = car.speed.abs();
    if speed < CRAWL || !level(person.at, car) {
        return None;
    }
    let [along, across] = local([person.at[0], person.at[2]], car);
    let going = along * car.speed.signum();
    let quick = (person.style >> 13 & 15) as f32 / 15.0;
    let notices = NOTICED_S[0] + (NOTICED_S[1] - NOTICED_S[0]) * quick;
    let arrives = (going - MOVING_HALF[0]).max(0.0) / speed;
    if going < -MOVING_HALF[0] - 0.3 || arrives > notices || across.abs() > CLEAR_M {
        return None;
    }
    // One keeps running to the side one began with, unless the car is there.
    let side = right(car.heading);
    let began = dot(side, person.away);
    let sign = if began.abs() > 0.3 && across.abs() < 0.8 {
        began.signum()
    } else if across.abs() > 0.05 {
        across.signum()
    } else if person.style & 64 == 0 {
        1.0
    } else {
        -1.0
    };
    let left = CLEAR_M - across * sign + 0.1;
    Some(Danger {
        way: side.map(|v| v * sign),
        speed: (left / arrives.max(0.08) * 1.35).clamp(RUN * 0.6, SPRINT),
        close: arrives < CLOSE_S,
    })
}

/// The shortest way out of a car, if someone is inside it.
fn overlap(at: Point, car: &Body, half: [f32; 2]) -> Option<[f32; 2]> {
    if !level(at, car) {
        return None;
    }
    let [along, across] = local([at[0], at[2]], car);
    if along.abs() >= half[0] || across.abs() >= half[1] {
        return None;
    }
    let out = if across < 0.0 { -1.0 } else { 1.0 };
    let push = (half[1] - across.abs()) * out;
    Some(right(car.heading).map(|v| v * push))
}

fn turn(person: &mut Person, to: [f32; 2], most: f32) {
    let ahead = dot(person.heading, to);
    let aside = dot(right(person.heading), to);
    let angle = aside.atan2(ahead);
    // Easing makes it a movement; the limit keeps it from being a snap.
    let angle = (angle * 0.35).clamp(-most, most);
    let (s, c) = angle.sin_cos();
    let side = right(person.heading);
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
