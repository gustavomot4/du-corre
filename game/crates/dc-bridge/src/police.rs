//! `DcPolice`: gives `dc_police` its eyes and its cars.
//!
//! Patrols are ordinary traffic until one of them has seen enough. Then it
//! becomes a `DcCar` with a `Chaser` at the wheel, and calls the others on the
//! radio: every patrol the player goes past from then on joins in, those nearby
//! are sent, and more come from streets the player is not looking at. This node casts the rays that tell who sees whom
//! and what is in the way, works out the ways through the streets and tells the
//! scene what happened; the scene owns the cars, the lights and the words.

use dc_core::frame::Vec3;
use dc_police::{
    Cordon, Doings, FEELER_RAD, FEELERS, News, Offence, Phase, Posts, Pursuit, Quarry, Role, Scene,
    Trail, way_to,
};
use godot::classes::node::ProcessMode;
use godot::classes::{INode3D, Node3D, PhysicsDirectSpaceState3D, PhysicsRayQueryParameters3D};
use godot::prelude::*;

use crate::car::{DcCar, to_core, to_godot};
use crate::traffic::{CARS_LAYER, DcTraffic, GROUND_LAYER};
use crate::world::DcWorld;

/// Physics steps between two looks around, two rounds of feelers and two plans.
const LOOK_TICKS: u32 = 6;
const FEEL_TICKS: u32 = 3;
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
const DIRECT_M: f32 = 55.0;
const AT_THE_DOOR_M: f32 = 9.0;
/// Ground is solid up to about 260 m from the player: further back than this a
/// car has lost them, m, sooner if it also sees nothing.
const LOST_M: f32 = 225.0;
const LOST_UNSEEN_M: f32 = 165.0;
/// And this much further than it once was: on its way in it is far as well.
const FELL_BACK_M: f32 = 25.0;
/// Wedged somewhere for this long, s, it is of no more use than one far away.
const WEDGED_S: f32 = 4.0;
const WEDGED_MPS: f32 = 1.5;
const WEDGED_M: f32 = 25.0;
/// Between two cars that join, s; the first after a call comes sooner.
const BACKUP_S: f32 = 5.0;
const FIRST_S: f32 = 0.8;
const BACKUP_MPS: f32 = 13.0;
/// From behind it comes in this much faster than the player, m/s.
const CLOSING_MPS: f32 = 4.0;
/// Places tried for a car to come from, each time, and how many of those may
/// have no way to the player.
const TRIES: usize = 50;
const TOO_LONG: usize = 4;
/// No other car this close to where it comes in, m.
const ROOM_M: f32 = 8.0;
/// A place at least this far away may be in plain sight, m.
const TOO_FAR_TO_TELL_M: f32 = 165.0;
/// Longest way through the streets worth driving, m.
const WAY_M: f32 = 900.0;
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
    /// It is over; on its way out of the picture.
    Leaving,
}

struct Unit {
    car: Gd<DcCar>,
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
    /// Until the next car joins, s.
    backup_s: f32,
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
    /// go by and joins), "lost", "seen", "escaped" or "caught".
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

    /// One more car for the force. It waits out of the world until needed.
    #[func]
    fn enlist(&mut self, car: Gd<DcCar>) {
        let mut unit = Unit {
            car,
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
        self.nose_was = None;
        for index in 0..self.units.len() {
            self.retire(index);
        }
    }

    /// `{phase, level, suspicion, reason, door, search, search_s, center,
    /// radius, units, unit_ways, rounds, round_ways, way_out, gates, watched}`.
    /// `phase` is "calm", "chase" or "search"; `suspicion`,
    /// `door` (being pulled over) and `search` (time left to get away) go from 0
    /// to 1. `units` holds the cars with the siren on and `rounds` the patrols
    /// nearby that are not after the player: x and z, m, and where each heads.
    /// During a search `way_out` leads out of it, `gates` are the streets that
    /// leave the circle and `watched` those with police by them.
    #[func]
    fn status(&self) -> VarDictionary {
        let pursuit = &self.pursuit;
        let phase = match pursuit.phase() {
            Phase::Calm => "calm",
            Phase::Chase => "chase",
            Phase::Search => "search",
        };
        let chasing = self.units.iter().filter(|u| u.duty == Duty::Chasing);
        let (units, unit_ways) = seen_from_above(chasing.map(|u| u.car.get_global_transform()));
        let rounds = self.rounds(SHOWN_M).into_iter().map(|(_, at, _)| at);
        let (rounds, round_ways) = seen_from_above(rounds);
        let way_out: PackedVector2Array = self.way_out.iter().map(|p| flat(*p)).collect();
        let gates = |free: bool| -> PackedVector2Array {
            let gates = self.gates.iter().filter(|g| g.1 == free);
            gates.map(|g| flat(g.0)).collect()
        };
        let (free, watched) = (gates(true), gates(false));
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
        }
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
        let chasing = self.units.iter().filter(|u| u.duty == Duty::Chasing);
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
        let chasing = || self.units.iter().filter(|u| u.duty == Duty::Chasing);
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
            self.backup_s = BACKUP_S;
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

    /// How many the radio sends; those who see the player come on their own.
    fn wanted_units(&self) -> usize {
        usize::from(self.pursuit.level())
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
        // One that was leaving is still a car less than none.
        let free = [Duty::Off, Duty::Leaving].into_iter().find_map(|duty| {
            self.units
                .iter()
                .position(|u| u.duty == duty && u.car.bind().is_ready())
        });
        let (Some(index), Some(mut traffic)) = (free, self.traffic.clone()) else {
            return false;
        };
        if let Some(id) = id {
            traffic.bind_mut().take_out(id);
        }
        let (level, grip) = (self.pursuit.level(), self.grip);
        let unit = &mut self.units[index];
        let returning = unit.duty == Duty::Leaving && id.is_none();
        unit.duty = Duty::Chasing;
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
            if !returning {
                driven.launch(place, speed);
            }
            if let Some(chaser) = driven.chaser() {
                chaser.stand_down();
                chaser.brace(level, grip);
            }
            unit.crashed_mps = driven.crashed_mps();
        }
        traffic.bind_mut().make_way_for(car.clone().upcast());
        self.signals().joined().emit(&car);
        true
    }

