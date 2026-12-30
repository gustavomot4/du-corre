//! `DcPolice`: gives `dc_police` its eyes and its cars.
//!
//! Patrols are ordinary traffic until one of them has seen enough. Then it
//! becomes a `DcCar` with a `Chaser` at the wheel, and calls the others on the
//! radio: every patrol the player goes past from then on joins in, those nearby
//! are sent, and more come from streets the player is not looking at. Others
//! close a street further on, or stand by the ways out of a search. This node
//! casts the rays that tell who sees whom and what is in the way, works out the
//! ways through the streets and tells the scene what happened; the scene owns the
//! cars, the lights and the words.

use dc_core::frame::Vec3;
use dc_police::{
    Barrier, Cordon, Doings, FEELER_RAD, FEELERS, Force, Hunter, News, Offence, Phase, Posts,
    Pursuit, Quarry, Role, Scene, Trail, share_out, way_to,
};
use dc_world::Chokepoint;
use godot::classes::node::ProcessMode;
use godot::classes::{
    INode3D, Node3D, PhysicsDirectSpaceState3D, PhysicsRayQueryParameters3D, RigidBody3D,
};
use godot::prelude::*;

use crate::car::{DcCar, to_core, to_godot};
use crate::traffic::{CARS_LAYER, DcTraffic, GROUND_LAYER};
use crate::world::DcWorld;

/// Physics steps between two looks around, two rounds of feelers and two plans.
const LOOK_TICKS: u32 = 6;
const FEEL_TICKS: u32 = 4;
const PLAN_TICKS: u32 = 48;
/// How far a patrol notices the player, and a car that is after them, m.
const PATROL_SEES_M: f32 = 95.0;
const UNIT_SEES_M: f32 = 120.0;
/// Behind their back only the noise gives the player away, up to here, m.
const HEARS_M: f32 = 22.0;
const EYES_M: f32 = 1.25;
/// The radio sends patrols that are no further than this, m.
const RADIO_M: f32 = 210.0;
const RADIO_WAY_M: f32 = 480.0;
/// The map shows the patrols up to here, m.
const SHOWN_M: f32 = 330.0;
/// How often the way out of a search is worked out again, s.
const WAY_OUT_S: f32 = 1.5;
/// With the player in sight this near, it goes straight for them, m.
const DIRECT_M: f32 = 80.0;
const AT_THE_DOOR_M: f32 = 9.0;
/// Ground is solid up to about 260 m from the player: further back than this a
/// car has lost them, m, sooner if it also sees nothing.
const LOST_M: f32 = 225.0;
const LOST_UNSEEN_M: f32 = 165.0;
/// And this much further than it once was: on its way in it is far as well.
const FELL_BACK_M: f32 = 25.0;
/// Wedged somewhere for this long, s, it is of no more use than one far away.
const WEDGED_S: f32 = 4.0;
/// Below this it fell off the map: the water of the Tietê is at -102.
const DROWNED_M: f32 = -140.0;
const WEDGED_MPS: f32 = 1.5;
const WEDGED_M: f32 = 25.0;
/// Until the first car after a call joins, s.
const FIRST_S: f32 = 0.8;
const BACKUP_MPS: f32 = 13.0;
/// No police this close to the player, m: time for one from behind.
const ON_THEIR_OWN_M: f32 = 75.0;
/// From behind it comes in this much faster than the player, m/s.
const CLOSING_MPS: f32 = 4.0;
/// Places tried for a car to come from, each time, and how many of those may
/// have no way to the player.
const TRIES: usize = 50;
const TOO_LONG: usize = 4;
const MOST_PASSED_OVER: usize = 48;
/// No other car this close to where it comes in, m.
const ROOM_M: f32 = 8.0;
/// A place at least this far away may be in plain sight, m.
const TOO_FAR_TO_TELL_M: f32 = 165.0;
/// Longest way through the streets worth driving, m.
const WAY_M: f32 = 900.0;
/// A street is closed this many metres of driving ahead of the player, at least
/// this many seconds away and no closer than this in a straight line, m. While
/// the player crawls, m/s, nobody knows which one to close.
const CLOSE_M: (f32, f32) = (95.0, 245.0);
const CLOSE_S: f32 = 4.5;
const CLOSE_AWAY_M: (f32, f32) = (85.0, 235.0);
const CRAWLING_MPS: f32 = 6.0;
/// The best place is this many metres of driving ahead.
const CLOSE_BEST_M: f32 = 170.0;
/// Two closed streets are at least this far apart, m.
const CLOSED_APART_M: f32 = 70.0;
/// Places looked at each time, and until the next try when none will do, s.
const CLOSE_TRIES: usize = 24;
const CLOSE_AGAIN_S: f32 = 1.5;
/// The first one comes this long after there are enough of them, s.
const FIRST_CLOSED_S: f32 = 7.0;
/// Traffic this close to where the cars go is taken off the street, m.
const CLEARED_M: f32 = 9.0;
/// The player is past it, m, or went somewhere else: this much further than it
/// once was, or too long ago, s, and not near, m.
const PAST_M: f32 = 7.0;
const AVOIDED_M: f32 = 45.0;
const STALE_S: f32 = 30.0;
const STALE_M: f32 = 120.0;
/// Pushed this far, m, a car no longer closes anything.
const PUSHED_M: f32 = 2.2;
/// The edge of a search that is watched, m from its middle, and seconds between
/// one car and the next.
const GATES_M: f32 = 165.0;
const GATE_EVERY_S: f32 = 3.0;
/// No closer to the player than this, m.
const GATE_AWAY_M: f32 = 70.0;
/// Once it is over they drive off at this speed, m/s, and are gone when nobody
/// looks, beyond this distance, m, or after this long, s.
const HOME_MPS: f32 = 12.0;
const GONE_M: f32 = 90.0;
const HOME_S: f32 = 45.0;
/// Places to go home to that it picks from.
const HOMES: usize = 8;
/// Feelers start at the front bumper, this far to each side, and this high, m.
const BUMPER_M: Vector3 = Vector3::new(0.72, 0.55, -1.9);
/// And reach this far: at rest, and more per m/s for those that point ahead.
const FEELER_M: f32 = 24.0;
const FEELER_PER_MPS: f32 = 1.6;
/// Anything flatter than this is road, not an obstacle.
const ROAD_UP: f32 = 0.6;
/// Below this a touch is not a crash, m/s.
const TOUCH_MPS: f32 = 0.8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Duty {
    /// Parked out of the world.
    Off,
    Chasing,
    /// Across a street, waiting for the player.
    Blocking,
    /// It is over; on its way out of the picture.
    Leaving,
}

