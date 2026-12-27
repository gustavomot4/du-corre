//! What the monuments and pavilions of the Parque Ibirapuera are drawn with: a
//! stage of their own to stand on and the finishes of `park_looks.gdshaderinc`.

use dc_world::Surface;

use super::Landmark;
use crate::buildings::Kind;
use crate::dressing::{self, Trim};
use crate::geo::{P2, Rect, add, dot as dot2, mul, sub};
use crate::ground::KERB_M;
use crate::mesh::{BlockBuilder, Vertex, WHITE, quad};
use crate::poly::{self, Shapes};
use crate::sculpt::{Axes, Cast, P3, cross, dot, less, plus, times, unit};
use crate::terrain::Terrain;

/// `detail` of `Trim::Park`: the shader has the same list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Finish {
    /// Granite worked with a point, on what is carved.
    Figure = 0,
    /// The same in large blocks, and just split from the rock.
    Hewn = 1,
    Rough = 2,
    /// Dark and polished.
    Plate = 3,
    /// In courses that follow a hull.
    Hull = 4,
    Dark = 5,
    /// Granite laid on the ground.
    Slabs = 6,
    /// Of the Obelisco: slabs on the shaft, smooth on the figures and larger, warmer
    /// ones on the wall.
    Travertine = 7,
    Relief = 8,
    Wall = 9,
    Bronze = 10,
    /// Paint on iron, and lime or paint on concrete.
    Green = 11,
    White = 12,
    /// What is behind a grille.
    Grille = 13,
    Steel = 14,
}

/// Where one of them stands: x along it, y up from the ground and z to its side.
pub struct Stage<'a> {
    at: P2,
    x: P2,
    z: P2,
    ground: f64,
    landmark: Landmark,
    /// Added to every x and y drawn from now on.
    moved: P2,
    /// Close to the camera; otherwise only what shapes the skyline.
    pub near: bool,
    block: &'a mut BlockBuilder,
}

impl<'a> Stage<'a> {
    pub fn new(
        landmark: Landmark,
        (at, way): (P2, P2),
        ground: f64,
        near: bool,
        block: &'a mut BlockBuilder,
    ) -> Self {
        Self {
            at,
            x: way,
            z: [-way[1], way[0]],
            ground,
            landmark,
            moved: [0.0; 2],
            near,
            block,
        }
    }

    pub fn shift(&mut self, by: P2) {
        self.moved = [self.moved[0] + by[0], self.moved[1] + by[1]];
    }

    fn vertex(&self, p: P3, n: P3, uv: P2, finish: Finish) -> Vertex {
        let (x, y) = (p[0] + self.moved[0], p[1] + self.moved[1]);
        let at = add(self.at, add(mul(self.x, x), mul(self.z, p[2])));
        let way = add(mul(self.x, n[0]), mul(self.z, n[2]));
        Vertex {
            at: [at[0], self.ground + y, at[1]],
            normal: [way[0], n[1], way[1]],
            uv: [uv[0] + self.moved[0], uv[1] + self.moved[1]],
            color: dressing::paint(
                self.landmark as u8,
                Trim::Park,
                finish as u8,
                Kind::Landmark,
            ),
        }
    }

    /// Four corners in order. `toward` tells which side is out. UV in metres:
    /// along it, and its height above the ground.
    pub fn quad(&mut self, corners: [P3; 4], toward: P3, finish: Finish) {
        let n = unit(cross(
            less(corners[2], corners[0]),
            less(corners[3], corners[1]),
        ));
        let n = if dot(n, toward) < 0.0 {
            times(n, -1.0)
        } else {
            n
        };
        self.bent(corners, [n; 4], finish);
    }

