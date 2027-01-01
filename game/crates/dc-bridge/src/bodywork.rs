//! `DcBodywork`: draws the damage of a `DcCar` on the meshes of its body.
//!
//! It keeps every mesh as it left the factory and, after a crash, writes the
//! ones that were reached again. The dents themselves come from
//! `dc_vehicle::Damage`; the materials read the vertex colour, white where the
//! paint is whole, to show bare metal.
//!
//! Moving 100,000 vertices takes longer than a frame has to spare, so a thread
//! does it, down to the bytes the graphics card takes, and `draw` hands the
//! finished meshes over a few at a time. The mesh itself is only made again when
//! something comes off it.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use dc_core::frame::Vec3;
use dc_vehicle::{BodySpec, Coarse, Damage, Panel, Shape};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Engine, Material, Mesh, MeshInstance3D, RenderingServer};
use godot::obj::EngineBitfield;
use godot::prelude::*;

use crate::car::{DcCar, to_core, to_godot};
use crate::garage::models;

/// Vertices handed over per frame by all the cars together, about 1 ms. The
/// largest mesh alone may pass it.
const VERTICES_PER_FRAME: usize = 30_000;
/// The same for a mesh that has to be made again, which costs this much more.
const MAKING_AGAIN: usize = 5;
/// Bytes of a place, of a normal and of a colour in the engine's meshes.
const POINT_BYTES: usize = 12;
const NORMAL_BYTES: usize = 4;
const COLOR_BYTES: usize = 4;
/// On a mesh, what car_model.gd worked out for far away: `{error in m: indices}`,
/// as `ArrayMesh` takes it but does not give back.
const COARSE_META: &str = "coarse";
/// The same for its corners, normals and triangles, as `surface_get_arrays` gives them.
const ARRAYS_META: &str = "arrays";
/// The pieces of the generated car that are the shell itself; the others lie on it.
const SHELL: [&str; 2] = ["pintura", "caixaRoda"];

struct Held {
    node: Gd<MeshInstance3D>,
    panel: Arc<Panel>,
    /// The panel without a scratch.
    whole: Arc<Shape>,
    /// The mesh is only of this car. Until then it is the one every car like it wears.
    own: bool,
    /// Still shows an older damage than `shown`.
    late: bool,
    /// Another piece of the workshop is in its place.
    covered: bool,
    /// Triangle corners of the mesh as it is now, and the box around it.
    drawn: usize,
    around: Aabb,
    /// The engine lays the mesh out the way `Bytes` does.
    plain: bool,
}

/// A mesh from the thread, ready for the graphics card.
struct Fresh {
    shape: Shape,
    /// Every place and then every normal.
    corners: Vec<u8>,
    colors: Vec<u8>,
}

/// A mesh as it left the factory, worked out once in a thread. It stays with the mesh it
/// was read from, for every car that comes with that one.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct DcWhole {
    making: Option<JoinHandle<Option<(Panel, Shape)>>>,
    made: Option<Whole>,
}

#[derive(Clone)]
struct Whole {
    panel: Arc<Panel>,
    shape: Arc<Shape>,
    around: Aabb,
    /// None when nothing is left of it, and whether the engine lays it out as `Bytes`.
    mesh: Option<Gd<ArrayMesh>>,
    plain: bool,
}

impl DcWhole {
    /// The one that a mesh carries, which starts to be worked out if it is the first time.
    fn of(
        node: &Gd<MeshInstance3D>,
        body: &BodySpec,
        car: &str,
        simple_m: f32,
    ) -> Option<Gd<Self>> {
        let mut mesh = node.get_mesh()?;
        let shell = SHELL.contains(&node.get_name().to_string().as_str());
        let kind = if shell { "shell" } else { "over" };
        let fine = (simple_m * 1e4).round() as i32;
        let key = format!(
            "whole_{}_{kind}_{fine}",
            car.replace(|c: char| !c.is_ascii_alphanumeric(), "_")
        );
        if mesh.has_meta(&key) {
            return mesh.get_meta(&key).try_to::<Gd<Self>>().ok();
        }
        let raw = Raw::read(&mesh)?;
        let body = *body;
        let making = std::thread::spawn(move || {
            let panel = Panel::new(raw.points, raw.normals, raw.indices, &body)?;
            let panel = panel.with_coarse(raw.coarse).simplified(simple_m);
            let panel = if shell { panel } else { panel.laid_over() };
            let shape = panel.shaped(&Damage::default());
            Some((panel, shape))
        });
        let new = Gd::from_object(Self {
            making: Some(making),
            made: None,
        });
        mesh.set_meta(&key, &new.to_variant());
        Some(new)
    }

