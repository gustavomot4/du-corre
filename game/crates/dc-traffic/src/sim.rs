//! The drivers. Each keeps a distance to whatever is ahead with the
//! Intelligent Driver Model (Treiber, Hennecke and Helbing, 2000), obeys the
//! lights and takes a junction only when nobody else is using its way.

use std::collections::{HashMap, VecDeque};

use dc_world::{StreetClass, StreetGraph};

use crate::chance::Chance;
use crate::geometry::{Point, Pose, direction, distance, dot, right};
use crate::kinds::{KINDS, Kind};
use crate::lanes::{LaneNet, Light, Signal, signal};
use crate::rules::{Verdict, judge};

const PULL: f32 = 1.7;
const BRAKE: f32 = 2.3;
const HARDEST: f32 = 8.0;
const HEADWAY_S: f32 = 1.2;
const GAP_M: f32 = 1.7;
/// Behind something that will not move, room is left to pull out, m.
const WIDE_GAP_M: f32 = 3.6;
/// How far ahead a driver looks, m.
const SIGHT_M: f32 = 75.0;
/// Half the player's width and some air, m.
const PASSING_M: f32 = 0.93;
/// Decisions per second; between them cars just keep their acceleration.
const THINK_S: f32 = 1.0 / 30.0;
/// A stretch too short to wait in without blocking the junction behind, m.
const STUB_M: f32 = 8.0;
/// A driver knocked aside finds the lane again from this far, m, and turned
/// away from it by no more than this (cosine).
const REJOIN_M: f32 = 3.4;
const REJOIN_ALONG: f32 = 0.55;
/// Slower than this a loose car is standing, m/s.
const STANDING_MPS: f32 = 0.35;
/// A siren is minded from this far behind, m: drivers slow down to this part of
/// their pace and keep this much to the right, m.
const SIREN_M: f32 = 48.0;
const GIVING_WAY: f32 = 0.6;
const GIVING_WAY_M: f32 = 0.5;

#[derive(Debug, Clone, Copy)]
pub struct Settings {
    /// Never more cars than this.
    pub most: usize,
    /// Cars live within this distance of the player, m.
    pub reach_m: f32,
    /// Lane length for each car on a busy avenue, m.
    pub spacing_m: f32,
    pub seed: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            most: 110,
            reach_m: 380.0,
            spacing_m: 40.0,
            seed: 1,
        }
    }
}

/// Something on the road that traffic does not control: the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    pub at: Point,
    /// Unit vector on the ground, (x, z).
    pub heading: [f32; 2],
    /// Along the heading, m/s.
    pub speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    Driving,
    /// Knocked out of its lane: physics moves it from here on.
    Loose,
}

/// What it takes to draw a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarView {
    pub id: u32,
    /// Index in `KINDS`.
    pub kind: usize,
    /// A number to pick the paint from.
    pub style: u32,
    pub pose: Pose,
    pub speed: f32,
    /// Driven so far, to turn the wheels, m.
    pub driven_m: f32,
    /// Front wheels, positive to the left, rad.
    pub steer: f32,
    pub braking: bool,
    /// Turn signal: 1 right, -1 left, 0 off.
    pub blink: i8,
    /// How long the player has been keeping it from going on, s.
    pub held_up_s: f32,
    /// How long it has been standing, s.
    pub still_s: f32,
    pub doing: Doing,
}

/// Right of way through one turn, kept until the tail is out of it.
#[derive(Debug, Clone, Copy)]
struct Claim {
    turn: u32,
    /// Driven since leaving it, once left, m.
    past: Option<f32>,
}

#[derive(Debug, Clone)]
struct Car {
    id: u32,
    kind: usize,
    style: u32,
    lane: u32,
    /// Of the front axle, along the lane, m.
    s: f32,
    /// Still this far to the right of the lane after changing to it, m.
    aside: f32,
    speed: f32,
    driven: f32,
    steer: f32,
    push: f32,
    /// Its own idea of the speed limit.
    eager: f32,
    route: VecDeque<u32>,
    claims: Vec<Claim>,
    front: Point,
    rear: Point,
    /// Waiting at a junction, s.
    waiting: f32,
    /// Behind something slow, s.
    slowed: f32,
    held_up: f32,
    /// Making room for a siren.
    gives_way: bool,
    doing: Doing,
    /// Without moving or without a driver, s.
    idle_s: f32,
    gone: bool,
}

/// The nearest reason to slow down.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Because {
    Nothing,
    Car,
    Player,
    Person,
    Line,
}

struct Plan {
    push: f32,
    because: Because,
    /// Speed of whoever is ahead, when that is the reason.
    ahead: f32,
}

pub struct Traffic {
    net: LaneNet,
    settings: Settings,
    chance: Chance,
    cars: Vec<Car>,
    next_id: u32,
    clock: f64,
    since_thought: f32,
    /// Lanes around the player with their share of the traffic, running total.
    around: Vec<(u32, f32)>,
    around_at: Option<Point>,
    filled: bool,
    /// People on the carriageway.
    afoot: Vec<Point>,
    /// Police in a hurry.
    sirens: Vec<Body>,
}

/// How busy a kind of street is.
fn flow(class: StreetClass) -> f32 {
    match class {
        StreetClass::Trunk | StreetClass::Primary => 1.0,
        StreetClass::Secondary => 0.65,
        StreetClass::Tertiary => 0.32,
        StreetClass::Residential => 0.10,
        StreetClass::Service => 0.0,
    }
}

fn follow(speed: f32, wanted: f32, room: f32, ahead: f32, gap: f32) -> f32 {
    let free = 1.0 - (speed / wanted.max(0.1)).powi(4);
    let closing = speed * (speed - ahead) / (2.0 * (PULL * BRAKE).sqrt());
    let keep = gap + (speed * HEADWAY_S + closing).max(0.0);
    PULL * (free.max(-1.4) - (keep / room.max(0.05)).powi(2))
}

