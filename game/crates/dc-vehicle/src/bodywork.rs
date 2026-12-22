//! The body's meshes under damage: which triangles belong to something that can
//! come off, and every vertex where the dents put it.

use std::collections::HashMap;

use dc_core::frame::Vec3;

use crate::damage::{Damage, LOOSE_COUNT, Mark};

/// Vertices closer than this are the same point of the body, m.
const WELD_M: f32 = 1e-4;

/// The box each loose thing fits in, in the order of `Damage::lost`: left
/// mirror, right mirror, front plate, rear plate.
const LOOSE_BOXES: [(Vec3, Vec3); LOOSE_COUNT] = [
    (Vec3::new(-1.0, 0.88, -0.74), Vec3::new(-0.74, 1.08, -0.54)),
    (Vec3::new(0.74, 0.88, -0.74), Vec3::new(1.0, 1.08, -0.54)),
    (Vec3::new(-0.25, 0.26, -2.1), Vec3::new(0.25, 0.46, -1.99)),
    (Vec3::new(-0.25, 0.27, 1.8), Vec3::new(0.25, 0.47, 1.95)),
];

/// One mesh of the body as it left the factory, in the car's frame.
#[derive(Debug, Clone, Default)]
pub struct Panel {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    indices: Vec<i32>,
    /// By triangle: the loose thing it belongs to.
    loose: Vec<Option<usize>>,
    low: Vec3,
    high: Vec3,
}

/// A `Panel` with the damage on it.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<i32>,
    /// Paint gone at each vertex, 0..=1.
    pub scars: Vec<f32>,
}

impl Panel {
    /// `None` for a mesh whose indices point outside of it.
    pub fn new(points: Vec<Vec3>, normals: Vec<Vec3>, indices: Vec<i32>) -> Option<Self> {
        let count = points.len();
        let sound = |i: &i32| usize::try_from(*i).is_ok_and(|i| i < count);
        if normals.len() != count || !indices.len().is_multiple_of(3) || !indices.iter().all(sound)
        {
            return None;
        }
        let (low, high) = bounds(points.iter().copied());
        let loose = find_loose(&points, &indices);
        Some(Self {
            points,
            normals,
            indices,
            loose,
            low,
            high,
        })
    }

    /// Whether any of these changes reach this mesh.
    pub fn touched_by(&self, marks: &[Mark]) -> bool {
        marks.iter().any(|mark| {
            let c = mark.center;
            let out = |v: f32, low: f32, high: f32| (low - v).max(v - high).max(0.0);
            let away = Vec3::new(
                out(c.x, self.low.x, self.high.x),
                out(c.y, self.low.y, self.high.y),
                out(c.z, self.low.z, self.high.z),
            );
            away.length() < mark.reach
        })
    }

    pub fn has_loose(&self, which: usize) -> bool {
        self.loose.contains(&Some(which))
    }

    /// The mesh as the damage leaves it, without what came off.
    pub fn shaped(&self, damage: &Damage) -> Shape {
        let lost = damage.lost();
        self.bent(damage, |part| part.is_none_or(|which| !lost[which]))
    }

    /// Only what came off, as it was before the crash.
    pub fn piece(&self, which: usize) -> Shape {
        self.bent(&Damage::default(), |part| part == Some(which))
    }

    fn bent(&self, damage: &Damage, keep: impl Fn(Option<usize>) -> bool) -> Shape {
        let mut shape = Shape {
            points: self.points.clone(),
            normals: self.normals.clone(),
            indices: Vec::with_capacity(self.indices.len()),
            scars: vec![0.0; self.points.len()],
        };
        damage.bend(&mut shape.points, &mut shape.normals, &mut shape.scars);
        for (triangle, part) in triangles(&self.indices).iter().zip(&self.loose) {
            if keep(*part) {
                shape.indices.extend(triangle);
            }
        }
        shape
    }
}

