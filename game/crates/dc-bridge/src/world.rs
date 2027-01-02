//! `DcWorld`: the generated map around the player, loaded as it goes.
//!
//! `dc_world` decides what to load and reads it on worker threads. This node
//! only hands the finished pieces to the engine, a few per frame within a time
//! budget, because meshes and collision shapes have to be made on the main
//! thread.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use dc_world::{
    BLANK, BLOCK_SIZE_M, Block, BlockId, Bustle, City, Collider, Detail, LampMap, Loader, Manifest,
    Mesh, NameTable, PlaceMap, Prop, PropKind, Ring, Roads, Step, StreetClass, StreetLabel,
    Surface, Watcher, lamps,
};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, CollisionShape3D, ConcavePolygonShape3D, INode3D, Image, ImageTexture, Material,
    MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node3D, ProjectSettings, RigidBody3D,
    ShaderMaterial, StaticBody3D,
};
use godot::prelude::*;

use crate::car::{DcCar, GRIP_META, ROUGHNESS_META};
use crate::street_things::{Posts, Striker, Thing};
use crate::traffic::CARS_LAYER;

/// Threads reading and decoding blocks.
const READERS: usize = 2;
/// How far ahead the order of loading looks, s.
const LOOK_AHEAD_S: f32 = 4.0;
/// The plan is made again after moving this far, m.
const REPLAN_M: f32 = 12.0;
/// A street's name still counts this far from its edge, m.
const NAME_REACH_M: f32 = 5.0;
/// A jump longer than this between frames is a respawn, not driving, m.
const JUMP_M: f32 = 60.0;

/// Blocks this close to where the car will stand are ground under it, m.
const UNDER_CAR_M: f32 = 12.0;
/// Cars only meet things of blocks this close, m.
const NEAR_BLOCK_M: f32 = 6.0;

/// The collider's own grip, before the weather.
const DRY_GRIP_META: &str = "dc_dry_grip";

/// Posts of a block that share a body.
const POSTS_AT_ONCE: usize = 64;

/// Trees and bushes are drawn a patch at a time, m: what is drawn together is all or
/// nothing in each picture, the four of the sun's shadow too, and as fine as its
/// nearest. A block of forest has thousands of them.
const PATCH_M: f32 = 64.0;
/// The mesh that throws the shadow of another, in its metadata: without the cut-out
/// pictures of leaves, which cost the graphics card several times more.
const SHADE_META: &str = "shade";

/// Something still to be handed to the engine.
enum Job {
    Collide(Collider),
    /// What stops a car on the sidewalk.
    Posts(Vec<Prop>),
    Draw(Mesh),
    /// Index in `prop_meshes`, and where.
    Place(usize, Vec<Prop>),
    /// Everything before it is in: show the block.
    Show,
}

/// A car the map loads around.
struct Player {
    node: Gd<Node3D>,
    /// Where it was in the last frame.
    at: Option<Vector3>,
    velocity: Vector3,
}

impl Player {
    fn new(node: Gd<Node3D>) -> Self {
        Self {
            node,
            at: None,
            velocity: Vector3::ZERO,
        }
    }

    fn track(&mut self, delta: f32) {
        let position = self.node.get_global_position();
        if let Some(last) = self.at.replace(position) {
            let step = position - last;
            self.velocity = if step.length() > JUMP_M || delta <= 0.0 {
                Vector3::ZERO
            } else {
                self.velocity.lerp(step / delta, 0.1)
            };
        }
    }

    fn watcher(&self) -> Watcher {
        let here = self.at.unwrap_or_default();
        let ahead = here + self.velocity * LOOK_AHEAD_S;
        Watcher {
            here: (here.x, here.z),
            ahead: (ahead.x, ahead.z),
        }
    }
}

/// A block on its way in or already standing.
#[derive(Default)]
struct Standing {
    node: Option<Gd<Node3D>>,
    ready: bool,
    /// What a car can still knock over.
    things: Vec<Thing>,
    posts: Vec<Posts>,
}

/// What `DcWorld` keeps of the map's files, read and joined on a thread of its own.
struct Atlas {
    city: City,
    loader: Loader,
    bustle: Bustle,
    streets: Roads,
    names: NameTable,
    places: PlaceMap,
    labels: Vec<StreetLabel>,
    /// What went wrong without closing the map.
    complaints: Vec<String>,
}

impl Atlas {
    fn read(folder: &Path) -> Result<Self, String> {
        let city = City::open(folder)?;
        let streets = city.streets()?;
        let mut complaints = Vec::new();
        // Without them the plates are only blue.
        let names = city.names().unwrap_or_else(|why| {
            complaints.push(why);
            NameTable::default()
        });
        let places = city.places().unwrap_or_else(|why| {
            complaints.push(why);
            PlaceMap::default()
        });
        let loader = Loader::new(city.shelves(&names)?, READERS);
        Ok(Self {
            bustle: Bustle::new(&streets),
            labels: streets.labels(),
            streets: streets.into(),
            city,
            loader,
            names,
            places,
            complaints,
        })
    }
}

