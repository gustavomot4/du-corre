//! `DcWorld`: the generated map around the player, loaded as it goes.
//!
//! `dc_world` decides what to load and reads it on worker threads. This node
//! only hands the finished pieces to the engine, a few per frame within a time
//! budget, because meshes and collision shapes have to be made on the main
//! thread.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::time::{Duration, Instant};

use dc_world::{
    Block, BlockId, Collider, Detail, LampMap, Loader, Manifest, Mesh, Prop, PropKind, Ring, Step,
    StreetClass, StreetGraph, Surface, lamps,
};
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{
    ArrayMesh, CollisionShape3D, ConcavePolygonShape3D, INode3D, Image, ImageTexture, Material,
    MeshInstance3D, MultiMesh, MultiMeshInstance3D, Node3D, ProjectSettings, ShaderMaterial,
    StaticBody3D,
};
use godot::prelude::*;

use crate::car::{GRIP_META, ROUGHNESS_META};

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

/// The collider's own grip, before the weather.
const DRY_GRIP_META: &str = "dc_dry_grip";

/// Something still to be handed to the engine.
enum Job {
    Collide(Collider),
    Draw(Mesh),
    /// Index in `prop_meshes`, and where.
    Place(usize, Vec<Prop>),
    /// Everything before it is in: show the block.
    Show,
}

/// A block on its way in or already standing.
#[derive(Default)]
struct Standing {
    node: Option<Gd<Node3D>>,
    ready: bool,
}

/// Loads the map in blocks around the node it follows.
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
    /// Main thread time for new pieces per frame, ms.
    #[export]
    #[init(val = 1.5)]
    budget_ms: f64,
    /// Grip of everything relative to dry, for rain.
    #[export]
    #[init(val = 1.0)]
    grip: f32,
    follow: Option<Gd<Node3D>>,
    manifest: Option<Manifest>,
    ids: Vec<BlockId>,
    streets: StreetGraph,
    ring: Ring,
    loader: Option<Loader>,
    held: BTreeMap<BlockId, Vec<Detail>>,
    standing: BTreeMap<(BlockId, Detail), Standing>,
    jobs: VecDeque<(BlockId, Detail, Job)>,
    lamp_map: Option<LampMap>,
    /// By block: where each street light hangs and whether it is sodium.
    lamps: BTreeMap<BlockId, Vec<(Vector3, bool)>>,
    lamps_changed: bool,
    last_plan: Option<Vector3>,
    last_position: Option<Vector3>,
    velocity: Vector3,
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
        while start.elapsed() < budget && self.run_job() {}
        if self.jobs.is_empty() {
            self.light_ground();
        }
        self.worst_ms = self.worst_ms.max(start.elapsed().as_secs_f64() * 1e3);
    }

    fn exit_tree(&mut self) {
        // The readers live in this library; wait for them before it can go.
        self.loader = None;
    }
}

#[godot_api]
impl DcWorld {
    /// Whether there is a map. It is generated, not in the repository.
    #[func]
    fn is_open(&self) -> bool {
        self.loader.is_some()
    }

    fn open(&mut self) {
        let folder = ProjectSettings::singleton().globalize_path(&self.folder);
        let folder = folder.to_string();
        let folder = Path::new(&folder);
        let read =
            |name: &str| std::fs::read(folder.join(name)).map_err(|e| format!("{name}: {e}"));
        let opened = read("world.toml")
            .and_then(|b| String::from_utf8(b).map_err(|e| e.to_string()))
            .and_then(|t| Manifest::from_toml(&t).map_err(|e| e.to_string()))
            .and_then(|m| {
                let graph =
                    StreetGraph::decode(&read("streets.bin")?).map_err(|e| e.to_string())?;
                Ok((m, graph))
            });
        match opened {
            Ok((manifest, streets)) => {
                self.ids = manifest.block_ids().collect();
                self.lamp_map = Some(LampMap::new(&self.ids));
                self.manifest = Some(manifest);
                self.streets = streets;
                self.loader = Some(Loader::new(folder, READERS));
            }
            Err(why) => {
                godot_warn!("DcWorld: no map in {}: {why}", folder.display());
            }
        }
    }

    /// The node the map loads around.
    #[func]
    fn follow(&mut self, node: Option<Gd<Node3D>>) {
        self.follow = node;
        self.last_plan = None;
        self.last_position = None;
    }