struct Unit {
    car: Gd<DcCar>,
    /// A stronger one, kept for the higher levels.
    strong: bool,
    duty: Duty,
    sees: bool,
    gap_m: f32,
    /// The closest it has been since it joined, m.
    closest_m: f32,
    /// How many corners of the search it has looked into.
    corners: u32,
    /// Crashes so far, m/s, and the velocity before the last one.
    crashed_mps: f32,
    velocity: Vector3,
    unseen_s: f32,
    wedged_s: f32,
    leaving_s: f32,
}

impl Unit {
    /// With the siren on, moving or not.
    fn is_after_the_player(&self) -> bool {
        matches!(self.duty, Duty::Chasing | Duty::Blocking)
    }
}

/// A street they closed, and the cars across it.
struct Closed {
    barrier: Barrier,
    units: Vec<usize>,
    /// On the edge of a search, not in front of the player.
    gate: bool,
    age_s: f32,
    closest_m: f32,
}

/// The police of the city.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct DcPolice {
    /// Without it nobody minds what the player does.
    #[export]
    #[init(val = true)]
    enabled: bool,
    /// What the weather leaves of the road's grip.
    #[export]
    #[init(val = 1.0)]
    grip: f32,
    world: Option<Gd<DcWorld>>,
    traffic: Option<Gd<DcTraffic>>,
    player: Option<Gd<DcCar>>,
    pursuit: Pursuit,
    trail: Trail,
    posts: Option<Posts>,
    units: Vec<Unit>,
    ticks: u32,
    nose_was: Option<Vector3>,
    crashed_mps: f32,
    velocity: Vector3,
    /// Until the next car joins, s, and how many of the best places to come from
    /// were of no use the last times.
    backup_s: f32,
    passed_over: usize,
    closed: Vec<Closed>,
    /// Until the next street is closed, or the next way out watched, s.
    close_s: f32,
    /// The best way out of the search and where the streets leave it, free or
    /// watched; and until they are looked at again, s.
    way_out: Vec<Vec3>,
    gates: Vec<(Vec3, bool)>,
    way_out_s: f32,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for DcPolice {
    fn physics_process(&mut self, delta: f64) {
        let (Some(player), Some(traffic)) = (self.player.clone(), self.traffic.clone()) else {
            return;
        };
        if !player.is_instance_valid() || !traffic.bind().is_open() {
            return;
        }
        self.ticks = self.ticks.wrapping_add(1);
        let quarry = Quarry {
            at: to_core(player.get_global_position()),
            velocity: to_core(player.get_linear_velocity()),
        };
        if self.ticks.is_multiple_of(LOOK_TICKS) {
            let passed = delta as f32 * LOOK_TICKS as f32;
            self.look_around(&player, &traffic, passed);
        }
        self.drive(&quarry, delta as f32);
        self.velocity = player.get_linear_velocity();
    }
}

#[godot_api]
impl DcPolice {
    /// `what` is "started", "raised", "spotted" (another patrol saw the player
    /// go by and joins), "closed" (a street further on), "lost", "seen", "escaped"
    /// or "caught".
    #[signal]
    fn news(what: GString, level: i64);

    /// This car joins, siren on; or it is over for it, siren off; or it left and
    /// can be put away.
    #[signal]
    fn joined(car: Gd<DcCar>);
    #[signal]
    fn stood_down(car: Gd<DcCar>);
    #[signal]
    fn left(car: Gd<DcCar>);

    /// Starts keeping an eye on `player` in the streets of `world`.
    #[func]
    fn watch(&mut self, world: Gd<DcWorld>, traffic: Gd<DcTraffic>, player: Gd<DcCar>) {
        self.posts = Some(Posts::new(world.bind().graph()));
        self.crashed_mps = player.bind().crashed_mps();
        self.world = Some(world);
        self.traffic = Some(traffic);
        self.player = Some(player);
    }

    /// One more car for the force. It waits out of the world until needed, and a
    /// `strong` one until things get serious.
    #[func]
    fn enlist(&mut self, car: Gd<DcCar>, strong: bool) {
        let mut unit = Unit {
            car,
            strong,
            duty: Duty::Off,
            sees: false,
            gap_m: f32::INFINITY,
            closest_m: f32::INFINITY,
            corners: 0,
            crashed_mps: 0.0,
            velocity: Vector3::ZERO,
            unseen_s: 0.0,
            wedged_s: 0.0,
            leaving_s: 0.0,
        };
        unit.put_away();
        self.units.push(unit);
    }

    /// Somebody called the police: `offence` as in `ticket`.
    #[func]
    fn call_out(&mut self, offence: GString) {
        let offence = offence.to_string();
        let found = Offence::ALL.into_iter().find(|o| o.key() == offence);
        let (Some(offence), Some(player)) = (found, &self.player) else {
            godot_error!("DcPolice: nobody comes for \"{offence}\"");
            return;
        };
        if !self.enabled {
            return;
        }
        let at = to_core(player.get_global_position());
        self.trail.clear();
        if let Some(news) = self.pursuit.call(offence, at) {
            self.backup_s = FIRST_S;
            self.tell(news);
        }
    }

    /// The ticket was handed over: they get back in and leave.
    #[func]
    fn dismiss(&mut self) {
        self.send_home();
    }

    /// Everything is forgotten and every car put away, as when the player goes
    /// somewhere else.
    #[func]
    fn reset(&mut self) {
        self.pursuit.reset();
        self.trail.clear();
        self.closed.clear();
        self.nose_was = None;
        for index in 0..self.units.len() {
            self.retire(index);
        }
    }

    /// `{phase, level, suspicion, reason, door, search, search_s, center,
    /// radius, units, unit_ways, rounds, round_ways, way_out, gates, watched,
    /// closed}`.
    /// `phase` is "calm", "chase" or "search"; `suspicion`,
    /// `door` (being pulled over) and `search` (time left to get away) go from 0
    /// to 1. `units` holds the cars with the siren on and `rounds` the patrols
    /// nearby that are not after the player: x and z, m, and where each heads.
    /// During a search `way_out` leads out of it, `gates` are the streets that
    /// leave the circle and `watched` those with police by them. `closed` has both
    /// ends of each line of cars across a street, one pair after the other.
    #[func]
    fn status(&self) -> VarDictionary {
        let pursuit = &self.pursuit;
        let phase = match pursuit.phase() {
            Phase::Calm => "calm",
            Phase::Chase => "chase",
            Phase::Search => "search",
        };
        let chasing = self.units.iter().filter(|u| u.is_after_the_player());
        let (units, unit_ways) = seen_from_above(chasing.map(|u| u.car.get_global_transform()));
        let rounds = self.rounds(SHOWN_M).into_iter().map(|(_, at, _)| at);
        let (rounds, round_ways) = seen_from_above(rounds);
        let way_out: PackedVector2Array = self.way_out.iter().map(|p| flat(*p)).collect();
        let gates = |free: bool| -> PackedVector2Array {
            let gates = self.gates.iter().filter(|g| g.1 == free);
            gates.map(|g| flat(g.0)).collect()
        };
        let (free, watched) = (gates(true), gates(false));
        let ends = self.closed.iter().flat_map(|c| c.barrier.ends());
        let closed: PackedVector2Array = ends.map(flat).collect();
        vdict! {
            "phase" => phase,
            "level" => i64::from(pursuit.level()),
            "suspicion" => pursuit.watch().suspicion(),
            "reason" => pursuit.watch().reason().map_or("", Offence::key),
            "door" => pursuit.door(),
            "search" => pursuit.search_left(),
            "search_s" => pursuit.search_left_s(),
            "center" => to_godot(pursuit.last_known()),
            "radius" => pursuit.circle_m(),
            "units" => &units,
            "unit_ways" => &unit_ways,
            "rounds" => &rounds,
            "round_ways" => &round_ways,
            "way_out" => &way_out,
            "gates" => &free,
            "watched" => &watched,
            "closed" => &closed,
        }
    }

