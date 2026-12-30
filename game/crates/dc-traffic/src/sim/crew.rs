//! Those among the traffic who are out to race: who is on the streets, how they
//! get about and what they do when somebody calls them.

use std::sync::Arc;

use dc_core::weave::{Across, Block, Gap};
use dc_world::{Signal, StreetClass};

use super::{Because, Body, Car, Doing, STUB_M, Traffic};
use crate::chance::Chance;
use crate::geometry::{Point, Pose, direction, distance, dot};
use crate::lanes::{Lane, LaneNet};
use crate::racer::{Racer, RacerView, Revs};
use crate::temper::{Manner, Temper};

/// Between one coming and the next, s, and how long who left stays home.
const COMES_S: [f32; 2] = [4.0, 14.0];
const RESTS_S: f64 = 75.0;
/// Red lights they go through when nobody comes, as a part of all.
const DARES: f32 = 0.5;
/// A light is thought about from this far, m.
const LIGHT_M: f32 = 60.0;
/// They hurry along for a while and then flat out, s, at these parts of their
/// pace. Without the pedal down nobody would know what they drive.
const CALM_S: [f32; 2] = [3.0, 8.0];
const BURST_S: [f32; 2] = [4.0, 9.0];
const CALM_PACE: f32 = 0.72;
/// Corners are not for bursts: the most of the usual pace in a turn.
const TURN_PACE: f32 = 1.35;
/// Further than this from the player they turn back, m.
const LEASH_M: f32 = 90.0;
/// Room to stop in when called, up to the next junction, m.
const STAND_M: f32 = 16.0;
/// A course needs this much street after its end, m, and gives up after so many
/// stretches.
const RUN_OFF_M: f32 = 150.0;
const MOST_STRETCHES: usize = 80;
/// Beyond this far nobody matters to who threads the traffic, m, and behind who
/// stands this much is kept, m.
const MATTERS_M: f32 = 75.0;
const GET_OUT_M: f32 = 3.6;
/// Kept from the kerb and from who comes the other way, m.
const SHY_M: f32 = 0.35;

/// Stands for the room inside a junction until both its sides are known.
const INSIDE: [f32; 2] = [-1.0; 2];

/// The racers there are, and who is out.
#[derive(Debug, Default)]
pub(super) struct Crew {
    all: Vec<Arc<Racer>>,
    /// Never more of them out at once.
    most: usize,
    next_at: f64,
    /// Until when each one stays home.
    home: Vec<f64>,
}

/// What a car has when somebody who races drives it.
#[derive(Debug, Clone)]
pub(super) struct Wheelman {
    pub who: usize,
    pub called: bool,
    sheet: Arc<Racer>,
    revs: Revs,
    /// The last lane with a red light, and whether it goes through.
    dare: Option<(u32, bool)>,
    pace: f32,
    bursts: bool,
    mood_s: f32,
    /// Waits where everybody can hear.
    shows: bool,
    /// Where across the lane it goes, m to the right of its middle.
    pub across: Across,
}

impl Wheelman {
    pub fn explain(&self, aside: f32) -> String {
        let (aim, dare) = (self.across.aim, self.dare);
        format!(", racing at {aside:.1} for {aim:.1}, dares {dare:?}")
    }

    pub fn view(&self) -> RacerView {
        RacerView {
            who: self.who,
            rpm: self.revs.rpm,
            gear: self.revs.gear as i32,
            shifting: self.revs.shift_s > 0.0,
            throttle: self.revs.throttle,
            pops: self.revs.pops,
            called: self.called,
        }
    }
}

/// A way to race along: the line, how much room there is on each side of it and
/// where the road goes on after the finish.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub points: Vec<Point>,
    /// From the line to the last place for the middle of a car, m: left, right,
    /// one for each point.
    pub room_m: Vec<[f32; 2]>,
    /// Where the finish is, along the line, m. The rest is to slow down in.
    pub length_m: f32,
}

impl Car {
    /// Goes through the red light at the end of `lane` if nobody comes.
    pub(super) fn dares(&self, lane: u32) -> bool {
        self.racer
            .as_ref()
            .is_some_and(|r| r.dare == Some((lane, true)) && !r.called)
    }

