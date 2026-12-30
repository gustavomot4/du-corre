//! What everything that stands in the autodrome is made of: faces, boxes and
//! sheets, each sent to the block it is in, with the code of `venue.gdshader`.

use std::collections::BTreeMap;

use dc_world::{BlockId, Prop, PropKind, Surface};

use super::survey::Line;
use crate::geo::{P2, add, dist, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, face_normal};
use crate::terrain::Terrain;

pub type P3 = [f64; 3];

/// `g` of `Surface::Venue`: the materials of venue.gdshader, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Part {
    Concrete = 0,
    Rail = 1,
    /// 1: painted.
    Tyres = 2,
    /// 0 the tall one beside a track, 1 the wire of any yard.
    Fence = 3,
    /// 1: lit from below at night, 2: of its own colour.
    Cloth = 4,
    Steel = 5,
    /// 1: under floodlights, like the steps.
    Seats = 6,
    Steps = 7,
    Shutter = 8,
    Glazing = 9,
    /// 1: lit at night.
    Paint = 10,
    Sheet = 11,
    Truss = 12,
    /// 1: on.
    Led = 13,
    /// 0 cement, 1 the pale concrete where the samba schools go by, 2 blocks.
    Floor = 14,
    /// Upright bars between two rails.
    Bars = 15,
}

/// `a` of the same colour: the palette of venue.gdshader, in its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Tone {
    White = 0,
    Black = 1,
    Beige = 2,
    Grey = 3,
    Yellow = 4,
    Navy = 5,
    Teal = 6,
    Red = 7,
    Green = 8,
    Silver = 9,
    Orange = 10,
    Charcoal = 11,
    /// Bare earth.
    #[allow(dead_code)]
    Sand = 12,
    Ice = 13,
    Night = 14,
    Bright = 15,
    Copper = 16,
}

pub fn look(part: Part, detail: u8, tone: Tone) -> [u8; 4] {
    [0, part as u8, detail, tone as u8]
}

/// Where the pieces of a block go, and from how far they are seen.
#[derive(Default)]
struct Pile {
    near: Vec<(Surface, [Vertex; 3])>,
    far: Vec<(Surface, [Vertex; 3])>,
    solid: Vec<[Vertex; 3]>,
    props: Vec<Prop>,
}

/// The place it all stands in: a wall around, and streets inside.
pub trait Floor {
    fn holds(&self, p: P2) -> bool;
    fn is_driven(&self, p: P2) -> bool;
    /// How much the ground comes up there over the terrain, m.
    fn step(&self, p: P2) -> f64;
}

pub struct Kit<'a> {
    pub terrain: &'a Terrain,
    floor: &'a dyn Floor,
    piles: BTreeMap<(i32, i32), Pile>,
    /// What comes next is seen from its own block and around it.
    pub near: bool,
    /// What comes next is also seen from other blocks.
    pub far: bool,
    /// What comes next stops a car.
    pub solid: bool,
}

/// A place on the ground with its own axes.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    pub at: P2,
    pub y: f64,
    pub ahead: P2,
}

impl Spot {
    /// `u` ahead, `v` to the right and `w` up, metres.
    pub fn p(&self, u: f64, v: f64, w: f64) -> P3 {
        let q = add(self.at, add(mul(self.ahead, u), mul(right(self.ahead), v)));
        [q[0], self.y + w, q[1]]
    }
}

fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn less(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn size(a: P3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

pub fn between(a: P3, b: P3, t: f64) -> P3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

impl<'a> Kit<'a> {
    pub fn new(terrain: &'a Terrain, floor: &'a dyn Floor) -> Self {
        Self {
            terrain,
            floor,
            piles: BTreeMap::new(),
            near: true,
            far: false,
            solid: false,
        }
    }

    pub fn ground(&self, p: P2) -> f64 {
        self.terrain.height(p) + self.floor.step(p)
    }

    /// Whether nothing solid was built within `room` of a place.
    pub fn is_free(&self, p: P2, room: f64) -> bool {
        let near = BlockId::containing(p[0] as f32, p[1] as f32);
        let mut all = (-1..=1).flat_map(|i| (-1..=1).map(move |k| (near.x + i, near.z + k)));
        !all.any(|id| {
            self.piles.get(&id).is_some_and(|pile| {
                pile.solid.iter().any(|t| {
                    let around = |k: usize, v: f64| {
                        let [a, b, c] = [0, 1, 2].map(|i| t[i].at[k]);
                        v > a.min(b).min(c) - room && v < a.max(b).max(c) + room
                    };
                    around(0, p[0]) && around(2, p[1])
                })
            })
        })
    }

    /// A place beside the track, on the ground there.
    pub fn spot(&self, line: &Line, s: f64, lat: f64) -> Spot {
        let at = line.point(s, lat);
        Spot {
            at,
            y: self.ground(at),
            ahead: line.at(s).ahead,
        }
    }

    fn pile(&mut self, at: P3) -> &mut Pile {
        let id = BlockId::containing(at[0] as f32, at[2] as f32);
        self.piles.entry((id.x, id.z)).or_default()
    }

    pub fn triangle(&mut self, surface: Surface, t: [Vertex; 3]) {
        let middle = [0, 1, 2].map(|k| (t[0].at[k] + t[1].at[k] + t[2].at[k]) / 3.0);
        let (near, far, solid) = (self.near, self.far, self.solid);
        let pile = self.pile(middle);
        if near {
            pile.near.push((surface, t));
        }
        if far {
            pile.far.push((surface, t));
        }
        if solid {
            pile.solid.push(t);
        }
    }

    /// Only to be hit, never seen.
    pub fn stop(&mut self, corners: [P3; 4]) {
        let n = cross(less(corners[1], corners[0]), less(corners[3], corners[0]));
        let long = size(n).max(1e-9);
        let v = corners.map(|at| Vertex {
            at,
            normal: n.map(|c| c / long),
            uv: [0.0; 2],
            color: [0; 4],
        });
        let middle = between(corners[0], corners[2], 0.5);
        let pile = self.pile(middle);
        pile.solid.push([v[0], v[1], v[2]]);
        pile.solid.push([v[0], v[2], v[3]]);
    }

    /// A flat convex piece. It looks away from `from` when there is one, and
    /// otherwise where its corners say.
    pub fn face(&mut self, points: &[P3], uv: &[P2], from: Option<P3>, color: [u8; 4]) {
        if points.len() < 3 {
            return;
        }
        let mut n = face_normal([points[0], points[1], points[2]]);
        let long = size(n);
        if long < 1e-9 {
            return;
        }
        n = n.map(|c| c / long);
        if let Some(from) = from {
            let out = less(points[0], from);
            if out[0] * n[0] + out[1] * n[1] + out[2] * n[2] < 0.0 {
                n = n.map(|c| -c);
            }
        }
        let v = |k: usize| Vertex {
            at: points[k],
            normal: n,
            uv: uv[k],
            color,
        };
        for k in 1..points.len() - 1 {
            self.triangle(Surface::Venue, [v(0), v(k), v(k + 1)]);
        }
    }

    /// A quad with metres in UV: `a` to `b` along its foot, then up.
    pub fn panel(&mut self, q: [P3; 4], from: Option<P3>, color: [u8; 4], start: P2) {
        let long = size(less(q[1], q[0]));
        let tall = size(less(q[3], q[0]));
        let uv = [
            start,
            [start[0] + long, start[1]],
            [start[0] + long, start[1] + size(less(q[2], q[1]))],
            [start[0], start[1] + tall],
        ];
        self.face(&q, &uv, from, color);
    }

    /// A box between two corners of a spot: `u`, `v` and `w` are its ranges.
    pub fn block(&mut self, s: &Spot, u: [f64; 2], v: [f64; 2], w: [f64; 2], color: [u8; 4]) {
        let middle = s.p(
            (u[0] + u[1]) / 2.0,
            (v[0] + v[1]) / 2.0,
            (w[0] + w[1]) / 2.0,
        );
        let c = |i: usize, j: usize, k: usize| s.p(u[i], v[j], w[k]);
        let sides = [
            [c(0, 0, 0), c(0, 1, 0), c(0, 1, 1), c(0, 0, 1)],
            [c(1, 0, 0), c(1, 1, 0), c(1, 1, 1), c(1, 0, 1)],
            [c(0, 0, 0), c(1, 0, 0), c(1, 0, 1), c(0, 0, 1)],
            [c(0, 1, 0), c(1, 1, 0), c(1, 1, 1), c(0, 1, 1)],
            [c(0, 0, 1), c(1, 0, 1), c(1, 1, 1), c(0, 1, 1)],
        ];
        for q in sides {
            self.panel(q, Some(middle), color, [0.0, w[0].max(0.0)]);
        }
        if w[0] > 0.8 {
            let foot = [c(0, 0, 0), c(1, 0, 0), c(1, 1, 0), c(0, 1, 0)];
            self.panel(foot, Some(middle), color, [0.0, 0.0]);
        }
    }

    /// A bar of `sides` faces between two points, without its ends.
    pub fn tube(&mut self, a: P3, b: P3, radius: f64, sides: usize, color: [u8; 4]) {
        let way = less(b, a);
        let long = size(way);
        if long < 1e-6 {
            return;
        }
        let way = way.map(|c| c / long);
        let helper = if way[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let e = cross(way, helper);
        let e = e.map(|c| c / size(e));
        let f = cross(way, e);
        let rim = |at: P3, k: usize| {
            let turn = (k as f64 + 0.5) * std::f64::consts::TAU / sides as f64;
            let (s, c) = turn.sin_cos();
            [0, 1, 2].map(|i| at[i] + radius * (c * e[i] + s * f[i]))
        };
        let middle = between(a, b, 0.5);
        for k in 0..sides {
            self.panel(
                [rim(a, k), rim(a, k + 1), rim(b, k + 1), rim(b, k)],
                Some(middle),
                color,
                [0.0, 0.0],
            );
        }
    }

    /// A lattice beam: a flat strip with its pattern cut out, `tall` metres.
    pub fn truss(&mut self, a: P3, b: P3, tall: P3, tone: Tone) {
        let long = size(less(b, a)) / size(tall).max(0.1);
        let up = |p: P3| [p[0] + tall[0], p[1] + tall[1], p[2] + tall[2]];
        self.face(
            &[a, b, up(b), up(a)],
            &[[0.0, 0.0], [long, 0.0], [long, 1.0], [0.0, 1.0]],
            None,
            look(Part::Truss, 0, tone),
        );
    }

    /// The board of one of the invented brands of the city, four times as wide as
    /// tall, read from `a` to `b`.
    pub fn advert(&mut self, a: P3, b: P3, brand: u8) {
        let long = dist([a[0], a[2]], [b[0], b[2]]);
        let tall = long / 4.0;
        let way = unit(sub([b[0], b[2]], [a[0], a[2]]));
        let n = right(way);
        let share = ((long * 10.0).round() / 160.0 * 255.0)
            .round()
            .clamp(1.0, 255.0);
        let color = [0, crate::dressing::Trim::Advert as u8, brand, share as u8];
        let up = |p: P3, h: f64| [p[0], p[1] + h, p[2]];
        let v = [
            (a, [0.0, 0.0]),
            (b, [long, 0.0]),
            (up(b, tall), [long, tall]),
            (up(a, tall), [0.0, tall]),
        ]
        .map(|(at, uv)| Vertex {
            at,
            normal: [n[0], 0.0, n[1]],
            uv,
            color,
        });
        for t in crate::mesh::quad(v) {
            self.triangle(Surface::Trim, t);
        }
    }

    /// Letters on an upright face: `a` is where the text starts and `way` where it
    /// is read to, `out` metres in front of the wall.
    pub fn write(&mut self, text: &str, a: P3, way: P2, tall: f64, color: [u8; 4]) {
        let front = right(way);
        for piece in super::letters::line(text) {
            let points: Vec<P3> = piece
                .iter()
                .map(|p| {
                    let q = add([a[0], a[2]], mul(way, p[0] * tall));
                    [q[0], a[1] + p[1] * tall, q[1]]
                })
                .collect();
            let behind = [a[0] - front[0] * 9.0, a[1], a[2] - front[1] * 9.0];
            self.face(&points, &piece, Some(behind), color);
        }
    }

    /// The same, lying flat: `up` is the way from the feet of the letters to their
    /// tops.
    pub fn write_flat(&mut self, text: &str, a: P3, way: P3, up: P3, tall: f64, color: [u8; 4]) {
        for piece in super::letters::line(text) {
            let points: Vec<P3> = piece
                .iter()
                .map(|p| [0, 1, 2].map(|k| a[k] + (way[k] * p[0] + up[k] * p[1]) * tall))
                .collect();
            let below = [points[0][0], points[0][1] - 9.0, points[0][2]];
            self.face(&points, &piece, Some(below), color);
        }
    }

    pub fn prop(&mut self, kind: PropKind, at: P2, y: f64, yaw: f32, scale: f32) {
        if self.floor.holds(at) && !self.floor.is_driven(at) {
            self.set(kind, at, y, yaw, scale);
        }
    }

    /// The same wherever it is.
    pub fn set(&mut self, kind: PropKind, at: P2, y: f64, yaw: f32, scale: f32) {
        let id = BlockId::containing(at[0] as f32, at[1] as f32);
        let corner = id.origin();
        let prop = Prop {
            kind,
            position: [
                (at[0] - f64::from(corner.0)) as f32,
                y as f32,
                (at[1] - f64::from(corner.1)) as f32,
            ],
            yaw,
            scale,
            labels: dc_world::block::BLANK,
            phase: None,
        };
        self.piles.entry((id.x, id.z)).or_default().props.push(prop);
    }

    /// A lamp in a ceiling, wherever it hangs.
    pub fn light(&mut self, at: P2, y: f64) {
        self.set(PropKind::Downlight, at, y, 0.0, 1.0);
    }

    pub fn finish(self) -> Built {
        Built { piles: self.piles }
    }
}

/// Everything that stands, by block.
pub struct Built {
    piles: BTreeMap<(i32, i32), Pile>,
}

impl Built {
    pub fn emit(&self, id: BlockId, block: &mut BlockBuilder) {
        let Some(pile) = self.piles.get(&(id.x, id.z)) else {
            return;
        };
        for (surface, t) in &pile.near {
            block.draw(*surface, *t);
        }
        for t in &pile.solid {
            block.collide(Surface::Concrete, *t);
        }
        block.props.extend(pile.props.iter().copied());
    }

    pub fn emit_far(&self, id: BlockId, block: &mut BlockBuilder) {
        let Some(pile) = self.piles.get(&(id.x, id.z)) else {
            return;
        };
        for (surface, t) in &pile.far {
            block.draw(*surface, *t);
        }
    }
}

/// Points of a polyline no further apart than `step`, corners kept.
pub fn walked(points: &[P2], step: f64) -> Vec<P2> {
    let mut out = Vec::new();
    for w in points.windows(2) {
        let n = (dist(w[0], w[1]) / step).ceil().max(1.0) as usize;
        for k in 0..n {
            out.push(crate::geo::lerp(w[0], w[1], k as f64 / n as f64));
        }
    }
    out.extend(points.last());
    out
}

/// The way of a polyline at each of its points.
pub fn ways(points: &[P2]) -> Vec<P2> {
    (0..points.len())
        .map(|k| {
            let a = points[k.saturating_sub(1)];
            let b = points[(k + 1).min(points.len() - 1)];
            unit(sub(b, a))
        })
        .collect()
}