/// Loads the map in blocks around the nodes it follows.
#[derive(GodotClass)]
#[class(init, base = Node3D)]
pub struct DcWorld {
    /// Folder written by `tools/osm-import`, with `world.toml` inside.
    #[export(global_dir)]
    #[init(val = GString::from("res://../../generated/world/paulista"))]
    folder: GString,
    /// One per `dc_world::Surface`, in its order.
    #[export]
    materials: Array<Option<Gd<Material>>>,
    /// `prop_variants` meshes for each `dc_world::PropKind`, in its order.
    /// Empty ones are not drawn.
    #[export]
    prop_meshes: Array<Option<Gd<godot::classes::Mesh>>>,
    #[export]
    #[init(val = 1)]
    prop_variants: i32,
    /// Trees and posts further than this are not drawn, m.
    #[export]
    #[init(val = 420.0)]
    prop_reach_m: f32,
    /// The same for what a car can knock over, which is small, m.
    #[export]
    #[init(val = 150.0)]
    thing_reach_m: f32,
    /// Main thread time for new pieces per frame, ms.
    #[export]
    #[init(val = 1.5)]
    budget_ms: f64,
    /// Grip of everything relative to dry, for rain.
    #[export]
    #[init(val = 1.0)]
    grip: f32,
    players: Vec<Player>,
    manifest: Option<Manifest>,
    ids: Vec<BlockId>,
    beyond: Vec<BlockId>,
    streets: Roads,
    /// How much paper the posts of each street carry.
    bustle: Bustle,
    /// What the plates at the corners say.
    names: NameTable,
    /// What the big map writes and draws besides the streets.
    places: PlaceMap,
    labels: Vec<StreetLabel>,
    /// What `map_streets` gives, and how many streets it has gone through.
    street_list: Array<VarDictionary>,
    listed: usize,
    ring: Ring,
    loader: Option<Loader>,
    /// The map, on its way since `begin`.
    atlas: Option<JoinHandle<Result<Atlas, String>>>,
    /// Pieces that stand ready to go into the tree, each with the block it belongs to.
    outside: VecDeque<(Gd<Node3D>, Gd<Node>)>,
    /// Where `load_some` is loading.
    filling: Option<Vector3>,
    held: BTreeMap<BlockId, Vec<Detail>>,
    standing: BTreeMap<(BlockId, Detail), Standing>,
    jobs: VecDeque<(BlockId, Detail, Job)>,
    /// Being worked out since the map opened, until the materials get it.
    lamp_map: Option<JoinHandle<LampMap>>,
    /// By block: where each street light hangs and whether it is sodium.
    lamps: BTreeMap<BlockId, Vec<(Vector3, f32)>>,
    /// Where the players were when the blocks were last chosen.
    last_plan: Vec<Watcher>,
    strikers: Vec<Striker>,
    worst_ms: f64,
    worst_job_ms: f64,
    base: Base<Node3D>,
}

#[godot_api]
impl INode3D for DcWorld {
    fn ready(&mut self) {
        self.open();
    }

    fn process(&mut self, delta: f64) {
        let start = Instant::now();
        self.track(delta as f32);
        self.receive();
        let budget = Duration::from_secs_f64(self.budget_ms.max(0.1) / 1e3);
        while start.elapsed() < budget && (self.bring_in() || self.run_job()) {}
        self.worst_ms = self.worst_ms.max(start.elapsed().as_secs_f64() * 1e3);
    }

    fn physics_process(&mut self, _delta: f64) {
        self.knock();
    }

    fn exit_tree(&mut self) {
        // The readers live in this library; wait for them before it can go.
        self.loader = None;
        for (_, piece) in self.outside.drain(..) {
            piece.free();
        }
        if let Some(atlas) = self.atlas.take() {
            let _ = atlas.join();
        }
        if let Some(lamps) = self.lamp_map.take() {
            let _ = lamps.join();
        }
    }
}

#[godot_api]
impl DcWorld {
    /// A car hit something light, now off the sidewalk: `kind` as in
    /// `dc_world::PropKind`, its mesh and place, `size` with radius, height and
    /// mass, and what is written on it as `own_labels` in
    /// `sign_labels.gdshaderinc` takes it.
    #[signal]
    fn knocked(
        kind: i64,
        mesh: Gd<godot::classes::Mesh>,
        at: Transform3D,
        size: Vector3,
        by: Gd<RigidBody3D>,
        labels: Vector4,
    );

    /// From now on posts stop this car and light things fly from it.
    #[func]
    fn strikes(&mut self, mut car: Gd<RigidBody3D>) {
        let mask = car.get_collision_mask();
        car.set_collision_mask(mask | CARS_LAYER);
        self.strikers.push(Striker::new(car));
    }

    /// Light things still standing in the loaded blocks: kind in x, place in
    /// y, z, w. For tests.
    #[func]
    fn things(&self) -> PackedVector4Array {
        let things = self.standing.values().flat_map(|s| &s.things);
        things
            .map(|t| {
                let at = t.at.origin;
                Vector4::new(t.kind as i32 as f32, at.x, at.y, at.z)
            })
            .collect()
    }

    /// Whether there is a map. It is generated, not in the repository.
    #[func]
    fn is_open(&self) -> bool {
        self.loader.is_some()
    }

    /// Starts to read the map on another thread. Whoever has time to spare calls this
    /// before the node enters the tree, which otherwise waits for the whole of it.
    #[func]
    fn begin(&mut self) {
        if self.loader.is_none() && self.atlas.is_none() {
            let folder = self.map_folder();
            self.atlas = Some(std::thread::spawn(move || Atlas::read(&folder)));
        }
    }

    fn map_folder(&self) -> PathBuf {
        let folder = ProjectSettings::singleton().globalize_path(&self.folder);
        PathBuf::from(folder.to_string())
    }