    /// For tests: straight to a level, once they are after the player.
    #[func]
    fn raise_to(&mut self, level: i64) {
        self.pursuit
            .raise_to(u8::try_from(level.clamp(1, 9)).unwrap_or(1));
    }

    /// For tests: what each car in the streets is doing, `{car, duty, role,
    /// pushes}`.
    #[func]
    fn roster(&self) -> Array<VarDictionary> {
        let out = self.units.iter().filter(|u| u.duty != Duty::Off);
        out.map(|unit| {
            let mut car = unit.car.clone();
            let mut driven = car.bind_mut();
            let (role, pushes) = driven.chaser().map_or((String::new(), 0), |c| {
                (format!("{:?}", c.role()), c.pushes())
            });
            drop(driven);
            vdict! {
                "car" => &unit.car,
                "duty" => format!("{:?}", unit.duty),
                "role" => role,
                "pushes" => i64::from(pushes),
            }
        })
        .collect()
    }

    /// What the player is charged with, dearest first: `{offence, times,
    /// cents}`.
    #[func]
    fn ticket(&self) -> Array<VarDictionary> {
        self.pursuit
            .ticket()
            .lines()
            .into_iter()
            .map(|(offence, times, cents)| {
                vdict! {
                    "offence" => offence.key(),
                    "times" => i64::from(times),
                    "cents" => cents,
                }
            })
            .collect()
    }

    /// How many points the ticket puts on the licence.
    #[func]
    fn points(&self) -> i64 {
        i64::from(self.pursuit.ticket().points())
    }

    /// For tests: the patrols in the streets, `{id, at, speed, post}`.
    #[func]
    fn patrols(&self) -> Array<VarDictionary> {
        let Some(traffic) = &self.traffic else {
            return Array::new();
        };
        let patrols = traffic.bind().patrols();
        patrols
            .into_iter()
            .map(|(id, at, speed)| {
                let post = DcTraffic::is_post(id);
                vdict! { "id" => i64::from(id), "at" => at, "speed" => speed, "post" => post }
            })
            .collect()
    }
}

impl DcPolice {
    /// The patrols within `reach` metres of the player that are not after them,
    /// nearest first.
    fn rounds(&self, reach: f32) -> Vec<(u32, Transform3D, f32)> {
        let (Some(traffic), Some(player)) = (&self.traffic, &self.player) else {
            return Vec::new();
        };
        let near = player.get_global_position();
        let away = |p: &(u32, Transform3D, f32)| p.1.origin.distance_to(near);
        let mut rounds = traffic.bind().patrols();
        rounds.retain(|p| away(p) < reach);
        rounds.sort_by(|a, b| away(a).total_cmp(&away(b)));
        rounds
    }

    /// Where a search can be left, as things stand.
    fn look_for_a_way_out(&mut self, passed_s: f32) {
        if self.pursuit.phase() != Phase::Search {
            self.way_out.clear();
            self.gates.clear();
            self.way_out_s = 0.0;
            return;
        }
        self.way_out_s -= passed_s;
        if self.way_out_s > 0.0 {
            return;
        }
        self.way_out_s = WAY_OUT_S;
        let rounds = self.rounds(SHOWN_M);
        let (Some(player), Some(world), Some(posts)) = (&self.player, &self.world, &self.posts)
        else {
            return;
        };
        let chasing = self.units.iter().filter(|u| u.is_after_the_player());
        let police: Vec<Vec3> = chasing
            .map(|u| u.car.get_global_position())
            .chain(rounds.iter().map(|r| r.1.origin))
            .map(to_core)
            .collect();
        let cordon = Cordon {
            center: self.pursuit.last_known(),
            radius_m: self.pursuit.circle_m(),
            police: &police,
        };
        let place = player.get_global_transform();
        let ahead = to_core(-place.basis.col_c());
        let world = world.bind();
        let graph = world.graph();
        let way = cordon.way_out(graph, posts, to_core(place.origin), ahead);
        let gates = cordon.gates(graph);
        drop(world);
        self.way_out = way.unwrap_or_default();
        self.gates = gates;
    }

    // --- what they see ---

