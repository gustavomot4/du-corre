//! `DcTraffic`: draws the cars and the people `dc_traffic` moves and gives a
//! body to the cars close enough to be hit.
//!
//! Every car on the streets is an instance of a few meshes, written in one go
//! per frame. Around the player some of them also get a rigid body, held still
//! by the simulation until something touches it; from then on physics has it.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;

use dc_traffic::{
    Act, Body, CarView, CrowdSettings, Doing, KINDS, Light, PATROL, People, Places, Pose, Riders,
    Settings, Spots, Traffic, Verdict, Wreck, parked_share,
};
use dc_world::signals::small_hours;
use dc_world::{City, Kerbs, Moment, Source, Spot, Weekday};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::node::PhysicsInterpolationMode;
use godot::classes::rigid_body_3d::FreezeMode;
use godot::classes::{
    CollisionShape3D, ConvexPolygonShape3D, INode3D, Mesh, MultiMesh, MultiMeshInstance3D, Node3D,
    PhysicsMaterial, PhysicsRayQueryParameters3D, PhysicsServer3D, ProjectSettings, RigidBody3D,
    geometry_instance_3d::ShadowCastingSetting,
};
use godot::prelude::*;

use crate::blow::{MOST_CONTACTS, blows};
use crate::car::DcCar;
use crate::crowd::Crowd;
use crate::street_racers::StreetRacers;

/// The layer of the ground, and the one of other cars and of posts: wheels must
/// not climb on them, so the suspension only looks at the first.
pub const GROUND_LAYER: u32 = 1;
pub const CARS_LAYER: u32 = 2;

/// Floats per instance: a 3×4 transform, a colour and four of our own.
const STRIDE: usize = 20;
/// How many cars can have a body at once, and how close they have to be, m.
const BODIES: usize = 30;
const BODY_REACH_M: f32 = 48.0;
/// The same around a police car in a hurry.
const SIREN_REACH_M: f32 = 26.0;
/// Wrecks and parked cars keep their body up to here, m.
const BODY_KEEP_M: f32 = 120.0;
const PARKED_REACH_M: f32 = 170.0;
/// Cars this close stand on the ground as it really is, m.
const LEVEL_REACH_M: f32 = 95.0;
/// Up to here a car is drawn with the finer body, m from its bumper.
const NEAR_REACH_M: f32 = 22.0;
/// And from here on with the plainest one.
const FAR_REACH_M: f32 = 58.0;
const HONK_AFTER_S: f32 = 3.5;
/// A bus is stronger than a car, but not by as much as it is heavier, kg.
const STIFF_AS_KG: f32 = 1500.0;
/// Blow that people on the sidewalk hear, m/s, and how long until the next one
/// is news again, s.
const LOUD_MPS: f32 = 1.0;
const NEWS_S: f32 = 0.8;
/// Slower than this a car is as good as standing for the motion blur, m/s.
const BLUR_FROM_MPS: f32 = 1.0;
/// Leaning on the horn counts as another one this often, s.
const INSIST_S: f32 = 1.6;
/// Part of the parked cars with an alarm, and how long it goes on, s.
const ALARMED: u32 = 45;
const ALARM_S: f32 = 14.0;
/// After a crash a driver takes this long to pull themselves together, s, and
/// needs this much room to the player, m.
const DAZED_S: f32 = 2.2;
const ROOM_M: f32 = 0.5;
/// From the middle of the player's kind of car to its bumpers and doors, m.
const CAR_M: (f32, f32, f32) = (2.05, 1.95, 0.83);
/// The player did it if they were this close to the patrol, m.
const RAMMED_M: f32 = 6.0;

/// A police car that stands at a post: the number of its place, with this added.
const POST: u32 = 1 << 31;
/// Posts are manned again when the player is this far, m, looked at every so
/// many steps.
const POST_HIDDEN_M: f32 = 320.0;
const POST_TICKS: u32 = 240;
/// Cars left at the kerb come and go with the hour further than this, m.
const KERB_HIDDEN_M: f32 = 220.0;

/// Bits of the third custom value, read by `traffic_car.gdshader`. Above them
/// comes the car's own random share.
const LIT: u32 = 1;
const BRAKING: u32 = 2;
const BLINK_RIGHT: u32 = 4;
const BLINK_LEFT: u32 = 8;
const SHARE_SHIFT: u32 = 4;
const SHARE_STEPS: u32 = 0xFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Moving(u32),
    Parked(u32),
}

struct Solid {
    body: Gd<RigidBody3D>,
    shape: Gd<CollisionShape3D>,
    held: Option<(Key, usize)>,
    /// Physics has it.
    loose: bool,
}

/// A car that was hit, until it leaves.
#[derive(Default)]
struct Hurt {
    wreck: Wreck,
    /// Until its driver leans on the horn, s.
    honk_in: Option<f32>,
    /// How long its alarm still goes on, s.
    alarm_s: f32,
}

/// The thread that reads the map, and where its result arrives.
type Reading = (Receiver<Result<Streets, String>>, JoinHandle<()>);

struct Streets {
    traffic: Traffic,
    spots: Spots,
    kerbs: Kerbs,
    /// Until there is something to draw them with.
    afoot: Option<(People, Riders)>,
    sources: Vec<Source>,
    shown: Vec<Spot>,
    /// Where the police keep a car.
    posts: Vec<Spot>,
}

/// One car as it will be drawn.
struct Drawn {
    kind: usize,
    at: Transform3D,
    style: u32,
    /// In a colour of its own, instead of the one of its style.
    paint: Option<[f32; 3]>,
    rolled: f32,
    steer: f32,
    lights: u32,
    /// `Wreck::code`.
    wreck: u32,
    /// A whole car is already there: only what lies on the ground is missing.
    whole: bool,
}