    fn is_worked_out(&self) -> bool {
        self.making.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// Waits for the thread. None for a mesh that is not made of plain triangles.
    fn take(&mut self) -> Option<Whole> {
        if let Some((panel, shape)) = self.making.take().and_then(|m| m.join().ok()).flatten() {
            let mesh = (!shape.indices.is_empty()).then(|| {
                let mut mesh = ArrayMesh::new_gd();
                add_surface(&mut mesh, &shape);
                mesh
            });
            self.made = Some(Whole {
                panel: Arc::new(panel),
                around: around(&shape),
                shape: Arc::new(shape),
                plain: mesh.as_ref().is_some_and(is_plain),
                mesh,
            });
        }
        self.made.clone()
    }
}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcBodywork {
    car: String,
    /// Where the loose things of this car are.
    body: Option<BodySpec>,
    /// Detail finer than this stays out, m.
    simple_m: f32,
    held: Vec<Held>,
    shown: Damage,
    /// Meshes on their way from the thread, by position in `held`.
    coming: Option<Receiver<(usize, Fresh)>>,
}

#[godot_api]
impl DcBodywork {
    /// Says which car the meshes are of, by the name of its sheet. Call it before
    /// `adopt`.
    #[func]
    fn of_car(&mut self, car: GString) {
        self.car = car.to_string();
        let car = &self.car;
        let model = models().iter().find(|model| model.id == *car);
        self.body = model.map(|model| model.chassis.body);
        if self.body.is_none() {
            godot_error!("DcBodywork: there is no car called {car}");
        }
    }

    /// Leaves out detail finer than this, m, of what is adopted from here on: for
    /// cars that nobody stands next to. The meshes need their versions for far away.
    #[func]
    fn keep_simple(&mut self, error_m: f32) {
        self.simple_m = error_m;
    }

    /// Takes charge of a mesh that stands in the car's own frame. False, leaving
    /// it alone, if it is not made of plain triangles.
    ///
    /// The mesh is written again at once, whole, the way a dented one is. A new
    /// kind of mesh tears the picture the first time it is drawn, and that must
    /// not be in the middle of a crash.
    #[func]
    fn adopt(&mut self, node: Gd<MeshInstance3D>) -> bool {
        let whole = self
            .body
            .and_then(|body| DcWhole::of(&node, &body, &self.car, self.simple_m))
            .and_then(|mut whole| whole.bind_mut().take());
        whole.is_some_and(|whole| self.hold(node, whole))
    }

    /// The same for a copy of a piece this car already has, which stands for it
    /// somewhere else.
    #[func]
    fn adopt_copy(&mut self, node: Gd<MeshInstance3D>, of: Gd<MeshInstance3D>) -> bool {
        let same = |held: &&Held| held.node.is_instance_valid() && held.node == of;
        let Some(held) = self.held.iter().find(same) else {
            return self.adopt(node);
        };
        let mesh = (!held.whole.indices.is_empty()).then(|| {
            let mut mesh = ArrayMesh::new_gd();
            add_surface(&mut mesh, &held.whole);
            mesh
        });
        let whole = Whole {
            panel: Arc::clone(&held.panel),
            shape: Arc::clone(&held.whole),
            around: around(&held.whole),
            plain: mesh.as_ref().is_some_and(is_plain),
            mesh,
        };
        self.hold(node, whole)
    }

    /// Takes a piece out of sight because another one is in its place, or brings it
    /// back. Its own dents never show it again. False for a mesh that is not here.
    #[func]
    fn cover(&mut self, node: Gd<MeshInstance3D>, covered: bool) -> bool {
        let same = |held: &&mut Held| held.node.is_instance_valid() && held.node == node;
        let Some(held) = self.held.iter_mut().find(same) else {
            return false;
        };
        held.covered = covered;
        held.show();
        true
    }