impl Car {
    fn kind(&self) -> &'static Kind {
        &KINDS[self.kind]
    }

    fn pose(&self) -> Pose {
        Pose {
            front: self.front,
            rear: self.rear,
        }
    }
}

impl Traffic {
    pub fn new(graph: &StreetGraph, lights: &[Light], settings: Settings) -> Self {
        Self {
            net: LaneNet::build(graph, lights),
            settings,
            chance: Chance::new(settings.seed),
            cars: Vec::new(),
            next_id: 0,
            clock: 0.0,
            since_thought: THINK_S,
            around: Vec::new(),
            around_at: None,
            filled: false,
            afoot: Vec::new(),
            sirens: Vec::new(),
        }
    }

    pub fn net(&self) -> &LaneNet {
        &self.net
    }

    /// Seconds of traffic light time.
    pub fn clock(&self) -> f64 {
        self.clock
    }

    pub fn cars(&self) -> impl Iterator<Item = CarView> + '_ {
        self.cars.iter().map(|car| CarView {
            id: car.id,
            kind: car.kind,
            style: car.style,
            pose: car.pose(),
            speed: car.speed,
            driven_m: car.driven,
            steer: car.steer,
            braking: car.doing == Doing::Driving && (car.push < -0.6 || car.speed < 0.3),
            blink: self.blink(car),
            held_up_s: car.held_up,
            still_s: car.idle_s,
            doing: car.doing,
        })
    }

    /// Where a car is in its route and who holds its way, to find out why one
    /// does not move.
    pub fn explain(&self, id: u32) -> String {
        let Some(car) = self.cars.iter().find(|c| c.id == id) else {
            return "gone".to_owned();
        };
        let lane = &self.net.lanes[car.lane as usize];
        let holders: Vec<_> = car
            .route
            .front()
            .map(|t| &self.net.lanes[*t as usize].conflicts)
            .into_iter()
            .flatten()
            .flat_map(|c| {
                self.cars
                    .iter()
                    .filter(move |o| o.claims.iter().any(|x| x.turn == *c))
            })
            .map(|o| {
                (
                    o.id,
                    o.lane,
                    o.s.round(),
                    o.speed.round(),
                    o.waiting.round(),
                )
            })
            .collect();
        let stops: Vec<_> = lane
            .stops
            .iter()
            .map(|(at, second)| (at.round(), signal(self.clock, *second)))
            .collect();
        format!(
            "{:?} {} lane {} at {:.1} of {:.1} m, turn {}, {:.1} m/s pushing {:.2}, waiting {:.0} slowed {:.0}, stops {stops:?}, route {:?}, claims {:?}, held by {holders:?}",
            lane.class,
            KINDS[car.kind].name,
            car.lane,
            car.s,
            lane.line.length(),
            lane.turn,
            car.speed,
            car.push,
            car.waiting,
            car.slowed,
            car.route,
            car.claims,
        )
    }

    /// What the rules say about a car that is not traffic, whose nose went from
    /// `was` to `now` heading along `heading`, (x, z).
    pub fn judge(&self, was: Point, now: Point, heading: [f32; 2]) -> Verdict {
        judge(&self.net, self.clock, was, now, heading)
    }

    /// Takes a car off the streets: somebody else drives it from here on.
    pub fn take_out(&mut self, id: u32) {
        self.cars.retain(|c| c.id != id);
    }

    /// Police cars in a hurry, for the drivers to make room and to keep off.
    pub fn make_way_for(&mut self, sirens: impl Iterator<Item = Body>) {
        self.sirens.clear();
        self.sirens.extend(sirens);
    }

    /// Hands a car over to physics.
    pub fn loosen(&mut self, id: u32) {
        if let Some(car) = self.cars.iter_mut().find(|c| c.id == id) {
            car.doing = Doing::Loose;
            car.idle_s = 0.0;
            car.claims.clear();
            car.route.clear();
        }
    }

    /// Where physics left a loose car.
    pub fn place(&mut self, id: u32, pose: Pose, speed: f32) {
        if let Some(car) = self
            .cars
            .iter_mut()
            .find(|c| c.id == id && c.doing == Doing::Loose)
        {
            let moved = [pose.front[0] - car.front[0], pose.front[2] - car.front[2]];
            car.driven = (car.driven + dot(moved, pose.heading())) % 1e3;
            (car.front, car.rear, car.speed) = (pose.front, pose.rear, speed);
            if speed > STANDING_MPS {
                car.idle_s = 0.0;
            }
        }
    }

    /// Lets the driver of a loose car go on, when a lane runs their way right
    /// there and nobody is in it. Then tells how high above the lane the front
    /// axle stood, m.
    pub fn rejoin(&mut self, id: u32) -> Option<f32> {
        let loose = |c: &Car| c.id == id && c.doing == Doing::Loose;
        let i = self.cars.iter().position(loose)?;
        let car = &self.cars[i];
        let facing = car.pose().heading();
        let mut best: Option<(u32, f32, f32)> = None;
        for (index, lane) in self.net.lanes.iter().enumerate() {
            let Some(near) = lane.line.nearest(car.front, 0.0) else {
                continue;
            };
            let along = dot(lane.line.heading(near.along), facing);
            let level = (lane.line.at(near.along)[1] - car.front[1]).abs() < 1.5;
            let closer = best.is_none_or(|(_, _, d)| near.distance < d);
            if level && along > REJOIN_ALONG && near.distance < REJOIN_M && closer {
                best = Some((index as u32, near.along, near.distance));
            }
        }
        let (lane, s, _) = best?;
        let (nose, tail) = (car.kind().nose_m, car.kind().tail_m);
        let taken = self.cars.iter().any(|c| {
            let gap = c.s - s;
            c.doing == Doing::Driving
                && c.lane == lane
                && gap < nose + c.kind().tail_m + 0.3
                && gap > -(tail + c.kind().nose_m + 0.3 + c.speed * 1.5)
        });
        if taken {
            return None;
        }
        let here = &self.net.lanes[lane as usize];
        let at = here.line.at(s);
        let side = right(here.line.heading(s));
        let turn = here.turn;
        let car = &mut self.cars[i];
        car.aside = dot([car.front[0] - at[0], car.front[2] - at[2]], side);
        (car.lane, car.s, car.speed, car.push) = (lane, s, 0.0, 0.0);
        if turn {
            car.claims.push(Claim {
                turn: lane,
                past: None,
            });
        }
        (car.waiting, car.slowed, car.held_up, car.idle_s) = (0.0, 0.0, 0.0, 0.0);
        car.doing = Doing::Driving;
        Some(car.front[1] - at[1])
    }

    /// Changes how many cars there may be. Those already driving stay until
    /// they leave or `clear` is called.
    pub fn set_most(&mut self, most: usize) {
        self.settings.most = most;
    }

    /// Everyone leaves; the next update fills the streets again.
    pub fn clear(&mut self) {
        self.cars.clear();
        self.filled = false;
        self.around_at = None;
    }

    /// Who is crossing on foot, for the drivers to stop.
    pub fn watch_out_for(&mut self, afoot: impl Iterator<Item = Point>) {
        self.afoot.clear();
        self.afoot.extend(afoot);
    }

    pub fn update(&mut self, dt: f32, player: &Body) {
        let dt = dt.clamp(0.0, 0.1);
        self.clock += f64::from(dt);
        self.look_around(player);
        self.renew(player);
        self.since_thought += dt;
        if self.since_thought >= THINK_S {
            let passed = self.since_thought;
            self.since_thought = 0.0;
            self.think(passed, player);
        }
        for car in &mut self.cars {
            drive(&self.net, car, dt);
        }
    }

    // --- who is on the streets ---

    fn look_around(&mut self, player: &Body) {
        if self
            .around_at
            .is_some_and(|at| distance(at, player.at) < 50.0)
        {
            return;
        }
        self.around_at = Some(player.at);
        self.around.clear();
        let mut total = 0.0;
        for (i, lane) in self.net.lanes.iter().enumerate() {
            if lane.turn || lane.line.length() < STUB_M || lane.next.is_empty() {
                continue;
            }
            let near = lane.line.nearest(player.at, 0.0);
            if near.is_none_or(|n| n.distance > self.settings.reach_m) {
                continue;
            }
            total += lane.line.length() * flow(lane.class);
            self.around.push((i as u32, total));
        }
    }

    fn renew(&mut self, player: &Body) {
        let reach = self.settings.reach_m;
        self.cars.retain(|car| {
            let away = distance(car.front, player.at);
            let left = car.idle_s
                > if car.doing == Doing::Loose {
                    12.0
                } else {
                    50.0
                }
                && away > 90.0;
            !car.gone && !left && away < reach + 60.0
        });
        let total = self.around.last().map_or(0.0, |(_, sum)| *sum);
        let wanted = ((total / self.settings.spacing_m.max(5.0)) as usize).min(self.settings.most);
        let tries = if self.filled { 3 } else { wanted * 12 };
        for _ in 0..tries {
            if self.cars.len() >= wanted {
                break;
            }
            self.arrive(player, total);
        }
        self.filled = true;
    }

    /// Tries to bring in one car where the player will not see it appear.
    fn arrive(&mut self, player: &Body, total: f32) {
        let pick = self.chance.share() * total;
        let found = self.around.partition_point(|(_, sum)| *sum < pick);
        let Some((index, _)) = self.around.get(found).copied() else {
            return;
        };
        let kind = self.pick_kind(index);
        let lane = &self.net.lanes[index as usize];
        let (low, high) = (KINDS[kind].tail_m, lane.line.length() - KINDS[kind].nose_m);
        if low > high {
            return;
        }
        let s = self.chance.between(low, high);
        let at = lane.line.at(s);
        let away = distance(at, player.at);
        let ahead = dot(direction(player.at, at), player.heading);
        let hidden = if ahead > 0.6 { 300.0 } else { 130.0 };
        if away < if self.filled { hidden } else { 22.0 } || away > self.settings.reach_m {
            return;
        }
        let crowded = self.cars.iter().any(|c| {
            c.lane == index && (c.s - s).abs() < 9.0 + KINDS[kind].tail_m.max(c.kind().tail_m)
        });
        if crowded {
            return;
        }
        let heading = lane.line.heading(s);
        let axles = KINDS[kind].axles_m;
        // Able to stop at the junction, whose way it has not asked for yet.
        let speed = (lane.speed * 0.7).min((2.0 * (lane.line.length() - s)).sqrt());
        self.next_id = self.next_id.wrapping_add(1);
        self.cars.push(Car {
            id: self.next_id,
            kind,
            style: self.chance.next() as u32,
            lane: index,
            s,
            aside: 0.0,
            speed,
            driven: 0.0,
            steer: 0.0,
            push: 0.0,
            eager: self.chance.between(0.86, 1.14) * KINDS[kind].pace,
            route: VecDeque::new(),
            claims: Vec::new(),
            front: at,
            rear: [
                at[0] - heading[0] * axles,
                lane.line.at((s - axles).max(0.0))[1],
                at[2] - heading[1] * axles,
            ],
            waiting: 0.0,
            slowed: 0.0,
            held_up: 0.0,
            gives_way: false,
            doing: Doing::Driving,
            idle_s: 0.0,
            gone: false,
        });
    }

    fn pick_kind(&mut self, lane: u32) -> usize {
        let lane = &self.net.lanes[lane as usize];
        let buses = lane.class <= StreetClass::Secondary && lane.beside[0].is_none();
        let weigh = |k: &Kind| if k.bus && !buses { 0.0 } else { k.share };
        let mut pick = self.chance.share() * KINDS.iter().map(weigh).sum::<f32>();
        for (i, kind) in KINDS.iter().enumerate() {
            pick -= weigh(kind);
            if pick < 0.0 {
                return i;
            }
        }
        0
    }

    // --- what each of them does ---

    fn think(&mut self, passed: f32, player: &Body) {
        for i in 0..self.cars.len() {
            let car = &mut self.cars[i];
            car.idle_s += passed;
            if car.doing == Doing::Driving {
                if car.speed > 0.5 {
                    car.idle_s = 0.0;
                }
                self.extend_route(i);
            }
        }
        let mut lanes: HashMap<u32, Vec<(f32, usize)>> = HashMap::new();
        for (i, car) in self.cars.iter().enumerate() {
            if car.doing == Doing::Driving {
                lanes.entry(car.lane).or_default().push((car.s, i));
            }
        }
        for queue in lanes.values_mut() {
            queue.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        // Whoever has waited longest chooses first.
        let mut order: Vec<usize> = (0..self.cars.len())
            .filter(|i| self.cars[*i].doing == Doing::Driving)
            .collect();
        order.sort_by(|a, b| self.cars[*b].waiting.total_cmp(&self.cars[*a].waiting));
        for i in order {
            let plan = self.plan(i, &lanes, player);
            let wanted = self.net.lanes[self.cars[i].lane as usize].speed;
            let gives_way = self.hears_siren(&self.cars[i]);
            let car = &mut self.cars[i];
            car.gives_way = gives_way;
            car.push = plan.push.clamp(-HARDEST, PULL);
            let still = car.speed < 1.0;
            car.waiting = if still && plan.because == Because::Line {
                car.waiting + passed
            } else {
                0.0
            };
            let slow = matches!(plan.because, Because::Car | Because::Player)
                && plan.ahead < wanted * 0.5
                && car.speed < wanted * 0.7;
            car.slowed = if slow { car.slowed + passed } else { 0.0 };
            car.held_up = if still && plan.because == Because::Player {
                car.held_up + passed
            } else {
                0.0
            };
            if car.slowed > 1.2 {
                self.pull_out(i, &lanes, player);
            }
        }
    }

    /// Whether a siren comes up from behind.
    fn hears_siren(&self, car: &Car) -> bool {
        self.sirens.iter().any(|siren| {
            let gap = [car.front[0] - siren.at[0], car.front[2] - siren.at[2]];
            let ahead = dot(gap, siren.heading);
            (-4.0..SIREN_M).contains(&ahead)
                && gap[0].hypot(gap[1]) < SIREN_M
                && dot(car.pose().heading(), siren.heading) > 0.5
        })
    }

    fn extend_route(&mut self, i: usize) {
        let car = &self.cars[i];
        let mut last = car.route.back().copied().unwrap_or(car.lane);
        let mut ahead = self.net.lanes[car.lane as usize].line.length() - car.s;
        ahead += car
            .route
            .iter()
            .map(|l| self.net.lanes[*l as usize].line.length())
            .sum::<f32>();
        let mut more = Vec::new();
        while ahead < SIGHT_M + 20.0 {
            let options = &self.net.lanes[last as usize].next;
            let weigh = |l: &u32| {
                let turn = &self.net.lanes[*l as usize];
                if !turn.turn {
                    return 1.0;
                }
                let exit = turn.next.first().map(|e| &self.net.lanes[*e as usize]);
                let leads_on = exit.is_some_and(|e| !e.next.is_empty());
                let ahead = if turn.straight > 0.8 { 4.0 } else { 0.6 };
                let narrow = car.kind().bus && turn.class > StreetClass::Secondary;
                let ahead = if narrow { ahead * 0.02 } else { ahead };
                ahead * (0.1 + flow(turn.class)) * if leads_on { 1.0 } else { 0.05 }
            };
            let total: f32 = options.iter().map(weigh).sum();
            let mut pick = self.chance.share() * total;
            let mut chosen = options.last().copied();
            for option in options {
                pick -= weigh(option);
                if pick <= 0.0 {
                    chosen = Some(*option);
                    break;
                }
            }
            let Some(chosen) = chosen else {
                break;
            };
            more.push(chosen);
            ahead += self.net.lanes[chosen as usize].line.length();
            last = chosen;
        }
        self.cars[i].route.extend(more);
    }

    fn plan(&mut self, i: usize, lanes: &HashMap<u32, Vec<(f32, usize)>>, player: &Body) -> Plan {
        let car = self.cars[i].clone();
        let nose = car.kind().nose_m;
        let passing = PASSING_M + car.kind().half_width_m;
        let path: Vec<u32> = std::iter::once(car.lane)
            .chain(car.route.iter().copied())
            .collect();
        let lane = &self.net.lanes[car.lane as usize];
        let pace = car.eager * if car.gives_way { GIVING_WAY } else { 1.0 };
        let mut wanted = lane.speed * pace;
        let mut best = Plan {
            push: f32::INFINITY,
            because: Because::Nothing,
            ahead: 0.0,
        };
        // Metres from the front axle to the start of each lane of the path.
        let mut start = -car.s;
        let mut hurdles: Vec<(f32, f32, Because)> = Vec::new();
        let mut leader = false;
        let strangers: Vec<(Body, Because)> = std::iter::once((*player, Because::Player))
            .chain(self.sirens.iter().map(|s| (*s, Because::Car)))
            .filter(|(body, _)| distance(body.at, car.front) < SIGHT_M)
            .collect();
        for (k, index) in path.iter().enumerate() {
            let lane = &self.net.lanes[*index as usize];
            if start > SIGHT_M {
                break;
            }
            if start > 0.0 {
                // Slow down in time for what comes.
                let limit = lane.speed * pace;
                wanted = wanted.min((limit * limit + 2.0 * 1.5 * start).sqrt());
            }
            let from = if k == 0 { car.s } else { 0.0 };
            if !leader {
                let queue = lanes.get(index).map_or(&[][..], Vec::as_slice);
                let next = queue
                    .iter()
                    .find(|(s, j)| *j != i && (*s > from || (*s == from && *j < i)));
                if let Some((s, j)) = next {
                    let room = start + s - self.cars[*j].kind().tail_m - nose;
                    hurdles.push((room, self.cars[*j].speed, Because::Car));
                    leader = true;
                }
                // Someone still leaving by another way with the tail in this one.
                if !lane.turn {
                    for other in lane.next.iter().filter(|t| path.get(k + 1) != Some(t)) {
                        for (s, j) in lanes.get(other).map_or(&[][..], Vec::as_slice) {
                            let tail = self.cars[*j].kind().tail_m;
                            if *s < tail + 1.0 {
                                let room = start + lane.line.length() + s - tail - nose;
                                hurdles.push((room, self.cars[*j].speed, Because::Car));
                            }
                        }
                    }
                }
            }
            for (body, who) in &strangers {
                let bumpers = [1.3, -1.3].map(|d| {
                    [
                        body.at[0] + body.heading[0] * d,
                        body.at[1],
                        body.at[2] + body.heading[1] * d,
                    ]
                });
                for p in bumpers {
                    let Some(near) = lane.line.nearest(p, from) else {
                        continue;
                    };
                    let level = (lane.line.at(near.along)[1] - p[1]).abs() < 3.0;
                    let room = start + near.along - nose - 0.7;
                    // Beside or behind the nose is not ahead.
                    if level && near.distance < passing && room > -0.6 {
                        let along = dot(lane.line.heading(near.along), body.heading);
                        hurdles.push((room, (body.speed * along).max(0.0), *who));
                    }
                }
            }
            for p in &self.afoot {
                if distance(*p, car.front) > 32.0 {
                    continue;
                }
                let Some(near) = lane.line.nearest(*p, from) else {
                    continue;
                };
                let room = start + near.along - nose - 0.4;
                let level = (lane.line.at(near.along)[1] - p[1]).abs() < 2.0;
                if level && near.distance < car.kind().half_width_m + 1.1 && room > -0.2 {
                    hurdles.push((room, 0.0, Because::Person));
                }
            }
            for other in self.cars.iter().filter(|c| c.doing == Doing::Loose) {
                if distance(other.front, car.front) > 40.0 {
                    continue;
                }
                let long = other.kind().tail_m - other.kind().nose_m > 4.0;
                let middle = [0, 1, 2].map(|k| (other.front[k] + other.rear[k]) * 0.5);
                let spots = [other.front, other.rear, middle];
                for p in spots.into_iter().take(if long { 3 } else { 2 }) {
                    let near = lane.line.nearest(p, from);
                    if let Some(near) = near.filter(|n| n.distance < passing) {
                        let room = start + near.along - nose - 0.7;
                        if room > -0.6 {
                            hurdles.push((room, 0.0, Because::Car));
                        }
                    }
                }
            }
            if !lane.turn {
                if lane.line.length() >= STUB_M {
                    for (at, second) in &lane.stops {
                        let room = start + at - nose;
                        let holds = match signal(self.clock, *second) {
                            Signal::Go => false,
                            // Stop if it can be done without drama.
                            Signal::Hurry => car.speed * car.speed / (2.0 * 3.0) < room,
                            Signal::Stop => true,
                        };
                        // Whoever is past the line clears the junction.
                        if holds && room > -0.8 {
                            hurdles.push((room, 0.0, Because::Line));
                        }
                    }
                }
                let room = start + lane.line.length() - nose;
                let turn = path.get(k + 1).copied();
                let stopping = car.speed * car.speed / (2.0 * BRAKE) + 7.0;
                if let Some(turn) = turn
                    && room < stopping.max(9.0)
                {
                    let held = hurdles
                        .iter()
                        .any(|(r, _, why)| *why == Because::Line && *r <= room + 1.0);
                    if held || !self.claim(i, turn, &path[k + 1..], room, lanes) {
                        hurdles.push((room, 0.0, Because::Line));
                        break;
                    }
                } else if turn.is_none() && lane.class > StreetClass::Secondary {
                    // A street without a way out. Avenues that end do so in a
                    // tunnel or at the edge of the map, and there cars leave.
                    hurdles.push((room, 0.0, Because::Line));
                }
            }
            start += self.net.lanes[*index as usize].line.length();
        }
        best.push = follow(car.speed, wanted, f32::INFINITY, 0.0, GAP_M);
        for (room, ahead, because) in hurdles {
            let gap = match because {
                Because::Line => 0.7,
                Because::Player => WIDE_GAP_M,
                Because::Person => 1.6,
                _ if ahead < 0.2 => GAP_M + 0.4,
                _ => GAP_M,
            };
            let push = follow(car.speed, wanted, room, ahead, gap);
            if push < best.push {
                best = Plan {
                    push,
                    because,
                    ahead,
                };
            }
        }
        best
    }

    /// Asks for the right to take `turn`, along with whatever follows it until
    /// there is room to stop again.
    fn claim(
        &mut self,
        i: usize,
        turn: u32,
        path: &[u32],
        room: f32,
        lanes: &HashMap<u32, Vec<(f32, usize)>>,
    ) -> bool {
        if self.cars[i].claims.iter().any(|c| c.turn == turn) {
            return true;
        }
        let mut turns = Vec::new();
        let mut exit = None;
        for pair in path.chunks(2) {
            turns.push(pair[0]);
            exit = pair.get(1).copied();
            if exit.is_none_or(|e| self.net.lanes[e as usize].line.length() >= STUB_M) {
                break;
            }
        }
        // Do not enter what cannot be left.
        if let Some(exit) = exit {
            let own = self.cars[i].kind();
            let last = lanes.get(&exit).and_then(|q| q.first());
            if last.is_some_and(|(s, j)| {
                *s < self.cars[*j].kind().tail_m + own.nose_m + own.tail_m + 1.5
                    && self.cars[*j].speed < 2.5
            }) {
                return false;
            }
        }
        let mine = &self.cars[i];
        for turn in &turns {
            let lane = &self.net.lanes[*turn as usize];
            for (j, other) in self.cars.iter().enumerate() {
                if j == i || other.doing == Doing::Loose {
                    continue;
                }
                if other
                    .claims
                    .iter()
                    .any(|c| lane.conflicts.contains(&c.turn))
                {
                    return false;
                }
                // Give way to the busier street and to who goes ahead.
                let Some(theirs) = other.route.front().filter(|t| lane.conflicts.contains(t))
                else {
                    continue;
                };
                let theirs = &self.net.lanes[*theirs as usize];
                let from = &self.net.lanes[other.lane as usize];
                let own = &self.net.lanes[mine.lane as usize];
                let first = from.class < own.class
                    || (from.class == own.class && theirs.straight > lane.straight + 0.3);
                let left = from.line.length() - other.s;
                let held = from.stops.iter().any(|(at, second)| {
                    *at > other.s - 1.0 && signal(self.clock, *second) == Signal::Stop
                });
                if first
                    && !held
                    && other.speed > 1.0
                    && left / other.speed < 2.8
                    && mine.waiting < 7.0
                {
                    return false;
                }
            }
        }
        // Too far to need it yet: nobody waits for a car that is not there.
        if room > 30.0 {
            return true;
        }
        self.cars[i]
            .claims
            .extend(turns.into_iter().map(|turn| Claim { turn, past: None }));
        true
    }

    /// Moves to a freer lane beside.
    fn pull_out(&mut self, i: usize, lanes: &HashMap<u32, Vec<(f32, usize)>>, player: &Body) {
        let car = &self.cars[i];
        let lane = &self.net.lanes[car.lane as usize];
        if lane.turn
            || car.aside.abs() > 0.3
            || lane.line.length() - car.s < 20.0
            || car.s < car.kind().tail_m
            || car.kind().bus
        {
            return;
        }
        for beside in [lane.beside[1], lane.beside[0]].into_iter().flatten() {
            let line = &self.net.lanes[beside as usize].line;
            let Some(near) = line.nearest(car.front, 0.0) else {
                continue;
            };
            let clear = |s: f32, speed: f32, tail: f32| {
                let gap = s - near.along;
                gap > 13.0 + tail
                    || gap < -(3.5 + car.kind().tail_m + (speed - car.speed).max(0.0) * 2.5)
            };
            let queue = lanes.get(&beside).map_or(&[][..], Vec::as_slice);
            let free = queue
                .iter()
                .all(|(s, j)| clear(*s, self.cars[*j].speed, self.cars[*j].kind().tail_m));
            let taken = std::iter::once(player).chain(&self.sirens).any(|body| {
                line.nearest(body.at, 0.0).is_some_and(|n| {
                    n.distance < PASSING_M + 0.8 && !clear(n.along, body.speed, 3.0)
                })
            });
            if !free || taken {
                continue;
            }
            let at = line.at(near.along);
            let side = right(line.heading(near.along));
            let aside = dot([car.front[0] - at[0], car.front[2] - at[2]], side);
            let car = &mut self.cars[i];
            car.lane = beside;
            car.s = near.along;
            car.aside = aside;
            car.route.clear();
            car.claims.retain(|c| c.past.is_some());
            car.slowed = 0.0;
            return;
        }
    }

    fn blink(&self, car: &Car) -> i8 {
        if car.aside.abs() > 0.4 {
            return if car.aside > 0.0 { -1 } else { 1 };
        }
        let lane = &self.net.lanes[car.lane as usize];
        let turn = if lane.turn {
            Some(lane)
        } else if lane.line.length() - car.s < 32.0 {
            car.route.front().map(|t| &self.net.lanes[*t as usize])
        } else {
            None
        };
        let Some(line) = turn.filter(|t| t.straight < 0.8).map(|t| &t.line) else {
            return 0;
        };
        let (into, away) = (line.heading(0.0), line.heading(line.length()));
        if into[0] * away[1] - into[1] * away[0] > 0.0 {
            1
        } else {
            -1
        }
    }
}