/// Fills the streets around the player with cars, moving and parked.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct DcTraffic {
    /// One per entry of `kinds()`.
    #[export]
    meshes: Array<Option<Gd<Mesh>>>,
    /// The same, for the ones next to the camera; without them all get the first.
    #[export]
    near_meshes: Array<Option<Gd<Mesh>>>,
    /// The same, for the ones down the street.
    #[export]
    far_meshes: Array<Option<Gd<Mesh>>>,
    /// Shadow and headlight pool, lying on the ground around the car.
    #[export]
    ground_mesh: Option<Gd<Mesh>>,
    /// Whoever walks; without it the sidewalks stay empty.
    #[export]
    person_mesh: Option<Gd<Mesh>>,
    /// The plain body of who is far away; without it everybody gets the first.
    #[export]
    person_far_mesh: Option<Gd<Mesh>>,
    /// Under those who ride along the avenue.
    #[export]
    bicycle_mesh: Option<Gd<Mesh>>,
    /// The dog of those who walk one, `dog_mesh.gd`.
    #[var]
    dog_mesh: Option<Gd<Mesh>>,
    /// Never more people than this.
    #[export]
    #[init(val = 240)]
    most_people: i32,
    /// Never more moving cars than this. 0 leaves only the parked ones.
    #[export]
    #[init(val = 110)]
    most: i32,
    /// Of the cars usually left along the kerb at this hour, how many there are.
    #[export]
    #[init(val = 1.0)]
    parked_share: f32,
    /// Whether cars can be hit. Without it the player goes through them.
    #[export]
    #[init(val = true)]
    solid: bool,
    #[export]
    lights_on: bool,
    /// Hour of the day, 0..24: how much traffic there is.
    #[export]
    #[init(val = 18.0)]
    hour: f32,
    /// Day of the week, 0 for Monday to 6 for Sunday: who is out.
    #[export]
    day: u8,
    player: Option<Gd<RigidBody3D>>,
    /// Other cars with a driver of their own: the police in a hurry.
    sirens: Vec<Gd<RigidBody3D>>,
    /// Who races in the street, with the cars they show.
    pub(crate) racers: StreetRacers,
    /// The patrol the player last ran into, until somebody asks.
    rammed: Option<u32>,
    reading: Option<Reading>,
    streets: Option<Streets>,
    /// The kinds, the ground under all of them, the kinds up close and the far ones.
    drawers: Vec<Gd<MultiMesh>>,
    crowd: Option<Crowd>,
    solids: Vec<Solid>,
    shapes: Vec<Gd<ConvexPolygonShape3D>>,
    /// How far the ground is from where the street graph says, at each axle.
    level: HashMap<Key, [f32; 2]>,
    parked: Vec<u32>,
    parked_at: Option<Vector3>,
    honked: HashMap<u32, f32>,
    /// Physics time since the cars last drove, which happens once per frame, s.
    ahead_s: f32,
    hurt: HashMap<Key, Hurt>,
    /// Since the last crash people heard, s.
    quiet_s: f32,
    /// The player's horn and high beam in the last frame, and since when the
    /// first is heard, s.
    pressed: [bool; 2],
    pressed_s: f32,
    /// Who honks back at the player, and in how long, s.
    answers: Vec<(f32, u32)>,
    ticks: u32,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for DcTraffic {
    fn ready(&mut self) {
        self.base_mut()
            .set_physics_interpolation_mode(PhysicsInterpolationMode::OFF);
        // motion_blur.gd looks for it by this name.
        self.base_mut().add_to_group("traffic");
    }

    fn process(&mut self, delta: f64) {
        self.receive();
        let Some(player) = self.player.clone().filter(Gd::is_instance_valid) else {
            return;
        };
        let around = player_body(&player);
        self.sirens.retain(Gd::is_instance_valid);
        let sirens: Vec<Body> = self.sirens.iter().map(player_body).collect();
        let rivals = self.racers.bodies();
        let Some(streets) = &mut self.streets else {
            return;
        };
        if let Some(crowd) = &mut self.crowd {
            let clock = streets.traffic.clock();
            let cars = streets.traffic.cars().collect();
            let mut loose = sliding(&self.solids);
            loose.extend(&sirens);
            loose.extend(&rivals);
            let day = Weekday::after(u32::from(self.day));
            crowd.set_moment(Moment::new(day, self.hour, self.lights_on));
            crowd.update(delta as f32, clock, &around, &loose, cars);
            let afoot = crowd.people.people().filter(|p| p.crossing);
            streets.traffic.watch_out_for(afoot.map(|p| p.at));
        }
        streets.traffic.set_hour(self.hour, self.lights_on);
        streets.traffic.make_way_for(sirens.into_iter());
        streets.traffic.watch_rivals(rivals.into_iter());
        streets.traffic.update(delta as f32, &around);
        // A car that was hit, or that physics has, stays where it is.
        let kept = |spot: u32| {
            let key = Key::Parked(spot);
            let has = |s: &Solid| s.loose && s.held.is_some_and(|h| h.0 == key);
            self.hurt.contains_key(&key) || self.solids.iter().any(has)
        };
        let (traffic, spots) = (&mut streets.traffic, &mut streets.spots);
        if !traffic
            .park_and_leave(delta as f32, &around, spots, kept)
            .is_empty()
        {
            self.parked_at = None;
        }
        self.ahead_s = 0.0;
        self.hear_player(&player, &around, delta as f32);
        self.complain(delta as f32);
        self.react(delta as f32);
        self.draw();
    }

    fn physics_process(&mut self, delta: f64) {
        let Some(player) = self.player.clone().filter(Gd::is_instance_valid) else {
            return;
        };
        if self.streets.is_none() {
            return;
        }
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks.is_multiple_of(6) {
            self.level_cars(player.get_global_position());
            if self.solid {
                self.hand_out_bodies(player.get_global_position());
            }
            self.drive_on(&player);
        }
        if self.ticks.is_multiple_of(POST_TICKS)
            && let Some(streets) = &mut self.streets
            && streets
                .spots
                .man_posts(point(player.get_global_position()), POST_HIDDEN_M)
        {
            self.parked_at = None;
        }
        if self.ticks.is_multiple_of(POST_TICKS) {
            let near = point(player.get_global_position());
            self.settle_kerbs(Some((near, KERB_HIDDEN_M)));
        }
        self.move_bodies(delta as f32);
        self.feel_contacts(&player, delta as f32);
        self.take_blows(player.get_global_position());
    }

    fn exit_tree(&mut self) {
        // The reader runs code of this library; it has to finish first.
        if let Some((_, reader)) = self.reading.take() {
            let _ = reader.join();
        }
    }
}

#[godot_api]
impl DcTraffic {
    /// Somebody lost their patience with the player.
    #[signal]
    fn honked(position: Vector3, style: i32);

    /// A parked car was hit and lets everybody know, for `seconds`.
    #[signal]
    fn alarmed(position: Vector3, style: i32, seconds: f64);

    /// Starts reading the streets of a map folder, the same one as `DcWorld`'s.
    /// Cars appear when it is done.
    #[func]
    fn open(&mut self, folder: GString) {
        if self.reading.is_some() || self.streets.is_some() {
            return;
        }
        let folder = ProjectSettings::singleton().globalize_path(&folder);
        let folder = PathBuf::from(folder.to_string());
        let settings = Settings {
            most: self.most.max(0) as usize,
            ..Settings::default()
        };
        let crowd = CrowdSettings {
            most: self.most_people.max(0) as usize,
            ..CrowdSettings::default()
        };
        let (send, receive) = channel();
        // Finding out who goes where after whom takes a while.
        let reader = std::thread::spawn(move || {
            let _ = send.send(read_streets(&folder, settings, crowd));
        });
        self.reading = Some((receive, reader));
    }

    /// Whose surroundings are kept busy.
    #[func]
    fn follow(&mut self, player: Option<Gd<RigidBody3D>>) {
        if let Some(mut car) = player.clone() {
            let mask = car.get_collision_mask();
            car.set_collision_mask(mask | CARS_LAYER);
        }
        self.player = player;
    }

    /// Empties the streets, for when the player jumps across the map.
    #[func]
    fn reset(&mut self) {
        if let Some(streets) = &mut self.streets {
            streets.traffic.clear();
        }
        if let Some(crowd) = &mut self.crowd {
            crowd.clear();
        }
        for solid in &mut self.solids {
            solid.release();
        }
        self.level.clear();
        self.hurt.clear();
        self.parked_at = None;
    }

    /// Cars at the kerb as the hour asks for, near the player too: only for
    /// when nobody can see the streets.
    #[func]
    fn settle(&mut self) {
        self.settle_kerbs(None);
    }

    /// Something crashed at `position`: whoever is on foot around it looks.
    #[func]
    fn startle(&mut self, position: Vector3) {
        if self.quiet_s < NEWS_S {
            return;
        }
        self.quiet_s = 0.0;
        if let Some(crowd) = &mut self.crowd {
            crowd.people.startle(point(position));
        }
    }

    /// Closes the streets to moving cars, as for a race, or opens them again.
    #[func]
    fn close_streets(&mut self, closed: bool) {
        let most = if closed { 0 } else { self.most.max(0) as usize };
        if let Some(streets) = &mut self.streets {
            streets.traffic.set_most(most);
            if closed {
                self.reset();
            }
        }
    }

    /// Whether the streets were read and cars can appear.
    #[func]
    pub fn is_open(&self) -> bool {
        self.streets.is_some()
    }