/// Which loose thing each triangle is part of: everything joined together by
/// shared corners that fits whole inside one of the boxes.
fn find_loose(points: &[Vec3], indices: &[i32]) -> Vec<Option<usize>> {
    let mut welded: HashMap<[i32; 3], usize> = HashMap::new();
    let key = |p: &Vec3| [p.x, p.y, p.z].map(|c| (c / WELD_M).round() as i32);
    let corner: Vec<usize> = points
        .iter()
        .map(|p| {
            let next = welded.len();
            *welded.entry(key(p)).or_insert(next)
        })
        .collect();
    let mut parent: Vec<usize> = (0..welded.len()).collect();
    for triangle in triangles(indices) {
        let [a, b, c] = triangle.map(|i| root(&mut parent, corner[i as usize]));
        parent[b] = a;
        let c = root(&mut parent, c);
        parent[c] = a;
    }
    let mut boxes = vec![(FAR, -FAR); welded.len()];
    for (point, corner) in points.iter().zip(&corner) {
        let (low, high) = &mut boxes[root(&mut parent, *corner)];
        (*low, *high) = (least(*low, *point), -least(-*high, -*point));
    }
    let owner: Vec<Option<usize>> = boxes
        .iter()
        .map(|(low, high)| {
            LOOSE_BOXES
                .iter()
                .position(|(from, to)| least(*low, *from) == *from && least(*high, *to) == *high)
        })
        .collect();
    triangles(indices)
        .iter()
        .map(|t| owner[root(&mut parent, corner[t[0] as usize])])
        .collect()
}

fn triangles(indices: &[i32]) -> &[[i32; 3]] {
    indices.as_chunks().0
}

const FAR: Vec3 = Vec3::new(f32::MAX, f32::MAX, f32::MAX);

fn root(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

fn least(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}

fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold((FAR, -FAR), |(low, high), p| {
        (least(low, p), -least(-high, -p))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::damage::Hit;

    /// Two squares: one where the right mirror is, one on the bonnet.
    fn panel() -> Panel {
        let square = |x: f32, y: f32, z: f32| {
            [(0.0, 0.0), (0.08, 0.0), (0.08, 0.08), (0.0, 0.08)]
                .map(|(a, b)| Vec3::new(x + a, y + b, z))
        };
        let points = [square(0.8, 0.95, -0.6), square(0.1, 0.8, -1.8)].concat();
        let up = vec![Vec3::new(0.0, 1.0, 0.0); points.len()];
        let indices = vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7];
        match Panel::new(points, up, indices) {
            Some(panel) => panel,
            None => panic!("a sound mesh was refused"),
        }
    }

    #[test]
    fn a_mirror_comes_off_whole() {
        let panel = panel();
        assert!(panel.has_loose(1) && !panel.has_loose(0));
        assert_eq!(panel.piece(1).indices, [0, 1, 2, 0, 2, 3]);
        let mut damage = Damage::default();
        assert_eq!(panel.shaped(&damage).indices.len(), 12);
        damage.take(
            &Hit {
                point: Vec3::new(0.85, 0.95, -0.6),
                half: Vec3::ZERO,
                push: Vec3::new(-1.0, 0.0, 0.0),
                speed_mps: 4.0,
                scrape_mps: 0.0,
            },
            false,
        );
        assert_eq!(panel.shaped(&damage).indices, [4, 5, 6, 4, 6, 7]);
    }

    #[test]
    fn only_near_marks_touch_it() {
        let near = Mark {
            center: Vec3::new(0.1, 0.9, -2.0),
            reach: 0.4,
        };
        let far = Mark {
            center: Vec3::new(0.0, 0.9, 1.8),
            reach: 0.6,
        };
        assert!(panel().touched_by(&[far, near]));
        assert!(!panel().touched_by(&[far]));
    }

    #[test]
    fn a_broken_mesh_is_refused() {
        let up = vec![Vec3::new(0.0, 1.0, 0.0)];
        assert!(Panel::new(vec![Vec3::ZERO], up, vec![0, 0, 1]).is_none());
    }
}
