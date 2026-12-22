//! `DcTyreMarks`: the dark lines a sliding tyre leaves on the road.
//!
//! One mesh with a fixed number of quads, reused in a ring: the newest mark
//! replaces the oldest, so memory and draw cost never grow. Only the quads
//! that changed go to the GPU. The trail follows the emitter idea of VDrift's
//! `src/skidmarks.cpp` (GPL-3.0-or-later): a quad stretches from the last edge
//! to the tyre and is frozen once it is long enough.

use godot::classes::mesh::{ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, IMeshInstance3D, MeshInstance3D, RenderingServer};
use godot::prelude::*;

use crate::car::{DcCar, TyreTrace};

const WHEELS: usize = 4;
/// Length of a frozen quad, m. Short enough to look round in a tight slide.
const STEP_M: f32 = 0.22;
/// A tyre that moved this far in one step was teleported (reset, respawn).
const JUMP_M: f32 = 2.5;
const HALF_WIDTH_M: f32 = 0.085;
/// Height over the road, m, against z-fighting.
const LIFT_M: f32 = 0.012;
/// Rubbing speeds where a mark starts to show and where it is full, m/s.
const FAINT_MPS: f32 = 0.8;
const FULL_MPS: f32 = 5.0;

/// One end of a quad: left and right corners and how dark it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edge {
    left: Vector3,
    right: Vector3,
    strength: f32,
    /// Distance along the trail, m: keeps the tread texture continuous.
    along: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Quad {
    slot: usize,
    from: Edge,
    to: Edge,
    loose: f32,
}

#[derive(Debug, Clone, Copy)]
struct Trail {
    slot: usize,
    start: Edge,
}

/// Decides which quads change each step. Knows nothing about meshes.
struct Trails {
    capacity: usize,
    next: usize,
    trails: [Option<Trail>; WHEELS],
}

impl Trails {
    fn new(capacity: usize) -> Self {
        Self {
            capacity,
            next: 0,
            trails: [None; WHEELS],
        }
    }

    fn clear(&mut self) {
        self.trails = [None; WHEELS];
    }

    fn claim(&mut self) -> usize {
        let slot = self.next;
        self.next = (self.next + 1) % self.capacity;
        slot
    }

    /// Moves one wheel's trail to where the tyre is now.
    fn advance(&mut self, wheel: usize, tyre: &TyreTrace, up: Vector3) -> Option<Quad> {
        let strength = darkness(tyre);
        let point = tyre.point + up * LIFT_M;
        let Some(trail) = self.trails[wheel] else {
            if strength > 0.0 {
                let slot = self.claim();
                // Zero strength at the start: the mark fades in.
                let start = Edge {
                    left: point,
                    right: point,
                    strength: 0.0,
                    along: 0.0,
                };
                self.trails[wheel] = Some(Trail { slot, start });
            }
            return None;
        };
        let from_center = (trail.start.left + trail.start.right) * 0.5;
        let path = point - from_center;
        let length = path.length();
        if !tyre.touching || length > JUMP_M {
            self.trails[wheel] = None;
            return None;
        }
        if length < 0.02 {
            return None;
        }
        let side = path.cross(up).normalized_or_zero() * HALF_WIDTH_M;
        let to = Edge {
            left: point - side,
            right: point + side,
            strength,
            along: trail.start.along + length,
        };
        let mut from = trail.start;
        if from.left == from.right {
            // First quad of a trail: its start had no direction yet.
            from.left = from_center - side;
            from.right = from_center + side;
        }
        if length >= STEP_M {
            self.trails[wheel] = (strength > 0.0).then(|| Trail {
                slot: self.claim(),
                start: to,
            });
        }
        Some(Quad {
            slot: trail.slot,
            from,
            to,
            loose: tyre.loose,
        })
    }
}

/// How dark the mark is, 0..=1. Rubber needs a dry surface; loose ground is
/// scratched instead, and water washes most of it away.
fn darkness(tyre: &TyreTrace) -> f32 {
    if !tyre.touching {
        return 0.0;
    }
    let rubbing = ((tyre.slide_mps - FAINT_MPS) / (FULL_MPS - FAINT_MPS)).clamp(0.0, 1.0);
    let pressed = tyre.load.clamp(0.0, 1.4);
    (rubbing.sqrt() * pressed * (1.0 - 0.75 * tyre.wet)).min(1.0)
}