    /// Time shown by the traffic lights, s.
    #[func]
    fn clock(&self) -> f64 {
        self.streets.as_ref().map_or(0.0, |s| s.traffic.clock())
    }

    /// Whether it is so late that some traffic lights only blink.
    #[func]
    fn is_late(&self) -> bool {
        small_hours(self.hour)
    }

    /// What drives around: `{name, model, axles, nose, tail, half_width, height}`, m.
    /// `model` is the car of the game it is, or empty; `nose` and `tail` are measured
    /// from the front axle.
    #[func]
    fn kinds() -> Array<VarDictionary> {
        KINDS
            .iter()
            .map(|k| {
                vdict! {
                    "name" => k.name,
                    "model" => k.model,
                    "axles" => k.axles_m,
                    "nose" => k.nose_m,
                    "tail" => k.tail_m,
                    "half_width" => k.half_width_m,
                    "height" => k.height_m,
                }
            })
            .collect()
    }

    /// The cars being driven: `{id: int, position: Vector3, speed: float,
    /// kind: int, loose: bool, damage: float}`, nearest first, at most `count`. `damage` is
    /// how deep the worst dent is, 0..1.
    #[func]
    fn nearest(&self, position: Vector3, count: i32) -> Array<VarDictionary> {
        let Some(streets) = &self.streets else {
            return Array::new();
        };
        let mut cars: Vec<(f32, CarView)> = streets
            .traffic
            .cars()
            .map(|c| (vector(c.pose.middle()).distance_to(position), c))
            .collect();
        cars.sort_by(|a, b| a.0.total_cmp(&b.0));
        cars.iter()
            .take(count.max(0) as usize)
            .map(|(_, car)| {
                vdict! {
                    "id" => i64::from(car.id),
                    "position" => vector(car.pose.middle()),
                    "speed" => car.speed,
                    "kind" => car.kind as i32,
                    "loose" => car.doing == Doing::Loose,
                    "damage" => self
                        .hurt
                        .get(&Key::Moving(car.id))
                        .map_or(0.0, |h| h.wreck.worst()),
                }
            })
            .collect()
    }

    /// What moves around `eye`, for the motion blur: the nearest `count` cars within
    /// `reach`, five vectors each. The middle of the box around the car, its half axes
    /// to the right, up and back, and the velocity.
    #[func]
    fn moving_boxes(&self, eye: Vector3, reach: f32, count: i32) -> PackedVector3Array {
        let Some(streets) = &self.streets else {
            return PackedVector3Array::new();
        };
        let mut near: Vec<(f32, CarView)> = streets
            .traffic
            .cars()
            .filter(|c| c.speed.abs() > BLUR_FROM_MPS || c.doing == Doing::Loose)
            .map(|c| (vector(c.pose.middle()).distance_to(eye), c))
            .filter(|(far, _)| *far < reach)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.iter()
            .take(count.max(0) as usize)
            .flat_map(|(_, car)| {
                let key = Key::Moving(car.id);
                let thrown = self
                    .solids
                    .iter()
                    .find(|s| s.loose && s.held.is_some_and(|(k, _)| k == key));
                let (at, velocity) = match thrown {
                    Some(solid) => {
                        let mut body = solid.body.clone();
                        (
                            body.get_global_transform_interpolated(),
                            body.get_linear_velocity(),
                        )
                    }
                    None => {
                        let at = stand(&car.pose, self.level.get(&key));
                        (at, -at.basis.col_c() * car.speed)
                    }
                };
                box_of(&at, car.kind, velocity)
            })
            .collect()
    }

    #[func]
    fn count(&self) -> i32 {
        self.streets
            .as_ref()
            .map_or(0, |s| s.traffic.cars().count() as i32)
    }

    /// Where the engine was on the nearest cars that will not run again, at most
    /// `count` of them.
    #[func]
    fn dead_noses(&self, position: Vector3, count: i32) -> PackedVector3Array {
        let mut noses: Vec<(f32, Vector3)> = self
            .solids
            .iter()
            .filter(|s| s.loose)
            .filter_map(|solid| {
                let (key, kind) = solid.held?;
                let hurt = self.hurt.get(&key)?;
                if hurt.wreck.drives() {
                    return None;
                }
                let ahead = KINDS[kind].axles_m * 0.5 + KINDS[kind].nose_m * 0.5;
                let nose = Vector3::new(0.0, 0.8, -ahead);
                let at = solid.body.get_global_transform() * nose;
                Some((at.distance_to(position), at))
            })
            .collect();
        noses.sort_by(|a, b| a.0.total_cmp(&b.0));
        noses.truncate(count.max(0) as usize);
        noses.iter().map(|(_, at)| *at).collect()
    }

    /// Where music comes from: `position`, `heading`, `tune` in the order of
    /// `dc_world::Tune`, `indoors`, and `when`: 0 always, 1 by day, 2 at night.
    #[func]
    fn sources(&self) -> Array<VarDictionary> {
        let sources = self.streets.iter().flat_map(|s| &s.sources);
        sources
            .map(|source| {
                let [hx, hz] = source.spot.heading;
                vdict! {
                    "position" => vector(source.spot.at),
                    "heading" => Vector3::new(hx, 0.0, hz),
                    "tune" => source.tune as i32,
                    "when" => source.when as i32,
                    "indoors" => source.indoors,
                }
            })
            .collect()
    }

    /// The places of the cars brought to the meeting point, -Z ahead.
    #[func]
    fn shown_cars(&self) -> Array<Transform3D> {
        let spots = self.streets.iter().flat_map(|s| &s.shown);
        spots
            .map(|spot| {
                let [hx, hz] = spot.heading;
                let basis = Basis::looking_at(Vector3::new(hx, 0.0, hz));
                Transform3D::new(basis, vector(spot.at))
            })
            .collect()
    }

    /// Where the police keep a car standing, (x, z).
    #[func]
    fn police_posts(&self) -> PackedVector2Array {
        let posts = self.streets.iter().flat_map(|s| &s.posts);
        posts
            .map(|post| Vector2::new(post.at[0], post.at[2]))
            .collect()
    }

    /// Whoever rides a bicycle near the player: `position` and `speed`.
    #[func]
    fn riders(&self) -> Array<VarDictionary> {
        let riders = self.crowd.iter().flat_map(|c| c.riders.riders());
        riders
            .map(|r| vdict! { "position" => vector(r.at), "speed" => r.speed })
            .collect()
    }

    /// Where people stand or sit talking around `at`: the middle of them, and
    /// in `w` how many there are, the furthest counting less. Zero without any.
    #[func]
    fn talk_around(&self, at: Vector3, reach: f32) -> Vector4 {
        let mut sum = Vector4::ZERO;
        for person in self.crowd.iter().flat_map(|c| c.people.people()) {
            let there = vector(person.at);
            let share = 1.0 - there.distance_to(at) / reach;
            if share > 0.0 && matches!(person.act, Act::Talking | Act::Sitting | Act::Resting) {
                sum += Vector4::new(there.x, there.y, there.z, 1.0) * share;
            }
        }
        if sum.w <= 0.0 {
            return Vector4::ZERO;
        }
        Vector4::new(sum.x / sum.w, sum.y / sum.w, sum.z / sum.w, sum.w)
    }

    /// The people around: `{position: Vector3, speed: float, doing: String,
    /// crossing: bool}`, in no order.
    #[func]
    fn people(&self) -> Array<VarDictionary> {
        self.crowd
            .iter()
            .flat_map(|c| c.people.people())
            .map(|p| {
                vdict! {
                    "id" => p.id,
                    "position" => vector(p.at),
                    "speed" => p.speed,
                    "doing" => format!("{:?}", p.act),
                    "crossing" => p.crossing,
                }
            })
            .collect()
    }
}