    fn open(&mut self) {
        if self.loader.is_some() {
            return;
        }
        let atlas = match self.atlas.take() {
            Some(reading) => reading
                .join()
                .unwrap_or_else(|_| Err("the thread that read it panicked".to_owned())),
            None => Atlas::read(&self.map_folder()),
        };
        match atlas {
            Ok(atlas) => {
                for why in &atlas.complaints {
                    godot_warn!("DcWorld: {why}");
                }
                let city = atlas.city;
                self.ids = city.manifest.block_ids().collect();
                self.beyond = city.manifest.beyond_ids().collect();
                self.manifest = Some(city.manifest.clone());
                self.bustle = atlas.bustle;
                self.streets = atlas.streets;
                self.loader = Some(atlas.loader);
                self.names = atlas.names;
                self.places = atlas.places;
                self.labels = atlas.labels;
                // Dark ground is better than no city.
                self.lamp_map = Some(std::thread::spawn(move || {
                    LampMap::new(&city.fixtures().unwrap_or_default().blocks)
                }));
            }
            Err(why) => {
                let folder = self.map_folder();
                godot_warn!("DcWorld: no map in {}: {why}", folder.display());
            }
        }
    }

    /// Whether what `begin` started is over, for better or worse (`is_open`).
    #[func]
    fn is_read(&mut self) -> bool {
        if self.atlas.as_ref().is_some_and(|a| !a.is_finished()) {
            return false;
        }
        if self.atlas.is_some() {
            self.open();
        }
        true
    }

    /// `load_around` in slices of about `budget_ms`, for whoever keeps a picture moving
    /// meanwhile: call it once per frame until it answers true. It also works before the
    /// node enters the tree, once it `is_read`.
    #[func]
    fn load_some(&mut self, position: Vector3, budget_ms: f64) -> bool {
        let start = Instant::now();
        if self.loader.is_none() {
            return true;
        }
        if self.filling != Some(position) {
            self.filling = Some(position);
            self.replan_around(position);
        }
        let budget = Duration::from_secs_f64(budget_ms.max(0.1) / 1e3);
        self.receive();
        while start.elapsed() < budget && self.run_job() {}
        while start.elapsed() < budget && !self.busy() && self.list_street() {}
        if self.busy() || start.elapsed() >= budget {
            return false;
        }
        if self.lamp_map.as_ref().is_some_and(|m| !m.is_finished()) {
            return false;
        }
        self.light_ground();
        self.filling = None;
        true
    }

    /// The node the map loads around.
    #[func]
    fn follow(&mut self, node: Option<Gd<Node3D>>) {
        self.players = node.into_iter().map(Player::new).collect();
        self.last_plan.clear();
    }

    /// One more, for several players on one screen, however far apart.
    #[func]
    fn follow_too(&mut self, node: Gd<Node3D>) {
        self.players.push(Player::new(node));
        self.last_plan.clear();
    }

    /// Loads everything needed around `position` before returning, for the
    /// first frame and for a jump across the map.
    #[func]
    fn load_around(&mut self, position: Vector3) {
        self.replan_around(position);
        while !self.jobs.is_empty() || self.is_waiting() {
            self.receive();
            while self.run_job() {}
            std::thread::yield_now();
        }
        self.light_ground();
        self.worst_ms = 0.0;
        self.worst_job_ms = 0.0;
    }

    fn replan_around(&mut self, position: Vector3) {
        let here = (position.x, position.z);
        let mut watchers = vec![Watcher { here, ahead: here }];
        // With several cars any one of them may be recovering at a checkpoint.
        // Keep even the first one's ground until their new positions are known.
        if self.players.len() > 1 {
            watchers.extend(
                self.players
                    .iter()
                    .filter(|p| p.at.is_some())
                    .map(Player::watcher),
            );
        }
        self.replan(watchers);
    }

    /// Puts one more street in `street_list`. False when there is none left.
    fn list_street(&mut self) -> bool {
        let Some(street) = self.streets.streets.get(self.listed) else {
            return false;
        };
        self.listed += 1;
        if street.class < StreetClass::Service {
            let points = street.points.iter().map(|p| Vector2::new(p[0], p[2]));
            let points: PackedVector2Array = points.collect();
            self.street_list.push(&vdict! {
                "points" => &points,
                "width" => street.width_m,
                "main" => street.class <= StreetClass::Secondary,
                "closed" => false,
                "name" => street.name.as_str(),
            });
        }
        true
    }

    /// Whether there is ground to drive on at `position`.
    #[func]
    fn has_ground(&self, position: Vector3) -> bool {
        let id = BlockId::containing(position.x, position.z);
        self.is_ready(id, Detail::Full)
    }

    /// Changes how much grip everything keeps, for when the rain starts or stops.
    #[func]
    fn set_weather_grip(&mut self, grip: f32) {
        self.grip = grip;
        let inside = self.standing.values().filter_map(|s| s.node.as_ref());
        let inside = inside.flat_map(|node| node.get_children().iter_shared().collect::<Vec<_>>());
        let outside = self.outside.iter().map(|(_, piece)| piece.clone());
        for piece in inside.chain(outside) {
            // Posts have no grip to change: no wheel ever stands on them.
            if let Ok(mut body) = piece.try_cast::<StaticBody3D>()
                && body.has_meta(DRY_GRIP_META)
            {
                let dry = body.get_meta(DRY_GRIP_META).try_to::<f32>().unwrap_or(1.0);
                body.set_meta(GRIP_META, &(dry * grip).to_variant());
            }
        }
    }

