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
/// The pieces of the generated car that are the shell itself; the others lie on it.
const SHELL: [&str; 2] = ["pintura", "caixaRoda"];

struct Held {
    node: Gd<MeshInstance3D>,
    panel: Arc<Panel>,
    /// Still shows an older damage than `shown`.
    late: bool,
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

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcBodywork {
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
        let car = car.to_string();
        let model = models().iter().find(|model| model.id == car);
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
        let Some(panel) = self.body.and_then(|body| read(&node, &body)) else {
            return false;
        };
        // Bumpers and wings of the workshop come and go. The thread counts on the
        // order, so nothing moves while it works.
        if self.coming.is_none() {
            self.held.retain(|held| held.node.is_instance_valid());
        }
        let late = !self.shown.is_none();
        let name = node.get_name().to_string();
        let panel = panel.simplified(self.simple_m);
        let panel = if SHELL.contains(&name.as_str()) {
            panel
        } else {
            panel.laid_over()
        };
        let whole = panel.shaped(&Damage::default());
        let mut held = Held {
            node,
            panel: Arc::new(panel),
            late,
            drawn: 0,
            around: Aabb::default(),
            plain: false,
        };
        held.write(&whole);
        held.late = late;
        self.held.push(held);
        if late {
            self.start();
        }
        true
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
            return false;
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
                    return false;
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
    /// Puts the dents on the mesh. True if it had to be made again.
    fn update(&mut self, fresh: &Fresh) -> bool {
        let same = self.plain && fresh.shape.indices.len() == self.drawn;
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
        self.drawn = shape.indices.len();
        self.around = around(shape);
        self.plain = false;
        if !self.node.is_instance_valid() {
            return;
        }
        // The material lives on the instance (car_finish.gd) and stays there.
        let own = self.node.get_active_material(0);
        let mut mesh = ArrayMesh::new_gd();
        self.node.set_visible(!shape.indices.is_empty());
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

fn read(node: &Gd<MeshInstance3D>, body: &BodySpec) -> Option<Panel> {
    let mesh = node.get_mesh()?;
    if mesh.get_surface_count() != 1 {
        return None;
    }
    let arrays = mesh.surface_get_arrays(0);
    let vectors = |kind: ArrayType| {
        let found = arrays.get(kind.ord() as usize)?;
        let found = found.try_to::<PackedVector3Array>().ok()?;
        Some(found.as_slice().iter().map(|v| to_core(*v)).collect())
    };
    let indices = arrays.get(ArrayType::INDEX.ord() as usize)?;
    let indices = indices.try_to::<PackedInt32Array>().ok()?;
    Panel::new(
        vectors(ArrayType::VERTEX)?,
        vectors(ArrayType::NORMAL)?,
        indices.to_vec(),
        body,
    )
    .map(|panel| panel.with_coarse(coarse(&mesh)))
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
    let vectors = |from: &[dc_core::frame::Vec3]| -> PackedVector3Array {
        from.iter().map(|v| to_godot(*v)).collect()
    };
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
