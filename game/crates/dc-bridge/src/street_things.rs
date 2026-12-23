//! What stands on the sidewalk, as cars feel it: posts that stop them and light
//! things that fly. `DcWorld` owns both and draws them; see `dc_world::PropKind`
//! for which is which.

use dc_world::block::BREAKS_MPS;
use dc_world::{Loose, Prop, PropKind};
use godot::classes::{
    BoxShape3D, CollisionShape3D, ConcavePolygonShape3D, Mesh, MultiMesh, RigidBody3D, StaticBody3D,
};
use godot::prelude::*;

use crate::traffic::CARS_LAYER;
use crate::world::stand;

/// Sides of a post. A car cannot tell more of them apart.
const SIDES: usize = 6;
/// How deep posts go into the ground, for sloping streets, m.
const FOOT_M: f32 = 0.3;
/// Things are looked for this far from a car's middle, m.
const REACH_M: f32 = 4.5;
/// Below this a car only leans on them, m/s.
const SLOWEST_MPS: f32 = 0.6;
/// The car meets the thing within this time: two and a half physics steps, s.
const AHEAD_S: f32 = 0.021;

/// A light thing still in its place, drawn as one instance of many.
pub struct Thing {
    pub kind: PropKind,
    pub size: Loose,
    /// In the world.
    pub at: Transform3D,
    pub many: Gd<MultiMesh>,
    pub index: i32,
    pub mesh: Gd<Mesh>,
    pub prop: Prop,
}

impl Thing {
    /// Takes it off the sidewalk.
    pub fn hide(&mut self) {
        let nowhere = Transform3D::new(
            Basis::from_scale(Vector3::splat(1e-4)),
            Vector3::new(0.0, -100.0, 0.0),
        );
        self.many.set_instance_transform(self.index, nowhere);
    }
}

/// A car that knocks things over, as the boxes of its collision shapes.
pub struct Striker {
    pub body: Gd<RigidBody3D>,
    boxes: Vec<(Vector3, Vector3)>,
}

impl Striker {
    pub fn new(body: Gd<RigidBody3D>) -> Self {
        let boxes = body
            .get_children()
            .iter_shared()
            .filter_map(|child| child.try_cast::<CollisionShape3D>().ok())
            .filter_map(|holder| {
                let shape = holder.get_shape()?;
                let half = match shape.clone().try_cast::<BoxShape3D>() {
                    Ok(shape) => shape.get_size() * 0.5,
                    Err(_) => {
                        let lines = shape.get_debug_mesh()?.get_aabb();
                        lines.size * 0.5
                    }
                };
                Some((holder.get_position(), half))
            })
            .collect();
        Self { body, boxes }
    }

    /// Which things it is about to run over.
    pub fn meets<'a>(&self, things: impl Iterator<Item = &'a Thing>) -> Vec<usize> {
        let velocity = self.body.get_linear_velocity();
        let speed = velocity.length();
        if speed < SLOWEST_MPS {
            return Vec::new();
        }
        let car = self.body.get_global_transform();
        let to_car = car.affine_inverse();
        let step = to_car.basis * velocity * AHEAD_S;
        things
            .enumerate()
            .filter(|(_, thing)| {
                (speed > BREAKS_MPS || thing.kind.breaks().is_none())
                    && (thing.at.origin - car.origin).length() < REACH_M
                    && touches(&self.boxes, step, to_car * thing.at.origin, thing.size)
            })
            .map(|(index, _)| index)
            .collect()
    }
}

/// Whether something standing at `foot` gets hit by boxes that move by `step`.
fn touches(boxes: &[(Vector3, Vector3)], step: Vector3, foot: Vector3, size: Loose) -> bool {
    boxes.iter().any(|(center, half)| {
        let (low, high) = (*center - *half, *center + *half);
        let (low, high) = (low.coord_min(low + step), high.coord_max(high + step));
        foot.x > low.x - size.radius_m
            && foot.x < high.x + size.radius_m
            && foot.z > low.z - size.radius_m
            && foot.z < high.z + size.radius_m
            && foot.y < high.y
            && foot.y + size.height_m > low.y
    })
}

/// The posts of a block, all in one body that only cars touch.
pub struct Posts {
    props: Vec<Prop>,
    shape: Gd<ConcavePolygonShape3D>,
}

impl Posts {
    /// `None` when nothing in the block has any.
    pub fn new(props: Vec<Prop>) -> Option<(Self, Gd<StaticBody3D>)> {
        let faces = faces(&props);
        if faces.is_empty() {
            return None;
        }
        let mut shape = ConcavePolygonShape3D::new_gd();
        shape.set_faces(&faces);
        let mut holder = CollisionShape3D::new_alloc();
        holder.set_shape(&shape);
        let mut body = StaticBody3D::new_alloc();
        body.set_collision_layer(CARS_LAYER);
        body.set_collision_mask(0);
        body.add_child(&holder);
        Some((Self { props, shape }, body))
    }

    /// One of them came off.
    pub fn remove(&mut self, prop: &Prop) {
        let before = self.props.len();
        self.props.retain(|p| p != prop);
        if self.props.len() < before {
            self.shape.set_faces(&faces(&self.props));
        }
    }
}

fn faces(props: &[Prop]) -> PackedVector3Array {
    let mut faces = PackedVector3Array::new();
    for prop in props {
        let place = stand(prop);
        for post in prop.kind.posts() {
            let corner = |side: usize, y: f32| {
                let turn = std::f32::consts::TAU * side as f32 / SIDES as f32;
                let (s, c) = turn.sin_cos();
                place * Vector3::new(post.x + post.radius_m * c, y, post.z + post.radius_m * s)
            };
            for side in 0..SIDES {
                let (a, b) = (corner(side, -FOOT_M), corner(side + 1, -FOOT_M));
                let (d, c) = (corner(side, post.height_m), corner(side + 1, post.height_m));
                for point in [a, b, c, a, c, d] {
                    faces.push(point);
                }
            }
        }
    }
    faces
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAR: [(Vector3, Vector3); 1] =
        [(Vector3::new(0.0, 0.5, 0.0), Vector3::new(0.8, 0.3, 2.0))];
    const BIN: Loose = Loose {
        radius_m: 0.2,
        height_m: 1.1,
        mass_kg: 9.0,
    };

    #[test]
    fn only_what_is_in_the_way_gets_hit() {
        let ahead = Vector3::new(0.0, 0.0, -0.4);
        let hit = |x: f32, y: f32, z: f32| touches(&CAR, ahead, Vector3::new(x, y, z), BIN);
        assert!(hit(0.0, 0.0, -2.5));
        // Just behind, beside, on a wall above and in a ditch below.
        assert!(!hit(0.0, 0.0, 2.5));
        assert!(!hit(1.2, 0.0, 0.0));
        assert!(!hit(0.0, 1.0, -2.1));
        assert!(!hit(0.0, -1.2, -2.1));
    }
}