    /// Slows down where it is because somebody called.
    pub(super) fn pulls_up(&self, net: &LaneNet) -> bool {
        let lane = &net.lanes[self.lane as usize];
        self.racer.as_ref().is_some_and(|r| r.called)
            && !lane.turn
            && lane.line.length() - self.s > STAND_M
    }

    /// Slides across the lane for `dt`, for who threads the traffic. False for the
    /// rest.
    pub(super) fn slide(&mut self, dt: f32) -> bool {
        let speed = self.speed;
        let Some(racer) = &mut self.racer else {
            return false;
        };
        racer.across.at = self.aside;
        racer.across.slide(speed, dt);
        self.aside = racer.across.at;
        true
    }

    /// The engine follows what the car did in the last `dt`.
    pub(super) fn rev(&mut self, dt: f32, chance: &mut Chance) {
        let Some(racer) = &mut self.racer else {
            return;
        };
        let driving = self.doing == Doing::Driving;
        let most = racer.sheet.pull(self.speed).max(0.2);
        // Even at a steady speed the pedal is not up.
        let pedal = if !driving || self.push < -0.3 || self.speed < 0.3 && self.push <= 0.0 {
            0.0
        } else {
            (self.push / most).clamp(0.12, 1.0)
        };
        let shows = racer.shows && driving;
        let sheet = racer.sheet.clone();
        racer
            .revs
            .update(dt, &sheet, self.speed, pedal, shows, chance);
    }

    /// How much more a racer likes to go on by a lane: they stay on the big
    /// streets, around the player.
    pub(super) fn fancies(&self, exit: Option<&Lane>, player: Option<Point>) -> f32 {
        let (Some(_), Some(exit)) = (&self.racer, exit) else {
            return 1.0;
        };
        let wide = if exit.class <= StreetClass::Secondary {
            4.0
        } else {
            0.25
        };
        let back = player.map_or(1.0, |player| {
            let from = exit.line.at(0.0);
            let there = dot(exit.line.heading(0.0), direction(from, player));
            if distance(from, player) > LEASH_M && there > 0.2 {
                5.0
            } else {
                1.0
            }
        });
        wide * back
    }
}

/// Across a junction there is the room that both sides of it have.
fn bridge_junctions(room: &mut [[f32; 2]]) {
    let mut before = [0.0; 2];
    for k in 0..room.len() {
        if room[k] != INSIDE {
            before = room[k];
            continue;
        }
        let after = room[k..].iter().find(|r| **r != INSIDE).copied();
        let after = after.unwrap_or(before);
        room[k] = [before[0].min(after[0]), before[1].min(after[1])];
    }
}

impl Traffic {
    /// Who races in these streets, and how many of them may be out at once.
    pub fn set_racers(&mut self, all: Vec<Racer>, most: usize) {
        self.crew.home = vec![0.0; all.len()];
        self.crew.all = all.into_iter().map(Arc::new).collect();
        self.crew.most = most;
        self.crew.next_at = self.clock;
        self.cars.retain(|c| c.racer.is_none());
    }

    /// Changes how many of them may be out at once. Who is out stays.
    pub fn set_most_racers(&mut self, most: usize) {
        self.crew.most = most;
    }

    /// Cars that race and are driven somewhere else: the others mind them and make
    /// way, as they do for the player.
    pub fn watch_rivals(&mut self, rivals: impl Iterator<Item = Body>) {
        self.rivals.clear();
        self.rivals.extend(rivals);
    }

    /// Stays home for `rest_s`: they raced enough.
    pub fn rest(&mut self, who: usize, rest_s: f32) {
        if let Some(home) = self.crew.home.get_mut(who) {
            *home = self.clock + f64::from(rest_s);
        }
    }

    /// Asks a racer to stop and wait, or lets them go on.
    pub fn call(&mut self, id: u32, on: bool) -> bool {
        let car = self.cars.iter_mut().find(|c| c.id == id);
        let racer = car.and_then(|c| c.racer.as_mut());
        if let Some(racer) = racer {
            racer.called = on;
            return true;
        }
        false
    }

