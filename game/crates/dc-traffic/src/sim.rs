//! The drivers. Each keeps a distance to whatever is ahead with the
//! Intelligent Driver Model (Treiber, Hennecke and Helbing, 2000), obeys the
//! lights and takes a junction only when nobody else is using its way.

use std::cmp::Ordering;
use std::collections::{HashMap, VecDeque};

use dc_world::signals::small_hours;
use dc_world::{Signal, StreetClass, StreetGraph};

use crate::chance::Chance;
use crate::errands::{Errand, Places, Why};
use crate::geometry::{Point, Pose, direction, distance, dot, right};
use crate::kinds::{KINDS, Kind, PATROL};
use crate::lanes::{Lane, LaneNet, Light};
use crate::parking::Spots;
use crate::racer::RacerView;
use crate::rules::{Verdict, judge};
use crate::temper::{BRAKE, Manner, Temper, bustle, swell};

mod crew;

pub use crew::Course;
use crew::{CREEP_MPS, Crew, Wheelman};

const HARDEST: f32 = 8.0;
/// Behind something that will not move, room is left to pull out, m.
const WIDE_GAP_M: f32 = 3.6;
/// How far ahead a driver looks, m.
const SIGHT_M: f32 = 75.0;
/// Half the player's width and some air, m.
const PASSING_M: f32 = 0.93;
/// Decisions per second; between them cars just keep their acceleration.
const THINK_S: f32 = 1.0 / 30.0;
/// When a bus lane is only theirs, h, how many of them are in it, as a share of
/// the traffic of another lane, and how glad a car is to leave it, m/s².
const BUS_HOURS: std::ops::Range<f32> = 6.0..22.0;
const BUS_FLOW: f32 = 0.16;
const BACK_ITCH: f32 = -1.0;
/// A stretch too short to wait in without blocking the junction behind, m.
const STUB_M: f32 = 8.0;
/// A driver knocked aside finds the lane again from this far, m, and turned
/// away from it by no more than this (cosine).
const REJOIN_M: f32 = 3.4;
const REJOIN_ALONG: f32 = 0.55;
/// Slower than this a loose car is standing, m/s.
const STANDING_MPS: f32 = 0.35;
/// A horn or a flash of the lights reaches the car this far ahead, m, and works
/// on its driver this long, s.
const URGED_M: f32 = 26.0;
const URGED_S: f32 = 3.0;
/// They put up with a lane this much worse, m/s².
const URGED_ITCH: f32 = -2.4;
/// A siren is minded from this far behind, m: drivers slow down to this part of
/// their pace and keep this much to the right, m.
const SIREN_M: f32 = 48.0;
const GIVING_WAY: f32 = 0.6;
/// And to this one with somebody quick behind and no room to be passed.
const PRESSED: f32 = 1.4;
/// To make room between two lanes cars keep this far from the middle of theirs,
/// m, and at least this far from its edge. On the move they do part of it, and
/// all of it in a queue or with somebody quick about to pass, for this long, s.
const OPEN_M: f32 = 0.55;
const EDGE_M: f32 = 0.12;
/// The furthest anybody keeps from the middle of a lane, with those that lean
/// over its line, m.
const LEAN_M: f32 = 1.1;
const OPEN_CRUISING: f32 = 0.35;
const OPEN_S: f32 = 2.5;
/// Who goes through a red light slows down to this to look, m/s, and needs the
/// others to be this far from the junction, s.
const PEEK_MPS: f32 = 8.5;
const DARING_S: f32 = 3.6;
/// Of a place kept free for somebody: how much of the street before its middle, m, and
/// how close to it a lane goes by.
const SAVED_M: f32 = 6.0;
const SAVED_ASIDE_M: f32 = 1.5;
/// Who has no light lets somebody through who stood this long for want of a gap, s. Who
/// has a green one, only somebody who already missed a whole turn of the lights.
const FED_UP_S: [f32; 2] = [12.0, 45.0];
/// Called to race, they stop with this, m/s².
const PULL_UP: f32 = 4.2;
/// Slower than this it is a queue, m/s.
const QUEUE_MPS: f32 = 7.0;
/// The mirrors show who comes this fast, m/s, faster than the driver by so much,
/// m/s, this long before they pass, s, up to here, m, and on this street, m.
const QUICK_MPS: f32 = 12.5;
const QUICKER_MPS: f32 = 3.0;
const MIRROR_S: f32 = 4.5;
const MIRROR_M: f32 = 130.0;
const STREET_M: f32 = 12.0;
/// Nobody pulls out in front of somebody that quick who would get there within
/// this, s, passing this close, m, if they can still stop with this, m/s².
const CUT_OFF_S: f32 = 3.2;
const CUT_OFF_M: f32 = 2.6;
const HOLD_BACK: f32 = 4.5;
/// Sideways most go no faster than this, m/s, nor at a wider angle (tangent).
const SIDEWAYS_MPS: f32 = 1.4;
const SIDEWAYS: f32 = 0.5;
/// The slant gets less by this much for each metre closer to the new place.
const EASES: f32 = 0.42;
/// On its way to another lane a car still takes up the old one until it is this
/// close to the middle of the new one, m.
const IN_BOTH_M: f32 = 0.9;
/// It takes this much road to get there and be straight again, m. Who stops on
/// the way closes the gap between the lanes.
const ACROSS_M: f32 = 17.0;
/// Nobody cuts in closer than this in front of another, m.
const LEAST_M: f32 = 2.6;
/// Closer than this to whoever stands ahead there is no getting out, m.
const PULL_OUT_M: f32 = 5.0;
/// Between two thoughts of changing lanes, s.
const LOOK_S: [f32; 2] = [0.5, 1.6];
/// At night the street of the bars crawls, at this part of its pace, and draws
/// this much of an avenue's traffic.
const CRAWL: f32 = 0.5;
const CRAWL_FLOW: f32 = 0.85;
/// Metres of lane by the kerb for each car that stops there to let somebody
/// out, on an avenue and along the bars.
const DROP_EVERY_M: [f32; 2] = [900.0, 220.0];
const DROP_S: [f32; 2] = [6.0, 17.0];
const BUS_S: [f32; 2] = [6.0, 13.0];
/// No patrol comes in nearer than this to another, m.
const PATROLS_APART_M: f32 = 240.0;
/// How often a parked car near the player leaves or another parks, s, and how
/// far from the player, m.
const COMINGS_S: [f32; 2] = [5.0, 14.0];
const COMINGS_M: [f32; 2] = [14.0, 130.0];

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
    /// To its right, m/s: what a car that slides does.
    pub slide: f32,
    /// Of the nose, to the right, rad/s.
    pub turn: f32,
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
    /// To the right of its place in the lane, m: far from 0 it changes lanes.
    pub aside_m: f32,
    /// Turn signal: 1 right, -1 left, 2 both, 0 off.
    pub blink: i8,
    pub manner: Manner,
    /// How long the player has been keeping it from going on, as it feels to
    /// whoever drives, s.
    pub held_up_s: f32,
    /// How long it has been standing, s.
    pub still_s: f32,
    pub doing: Doing,
    /// Somebody who races, and how their engine is doing.
    pub racer: Option<RacerView>,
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
    temper: Temper,
    /// Before it moves off, once it can, s.
    start_in: f32,
    /// Until the driver looks for a better lane again, s.
    look_in: f32,
    /// The lane it is coming from and how much further along it is there, m.
    leaving: Option<(u32, f32)>,
    errand: Option<Errand>,
    /// The bus stop it left last: lane and where.
    served: Option<(u32, f32)>,
    route: VecDeque<u32>,
    claims: Vec<Claim>,
    front: Point,
    rear: Point,
    /// Waiting at a junction, s.
    waiting: f32,
    /// Waits for others who cross, and for nothing else.
    outnumbered: bool,
    /// Behind something slow, s.
    slowed: f32,
    held_up: f32,
    /// Making room for a siren.
    gives_way: bool,
    /// Where in its lane it wants to be, m to the right of the middle.
    keep: f32,
    /// Leaves the gap between the lanes open for this long, s.
    open_s: f32,
    /// Somebody quick is about to pass, on the same side of the street.
    pressed: bool,
    /// Still wants to get out of the way of whoever honked or flashed, s.
    urged_s: f32,
    /// Whoever races has more to them.
    racer: Option<Box<Wheelman>>,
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
    Errand,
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
    /// Hour of the day, 0..24.
    hour: f32,
    night: bool,
    /// Until somebody parks or leaves a place, s.
    comings_in: f32,
    since_thought: f32,
    /// Lanes around the player with their share of the traffic, running total.
    around: Vec<(u32, f32)>,
    around_at: Option<Point>,
    filled: bool,
    /// People on the carriageway.
    afoot: Vec<Point>,
    /// Police in a hurry.
    sirens: Vec<Body>,
    /// The player and who races, when going so fast that others mind.
    quick: Vec<Body>,
    /// Cars of the race, driven somewhere else.
    rivals: Vec<Body>,
    /// Where somebody is about to stop: see `save_place`.
    saved: Option<Point>,
    crew: Crew,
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