    fn look_around(&mut self, player: &Gd<DcCar>, traffic: &Gd<DcTraffic>, passed_s: f32) {
        let Some(mut space) = self.space() else {
            return;
        };
        let at = player.get_global_position();
        let skip = player.get_rid();
        let patrols = traffic.bind().patrols();
        let mut witnesses: Vec<(f32, u32, Transform3D, f32)> = Vec::new();
        for (id, place, speed) in patrols {
            let gap = place.origin.distance_to(at);
            // Whoever stands at a post has eyes all around.
            if gap < PATROL_SEES_M
                && (DcTraffic::is_post(id) || notices(&place, at))
                && sees(&mut space, place.origin, at, skip)
            {
                witnesses.push((gap, id, place, speed));
            }
        }
        witnesses.sort_by(|a, b| a.0.total_cmp(&b.0));
        for unit in self.units.iter_mut().filter(|u| u.duty != Duty::Off) {
            let place = unit.car.get_global_position();
            unit.gap_m = place.distance_to(at);
            unit.closest_m = unit.closest_m.min(unit.gap_m);
            unit.sees = unit.gap_m < UNIT_SEES_M && sees(&mut space, place, at, skip);
            unit.unseen_s = if unit.sees {
                0.0
            } else {
                unit.unseen_s + passed_s
            };
        }
        let chasing = || self.units.iter().filter(|u| u.is_after_the_player());
        let nearest = |gaps: &mut dyn Iterator<Item = f32>| gaps.min_by(f32::total_cmp);
        let mut watching = witnesses
            .iter()
            .map(|w| w.0)
            .chain(chasing().filter(|u| u.sees).map(|u| u.gap_m));
        let seen_from_m = nearest(&mut watching);
        let nearest_m = nearest(&mut chasing().map(|u| u.gap_m)).unwrap_or(f32::INFINITY);
        let at_the_door = chasing().filter(|u| u.gap_m < AT_THE_DOOR_M).count();

        let rammed = self.ran_into_us(player, traffic);
        let doings = self.doings(player, traffic, seen_from_m.is_some(), rammed.is_some());
        let scene = Scene {
            at: to_core(at),
            doings,
            seen_from_m,
            nearest_m,
            at_the_door,
        };
        self.trail.drop_at(scene.at, seen_from_m.is_some());
        if !self.enabled {
            if self.pursuit.phase() != Phase::Calm {
                self.pursuit.reset();
                self.send_home();
            }
            return;
        }
        let news = self.pursuit.update(&scene, passed_s);
        if news == Some(News::Started) {
            self.backup_s = Force::at(1).backup_s;
            self.close_s = FIRST_CLOSED_S;
        }
        if matches!(news, Some(News::LostSight | News::SeenAgain)) {
            // Everything they had closed was for where the player was going.
            self.close_s = CLOSE_AGAIN_S;
        }
        if self.pursuit.phase() == Phase::Chase {
            // Whoever saw it comes along, and so does who was hit: by now they
            // all heard it on the radio.
            let mut fresh = news == Some(News::Started);
            let hit = rammed.flatten().map(|(id, place)| (id, place, 0.0));
            let saw = witnesses.into_iter().map(|w| (w.1, w.2, w.3));
            let before = self.pursuit.level();
            let mut came: Vec<u32> = Vec::new();
            for (id, place, speed) in hit.into_iter().chain(saw) {
                if came.contains(&id) || !self.join(place, speed, Some(id)) {
                    continue;
                }
                came.push(id);
                if !std::mem::take(&mut fresh) {
                    self.pursuit.joined_by_patrol();
                    let level = i64::from(self.pursuit.level());
                    self.signals().news().emit("spotted", level);
                }
            }
            let level = self.pursuit.level();
            if level > before {
                self.tell(News::Raised(level));
            }
        }
        self.manage(passed_s);
        self.close_streets(passed_s);
        self.look_for_a_way_out(passed_s);
        if let Some(news) = news {
            self.tell(news);
            if matches!(news, News::Escaped(_)) {
                self.send_home();
            }
        }
    }

    fn space(&self) -> Option<Gd<PhysicsDirectSpaceState3D>> {
        self.base()
            .get_world_3d()
            .and_then(|w| w.get_direct_space_state())
    }

    fn doings(
        &mut self,
        player: &Gd<DcCar>,
        traffic: &Gd<DcTraffic>,
        watched: bool,
        rammed: bool,
    ) -> Doings {
        let place = player.get_global_transform();
        let ahead = -place.basis.col_c();
        let nose = place.origin + ahead * 1.9;
        let was = self.nose_was.replace(nose).unwrap_or(nose);
        let car = player.bind();
        let crashed = car.crashed_mps();
        let crashed_mps = crashed - self.crashed_mps;
        self.crashed_mps = crashed;
        let slide_mps = car.tyres()[2..]
            .iter()
            .filter(|t| t.touching)
            .map(|t| t.slide_mps)
            .fold(0.0, f32::max);
        drop(car);
        let velocity = player.get_linear_velocity();
        let mut doings = Doings {
            speed_mps: velocity.x.hypot(velocity.z),
            slide_mps,
            crashed_mps,
            rammed,
            ..Doings::default()
        };
        // The rules cost a walk through the streets; nobody is there to apply them.
        if watched {
            // Reversing out of a mess is not driving the wrong way.
            let forwards = velocity.dot(ahead) > 0.0;
            let verdict = traffic.bind().judge(was, nose, ahead);
            doings.limit_mps = verdict.limit_mps;
            doings.wrong_way = verdict.wrong_way && forwards;
            doings.ran_light = verdict.ran_light && forwards;
        }
        doings
    }

    /// Whether the player ran into the police since the last look: a patrol, with
    /// its id and place, or a car already after them.
    fn ran_into_us(
        &mut self,
        player: &Gd<DcCar>,
        traffic: &Gd<DcTraffic>,
    ) -> Option<Option<(u32, Transform3D)>> {
        let at = player.get_global_position();
        let hit = player.bind().crashed_mps() - self.crashed_mps > TOUCH_MPS;
        let mut found = None;
        for unit in self.units.iter_mut().filter(|u| u.duty != Duty::Off) {
            let crashed = unit.car.bind().crashed_mps();
            let gap = unit.car.get_global_position() - at;
            let touched = crashed - unit.crashed_mps > TOUCH_MPS && gap.length() < 5.5;
            unit.crashed_mps = crashed;
            // Who drove into whom, by how fast each was closing in before.
            let way = gap.normalized_or_zero();
            let theirs = -unit.velocity.dot(way);
            if hit && touched && self.velocity.dot(way) > theirs + 1.0 {
                found = Some(None);
            }
            unit.velocity = unit.car.get_linear_velocity();
        }
        let mut traffic = traffic.clone();
        let patrol = traffic.bind_mut().take_rammed();
        if let Some(id) = patrol {
            let patrols = traffic.bind().patrols();
            let place = patrols.into_iter().find(|p| p.0 == id);
            found = Some(place.map(|(id, at, _)| (id, at)));
        }
        found
    }

    // --- the force ---

    fn on_duty(&self) -> usize {
        self.units
            .iter()
            .filter(|u| u.duty == Duty::Chasing)
            .count()
    }

    /// What the level puts in the streets; those who see the player come on their
    /// own.
    fn force(&self) -> Force {
        Force::at(self.pursuit.level())
    }

    /// A car that can be sent: a strong one first when things are serious. One
    /// that was leaving is still a car less than none.
    fn spare(&self) -> Option<usize> {
        let serious = self.pursuit.level() > 2;
        let ready = |i: &usize| self.units[*i].car.bind().is_ready();
        [Duty::Off, Duty::Leaving].into_iter().find_map(|duty| {
            let free = (0..self.units.len()).filter(|&i| self.units[i].duty == duty);
            free.filter(ready)
                .min_by_key(|&i| self.units[i].strong != serious)
        })
    }

    fn tell(&mut self, news: News) {
        let level = i64::from(self.pursuit.level());
        let (what, level) = match news {
            News::Started => ("started", level),
            News::Raised(level) => ("raised", i64::from(level)),
            News::LostSight => ("lost", level),
            News::SeenAgain => ("seen", level),
            News::Escaped(level) => ("escaped", i64::from(level)),
            News::Caught(level) => ("caught", i64::from(level)),
        };
        self.signals().news().emit(what, level);
    }

    /// A car comes in at `place`, instead of the patrol `id` if there is one.
    fn join(&mut self, place: Transform3D, speed: f32, id: Option<u32>) -> bool {
        let Some(index) = self.spare() else {
            return false;
        };
        if let (Some(id), Some(traffic)) = (id, &mut self.traffic) {
            traffic.bind_mut().take_out(id);
        }
        let returning = self.units[index].duty == Duty::Leaving && id.is_none();
        let launch = (!returning).then_some((place, speed));
        self.bring_in(index, Duty::Chasing, launch);
        true
    }