#[derive(GodotClass)]
#[class(init, base = MeshInstance3D)]
pub struct DcTyreMarks {
    /// The `DcCar` whose tyres draw.
    #[export]
    car_path: NodePath,
    /// Quads kept before the oldest is reused. Each is about 20 cm of one tyre.
    #[export]
    #[init(val = 4000)]
    capacity: i32,
    car: Option<Gd<DcCar>>,
    trails: Option<Trails>,
    #[init(val = Rid::Invalid)]
    surface: Rid,
    written: i64,
    base: Base<MeshInstance3D>,
}

#[godot_api]
impl IMeshInstance3D for DcTyreMarks {
    fn ready(&mut self) {
        self.car = self.base().try_get_node_as::<DcCar>(&self.car_path);
        if self.car.is_none() {
            godot_error!("DcTyreMarks: car_path does not point at a DcCar");
            self.base_mut().set_physics_process(false);
            return;
        }
        let capacity = self.capacity.clamp(16, 20_000) as usize;
        let mesh = empty_quads(capacity);
        self.surface = mesh.get_rid();
        self.trails = Some(Trails::new(capacity));
        let mut base = self.base_mut();
        base.set_mesh(&mesh);
        // Vertices are already in the world.
        base.set_as_top_level(true);
        base.set_global_transform(Transform3D::IDENTITY);
    }

    fn physics_process(&mut self, _delta: f64) {
        let Some(car) = self.car.as_ref().filter(|car| car.is_instance_valid()) else {
            return;
        };
        let up = car.get_global_transform().basis.col_b();
        let tyres = *car.bind().tyres();
        let Some(trails) = self.trails.as_mut() else {
            return;
        };
        let mut server = RenderingServer::singleton();
        for (wheel, tyre) in tyres.iter().enumerate() {
            if let Some(quad) = trails.advance(wheel, tyre, up) {
                upload(&mut server, self.surface, &quad);
                self.written += 1;
            }
        }
    }
}

#[godot_api]
impl DcTyreMarks {
    /// Removes every mark.
    #[func]
    fn clear(&mut self) {
        let Some(trails) = self.trails.as_mut() else {
            return;
        };
        trails.clear();
        let mesh = empty_quads(trails.capacity);
        self.surface = mesh.get_rid();
        self.base_mut().set_mesh(&mesh);
    }

    /// Quad updates sent so far, for tests.
    #[func]
    fn updates(&self) -> i64 {
        self.written
    }
}

const POSITION_BYTES: usize = 12;
/// Colour (4 × u8) and UV (2 × f32).
const ATTRIBUTE_BYTES: usize = 12;

fn empty_quads(capacity: usize) -> Gd<ArrayMesh> {
    let vertices = capacity * 4;
    let mut positions = PackedVector3Array::new();
    positions.resize(vertices);
    let mut colors = PackedColorArray::new();
    colors.resize(vertices);
    let mut uvs = PackedVector2Array::new();
    uvs.resize(vertices);
    let indices: Vec<i32> = (0..capacity as i32)
        .flat_map(|q| [0, 1, 2, 2, 1, 3].map(|corner| q * 4 + corner))
        .collect();
    let mut arrays = VarArray::new();
    arrays.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    arrays.set(ArrayType::VERTEX.ord() as usize, &positions.to_variant());
    arrays.set(ArrayType::COLOR.ord() as usize, &colors.to_variant());
    arrays.set(ArrayType::TEX_UV.ord() as usize, &uvs.to_variant());
    let indices = PackedInt32Array::from(indices);
    arrays.set(ArrayType::INDEX.ord() as usize, &indices.to_variant());
    let mut mesh = ArrayMesh::new_gd();
    mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &arrays)
        .flags(ArrayFormat::FLAG_USE_DYNAMIC_UPDATE)
        .done();
    // The quads move without the engine recomputing bounds.
    let half = Vector3::new(1.0e4, 1.0e3, 1.0e4);
    mesh.set_custom_aabb(Aabb::new(-half, half * 2.0));
    mesh
}