    /// Whether anything is still on its way in.
    #[func]
    fn busy(&self) -> bool {
        !self.jobs.is_empty() || self.is_waiting() || self.is_moving_in()
    }

    /// Whether the readers still owe a block.
    fn is_waiting(&self) -> bool {
        self.held.iter().any(|(id, details)| {
            let standing = |d| self.standing.contains_key(&(*id, d));
            details.iter().any(|d| !standing(*d))
        })
    }

    fn is_moving_in(&self) -> bool {
        !self.outside.is_empty() && self.base().is_inside_tree()
    }

    /// Places to start: `{name: String, position: Vector3, yaw: float}`.
    #[func]
    fn spawns(&self) -> Array<VarDictionary> {
        self.manifest
            .iter()
            .flat_map(|m| &m.spawns)
            .map(|spawn| {
                vdict! {
                    "name" => spawn.name.as_str(),
                    "position" => vector(spawn.position),
                    "yaw" => spawn.yaw,
                }
            })
            .collect()
    }

    /// Credits required by the map's licences.
    #[func]
    fn attribution(&self) -> PackedStringArray {
        self.manifest
            .iter()
            .flat_map(|m| &m.attribution)
            .map(|line| GString::from(line.as_str()))
            .collect()
    }

    /// What to write in each cell for the plates at the corners, for
    /// `street_names.gd`. Empty without a map.
    #[func]
    fn sign_texts(&self) -> PackedStringArray {
        let texts = self.names.texts().iter();
        texts.map(|text| GString::from(text.as_str())).collect()
    }

    /// Streets for the HUD's map, as `street_mesh.gd` takes them. Always the same list.
    #[func]
    fn map_streets(&mut self) -> Array<VarDictionary> {
        while self.list_street() {}
        self.street_list.clone()
    }

    /// Empty: the city has too many buildings for the map's drawing.
    #[func]
    fn map_blocks(&self) -> VarArray {
        VarArray::new()
    }

    /// The squares there is a map of, in world metres.
    #[func]
    fn map_squares(&self) -> Array<Rect2> {
        self.ids
            .iter()
            .map(|id| {
                let (x, z) = id.origin();
                Rect2::new(Vector2::new(x, z), Vector2::splat(BLOCK_SIZE_M))
            })
            .collect()
    }

    /// Names to write on the big map: `{kind, name, at: Vector2}`, with the
    /// kind as in `dc_world::PlaceKind::key`.
    #[func]
    fn map_places(&self) -> Array<VarDictionary> {
        let places = self.places.places.iter();
        places
            .map(|p| {
                vdict! {
                    "kind" => p.kind.key(),
                    "name" => p.name.as_str(),
                    "at" => Vector2::new(p.at[0], p.at[1]),
                }
            })
            .collect()
    }

    /// Parks, water and famous buildings, as triangles in world metres:
    /// `{kind, corners: PackedVector2Array}`.
    #[func]
    fn map_outlines(&self) -> Array<VarDictionary> {
        let metres = |[x, z]: &[i32; 2]| Vector2::new(*x as f32 * 0.1, *z as f32 * 0.1);
        let outlines = self.places.outlines.iter();
        outlines
            .map(|o| {
                let corners: PackedVector2Array = o.corners.iter().map(metres).collect();
                vdict! { "kind" => o.kind.key(), "corners" => &corners }
            })
            .collect()
    }

    /// Where a map can write the names of the streets, the widest and longest
    /// first: `{name, at: Vector2, along: Vector2, length, main}`.
    #[func]
    fn map_labels(&self) -> Array<VarDictionary> {
        self.labels
            .iter()
            .filter(|l| l.class < StreetClass::Service)
            .map(|l| {
                vdict! {
                    "name" => l.name.as_str(),
                    "at" => Vector2::new(l.at[0], l.at[1]),
                    "along" => Vector2::new(l.along[0], l.along[1]),
                    "length" => l.length_m,
                    "main" => l.class <= StreetClass::Secondary,
                }
            })
            .collect()
    }

    /// The drive from `at`, facing `heading`, to the street nearest to `to`
    /// (x, z), respecting one-way streets. Empty when no street leads there.
    #[func]
    fn way_to(&self, at: Vector3, heading: Vector3, to: Vector2) -> PackedVector3Array {
        self.streets
            .reach([at.x, at.z], [heading.x, heading.z])
            .and_then(|reach| reach.drive_near([to.x, to.y]))
            .map_or_else(PackedVector3Array::new, |drive| {
                drive.points.into_iter().map(vector).collect()
            })
    }

    /// Street lamps closer than `reach` to `position`: x, y, z of the light and
    /// w its colour: 0 white, 1 sodium, 2 and up the neon tubes. Half more is the
    /// crown of a tall mast, with eight lamps.
    #[func]
    fn lamps_near(&self, position: Vector3, reach: f32) -> PackedVector4Array {
        self.lamps
            .iter()
            .filter(|(id, _)| id.distance(position.x, position.z) <= reach)
            .flat_map(|(_, lamps)| lamps)
            .filter(|(at, _)| at.distance_to(position) <= reach)
            .map(|(at, color)| Vector4::new(at.x, at.y, at.z, *color))
            .collect()
    }

    /// Name of the street under a map point, or empty.
    #[func]
    fn street_at(&self, at: Vector2) -> GString {
        self.streets
            .street_at([at.x, at.y], NAME_REACH_M)
            .map(GString::from)
            .unwrap_or_default()
    }