    /// Puts a racer who was racing back among the others, where a lane goes their
    /// way and there is room.
    pub fn take_in(&mut self, who: usize, pose: Pose, speed: f32) -> Option<u32> {
        let kind = self.crew.all.get(who)?.kind;
        let id = self.enter(kind, 0, (0, 0.0), pose, speed);
        self.loosen(id);
        self.place(id, pose, speed);
        if self.rejoin(id).is_none() {
            self.take_out(id);
            return None;
        }
        self.sit_at_the_wheel(id, who);
        let i = self.cars.iter().position(|c| c.id == id)?;
        self.cars[i].speed = speed;
        Some(id)
    }

    pub(super) fn bring_racers(&mut self, player: &Body, total: f32) {
        let out = self.cars.iter().filter(|c| c.racer.is_some()).count();
        let crowd = out + self.rivals.len();
        if self.settings.most == 0
            || crowd >= self.crew.most
            || self.clock < self.crew.next_at
            || self.around.is_empty()
        {
            return;
        }
        let absent: Vec<usize> = (0..self.crew.all.len())
            .filter(|who| self.crew.home[*who] <= self.clock)
            .filter(|who| {
                let is = |c: &Car| c.racer.as_ref().is_some_and(|r| r.who == *who);
                !self.cars.iter().any(is)
            })
            .collect();
        if absent.is_empty() {
            return;
        }
        // Somewhere wide, on the way to the player.
        let pick = self.chance.share() * total;
        let found = self.around.partition_point(|(_, sum)| *sum < pick);
        let Some((index, _)) = self.around.get(found).copied() else {
            return;
        };
        let lane = &self.net.lanes[index as usize];
        let middle = lane.line.length() * 0.5;
        let comes = dot(
            lane.line.heading(middle),
            direction(lane.line.at(middle), player.at),
        );
        if lane.class > StreetClass::Secondary || comes < 0.3 || self.reserved(index) {
            return;
        }
        let who = absent[(self.chance.next() % absent.len() as u64) as usize];
        let kind = self.crew.all[who].kind;
        if let Some(id) = self.arrive_on(player, index, kind) {
            self.sit_at_the_wheel(id, who);
            let wait = self.chance.between(COMES_S[0], COMES_S[1]);
            self.crew.next_at = self.clock + f64::from(wait);
        }
    }

    fn sit_at_the_wheel(&mut self, id: u32, who: usize) {
        let sheet = self.crew.all[who].clone();
        let Some(i) = self.cars.iter().position(|c| c.id == id) else {
            return;
        };
        let kind = &crate::kinds::KINDS[sheet.kind];
        let temper = Temper::of(Manner::Racer, &mut self.chance, kind);
        self.crew.home[who] = self.clock + RESTS_S;
        let car = &mut self.cars[i];
        car.temper = temper;
        car.racer = Some(Box::new(Wheelman {
            who,
            called: false,
            revs: Revs::new(&sheet),
            sheet,
            dare: None,
            pace: temper.pace,
            bursts: false,
            mood_s: 1.0,
            shows: false,
            across: Across {
                at: 0.0,
                side: 0.0,
                aim: 0.0,
            },
        }));
    }

    /// What a racer decides before looking at the road: how hard to go and what to
    /// do about the light ahead.
    pub(super) fn make_up_mind(&mut self, i: usize, passed: f32, _player: &Body) {
        let car = &self.cars[i];
        let Some(racer) = &car.racer else {
            return;
        };
        let path = std::iter::once(car.lane).chain(car.route.iter().copied());
        let mut start = -car.s;
        let mut red = None;
        let mut turning = false;
        for index in path {
            let lane = &self.net.lanes[index as usize];
            if start > LIGHT_M {
                break;
            }
            turning |= lane.turn && lane.straight < 0.8 && start < 30.0;
            let stops = |(at, phase): &(f32, dc_world::Phase)| {
                start + at > 0.0
                    && lane.line.length() >= STUB_M
                    && phase.signal(self.clock, self.late()) == Signal::Stop
            };
            if red.is_none() && lane.stops.iter().any(stops) {
                red = Some(index);
            }
            start += lane.line.length();
        }
        let known = racer.dare.map(|(lane, _)| lane);
        let dare = match red {
            Some(lane) if known == Some(lane) => racer.dare,
            Some(lane) => Some((lane, self.chance.share() < DARES)),
            None => None,
        };
        let over = racer.mood_s <= passed;
        let bursts = racer.bursts != over;
        let lasts = if bursts { BURST_S } else { CALM_S };
        let mood_s = if over {
            self.chance.between(lasts[0], lasts[1])
        } else {
            racer.mood_s - passed
        };
        let car = &mut self.cars[i];
        let Some(racer) = &mut car.racer else {
            return;
        };
        (racer.dare, racer.bursts, racer.mood_s) = (dare, bursts, mood_s);
        racer.shows = car.speed < 0.5;
        let pace = racer.pace * if bursts { 1.0 } else { CALM_PACE };
        car.temper.pace = if turning { pace.min(TURN_PACE) } else { pace };
        // Off the line nobody holds back.
        let part = if bursts || car.speed < 9.0 { 1.0 } else { 0.55 };
        car.temper.pull = (racer.sheet.pull(car.speed) * part).max(0.6);
    }