fn drive(net: &LaneNet, car: &mut Car, dt: f32) {
    if car.doing != Doing::Driving {
        return;
    }
    car.speed = (car.speed + car.push * dt).max(0.0);
    let step = car.speed * dt;
    car.s += step;
    // Kept small: only the angle matters, and f32 loses it over a long drive.
    car.driven = (car.driven + step) % 1e3;
    for claim in &mut car.claims {
        if let Some(past) = &mut claim.past {
            *past += step;
        }
    }
    let tail = car.kind().tail_m;
    car.claims.retain(|c| c.past.is_none_or(|p| p < tail + 0.5));
    loop {
        let length = net.lanes[car.lane as usize].line.length();
        if car.s <= length {
            break;
        }
        let Some(next) = car.route.pop_front() else {
            car.gone = true;
            return;
        };
        for claim in car.claims.iter_mut().filter(|c| c.turn == car.lane) {
            claim.past = Some(car.s - length);
        }
        car.s -= length;
        car.lane = next;
    }
    let keep_to = if car.gives_way { GIVING_WAY_M } else { 0.0 };
    car.aside += (keep_to - car.aside).clamp(-step * 0.5, step * 0.5);
    let line = &net.lanes[car.lane as usize].line;
    let at = line.at(car.s);
    let side = right(line.heading(car.s));
    car.front = [
        at[0] + side[0] * car.aside,
        at[1],
        at[2] + side[1] * car.aside,
    ];
    let way = line.heading(car.s);
    let body = direction(car.rear, car.front);
    let turn = (way[0] * body[1] - way[1] * body[0]).clamp(-0.6, 0.6);
    car.steer += (turn - car.steer) * (step * 1.5).min(1.0);
    // The rear axle is dragged behind the front one, as on a real car.
    let pull = [0, 1, 2].map(|k| car.rear[k] - car.front[k]);
    let size = (pull[0] * pull[0] + pull[1] * pull[1] + pull[2] * pull[2])
        .sqrt()
        .max(1e-4);
    car.rear = [0, 1, 2].map(|k| car.front[k] + pull[k] * car.kind().axles_m / size);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::tests::{cross, street};

    const FAR: Body = Body {
        at: [0.0, 0.0, 60.0],
        heading: [0.0, 1.0],
        speed: 0.0,
    };

    fn settings(most: usize) -> Settings {
        Settings {
            most,
            reach_m: 260.0,
            spacing_m: 12.0,
            seed: 7,
        }
    }

    /// Off the road, so nobody has to stop for it.
    fn bystander() -> Body {
        Body {
            at: [40.0, 0.0, 40.0],
            ..FAR
        }
    }

    fn run(traffic: &mut Traffic, seconds: f32, player: &Body, mut each: impl FnMut(&Traffic)) {
        for _ in 0..(seconds * 60.0) as usize {
            traffic.update(1.0 / 60.0, player);
            each(traffic);
        }
    }

    fn overlap(a: &CarView, b: &CarView) -> bool {
        // Three discs along each car.
        let discs = |c: &CarView| {
            let p = c.pose;
            [p.front, p.middle(), p.rear]
        };
        discs(a)
            .iter()
            .any(|p| discs(b).iter().any(|q| distance(*p, *q) < 1.45))
    }

    #[test]
    fn cars_fill_a_crossing_and_never_run_into_each_other() {
        let mut traffic = Traffic::new(&cross(), &[], settings(24));
        let mut driven = 0.0;
        run(&mut traffic, 120.0, &bystander(), |t| {
            let cars: Vec<CarView> = t.cars().collect();
            for (i, a) in cars.iter().enumerate() {
                for b in &cars[i + 1..] {
                    assert!(!overlap(a, b), "at {:.1} s: {a:?} {b:?}", t.clock());
                }
            }
            driven += cars.iter().map(|c| c.speed).sum::<f32>() / 60.0;
        });
        // Not a jam: on average each moves at more than a walking pace.
        assert!(driven / 120.0 / 24.0 > 2.0, "{driven}");
    }

    #[test]
    fn red_holds_the_queue_and_green_lets_it_go() {
        let light = Light {
            at: [-9.0, 0.0, 4.0],
            facing: [-1.0, 0.0],
            second: false,
        };
        let mut traffic = Traffic::new(&cross(), &[light], settings(24));
        let mut crossed = [0, 0];
        let mut before: HashMap<u32, f32> = HashMap::new();
        run(&mut traffic, 88.0, &bystander(), |t| {
            for car in t.cars() {
                let nose = car.pose.front;
                let east = car.pose.heading()[0] > 0.9 && nose[2] > 0.0;
                if let Some(x) = before.insert(car.id, nose[0])
                    && east
                    && x < -9.0
                    && nose[0] >= -9.0
                {
                    crossed[usize::from(signal(t.clock(), false) == Signal::Stop)] += 1;
                }
            }
        });
        assert!(crossed[0] > 0, "nobody went on green");
        assert_eq!(crossed[1], 0, "someone ran the red light");
    }

    #[test]
    fn traffic_stops_behind_the_player_and_complains() {
        let graph = StreetGraph {
            streets: vec![
                street(
                    StreetClass::Secondary,
                    7.0,
                    false,
                    [0, 1],
                    [[-250.0, 0.0], [0.0, 0.0]],
                ),
                street(
                    StreetClass::Secondary,
                    7.0,
                    false,
                    [1, 2],
                    [[0.0, 0.0], [250.0, 0.0]],
                ),
            ],
        };
        let mut traffic = Traffic::new(&graph, &[], settings(30));
        // Standing in the lane that heads east.
        let player = Body {
            at: [0.0, 0.0, 1.75],
            heading: [1.0, 0.0],
            speed: 0.0,
        };
        let mut held: f32 = 0.0;
        run(&mut traffic, 60.0, &player, |t| {
            for car in t.cars() {
                let p = car.pose.front;
                if p[2] > 0.0 && p[0] < 0.0 {
                    assert!(p[0] < -2.0 - KINDS[car.kind].nose_m, "{car:?}");
                }
                held = held.max(car.held_up_s);
            }
        });
        assert!(held > 5.0, "{held}");
    }

    #[test]
    fn on_an_avenue_they_go_around_the_player() {
        let avenue = |nodes, ends| street(StreetClass::Primary, 13.0, true, nodes, ends);
        let graph = StreetGraph {
            streets: vec![
                avenue([0, 1], [[-250.0, 0.0], [0.0, 0.0]]),
                avenue([1, 2], [[0.0, 0.0], [250.0, 0.0]]),
            ],
        };
        let mut traffic = Traffic::new(&graph, &[], settings(12));
        let lane = traffic.net().lanes[1].line.at(125.0);
        let player = Body {
            at: lane,
            heading: [1.0, 0.0],
            speed: 0.0,
        };
        let mut around = 0;
        let mut lanes: HashMap<u32, f32> = HashMap::new();
        run(&mut traffic, 90.0, &player, |t| {
            for car in t.cars() {
                assert!(distance(car.pose.middle(), player.at) > 1.7, "{car:?}");
                let first = *lanes.entry(car.id).or_insert(car.pose.front[2]);
                if (first - lane[2]).abs() < 0.3 && (car.pose.front[2] - first).abs() > 2.5 {
                    around += 1;
                    lanes.insert(car.id, 99.0);
                }
            }
        });
        assert!(around > 0);
    }

    #[test]
    fn a_siren_makes_room_for_itself() {
        let avenue = |nodes, ends| street(StreetClass::Primary, 13.0, true, nodes, ends);
        let graph = StreetGraph {
            streets: vec![
                avenue([0, 1], [[-250.0, 0.0], [0.0, 0.0]]),
                avenue([1, 2], [[0.0, 0.0], [250.0, 0.0]]),
            ],
        };
        let mut traffic = Traffic::new(&graph, &[], settings(14));
        let away = Body {
            at: [0.0, 0.0, 60.0],
            ..bystander()
        };
        run(&mut traffic, 3.0, &away, |_| {});
        let Some(car) = traffic.cars().find(|c| c.pose.front[0].abs() < 120.0) else {
            panic!("an empty avenue");
        };
        let lane = car.pose.front[2];
        // The avenue heads east, so the kerb on the right is towards +Z.
        let mut furthest = lane;
        for _ in 0..60 * 5 {
            let Some(now) = traffic.cars().find(|c| c.id == car.id) else {
                break;
            };
            let siren = Body {
                at: [now.pose.front[0] - 25.0, 0.0, lane],
                heading: [1.0, 0.0],
                speed: 20.0,
            };
            traffic.make_way_for(std::iter::once(siren));
            traffic.update(1.0 / 60.0, &away);
            furthest = furthest.max(now.pose.front[2]);
        }
        assert!(furthest - lane > 0.4, "{lane} {furthest}");
        traffic.make_way_for(std::iter::empty());
        run(&mut traffic, 4.0, &away, |_| {});
        let back = traffic.cars().find(|c| c.id == car.id);
        assert!(back.is_none_or(|c| (c.pose.front[2] - lane).abs() < 0.1));
        traffic.take_out(car.id);
        assert!(traffic.cars().all(|c| c.id != car.id));
    }

    #[test]
    fn a_loose_car_is_left_to_physics_and_blocks_the_lane() {
        let mut traffic = Traffic::new(&cross(), &[], settings(10));
        traffic.update(0.02, &bystander());
        let Some(first) = traffic.cars().next() else {
            panic!("no cars");
        };
        traffic.loosen(first.id);
        traffic.place(first.id, first.pose, 0.0);
        run(&mut traffic, 20.0, &bystander(), |t| {
            for car in t.cars().filter(|c| c.id != first.id) {
                assert!(!overlap(&car, &first), "{car:?} {first:?}");
            }
        });
        let kept = traffic.cars().find(|c| c.id == first.id);
        assert!(kept.is_some_and(|c| c.doing == Doing::Loose && c.pose == first.pose));
    }

    #[test]
    fn a_driver_knocked_aside_goes_back_to_the_lane() {
        let mut traffic = Traffic::new(&cross(), &[], settings(1));
        traffic.update(0.02, &bystander());
        let Some(first) = traffic.cars().next() else {
            panic!("no cars");
        };
        let aside = right(first.pose.heading()).map(|v| v * 1.6);
        let shoved = Pose {
            front: [
                first.pose.front[0] + aside[0],
                first.pose.front[1],
                first.pose.front[2] + aside[1],
            ],
            ..first.pose
        };
        traffic.loosen(first.id);
        traffic.place(first.id, shoved, 0.0);
        assert!(traffic.rejoin(first.id).is_some());
        let mut before = traffic.cars().next().map(|c| c.pose.front);
        let mut driven = 0.0;
        run(&mut traffic, 6.0, &bystander(), |t| {
            let Some(car) = t.cars().find(|c| c.id == first.id) else {
                return;
            };
            let step = before.map_or(0.0, |b| distance(b, car.pose.front));
            assert!(step < 0.4, "jumped {step:.2} m");
            driven += step;
            before = Some(car.pose.front);
        });
        assert!(driven > 5.0, "{driven:.1} m");
        assert!(traffic.rejoin(first.id).is_none(), "it is driving already");
    }

    #[test]
    fn a_wreck_far_from_any_lane_stays_a_wreck() {
        let mut traffic = Traffic::new(&cross(), &[], settings(1));
        traffic.update(0.02, &bystander());
        let Some(first) = traffic.cars().next() else {
            panic!("no cars");
        };
        traffic.loosen(first.id);
        let away = |p: Point| [p[0] + 30.0, p[1], p[2] + 30.0];
        let pose = Pose {
            front: away(first.pose.front),
            rear: away(first.pose.rear),
        };
        traffic.place(first.id, pose, 0.0);
        assert!(traffic.rejoin(first.id).is_none());
        run(&mut traffic, 3.0, &bystander(), |_| {});
        let still = traffic.cars().find(|c| c.id == first.id);
        assert!(still.is_some_and(|c| c.still_s > 2.5 && c.doing == Doing::Loose));
    }

    #[test]
    fn nobody_appears_in_front_of_the_player() {
        let mut traffic = Traffic::new(&cross(), &[], settings(16));
        let player = Body {
            at: [0.0, 0.0, 60.0],
            heading: [0.0, -1.0],
            speed: 0.0,
        };
        traffic.update(0.02, &player);
        let mut known: Vec<u32> = traffic.cars().map(|c| c.id).collect();
        run(&mut traffic, 60.0, &player, |t| {
            for car in t
                .cars()
                .filter(|c| !known.contains(&c.id))
                .collect::<Vec<_>>()
            {
                known.push(car.id);
                assert!(distance(car.pose.front, player.at) > 125.0, "{car:?}");
            }
        });
    }
}