    /// The same, for the nearest one up to `reach` metres away from its edge.
    #[func]
    fn street_near(&self, at: Vector2, reach: f32) -> GString {
        self.streets
            .street_at([at.x, at.y], reach)
            .map(GString::from)
            .unwrap_or_default()
    }

    /// The closest spot on a road, facing along it.
    #[func]
    fn nearest_road(&self, at: Vector3) -> Transform3D {
        match self.streets.nearest_road([at.x, at.z]) {
            Some((spot, way)) => {
                let yaw = (-way[0]).atan2(-way[1]);
                Transform3D::new(Basis::from_axis_angle(Vector3::UP, yaw), vector(spot))
            }
            None => Transform3D::new(Basis::IDENTITY, at),
        }
    }

    /// A driving line along the street called `name`; see `StreetGraph::along`.
    #[func]
    fn route_along(&self, name: GString, from: Vector3, heading: Vector3) -> PackedVector3Array {
        self.streets
            .along(&name.to_string(), [from.x, from.z], [heading.x, heading.z])
            .into_iter()
            .map(vector)
            .collect()
    }

    /// Longest time spent in one frame since the last call and longest single
    /// piece, ms, with what is standing now.
    #[func]
    fn take_stats(&mut self) -> VarDictionary {
        let count = |detail| {
            self.standing
                .iter()
                .filter(|((_, d), s)| *d == detail && s.ready)
                .count() as i64
        };
        let stats = vdict! {
            "worst_ms" => self.worst_ms,
            "worst_job_ms" => self.worst_job_ms,
            "full" => count(Detail::Full),
            "far" => count(Detail::Far),
            "jobs" => self.jobs.len() as i64,
        };
        self.worst_ms = 0.0;
        self.worst_job_ms = 0.0;
        stats
    }
}

impl DcWorld {
    /// The street under a map point, or empty.
    pub fn street_name(&self, at: [f32; 2]) -> String {
        let found = self.streets.street_at(at, NAME_REACH_M);
        found.map(str::to_owned).unwrap_or_default()
    }

    pub fn graph(&self) -> &Roads {
        &self.streets
    }

    fn is_ready(&self, id: BlockId, detail: Detail) -> bool {
        self.standing.get(&(id, detail)).is_some_and(|s| s.ready)
    }

    fn track(&mut self, delta: f32) {
        self.players.retain(|p| p.node.is_instance_valid());
        for player in &mut self.players {
            player.track(delta);
        }
        let watchers: Vec<Watcher> = self.players.iter().map(Player::watcher).collect();
        let stayed = |(a, b): (&Watcher, &Watcher)| {
            (a.here.0 - b.here.0).hypot(a.here.1 - b.here.1) <= REPLAN_M
        };
        let same = self.last_plan.len() == watchers.len()
            && self.last_plan.iter().zip(&watchers).all(stayed);
        if !same && !watchers.is_empty() {
            self.replan(watchers);
        }
    }

    fn replan(&mut self, watchers: Vec<Watcher>) {
        let Some(loader) = &self.loader else {
            return;
        };
        // What the readers had not started goes back into the plan, so the
        // order always follows where the cars are now.
        for (id, detail) in loader.want([]) {
            forget(&mut self.held, id, detail);
        }
        let mut steps = self.ring.plan(&self.ids, &self.held, &watchers);
        // Nobody gets to where the map has ended, so there is no full version.
        let only_far = Ring {
            full_m: f32::NEG_INFINITY,
            ..self.ring
        };
        steps.extend(only_far.plan(&self.beyond, &self.held, &watchers));
        self.last_plan = watchers;
        let mut wanted = Vec::new();
        let mut dropped = Vec::new();
        for step in steps {
            match step {
                Step::Load(id, detail) => {
                    self.held.entry(id).or_default().push(detail);
                    wanted.push((id, detail));
                }
                Step::Drop(id, detail) => dropped.push((id, detail)),
            }
        }
        loader.want(wanted);
        for (id, detail) in dropped {
            // A block still being read cannot be called back; it is dropped by
            // a later plan, once it stands.
            if self.is_ready(id, detail) {
                forget(&mut self.held, id, detail);
                if let Some(mut node) = self
                    .standing
                    .remove(&(id, detail))
                    .and_then(|standing| standing.node)
                {
                    node.queue_free();
                }
                self.refresh_far(id);
            }
        }
    }

    /// Gives a block one of its pieces. Before the world enters the tree only the ground
    /// under the car gets them; the rest waits, or all of it would arrive in one frame.
    fn put(&mut self, id: BlockId, mut block: Gd<Node3D>, piece: Gd<Node>) {
        let under = |at: Vector3| id.distance(at.x, at.z) <= UNDER_CAR_M;
        if self.base().is_inside_tree() || self.filling.is_some_and(under) {
            block.add_child(&piece);
        } else {
            self.outside.push_back((block, piece));
        }
    }

    /// Puts one of the pieces made ahead of time in the tree. False when there is none.
    fn bring_in(&mut self) -> bool {
        let Some((mut block, piece)) = self.outside.pop_front() else {
            return false;
        };
        if block.is_instance_valid() {
            block.add_child(&piece);
        } else {
            piece.free();
        }
        true
    }

    /// Turns finished blocks into jobs.
    fn receive(&mut self) {
        while let Some((id, detail, result)) = self.loader.as_ref().and_then(Loader::poll) {
            match result {
                Ok(block) => self.enqueue(id, detail, block),
                Err(why) => {
                    godot_error!("DcWorld: {why}");
                    // Counts as standing and empty, or it would be read forever.
                    self.standing.insert(
                        (id, detail),
                        Standing {
                            ready: true,
                            ..Standing::default()
                        },
                    );
                }
            }
        }
    }