    /// Turns the siren of a car on, wherever it is or put where `launch` says,
    /// going that fast.
    fn bring_in(&mut self, index: usize, duty: Duty, launch: Option<(Transform3D, f32)>) {
        let (level, grip) = (self.pursuit.level(), self.grip);
        let unit = &mut self.units[index];
        unit.duty = duty;
        unit.corners = 0;
        (unit.unseen_s, unit.wedged_s) = (0.0, 0.0);
        (unit.gap_m, unit.closest_m) = (0.0, f32::INFINITY);
        let mut car = unit.car.clone();
        car.set_process_mode(ProcessMode::INHERIT);
        car.set_visible(true);
        car.set_freeze_enabled(false);
        car.set_collision_layer(CARS_LAYER);
        car.set_collision_mask(GROUND_LAYER | CARS_LAYER);
        {
            let mut driven = car.bind_mut();
            if let Some((place, speed)) = launch {
                driven.launch(place, speed);
            }
            if let Some(chaser) = driven.chaser() {
                chaser.stand_down();
                chaser.brace(level, grip);
            }
            unit.crashed_mps = driven.crashed_mps();
        }
        if let Some(traffic) = &mut self.traffic {
            traffic.bind_mut().make_way_for(car.clone().upcast());
        }
        self.signals().joined().emit(&car);
    }

    /// Cars that fell behind leave, others come, and each gets its place.
    fn manage(&mut self, passed_s: f32) {
        let level = self.pursuit.level();
        for index in 0..self.units.len() {
            let unit = &mut self.units[index];
            match unit.duty {
                // `close_streets` minds those across a street.
                Duty::Off | Duty::Blocking => {}
                Duty::Chasing => {
                    let (gap, at) = (unit.gap_m, unit.car.get_global_position());
                    let still = unit.car.get_linear_velocity().length() < WEDGED_MPS;
                    unit.wedged_s = if still && gap > WEDGED_M {
                        unit.wedged_s + passed_s
                    } else {
                        0.0
                    };
                    let wedged = unit.wedged_s > WEDGED_S;
                    let fell_back = gap > unit.closest_m + FELL_BACK_M;
                    let lost = gap > LOST_M
                        || (gap > LOST_UNSEEN_M && unit.unseen_s > 4.0 && fell_back)
                        || at.y < DROWNED_M;
                    if lost || (wedged && !self.is_in_picture(at)) {
                        self.retire(index);
                        // Outrunning one buys some time.
                        self.backup_s = self.backup_s.max(self.force().backup_s);
                    }
                }
                Duty::Leaving => {
                    unit.leaving_s += passed_s;
                    let far = unit.gap_m > GONE_M || unit.leaving_s > HOME_S;
                    let (gap, at) = (unit.gap_m, unit.car.get_global_position());
                    let shown = gap < LOST_M && self.is_in_picture(at);
                    if far && !shown {
                        self.retire(index);
                    }
                }
            }
        }
        if self.pursuit.phase() == Phase::Calm {
            return;
        }
        self.backup_s -= passed_s;
        let force = self.force();
        if self.backup_s <= 0.0 && self.on_duty() < force.chasing {
            let sent = self.send_patrol() || self.send_backup();
            self.backup_s = if sent { force.backup_s } else { 1.0 };
        }
        self.share_places(level);
    }

    /// Each car after the player gets its place around them.
    fn share_places(&mut self, level: u8) {
        let Some(player) = &self.player else {
            return;
        };
        let place = player.get_global_transform();
        let velocity = player.get_linear_velocity();
        let way = Vector3::new(velocity.x, 0.0, velocity.z);
        let way = if way.length() > CRAWLING_MPS {
            way.normalized()
        } else {
            -place.basis.col_c()
        };
        let right = way.cross(Vector3::UP);
        let grip = self.grip;
        let mut hunting = Vec::new();
        let mut hunters = Vec::new();
        for (index, unit) in self.units.iter_mut().enumerate() {
            if unit.duty != Duty::Chasing {
                continue;
            }
            let gap = unit.car.get_global_position() - place.origin;
            let mut car = unit.car.clone();
            let role = car.bind_mut().chaser().map_or(Role::Reserve, |c| c.role());
            hunting.push(index);
            hunters.push(Hunter {
                ahead_m: gap.dot(way),
                right_m: gap.dot(right),
                role,
            });
        }
        for (index, role) in hunting.into_iter().zip(share_out(&hunters, level)) {
            if let Some(chaser) = self.units[index].car.bind_mut().chaser() {
                chaser.brace(level, grip);
                chaser.take_role(role);
            }
        }
    }

    // --- closed streets ---

    /// Opens the streets the player is done with, and closes others.
    fn close_streets(&mut self, passed_s: f32) {
        let phase = self.pursuit.phase();
        let Some(player) = self.player.clone() else {
            return;
        };
        if phase == Phase::Calm {
            self.closed.clear();
            return;
        }
        let at = player.get_global_position();
        let mut index = 0;
        while index < self.closed.len() {
            let closed = &mut self.closed[index];
            closed.age_s += passed_s;
            let gap = to_godot(closed.barrier.at).distance_to(at);
            closed.closest_m = closed.closest_m.min(gap);
            let past =
                !closed.gate && gap < STALE_M && closed.barrier.passed_m(to_core(at)) > PAST_M;
            let found = closed.gate && phase == Phase::Chase;
            let avoided = gap > closed.closest_m + AVOIDED_M;
            let stale = closed.age_s > STALE_S && gap > STALE_M;
            let posts = closed.units.iter().zip(&closed.barrier.cars);
            let pushed = posts.into_iter().any(|(&unit, post)| {
                let unit = &self.units[unit];
                unit.duty != Duty::Blocking
                    || unit
                        .car
                        .get_global_position()
                        .distance_to(to_godot(post.at))
                        > PUSHED_M
            });
            if past || pushed || found || gap > LOST_M || (!closed.gate && (avoided || stale)) {
                self.open_street(index, gap > STALE_M);
            } else {
                index += 1;
            }
        }
        self.close_s -= passed_s;
        if self.close_s > 0.0 {
            return;
        }
        let force = self.force();
        let watched = self.closed.iter().filter(|c| c.gate).count();
        self.close_s = CLOSE_AGAIN_S;
        if phase == Phase::Search {
            if watched < force.gates && self.watch_a_gate(at) {
                self.close_s = GATE_EVERY_S;
            }
        } else if self.closed.len() - watched < force.barriers && self.close_ahead(&player, &force)
        {
            self.close_s = force.barrier_every_s;
        }
    }