    /// The same with a normal at each corner.
    pub fn bent(&mut self, corners: [P3; 4], normals: [P3; 4], finish: Finish) {
        let n = normals[0];
        let flat = n[1].abs() > 0.9;
        let along = if flat {
            [1.0, 0.0, 0.0]
        } else {
            unit([n[2].abs(), 0.0, n[0].abs()])
        };
        let v: [Vertex; 4] = std::array::from_fn(|k| {
            let p = corners[k];
            let uv = [
                if flat {
                    p[0]
                } else {
                    p[0] * along[0] + p[2] * along[2]
                },
                if flat { p[2] - self.moved[1] } else { p[1] },
            ];
            self.vertex(p, normals[k], uv, finish)
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }

    /// Lays a floor over a piece of the plan, a hand above the ground under it.
    pub fn floor(&mut self, shape: &Shapes, terrain: &Terrain, finish: Finish) {
        const CELL: f64 = 4.0;
        const ABOVE: f64 = KERB_M + 0.03;
        let bounds = shape
            .iter()
            .map(poly::bounds)
            .reduce(|a, b| Rect::around(&[a.min, a.max, b.min, b.max]));
        let Some(bounds) = bounds else { return };
        let steps = |axis: usize| {
            let at = |v: f64| (v / CELL).floor() as i64;
            at(bounds.min[axis])..=at(bounds.max[axis])
        };
        for (i, j) in steps(1).flat_map(|j| steps(0).map(move |i| (i, j))) {
            let min = [i as f64 * CELL, j as f64 * CELL];
            let cell = Rect {
                min,
                max: [min[0] + CELL, min[1] + CELL],
            };
            let pieces = poly::intersect(shape, &poly::rect(&cell));
            let mut found = Vec::new();
            for piece in &pieces {
                poly::triangulate(piece, |t| found.push(t.map(poly::p2)));
            }
            for t in found {
                let v = t.map(|p| {
                    let q = sub(p, self.at);
                    let y = terrain.height(p) + ABOVE - self.ground - self.moved[1];
                    let own = [dot2(q, self.x) - self.moved[0], y, dot2(q, self.z)];
                    self.vertex(
                        own,
                        [0.0, 1.0, 0.0],
                        [own[0], own[2] - self.moved[1]],
                        finish,
                    )
                });
                self.block.draw(Surface::Trim, v);
            }
        }
    }

    pub fn cast(&mut self, cast: &Cast, finish: Finish) {
        for t in &cast.triangles {
            let v = t.map(|i| {
                let p = cast.points[i];
                self.vertex(p, cast.normals[i], [p[0], p[1]], finish)
            });
            self.block.draw(Surface::Trim, v);
        }
    }

    /// A box between two corners, without its floor.
    pub fn cube(&mut self, low: P3, high: P3, finish: Finish) {
        let ring = |y: f64| {
            [
                [low[0], y, low[2]],
                [high[0], y, low[2]],
                [high[0], y, high[2]],
                [low[0], y, high[2]],
            ]
        };
        self.tower(ring(low[1]), ring(high[1]), finish);
    }

    /// Four walls from one ring to the other, and what lies on top.
    pub fn tower(&mut self, low: [P3; 4], high: [P3; 4], finish: Finish) {
        let sum = low.iter().chain(&high).fold([0.0; 3], |s, p| plus(s, *p));
        let middle = times(sum, 0.125);
        for k in 0..4 {
            let j = (k + 1) % 4;
            let face = [low[k], low[j], high[j], high[k]];
            let out = less(
                times(plus(plus(face[0], face[1]), plus(face[2], face[3])), 0.25),
                middle,
            );
            self.quad(face, out, finish);
        }
        self.quad(high, [0.0, 1.0, 0.0], finish);
    }

    pub fn block(&mut self) -> &mut BlockBuilder {
        self.block
    }

    /// Ground to walk and drive on.
    pub fn ground(&mut self, corners: [P3; 3], surface: Surface) {
        let n = unit(cross(
            less(corners[1], corners[0]),
            less(corners[2], corners[0]),
        ));
        let n = if n[1] < 0.0 { times(n, -1.0) } else { n };
        let v = corners.map(|p| {
            let v = self.vertex(p, n, [0.0; 2], Finish::Figure);
            Vertex {
                uv: [v.at[0], v.at[2]],
                color: WHITE,
                ..v
            }
        });
        self.block.draw(surface, v);
        // Nobody drives into a pool as small as these.
        if self.near && surface != Surface::Water {
            self.block.collide(surface, v);
        }
    }

    /// Six sides from one end to the other.
    pub fn pipe(&mut self, a: P3, b: P3, radius: f64, finish: Finish) {
        const SIDES: usize = 6;
        let axes = Axes::new(less(b, a), [0.13, 0.2, 1.0]);
        let out: [P3; SIDES] = std::array::from_fn(|k| {
            let (s, c) = (k as f64 / SIDES as f64 * std::f64::consts::TAU).sin_cos();
            axes.at([c, 0.0, s])
        });
        for k in 0..SIDES {
            let (n, m) = (out[k], out[(k + 1) % SIDES]);
            let at = |p: P3, n: P3| plus(p, times(n, radius));
            self.bent(
                [at(a, n), at(a, m), at(b, m), at(b, n)],
                [n, m, m, n],
                finish,
            );
        }
    }

    /// An upright wall at `z` that looks along it, with openings round at the top:
    /// the middle of each, half its width, its sill and its highest point.
    pub fn pierced(&mut self, [x, y]: [P2; 2], z: f64, holes: &[[f64; 4]]) {
        const DEEP: f64 = 0.75;
        const ROUND: usize = 10;
        let mut left = poly::rect(&Rect {
            min: [x[0], y[0]],
            max: [x[1], y[1]],
        });
        let out = [0.0, 0.0, 1.0];
        for [middle, half, sill, top] in holes {
            let spring = top - half;
            let mut ring = vec![[middle - half, *sill], [middle + half, *sill]];
            ring.extend((0..=ROUND).map(|k| {
                let (s, c) = (k as f64 / ROUND as f64 * std::f64::consts::PI).sin_cos();
                [middle + half * c, spring + half * s]
            }));
            left = poly::subtract(&left, &vec![poly::piece(&ring)]);
            let heart = [*middle, (sill + spring) / 2.0];
            for (k, a) in ring.iter().enumerate() {
                let b = ring[(k + 1) % ring.len()];
                let inward = sub(heart, *a);
                self.quad(
                    [
                        [a[0], a[1], z],
                        [b[0], b[1], z],
                        [b[0], b[1], z - DEEP],
                        [a[0], a[1], z - DEEP],
                    ],
                    [inward[0], inward[1], 0.0],
                    Finish::Wall,
                );
            }
            let back = [
                [middle - half, *sill, z - DEEP],
                [middle + half, *sill, z - DEEP],
                [middle + half, *top, z - DEEP],
                [middle - half, *top, z - DEEP],
            ];
            self.quad(back, out, Finish::Grille);
        }
        let mut found = Vec::new();
        for piece in &left {
            poly::triangulate(piece, |t| found.push(t.map(poly::p2)));
        }
        for t in found {
            let v = t.map(|p| self.vertex([p[0], p[1], z], out, p, Finish::Wall));
            self.block.draw(Surface::Trim, v);
        }
    }

    /// Stops a car, and is never seen: upright between two points of the plan.
    pub fn barrier(&mut self, [a, b]: [P2; 2], y: P2) {
        let corners = [
            [a[0], y[0], a[1]],
            [b[0], y[0], b[1]],
            [b[0], y[1], b[1]],
            [a[0], y[1], a[1]],
        ];
        let out = unit([b[1] - a[1], 0.0, a[0] - b[0]]);
        for n in [out, times(out, -1.0)] {
            let v = corners.map(|p| self.vertex(p, n, [0.0; 2], Finish::Figure));
            for t in quad(v) {
                self.block.collide(Surface::Concrete, t);
            }
        }
    }

    /// Solid and never seen: a frustum between two boxes with level tops.
    pub fn solid(&mut self, low: [P3; 2], high: [P3; 2]) {
        let ring = |[a, b]: [P3; 2]| {
            [
                [a[0], a[1], a[2]],
                [b[0], a[1], a[2]],
                [b[0], a[1], b[2]],
                [a[0], a[1], b[2]],
            ]
        };
        let (low, high) = (ring(low), ring(high));
        const OUT: [P3; 4] = [
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
        ];
        let mut faces = vec![(high, [0.0, 1.0, 0.0])];
        for k in 0..4 {
            let j = (k + 1) % 4;
            faces.push(([low[k], low[j], high[j], high[k]], OUT[k]));
        }
        for (corners, out) in faces {
            let v = corners.map(|p| self.vertex(p, out, [0.0; 2], Finish::Figure));
            for t in quad(v) {
                self.block.collide(Surface::Concrete, t);
            }
        }
    }
}