    fn enqueue(&mut self, id: BlockId, detail: Detail, block: Block) {
        self.note_lamps(&block);
        let mut node = Node3D::new_alloc();
        let (x, z) = id.origin();
        node.set_position(Vector3::new(x, 0.0, z));
        node.set_visible(false);
        self.base_mut().add_child(&node);
        self.standing.insert(
            (id, detail),
            Standing {
                node: Some(node),
                ..Standing::default()
            },
        );
        let mut jobs: Vec<Job> = block.colliders.into_iter().map(Job::Collide).collect();
        if detail == Detail::Full {
            let solid = |p: &&Prop| !p.kind.posts().is_empty();
            let solids: Vec<Prop> = block.props.iter().filter(solid).copied().collect();
            // A few at a time: a block with railings has more than a thousand, and
            // knocking one down makes the shape of its lot again.
            let lots = solids.chunks(POSTS_AT_ONCE);
            jobs.extend(lots.map(|lot| Job::Posts(lot.to_vec())));
        }
        jobs.extend(block.meshes.into_iter().map(Job::Draw));
        // Far blocks only carry lamps for their light; posts are too thin.
        if detail == Detail::Full {
            jobs.extend(self.prop_jobs(&block.props));
        }
        jobs.push(Job::Show);
        let jobs = jobs.into_iter().map(|job| (id, detail, job));
        if detail == Detail::Full {
            // Ground to drive on goes ahead of anything only to look at.
            let first_far = self
                .jobs
                .iter()
                .position(|(_, d, _)| *d == Detail::Far)
                .unwrap_or(self.jobs.len());
            let rest = self.jobs.split_off(first_far);
            self.jobs.extend(jobs);
            self.jobs.extend(rest);
        } else {
            self.jobs.extend(jobs);
        }
    }

    fn prop_jobs(&self, props: &[Prop]) -> Vec<Job> {
        let variants = self.prop_variants.max(1) as usize;
        let mut groups: BTreeMap<(usize, [i32; 2]), Vec<Prop>> = BTreeMap::new();
        for prop in props.iter().filter(|p| !p.kind.is_shapeless()) {
            let first = prop.kind as usize * variants;
            let index = first + prop.variant(variants);
            // Kinds that look all the same are drawn together.
            let same = self.prop_meshes.get(first) == self.prop_meshes.get(index);
            let [x, _, z] = prop.position;
            let patch = match prop.kind.is_green() {
                true => [x, z].map(|m| (m / PATCH_M).floor() as i32),
                false => [0; 2],
            };
            let index = if same { first } else { index };
            groups.entry((index, patch)).or_default().push(*prop);
        }
        groups
            .into_iter()
            .map(|((index, _), props)| Job::Place(index, props))
            .collect()
    }

    /// Both versions of a block carry its lamps. One that comes back has the
    /// broken ones mended.
    fn note_lamps(&mut self, block: &Block) {
        let corner = block.id.origin();
        let lamps: Vec<_> = block
            .props
            .iter()
            .filter_map(|p| {
                let (at, color) = lamps::light_of(p, corner)?;
                let high = if p.kind == PropKind::Mast { 0.5 } else { 0.0 };
                Some((vector(at), f32::from(color) + high))
            })
            .collect();
        if !lamps.is_empty() {
            self.lamps.insert(block.id, lamps);
        }
    }

    /// Hands the lamp map to every material that asks for it, once: it has
    /// millions of pixels, more than a frame can take.
    fn light_ground(&mut self) {
        let Some(map) = self.lamp_map.take().and_then(|m| m.join().ok()) else {
            return;
        };
        let picture = |width: usize, height: usize, bytes: &[u8]| {
            let bytes = PackedByteArray::from(bytes);
            Image::create_from_data(width as i32, height as i32, false, Format::RG8, &bytes)
                .and_then(|image| ImageTexture::create_from_image(&image))
        };
        let (Some(tiles), Some(plan)) = (
            picture(map.width, map.height, &map.pixels),
            picture(map.blocks_across, map.blocks_down, &map.plan),
        ) else {
            return;
        };
        let corner = Vector2::new(map.origin.0, map.origin.1);
        for material in self.materials.iter_shared().flatten() {
            if let Ok(mut material) = material.try_cast::<ShaderMaterial>() {
                material.set_shader_parameter("lamp_map", &tiles.to_variant());
                material.set_shader_parameter("lamp_plan", &plan.to_variant());
                material.set_shader_parameter("lamp_corner", &corner.to_variant());
            }
        }
    }

