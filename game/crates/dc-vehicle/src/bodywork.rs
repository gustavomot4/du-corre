//! The body's meshes under damage: which triangles belong to something that can
//! come off, and every vertex where the dents put it.

use std::collections::HashMap;

use dc_core::frame::Vec3;

use crate::body::BodySpec;
use crate::damage::{Damage, Mark};

/// Vertices closer than this are the same point of the body, m.
const WELD_M: f32 = 1e-4;
/// Glass, grille and lamps lie on the painted shell with corners of their own, so
/// the folds of the shell would come through them. They go in this much less, as a
/// share of the dent, and at most this much, m.
const OVER_SHARE: f32 = 0.3;
const OVER_MOST_M: f32 = 0.045;

/// One mesh of the body as it left the factory, in the car's frame.
#[derive(Debug, Clone, Default)]
pub struct Panel {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    indices: Vec<i32>,
    /// By corner: the loose thing it belongs to.
    loose: Vec<Option<usize>>,
    coarse: Vec<Coarse>,
    /// Lies on the painted shell.
    over: bool,
    low: Vec3,
    high: Vec3,
}

/// The same mesh with fewer triangles between the same points, for when it is
/// far away.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coarse {
    /// How far its surface is from the whole one, m.
    pub error_m: f32,
    pub indices: Vec<i32>,
}

/// A `Panel` with the damage on it.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<i32>,
    pub coarse: Vec<Coarse>,
    /// Paint gone at each vertex, 0..=1.
    pub scars: Vec<f32>,
}

impl Panel {
    /// `None` for a mesh whose indices point outside of it.
    pub fn new(
        points: Vec<Vec3>,
        normals: Vec<Vec3>,
        indices: Vec<i32>,
        body: &BodySpec,
    ) -> Option<Self> {
        if normals.len() != points.len() || !are_triangles(&indices, points.len()) {
            return None;
        }
        let (low, high) = bounds(points.iter().copied());
        let loose = find_loose(&points, &indices, body);
        Some(Self {
            points,
            normals,
            indices,
            loose,
            coarse: Vec::new(),
            over: false,
            low,
            high,
        })
    }

    /// Adds the versions to show from far away, leaving out the unsound ones.
    #[must_use]
    pub fn with_coarse(mut self, coarse: Vec<Coarse>) -> Self {
        let count = self.points.len();
        self.coarse = coarse;
        self.coarse.retain(|c| are_triangles(&c.indices, count));
        self
    }

    /// The same mesh made out of its simplest version within this error, with only the
    /// vertices that one uses. Every dent moves all of them, and in a chase ten cars
    /// get dents at once.
    #[must_use]
    pub fn simplified(mut self, error_m: f32) -> Self {
        let within = |c: &Coarse| c.error_m <= error_m && !c.indices.is_empty();
        let fits = self.coarse.iter().filter(|c| within(c));
        let Some(best) = fits.min_by_key(|c| c.indices.len()).cloned() else {
            return self;
        };
        self.coarse.retain(|c| c.error_m > best.error_m);
        // The versions of a mesh share its vertices, but one may use some that a finer
        // one gave up.
        let mut place: Vec<Option<i32>> = vec![None; self.points.len()];
        let mut from: Vec<usize> = Vec::new();
        self.indices = best.indices;
        let coarser = self.coarse.iter_mut().map(|c| &mut c.indices);
        for index in std::iter::once(&mut self.indices).chain(coarser).flatten() {
            let old = *index as usize;
            *index = *place[old].get_or_insert_with(|| {
                from.push(old);
                from.len() as i32 - 1
            });
        }
        self.points = from.iter().map(|i| self.points[*i]).collect();
        self.normals = from.iter().map(|i| self.normals[*i]).collect();
        self.loose = from.iter().map(|i| self.loose[*i]).collect();
        (self.low, self.high) = bounds(self.points.iter().copied());
        self
    }

    /// For what is mounted on the painted shell, which must not come through it.
    #[must_use]
    pub fn laid_over(mut self) -> Self {
        self.over = true;
        self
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
            indices: Vec::new(),
            coarse: Vec::new(),
            scars: vec![0.0; self.points.len()],
        };
        damage.bend(&mut shape.points, &mut shape.normals, &mut shape.scars);
        if self.over {
            for (point, factory) in shape.points.iter_mut().zip(&self.points) {
                let shift = *point - *factory;
                let deep = shift.length().max(f32::MIN_POSITIVE);
                *point = *point - shift * OVER_SHARE.min(OVER_MOST_M / deep);
            }
        }
        let kept = |indices: &[i32]| -> Vec<i32> {
            let all = triangles(indices).iter();
            all.filter(|t| keep(self.loose[t[0] as usize]))
                .flatten()
                .copied()
                .collect()
        };
        shape.indices = kept(&self.indices);
        let coarse = self.coarse.iter().map(|c| Coarse {
            error_m: c.error_m,
            indices: kept(&c.indices),
        });
        // What came off can leave as few triangles in the whole one.
        let whole = shape.indices.len();
        shape.coarse = coarse
            .filter(|c| !c.indices.is_empty() && c.indices.len() < whole)
            .collect();
        shape
    }
}

fn are_triangles(indices: &[i32], corners: usize) -> bool {
    let sound = |i: &i32| usize::try_from(*i).is_ok_and(|i| i < corners);
    indices.len().is_multiple_of(3) && indices.iter().all(sound)
}