    /// Cars that fell behind leave, others come, and each gets its place.
    fn manage(&mut self, passed_s: f32) {
        let level = self.pursuit.level();
        for index in 0..self.units.len() {
            let unit = &mut self.units[index];
            match unit.duty {
                Duty::Off => {}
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
                        || at.y < -100.0;
                    if lost || (wedged && !self.is_in_picture(at)) {
                        self.retire(index);
                        // Outrunning one buys some time.
                        self.backup_s = self.backup_s.max(BACKUP_S);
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
        if self.backup_s <= 0.0 && self.on_duty() < self.wanted_units() {
            let sent = self.send_patrol() || self.send_backup();
            self.backup_s = if sent { BACKUP_S } else { 1.0 };
        }
        let mut order: Vec<usize> = (0..self.units.len())
            .filter(|&i| self.units[i].duty == Duty::Chasing)
            .collect();
        order.sort_by(|a, b| self.units[*a].gap_m.total_cmp(&self.units[*b].gap_m));
        for (index, role) in order.into_iter().zip(Role::ALL) {
            let grip = self.grip;
            if let Some(chaser) = self.units[index].car.bind_mut().chaser() {
                chaser.brace(level, grip);
                chaser.take_role(role);
            }
        }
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
        // The first one comes up from behind, already at their speed; the others
        // from ahead.
        let speed = velocity.length();
        let behind = if others.is_empty() && speed > 3.0 {
            posts.behind(target, towards)
        } else {
            Vec::new()
        };
        let from_behind = behind.len();
        let around = posts.around(target, towards, &others);
        let mut found = None;
        let mut too_long = 0;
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
        found.is_some_and(|(place, speed)| self.join(place, speed, None))
    }

    /// It is over: sirens off, and everybody leaves.
    fn send_home(&mut self) {
        for index in 0..self.units.len() {
            if self.units[index].duty != Duty::Chasing {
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
            if unit.duty == Duty::Off {
                continue;
            }
            let mut car = unit.car.clone();
            if turn.is_multiple_of(FEEL_TICKS) {
                // Who leaves goes round the player like round anybody else.
                let after = player_rid.filter(|_| unit.duty == Duty::Chasing);
                let free = feelers(&mut space, &car, after, delta);
                if let Some(chaser) = car.bind_mut().chaser() {
                    chaser.feel(free);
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

/// Free distance in each direction, from both corners of the front bumper. The
/// player is not an obstacle: that is who they want.
fn feelers(
    space: &mut Gd<PhysicsDirectSpaceState3D>,
    car: &Gd<DcCar>,
    player: Option<Rid>,
    delta: f32,
) -> [f32; FEELERS] {
    let place = car.get_global_transform();
    // Until they are cast again the car will have moved a little.
    let place = place.translated(car.get_linear_velocity() * (delta * FEEL_TICKS as f32 * 0.5));
    let mut exclude = Array::<Rid>::new();
    exclude.push(car.get_rid());
    if let Some(player) = player {
        exclude.push(player);
    }
    let speed = car.get_linear_velocity().length();
    FEELER_RAD.map(|angle| {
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
            let Some(mut query) = PhysicsRayQueryParameters3D::create(from, from + way * reach)
            else {
                continue;
            };
            query.set_collision_mask(GROUND_LAYER | CARS_LAYER);
            query.set_exclude(&exclude);
            let hit = space.intersect_ray(&query);
            let get = |key: &str| hit.get(key).and_then(|v| v.try_to::<Vector3>().ok());
            if let (Some(at), Some(normal)) = (get("position"), get("normal"))
                && normal.y < ROAD_UP
            {
                free = free.min(from.distance_to(at));
            }
        }
        free
    })
}