    /// Does the next job. False when there is none.
    fn run_job(&mut self) -> bool {
        let Some((id, detail, job)) = self.jobs.pop_front() else {
            return false;
        };
        let Some(mut node) = self
            .standing
            .get(&(id, detail))
            .and_then(|standing| standing.node.clone())
        else {
            return true;
        };
        let start = Instant::now();
        match job {
            Job::Collide(collider) => {
                let body = self.body(&collider);
                self.put(id, node, body.upcast());
            }
            Job::Posts(props) => {
                if let Some((posts, body)) = Posts::new(props) {
                    self.put(id, node, body.upcast());
                    if let Some(standing) = self.standing.get_mut(&(id, detail)) {
                        standing.posts.push(posts);
                    }
                }
            }
            Job::Draw(mesh) => {
                let mut instance = MeshInstance3D::new_alloc();
                instance.set_mesh(&draw(&mesh));
                if let Some(material) = self.material(mesh.surface) {
                    instance.set_material_override(&material);
                }
                self.put(id, node, instance.upcast());
            }
            Job::Place(index, props) => {
                if let Some(mesh) = self.prop_meshes.get(index).flatten() {
                    let mut many = place(&mesh, &props, id, &self.bustle);
                    let light = props.first().is_some_and(|p| p.kind.loose().is_some());
                    many.set_visibility_range_end(if light {
                        self.thing_reach_m
                    } else {
                        self.prop_reach_m
                    });
                    if let Some(mut shade) = shade_of(&mesh, &many) {
                        many.set_cast_shadows_setting(ShadowCastingSetting::OFF);
                        shade.set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY);
                        shade.set_visibility_range_end(self.prop_reach_m);
                        self.put(id, node.clone(), shade.upcast());
                    }
                    self.put(id, node, many.clone().upcast());
                    let gives = props.first().is_some_and(|p| p.kind.breaks().is_some());
                    if (light || gives)
                        && let Some(standing) = self.standing.get_mut(&(id, detail))
                    {
                        standing.things.extend(things(&mesh, &many, &props, id));
                    }
                }
            }
            Job::Show => {
                if let Some(standing) = self.standing.get_mut(&(id, detail)) {
                    standing.ready = true;
                }
                node.set_visible(true);
                self.refresh_far(id);
            }
        }
        self.worst_job_ms = self.worst_job_ms.max(start.elapsed().as_secs_f64() * 1e3);
        true
    }

    /// The simplified block hides behind the full one and returns without it.
    fn refresh_far(&mut self, id: BlockId) {
        let hidden = self.is_ready(id, Detail::Full);
        if let Some(standing) = self.standing.get_mut(&(id, Detail::Far))
            && standing.ready
            && let Some(node) = standing.node.as_mut()
        {
            node.set_visible(!hidden);
        }
    }

    fn material(&self, surface: Surface) -> Option<Gd<Material>> {
        self.materials.get(surface as usize).flatten()
    }

    fn body(&self, collider: &Collider) -> Gd<StaticBody3D> {
        let faces: PackedVector3Array = collider
            .indices
            .iter()
            .map(|&i| vector(collider.positions[i as usize]))
            .collect();
        let mut shape = ConcavePolygonShape3D::new_gd();
        shape.set_faces(&faces);
        let mut holder = CollisionShape3D::new_alloc();
        holder.set_shape(&shape);
        let mut body = StaticBody3D::new_alloc();
        let dry = collider.surface.grip();
        body.set_meta(DRY_GRIP_META, &dry.to_variant());
        body.set_meta(GRIP_META, &(dry * self.grip).to_variant());
        body.set_meta(ROUGHNESS_META, &collider.surface.roughness().to_variant());
        body.add_child(&holder);
        body
    }
}

impl DcWorld {
    /// Takes away what the cars are running over and tells who throws it.
    fn knock(&mut self) {
        self.strikers.retain(|s| s.body.is_instance_valid());
        let mut hit: Vec<(Thing, Gd<RigidBody3D>)> = Vec::new();
        for striker in &self.strikers {
            // Whoever the traffic carries keeps to its lanes, as the rest of it does.
            let car = striker.body.clone().try_cast::<DcCar>();
            if car.is_ok_and(|car| car.bind().is_shown()) {
                continue;
            }
            let at = striker.body.get_global_position();
            for ((id, _), standing) in &mut self.standing {
                if standing.things.is_empty() || id.distance(at.x, at.z) > NEAR_BLOCK_M {
                    continue;
                }
                // From the last one, so that the places still ahead stay right.
                for index in striker.meets(standing.things.iter()).into_iter().rev() {
                    let mut thing = standing.things.swap_remove(index);
                    thing.hide();
                    for posts in &mut standing.posts {
                        posts.remove(&thing.prop);
                    }
                    // Whatever light it gave is gone.
                    if let Some((at, _)) = lamps::light_of(&thing.prop, id.origin())
                        && let Some(lamps) = self.lamps.get_mut(id)
                    {
                        lamps.retain(|(lamp, _)| lamp.distance_to(vector(at)) > 0.05);
                    }
                    hit.push((thing, striker.body.clone()));
                }
            }
        }
        for (thing, by) in hit {
            let size = Vector3::new(thing.size.radius_m, thing.size.height_m, thing.size.mass_kg);
            let [x, y, z, w] = thing.prop.for_plate();
            let labels = Vector4::new(x, y, z, w);
            self.signals().knocked().emit(
                thing.kind as i64,
                &thing.mesh,
                thing.at,
                size,
                &by,
                labels,
            );
        }
    }
}

/// The light things of a block just drawn, each knowing its instance.
fn things(
    mesh: &Gd<godot::classes::Mesh>,
    many: &Gd<MultiMeshInstance3D>,
    props: &[Prop],
    id: BlockId,
) -> Vec<Thing> {
    let Some(many) = many.get_multimesh() else {
        return Vec::new();
    };
    let (x, z) = id.origin();
    let whole = props.iter().enumerate();
    whole
        .filter_map(|(index, prop)| {
            let at = stand(prop);
            Some(Thing {
                kind: prop.kind,
                size: prop.kind.loose().or(prop.kind.breaks())?,
                at: Transform3D::new(at.basis, at.origin + Vector3::new(x, 0.0, z)),
                many: many.clone(),
                index: index as i32,
                mesh: mesh.clone(),
                prop: *prop,
            })
        })
        .collect()
}