/// Which loose thing each corner is part of: everything joined together by
/// shared corners that fits whole inside one of the boxes of `BodySpec`.
fn find_loose(points: &[Vec3], indices: &[i32], body: &BodySpec) -> Vec<Option<usize>> {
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
    let spaces = body.loose();
    let owner: Vec<Option<usize>> = boxes
        .iter()
        .map(|(low, high)| {
            spaces
                .iter()
                .position(|(from, to)| least(*low, *from) == *from && least(*high, *to) == *high)
        })
        .collect();
    let part = |corner: &usize| owner[root(&mut parent, *corner)];
    corner.iter().map(part).collect()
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
    use crate::spec::VehicleSpec;

    const HATCH: &str = include_str!("../../../data/cars/hatch.toml");

    fn hatch() -> VehicleSpec {
        VehicleSpec::from_toml(HATCH).unwrap_or_else(|e| panic!("hatch spec parses: {e}"))
    }

    /// Two squares: one where the right mirror is, one on the bonnet.
    fn panel() -> Panel {
        let square = |x: f32, y: f32, z: f32| {
            [(0.0, 0.0), (0.08, 0.0), (0.08, 0.08), (0.0, 0.08)]
                .map(|(a, b)| Vec3::new(x + a, y + b, z))
        };
        let points = [square(0.8, 0.95, -0.6), square(0.1, 0.8, -1.8)].concat();
        let up = vec![Vec3::new(0.0, 1.0, 0.0); points.len()];
        let indices = vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7];
        match Panel::new(points, up, indices, &hatch().body) {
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
            &hatch(),
            false,
        );
        assert_eq!(panel.shaped(&damage).indices, [4, 5, 6, 4, 6, 7]);
    }

    #[test]
    fn glass_stays_over_the_dented_shell() {
        let (shell, glass) = (panel(), panel().laid_over());
        let mut damage = Damage::default();
        damage.take(
            &Hit {
                point: Vec3::new(0.14, 0.84, -1.8),
                half: Vec3::ZERO,
                push: Vec3::new(0.0, 0.0, 1.0),
                speed_mps: 9.0,
                scrape_mps: 0.0,
            },
            &hatch(),
            false,
        );
        let (shell, glass) = (shell.shaped(&damage), glass.shaped(&damage));
        for (below, above) in shell.points.iter().zip(&glass.points).skip(4) {
            let gap = below.z - above.z;
            assert!(gap > 0.01 && gap <= OVER_MOST_M + 1e-4, "{gap}");
        }
    }

    #[test]
    fn a_simpler_car_drops_the_vertices_it_does_not_use() {
        let coarse = |error_m, indices: &[i32]| Coarse {
            error_m,
            indices: indices.to_vec(),
        };
        let whole = panel().with_coarse(vec![
            coarse(0.001, &[0, 1, 2, 0, 2, 3, 4, 6, 7]),
            coarse(0.003, &[0, 2, 3, 4, 6, 7]),
            coarse(0.02, &[4, 6, 7]),
        ]);
        let simple = whole.clone().simplified(0.004);
        assert_eq!(simple.points.len(), 6);
        assert_eq!(simple.indices.len(), 6);
        for (new, old) in simple.indices.iter().zip([0, 2, 3, 4, 6, 7]) {
            assert_eq!(simple.points[*new as usize], whole.points[old]);
            assert_eq!(simple.loose[*new as usize], whole.loose[old]);
        }
        let far = &simple.coarse;
        assert_eq!(far.len(), 1, "only the ones simpler than itself");
        assert_eq!(simple.points[far[0].indices[1] as usize], whole.points[6]);
        assert!(simple.has_loose(1), "the mirror can still come off");
        let same = whole.clone().simplified(0.0);
        assert_eq!(same.points.len(), whole.points.len());
    }

    #[test]
    fn what_came_off_is_gone_from_far_away_too() {
        let coarse = |error_m, indices: &[i32]| Coarse {
            error_m,
            indices: indices.to_vec(),
        };
        let panel = panel().with_coarse(vec![
            coarse(0.01, &[0, 1, 2, 4, 5, 6]),
            coarse(0.1, &[0, 1, 2]),
            coarse(0.2, &[0, 1, 99]),
        ]);
        let mut damage = Damage::default();
        assert_eq!(panel.shaped(&damage).coarse.len(), 2, "one is unsound");
        damage.take(
            &Hit {
                point: Vec3::new(0.85, 0.95, -0.6),
                half: Vec3::ZERO,
                push: Vec3::new(-1.0, 0.0, 0.0),
                speed_mps: 4.0,
                scrape_mps: 0.0,
            },
            &hatch(),
            false,
        );
        assert_eq!(panel.shaped(&damage).coarse, [coarse(0.01, &[4, 5, 6])]);
        assert_eq!(panel.piece(1).coarse.len(), 2);
        let same = panel.with_coarse(vec![coarse(0.01, &[4, 5, 6, 4, 6, 7])]);
        assert!(
            same.shaped(&damage).coarse.is_empty(),
            "no fewer than it has"
        );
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
        assert!(Panel::new(vec![Vec3::ZERO], up, vec![0, 0, 1], &hatch().body).is_none());
    }
}