    /// Those who closed a street come after the player, or go away when they are
    /// too far to be of use.
    fn open_street(&mut self, index: usize, far: bool) {
        let closed = self.closed.swap_remove(index);
        for unit in closed.units {
            if self.units[unit].duty != Duty::Blocking {
                continue;
            }
            let at = self.units[unit].car.get_global_position();
            if far && !self.is_in_picture(at) {
                self.retire(unit);
            } else {
                self.units[unit].duty = Duty::Chasing;
            }
        }
    }

    /// Closes a street the player is likely to come through.
    fn close_ahead(&mut self, player: &Gd<DcCar>, force: &Force) -> bool {
        let velocity = player.get_linear_velocity();
        let speed = velocity.x.hypot(velocity.z);
        let spare = self.spares();
        if speed < CRAWLING_MPS || spare == 0 {
            return false;
        }
        let Some(world) = self.world.clone() else {
            return false;
        };
        let at = player.get_global_position();
        let reach = (CLOSE_M.0.max(speed * CLOSE_S), CLOSE_M.1);
        let heading = [velocity.x / speed, velocity.z / speed];
        let mut places = world
            .bind()
            .graph()
            .chokepoints([at.x, at.z], heading, reach);
        let cost = |c: &Chokepoint| (c.away_m - CLOSE_BEST_M).abs() * 0.5 + c.turns_m;
        places.sort_by(|a, b| cost(a).total_cmp(&cost(b)));
        let most = force.barrier_cars.min(spare);
        let right = self.ticks & 64 == 0;
        let found = places
            .iter()
            .take(CLOSE_TRIES)
            .find_map(|place| self.can_close(place, at, most, force.gap, right));
        let Some((barrier, grounds)) = found else {
            return false;
        };
        self.close(barrier, &grounds, false);
        let level = i64::from(self.pursuit.level());
        self.signals().news().emit("closed", level);
        true
    }

    /// Puts a car by a way out of the search that nobody watches yet.
    fn watch_a_gate(&mut self, at: Vector3) -> bool {
        let (Some(world), true) = (self.world.clone(), self.spares() > 0) else {
            return false;
        };
        let taken = self.units.iter().filter(|u| u.is_after_the_player());
        let police: Vec<Vec3> = taken
            .map(|u| to_core(u.car.get_global_position()))
            .collect();
        let cordon = Cordon {
            center: self.pursuit.last_known(),
            radius_m: GATES_M,
            police: &police,
        };
        let world = world.bind();
        let graph = world.graph();
        let mut gates = cordon.gates(graph);
        gates.retain(|(gate, free)| *free && to_godot(*gate).distance_to(at) > GATE_AWAY_M);
        // One side and then another, not one street after the next.
        let first = (self.ticks / LOOK_TICKS) as usize;
        let count = gates.len();
        let places: Vec<Chokepoint> = (0..count.min(CLOSE_TRIES))
            .filter_map(|i| {
                let (gate, _) = gates[(first + i * 5) % count];
                let (at, heading) = graph.nearest_road([gate.x, gate.z])?;
                // One car in the middle, whatever the width.
                Some(Chokepoint {
                    at,
                    heading,
                    room_m: 5.0,
                    away_m: 0.0,
                    turns_m: 0.0,
                })
            })
            .collect();
        drop(world);
        let found = places
            .iter()
            .find_map(|place| self.can_close(place, at, 1, false, true));
        let Some((barrier, grounds)) = found else {
            return false;
        };
        self.close(barrier, &grounds, true);
        true
    }

    fn spares(&self) -> usize {
        let ready = |u: &&Unit| matches!(u.duty, Duty::Off | Duty::Leaving);
        self.units.iter().filter(ready).count()
    }

    /// The cars for a closed street and the ground under each, unless the player
    /// would see them come out of nowhere.
    fn can_close(
        &self,
        place: &Chokepoint,
        player: Vector3,
        most: usize,
        gap: bool,
        right: bool,
    ) -> Option<(Barrier, Vec<Vector3>)> {
        let mut space = self.space()?;
        let skip = self.player.as_ref()?.get_rid();
        let barrier = Barrier::across(place, most, gap, right);
        let at = to_godot(barrier.at);
        let away = at.distance_to(player);
        let taken = self.closed.iter().map(|c| to_godot(c.barrier.at));
        let mut chasing = self.units.iter().filter(|u| u.duty != Duty::Off);
        if !(CLOSE_AWAY_M.0..CLOSE_AWAY_M.1).contains(&away)
            || taken
                .into_iter()
                .any(|t| t.distance_to(at) < CLOSED_APART_M)
            || chasing.any(|u| u.car.get_global_position().distance_to(at) < CLEARED_M * 2.0)
        {
            return None;
        }
        let shown = away < TOO_FAR_TO_TELL_M
            && self.is_in_picture(at)
            && sees(&mut space, at, player, skip);
        if shown {
            return None;
        }
        let grounds: Option<Vec<Vector3>> = barrier
            .cars
            .iter()
            .map(|car| ground_below(&mut space, to_godot(car.at)))
            .collect();
        Some((barrier, grounds?))
    }

    fn close(&mut self, barrier: Barrier, grounds: &[Vector3], gate: bool) {
        let mut units = Vec::new();
        for (car, ground) in barrier.cars.iter().zip(grounds) {
            if let Some(traffic) = &mut self.traffic {
                traffic.bind_mut().clear_street(*ground, CLEARED_M);
            }
            let Some(index) = self.spare() else {
                break;
            };
            let facing = Vector3::new(car.heading[0], 0.0, car.heading[1]);
            let place = Transform3D::new(Basis::looking_at(facing), *ground + Vector3::UP * 0.05);
            self.bring_in(index, Duty::Blocking, Some((place, 0.0)));
            units.push(index);
        }
        self.closed.push(Closed {
            barrier,
            units,
            gate,
            age_s: 0.0,
            closest_m: f32::INFINITY,
        });
    }

    fn is_in_picture(&self, at: Vector3) -> bool {
        let camera = self.base().get_viewport().and_then(|v| v.get_camera_3d());
        camera.is_some_and(|c| c.is_position_in_frustum(at + Vector3::UP))
    }

    /// The radio sends the nearest patrol that can get to the player: it turns
    /// the siren on wherever it is.
    fn send_patrol(&mut self) -> bool {
        let (Some(player), Some(world)) = (&self.player, &self.world) else {
            return false;
        };
        let target = to_core(player.get_global_position());
        let world = world.bind();
        let near = self.rounds(RADIO_M).into_iter().take(TOO_LONG);
        let found = near.into_iter().find(|(_, place, _)| {
            let from = [place.origin.x, place.origin.z];
            let ahead = -place.basis.col_c();
            way_to(world.graph(), from, [ahead.x, ahead.z], target, RADIO_WAY_M).is_some()
        });
        drop(world);
        found.is_some_and(|(id, place, speed)| self.join(place, speed, Some(id)))
    }