impl DcTraffic {
    /// A police car in a hurry: traffic makes room for it, people keep off and
    /// held cars give when it hits them, as with the player.
    pub fn make_way_for(&mut self, mut car: Gd<RigidBody3D>) {
        let mask = car.get_collision_mask();
        car.set_collision_mask(mask | CARS_LAYER);
        if !self.sirens.contains(&car) {
            self.sirens.push(car);
        }
    }

    /// It is an ordinary car again, or gone.
    pub fn forget(&mut self, car: &Gd<RigidBody3D>) {
        self.sirens.retain(|c| c != car);
    }

    /// The patrols on duty, on their rounds and at their posts: id, place and
    /// speed, m/s.
    pub fn patrols(&self) -> Vec<(u32, Transform3D, f32)> {
        let Some(streets) = &self.streets else {
            return Vec::new();
        };
        let place = |key: Key, pose: &Pose| {
            let holds = |s: &&Solid| s.loose && s.held.is_some_and(|h| h.0 == key);
            self.solids.iter().find(holds).map_or_else(
                || stand(pose, self.level.get(&key)),
                |s| s.body.get_global_transform(),
            )
        };
        let cars = streets.traffic.cars().filter(|c| c.kind == PATROL);
        let rounds = cars.map(|c| (c.id, place(Key::Moving(c.id), &c.pose), c.speed));
        let spots = &streets.spots;
        let manned = spots.posts().iter().filter(|s| spots.is_taken(**s));
        let posts = manned.map(|&spot| {
            let pose = &spots.all[spot as usize];
            (spot | POST, place(Key::Parked(spot), pose), 0.0)
        });
        rounds.chain(posts).collect()
    }

    /// Whether a patrol, by its id, stands at a post.
    pub fn is_post(id: u32) -> bool {
        id & POST != 0
    }

    /// No traffic within `room` metres of `at`.
    pub fn is_clear(&self, at: Vector3, room: f32) -> bool {
        self.streets.as_ref().is_none_or(|streets| {
            let mut cars = streets.traffic.cars();
            cars.all(|car| vector(car.pose.middle()).distance_to(at) > room)
        })
    }

    /// Sends away the traffic within `room` metres of `at`. For where nobody
    /// looks: the cars are simply gone.
    pub fn clear_street(&mut self, at: Vector3, room: f32) {
        let Some(streets) = &self.streets else {
            return;
        };
        let near = streets
            .traffic
            .cars()
            .filter(|car| vector(car.pose.middle()).distance_to(at) < room);
        let ids: Vec<u32> = near.map(|car| car.id).collect();
        for id in ids {
            self.take_out(id);
        }
    }

    /// The patrol leaves the traffic: from here on it is a `DcCar`.
    pub fn take_out(&mut self, id: u32) {
        let key = if Self::is_post(id) {
            Key::Parked(id & !POST)
        } else {
            Key::Moving(id)
        };
        for solid in &mut self.solids {
            if solid.held.is_some_and(|h| h.0 == key) {
                solid.release();
            }
        }
        let Some(streets) = &mut self.streets else {
            return;
        };
        match key {
            Key::Moving(id) => streets.traffic.take_out(id),
            Key::Parked(spot) => {
                streets.spots.empty(spot);
                self.parked.retain(|s| *s != spot);
            }
        }
    }

    /// The simulation, once the streets are there.
    pub(crate) fn simulation(&mut self) -> Option<&mut Traffic> {
        self.streets.as_mut().map(|s| &mut s.traffic)
    }

    pub(crate) fn streets_open(&self) -> Option<&Traffic> {
        self.streets.as_ref().map(|s| &s.traffic)
    }

    /// Every car being driven, and where it stands on the ground.
    pub(crate) fn cars(&self) -> Vec<(CarView, Transform3D)> {
        let cars = self.streets.iter().flat_map(|s| s.traffic.cars());
        cars.map(|car| {
            let at = stand(&car.pose, self.level.get(&Key::Moving(car.id)));
            (car, at)
        })
        .collect()
    }

    /// The cars the simulation does not drive: the player, the police in a hurry and
    /// those who race.
    pub(crate) fn minded_bodies(&self) -> impl Iterator<Item = &Gd<RigidBody3D>> {
        let all = self.player.iter().chain(&self.sirens);
        all.chain(&self.racers.away)
            .filter(|car| car.is_instance_valid())
    }

    /// The patrol the player ran into since the last call.
    pub fn take_rammed(&mut self) -> Option<u32> {
        self.rammed.take()
    }

    /// What the rules say about a car whose nose went from `was` to `now`.
    pub fn judge(&self, was: Vector3, now: Vector3, heading: Vector3) -> Verdict {
        let flat = heading.x.hypot(heading.z).max(1e-3);
        let heading = [heading.x / flat, heading.z / flat];
        self.streets.as_ref().map_or_else(Verdict::default, |s| {
            s.traffic.judge(point(was), point(now), heading)
        })
    }

    fn receive(&mut self) {
        let Some((receiver, _)) = &self.reading else {
            return;
        };
        let Ok(result) = receiver.try_recv() else {
            return;
        };
        if let Some((_, reader)) = self.reading.take() {
            let _ = reader.join();
        }
        match result {
            Ok(streets) => {
                self.streets = Some(streets);
                self.settle_kerbs(None);
                self.prepare();
            }
            Err(why) => godot_warn!("DcTraffic: no traffic: {why}"),
        }
    }

    /// Fills the kerbs for this hour, but for what is closer than some metres
    /// to `seen`.
    fn settle_kerbs(&mut self, seen: Option<([f32; 3], f32)>) {
        let Some(streets) = &mut self.streets else {
            return;
        };
        let (hour, scale, kerbs) = (self.hour, self.parked_share, streets.kerbs);
        let share = |bars| parked_share(kerbs, hour, bars) * scale;
        let hurt = &self.hurt;
        let kept = |spot| hurt.contains_key(&Key::Parked(spot));
        if streets.spots.settle(share, seen, kept) {
            self.parked_at = None;
        }
    }

    fn prepare(&mut self) {
        let meshes = self.meshes.iter_shared().chain([self.ground_mesh.clone()]);
        let meshes = meshes.chain(self.near_meshes.iter_shared());
        let meshes = meshes.chain(self.far_meshes.iter_shared());
        for mesh in meshes.collect::<Vec<_>>() {
            let mut many = MultiMesh::new_gd();
            many.set_transform_format(TransformFormat::TRANSFORM_3D);
            many.set_use_colors(true);
            many.set_use_custom_data(true);
            if let Some(mesh) = &mesh {
                many.set_mesh(mesh);
            }
            let mut node = MultiMeshInstance3D::new_alloc();
            node.set_multimesh(&many);
            node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            // What is out of sight is not even written.
            let everywhere = Vector3::splat(1e5);
            node.set_custom_aabb(Aabb::new(-everywhere, everywhere * 2.0));
            self.base_mut().add_child(&node);
            self.drawers.push(many);
        }
        let afoot = self.streets.as_mut().and_then(|s| s.afoot.take());
        if let (Some((people, riders)), Some(mesh)) = (afoot, self.person_mesh.clone()) {
            let (bicycle, dog) = (self.bicycle_mesh.clone(), self.dog_mesh.clone());
            let plain = self.person_far_mesh.clone().unwrap_or_else(|| mesh.clone());
            let bodies = [&mesh, &plain];
            let (crowd, nodes) = Crowd::new(people, riders, bodies, bicycle.as_ref(), dog.as_ref());
            for node in nodes {
                self.base_mut().add_child(&node);
            }
            self.crowd = Some(crowd);
        }
        self.shapes = KINDS
            .iter()
            .map(|k| hull(k.axles_m, k.nose_m, k.tail_m, k.half_width_m, k.height_m))
            .collect();
        let mut rubber = PhysicsMaterial::new_gd();
        rubber.set_friction(0.55);
        rubber.set_bounce(0.05);
        for _ in 0..BODIES {
            let mut body = RigidBody3D::new_alloc();
            body.set_freeze_mode(FreezeMode::KINEMATIC);
            body.set_freeze_enabled(true);
            body.set_collision_layer(0);
            body.set_collision_mask(0);
            body.set_physics_material_override(&rubber);
            body.set_max_contacts_reported(MOST_CONTACTS);
            body.set_physics_interpolation_mode(PhysicsInterpolationMode::ON);
            body.set_position(Vector3::new(0.0, -500.0, 0.0));
            let shape = CollisionShape3D::new_alloc();
            body.add_child(&shape);
            self.base_mut().add_child(&body);
            self.solids.push(Solid {
                body,
                shape,
                held: None,
                loose: false,
            });
        }
    }

