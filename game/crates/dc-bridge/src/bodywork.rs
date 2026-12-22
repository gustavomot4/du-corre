//! `DcBodywork`: draws the damage of a `DcCar` on the meshes of its body.
//!
//! It keeps every mesh as it left the factory and, after a crash, writes the
//! ones that were reached again. The dents themselves come from
//! `dc_vehicle::Damage`; the materials read the vertex colour, white where the
//! paint is whole, to show bare metal.
//!
//! Moving 40,000 vertices takes longer than a frame has to spare, so a thread
//! does it and `draw` hands the finished meshes over a few at a time.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use dc_vehicle::{Damage, Panel, Shape};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, Material, MeshInstance3D};
use godot::prelude::*;

use crate::car::{DcCar, to_core, to_godot};

/// Vertices handed over per frame, about 1.5 ms. The largest mesh alone may
/// pass it.
const VERTICES_PER_FRAME: usize = 9_000;

struct Held {
    node: Gd<MeshInstance3D>,
    panel: Arc<Panel>,
    /// Still shows an older damage than `shown`.
    late: bool,
}

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcBodywork {
    held: Vec<Held>,
    shown: Damage,
    /// Meshes on their way from the thread, by position in `held`.
    coming: Option<Receiver<(usize, Shape)>>,
}

#[godot_api]
impl DcBodywork {
    /// Takes charge of a mesh that stands in the car's own frame. False, leaving
    /// it alone, if it is not made of plain triangles.
    ///
    /// The mesh is written again at once, whole, the way a dented one is. A new
    /// kind of mesh tears the picture the first time it is drawn, and that must
    /// not be in the middle of a crash.
    #[func]
    fn adopt(&mut self, node: Gd<MeshInstance3D>) -> bool {
        let Some(panel) = read(&node) else {
            return false;
        };
        let late = !self.shown.is_none();
        let whole = panel.shaped(&Damage::default());
        let mut held = Held {
            node,
            panel: Arc::new(panel),
            late,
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
        let mut handed = 0;
        while handed < VERTICES_PER_FRAME {
            match coming.try_recv() {
                Ok((index, shape)) => {
                    handed += shape.points.len();
                    self.held[index].write(&shape);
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
        std::thread::spawn(move || {
            for (index, panel) in work {
                if send.send((index, panel.shaped(&damage))).is_err() {
                    return;
                }
            }
        });
    }
}

impl Held {
    fn write(&mut self, shape: &Shape) {
        self.late = false;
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
        self.node.set_mesh(&mesh);
        if let Some(material) = own {
            self.node.set_surface_override_material(0, &material);
        }
    }
}

fn read(node: &Gd<MeshInstance3D>) -> Option<Panel> {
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
    )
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
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &arrays);
}