    /// Another car, from a street nearby that the player does not see.
    fn send_backup(&mut self) -> bool {
        let (Some(player), Some(world), Some(traffic), Some(posts), Some(mut space)) = (
            &self.player,
            &self.world,
            &self.traffic,
            &self.posts,
            self.space(),
        ) else {
            return false;
        };
        let at = player.get_global_position();
        let skip = player.get_rid();
        let velocity = player.get_linear_velocity();
        let ahead = if velocity.length() > 3.0 {
            velocity
        } else {
            -player.get_global_transform().basis.col_c()
        };
        let others: Vec<Vec3> = self
            .units
            .iter()
            .filter(|u| u.duty != Duty::Off)
            .map(|u| to_core(u.car.get_global_position()))
            .collect();
        let target = to_core(at);
        let towards = to_core(ahead.normalized_or_zero());
        let world = world.bind();
        // With nobody close, one comes up from behind, already at their speed;
        // the others come from ahead.
        let speed = velocity.length();
        let alone = others
            .iter()
            .all(|o| (*o - target).length() > ON_THEIR_OWN_M);
        let behind = if alone && speed > 3.0 {
            posts.behind(target, towards)
        } else {
            Vec::new()
        };
        let from_behind = behind.len();
        let around = posts.around(target, towards, &others);
        let mut found = None;
        let mut too_long = 0;
        // Not the same few places every time while the player stands still.
        let around = around.into_iter().skip(self.passed_over);
        for (index, post) in behind.into_iter().chain(around).take(TRIES).enumerate() {
            let place = to_godot(post.at);
            let shown = place.distance_to(at) < TOO_FAR_TO_TELL_M
                && self.is_in_picture(place)
                && sees(&mut space, place, at, skip);
            if shown || !traffic.bind().is_clear(place, ROOM_M) {
                continue;
            }
            // Where the road really is.
            let Some(ground) = ground_below(&mut space, place) else {
                continue;
            };
            if Posts::way(world.graph(), &post, target).is_none() {
                too_long += usize::from(index >= from_behind);
                if too_long == TOO_LONG {
                    break;
                }
                continue;
            }
            let facing = Vector3::new(post.heading[0], 0.0, post.heading[1]);
            let basis = Basis::looking_at(facing);
            let coming = if index < from_behind {
                (speed + CLOSING_MPS).max(BACKUP_MPS)
            } else {
                BACKUP_MPS
            };
            let place = Transform3D::new(basis, ground + Vector3::UP * 0.05);
            found = Some((place, coming));
            break;
        }
        drop(world);
        self.passed_over = if found.is_some() || too_long == 0 {
            0
        } else {
            (self.passed_over + TOO_LONG) % MOST_PASSED_OVER
        };
        found.is_some_and(|(place, speed)| self.join(place, speed, None))
    }

    /// It is over: sirens off, and everybody leaves.
    fn send_home(&mut self) {
        self.closed.clear();
        for index in 0..self.units.len() {
            if !self.units[index].is_after_the_player() {
                continue;
            }
            let unit = &mut self.units[index];
            unit.duty = Duty::Leaving;
            unit.leaving_s = 0.0;
            let mut car = unit.car.clone();
            unit.corners = 0;
            self.show_the_way_home(&mut car, index);
            if let Some(traffic) = &mut self.traffic {
                traffic.bind_mut().forget(&car.clone().upcast());
            }
            self.signals().stood_down().emit(&car);
        }
    }

    fn show_the_way_home(&self, car: &mut Gd<DcCar>, choice: usize) {
        let Some(world) = &self.world else {
            return;
        };
        let way = self.way_home(world, &car.get_global_transform(), choice);
        if let Some(chaser) = car.bind_mut().chaser() {
            chaser.stand_down();
            chaser.brace(1, self.grip);
            if let Some(way) = way {
                chaser.go_along(&way, HOME_MPS);
                chaser.hurry_up_to(HOME_MPS);
            }
        }
    }

    /// Some place well away from the player.
    fn way_home(
        &self,
        world: &Gd<DcWorld>,
        place: &Transform3D,
        choice: usize,
    ) -> Option<Vec<Vec3>> {
        let ahead = -place.basis.col_c();
        let at = to_core(place.origin);
        let posts = self.posts.as_ref()?;
        let world = world.bind();
        posts
            .around(at, to_core(ahead), &[])
            .into_iter()
            .skip(choice % HOMES)
            .take(3)
            .find_map(|post| {
                let from = [place.origin.x, place.origin.z];
                way_to(world.graph(), from, [ahead.x, ahead.z], post.at, WAY_M)
            })
    }

    fn retire(&mut self, index: usize) {
        let unit = &mut self.units[index];
        if unit.duty == Duty::Off {
            return;
        }
        unit.put_away();
        let car = unit.car.clone();
        if let Some(traffic) = &mut self.traffic {
            traffic.bind_mut().forget(&car.clone().upcast());
        }
        self.signals().left().emit(&car);
    }

    // --- driving ---

    fn drive(&mut self, quarry: &Quarry, delta: f32) {
        let Some(mut space) = self.space() else {
            return;
        };
        let phase = self.pursuit.phase();
        let player_rid = self.player.as_ref().map(|p| p.get_rid());
        for index in 0..self.units.len() {
            let turn = self.ticks.wrapping_add(index as u32);
            let unit = &mut self.units[index];
            // Those across a street stand on the handbrake.
            if matches!(unit.duty, Duty::Off | Duty::Blocking) {
                continue;
            }
            let mut car = unit.car.clone();
            if turn.is_multiple_of(FEEL_TICKS) {
                // Who leaves goes round the player like round anybody else.
                let after = player_rid.filter(|_| unit.duty == Duty::Chasing);
                let (free, leaving) = feelers(&mut space, &car, after, delta);
                if let Some(chaser) = car.bind_mut().chaser() {
                    chaser.feel(free, leaving);
                }
            }
            if unit.duty == Duty::Leaving {
                let arrived = car.bind_mut().chaser().is_some_and(|c| c.arrived());
                if arrived && turn.is_multiple_of(PLAN_TICKS) {
                    unit.corners += 1;
                    let corner = unit.corners as usize;
                    self.show_the_way_home(&mut car, index + corner);
                }
                continue;
            }
            let direct = phase == Phase::Chase && unit.sees && unit.gap_m < DIRECT_M;
            if direct {
                if let Some(chaser) = car.bind_mut().chaser() {
                    chaser.go_for(*quarry);
                }
                continue;
            }
            let after = car
                .bind_mut()
                .chaser()
                .is_some_and(|c| c.is_after_the_player());
            let turn = self.ticks.wrapping_add(index as u32 * PLAN_TICKS / 3);
            if after || turn.is_multiple_of(PLAN_TICKS) {
                self.plan(index, &mut car, quarry);
            }
        }
    }