/// Where a prop stands in its block.
pub fn stand(prop: &Prop) -> Transform3D {
    let basis = Basis::from_axis_angle(Vector3::UP, prop.yaw).scaled(Vector3::splat(prop.scale));
    Transform3D::new(basis, vector(prop.position))
}

fn forget(held: &mut BTreeMap<BlockId, Vec<Detail>>, id: BlockId, detail: Detail) {
    if let Some(details) = held.get_mut(&id) {
        details.retain(|d| *d != detail);
    }
}

fn vector([x, y, z]: [f32; 3]) -> Vector3 {
    Vector3::new(x, y, z)
}

fn draw(mesh: &Mesh) -> Gd<ArrayMesh> {
    let positions: PackedVector3Array = mesh.positions.iter().map(|p| vector(*p)).collect();
    let normals: PackedVector3Array = mesh.normals.iter().map(|n| vector(*n)).collect();
    let uvs: PackedVector2Array = mesh
        .uvs
        .iter()
        .map(|uv| Vector2::new(uv[0], uv[1]))
        .collect();
    let colors: PackedColorArray = mesh
        .colors
        .iter()
        .map(|c| Color::from_rgba8(c[0], c[1], c[2], c[3]))
        .collect();
    let indices: PackedInt32Array = mesh.indices.iter().map(|&i| i as i32).collect();
    let mut arrays = VarArray::new();
    arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    arrays.set(ArrayType::VERTEX.ord() as usize, &positions.to_variant());
    arrays.set(ArrayType::NORMAL.ord() as usize, &normals.to_variant());
    arrays.set(ArrayType::TEX_UV.ord() as usize, &uvs.to_variant());
    arrays.set(ArrayType::COLOR.ord() as usize, &colors.to_variant());
    arrays.set(ArrayType::INDEX.ord() as usize, &indices.to_variant());
    let mut out = ArrayMesh::new_gd();
    out.add_surface_from_arrays(PrimitiveType::TRIANGLES, &arrays);
    out
}

/// The instance colour tells the material what is special about each one:
/// r is random; g is 1 for sodium lamps; b, on the posts people stick paper on, is
/// how busy the street is, and on a column the name it shows. When a traffic light turns goes in its
/// custom values, and so does what is written on a sign.
/// What throws the shadow of `many`, if `mesh` brings something simpler for that.
fn shade_of(
    mesh: &Gd<godot::classes::Mesh>,
    many: &Gd<MultiMeshInstance3D>,
) -> Option<Gd<MultiMeshInstance3D>> {
    if !mesh.has_meta(SHADE_META) {
        return None;
    }
    let shape = mesh.get_meta(SHADE_META);
    let shape = shape.try_to::<Gd<godot::classes::Mesh>>().ok()?;
    let mut same = many.get_multimesh()?.duplicate_resource();
    same.set_mesh(&shape);
    let mut shade = MultiMeshInstance3D::new_alloc();
    shade.set_multimesh(&same);
    Some(shade)
}

fn place(
    mesh: &Gd<godot::classes::Mesh>,
    props: &[Prop],
    id: BlockId,
    bustle: &Bustle,
) -> Gd<MultiMeshInstance3D> {
    let corner = id.origin();
    let mut many = MultiMesh::new_gd();
    many.set_transform_format(TransformFormat::TRANSFORM_3D);
    many.set_use_colors(true);
    let told = |p: &Prop| p.phase.is_some() || p.labels != BLANK;
    many.set_use_custom_data(props.iter().any(told));
    many.set_mesh(mesh);
    many.set_instance_count(props.len() as i32);
    for (i, prop) in props.iter().enumerate() {
        let i = i as i32;
        let mut at = stand(prop);
        if prop.kind == PropKind::Railing {
            // Its posts stay upright and its rails follow the ground.
            let mut along = at.basis.col_a();
            along.y += prop.slope();
            at.basis.set_col_a(along);
        }
        many.set_instance_transform(i, at);
        let special = match prop.kind {
            PropKind::TrafficLight | PropKind::Column => false,
            _ => lamps::light_of(prop, corner).is_some_and(|(_, color)| color == lamps::SODIUM),
        };
        let random = (prop.dice() >> 8 & 0xFF) as f32 / 255.0;
        // These are painted by their vertices, which this multiplies.
        let painted = matches!(prop.kind, PropKind::Bench | PropKind::Cloth)
            || (prop.kind.loose().is_some() && prop.kind != PropKind::BusTotem);
        let color = if painted {
            Color::WHITE
        } else {
            let paper = if matches!(prop.kind, PropKind::Pole | PropKind::StreetLight) {
                bustle.at([corner.0 + prop.position[0], corner.1 + prop.position[2]])
            } else if prop.kind == PropKind::Column {
                // Its custom values say when the light turns.
                f32::from(prop.labels[0])
            } else {
                0.0
            };
            Color::from_rgb(random, f32::from(u8::from(special)), paper)
        };
        many.set_instance_color(i, color);
        if told(prop) {
            let lens = prop.phase.as_ref().map(|phase| phase.for_lens());
            let [r, g, b, a] = lens.unwrap_or_else(|| prop.for_plate());
            many.set_instance_custom_data(i, Color::from_rgba(r, g, b, a));
        }
    }
    let mut instance = MultiMeshInstance3D::new_alloc();
    instance.set_multimesh(&many);
    instance
}