    /// Works out ahead, in threads, what `adopt` will want of these meshes. Call it
    /// once per frame until it answers true: each time it finishes a few of them.
    #[func]
    fn prepare(&self, nodes: Array<Gd<MeshInstance3D>>) -> bool {
        const EACH: Duration = Duration::from_micros(1_500);
        let Some(body) = self.body else {
            return true;
        };
        let start = Instant::now();
        let mut done = true;
        for node in nodes.iter_shared() {
            if start.elapsed() > EACH {
                return false;
            }
            let Some(mut whole) = DcWhole::of(&node, &body, &self.car, self.simple_m) else {
                continue;
            };
            let mut whole = whole.bind_mut();
            if whole.is_worked_out() {
                whole.take();
            } else {
                done = false;
            }
        }
        done
    }

    /// Starts bringing the meshes up to the car's damage; `draw` shows them.
    /// Returns how many have to change.
    #[func]
    fn show(&mut self, car: Gd<DcCar>) -> i64 {
        let damage = car.bind().damage().clone();
        let marks = damage.changes_since(&self.shown);
        let (lost, before) = (damage.lost(), self.shown.lost());
        for held in &mut self.held {
            let fell = (0..lost.len()).any(|i| lost[i] != before[i] && held.panel.has_loose(i));
            held.late |= fell || held.panel.touched_by(&marks);
        }
        self.shown = damage;
        self.start();
        self.held.iter().filter(|held| held.late).count() as i64
    }

    /// Hands over what the thread has finished, a little per frame. True while
    /// there is more to come.
    #[func]
    fn draw(&mut self) -> bool {
        let Some(coming) = self.coming.as_ref() else {
            return self.make_own();
        };
        while spend(0) < VERTICES_PER_FRAME {
            match coming.try_recv() {
                Ok((index, _)) if !self.held[index].node.is_instance_valid() => {}
                Ok((index, fresh)) => {
                    let count = fresh.shape.points.len();
                    let again = self.held[index].update(&fresh);
                    spend(if again { count * MAKING_AGAIN } else { count });
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    self.coming = None;
                    return self.make_own();
                }
            }
        }
        true
    }

    /// The box around a mesh with its dents, which the mesh itself does not know.
    #[func]
    fn drawn_box(&self, node: Gd<MeshInstance3D>) -> Aabb {
        let held = self
            .held
            .iter()
            .find(|held| held.node.is_instance_valid() && held.node == node);
        held.map_or_else(Aabb::default, |held| held.around)
    }

    /// Something that can come off (`DcCar.damage_report` has the order), with
    /// its materials: `{mesh, center}`, the mesh around its own centre. Empty if
    /// the car has no such thing.
    #[func]
    fn piece(&self, which: i64) -> VarDictionary {
        let Ok(which) = usize::try_from(which) else {
            return VarDictionary::new();
        };
        let parts: Vec<(Shape, Option<Gd<Material>>)> = self
            .held
            .iter()
            .filter(|h| h.node.is_instance_valid() && h.panel.has_loose(which))
            .map(|h| (h.panel.piece(which), h.node.get_active_material(0)))
            .collect();
        let corners = parts.iter().flat_map(|(shape, _)| {
            let points = &shape.points;
            shape.indices.iter().map(|i| to_godot(points[*i as usize]))
        });
        let Some((low, high)) = corners.fold(None, |sides: Option<(Vector3, Vector3)>, p| {
            let (low, high) = sides.unwrap_or((p, p));
            Some((low.coord_min(p), high.coord_max(p)))
        }) else {
            return VarDictionary::new();
        };
        let center = (low + high) * 0.5;
        let mut mesh = ArrayMesh::new_gd();
        for (mut shape, material) in parts {
            for point in &mut shape.points {
                *point = *point - to_core(center);
            }
            add_surface(&mut mesh, &shape);
            if let Some(material) = material {
                let last = mesh.get_surface_count() - 1;
                mesh.surface_set_material(last, &material);
            }
        }
        vdict! { "mesh" => &mesh, "center" => center }
    }
}

impl DcBodywork {
    fn hold(&mut self, mut node: Gd<MeshInstance3D>, whole: Whole) -> bool {
        // Bumpers and wings of the workshop come and go. The thread counts on the
        // order, so nothing moves while it works.
        if self.coming.is_none() {
            self.held.retain(|held| held.node.is_instance_valid());
        }
        if let Some(mesh) = &whole.mesh {
            // The material lives on the instance (car_finish.gd) and stays there.
            let own = node.get_active_material(0);
            node.set_mesh(mesh);
            if let Some(material) = own {
                node.set_surface_override_material(0, &material);
            }
        }
        let late = !self.shown.is_none();
        let mut held = Held {
            node,
            covered: false,
            drawn: whole.shape.indices.len(),
            panel: whole.panel,
            whole: whole.shape,
            own: false,
            late,
            around: whole.around,
            plain: whole.plain,
        };
        held.show();
        self.held.push(held);
        if late {
            self.start();
        }
        true
    }