    /// Loads everything needed around `position` before returning, for the
    /// first frame and for a jump across the map.
    #[func]
    fn load_around(&mut self, position: Vector3) {
        self.replan(position, position);
        while self.busy() {
            self.receive();
            while self.run_job() {}
            std::thread::yield_now();
        }
        self.light_ground();
        self.worst_ms = 0.0;
        self.worst_job_ms = 0.0;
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
        for node in self.standing.values().filter_map(|s| s.node.as_ref()) {
            for child in node.get_children().iter_shared() {
                if let Ok(mut body) = child.try_cast::<StaticBody3D>() {
                    let dry = body.get_meta(DRY_GRIP_META).try_to::<f32>().unwrap_or(1.0);
                    body.set_meta(GRIP_META, &(dry * grip).to_variant());
                }
            }
        }
    }

    /// Whether anything is still on its way in.
    #[func]
    fn busy(&self) -> bool {
        !self.jobs.is_empty()
            || self.held.iter().any(|(id, details)| {
                details
                    .iter()
                    .any(|d| !self.standing.contains_key(&(*id, *d)))
            })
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

    /// Streets for the HUD's map, as `street_mesh.gd` takes them.
    #[func]
    fn map_streets(&self) -> Array<VarDictionary> {
        self.streets
            .streets
            .iter()
            .filter(|s| s.class < StreetClass::Service)
            .map(|street| {
                let points: PackedVector2Array = street
                    .points
                    .iter()
                    .map(|p| Vector2::new(p[0], p[2]))
                    .collect();
                vdict! {
                    "points" => &points,
                    "width" => street.width_m,
                    "main" => street.class <= StreetClass::Secondary,
                    "closed" => false,
                    "name" => street.name.as_str(),
                }
            })
            .collect()
    }

    /// Empty: the city has too many buildings for the map's drawing.
    #[func]
    fn map_blocks(&self) -> VarArray {
        VarArray::new()
    }

    /// Street lamps closer than `reach` to `position`: x, y, z of the light and
    /// w = 1 for a sodium one.
    #[func]
    fn lamps_near(&self, position: Vector3, reach: f32) -> PackedVector4Array {
        self.lamps
            .iter()
            .filter(|(id, _)| id.distance(position.x, position.z) <= reach)
            .flat_map(|(_, lamps)| lamps)
            .filter(|(at, _)| at.distance_to(position) <= reach)
            .map(|(at, sodium)| Vector4::new(at.x, at.y, at.z, f32::from(u8::from(*sodium))))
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
    fn is_ready(&self, id: BlockId, detail: Detail) -> bool {
        self.standing.get(&(id, detail)).is_some_and(|s| s.ready)
    }

    fn track(&mut self, delta: f32) {
        let Some(position) = self
            .follow
            .as_ref()
            .filter(|n| n.is_instance_valid())
            .map(|n| n.get_global_position())
        else {
            return;
        };
        if let Some(last) = self.last_position.replace(position) {
            let step = position - last;
            self.velocity = if step.length() > JUMP_M || delta <= 0.0 {
                Vector3::ZERO
            } else {
                self.velocity.lerp(step / delta, 0.1)
            };
        }
        if self
            .last_plan
            .is_none_or(|p| p.distance_to(position) > REPLAN_M)
        {
            self.replan(position, position + self.velocity * LOOK_AHEAD_S);
        }
    }

    fn replan(&mut self, position: Vector3, ahead: Vector3) {
        let Some(loader) = &self.loader else {
            return;
        };
        self.last_plan = Some(position);
        // What the readers had not started goes back into the plan, so the
        // order always follows where the car is now.
        for (id, detail) in loader.want([]) {
            forget(&mut self.held, id, detail);
        }
        let steps = self.ring.plan(
            &self.ids,
            &self.held,
            (position.x, position.z),
            (ahead.x, ahead.z),
        );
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
                            node: None,
                            ready: true,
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
                ready: false,
            },
        );
        let mut jobs: Vec<Job> = block.colliders.into_iter().map(Job::Collide).collect();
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
        let mut groups: BTreeMap<usize, Vec<Prop>> = BTreeMap::new();
        for prop in props {
            let variant = scatter(prop.position) as usize % variants;
            groups
                .entry(prop.kind as usize * variants + variant)
                .or_default()
                .push(*prop);
        }
        groups
            .into_iter()
            .map(|(index, props)| Job::Place(index, props))
            .collect()
    }