    // --- drawing ---

    fn draw(&mut self) {
        let camera = self.base().get_viewport().and_then(|v| v.get_camera_3d());
        let eye = camera
            .as_ref()
            .map_or(Vector3::ZERO, |c| c.get_global_position());
        let frustum: Vec<Plane> = camera
            .map(|c| c.get_frustum().iter_shared().collect())
            .unwrap_or_default();
        let seen = |p: Vector3, r: f32| frustum.iter().all(|plane| plane.distance_to(p) < r);
        if let Some(crowd) = &mut self.crowd {
            crowd.draw(eye, seen);
        }
        let Some(streets) = &self.streets else {
            return;
        };
        let lit = if self.lights_on { LIT } else { 0 };
        let now = streets.traffic.clock();
        let mut loose: HashMap<Key, Transform3D> = HashMap::new();
        for solid in self.solids.iter_mut().filter(|s| s.loose) {
            if let Some((key, _)) = solid.held {
                loose.insert(key, solid.body.get_global_transform_interpolated());
            }
        }
        let wreck = |key: &Key| self.hurt.get(key).map_or(0, |h| h.wreck.code());
        let mut all: Vec<Drawn> = Vec::with_capacity(200);
        for car in streets.traffic.cars() {
            let key = Key::Moving(car.id);
            let at = loose
                .get(&key)
                .copied()
                .unwrap_or_else(|| stand(&car.pose, self.level.get(&key)));
            let whole = self.racers.show(&car, at, eye);
            if !seen(at.origin, if KINDS[car.kind].bus { 8.0 } else { 20.0 }) {
                continue;
            }
            let flash = (now * 1.5 + f64::from(car.style % 97) * 0.13).fract() < 0.5;
            let mut lights = lit;
            if car.braking {
                lights |= BRAKING;
            }
            if flash {
                lights |= match (car.doing, car.blink) {
                    (Doing::Loose, _) => BLINK_LEFT | BLINK_RIGHT,
                    (_, 1) => BLINK_RIGHT,
                    (_, -1) => BLINK_LEFT,
                    (_, 2) => BLINK_LEFT | BLINK_RIGHT,
                    _ => 0,
                };
            }
            all.push(Drawn {
                kind: car.kind,
                at,
                style: car.style,
                paint: car.racer.and_then(|r| self.racers.paint(r.who)),
                rolled: car.driven_m,
                steer: car.steer,
                lights,
                wreck: wreck(&key),
                whole,
            });
        }
        for index in &self.parked {
            let key = Key::Parked(*index);
            let at = loose.get(&key).copied().unwrap_or_else(|| {
                stand(&streets.spots.all[*index as usize], self.level.get(&key))
            });
            if seen(at.origin, 3.0) {
                let (kind, style) = streets.spots.look(*index);
                all.push(Drawn {
                    kind,
                    at,
                    style,
                    paint: None,
                    rolled: 0.0,
                    steer: 0.0,
                    lights: if self.hurt.get(&key).is_some_and(|h| h.alarm_s > 0.0)
                        && now.fract() < 0.5
                    {
                        BLINK_LEFT | BLINK_RIGHT
                    } else {
                        0
                    },
                    wreck: wreck(&key),
                    whole: false,
                });
            }
        }
        let up_close = KINDS.len() + 1;
        let far_off = up_close + KINDS.len();
        let mut buffers = vec![Vec::new(); self.drawers.len().max(up_close)];
        for car in &all {
            let k = &KINDS[car.kind];
            let away = car.at.origin.distance_to(eye) - k.tail_m * 0.5;
            let body = car.kind
                + if away < NEAR_REACH_M && buffers.len() > up_close {
                    up_close
                } else if away > FAR_REACH_M && buffers.len() > far_off {
                    far_off
                } else {
                    0
                };
            if !car.whole {
                write(&mut buffers[body], car, car.at);
            }
            // The ground mesh is made for a car of 1 × 1 m with its lamps 1 m up.
            let long = k.nose_m + k.tail_m;
            let middle = long * 0.5 - k.nose_m - k.axles_m * 0.5;
            let mut at = car.at.translated_local(Vector3::new(0.0, 0.0, middle));
            let size = Vector3::new(k.half_width_m * 2.0, k.lamps_m, long);
            at.basis = at.basis * Basis::from_scale(size);
            if car.at.basis.col_b().y > 0.8 {
                write(&mut buffers[KINDS.len()], car, at);
            }
        }
        for (many, mut data) in self.drawers.iter_mut().zip(buffers) {
            let count = data.len() / STRIDE;
            let room = many.get_instance_count() as usize;
            if count > room || room == 0 {
                many.set_instance_count(count.next_multiple_of(32).max(32) as i32);
            }
            data.resize(many.get_instance_count() as usize * STRIDE, 0.0);
            many.set_buffer(&PackedFloat32Array::from(data));
            many.set_visible_instance_count(count as i32);
        }
    }

    // --- bodies ---

    /// The street graph gives one height for the whole width of the road; near
    /// the player the tyres have to touch the ground.
    fn level_cars(&mut self, near: Vector3) {
        let Some(streets) = &self.streets else {
            return;
        };
        if self.parked_at.is_none_or(|at| at.distance_to(near) > 15.0) {
            self.parked = streets.spots.near([near.x, near.y, near.z], PARKED_REACH_M);
            self.parked_at = Some(near);
        }
        let Some(mut space) = self
            .base()
            .get_world_3d()
            .and_then(|w| w.get_direct_space_state())
        else {
            return;
        };
        let mut height = |p: [f32; 3]| {
            let from = vector(p) + Vector3::UP * 1.6;
            let mut query = PhysicsRayQueryParameters3D::create(from, from - Vector3::UP * 4.0)?;
            query.set_collision_mask(GROUND_LAYER);
            let hit = space.intersect_ray(&query);
            let at = hit.get("position")?.try_to::<Vector3>().ok()?;
            Some((at.y - p[1]).clamp(-0.6, 0.6))
        };
        let mut fresh = HashMap::with_capacity(self.level.len());
        for car in streets.traffic.cars().filter(|c| c.doing == Doing::Driving) {
            let pose = car.pose;
            if vector(pose.front).distance_to(near) > LEVEL_REACH_M {
                continue;
            }
            let key = Key::Moving(car.id);
            let before = self.level.get(&key);
            let mut level = [height(pose.front), height(pose.rear)].map(|h| h.unwrap_or(0.0));
            if let Some(before) = before {
                for (now, old) in level.iter_mut().zip(before) {
                    *now = old + (*now - old) * 0.45;
                }
            }
            fresh.insert(key, level);
        }
        for index in &self.parked {
            let key = Key::Parked(*index);
            // They do not move: once is enough, when the ground is there.
            if let Some(level) = self.level.get(&key) {
                fresh.insert(key, *level);
                continue;
            }
            let pose = streets.spots.all[*index as usize];
            if vector(pose.front).distance_to(near) < LEVEL_REACH_M
                && let (Some(front), Some(rear)) = (height(pose.front), height(pose.rear))
            {
                fresh.insert(key, [front, rear]);
            }
        }
        self.level = fresh;
    }