    /// Gives this car meshes of its own, a few per frame, so that a crash finds them
    /// there and only has to move their corners. True while some are missing.
    fn make_own(&mut self) -> bool {
        for held in self.held.iter_mut().filter(|held| !held.own) {
            if spend(0) >= VERTICES_PER_FRAME {
                return true;
            }
            let whole = Arc::clone(&held.whole);
            let late = held.late;
            held.write(&whole);
            held.late = late;
            spend(whole.points.len() * MAKING_AGAIN);
        }
        false
    }

    /// Works out every late mesh in a thread. One already running gives up when
    /// it finds nobody listening, and its work is done again.
    fn start(&mut self) {
        let late = |(index, held): (usize, &Held)| {
            let wanted = held.late && held.node.is_instance_valid();
            wanted.then(|| (index, Arc::clone(&held.panel)))
        };
        let work: Vec<_> = self.held.iter().enumerate().filter_map(late).collect();
        let damage = self.shown.clone();
        let (send, coming) = channel();
        self.coming = Some(coming);
        let worker = std::thread::spawn(move || {
            for (index, panel) in work {
                if QUITTING.load(Ordering::Relaxed) {
                    return;
                }
                if send
                    .send((index, Fresh::new(panel.shaped(&damage))))
                    .is_err()
                {
                    return;
                }
            }
        });
        if let Ok(mut workers) = WORKERS.lock() {
            workers.retain(|w| !w.is_finished());
            workers.push(worker);
        }
    }
}

/// The threads of every car, and whether they have to stop after the mesh they
/// are at.
static WORKERS: Mutex<Vec<JoinHandle<()>>> = Mutex::new(Vec::new());
static QUITTING: AtomicBool = AtomicBool::new(false);

/// Quitting unloads this library: a thread still inside it would crash the game on
/// the way out. A `RefCounted` is not told, so the library itself waits.
pub fn finish() {
    QUITTING.store(true, Ordering::Relaxed);
    let workers = WORKERS.lock().map(|mut w| std::mem::take(&mut *w));
    for worker in workers.into_iter().flatten() {
        let _ = worker.join();
    }
}

/// Adds to what every car handed over in this frame, and returns the sum.
fn spend(vertices: usize) -> usize {
    static FRAME: AtomicU64 = AtomicU64::new(0);
    static SPENT: AtomicUsize = AtomicUsize::new(0);
    let now = Engine::singleton().get_process_frames();
    if FRAME.swap(now, Ordering::Relaxed) != now {
        SPENT.store(0, Ordering::Relaxed);
    }
    SPENT.fetch_add(vertices, Ordering::Relaxed) + vertices
}

impl Fresh {
    fn new(shape: Shape) -> Self {
        let count = shape.points.len();
        let mut corners = Vec::with_capacity(count * (POINT_BYTES + NORMAL_BYTES));
        for p in &shape.points {
            for v in [p.x, p.y, p.z] {
                corners.extend(v.to_le_bytes());
            }
        }
        for n in &shape.normals {
            for v in octahedral([n.x, n.y, n.z]) {
                corners.extend(v.to_le_bytes());
            }
        }
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
        let paint = |scar: &f32| [byte(1.0 - scar), 255, 255, 255];
        let colors = shape.scars.iter().flat_map(paint).collect();
        Self {
            shape,
            corners,
            colors,
        }
    }
}

fn around(shape: &Shape) -> Aabb {
    let mut points = shape.points.iter().map(|p| to_godot(*p));
    let first = points.next().unwrap_or_default();
    let (low, high) = points.fold((first, first), |(low, high), p| {
        (low.coord_min(p), high.coord_max(p))
    });
    Aabb::from_position_end(low, high)
}

/// A direction as two numbers, the way `Vector3.octahedron_encode` and the
/// engine's shaders have it.
fn octahedral([x, y, z]: [f32; 3]) -> [u16; 2] {
    let sum = (x.abs() + y.abs() + z.abs()).max(f32::MIN_POSITIVE);
    let (x, y, z) = (x / sum, y / sum, z / sum);
    let sign = |v: f32| if v >= 0.0 { 1.0 } else { -1.0 };
    let (u, v) = if z >= 0.0 {
        (x, y)
    } else {
        ((1.0 - y.abs()) * sign(x), (1.0 - x.abs()) * sign(y))
    };
    [u, v].map(|c| ((c * 0.5 + 0.5) * 65_535.0).clamp(0.0, 65_535.0) as u16)
}

/// Whether the engine keeps the corners of this mesh the way `Fresh` writes them.
fn is_plain(mesh: &Gd<ArrayMesh>) -> bool {
    let count = mesh.surface_get_array_len(0);
    let format = mesh.surface_get_format(0);
    let server = RenderingServer::singleton();
    let format = godot::classes::rendering_server::ArrayFormat::from_ord(format.ord());
    let offset = |kind: ArrayType| {
        let kind = kind.ord();
        server.mesh_surface_get_format_offset(format, count, kind) as usize
    };
    server.mesh_surface_get_format_vertex_stride(format, count) as usize == POINT_BYTES
        && server.mesh_surface_get_format_normal_tangent_stride(format, count) as usize
            == NORMAL_BYTES
        && server.mesh_surface_get_format_attribute_stride(format, count) as usize == COLOR_BYTES
        && offset(ArrayType::NORMAL) == POINT_BYTES * count as usize
        && offset(ArrayType::COLOR) == 0
}

impl Held {
    /// In sight unless nothing is left of it or another piece took its place.
    fn show(&mut self) {
        self.node.set_visible(self.drawn > 0 && !self.covered);
    }