    /// Finds the way for a car that does not see the player.
    fn plan(&mut self, index: usize, car: &mut Gd<DcCar>, quarry: &Quarry) {
        let Some(world) = self.world.clone() else {
            return;
        };
        let place = car.get_global_transform();
        let at = to_core(place.origin);
        let ahead = -place.basis.col_c();
        let mut car = car.bind_mut();
        let Some(chaser) = car.chaser() else {
            return;
        };
        let searching = self.pursuit.phase() == Phase::Search;
        if searching && !chaser.is_after_the_player() && !chaser.arrived() {
            return;
        }
        let known = self.pursuit.last_known();
        let from = [place.origin.x, place.origin.z];
        let along_streets =
            |to: Vec3| way_to(world.bind().graph(), from, [ahead.x, ahead.z], to, WAY_M);
        if searching {
            let unit = &mut self.units[index];
            let corner = unit.corners * 3 + index as u32;
            unit.corners += 1;
            let to = corner_of(known, self.pursuit.circle_m(), corner);
            if let Some(way) = along_streets(to) {
                chaser.go_along(&way, 0.0);
            }
            return;
        }
        let pace = quarry.velocity.length();
        if let Some(mut way) = self.trail.from(at).filter(|w| w.len() > 2) {
            way.insert(0, at);
            chaser.go_along(&way, pace);
        } else if let Some(mut way) = along_streets(known) {
            if way.last().is_some_and(|end| (*end - known).length() < 25.0) {
                way.push(known);
            }
            chaser.go_along(&way, pace);
        } else {
            chaser.stand_down();
        }
    }
}

impl Unit {
    fn put_away(&mut self) {
        self.duty = Duty::Off;
        self.sees = false;
        self.gap_m = f32::INFINITY;
        let car = &mut self.car;
        car.set_visible(false);
        car.set_collision_layer(0);
        car.set_collision_mask(0);
        car.set_freeze_enabled(true);
        car.set_linear_velocity(Vector3::ZERO);
        car.set_global_position(Vector3::new(0.0, -300.0, 0.0));
        car.reset_physics_interpolation();
        car.set_process_mode(ProcessMode::DISABLED);
    }
}

fn flat(at: Vec3) -> Vector2 {
    Vector2::new(at.x, at.z)
}

/// Places and headings on the map, x and z.
fn seen_from_above(
    cars: impl Iterator<Item = Transform3D>,
) -> (PackedVector2Array, PackedVector2Array) {
    cars.map(|at| {
        let ahead = -at.basis.col_c();
        let place = Vector2::new(at.origin.x, at.origin.z);
        (place, Vector2::new(ahead.x, ahead.z).normalized_or_zero())
    })
    .unzip()
}

/// One of the corners of the search, always the same for the same number: first
/// the middle, then around it.
fn corner_of(center: Vec3, radius: f32, number: u32) -> Vec3 {
    if number == 0 {
        return center;
    }
    let angle = number as f32 * 2.4;
    let out = radius * (0.45 + 0.4 * (number as f32 * 0.618).fract());
    center + Vec3::new(angle.cos() * out, 0.0, angle.sin() * out)
}

/// Whether somebody in a car at `from` would look at `at`.
fn notices(from: &Transform3D, at: Vector3) -> bool {
    let gap = at - from.origin;
    let near = gap.length();
    near < HEARS_M || gap.dot(-from.basis.col_c()) > near * -0.2
}

/// Nothing built stands between a car at `from` and the player, who is `skip`.
fn sees(space: &mut Gd<PhysicsDirectSpaceState3D>, from: Vector3, to: Vector3, skip: Rid) -> bool {
    let up = Vector3::UP * EYES_M;
    let Some(mut query) = PhysicsRayQueryParameters3D::create(from + up, to + up) else {
        return false;
    };
    query.set_collision_mask(GROUND_LAYER);
    query.set_exclude(&array![skip]);
    space.intersect_ray(&query).is_empty()
}

fn ground_below(space: &mut Gd<PhysicsDirectSpaceState3D>, at: Vector3) -> Option<Vector3> {
    let from = at + Vector3::UP * 2.0;
    let mut query = PhysicsRayQueryParameters3D::create(from, from - Vector3::UP * 6.0)?;
    query.set_collision_mask(GROUND_LAYER);
    let hit = space.intersect_ray(&query);
    hit.get("position")?.try_to::<Vector3>().ok()
}

/// Free distance in each direction, from both corners of the front bumper, and
/// how fast what is there drives on. The player is not an obstacle: that is who
/// they want.
fn feelers(
    space: &mut Gd<PhysicsDirectSpaceState3D>,
    car: &Gd<DcCar>,
    player: Option<Rid>,
    delta: f32,
) -> ([f32; FEELERS], [f32; FEELERS]) {
    let place = car.get_global_transform();
    // Until they are cast again the car will have moved a little.
    let place = place.translated(car.get_linear_velocity() * (delta * FEEL_TICKS as f32 * 0.5));
    let mut exclude = Array::<Rid>::new();
    exclude.push(car.get_rid());
    if let Some(player) = player {
        exclude.push(player);
    }
    let speed = car.get_linear_velocity().length();
    let mut leaving_mps = [0.0; FEELERS];
    // One question asked again and again: making a new one costs more than the ray.
    let query = PhysicsRayQueryParameters3D::create(place.origin, place.origin);
    let Some(mut query) = query else {
        return ([f32::INFINITY; FEELERS], leaving_mps);
    };
    query.set_collision_mask(GROUND_LAYER | CARS_LAYER);
    query.set_exclude(&exclude);
    let free = std::array::from_fn(|index| {
        let angle: f32 = FEELER_RAD[index];
        let (sin, cos) = angle.sin_cos();
        let way = place.basis * Vector3::new(-sin, 0.0, -cos);
        let ahead = if angle.abs() < 0.4 {
            FEELER_PER_MPS
        } else {
            0.0
        };
        let reach = FEELER_M + ahead * speed;
        let mut free = f32::INFINITY;
        for side in [-1.0, 1.0] {
            let from = place * Vector3::new(BUMPER_M.x * side, BUMPER_M.y, BUMPER_M.z);
            query.set_from(from);
            query.set_to(from + way * reach);
            let hit = space.intersect_ray(&query);
            let get = |key: &str| hit.get(key).and_then(|v| v.try_to::<Vector3>().ok());
            if let (Some(at), Some(normal)) = (get("position"), get("normal"))
                && normal.y < ROAD_UP
                && from.distance_to(at) < free
            {
                free = from.distance_to(at);
                let body = hit.get("collider");
                let body = body.and_then(|b| b.try_to::<Gd<RigidBody3D>>().ok());
                leaving_mps[index] = body.map_or(0.0, |b| b.get_linear_velocity().dot(way));
            }
        }
        free
    });
    (free, leaving_mps)
}