    fn hand_out_bodies(&mut self, near: Vector3) {
        let Some(streets) = &self.streets else {
            return;
        };
        // Whoever is in a hurry somewhere else runs into them too.
        let hurried: Vec<Vector3> = self
            .sirens
            .iter()
            .chain(&self.racers.away)
            .filter(|s| s.is_instance_valid())
            .map(|s| s.get_global_position())
            .collect();
        let distance = |at: Vector3| {
            let to = |place: &Vector3| at.distance_to(*place) + BODY_REACH_M - SIREN_REACH_M;
            hurried.iter().map(to).fold(at.distance_to(near), f32::min)
        };
        let mut wanted: Vec<(f32, Key, usize)> = Vec::new();
        let mut alive: HashSet<u32> = HashSet::new();
        for car in streets.traffic.cars() {
            alive.insert(car.id);
            let away = distance(vector(car.pose.middle()));
            if away < BODY_REACH_M && car.doing == Doing::Driving {
                wanted.push((away, Key::Moving(car.id), car.kind));
            }
        }
        for index in &self.parked {
            let away = distance(vector(streets.spots.all[*index as usize].middle()));
            if away < BODY_REACH_M {
                wanted.push((away, Key::Parked(*index), streets.spots.look(*index).0));
            }
        }
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        wanted.truncate(BODIES);
        let keep: HashSet<Key> = wanted.iter().map(|w| w.1).collect();
        let mut held = HashSet::new();
        for solid in &mut self.solids {
            let Some((key, _)) = solid.held else {
                continue;
            };
            let stays = if solid.loose {
                let away = solid.body.get_global_position().distance_to(near);
                away < BODY_KEEP_M && !matches!(key, Key::Moving(id) if !alive.contains(&id))
            } else {
                keep.contains(&key)
            };
            if stays {
                held.insert(key);
            } else {
                solid.release();
            }
        }
        // A parked car goes back to its place in one piece.
        self.hurt.retain(|key, _| match key {
            Key::Moving(id) => alive.contains(id),
            Key::Parked(_) => held.contains(key),
        });
        let mut free = self.solids.iter_mut().filter(|s| s.held.is_none());
        for (_, key, kind) in wanted.into_iter().filter(|w| !held.contains(&w.1)) {
            let Some(solid) = free.next() else {
                break;
            };
            solid.held = Some((key, kind));
            solid.shape.set_shape(&self.shapes[kind]);
            solid.body.set_mass(KINDS[kind].mass_kg);
            solid.body.set_collision_layer(CARS_LAYER);
            solid.body.set_collision_mask(GROUND_LAYER | CARS_LAYER);
            if let Key::Parked(index) = key {
                let pose = streets.spots.all[index as usize];
                let at = stand(&pose, self.level.get(&key));
                solid.body.set_global_transform(at);
                solid.body.reset_physics_interpolation();
            }
        }
    }

    /// Puts the held bodies where their cars will be at the end of this step.
    fn move_bodies(&mut self, delta: f32) {
        self.ahead_s += delta;
        let ahead_s = self.ahead_s.min(0.1);
        let Some(streets) = &mut self.streets else {
            return;
        };
        let poses: HashMap<u32, CarView> = streets.traffic.cars().map(|c| (c.id, c)).collect();
        for solid in &mut self.solids {
            let Some((Key::Moving(id), kind)) = solid.held else {
                continue;
            };
            if solid.loose {
                let at = solid.body.get_global_transform();
                let ahead = -at.basis.col_c() * (KINDS[kind].axles_m * 0.5);
                let pose = Pose {
                    front: point(at.origin + ahead),
                    rear: point(at.origin - ahead),
                };
                let speed = solid.body.get_linear_velocity().length();
                streets.traffic.place(id, pose, speed);
            } else if let Some(car) = poses.get(&id) {
                let mut at = stand(&car.pose, self.level.get(&Key::Moving(id)));
                at.origin -= at.basis.col_c() * (car.speed * ahead_s);
                solid.body.set_global_transform(at);
            }
        }
    }

    /// Lets go of every held car that something is about to run into.
    fn feel_contacts(&mut self, player: &Gd<RigidBody3D>, delta: f32) {
        let Some(streets) = &mut self.streets else {
            return;
        };
        // The held ones already are where this step ends, so everybody else has
        // to be looked at there too: a car let go one step late has been a wall.
        let soon = |body: &Gd<RigidBody3D>| {
            let mut at = body.get_global_transform();
            at.origin += body.get_linear_velocity() * delta;
            at
        };
        let (nose, tail, half) = CAR_M;
        let mut movers: Vec<(Footprint, Vector3)> = std::iter::once(player)
            .chain(
                self.sirens
                    .iter()
                    .chain(&self.racers.away)
                    .filter(|s| s.is_instance_valid()),
            )
            .map(|car| {
                let print = Footprint::new(&soon(car), nose, tail, half);
                (print, car.get_linear_velocity())
            })
            .collect();
        for solid in self.solids.iter().filter(|s| s.loose) {
            let velocity = solid.body.get_linear_velocity();
            if let Some((_, kind)) = solid.held.filter(|_| velocity.length() > 1.5) {
                movers.push((footprint(&soon(&solid.body), kind), velocity));
            }
        }
        let speeds: HashMap<u32, f32> = streets.traffic.cars().map(|c| (c.id, c.speed)).collect();
        for solid in self.solids.iter_mut().filter(|s| !s.loose) {
            let Some((key, kind)) = solid.held else {
                continue;
            };
            let at = solid.body.get_global_transform();
            let speed = match key {
                Key::Moving(id) => speeds.get(&id).copied().unwrap_or(0.0),
                Key::Parked(_) => 0.0,
            };
            let velocity = -at.basis.col_c() * speed;
            let own = footprint(&at, kind);
            let hit = movers.iter().any(|(other, theirs)| {
                let margin = 0.06 + (*theirs - velocity).length() * delta * 1.2;
                own.touches(other, margin)
            });
            if hit {
                solid.loose = true;
                solid.body.set_freeze_enabled(false);
                let mut start = at;
                start.origin -= velocity * delta;
                solid.body.set_global_transform(start);
                solid.body.set_linear_velocity(velocity);
                solid.body.set_angular_velocity(Vector3::ZERO);
                if let Key::Moving(id) = key {
                    streets.traffic.loosen(id);
                }
            }
        }
    }