    /// Puts the dents on the mesh. True if it had to be made again.
    fn update(&mut self, fresh: &Fresh) -> bool {
        let same = self.own && self.plain && fresh.shape.indices.len() == self.drawn;
        let mesh = same
            .then(|| self.node.is_instance_valid().then(|| self.node.get_mesh()))
            .flatten()
            .flatten()
            .and_then(|mesh| mesh.try_cast::<ArrayMesh>().ok());
        let Some(mut mesh) = mesh else {
            self.write(&fresh.shape);
            return true;
        };
        self.late = false;
        self.around = around(&fresh.shape);
        let bytes = PackedByteArray::from(fresh.corners.as_slice());
        mesh.surface_update_vertex_region(0, 0, &bytes);
        let bytes = PackedByteArray::from(fresh.colors.as_slice());
        mesh.surface_update_attribute_region(0, 0, &bytes);
        false
    }

    fn write(&mut self, shape: &Shape) {
        self.late = false;
        self.own = true;
        self.drawn = shape.indices.len();
        self.around = around(shape);
        self.plain = false;
        if !self.node.is_instance_valid() {
            return;
        }
        // The material lives on the instance (car_finish.gd) and stays there.
        let own = self.node.get_active_material(0);
        let mut mesh = ArrayMesh::new_gd();
        self.show();
        if shape.indices.is_empty() {
            return;
        }
        add_surface(&mut mesh, shape);
        self.plain = is_plain(&mesh);
        self.node.set_mesh(&mesh);
        if let Some(material) = own {
            self.node.set_surface_override_material(0, &material);
        }
    }
}

/// What the engine has of a mesh, in the types of the game.
struct Raw {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    indices: Vec<i32>,
    coarse: Vec<Coarse>,
}

impl Raw {
    fn read(mesh: &Gd<Mesh>) -> Option<Self> {
        if mesh.get_surface_count() != 1 {
            return None;
        }
        // The engine only has them on the graphics card, and asking for them there makes
        // everything wait. The cars come with a copy (models.gd).
        let kept = mesh
            .has_meta(ARRAYS_META)
            .then(|| mesh.get_meta(ARRAYS_META));
        let kept = kept.and_then(|arrays| arrays.try_to::<VarArray>().ok());
        let arrays = kept.unwrap_or_else(|| mesh.surface_get_arrays(0));
        let vectors = |kind: ArrayType| {
            let found = arrays.get(kind.ord() as usize)?;
            let found = found.try_to::<PackedVector3Array>().ok()?;
            Some(found.as_slice().iter().map(|v| to_core(*v)).collect())
        };
        let indices = arrays.get(ArrayType::INDEX.ord() as usize)?;
        let indices = indices.try_to::<PackedInt32Array>().ok()?;
        Some(Self {
            points: vectors(ArrayType::VERTEX)?,
            normals: vectors(ArrayType::NORMAL)?,
            indices: indices.to_vec(),
            coarse: coarse(mesh),
        })
    }
}

fn coarse(mesh: &Gd<Mesh>) -> Vec<Coarse> {
    if !mesh.has_meta(COARSE_META) {
        return Vec::new();
    }
    let Ok(steps) = mesh.get_meta(COARSE_META).try_to::<VarDictionary>() else {
        return Vec::new();
    };
    let step = |(error, indices): (Variant, Variant)| {
        Some(Coarse {
            error_m: error.try_to::<f32>().ok()?,
            indices: indices.try_to::<PackedInt32Array>().ok()?.to_vec(),
        })
    };
    steps.iter_shared().filter_map(step).collect()
}

fn add_surface(mesh: &mut Gd<ArrayMesh>, shape: &Shape) {
    let vectors =
        |from: &[Vec3]| -> PackedVector3Array { from.iter().map(|v| to_godot(*v)).collect() };
    let colors: PackedColorArray = shape
        .scars
        .iter()
        .map(|scar| Color::from_rgb(1.0 - scar, 1.0, 1.0))
        .collect();
    let mut arrays = VarArray::new();
    arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let mut put = |kind: ArrayType, value: Variant| arrays.set(kind.ord() as usize, &value);
    put(ArrayType::VERTEX, vectors(&shape.points).to_variant());
    put(ArrayType::NORMAL, vectors(&shape.normals).to_variant());
    put(ArrayType::COLOR, colors.to_variant());
    let indices = PackedInt32Array::from(shape.indices.as_slice());
    put(ArrayType::INDEX, indices.to_variant());
    let mut coarse = VarDictionary::new();
    for step in &shape.coarse {
        coarse.set(
            step.error_m,
            &PackedInt32Array::from(step.indices.as_slice()),
        );
    }
    mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &arrays)
        .lods(&coarse)
        .done();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_comes_back_from_its_two_numbers() {
        for direction in [
            [0.0, 1.0, 0.0],
            [0.6, 0.0, -0.8],
            [-0.36, 0.48, -0.8],
            [0.48, -0.6, 0.64],
        ] {
            // The way the engine's shaders read it.
            let [u, v] = octahedral(direction).map(|c| f32::from(c) / 65_535.0 * 2.0 - 1.0);
            let z = 1.0 - u.abs() - v.abs();
            let under = (-z).max(0.0);
            let back = |c: f32| c + if c >= 0.0 { -under } else { under };
            let (x, y) = (back(u), back(v));
            let long = (x * x + y * y + z * z).sqrt();
            for (got, wanted) in [x, y, z].iter().zip(direction) {
                assert!((got / long - wanted).abs() < 1e-3, "{got} {wanted}");
            }
        }
    }
}