fn follow(temper: &Temper, speed: f32, wanted: f32, room: f32, ahead: f32, gap: f32) -> f32 {
    let free = 1.0 - (speed / wanted.max(0.1)).powi(4);
    let closing = speed * (speed - ahead) / (2.0 * (temper.pull * temper.brake).sqrt());
    let keep = gap + (speed * temper.headway_s + closing).max(0.0);
    temper.pull * (free.max(-1.4) - (keep / room.max(0.05)).powi(2))
}

impl Car {
    fn kind(&self) -> &'static Kind {
        &KINDS[self.kind]
    }

    /// Whether it can still stop in `room`, m, without drama.
    fn stops_in(&self, room: f32) -> bool {
        self.speed * self.speed / (2.0 * HOLD_BACK) < room
    }

    /// Stops here for a reason of its own, and will for a while.
    fn calls_at_kerb(&self) -> bool {
        self.speed < 1.0
            && self
                .errand
                .is_some_and(|e| e.lane == self.lane && e.s - self.s < 3.0)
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
            hour: 18.0,
            night: false,
            comings_in: COMINGS_S[0],
            since_thought: THINK_S,
            around: Vec::new(),
            around_at: None,
            filled: false,
            afoot: Vec::new(),
            sirens: Vec::new(),
            quick: Vec::new(),
            rivals: Vec::new(),
            saved: None,
            crew: Crew::default(),
        }
    }

    /// Tells the drivers what is along the streets.
    #[must_use]
    pub fn with_places(mut self, places: &Places) -> Self {
        places.settle(&mut self.net);
        self
    }

    /// Hour of the day, 0..24, and whether it is dark. How many cars are out,
    /// which lights sleep and where the night life is depend on them.
    pub fn set_hour(&mut self, hour: f32, night: bool) {
        let buses = |hour: f32| BUS_HOURS.contains(&hour);
        if self.night != night || buses(self.hour) != buses(hour) {
            self.around_at = None;
        }
        (self.hour, self.night) = (hour, night);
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
            aside_m: car.aside - car.keep,
            blink: self.blink(car),
            manner: car.temper.manner,
            held_up_s: car.held_up / car.temper.patience,
            still_s: car.idle_s,
            doing: car.doing,
            racer: car.racer.as_ref().map(|r| r.view(car.waits(&self.net))),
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
            .map(|(at, phase)| (at.round(), phase.signal(self.clock, self.late())))
            .collect();
        format!(
            "{:?} {} lane {} at {:.1} of {:.1} m, turn {}, {:.1} m/s pushing {:.2}, waiting {:.0} slowed {:.0}, stops {stops:?}, route {:?}, claims {:?}, held by {holders:?}{}",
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
            car.racer
                .as_ref()
                .map_or_else(String::new, |r| r.explain(car.aside)),
        )
    }

    fn late(&self) -> bool {
        small_hours(self.hour)
    }

    /// For buses alone at this hour, as the signs say.
    fn reserved(&self, lane: u32) -> bool {
        self.net.lanes[lane as usize].bus && BUS_HOURS.contains(&self.hour)
    }

    /// Full of people who came for the bars.
    fn crawls(&self, lane: u32) -> bool {
        self.night && self.net.lanes[lane as usize].lively
    }

    /// The pace of a lane right now, m/s.
    fn pace(&self, lane: u32) -> f32 {
        self.net.lanes[lane as usize].speed * if self.crawls(lane) { CRAWL } else { 1.0 }
    }

    /// What the rules say about a car that is not traffic, whose nose went from
    /// `was` to `now` heading along `heading`, (x, z).
    pub fn judge(&self, was: Point, now: Point, heading: [f32; 2]) -> Verdict {
        judge(&self.net, (self.clock, self.late()), was, now, heading)
    }

    /// Takes a car off the streets: somebody else drives it from here on.
    pub fn take_out(&mut self, id: u32) {
        self.cars.retain(|c| c.id != id);
    }

    /// Somebody is about to stop here, in the middle of the street: whoever can still
    /// stop short of it does, and whoever is there already goes on. `None` lets them by.
    pub fn save_place(&mut self, at: Option<Point>) {
        self.saved = at;
    }

    /// Police cars in a hurry, for the drivers to make room and to keep off.
    pub fn make_way_for(&mut self, sirens: impl Iterator<Item = Body>) {
        self.sirens.clear();
        self.sirens.extend(sirens);
    }

    /// Somebody at `from` honks or flashes the lights. The driver right ahead
    /// wakes up at a green light and looks for a way to let them by. Those in a
    /// hurry take it badly, and so does whoever cannot move: the id of the one
    /// who answers.
    pub fn urge(&mut self, from: &Body) -> Option<u32> {
        let ahead = |car: &Car| {
            let gap = [car.rear[0] - from.at[0], car.rear[2] - from.at[2]];
            let along = dot(gap, from.heading);
            let across = dot(gap, right(from.heading)).abs();
            let same = dot(car.pose().heading(), from.heading) > 0.7;
            (same && (0.0..URGED_M).contains(&along) && across < 1.9).then_some(along)
        };
        let (_, car) = self
            .cars
            .iter_mut()
            .filter(|car| car.doing == Doing::Driving)
            .filter_map(|car| ahead(car).map(|along| (along, car)))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        car.start_in = car.start_in.min(0.1);
        let stuck = car.speed < 0.3 && car.waiting > 0.5;
        let proud = matches!(car.temper.manner, Manner::Quick | Manner::Weaver);
        if !stuck && !proud {
            car.urged_s = URGED_S;
            car.look_in = 0.0;
        }
        (stuck || proud).then_some(car.id)
    }

    /// Hands a car over to physics.
    pub fn loosen(&mut self, id: u32) {
        if let Some(car) = self.cars.iter_mut().find(|c| c.id == id) {
            car.doing = Doing::Loose;
            car.idle_s = 0.0;
            car.claims.clear();
            car.route.clear();
            (car.errand, car.leaving) = (None, None);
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
        for (index, lane) in self.net.around(car.front, REJOIN_M) {
            let Some(near) = lane.line.nearest(car.front, 0.0) else {
                continue;
            };
            let along = dot(lane.line.heading(near.along), facing);
            let level = (lane.line.at(near.along)[1] - car.front[1]).abs() < 1.5;
            let closer = best.is_none_or(|(_, _, d)| near.distance < d);
            if level && along > REJOIN_ALONG && near.distance < REJOIN_M && closer {
                best = Some((index, near.along, near.distance));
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
            car.rev(dt, &mut self.chance);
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
        for (i, lane) in self.net.around(player.at, self.settings.reach_m) {
            if lane.turn || lane.line.length() < STUB_M || lane.next.is_empty() {
                continue;
            }
            let near = lane.line.nearest(player.at, 0.0);
            if near.is_none_or(|n| n.distance > self.settings.reach_m) {
                continue;
            }
            let flow = match self.crawls(i) {
                true => flow(lane.class).max(CRAWL_FLOW),
                false => flow(lane.class),
            };
            let flow = flow * if self.reserved(i) { BUS_FLOW } else { 1.0 };
            total += lane.line.length() * flow;
            self.around.push((i, total));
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
        let part = bustle(self.hour) * swell(self.clock);
        let wanted = total / self.settings.spacing_m.max(5.0);
        let wanted = (wanted.min(self.settings.most as f32) * part.min(1.0)).round() as usize;
        let tries = if self.filled { 3 } else { wanted * 12 };
        for _ in 0..tries {
            if self.cars.len() >= wanted {
                break;
            }
            self.arrive(player, total);
        }
        self.filled = true;
        self.bring_racers(player, total);
    }

    /// Tries to bring in one car where the player will not see it appear.
    fn arrive(&mut self, player: &Body, total: f32) {
        let pick = self.chance.share() * total;
        let found = self.around.partition_point(|(_, sum)| *sum < pick);
        let Some((index, _)) = self.around.get(found).copied() else {
            return;
        };
        let kind = self.pick_kind(index);
        self.arrive_on(player, index, kind);
    }

    /// One car of a kind somewhere on a lane, unless it would be seen or there is
    /// no room. Says which it is.
    fn arrive_on(&mut self, player: &Body, index: u32, mut kind: usize) -> Option<u32> {
        let lane = &self.net.lanes[index as usize];
        let (low, high) = (KINDS[kind].tail_m, lane.line.length() - KINDS[kind].nose_m);
        if low > high {
            return None;
        }
        let s = self.chance.between(low, high);
        let at = lane.line.at(s);
        // Patrols share the streets out among them.
        let covered = |c: &Car| c.kind == PATROL && distance(c.front, at) < PATROLS_APART_M;
        if kind == PATROL && self.cars.iter().any(covered) {
            kind = 0;
        }
        let away = distance(at, player.at);
        let ahead = dot(direction(player.at, at), player.heading);
        let hidden = if ahead > 0.6 { 300.0 } else { 130.0 };
        if away < if self.filled { hidden } else { 22.0 } || away > self.settings.reach_m {
            return None;
        }
        let way = lane.line.heading(s);
        let crowded = self.cars.iter().any(|c| {
            let clear = 9.0 + KINDS[kind].tail_m.max(c.kind().tail_m);
            // Past the end of the stretch it is another lane, but as close.
            let gap = [c.front[0] - at[0], c.front[2] - at[2]];
            if dot(gap, way).abs() < clear && dot(gap, right(way)).abs() < 1.5 {
                return true;
            }
            let old = c.leaving.filter(|(lane, _)| *lane == index);
            let there = match old {
                Some((_, further)) => c.s + further,
                None if c.lane == index => c.s,
                None => return false,
            };
            (there - s).abs() < clear
        });
        if crowded {
            return None;
        }
        let heading = lane.line.heading(s);
        let axles = KINDS[kind].axles_m;
        // Able to stop at the junction, whose way it has not asked for yet.
        let speed = (self.pace(index) * 0.7).min((2.0 * (lane.line.length() - s)).sqrt());
        let rear = [
            at[0] - heading[0] * axles,
            lane.line.at((s - axles).max(0.0))[1],
            at[2] - heading[1] * axles,
        ];
        let style = self.chance.next() as u32;
        Some(self.enter(kind, style, (index, s), Pose { front: at, rear }, speed))
    }

    /// One more car, at `s` along a lane.
    fn enter(
        &mut self,
        kind: usize,
        style: u32,
        (lane, s): (u32, f32),
        pose: Pose,
        speed: f32,
    ) -> u32 {
        self.next_id = self.next_id.wrapping_add(1);
        let temper = Temper::draw(&mut self.chance, &KINDS[kind], self.hour);
        self.cars.push(Car {
            id: self.next_id,
            kind,
            style,
            lane,
            s,
            aside: 0.0,
            speed,
            driven: 0.0,
            steer: 0.0,
            push: 0.0,
            temper,
            start_in: temper.react_s,
            look_in: self.chance.between(LOOK_S[0], LOOK_S[1]),
            leaving: None,
            errand: None,
            served: None,
            route: VecDeque::new(),
            claims: Vec::new(),
            front: pose.front,
            rear: pose.rear,
            waiting: 0.0,
            outnumbered: false,
            slowed: 0.0,
            held_up: 0.0,
            gives_way: false,
            keep: 0.0,
            open_s: 0.0,
            pressed: false,
            urged_s: 0.0,
            racer: None,
            doing: Doing::Driving,
            idle_s: 0.0,
            gone: false,
        });
        self.next_id
    }

    fn pick_kind(&mut self, lane: u32) -> usize {
        let only_buses = self.reserved(lane);
        let lane = &self.net.lanes[lane as usize];
        let buses = lane.class <= StreetClass::Secondary && lane.beside[0].is_none();
        let weigh = |k: &Kind| {
            if k.bus && !buses || only_buses && !k.bus {
                0.0
            } else {
                k.share
            }
        };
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
        let fast = std::iter::once(*player)
            .chain(self.rivals.iter().copied())
            .chain(self.racing())
            .filter(|b| b.speed > QUICK_MPS);
        let fast: Vec<Body> = fast.collect();
        self.quick = fast;
        for i in 0..self.cars.len() {
            let car = &mut self.cars[i];
            car.idle_s += passed;
            if car.doing == Doing::Driving {
                if car.speed > 0.5 {
                    car.idle_s = 0.0;
                }
                self.extend_route(i);
                self.make_up_mind(i, passed, player);
                self.find_errand(i);
                self.tend_errand(i, passed);
            }
        }
        let mut lanes: HashMap<u32, Vec<(f32, usize)>> = HashMap::new();
        for (i, car) in self.cars.iter().enumerate() {
            if car.doing == Doing::Driving {
                lanes.entry(car.lane).or_default().push((car.s, i));
                if let Some((old, further)) = car.leaving {
                    lanes.entry(old).or_default().push((car.s + further, i));
                }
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
            self.settle_lane(i);
            let plan = self.plan(i, &lanes, player);
            let wanted = self.pace(self.cars[i].lane);
            let gives_way = self.hears_siren(&self.cars[i]);
            let passed_by = self.sees_quick(&self.cars[i]);
            let beside = self.passes(&self.cars[i], player);
            let car = &mut self.cars[i];
            car.gives_way = gives_way;
            car.pressed = passed_by.is_some_and(|same_way| same_way);
            let queues = car.speed < QUEUE_MPS && plan.push < 0.3;
            if queues || gives_way || passed_by.is_some() {
                car.open_s = OPEN_S;
            }
            car.open_s = (car.open_s - passed).max(0.0);
            car.keep = keeps_to(&self.net.lanes[car.lane as usize], car);
            if beside * car.keep > 0.0 {
                // Gives a wide berth to whoever stands in the next lane.
                car.keep *= -0.5;
            }
            car.push = plan.push.clamp(-HARDEST, car.temper.pull);
            if car.pulls_up(&self.net) {
                car.push = car.push.min(-PULL_UP);
                if car.speed < 0.3 {
                    // Who stays does not keep a junction from the others.
                    car.claims.retain(|c| c.past.is_some());
                }
            } else if car.is_called() && car.speed > CREEP_MPS {
                car.push = car.push.min(0.0);
            }
            // Nobody moves off in the same instant as the car ahead.
            if car.speed > 0.3 {
                car.start_in = car.temper.react_s;
            } else if car.push > 0.1 && car.start_in > 0.0 {
                car.start_in -= passed;
                car.push = 0.0;
            }
            car.look_in -= passed;
            car.urged_s = (car.urged_s - passed).max(0.0);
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
            let looks = car.look_in <= 0.0 && (plan.because == Because::Car || car.urged_s > 0.0);
            if car.racer.is_some() {
                continue;
            }
            if car.slowed > 1.2 * car.temper.patience.max(1.0) {
                self.change_lane(i, &lanes, player, None);
            } else if looks {
                self.cars[i].look_in =
                    self.chance.between(LOOK_S[0], LOOK_S[1]) * self.cars[i].temper.patience;
                self.change_lane(i, &lanes, player, Some(plan.push));
            }
        }
    }

    /// How far along a lane, m, the place somebody asked to keep free begins.
    fn short_of_the_place(&self, lane: &Lane, from: f32, front: Point) -> Option<f32> {
        let at = self.saved.filter(|at| distance(*at, front) < SIGHT_M)?;
        let near = lane.line.nearest(at, from)?;
        let level = (lane.line.at(near.along)[1] - at[1]).abs() < 3.0;
        (level && near.distance < SAVED_ASIDE_M).then_some(near.along - SAVED_M)
    }

    /// The side on which it is about to go past the player, 1 for the right,
    /// or 0.
    fn passes(&self, car: &Car, player: &Body) -> f32 {
        let gap = [player.at[0] - car.front[0], player.at[2] - car.front[2]];
        let way = car.pose().heading();
        let across = dot(gap, right(way));
        let there = (-5.0..18.0).contains(&dot(gap, way)) && across.abs() < 4.2;
        if there && player.speed.abs() < car.speed {
            across.signum()
        } else {
            0.0
        }
    }

    /// Whether somebody quick is about to pass, and if so whether they go the
    /// same way.
    fn sees_quick(&self, car: &Car) -> Option<bool> {
        self.quick.iter().find_map(|quick| {
            let gap = [car.front[0] - quick.at[0], car.front[2] - quick.at[2]];
            let ahead = dot(gap, quick.heading);
            let facing = dot(car.pose().heading(), quick.heading);
            let closing = quick.speed - car.speed * facing;
            let near = (-3.0..MIRROR_M.min(closing * MIRROR_S)).contains(&ahead)
                && dot(gap, right(quick.heading)).abs() < STREET_M
                && (car.front[1] - quick.at[1]).abs() < 6.0;
            (near && facing.abs() > 0.7 && closing > QUICKER_MPS).then_some(facing > 0.0)
        })
    }

    /// Whether going through `turns` would cut off somebody quick.
    fn cuts_off(&self, car: &Car, turns: &[u32]) -> bool {
        let others = |q: &&Body| dot(car.pose().heading(), q.heading) <= 0.7;
        self.quick.iter().filter(others).any(|quick| {
            let lines = turns.iter().map(|t| &self.net.lanes[*t as usize].line);
            lines.flat_map(|l| &l.points).any(|p| {
                let gap = [p[0] - quick.at[0], p[2] - quick.at[2]];
                (0.0..quick.speed * CUT_OFF_S).contains(&dot(gap, quick.heading))
                    && dot(gap, right(quick.heading)).abs() < CUT_OFF_M
                    && (p[1] - quick.at[1]).abs() < 4.0
            })
        })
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
            if let Some(next) = self.straight_on(last).filter(|_| car.is_called()) {
                more.push(next);
                ahead += self.net.lanes[next as usize].line.length();
                last = next;
                continue;
            }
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
                let goes = ahead * (0.1 + flow(turn.class)) * if leads_on { 1.0 } else { 0.05 };
                goes * car.fancies(exit, self.around_at)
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
        let gap_m = car.temper.gap_m;
        let hurry = match (car.gives_way, car.pressed) {
            (true, _) => GIVING_WAY,
            // No room to be passed: gets on with it.
            (_, true) if self.net.lanes[car.lane as usize].tight => PRESSED,
            _ => 1.0,
        };
        let pace = car.temper.pace * hurry;
        let mut wanted = self.pace(car.lane) * pace;
        let mut best = Plan {
            push: f32::INFINITY,
            because: Because::Nothing,
            ahead: 0.0,
        };
        // Metres from the front axle to the start of each lane of the path.
        let mut start = -car.s;
        let mut hurdles: Vec<(f32, f32, Because)> = Vec::new();
        let mut leader = false;
        // Who races looks for a way between the others instead of following one.
        let gap = self.thread(i, player);
        let threads = gap.is_some();
        hurdles.extend(gap.and_then(|gap| self.take_gap(i, &gap)));
        if let Some((old, further)) = car.leaving {
            let s = car.s + further;
            let queue = lanes.get(&old).map_or(&[][..], Vec::as_slice);
            let next = queue.iter().find(|(o, j)| *j != i && *o > s);
            if let Some((o, j)) = next {
                let room = o - s - self.cars[*j].kind().tail_m - nose;
                hurdles.push((room, self.cars[*j].speed, Because::Car));
            }
        }
        // Between two lanes they are in the way of both.
        let beside: Vec<Body> = self
            .racing()
            .filter(|b| distance(b.at, car.pose().middle()) > 0.5)
            .collect();
        let strangers: Vec<(Body, Because)> = std::iter::once((*player, Because::Player))
            .chain(
                self.sirens
                    .iter()
                    .chain(&self.rivals)
                    .map(|s| (*s, Because::Car)),
            )
            .chain(beside.into_iter().map(|b| (b, Because::Car)))
            .filter(|(body, _)| distance(body.at, car.front) < SIGHT_M)
            .collect();
        for (k, index) in path.iter().enumerate() {
            let lane = &self.net.lanes[*index as usize];
            if start > SIGHT_M {
                break;
            }
            if start > 0.0 {
                // Slow down in time for what comes.
                let limit = self.pace(*index) * pace;
                wanted = wanted.min((limit * limit + 2.0 * 1.5 * start).sqrt());
            }
            let from = if k == 0 { car.s } else { 0.0 };
            if !leader {
                let queue = lanes.get(index).map_or(&[][..], Vec::as_slice);
                let next = queue.iter().find(|(s, j)| {
                    *j != i
                        && (*s > from || (*s == from && *j < i))
                        && !(k == 0 && car.is_abreast(&self.cars[*j]))
                });
                if let Some((s, j)) = next.filter(|_| !(threads && k == 0)) {
                    let mut room = start + s - self.cars[*j].kind().tail_m - nose;
                    if self.cars[*j].calls_at_kerb() {
                        // Leaves itself room to go around.
                        room -= PULL_OUT_M;
                    }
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
            if let Some(errand) = car.errand.filter(|e| e.lane == *index && e.s > from - 1.0) {
                hurdles.push((start + errand.s, 0.0, Because::Errand));
            }
            for (body, who) in strangers.iter().filter(|_| !(threads && k == 0)) {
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
                    if !level || room < -0.6 || near.distance > passing + LEAN_M {
                        continue;
                    }
                    let at = lane.line.at(near.along);
                    let way = lane.line.heading(near.along);
                    let across = dot([p[0] - at[0], p[2] - at[2]], right(way));
                    let beyond = (near.distance.powi(2) - across * across).max(0.0);
                    // Between where the car is in its lane and where it goes.
                    let own = if k == 0 {
                        [car.aside.clamp(-LEAN_M, LEAN_M), car.keep]
                    } else {
                        [keeps_to(lane, &car); 2]
                    };
                    let miss = across - across.clamp(own[0].min(own[1]), own[0].max(own[1]));
                    let speed = body.speed * dot(way, body.heading);
                    // Whoever passes and is gone is no reason to brake.
                    let leaves = speed > car.speed + QUICKER_MPS;
                    if (beyond + miss * miss).sqrt() < passing && !leaves {
                        hurdles.push((room, speed.max(0.0), *who));
                    }
                }
            }
            if let Some(room) = self.short_of_the_place(lane, from, car.front) {
                let room = start + room - nose;
                // Whoever is there already, or nearly, goes on.
                if !car.is_called() && car.stops_in(room) {
                    hurdles.push((room, 0.0, Because::Car));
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
                    for (at, phase) in &lane.stops {
                        let room = start + at - nose;
                        let holds = match phase.signal(self.clock, self.late()) {
                            Signal::Go | Signal::Blink => false,
                            Signal::Stop if car.dares(*index) => {
                                // Has a look first.
                                let reach = 2.0 * PULL_UP * room.max(0.0);
                                wanted = wanted.min((PEEK_MPS * PEEK_MPS + reach).sqrt());
                                false
                            }
                            // Stop if it can be done without drama.
                            Signal::Hurry => {
                                car.speed * car.speed / (2.0 * car.temper.nerve) < room
                            }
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
                let stopping = car.speed * car.speed / (2.0 * car.temper.brake) + 7.0;
                if let Some(turn) = turn
                    && room < stopping.max(9.0)
                {
                    let held = hurdles
                        .iter()
                        .any(|(r, _, why)| *why == Because::Line && *r <= room + 1.0);
                    if held {
                        self.cars[i].outnumbered = false;
                        if car.stops_in(room) {
                            // The light changed first: the junction is for the others.
                            self.cars[i].claims.retain(|c| c.past.is_some());
                        }
                    }
                    let behind = (*index, from);
                    if held || !self.claim(i, turn, behind, &path[k + 1..], room, lanes) {
                        hurdles.push((room, 0.0, Because::Line));
                        // Who stands just past the line sticks out over it.
                        let mut begins = room;
                        for next in path[k + 1..].iter().take(2) {
                            if let Some((s, j)) = lanes.get(next).and_then(|q| q.first()) {
                                let room = begins + s - self.cars[*j].kind().tail_m;
                                hurdles.push((room, self.cars[*j].speed, Because::Car));
                                break;
                            }
                            begins += self.net.lanes[*next as usize].line.length();
                        }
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
        best.push = follow(&car.temper, car.speed, wanted, f32::INFINITY, 0.0, gap_m);
        for (room, ahead, because) in hurdles {
            let gap = match because {
                Because::Line => 0.7,
                Because::Errand => 0.3,
                Because::Player => WIDE_GAP_M,
                Because::Person => 1.6,
                _ if ahead < 0.2 => gap_m + 0.4,
                _ => gap_m,
            };
            let push = follow(&car.temper, car.speed, wanted, room, ahead, gap);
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

    /// Whether somebody further on in a lane than `from` still has no right to go on
    /// from its end.
    fn waits_ahead(
        &self,
        i: usize,
        (lane, from): (u32, f32),
        lanes: &HashMap<u32, Vec<(f32, usize)>>,
    ) -> bool {
        let turns = &self.net.lanes[lane as usize].next;
        let queue = lanes.get(&lane).map_or(&[][..], Vec::as_slice);
        queue.iter().any(|(s, j)| {
            let other = &self.cars[*j];
            *j != i
                && *s > from
                && other.lane == lane
                // Who stops at the kerb is passed, not waited for.
                && other.errand.is_none()
                && !other.claims.iter().any(|c| turns.contains(&c.turn))
        })
    }

    /// Asks for the right to take `turn` from a lane, `behind` a place in it, along with
    /// whatever follows it until there is room to stop again.
    fn claim(
        &mut self,
        i: usize,
        turn: u32,
        behind: (u32, f32),
        path: &[u32],
        room: f32,
        lanes: &HashMap<u32, Vec<(f32, usize)>>,
    ) -> bool {
        let asked = self.cars[i].claims.iter().any(|c| c.turn == turn);
        self.cars[i].outnumbered = false;
        let mut turns = Vec::new();
        let mut exit = None;
        for pair in path.chunks(2) {
            turns.push(pair[0]);
            exit = pair.get(1).copied();
            if exit.is_none_or(|e| self.net.lanes[e as usize].line.length() >= STUB_M) {
                break;
            }
        }
        let car = &self.cars[i];
        let stops = car.stops_in(room);
        // Who holds a junction from the back of a queue may hold it from whoever the
        // front of that queue waits for, and then nobody ever moves again.
        if stops && (self.waits_ahead(i, behind, lanes) || self.cuts_off(car, &turns)) {
            self.cars[i].claims.retain(|c| c.past.is_some());
            return false;
        }
        if asked {
            return true;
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
        let daring = mine.dares(mine.lane);
        // Otherwise a stream of cars that nobody stops would never end.
        let lit = !self.net.lanes[mine.lane as usize].stops.is_empty();
        let fed_up_s = FED_UP_S[usize::from(lit)].max(mine.idle_s);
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
                    self.cars[i].outnumbered = true;
                    return false;
                }
                // Give way as the signs say, or else to the busier street and
                // to who goes ahead.
                let Some(theirs) = other.route.front().filter(|t| lane.conflicts.contains(t))
                else {
                    continue;
                };
                if stops && other.outnumbered && other.idle_s > fed_up_s {
                    return false;
                }
                let theirs = &self.net.lanes[*theirs as usize];
                let from = &self.net.lanes[other.lane as usize];
                let own = &self.net.lanes[mine.lane as usize];
                let first = match (from.right, from.class).cmp(&(own.right, own.class)) {
                    Ordering::Less => true,
                    Ordering::Equal => theirs.straight > lane.straight + 0.3,
                    Ordering::Greater => false,
                };
                let left = from.line.length() - other.s;
                if daring && other.speed > 1.0 && left / other.speed < DARING_S {
                    return false;
                }
                let held = from.stops.iter().any(|(at, phase)| {
                    *at > other.s - 1.0 && phase.signal(self.clock, self.late()) == Signal::Stop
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

    /// Moves to a lane beside: any free one to get around something that stands,
    /// or, when `now` says what this lane allows, m/s², one that allows more.
    /// The second follows MOBIL (Kesting, Treiber and Helbing, 2007).
    fn change_lane(
        &mut self,
        i: usize,
        lanes: &HashMap<u32, Vec<(f32, usize)>>,
        player: &Body,
        now: Option<f32>,
    ) {
        let car = &self.cars[i];
        let lane = &self.net.lanes[car.lane as usize];
        let left = lane.line.length() - car.s;
        let stopping = car.speed * car.speed / (2.0 * BRAKE);
        if lane.turn
            || (car.aside - car.keep).abs() > 0.3
            // Whoever is about to pass counts on everybody to stay where they are.
            || car.pressed && car.urged_s <= 0.0
            || left
                < if now.is_some() {
                    (38.0 * car.temper.squeeze.max(0.7)).max(stopping + ACROSS_M)
                } else {
                    stopping + ACROSS_M
                }
            || car.s < car.kind().tail_m
            || car.kind().bus
            || car.errand.is_some()
            || now.is_some() && (car.gives_way || car.speed < 2.5)
        {
            return;
        }
        let own = lanes.get(&car.lane).map_or(&[][..], Vec::as_slice);
        let leader = own.iter().find(|(s, j)| *s > car.s && *j != i);
        let boxed_in = leader.is_some_and(|(s, j)| {
            let other = &self.cars[*j];
            other.speed < 1.0 && s - car.s - other.kind().tail_m - car.kind().nose_m < PULL_OUT_M
        });
        if boxed_in {
            return;
        }
        let racing: Vec<Body> = self.racing().collect();
        // Into the lane of the buses only to get round what will not go on.
        let wreck = leader.is_some_and(|(_, j)| self.cars[*j].doing == Doing::Loose);
        let stranded = now.is_none() && (wreck || car.held_up > 2.0);
        let mut best: Option<(f32, u32, f32)> = None;
        for beside in [lane.beside[1], lane.beside[0]].into_iter().flatten() {
            if self.reserved(beside) && !stranded {
                continue;
            }
            let line = &self.net.lanes[beside as usize].line;
            let Some(near) = line.nearest(car.front, 0.0) else {
                continue;
            };
            let clear = |s: f32, speed: f32, tail: f32| {
                let gap = s - near.along;
                let tight = car.temper.squeeze;
                let behind = 3.5 + (speed - car.speed).max(0.0) * 2.5;
                gap > if now.is_some() { 6.0 * tight } else { 13.0 } + tail
                    || gap < -(car.kind().tail_m + (behind * tight).max(LEAST_M))
            };
            let queue = lanes.get(&beside).map_or(&[][..], Vec::as_slice);
            let free = queue
                .iter()
                .all(|(s, j)| clear(*s, self.cars[*j].speed, self.cars[*j].kind().tail_m));
            let taken = std::iter::once(player)
                .chain(&self.sirens)
                .chain(&self.rivals)
                .chain(&racing)
                .any(|body| {
                    line.nearest(body.at, 0.0).is_some_and(|n| {
                        n.distance < PASSING_M + 0.8 && !clear(n.along, body.speed, 3.0)
                    })
                });
            let kept = self.saved.is_some_and(|at| {
                let near = line.nearest(at, 0.0);
                near.is_some_and(|n| n.distance < SAVED_ASIDE_M && !clear(n.along, 0.0, 3.0))
            });
            if !free || taken || kept {
                continue;
            }
            let ahead = queue.iter().find(|(s, _)| *s > near.along);
            let (room, speed, stops) = ahead.map_or((f32::INFINITY, 0.0, false), |(s, j)| {
                let other = &self.cars[*j];
                let bumpers = other.kind().tail_m + car.kind().nose_m;
                let stops = other.push < -0.5 || other.speed < QUEUE_MPS;
                (s - near.along - bumpers, other.speed, stops)
            });
            // Whoever slows down is about to stand in a queue. In moving traffic
            // the gap left behind them is enough.
            if stops && room < stopping + ACROSS_M {
                continue;
            }
            let mut gain = f32::INFINITY;
            if let Some(now) = now {
                let wanted = self.pace(beside) * car.temper.pace;
                let gap = car.temper.gap_m;
                let then = follow(&car.temper, car.speed, wanted, room, speed, gap);
                let behind = queue.iter().rev().find(|(s, _)| *s <= near.along);
                let brakes = behind.is_some_and(|(s, j)| {
                    let other = &self.cars[*j];
                    let room = near.along - s - car.kind().tail_m - other.kind().nose_m;
                    let gap = other.temper.gap_m;
                    let limit = self.pace(beside) * other.temper.pace;
                    follow(&other.temper, other.speed, limit, room, car.speed, gap)
                        < -car.temper.rude
                });
                gain = then - now;
                let itch = if car.urged_s > 0.0 {
                    URGED_ITCH
                } else if self.reserved(car.lane) {
                    // And then back to where cars belong.
                    BACK_ITCH
                } else {
                    car.temper.itch
                };
                if brakes || gain < itch {
                    continue;
                }
            }
            if best.is_none_or(|(most, ..)| gain > most) {
                best = Some((gain, beside, near.along));
            }
        }
        let Some((_, beside, along)) = best else {
            return;
        };
        let line = &self.net.lanes[beside as usize].line;
        let at = line.at(along);
        let side = right(line.heading(along));
        let car = &mut self.cars[i];
        car.leaving = Some((car.lane, car.s - along));
        car.aside = dot([car.front[0] - at[0], car.front[2] - at[2]], side);
        (car.lane, car.s) = (beside, along);
        car.route.clear();
        car.claims.retain(|c| c.past.is_some());
        car.slowed = 0.0;
    }

    // --- stops of their own ---

    /// A bus looks for its stop, and now and then a car for a place to let
    /// somebody out.
    fn find_errand(&mut self, i: usize) {
        let car = &self.cars[i];
        let lane = &self.net.lanes[car.lane as usize];
        let busy = car.errand.is_some() || car.racer.is_some();
        if busy || lane.turn || lane.beside[0].is_some() || car.kind == PATROL {
            return;
        }
        // Enough to stop without anybody noticing the decision.
        let least = car.s + 6.0 + car.speed * car.speed / 2.4;
        if car.kind().bus {
            let next = lane.halts.iter().find(|s| {
                let served = car.served.is_some_and(|(l, at)| l == car.lane && at == **s);
                **s > least && **s < least + 40.0 && !served
            });
            if let Some(s) = next.copied() {
                let lane = car.lane;
                let left_s = self.chance.between(BUS_S[0], BUS_S[1]);
                self.cars[i].errand = Some(Errand {
                    lane,
                    s,
                    aside: 0.35,
                    left_s,
                    why: Why::Bus,
                });
            }
            return;
        }
        let bars = self.crawls(car.lane);
        // Where only one lane goes on, everybody would have to wait.
        if lane.beside[1].is_none() && !bars || lane.class > StreetClass::Tertiary {
            return;
        }
        let odds = car.speed * THINK_S / DROP_EVERY_M[usize::from(bars)];
        let last = lane.line.length() - 16.0;
        let (own, speed) = (car.lane, car.speed);
        if speed < 1.0 || least + 4.0 > last || self.chance.share() > odds {
            return;
        }
        let s = self.chance.between(least + 4.0, last.min(least + 45.0));
        let halts = &self.net.lanes[own as usize].halts;
        if halts.iter().any(|h| (h - s).abs() < 16.0) {
            return;
        }
        let long = if bars { 0.55 } else { 1.0 };
        let left_s = self.chance.between(DROP_S[0], DROP_S[1]) * long;
        self.cars[i].errand = Some(Errand {
            lane: own,
            s,
            aside: 0.45,
            left_s,
            why: Why::Drop,
        });
    }

    fn tend_errand(&mut self, i: usize, passed: f32) {
        let car = &mut self.cars[i];
        let Some(errand) = &mut car.errand else {
            return;
        };
        let ahead = car.lane == errand.lane || car.route.contains(&errand.lane);
        let gone_by = car.lane == errand.lane && car.s > errand.s + 1.5;
        if !ahead || gone_by {
            car.errand = None;
            return;
        }
        let there = car.lane == errand.lane && errand.s - car.s < 1.6 && car.speed < 0.25;
        if there {
            errand.left_s -= passed;
            car.idle_s = 0.0;
            if errand.left_s <= 0.0 && !matches!(errand.why, Why::Park(_)) {
                car.served = Some((errand.lane, errand.s));
                car.errand = None;
            }
        }
    }

    /// Now and then a car leaves its place at the kerb and another takes one.
    /// `kept` tells the places whose car cannot go. Returns the places that
    /// changed.
    pub fn park_and_leave(
        &mut self,
        dt: f32,
        player: &Body,
        spots: &mut Spots,
        kept: impl Fn(u32) -> bool,
    ) -> Vec<u32> {
        let mut changed = Vec::new();
        self.cars.retain(|car| {
            let Some(errand) = car.errand.filter(|e| e.left_s <= 0.0) else {
                return true;
            };
            let Why::Park(spot) = errand.why else {
                return true;
            };
            spots.take(spot, car.pose(), car.kind, car.style);
            changed.push(spot);
            false
        });
        self.comings_in -= dt;
        if self.comings_in > 0.0 || self.settings.most == 0 {
            return changed;
        }
        let pause = 1.0 / bustle(self.hour).max(0.3);
        self.comings_in = self.chance.between(COMINGS_S[0], COMINGS_S[1]) * pause;
        let mut near = spots.around(player.at, COMINGS_M[1]);
        near.retain(|s| !spots.posts().contains(s));
        // Whoever comes along for a free place is rare, so most of the time only
        // those are tried.
        let comes = self.chance.share() < 0.7;
        near.retain(|s| !comes || !spots.is_taken(*s));
        let from = self.chance.next() as usize % near.len().max(1);
        near.rotate_left(from);
        for spot in near {
            if distance(spots.all[spot as usize].front, player.at) < COMINGS_M[0] {
                continue;
            }
            let done = if spots.is_taken(spot) {
                !kept(spot) && self.leave(spot, spots)
            } else {
                self.send_to(spot, spots)
            };
            if done {
                if !spots.is_taken(spot) {
                    changed.push(spot);
                }
                break;
            }
        }
        changed
    }

    /// The lane beside a place at the kerb: where along it the front axle is,
    /// and how far to the right.
    fn lane_beside(&self, pose: &Pose) -> Option<(u32, f32, f32)> {
        let facing = pose.heading();
        self.net
            .around(pose.front, 4.0)
            .filter(|(_, l)| !l.turn && l.beside[0].is_none())
            .filter_map(|(i, lane)| {
                let p = pose.front;
                let near = lane.line.nearest(p, 0.0)?;
                let at = lane.line.at(near.along);
                let way = lane.line.heading(near.along);
                let aside = dot([p[0] - at[0], p[2] - at[2]], right(way));
                let fits = dot(way, facing) > 0.95 && (1.2..3.2).contains(&aside);
                let inside = near.along > 7.0 && near.along < lane.line.length() - 14.0;
                (fits && inside).then_some((i, near.along, aside))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// A parked car drives off, if nobody is coming.
    fn leave(&mut self, spot: u32, spots: &mut Spots) -> bool {
        if !spots.is_free_ahead(spot) {
            return false;
        }
        let pose = spots.all[spot as usize];
        let Some((lane, s, aside)) = self.lane_beside(&pose) else {
            return false;
        };
        let busy = self.cars.iter().any(|c| {
            let gap = c.s - s;
            c.lane == lane && gap < 14.0 && gap > -(12.0 + c.speed * 3.0)
        });
        if busy {
            return false;
        }
        let (kind, style) = spots.look(spot);
        self.enter(kind, style, (lane, s), pose, 0.0);
        if let Some(car) = self.cars.last_mut() {
            car.aside = aside;
            car.start_in = 2.0;
        }
        spots.empty(spot);
        true
    }

    /// Somebody already coming down the street decides to park there.
    fn send_to(&mut self, spot: u32, spots: &Spots) -> bool {
        if !spots.is_allowed(spot) || !spots.is_free_behind(spot) {
            return false;
        }
        let pose = spots.all[spot as usize];
        let Some((lane, own, aside)) = self.lane_beside(&pose) else {
            return false;
        };
        // One at a time: whoever is still on the way needs the room around.
        let parks = |c: &Car| {
            let errand = c.errand.filter(|e| matches!(e.why, Why::Park(_)));
            errand.is_some_and(|e| e.lane == lane && (e.s - own).abs() < 18.0)
        };
        if self.cars.iter().any(parks) {
            return false;
        }
        // Whoever stands ahead may have stopped short of their own place.
        let ahead = spots.ahead(spot).filter(|a| spots.is_taken(*a));
        let bumper = ahead.and_then(|a| {
            let near = self.net.lanes[lane as usize]
                .line
                .nearest(spots.all[a as usize].front, 0.0)?;
            Some(near.along - KINDS[spots.look(a).0].tail_m - 0.95 - 0.7)
        });
        let s = bumper.map_or(own, |b| own.min(b));
        if s < own - 2.0 {
            return false;
        }
        let taker = self.cars.iter_mut().find(|c| {
            let small =
                !c.kind().bus && c.kind != PATROL && c.kind().tail_m < 3.6 && c.racer.is_none();
            let room = s - c.s;
            let free = c.errand.is_none() && c.leaving.is_none() && c.doing == Doing::Driving;
            small && free && c.lane == lane && room > 16.0 + c.speed * c.speed / 2.4
        });
        let Some(car) = taker else {
            return false;
        };
        car.errand = Some(Errand {
            lane,
            s,
            aside,
            left_s: 0.8,
            why: Why::Park(spot),
        });
        true
    }

    fn blink(&self, car: &Car) -> i8 {
        if car.racer.as_ref().is_some_and(|r| r.called) {
            return 2;
        }
        if let Some(errand) = car.errand.filter(|e| e.lane == car.lane) {
            let near = errand.s - car.s < 34.0;
            let there = errand.s - car.s < 2.0;
            match errand.why {
                Why::Drop if there => return 2,
                _ if near => return 1,
                _ => {}
            }
        }
        let across = car.aside - car.keep;
        if across.abs() > 0.7 && !car.gives_way && car.temper.signals() {
            return if across > 0.0 { -1 } else { 1 };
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

/// Where in a lane a car wants to be, m to the right of the middle.
fn keeps_to(lane: &Lane, car: &Car) -> f32 {
    let side = if lane.opens < 0.0 {
        lane.left_m
    } else {
        lane.width_m * 0.5
    };
    let spare = side - car.kind().half_width_m - EDGE_M;
    let part = if car.open_s > 0.0 { 1.0 } else { OPEN_CRUISING };
    lane.opens * spare.clamp(0.0, OPEN_M) * part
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
        car.leaving = None;
    }
    let errand = car.errand.filter(|e| e.lane == car.lane);
    let keep_to = match errand {
        Some(e) if e.s - car.s < e.pulls_over() => e.aside,
        _ => car.keep,
    };
    let left = keep_to - car.aside;
    // Eases in, so that the back is in line soon after the front.
    let slant = SIDEWAYS.min(0.05 + left.abs() * EASES);
    let most = (step * slant).min(dt * SIDEWAYS_MPS * car.temper.swerve);
    if !car.slide(dt) {
        car.aside += left.clamp(-most, most);
    }
    if car.aside.abs() < IN_BOTH_M {
        car.leaving = None;
    }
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
    use crate::lanes::tests::{cross, phase, street};
    use dc_world::Right;

    const FAR: Body = Body {
        at: [0.0, 0.0, 60.0],
        heading: [0.0, 1.0],
        speed: 0.0,
        slide: 0.0,
        turn: 0.0,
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
    fn whoever_has_the_stop_sign_lets_the_other_street_go_first() {
        // Both streets are alike, so only the shared rule tells them apart.
        let mut traffic = Traffic::new(&cross(), &[], settings(0));
        let mut ways = Vec::new();
        for right in [Right::Stop, Right::First] {
            let lanes = &traffic.net.lanes;
            let straight = |t: &u32| lanes[*t as usize].straight > 0.99;
            let ahead = |l: &Lane| l.next.iter().copied().find(straight);
            let found = (0u32..).zip(lanes).find_map(|(i, l)| {
                let own = !l.turn && l.right == right;
                own.then(|| ahead(l)).flatten().map(|turn| (i, turn))
            });
            ways.extend(found);
        }
        let [stop, first] = ways[..] else {
            panic!("{ways:?}");
        };
        for (lane, turn) in [stop, first] {
            let line = &traffic.net.lanes[lane as usize].line;
            let s = line.length() - 9.0;
            let (front, rear) = (line.at(s), line.at(s - 2.5));
            traffic.enter(0, 0, (lane, s), Pose { front, rear }, 6.0);
            if let Some(car) = traffic.cars.last_mut() {
                car.route = VecDeque::from([turn]);
            }
        }
        let nobody = HashMap::new();
        assert!(!traffic.claim(0, stop.1, (stop.0, 0.0), &[stop.1], 9.0, &nobody));
        assert!(traffic.claim(1, first.1, (first.0, 0.0), &[first.1], 9.0, &nobody));
        // Once the other is over, or stands, the way is free.
        traffic.cars[1].claims.clear();
        traffic.cars[1].speed = 0.0;
        assert!(traffic.claim(0, stop.1, (stop.0, 0.0), &[stop.1], 9.0, &nobody));
    }

    fn racer() -> crate::Racer {
        crate::Racer {
            kind: 0,
            launch_mps2: 6.0,
            power_wkg: 90.0,
            top_mps: 55.0,
            gears_mps: vec![14.0, 24.0, 35.0, 46.0, 58.0],
            idle_rpm: 900.0,
            redline_rpm: 7000.0,
        }
    }

    /// One racer waits for the player in front of a crash that closes the street, and
    /// another comes from behind. Tells how far before the place beside the first one
    /// the second one stops, m.
    fn stops_before_the_place(keeps_it: bool) -> f32 {
        let ends = [[-200.0, 0.0], [200.0, 0.0]];
        let graph = StreetGraph {
            streets: vec![street(StreetClass::Secondary, 7.0, true, [0, 1], ends)],
        };
        let mut traffic = Traffic::new(&graph, &[], settings(0));
        traffic.set_racers(vec![racer(), racer()], 0);
        let mut put = |lane: u32, s: f32, speed: f32| {
            let line = &traffic.net.lanes[lane as usize].line;
            let (front, rear) = (line.at(s), line.at(s - 2.5));
            traffic.enter(0, 0, (lane, s), Pose { front, rear }, speed)
        };
        let crash = [put(0, 212.0, 0.0), put(1, 212.0, 0.0)];
        let waits = put(0, 200.0, 0.0);
        let comes = put(1, 120.0, 14.0);
        for id in crash {
            traffic.loosen(id);
        }
        traffic.sit_at_the_wheel(waits, 0);
        traffic.sit_at_the_wheel(comes, 1);
        traffic.call(waits, true);
        let place = traffic.net.lanes[1].line.at(199.0);
        traffic.save_place(keeps_it.then_some(place));
        run(&mut traffic, 20.0, &bystander(), |_| ());
        let stopped = traffic.cars.iter().find(|c| c.id == comes);
        let stopped = stopped.filter(|c| c.speed < 0.1).map(|c| c.front);
        stopped.map_or(f32::NAN, |front| place[0] - front[0])
    }

    #[test]
    fn a_racer_leaves_the_place_beside_another_free_too() {
        let [taken, kept] = [false, true].map(stops_before_the_place);
        assert!(taken < 2.0, "nobody would have been in the way: {taken}");
        assert!((SAVED_M..SAVED_M + 6.0).contains(&kept), "{kept}");
    }

    #[test]
    fn behind_one_who_was_called_nobody_keeps_the_junction() {
        let mut traffic = Traffic::new(&cross(), &[], settings(0));
        traffic.set_racers(vec![racer()], 1);
        let lanes = &traffic.net.lanes;
        let straight = |t: &u32| lanes[*t as usize].straight > 0.99;
        let ahead = |l: &Lane| l.next.iter().copied().find(straight);
        let found = (0u32..).zip(lanes).find_map(|(i, l)| {
            let turn = ahead(l).filter(|_| !l.turn && l.right == Right::First)?;
            Some((i, turn))
        });
        let Some((lane, turn)) = found else {
            panic!("no street with the right of way");
        };
        let line = &traffic.net.lanes[lane as usize].line;
        let places = [1.5, 8.0].map(|left| {
            let s = line.length() - left;
            let (front, rear) = (line.at(s), line.at(s - 2.5));
            (s, Pose { front, rear })
        });
        for (s, pose) in places {
            traffic.enter(0, 0, (lane, s), pose, 0.0);
        }
        let first = traffic.cars[0].id;
        traffic.sit_at_the_wheel(first, 0);
        traffic.call(first, true);
        for car in &mut traffic.cars {
            car.route = VecDeque::from([turn]);
        }
        let queue = HashMap::from([(lane, vec![(places[1].0, 1), (places[0].0, 0)])]);
        let behind = (lane, places[1].0);
        assert!(!traffic.claim(1, turn, behind, &[turn], 8.0, &queue));
        assert!(traffic.cars[1].claims.is_empty());
    }

    #[test]
    fn red_holds_the_queue_and_green_lets_it_go() {
        let light = Light {
            at: [-9.0, 0.0, 4.0],
            facing: [-1.0, 0.0],
            phase: phase(false),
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
                    let red = phase(false).signal(t.clock(), false) == Signal::Stop;
                    crossed[usize::from(red)] += 1;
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
            slide: 0.0,
            turn: 0.0,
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
            slide: 0.0,
            turn: 0.0,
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
        // To one side or the other, whichever leaves the gap between two lanes.
        let mut furthest = 0.0_f32;
        for _ in 0..60 * 5 {
            let Some(now) = traffic.cars().find(|c| c.id == car.id) else {
                break;
            };
            let siren = Body {
                at: [now.pose.front[0] - 25.0, 0.0, lane],
                heading: [1.0, 0.0],
                speed: 20.0,
                slide: 0.0,
                turn: 0.0,
            };
            traffic.make_way_for(std::iter::once(siren));
            traffic.update(1.0 / 60.0, &away);
            furthest = furthest.max((now.pose.front[2] - lane).abs());
        }
        assert!(furthest > 0.3, "{furthest}");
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
            slide: 0.0,
            turn: 0.0,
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

    /// Three lanes one way, 900 m long.
    fn avenue() -> StreetGraph {
        let piece = |nodes, ends| street(StreetClass::Primary, 10.5, true, nodes, ends);
        StreetGraph {
            streets: vec![
                piece([0, 1], [[-450.0, 0.0], [-150.0, 0.0]]),
                piece([1, 2], [[-150.0, 0.0], [150.0, 0.0]]),
                piece([2, 3], [[150.0, 0.0], [450.0, 0.0]]),
            ],
        }
    }

    fn nobody_touches(t: &Traffic) {
        // Whoever touches does so for longer than a tenth of a second.
        if !((t.clock() * 60.0).round() as u64).is_multiple_of(6) {
            return;
        }
        let cars: Vec<CarView> = t.cars().collect();
        for (i, a) in cars.iter().enumerate() {
            for b in &cars[i + 1..] {
                let (own, other) = (t.explain(a.id), t.explain(b.id));
                assert!(
                    !overlap(a, b),
                    "at {:.1} s: {a:?} {b:?}\n{own}\n{other}",
                    t.clock()
                );
            }
        }
    }

    #[test]
    fn whoever_is_in_a_hurry_changes_lanes_and_touches_nobody() {
        let wide = Settings {
            reach_m: 420.0,
            spacing_m: 30.0,
            ..settings(60)
        };
        let mut traffic = Traffic::new(&avenue(), &[], wide);
        let mut lanes: HashMap<u32, f32> = HashMap::new();
        let (mut changes, mut fastest, mut slowest) = (0, 0.0_f32, f32::INFINITY);
        run(&mut traffic, 150.0, &bystander(), |t| {
            nobody_touches(t);
            for car in t.cars() {
                let z = car.pose.front[2];
                let old = lanes.entry(car.id).or_insert(z);
                if (z - *old).abs() > 2.6 {
                    (changes, *old) = (changes + 1, z);
                }
                fastest = fastest.max(car.speed);
                if car.blink == 0 && !car.braking {
                    slowest = slowest.min(car.speed);
                }
            }
        });
        assert!(changes > 25, "{changes} changes");
        assert!(fastest > slowest * 1.25, "{slowest}..{fastest}");
    }

    #[test]
    fn a_horn_behind_sends_the_driver_to_another_lane() {
        let wide = Settings {
            reach_m: 420.0,
            spacing_m: 60.0,
            ..settings(26)
        };
        let moved = |honks: bool, seed: u64| {
            let mut traffic = Traffic::new(&avenue(), &[], Settings { seed, ..wide });
            run(&mut traffic, 40.0, &bystander(), |_| {});
            let mut changed = 0;
            for _ in 0..40 {
                let Some(car) = traffic.cars().find(|c| {
                    c.pose.front[0].abs() < 60.0
                        && c.speed > 4.0
                        && c.aside_m.abs() < 0.1
                        && c.blink == 0
                        && matches!(c.manner, Manner::Usual | Manner::Careful)
                        && !KINDS[c.kind].bus
                }) else {
                    run(&mut traffic, 0.5, &bystander(), |_| {});
                    continue;
                };
                if honks {
                    let heading = car.pose.heading();
                    let back = |k: usize| car.pose.rear[k] - 9.0 * heading[k / 2];
                    let behind = Body {
                        at: [back(0), car.pose.rear[1], back(2)],
                        heading,
                        ..FAR
                    };
                    assert_eq!(traffic.urge(&behind), None);
                }
                run(&mut traffic, 1.5, &bystander(), nobody_touches);
                let after = traffic.cars().find(|c| c.id == car.id);
                changed += i32::from(
                    after.is_some_and(|c| (c.pose.front[2] - car.pose.front[2]).abs() > 0.4),
                );
            }
            changed
        };
        // Three days, as whether there is a gap to go to is a matter of luck.
        let [alone, pushed]: [i32; 2] =
            [false, true].map(|honks| (1..4).map(|seed| moved(honks, seed)).sum());
        assert!(
            pushed >= alone + 20,
            "{alone} without a horn, {pushed} with it"
        );
    }

    #[test]
    fn buses_call_at_their_stop_and_cars_let_people_out() {
        // On the kerb to the right of who heads east.
        let places = Places {
            bus_stops: vec![[40.0, 0.0, 6.2]],
            lively: Vec::new(),
            ..Places::default()
        };
        let wide = Settings {
            reach_m: 420.0,
            spacing_m: 26.0,
            ..settings(70)
        };
        let mut traffic = Traffic::new(&avenue(), &[], wide).with_places(&places);
        let mut waits: HashMap<u32, f32> = HashMap::new();
        let mut hazards = std::collections::HashSet::new();
        run(&mut traffic, 240.0, &bystander(), |t| {
            nobody_touches(t);
            for car in t.cars() {
                let there = (car.pose.front[0] - 40.0).abs() < 2.5;
                if KINDS[car.kind].bus && there && car.speed < 0.1 {
                    *waits.entry(car.id).or_default() += 1.0 / 60.0;
                }
                if car.blink == 2 {
                    assert!(car.speed < 3.0, "{car:?}");
                    hazards.insert(car.id);
                }
            }
        });
        let served = waits.values().filter(|s| (4.0..30.0).contains(*s)).count();
        assert!(served > 1, "{waits:?}");
        assert!(hazards.len() > 2, "{} let somebody out", hazards.len());
    }

    #[test]
    fn cars_leave_their_places_and_others_take_them() {
        let quiet = |nodes, ends| street(StreetClass::Tertiary, 9.6, false, nodes, ends);
        let graph = StreetGraph {
            streets: vec![
                quiet([0, 1], [[-300.0, 0.0], [0.0, 0.0]]),
                quiet([1, 2], [[0.0, 0.0], [300.0, 0.0]]),
            ],
        };
        let mut spots = Spots::build(&graph, &[]);
        spots.settle(|_| 0.6, None, |_| false);
        let before = spots.near([0.0; 3], 400.0).len();
        assert!(before > 60, "{before}");
        let mut traffic = Traffic::new(&graph, &[], settings(16));
        let (mut left, mut came) = (0, 0);
        for tick in 0..60 * 420 {
            for spot in traffic.park_and_leave(1.0 / 60.0, &bystander(), &mut spots, |_| false) {
                if spots.is_taken(spot) {
                    came += 1;
                } else {
                    left += 1;
                }
            }
            traffic.update(1.0 / 60.0, &bystander());
            nobody_touches(&traffic);
            if tick % 6 != 0 {
                continue;
            }
            let parked = spots.near([0.0; 3], 400.0);
            for car in traffic.cars() {
                for spot in &parked {
                    let pose = spots.all[*spot as usize];
                    let there = CarView { pose, ..car };
                    let own = traffic.explain(car.id);
                    assert!(!overlap(&car, &there), "{car:?} {pose:?}\n{own}");
                }
            }
        }
        assert!(left > 5 && came > 2, "{left} left, {came} came");
    }

    #[test]
    fn a_weaver_gets_through_where_a_careful_driver_queues() {
        // The same slow van ahead, on an avenue with room beside it.
        let reach = |manner: Manner| {
            let mut traffic = Traffic::new(&avenue(), &[], settings(2));
            let own = &KINDS[0];
            let lane = (0..traffic.net.lanes.len() as u32)
                .find(|l| {
                    let lane = &traffic.net.lanes[*l as usize];
                    lane.beside[0].is_some() && lane.line.at(0.0)[0] == -150.0
                })
                .unwrap_or_default();
            for (s, manner, speed) in [(30.0, manner, 8.0), (52.0, Manner::Careful, 5.0)] {
                let at = traffic.net.lanes[lane as usize].line.at(s);
                let behind = traffic.net.lanes[lane as usize].line.at(s - own.axles_m);
                let pose = Pose {
                    front: at,
                    rear: behind,
                };
                traffic.enter(0, 0, (lane, s), pose, speed);
                if let Some(car) = traffic.cars.last_mut() {
                    car.temper = Temper::of(manner, &mut Chance::new(5), own);
                }
            }
            if let Some(slow) = traffic.cars.last_mut() {
                slow.temper.pace = 0.4;
            }
            let id = traffic.cars[0].id;
            let (mut aside, mut signal) = (0.0_f32, false);
            run(&mut traffic, 6.0, &bystander(), |t| {
                nobody_touches(t);
                for car in t.cars().filter(|c| c.id == id) {
                    aside = aside.max(car.aside_m.abs());
                    signal |= car.blink != 0;
                }
            });
            (traffic.cars[0].driven, aside > 1.5, signal)
        };
        let (quick, went_around, told) = reach(Manner::Weaver);
        assert!(went_around && !told, "a weaver waited, or signalled");
        let (slow, ..) = reach(Manner::Careful);
        assert!(quick > slow + 15.0, "{quick} {slow}");
    }

    #[test]
    fn the_hour_empties_the_streets_and_the_bars_slow_them_down() {
        let count = |hour| {
            let mut traffic = Traffic::new(&avenue(), &[], settings(60));
            traffic.set_hour(hour, true);
            traffic.update(0.02, &bystander());
            traffic.cars().count()
        };
        assert!(
            count(3.0) * 3 < count(18.0),
            "{} {}",
            count(3.0),
            count(18.0)
        );
        let places = Places {
            bus_stops: Vec::new(),
            lively: (-45..45).map(|k| [k as f32 * 10.0, 0.0]).collect(),
            ..Places::default()
        };
        let speed = |night| {
            let mut traffic = Traffic::new(&avenue(), &[], settings(20)).with_places(&places);
            traffic.set_hour(22.0, night);
            let (mut sum, mut n) = (0.0, 0.0);
            run(&mut traffic, 40.0, &bystander(), |t| {
                for car in t.cars() {
                    (sum, n) = (sum + car.speed, n + 1.0);
                }
            });
            sum / n
        };
        let (day, night) = (speed(false), speed(true));
        assert!(night < day * 0.75, "{day} by day, {night} at night");
    }

    #[test]
    fn with_the_lights_asleep_they_still_give_way() {
        let light = |at, facing, second| Light {
            at,
            facing,
            phase: phase(second),
        };
        let lights = [
            light([-9.0, 0.0, 4.0], [-1.0, 0.0], false),
            light([-4.0, 0.0, -9.0], [0.0, -1.0], true),
        ];
        let mut traffic = Traffic::new(&cross(), &lights, settings(24));
        traffic.set_hour(3.0, true);
        let mut on_red = 0;
        let mut before: HashMap<u32, f32> = HashMap::new();
        run(&mut traffic, 200.0, &bystander(), |t| {
            nobody_touches(t);
            for car in t.cars() {
                let x = car.pose.front[0];
                let east = car.pose.heading()[0] > 0.9 && car.pose.front[2] > 0.0;
                let old = before.insert(car.id, x);
                if east && old.is_some_and(|o| o < -9.0) && x >= -9.0 {
                    let red = phase(false).signal(t.clock(), false) == Signal::Stop;
                    on_red += usize::from(red);
                }
            }
        });
        assert!(on_red > 0, "the lights still hold them");
    }
}