    /// Both versions of a block carry its lamps; the first to arrive counts.
    fn note_lamps(&mut self, block: &Block) {
        if self.lamps.contains_key(&block.id) {
            return;
        }
        let (left, top) = block.id.origin();
        let lamps: Vec<_> = block
            .props
            .iter()
            .filter(|p| p.kind == PropKind::StreetLight)
            .map(|p| {
                let [x, y, z] = p.position;
                let (x, z) = lamps::head(left + x, top + z, p.yaw);
                (
                    Vector3::new(x, y + lamps::LAMP_HEIGHT_M, z),
                    lamps::is_sodium(x, z),
                )
            })
            .collect();
        if lamps.is_empty() {
            return;
        }
        if let Some(map) = self.lamp_map.as_mut() {
            map.add(block);
            self.lamps_changed = true;
        }
        self.lamps.insert(block.id, lamps);
    }

    /// Hands the lamp map to every material that asks for it.
    fn light_ground(&mut self) {
        if !std::mem::take(&mut self.lamps_changed) {
            return;
        }
        let Some(map) = &self.lamp_map else {
            return;
        };
        let bytes = PackedByteArray::from(map.pixels.as_slice());
        let Some(texture) = Image::create_from_data(
            map.width as i32,
            map.height as i32,
            false,
            Format::RG8,
            &bytes,
        )
        .and_then(|image| ImageTexture::create_from_image(&image)) else {
            return;
        };
        let area = Vector4::new(
            map.origin.0,
            map.origin.1,
            map.width as f32 * lamps::LAMP_PIXEL_M,
            map.height as f32 * lamps::LAMP_PIXEL_M,
        );
        for material in self.materials.iter_shared().flatten() {
            if let Ok(mut material) = material.try_cast::<ShaderMaterial>() {
                material.set_shader_parameter("lamp_map", &texture.to_variant());
                material.set_shader_parameter("lamp_area", &area.to_variant());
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
            Job::Collide(collider) => node.add_child(&self.body(&collider)),
            Job::Draw(mesh) => {
                let mut instance = MeshInstance3D::new_alloc();
                instance.set_mesh(&draw(&mesh));
                if let Some(material) = self.material(mesh.surface) {
                    instance.set_material_override(&material);
                }
                node.add_child(&instance);
            }
            Job::Place(index, props) => {
                if let Some(mesh) = self.prop_meshes.get(index).flatten() {
                    let mut many = place(&mesh, &props, id);
                    many.set_visibility_range_end(self.prop_reach_m);
                    node.add_child(&many);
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

/// A repeatable number from a position, for variety.
fn scatter([x, _, z]: [f32; 3]) -> u32 {
    let h = x.to_bits().wrapping_mul(0x9E37_79B1) ^ z.to_bits().rotate_left(15);
    let h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
    h ^ (h >> 13)
}

/// The instance colour tells the material what is special about each one:
/// r is random; g is 1 for sodium lamps, and for traffic lights 0 or 1 for the
/// two crossing directions.
fn place(mesh: &Gd<godot::classes::Mesh>, props: &[Prop], id: BlockId) -> Gd<MultiMeshInstance3D> {
    let (left, top) = id.origin();
    let mut many = MultiMesh::new_gd();
    many.set_transform_format(TransformFormat::TRANSFORM_3D);
    many.set_use_colors(true);
    many.set_mesh(mesh);
    many.set_instance_count(props.len() as i32);
    for (i, prop) in props.iter().enumerate() {
        let i = i as i32;
        let [x, _, z] = prop.position;
        let basis =
            Basis::from_axis_angle(Vector3::UP, prop.yaw).scaled(Vector3::splat(prop.scale));
        many.set_instance_transform(i, Transform3D::new(basis, vector(prop.position)));
        let special = match prop.kind {
            PropKind::StreetLight => {
                let (x, z) = lamps::head(left + x, top + z, prop.yaw);
                lamps::is_sodium(x, z)
            }
            PropKind::TrafficLight => dc_traffic::takes_second_half(prop.yaw),
            _ => false,
        };
        let random = (scatter(prop.position) >> 8 & 0xFF) as f32 / 255.0;
        many.set_instance_color(
            i,
            Color::from_rgb(random, f32::from(u8::from(special)), 0.0),
        );
    }
    let mut instance = MultiMeshInstance3D::new_alloc();
    instance.set_multimesh(&many);
    instance
}