fn upload(server: &mut Gd<RenderingServer>, mesh: Rid, quad: &Quad) {
    let mut positions = Vec::with_capacity(4 * POSITION_BYTES);
    let mut attributes = Vec::with_capacity(4 * ATTRIBUTE_BYTES);
    for edge in [&quad.from, &quad.to] {
        for (corner, across) in [(edge.left, -1.0f32), (edge.right, 1.0)] {
            for v in [corner.x, corner.y, corner.z] {
                positions.extend_from_slice(&v.to_le_bytes());
            }
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            attributes.extend_from_slice(&[byte(quad.loose), 0, 0, byte(edge.strength)]);
            attributes.extend_from_slice(&across.to_le_bytes());
            attributes.extend_from_slice(&edge.along.to_le_bytes());
        }
    }
    let first = (quad.slot * 4) as i32;
    let positions = PackedByteArray::from(positions);
    let attributes = PackedByteArray::from(attributes);
    server.mesh_surface_update_vertex_region(mesh, 0, first * POSITION_BYTES as i32, &positions);
    server.mesh_surface_update_attribute_region(
        mesh,
        0,
        first * ATTRIBUTE_BYTES as i32,
        &attributes,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sliding_at(x: f32) -> TyreTrace {
        TyreTrace {
            touching: true,
            point: Vector3::new(x, 0.0, 0.0),
            slide_mps: 8.0,
            load: 1.0,
            wet: 0.0,
            loose: 0.0,
            rough: 0.0,
        }
    }

    fn slide(trails: &mut Trails, from: f32, to: f32) -> Vec<Quad> {
        let steps = ((to - from) / 0.1).round() as i32;
        (0..=steps)
            .filter_map(|i| trails.advance(0, &sliding_at(from + i as f32 * 0.1), Vector3::UP))
            .collect()
    }

    #[test]
    fn frozen_quads_share_their_edges() {
        let mut trails = Trails::new(100);
        let quads = slide(&mut trails, 0.0, 3.0);
        let mut last: Option<Quad> = None;
        for quad in quads {
            if let Some(last) = last.filter(|l| l.slot != quad.slot) {
                assert_eq!(quad.from, last.to);
            }
            last = Some(quad);
        }
        let end = last.map(|q| q.to.along).unwrap_or_default();
        assert!((end - 3.0).abs() < 0.01, "{end}");
    }

    #[test]
    fn marks_start_faint_and_stop_when_the_tyre_grips() {
        let mut trails = Trails::new(100);
        let quads = slide(&mut trails, 0.0, 1.0);
        assert_eq!(quads.first().map(|q| q.from.strength), Some(0.0));
        let mut gripping = sliding_at(1.3);
        gripping.slide_mps = 0.0;
        let end = trails.advance(0, &gripping, Vector3::UP);
        assert_eq!(end.map(|q| q.to.strength), Some(0.0));
        assert!(trails.trails[0].is_none());
        gripping.point.x = 1.6;
        assert_eq!(trails.advance(0, &gripping, Vector3::UP), None);
    }

    #[test]
    fn a_reset_does_not_draw_a_line_across_the_map() {
        let mut trails = Trails::new(100);
        slide(&mut trails, 0.0, 1.0);
        assert_eq!(trails.advance(0, &sliding_at(400.0), Vector3::UP), None);
    }

    #[test]
    fn the_ring_reuses_the_oldest_quads() {
        let mut trails = Trails::new(16);
        let quads = slide(&mut trails, 0.0, 30.0);
        assert!(quads.iter().all(|q| q.slot < 16));
    }

    #[test]
    fn water_washes_rubber_away() {
        let dry = sliding_at(0.0);
        let wet = TyreTrace { wet: 1.0, ..dry };
        assert!(darkness(&wet) < darkness(&dry) * 0.3);
        let airborne = TyreTrace {
            touching: false,
            ..dry
        };
        assert_eq!(darkness(&airborne), 0.0);
    }
}