    /// What the cars physics has ran into.
    fn take_blows(&mut self, player: Vector3) {
        let mut server = PhysicsServer3D::singleton();
        let mut loudest: Option<(f32, Vector3)> = None;
        let mut alarms = Vec::new();
        for solid in self.solids.iter().filter(|s| s.loose) {
            let Some((key, kind)) = solid.held else {
                continue;
            };
            let Some(state) = server.body_get_direct_state(solid.body.get_rid()) else {
                continue;
            };
            let mass = KINDS[kind].mass_kg.min(STIFF_AS_KG);
            for blow in blows(&state, mass) {
                let hurt = self.hurt.entry(key).or_default();
                let middle = blow.middle();
                let marked =
                    hurt.wreck
                        .take(&KINDS[kind], point(middle), point(blow.push), blow.speed);
                let at = state.get_transform() * middle;
                if blow.speed > LOUD_MPS && loudest.is_none_or(|(speed, _)| blow.speed > speed) {
                    loudest = Some((blow.speed, at));
                }
                if !marked {
                    continue;
                }
                match key {
                    Key::Moving(id) if kind == PATROL => {
                        // They have something louder than a horn.
                        if at.distance_to(player) < RAMMED_M {
                            self.rammed = Some(id);
                        }
                    }
                    Key::Parked(index) if kind == PATROL => {
                        if at.distance_to(player) < RAMMED_M {
                            self.rammed = Some(index | POST);
                        }
                    }
                    Key::Moving(id) if hurt.honk_in.is_none() => {
                        hurt.honk_in = Some(0.5 + (id % 8) as f32 * 0.12);
                    }
                    Key::Parked(index) if hurt.alarm_s <= 0.0 => {
                        let look = self.streets.as_ref().map(|s| s.spots.look(index));
                        let style = look.map_or(index, |(_, style)| style) >> 9;
                        if style % 100 < ALARMED {
                            hurt.alarm_s = ALARM_S;
                            alarms.push((at, (style & 0xFFFF) as i32));
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some((_, at)) = loudest {
            self.startle(at);
        }
        for (at, style) in alarms {
            self.signals().alarmed().emit(at, style, f64::from(ALARM_S));
        }
    }

    /// Drivers whose car still runs go back to their lane.
    fn drive_on(&mut self, player: &Gd<RigidBody3D>) {
        let Some(streets) = &mut self.streets else {
            return;
        };
        let ready: HashMap<u32, f32> = streets
            .traffic
            .cars()
            .filter(|c| c.doing == Doing::Loose)
            .map(|c| (c.id, c.still_s - (c.style % 40) as f32 * 0.07))
            .collect();
        let player = Footprint::new(&player.get_global_transform(), 1.95, 1.95, 0.83);
        for solid in self.solids.iter_mut().filter(|s| s.loose) {
            let Some((Key::Moving(id), kind)) = solid.held else {
                continue;
            };
            let key = Key::Moving(id);
            let at = solid.body.get_global_transform();
            let able = ready.get(&id).is_some_and(|still| *still > DAZED_S)
                && at.basis.col_b().y > 0.96
                && self.hurt.get(&key).is_none_or(|h| h.wreck.drives())
                && !footprint(&at, kind).touches(&player, ROOM_M);
            if able && let Some(above) = streets.traffic.rejoin(id) {
                solid.loose = false;
                solid.body.set_freeze_enabled(true);
                self.level.insert(key, [above, 0.0]);
                if let Some(hurt) = self.hurt.get_mut(&key) {
                    // Ready to complain about the next one.
                    hurt.honk_in = None;
                }
            }
        }
    }

    /// The horn and the high beam of the player: people look, and the driver
    /// ahead moves over or answers.
    fn hear_player(&mut self, player: &Gd<RigidBody3D>, body: &Body, delta: f32) {
        let Ok(car) = player.clone().try_cast::<DcCar>() else {
            return;
        };
        let now = {
            let car = car.bind();
            [car.is_honking(), car.is_high_beam()]
        };
        let was = std::mem::replace(&mut self.pressed, now);
        self.pressed_s = if now[0] { self.pressed_s + delta } else { 0.0 };
        // Leaning on the horn insists.
        let again = self.pressed_s > INSIST_S;
        let honks = now[0] && (!was[0] || again);
        if again {
            self.pressed_s = 0.0;
        }
        if honks && let Some(crowd) = &mut self.crowd {
            crowd.people.turn_heads(body.at);
        }
        let Some(streets) = &mut self.streets else {
            return;
        };
        if (honks || now[1] && !was[1])
            && let Some(id) = streets.traffic.urge(body)
            && self.answers.iter().all(|(_, other)| *other != id)
        {
            self.answers.push((0.45 + (id % 5) as f32 * 0.1, id));
        }
        let mut honks = Vec::new();
        self.answers.retain_mut(|(left, id)| {
            *left -= delta;
            if *left <= 0.0
                && let Some(car) = streets.traffic.cars().find(|c| c.id == *id)
            {
                honks.push((vector(car.pose.front), (car.style & 0xFFFF) as i32));
            }
            *left > 0.0
        });
        for (at, style) in honks {
            self.signals().honked().emit(at, style);
        }
    }

    /// Horns and alarms of the cars that were hit.
    fn react(&mut self, delta: f32) {
        self.quiet_s += delta;
        let Some(streets) = &self.streets else {
            return;
        };
        let mut honks = Vec::new();
        for (key, hurt) in &mut self.hurt {
            hurt.alarm_s = (hurt.alarm_s - delta).max(0.0);
            let (Key::Moving(id), Some(left)) = (key, &mut hurt.honk_in) else {
                continue;
            };
            let due = *left > 0.0 && *left <= delta;
            *left -= delta;
            if due && let Some(car) = streets.traffic.cars().find(|c| c.id == *id) {
                honks.push((vector(car.pose.front), (car.style & 0xFFFF) as i32));
            }
        }
        for (at, style) in honks {
            self.signals().honked().emit(at, style);
        }
    }

    fn complain(&mut self, delta: f32) {
        let Some(streets) = &self.streets else {
            return;
        };
        let mut honks = Vec::new();
        let mut waiting = HashMap::new();
        for car in streets
            .traffic
            .cars()
            .filter(|c| c.held_up_s > HONK_AFTER_S)
        {
            let patience = 2.5 + (car.style % 50) as f32 * 0.12;
            let since = self.honked.get(&car.id).copied().unwrap_or(patience);
            if since + delta > patience {
                honks.push((vector(car.pose.front), (car.style & 0xFFFF) as i32));
                waiting.insert(car.id, 0.0);
            } else {
                waiting.insert(car.id, since + delta);
            }
        }
        self.honked = waiting;
        for (at, style) in honks {
            self.signals().honked().emit(at, style);
        }
    }
}

impl Solid {
    fn release(&mut self) {
        self.held = None;
        self.loose = false;
        self.body.set_freeze_enabled(true);
        self.body.set_collision_layer(0);
        self.body.set_collision_mask(0);
        self.body
            .set_global_position(Vector3::new(0.0, -500.0, 0.0));
        self.body.reset_physics_interpolation();
    }
}

fn read_streets(
    folder: &std::path::Path,
    settings: Settings,
    crowd: CrowdSettings,
) -> Result<Streets, String> {
    let city = City::open(folder)?;
    let graph = city.streets()?;
    let mut lights = Vec::new();
    let mut places = Places::default();
    for block in &city.fixtures()?.blocks {
        lights.extend(Light::of_block(block));
        places.add_block(block);
    }
    // Without it there are only cars.
    let walks = city.walks().unwrap_or_default();
    let life = city.life().unwrap_or_default();
    places.lively.clone_from(&walks.lively);
    places.rides = life.rides.iter().map(|r| r.points.clone()).collect();
    let traffic = Traffic::new(&graph, &lights, settings).with_places(&places);
    let mut spots = Spots::build(&graph, &places.lively).keep_clear(traffic.net());
    for post in &life.posts {
        spots.add_post(post.at, post.heading);
    }
    Ok(Streets {
        traffic,
        spots,
        kerbs: city.manifest.kerbs,
        afoot: Some((
            People::new(&walks, crowd).with_life(&life),
            Riders::new(&life, crowd.seed),
        )),
        sources: life.sources,
        shown: life.shown,
        posts: life.posts,
    })
}

/// The cars physics has, for those on foot to mind: heading where they slide.
fn sliding(solids: &[Solid]) -> Vec<Body> {
    solids
        .iter()
        .filter(|s| s.loose)
        .map(|s| {
            let velocity = s.body.get_linear_velocity();
            let ahead = -s.body.get_global_transform().basis.col_c();
            let speed = velocity.x.hypot(velocity.z);
            let way = if speed > 1.0 { velocity } else { ahead };
            let size = way.x.hypot(way.z).max(1e-3);
            Body {
                at: point(s.body.get_global_position()),
                heading: [way.x / size, way.z / size],
                speed,
                slide: 0.0,
                turn: -s.body.get_angular_velocity().y,
            }
        })
        .collect()
}

pub(crate) fn vector([x, y, z]: [f32; 3]) -> Vector3 {
    Vector3::new(x, y, z)
}

fn point(v: Vector3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

pub(crate) fn player_body(car: &Gd<RigidBody3D>) -> Body {
    let at = car.get_global_transform();
    let ahead = -at.basis.col_c();
    let flat = ahead.x.hypot(ahead.z).max(1e-3);
    let heading = [ahead.x / flat, ahead.z / flat];
    let velocity = car.get_linear_velocity();
    Body {
        at: point(at.origin),
        heading,
        speed: velocity.dot(ahead),
        slide: velocity.z * heading[0] - velocity.x * heading[1],
        turn: -car.get_angular_velocity().y,
    }
}

/// The transform of a car with its axles on the road: origin on the ground
/// between them, front towards -Z.
pub(crate) fn stand(pose: &Pose, level: Option<&[f32; 2]>) -> Transform3D {
    let [front, rear] = level.copied().unwrap_or_default();
    let front = vector(pose.front) + Vector3::UP * front;
    let rear = vector(pose.rear) + Vector3::UP * rear;
    let ahead = (front - rear).normalized_or_zero();
    let right = ahead.cross(Vector3::UP).normalized_or_zero();
    let basis = Basis::from_cols(right, right.cross(ahead), -ahead);
    Transform3D::new(basis, (front + rear) * 0.5)
}

// The row of `moving_boxes` of a car that stands at `at`.
fn box_of(at: &Transform3D, kind: usize, velocity: Vector3) -> [Vector3; 5] {
    let k = &KINDS[kind];
    let ahead = k.axles_m * 0.5 + k.nose_m;
    let behind = k.tail_m - k.axles_m * 0.5;
    let half = Vector3::new(
        k.half_width_m + 0.12,
        k.height_m * 0.5,
        (ahead + behind) * 0.5,
    );
    // Off the ground a little, so that the road under the car goes on streaming.
    let middle = Vector3::new(0.0, half.y + 0.06, (behind - ahead) * 0.5);
    [
        *at * middle,
        at.basis.col_a() * half.x,
        at.basis.col_b() * half.y,
        at.basis.col_c() * half.z,
        velocity,
    ]
}

fn write(buffer: &mut Vec<f32>, car: &Drawn, at: Transform3D) {
    let (a, b, c, o) = (
        at.basis.col_a(),
        at.basis.col_b(),
        at.basis.col_c(),
        at.origin,
    );
    let paint = car.paint.unwrap_or_else(|| paint(car.kind, car.style));
    // A whole car brings its own shadow.
    let shadow = if car.whole { 0.0 } else { 1.0 };
    buffer.extend([a.x, b.x, c.x, o.x, a.y, b.y, c.y, o.y, a.z, b.z, c.z, o.z]);
    buffer.extend([paint[0], paint[1], paint[2], shadow]);
    buffer.extend([
        car.rolled,
        car.steer,
        (car.lights | (car.style >> 8 & SHARE_STEPS) << SHARE_SHIFT) as f32,
        car.wreck as f32,
    ]);
}

/// Paint in linear light. White, silver, grey and black fill São Paulo.
fn paint(kind: usize, style: u32) -> [f32; 3] {
    const PAINTS: [[f32; 3]; 12] = [
        [0.62, 0.62, 0.60],
        [0.62, 0.62, 0.60],
        [0.36, 0.37, 0.38],
        [0.36, 0.37, 0.38],
        [0.36, 0.37, 0.38],
        [0.11, 0.115, 0.125],
        [0.012, 0.012, 0.014],
        [0.012, 0.012, 0.014],
        [0.30, 0.018, 0.014],
        [0.018, 0.045, 0.16],
        [0.20, 0.16, 0.10],
        [0.022, 0.085, 0.05],
    ];
    match KINDS[kind].name {
        "taxi" => [0.70, 0.70, 0.68],
        // Painted by its shader; this is only what shows under a scratch.
        "patrol" => [0.012, 0.030, 0.061],
        // The colours of the city's bus areas, in tones of our own.
        "bus" => [
            [0.02, 0.10, 0.34],
            [0.36, 0.03, 0.02],
            [0.02, 0.20, 0.07],
            [0.42, 0.19, 0.01],
        ][(style % 4) as usize],
        _ => PAINTS[(style % 12) as usize],
    }
}

/// A closed shape around the car that rests on the ground, with the corners
/// cut so that it does not catch on kerbs.
fn hull(axles: f32, nose: f32, tail: f32, half: f32, height: f32) -> Gd<ConvexPolygonShape3D> {
    let front = -(axles * 0.5 + nose);
    let back = tail - axles * 0.5;
    let bus = height > 2.5;
    let belt = if bus { height * 0.95 } else { height * 0.62 };
    let mut points = PackedVector3Array::new();
    for x in [-1.0, 1.0] {
        let mut add = |w: f32, y: f32, z: f32| points.push(Vector3::new(x * w, y, z));
        add(half * 0.8, 0.02, -axles * 0.5);
        add(half * 0.8, 0.02, axles * 0.5);
        for z in [front, back] {
            add(half * 0.82, 0.3, z);
            add(half * 0.82, belt * 0.8, z);
        }
        for z in [front + 0.35, back - 0.35] {
            add(half, 0.3, z);
            add(half, belt, z);
        }
        add(half * 0.72, height, front * 0.1);
        add(half * 0.72, height, back * 0.6);
    }
    let mut shape = ConvexPolygonShape3D::new_gd();
    shape.set_points(&points);
    shape
}

/// A car seen from above.
struct Footprint {
    middle: Vector3,
    ahead: Vector2,
    half: Vector2,
}

fn footprint(at: &Transform3D, kind: usize) -> Footprint {
    let k = &KINDS[kind];
    Footprint::new(
        at,
        k.axles_m * 0.5 + k.nose_m,
        k.tail_m - k.axles_m * 0.5,
        k.half_width_m,
    )
}

impl Footprint {
    fn new(at: &Transform3D, front: f32, back: f32, half_width: f32) -> Self {
        let ahead = -at.basis.col_c();
        Self {
            middle: at.origin + ahead * ((front - back) * 0.5),
            ahead: Vector2::new(ahead.x, ahead.z).normalized_or_zero(),
            half: Vector2::new((front + back) * 0.5, half_width),
        }
    }

    /// Whether they overlap when one of them is `margin` larger all around.
    fn touches(&self, other: &Self, margin: f32) -> bool {
        let gap = other.middle - self.middle;
        if gap.y.abs() > 2.2 {
            return false;
        }
        let gap = Vector2::new(gap.x, gap.z);
        let side = |d: Vector2| Vector2::new(-d.y, d.x);
        // The separating axis is one of the four sides.
        [self.ahead, side(self.ahead), other.ahead, side(other.ahead)]
            .into_iter()
            .all(|axis| {
                let reach = |f: &Self| {
                    f.half.x * f.ahead.dot(axis).abs() + f.half.y * side(f.ahead).dot(axis).abs()
                };
                gap.dot(axis).abs() < reach(self) + reach(other) + margin
            })
    }
}