    /// Those who race, as the others see them.
    pub(super) fn racing(&self) -> impl Iterator<Item = Body> + '_ {
        let racing = self.cars.iter().filter(|c| c.racer.is_some());
        racing.map(|c| Body {
            at: c.pose().middle(),
            heading: c.pose().heading(),
            speed: c.speed,
        })
    }

    /// The best way between the others for a racer, in the frame of the lane: the one
    /// free for longest.
    pub(super) fn thread(&self, i: usize, player: &Body) -> Option<Gap> {
        let car = &self.cars[i];
        let racer = car.racer.as_ref()?;
        let lane = &self.net.lanes[car.lane as usize];
        if lane.turn {
            return Some(Gap {
                aim: 0.0,
                closed_by: None,
            });
        }
        let kind = car.kind();
        let own = [(kind.nose_m + kind.tail_m) * 0.5, kind.half_width_m];
        // Its middle, along the lane.
        let from = car.s + (kind.nose_m - kind.tail_m) * 0.5;
        let blocks = self.blocks(i, player, from);
        let room = self.room_beside(car.lane, kind.half_width_m);
        let across = Across {
            at: car.aside,
            ..racer.across
        };
        Some(across.way_through(car.speed, own, room, &blocks))
    }

    /// Everybody near a racer, along its lane, from `from` on.
    fn blocks(&self, i: usize, player: &Body, from: f32) -> Vec<Block> {
        let car = &self.cars[i];
        let line = &self.net.lanes[car.lane as usize].line;
        let long = line.length();
        let mut out = Vec::new();
        let mut add = |at: Point, half: [f32; 2], heading: [f32; 2], speed: f32| {
            let Some(near) = line.nearest(at, 0.0) else {
                return;
            };
            let way = line.heading(near.along);
            let foot = line.at(near.along);
            let gap = [at[0] - foot[0], at[2] - foot[2]];
            // Past the end of the lane it goes on straight.
            let beyond = if near.along < 0.1 || near.along > long - 0.1 {
                dot(gap, way)
            } else {
                0.0
            };
            let along = dot(heading, way);
            let right = crate::geometry::right(way);
            let across = 1.0 - along * along;
            if (at[1] - foot[1]).abs() > 3.0 {
                return;
            }
            out.push(Block {
                at: [
                    near.along + beyond - from,
                    dot(gap, crate::geometry::right(way)),
                ],
                half: [
                    half[0] * along.abs() + half[1] * across,
                    half[1] * along.abs() + half[0] * across,
                ],
                going: [along, dot(heading, right)].map(|part| part * speed),
            });
        };
        for (j, other) in self.cars.iter().enumerate() {
            if j == i || distance(other.front, car.front) > MATTERS_M {
                continue;
            }
            let (kind, pose) = (other.kind(), other.pose());
            let way = pose.heading();
            let back = (kind.nose_m - kind.tail_m) * 0.5;
            let middle = [
                other.front[0] + way[0] * back,
                other.front[1],
                other.front[2] + way[1] * back,
            ];
            let half = [(kind.nose_m + kind.tail_m) * 0.5, kind.half_width_m];
            add(middle, half, way, other.speed);
        }
        for body in std::iter::once(player)
            .chain(&self.sirens)
            .chain(&self.rivals)
        {
            if distance(body.at, car.front) < MATTERS_M {
                add(body.at, [2.0, 0.85], body.heading, body.speed);
            }
        }
        out
    }

    /// Whoever threads the queues belongs to the lane it is over.
    pub(super) fn settle_lane(&mut self, i: usize) {
        let car = &self.cars[i];
        let lane = &self.net.lanes[car.lane as usize];
        if car.racer.is_none() || lane.turn {
            return;
        }
        let side = usize::from(car.aside < 0.0);
        let Some(beside) = lane.beside[side] else {
            return;
        };
        let next = &self.net.lanes[beside as usize];
        let half = (lane.width_m + next.width_m) * 0.25;
        if car.aside.abs() < half + 0.35 {
            return;
        }
        let Some(near) = next.line.nearest(car.front, 0.0) else {
            return;
        };
        let at = next.line.at(near.along);
        let way = crate::geometry::right(next.line.heading(near.along));
        let aside = dot([car.front[0] - at[0], car.front[2] - at[2]], way);
        let car = &mut self.cars[i];
        let moved = aside - car.aside;
        (car.lane, car.s, car.aside) = (beside, near.along, aside);
        car.route.clear();
        car.claims.retain(|c| c.past.is_some());
        if let Some(racer) = &mut car.racer {
            racer.across.aim += moved;
        }
    }

    /// A hurdle of the kind `plan` knows, for the way through a racer found.
    pub(super) fn take_gap(&mut self, i: usize, gap: &Gap) -> Option<(f32, f32, Because)> {
        if let Some(racer) = &mut self.cars[i].racer {
            racer.across.aim = gap.aim;
        }
        gap.closed_by.map(|(room, speed)| {
            // Behind somebody who stands, leaves room to get out.
            let back = if speed < 1.0 { GET_OUT_M } else { 0.2 };
            (room - back, speed.max(0.0), Because::Car)
        })
    }

    /// A way to race along from where a racer is, at least `length_m` long to the
    /// finish: straight on, and by the big streets. `None` where the road ends
    /// before that.
    pub fn course(&self, id: u32, length_m: f32) -> Option<Course> {
        let car = self.cars.iter().find(|c| c.id == id)?;
        let mut index = car.lane;
        let mut from = car.s;
        let mut out = Course {
            points: Vec::new(),
            room_m: Vec::new(),
            length_m,
        };
        let mut gone = 0.0;
        for _ in 0..MOST_STRETCHES {
            let lane = &self.net.lanes[index as usize];
            let room = self.room_beside(index, car.kind().half_width_m);
            let long = lane.line.length();
            let mut stretch = lane.line.stretch(from.min(long - 0.1), long, 0.0);
            if !out.points.is_empty() {
                stretch.remove(0);
            }
            out.room_m.extend(std::iter::repeat_n(room, stretch.len()));
            out.points.extend(stretch);
            gone += long - from;
            from = 0.0;
            if gone > length_m + RUN_OFF_M {
                bridge_junctions(&mut out.room_m);
                return Some(out);
            }
            index = self.straight_on(index)?;
        }
        None
    }

    fn straight_on(&self, index: u32) -> Option<u32> {
        let lane = &self.net.lanes[index as usize];
        let worth = |l: &&u32| {
            let next = &self.net.lanes[**l as usize];
            let exit = if next.turn {
                &self.net.lanes[*next.next.first()? as usize]
            } else {
                next
            };
            if exit.class > StreetClass::Tertiary {
                return None;
            }
            Some(next.straight + if exit.class <= lane.class { 0.4 } else { 0.0 })
        };
        lane.next
            .iter()
            .filter_map(|l| worth(&l).map(|w| (w, *l)))
            .filter(|(w, _)| *w > 0.55)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, l)| l)
    }

    /// Room for the middle of a car on the left and on the right of a lane, over the
    /// others that go the same way, m.
    fn room_beside(&self, index: u32, half_width_m: f32) -> [f32; 2] {
        let lanes = &self.net.lanes;
        let reach = |side: usize| {
            let mut at = index as usize;
            let mut gone = 0.0;
            while let Some(next) = lanes[at].beside[side] {
                let next = next as usize;
                gone += (lanes[at].width_m + lanes[next].width_m) * 0.5;
                at = next;
            }
            let edge = if side == 0 {
                lanes[at].width_m * 0.5
            } else {
                lanes[at].left_m
            };
            (gone + edge - half_width_m - SHY_M).max(0.0)
        };
        if lanes[index as usize].turn {
            // Inside a junction the lanes are not beside each other.
            return INSIDE;
        }
        [reach(1), reach(0)]
    }
}
