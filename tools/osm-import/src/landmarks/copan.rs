//! Edifício Copan, from its plan in OpenStreetMap and its measures: a blade
//! 18 m wide that bends 133 degrees, 32 floors of 3.25 m with three sunshades of
//! concrete each, and behind it the kitchens, the round tower of the lifts and
//! three open spiral stairs. Sources in docs/mapa.md.
//!
//! Heights are metres above the street and `s` metres along a face. The numbers
//! that `copan_looks.gdshaderinc` also has say so: change both.

use std::f64::consts::TAU;

use dc_world::{Shops, Surface};

use super::towers;
use super::walls::Place;
use super::{Frame, Landmark, Model, P3};
use crate::buildings::{Body, Kind};
use crate::dressing::{self, Trim};
use crate::geo::{P2, add, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::terrain::Terrain;

/// From the shops up to the first of the floors with sunshades (in the shader).
const FOOT: f64 = 14.4;
/// Height of a floor (in the shader), and how many there are.
const STOREY: f64 = 3.25;
const FLOORS: usize = 32;
const TOP: f64 = FOOT + STOREY * FLOORS as f64;
/// Across the blade, from one end to the other.
const DEEP: f64 = 18.0;
/// The floors of the machines, which have no sunshades (in the shader).
const BARE: [usize; 2] = [14, 22];
/// How far the sunshades and the grid behind stand out of the glass (in the shader).
const SHADE_OUT: f64 = 1.35;
const GRID_OUT: f64 = 1.0;
const SHADE_THICK: f64 = 0.13;
const SLAB_THICK: f64 = 0.17;
/// Aimed at, between two upright fins of the front.
const BAY: f64 = 4.4;

/// Floor of the terrace over the shops, and how far back its wall is.
const TERRACE: f64 = 8.2;
const TERRACE_IN: f64 = 3.2;
/// How far its slab goes beyond the blade.
const TERRACE_OUT: f64 = 1.6;
/// Where the shop fronts end and the windows of the mezzanine begin.
const LINTEL: f64 = 4.0;
const SHOP_U: f64 = 200.0;
/// The stair in front of it, up to the terrace: metres from the Rua Araújo.
const STAIR_AT: f64 = 50.0;

/// What a wall is, in the blue of `Surface::Facade`: `copan_looks.gdshaderinc` has
/// the same list.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Look {
    /// Glass behind the sunshades, from end to end.
    Front = 0,
    /// The kitchenettes: panes in a grid, floor over floor.
    Kitchens = 1,
    /// Grey fins with hollow blocks and small windows behind.
    Service = 2,
    Gable = 3,
    /// By the stairs: a door on every floor.
    Landing = 4,
    /// A plain wall with one row of windows to a floor.
    Ribbon = 5,
    /// The lifts of the middle: no windows.
    Lifts = 6,
    /// The spiral stairs seen from afar.
    Spiral = 7,
    /// Behind the columns of the terrace.
    Terrace = 8,
    /// Over the shops, and the floor on the roof.
    Mezzanine = 9,
    Attic = 10,
}

impl Look {
    fn stands_out(self) -> f64 {
        match self {
            Self::Front => SHADE_OUT,
            Self::Kitchens | Self::Service => GRID_OUT,
            _ => 0.0,
        }
    }
}

/// `detail` of `Trim::Mosaic`.
#[derive(Clone, Copy)]
#[repr(u8)]
enum Mosaic {
    White = 0,
    Grey = 1,
    Dark = 2,
    /// Bare render, where the mosaic never was.
    Render = 3,
}

/// The rear, from the Rua Araújo's far end: where each piece starts and what it is.
const REAR: [(f64, Look, f64); 12] = [
    (0.0, Look::Ribbon, 2.3),
    (4.6, Look::Landing, 3.1),
    (7.7, Look::Service, 2.15),
    (12.0, Look::Ribbon, 2.5),
    (14.5, Look::Kitchens, 3.0625),
    (57.4, Look::Service, 2.8),
    (63.0, Look::Gable, 4.7),
    (67.7, Look::Service, 2.4375),
    (104.9, Look::Landing, 3.2),
    (108.1, Look::Service, 2.4375),
    (132.6, Look::Landing, 3.3),
    (135.9, Look::Ribbon, 2.4),
];

/// An open spiral: how far out of the rear wall, where along it, and its radius.
const SPIRALS: [(f64, f64, f64); 3] =
    [(2.6, 6.02, 1.96), (3.7, 106.52, 1.98), (3.82, 134.27, 1.88)];
/// Steps in one turn, which climbs one floor.
const STEPS: usize = 17;
const NEWEL: f64 = 0.42;
/// The two ends of the tower of the lifts, in the same way.
const LIFTS: [(f64, f64, f64); 2] = [(6.73, 58.48, 2.76), (5.22, 70.04, 2.82)];
/// Between the lifts and the blade.
const NECK: [f64; 2] = [63.0, 67.7];
const LIFTS_TOP: f64 = TOP + 6.2;

/// A point of the plan on a face that bends, with the way out of it there.
#[derive(Debug, Clone, Copy)]
struct Knot {
    p: P2,
    n: P2,
    s: f64,
}

impl Knot {
    fn out(&self, by: f64) -> P2 {
        add(self.p, mul(self.n, by))
    }
}

/// One of the long faces.
#[derive(Debug, Clone)]
struct Face(Vec<Knot>);

impl Face {
    /// Through these points; out is to the left of the way they go.
    fn along(points: &[P2], ways: &[P2]) -> Self {
        let mut s = 0.0;
        let knots = points.iter().zip(ways).enumerate().map(|(k, (p, way))| {
            s += if k > 0 { dist(points[k - 1], *p) } else { 0.0 };
            Knot {
                p: *p,
                n: mul(right(*way), -1.0),
                s,
            }
        });
        Self(knots.collect())
    }

    fn long(&self) -> f64 {
        self.0.last().map_or(0.0, |k| k.s)
    }

    fn at(&self, s: f64) -> Knot {
        let i = self
            .0
            .partition_point(|k| k.s <= s)
            .clamp(1, self.0.len() - 1);
        let (a, b) = (self.0[i - 1], self.0[i]);
        let t = ((s - a.s) / (b.s - a.s).max(1e-9)).clamp(0.0, 1.0);
        Knot {
            p: lerp(a.p, b.p, t),
            n: unit(lerp(a.n, b.n, t)),
            s,
        }
    }

    fn piece(&self, from: f64, to: f64) -> Self {
        let inner = self
            .0
            .iter()
            .filter(|k| k.s > from + 0.05 && k.s < to - 0.05);
        let mut knots = vec![self.at(from)];
        knots.extend(inner);
        knots.push(self.at(to));
        Self(knots)
    }
}

/// The two faces of the blade.
struct Blade {
    front: Face,
    rear: Face,
}

impl Blade {
    /// From an outline with two straight ends: the front is the long way round
    /// that nothing sticks out of.
    fn new(ring: &[P2]) -> Option<Self> {
        const SHARP: f64 = 0.9;
        const SHORT_M: f64 = 2.5;
        /// More than this between two points is a corner, not the curve.
        const BEND: f64 = 0.45;
        let n = ring.len();
        let edge = |k: usize| sub(ring[(k + 1) % n], ring[k % n]);
        let corners: Vec<usize> = (0..n)
            .filter(|k| {
                let (a, b) = (edge(k + n - 1), edge(*k));
                cross(unit(a), unit(b)).abs() > SHARP
                    && dist(a, [0.0; 2]) > SHORT_M
                    && dist(b, [0.0; 2]) > SHORT_M
            })
            .collect();
        let legs = (0..corners.len()).map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
            let count = (b + n - a - 1) % n + 1;
            let points: Vec<P2> = (0..=count).map(|j| ring[(a + j) % n]).collect();
            let long: f64 = points.windows(2).map(|w| dist(w[0], w[1])).sum();
            (long, points)
        });
        let (_, front) = legs
            .filter(|(_, points)| {
                let way = |k: usize| unit(sub(points[k + 1], points[k]));
                (2..points.len()).all(|k| cross(way(k - 2), way(k - 1)).abs() < BEND)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(long, _)| *long > 5.0 * DEEP)?;
        let (points, ways) = smoothed(&front);
        let back: Vec<P2> = points
            .iter()
            .zip(&ways)
            .map(|(p, way)| add(*p, mul(right(*way), DEEP)))
            .rev()
            .collect();
        let ways_back: Vec<P2> = ways.iter().rev().map(|w| mul(*w, -1.0)).collect();
        Some(Self {
            front: Face::along(&points, &ways),
            rear: Face::along(&back, &ways_back),
        })
    }
}

/// The same line without the corners of who drew it, and the way it goes at each
/// point. No two points turn more than a few degrees.
fn smoothed(line: &[P2]) -> (Vec<P2>, Vec<P2>) {
    const STEP: f64 = 0.5;
    const REACH: f64 = 5.0;
    const TURN: f64 = 0.070;
    const LONGEST: f64 = 7.0;
    let mut sums = vec![0.0];
    for w in line.windows(2) {
        sums.push(sums.last().unwrap_or(&0.0) + dist(w[0], w[1]));
    }
    let long = *sums.last().unwrap_or(&0.0);
    let place = |s: f64| -> P2 {
        // Beyond the ends the line goes on straight.
        let i = sums.partition_point(|v| *v <= s).clamp(1, line.len() - 1);
        let t = (s - sums[i - 1]) / (sums[i] - sums[i - 1]).max(1e-9);
        lerp(line[i - 1], line[i], t)
    };
    let count = (long / STEP).ceil() as usize;
    let half = (REACH / STEP) as i64;
    let fine: Vec<P2> = (0..=count)
        .map(|k| {
            let s = long * k as f64 / count as f64;
            let (mut p, mut all) = ([0.0; 2], 0.0);
            for j in -half..=half {
                let d = j as f64 / half as f64;
                let w = (1.0 - d * d).powi(2);
                p = add(p, mul(place(s + d * REACH), w));
                all += w;
            }
            mul(p, 1.0 / all)
        })
        .collect();
    let way = |k: usize| unit(sub(fine[(k + 1).min(count)], fine[k.saturating_sub(1)]));
    let (mut points, mut ways) = (vec![fine[0]], vec![way(0)]);
    let mut last = 0;
    for (k, p) in fine.iter().enumerate().skip(1) {
        let turned = cross(ways[ways.len() - 1], way(k)).abs();
        let gone = (k - last) as f64 * STEP;
        if k == count || (turned > TURN || gone > LONGEST) && (count - k) as f64 * STEP > 1.0 {
            points.push(*p);
            ways.push(way(k));
            last = k;
        }
    }
    (points, ways)
}

/// A colour of the walls: what it is and the width of its bays.
fn wall_color(look: Look, bay: f64) -> [u8; 4] {
    [
        Landmark::Wave as u8,
        Kind::Landmark as u8,
        look as u8,
        (bay * 32.0).round().clamp(1.0, 255.0) as u8,
    ]
}

fn mosaic(which: Mosaic) -> [u8; 4] {
    dressing::paint(
        Landmark::Wave as u8,
        Trim::Mosaic,
        which as u8,
        Kind::Landmark,
    )
}

fn metal(style: u8) -> [u8; 4] {
    // With this seed bars.gdshader paints them white.
    const WHITE: u8 = 10;
    dressing::paint(WHITE, Trim::Metal, style, Kind::Landmark)
}

impl Model<'_> {
    fn spot(&self, p: P2, y: f64, n: P3, uv: P2, color: [u8; 4]) -> Vertex {
        self.vertex([p[0], y, p[1]], n, uv, color)
    }

    fn fill(&mut self, surface: Surface, corners: [Vertex; 4]) {
        for t in quad(corners) {
            self.block.draw(surface, t);
        }
    }

    /// Upright, all along a face, `out` metres in front of it. UV in metres.
    fn strip(&mut self, surface: Surface, f: &Face, out: f64, y: P2, inward: bool, color: [u8; 4]) {
        let turn = if inward { -1.0 } else { 1.0 };
        for w in f.0.windows(2) {
            let v = [(w[0], y[0]), (w[1], y[0]), (w[1], y[1]), (w[0], y[1])].map(|(k, h)| {
                let n = mul(k.n, turn);
                self.spot(k.out(out), h, [n[0], 0.0, n[1]], [k.s, h], color)
            });
            self.fill(surface, v);
        }
    }

    /// The same with the walls of `copan_looks.gdshaderinc`: `u` counts bays.
    fn wall(&mut self, f: &Face, out: f64, y: P2, look: Look, bay: f64) {
        let color = wall_color(look, bay);
        let bay = f64::from(color[3]) / 32.0;
        let from = f.0[0].s;
        for w in f.0.windows(2) {
            let v = [(w[0], y[0]), (w[1], y[0]), (w[1], y[1]), (w[0], y[1])].map(|(k, h)| {
                let uv = [(k.s - from) / bay, h];
                self.spot(k.out(out), h, [k.n[0], 0.0, k.n[1]], uv, color)
            });
            self.fill(Surface::Facade, v);
        }
    }

    /// Lies flat all along a face, looking up or down.
    fn deck(&mut self, f: &Face, out: P2, y: f64, up: f64, color: [u8; 4]) {
        for w in f.0.windows(2) {
            let v = [
                (w[0], out[0]),
                (w[1], out[0]),
                (w[1], out[1]),
                (w[0], out[1]),
            ]
            .map(|(k, o)| self.spot(k.out(o), y, [0.0, up, 0.0], [k.s, o], color));
            self.fill(Surface::Trim, v);
        }
    }

    /// Of a sunshade: UV.y goes from `v`, at the glass, to its edge.
    fn underside(&mut self, f: &Face, y: f64, v: f64, color: [u8; 4]) {
        for w in f.0.windows(2) {
            let corners = [
                (w[0], 0.0),
                (w[1], 0.0),
                (w[1], SHADE_OUT),
                (w[0], SHADE_OUT),
            ]
            .map(|(k, o)| {
                self.spot(
                    k.out(o - SHADE_OUT),
                    y,
                    [0.0, -1.0, 0.0],
                    [k.s, v + o],
                    color,
                )
            });
            self.fill(Surface::Trim, corners);
        }
    }

    /// A slab all along: its edge and both sides, closed at the ends.
    fn ledge(&mut self, f: &Face, out: P2, y: P2, color: [u8; 4]) {
        self.strip(Surface::Trim, f, out[1], y, false, color);
        self.deck(f, out, y[1], 1.0, color);
        self.deck(f, out, y[0], -1.0, color);
    }

    /// A thin upright leaf across a face, wider at the top or not.
    fn fin(&mut self, k: Knot, out: P2, foot: f64, y: P2, half: f64, color: [u8; 4]) {
        let along = right(k.n);
        for way in [-1.0, 1.0] {
            let n = mul(along, way);
            let at = |o: f64, h: f64| {
                let p = add(k.out(o), mul(n, half));
                (p, h, [n[0], 0.0, n[1]], [o, h])
            };
            let v = [
                at(out[0], y[0]),
                at(foot, y[0]),
                at(out[1], y[1]),
                at(out[0], y[1]),
            ]
            .map(|(p, h, n, uv)| self.spot(p, h, n, uv, color));
            self.fill(Surface::Trim, v);
        }
        let v = [
            (-half, foot, y[0]),
            (half, foot, y[0]),
            (half, out[1], y[1]),
            (-half, out[1], y[1]),
        ]
        .map(|(side, o, h)| {
            let p = add(k.out(o), mul(along, side));
            self.spot(p, h, [k.n[0], 0.0, k.n[1]], [side, h], color)
        });
        self.fill(Surface::Trim, v);
    }

    fn sunshades(&mut self, front: &Face) {
        let white = mosaic(Mosaic::White);
        for j in 0..=3 * FLOORS {
            let bare = BARE.contains(&(j / 3)) && j % 3 != 0;
            if bare {
                continue;
            }
            let y = FOOT + STOREY / 3.0 * j as f64;
            // Up to the glass, and a little into it.
            self.strip(
                Surface::Trim,
                front,
                0.0,
                [y - SHADE_THICK, y],
                false,
                white,
            );
            self.deck(front, [-SHADE_OUT - 0.05, 0.0], y, 1.0, white);
            // The one below shines on it at night, and trim.gdshader asks which.
            let floor = if j == 0 { -1.0 } else { ((j - 1) / 3) as f64 };
            self.underside(front, y - SHADE_THICK, 10.0 * (floor + 1.0), white);
        }
        let grey = mosaic(Mosaic::Grey);
        let bays = (front.long() / BAY).round();
        let mut spans = Vec::new();
        let mut from = FOOT;
        for floor in BARE {
            let foot = FOOT + STOREY * floor as f64;
            spans.push((from, foot, true));
            spans.push((foot, foot + STOREY, false));
            from = foot + STOREY;
        }
        spans.push((from, TOP, true));
        for k in 0..=bays as usize {
            let s = (front.long() * k as f64 / bays).clamp(0.1, front.long() - 0.1);
            let knot = front.at(s);
            for (low, high, shaded) in &spans {
                let (tip, foot) = if *shaded {
                    (-0.14, -0.14)
                } else {
                    (-0.14, -0.85)
                };
                self.fin(knot, [-SHADE_OUT, tip], foot, [*low, *high], 0.07, grey);
            }
        }
    }

    fn rear(&mut self, rear: &Face) {
        let (white, dark) = (mosaic(Mosaic::White), mosaic(Mosaic::Dark));
        for (k, (from, look, bay)) in REAR.into_iter().enumerate() {
            let to = REAR.get(k + 1).map_or(rear.long(), |next| next.0);
            let piece = rear.piece(from, to);
            let depth = look.stands_out();
            // Whole bays, whatever the drawing gives.
            let bays = ((to - from) / bay).round().max(1.0);
            self.wall(&piece, -depth, [0.0, TOP], look, (to - from) / bays);
            if depth == 0.0 || !self.near {
                continue;
            }
            for floor in 0..=FLOORS {
                let y = FOOT + STOREY * floor as f64;
                self.ledge(&piece, [-depth, 0.0], [y - SLAB_THICK, y], white);
            }
            for n in 0..=bays as usize {
                let s = (from + (to - from) * n as f64 / bays).clamp(from + 0.06, to - 0.06);
                self.fin(rear.at(s), [-depth, -0.02], -0.02, [0.0, TOP], 0.05, dark);
            }
        }
    }

    /// A round wall. `share` of the circle, from an angle.
    fn drum(&mut self, c: P2, r: f64, turn: P2, y: P2, sides: usize, paint: (Surface, [u8; 4])) {
        let at = |k: usize| {
            let a = turn[0] + turn[1] * k as f64 / sides as f64;
            [a.cos(), a.sin()]
        };
        for k in 0..sides {
            let v = [(k, y[0]), (k + 1, y[0]), (k + 1, y[1]), (k, y[1])].map(|(k, h)| {
                let n = at(k);
                let u = r * turn[1] * k as f64 / sides as f64;
                self.spot(add(c, mul(n, r)), h, [n[0], 0.0, n[1]], [u, h], paint.1)
            });
            self.fill(paint.0, v);
        }
    }

    /// One turn a floor, from the ground to the roof, round a white newel.
    fn spiral(&mut self, rear: &Face, (out, s, r): (f64, f64, f64)) {
        let wall = rear.at(s);
        let c = wall.out(out);
        if !self.near {
            let color = wall_color(Look::Spiral, 1.0);
            self.drum(
                c,
                r,
                [0.0, TAU],
                [0.0, TOP + 2.6],
                10,
                (Surface::Facade, color),
            );
            return;
        }
        let white = mosaic(Mosaic::White);
        self.drum(
            c,
            NEWEL,
            [0.0, TAU],
            [0.0, TOP + 2.8],
            10,
            (Surface::Trim, white),
        );
        let start = f64::atan2(-wall.n[1], -wall.n[0]);
        let rise = STOREY / STEPS as f64;
        // Counted from the first floor of the blade down to the ground, and up.
        let below = (FOOT / STOREY).floor() as usize;
        let foot = FOOT - below as f64 * STOREY;
        let ray = |k: f64| {
            let a = start + TAU * k / STEPS as f64;
            [a.cos(), a.sin()]
        };
        let round = TAU * r / STEPS as f64;
        for k in 0..(below + FLOORS) * STEPS {
            let (from, to) = (k as f64 - 0.5, k as f64 + 0.5);
            let (a, b) = (ray(from), ray(to));
            let y = foot + rise * k as f64;
            let ring = |n: P2, r: f64| add(c, mul(n, r));
            let flat = |m: &Self, h: f64, up: f64| {
                [(a, NEWEL), (a, r), (b, r), (b, NEWEL)]
                    .map(|(n, r)| m.spot(ring(n, r), h, [0.0, up, 0.0], [r, 0.5], white))
            };
            let tread = flat(self, y, 1.0);
            self.fill(Surface::Trim, tread);
            let under = flat(self, y - 0.2, -1.0);
            self.fill(Surface::Trim, under);
            let back = [mul(right(a), -1.0), right(a)][usize::from(cross(a, b) > 0.0)];
            let riser = [
                (NEWEL, y - rise - 0.02),
                (r, y - rise - 0.02),
                (r, y),
                (NEWEL, y),
            ]
            .map(|(r, h)| self.spot(ring(a, r), h, [back[0], 0.0, back[1]], [r, h - y], white));
            self.fill(Surface::Trim, riser);
            let edge = [(a, y - 0.2), (b, y - 0.2), (b, y), (a, y)]
                .map(|(n, h)| self.spot(ring(n, r), h, [n[0], 0.0, n[1]], [0.0, h - y], white));
            self.fill(Surface::Trim, edge);
            if k % STEPS == 0 {
                self.landing(wall, out, y, r);
                continue;
            }
            let color = metal(0);
            let (u, half) = (round * k as f64, rise / 2.0);
            let rail = [
                (a, u, y - half, 0.0),
                (b, u + round, y + half, 0.0),
                (b, u + round, y + half + 1.0, 1.0),
                (a, u, y - half + 1.0, 1.0),
            ]
            .map(|(n, u, h, v)| self.spot(ring(n, r - 0.03), h, [n[0], 0.0, n[1]], [u, v], color));
            self.fill(Surface::Bars, rail);
        }
    }

    /// From a spiral to the door of its floor.
    fn landing(&mut self, wall: Knot, out: f64, y: f64, r: f64) {
        let white = mosaic(Mosaic::White);
        let along = right(wall.n);
        let reach = out - r + 0.35;
        let half = 0.75;
        let corner = |o: f64, side: f64| add(wall.out(o), mul(along, side));
        for (h, up) in [(y, 1.0), (y - 0.2, -1.0)] {
            let v = [(0.0, -half), (reach, -half), (reach, half), (0.0, half)]
                .map(|(o, side)| self.spot(corner(o, side), h, [0.0, up, 0.0], [side, o], white));
            self.fill(Surface::Trim, v);
        }
        for way in [-1.0, 1.0] {
            let n = mul(along, way);
            let n = [n[0], 0.0, n[1]];
            let side = way * half;
            let edge = [(0.0, y - 0.2), (reach, y - 0.2), (reach, y), (0.0, y)]
                .map(|(o, h)| self.spot(corner(o, side), h, n, [o, h - y], white));
            self.fill(Surface::Trim, edge);
            let rail = [(0.0, 0.0), (reach, 0.0), (reach, 1.0), (0.0, 1.0)]
                .map(|(o, v)| self.spot(corner(o, side), y + v, n, [o, v], metal(0)));
            self.fill(Surface::Bars, rail);
        }
    }

    /// A tower with round ends behind the blade, and the passage to it.
    fn lifts(&mut self, rear: &Face) {
        let [a, b] = LIFTS.map(|(out, s, _)| rear.at(s).out(out));
        let (ra, rb) = (LIFTS[0].2, LIFTS[1].2);
        let way = unit(sub(b, a));
        let side = right(way);
        let color = wall_color(Look::Lifts, 1.0);
        let y = [0.0, LIFTS_TOP];
        let sides = if self.near { 12 } else { 6 };
        let half = TAU / 2.0;
        let facing = f64::atan2(side[1], side[0]);
        self.drum(a, ra, [facing, half], y, sides, (Surface::Facade, color));
        self.drum(
            b,
            rb,
            [facing + half, half],
            y,
            sides,
            (Surface::Facade, color),
        );
        let mut quads = Vec::new();
        for turn in [-1.0, 1.0] {
            let n = mul(side, turn);
            quads.push((add(a, mul(n, ra)), add(b, mul(n, rb)), n));
        }
        let middle = lerp(a, b, 0.5);
        for (s, turn) in NECK.into_iter().zip([-1.0, 1.0]) {
            let k = rear.at(s);
            let n = mul(right(k.n), turn);
            // Whichever way the face goes, out of the passage.
            let n = mul(n, dot(sub(k.p, middle), n).signum());
            quads.push((k.p, k.out(5.4), n));
        }
        for (p, q, n) in quads {
            let long = dist(p, q);
            let v = [
                (p, 0.0, y[0]),
                (q, long, y[0]),
                (q, long, y[1]),
                (p, 0.0, y[1]),
            ]
            .map(|(p, u, h)| self.spot(p, h, [n[0], 0.0, n[1]], [u, h], color));
            self.fill(Surface::Facade, v);
        }
        // Its flat top.
        let mut rim: Vec<P2> = Vec::new();
        for (c, r, from) in [(a, ra, facing), (b, rb, facing + half)] {
            rim.extend((0..=sides).map(|k| {
                let t = from + half * k as f64 / sides as f64;
                add(c, mul([t.cos(), t.sin()], r))
            }));
        }
        self.lid(&rim, y[1], 1.0, mosaic(Mosaic::Render));
    }

    /// A flat polygon, seen whole from its first corner.
    fn lid(&mut self, rim: &[P2], y: f64, up: f64, color: [u8; 4]) {
        let v: Vec<Vertex> = rim
            .iter()
            .map(|p| self.spot(*p, y, [0.0, up, 0.0], *p, color))
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(Surface::Trim, [v[0], v[k], v[k + 1]]);
        }
    }

    /// Between the two faces, `inset` from each.
    fn between(&mut self, blade: &Blade, inset: f64, ends: f64, y: f64, up: f64) {
        let color = mosaic(Mosaic::Render);
        let (f, r) = (&blade.front, &blade.rear);
        let front = f.piece(ends, f.long() - ends);
        // The two faces have the same points, in opposite orders.
        let across = |k: &Knot| add(k.p, mul(k.n, -DEEP + inset));
        for w in front.0.windows(2) {
            let v = [
                w[0].out(-inset),
                w[1].out(-inset),
                across(&w[1]),
                across(&w[0]),
            ]
            .map(|p| self.spot(p, y, [0.0, up, 0.0], p, color));
            self.fill(Surface::Trim, v);
        }
        debug_assert_eq!(f.0.len(), r.0.len());
    }

    /// The ends of the blade, 18 m of plain wall. Without the first metres on the
    /// side of the front, where the arcade goes through.
    fn gables(&mut self, blade: &Blade) {
        let (f, r) = (&blade.front.0, &blade.rear.0);
        for (p, q) in [(f[f.len() - 1], r[0]), (r[r.len() - 1], f[0])] {
            let way = unit(sub(q.p, p.p));
            let whole = Face::along(&[p.p, q.p], &[way, way]);
            self.wall(&whole, 0.0, [TERRACE - 0.4, TOP], Look::Gable, 1.0);
            let from_front = dist(p.p, f[0].p).min(dist(p.p, f[f.len() - 1].p)) < 0.1;
            let long = whole.long();
            let low = if from_front {
                whole.piece(TERRACE_IN, long)
            } else {
                whole.piece(0.0, long - TERRACE_IN)
            };
            self.wall(&low, 0.0, [-3.0, TERRACE - 0.4], Look::Gable, 1.0);
        }
    }

    fn roof(&mut self, blade: &Blade) {
        const IN: f64 = 3.4;
        const TALL: f64 = 3.1;
        let (f, r) = (&blade.front, &blade.rear);
        self.between(blade, 0.0, 0.0, TOP, 1.0);
        let white = mosaic(Mosaic::White);
        for face in [f, r] {
            // A low kerb, the rail on it, and the floor that stands back.
            self.strip(Surface::Trim, face, 0.0, [TOP, TOP + 0.35], false, white);
            self.strip(Surface::Trim, face, -0.25, [TOP, TOP + 0.35], true, white);
            self.deck(face, [-0.25, 0.0], TOP + 0.35, 1.0, white);
            let attic = face.piece(IN, face.long() - IN);
            self.wall(&attic, -IN, [TOP, TOP + TALL], Look::Attic, 3.0);
            let eaves = face.piece(1.6, face.long() - 1.6);
            let y = [TOP + TALL, TOP + TALL + 0.32];
            self.strip(Surface::Trim, &eaves, -1.6, y, false, white);
            if self.near {
                let color = metal(0);
                for w in face.0.windows(2) {
                    let v = [(w[0], 0.0), (w[1], 0.0), (w[1], 1.0), (w[0], 1.0)].map(|(k, v)| {
                        let n = [k.n[0], 0.0, k.n[1]];
                        self.spot(k.out(-0.12), TOP + 0.35 + v, n, [k.s, v], color)
                    });
                    self.fill(Surface::Bars, v);
                }
            }
        }
        if self.near {
            self.between(blade, 1.6, 1.6, TOP + TALL, -1.0);
        }
        self.between(blade, 1.6, 1.6, TOP + TALL + 0.32, 1.0);
        self.roof_ends(blade, IN, [TOP, TOP + TALL], 1.6);
        // The rooms of the machines, in line with the lifts, and what is on them.
        let y = TOP + TALL + 0.3;
        for (s, long, deep, tall) in [
            (17.0_f64, 9.0, 6.0, 4.6),
            (50.0, 7.0, 5.0, 3.2),
            (93.0, 11.0, 6.5, 5.2),
            (127.0, 8.0, 5.5, 4.4),
        ] {
            let k = f.at(s.min(f.long() - 8.0));
            self.room(k.out(-DEEP / 2.0), k.n, [long, deep], [y, y + tall]);
        }
        if self.near {
            for (s, across, tall) in [(48.0, 7.5, 9.0), (92.0, 9.0, 12.0), (96.0, 8.2, 7.0)] {
                let foot = f.at(s).out(-across);
                self.mast(foot, y + 3.0, tall, [0.28, 0.12]);
            }
        }
    }

    /// Closes the floor on the roof and its eaves at both ends of the blade.
    fn roof_ends(&mut self, blade: &Blade, inset: f64, y: P2, eaves: f64) {
        let (f, r) = (&blade.front, &blade.rear);
        for (a, b) in [(f.long(), 0.0), (0.0, r.long())] {
            let near = |face: &Face, s: f64, by: f64| {
                let k = face.at(if s < 1.0 { by } else { s - by });
                k.out(-by)
            };
            let (p, q) = (near(f, a, inset), near(r, b, inset));
            let (p, q) = if a > 1.0 { (p, q) } else { (q, p) };
            let way = unit(sub(q, p));
            self.wall(&Face::along(&[p, q], &[way, way]), 0.0, y, Look::Attic, 3.0);
            let (p, q) = (near(f, a, eaves), near(r, b, eaves));
            let (p, q) = if a > 1.0 { (p, q) } else { (q, p) };
            let edge = Face::along(&[p, q], &[way, way]);
            let y = [y[1], y[1] + 0.32];
            self.strip(Surface::Trim, &edge, 0.0, y, false, mosaic(Mosaic::White));
        }
    }

    /// A plain box on the roof, `n` looking to the front.
    fn room(&mut self, c: P2, n: P2, [long, deep]: P2, y: P2) {
        let color = mosaic(Mosaic::Render);
        let along = right(n);
        let corner =
            |a: f64, b: f64| add(c, add(mul(along, a * long / 2.0), mul(n, b * deep / 2.0)));
        let rim = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        for k in 0..4 {
            let (p, q) = (rim[k], rim[(k + 1) % 4]);
            let n = unit(sub(lerp(p, q, 0.5), c));
            let long = dist(p, q);
            let v = [
                (p, 0.0, y[0]),
                (q, long, y[0]),
                (q, long, y[1]),
                (p, 0.0, y[1]),
            ]
            .map(|(p, u, h)| self.spot(p, h, [n[0], 0.0, n[1]], [u, h], color));
            self.fill(Surface::Trim, v);
        }
        self.lid(&rim, y[1], 1.0, color);
    }

    /// What is under the blade on the side of the avenue: a band, a terrace with
    /// columns and the shops behind an arcade.
    fn base(&mut self, front: &Face, terrain: &Terrain) {
        let (white, render) = (mosaic(Mosaic::White), mosaic(Mosaic::Render));
        let long = front.long();
        self.strip(
            Surface::Trim,
            front,
            0.02,
            [FOOT - 0.95, FOOT],
            false,
            white,
        );
        self.deck(front, [-0.3, 0.02], FOOT - 0.95, -1.0, white);
        let ceiling = TERRACE + 3.0;
        self.strip(
            Surface::Trim,
            front,
            -0.3,
            [ceiling, FOOT - 0.95],
            false,
            render,
        );
        self.deck(front, [-TERRACE_IN, -0.3], ceiling, -1.0, render);
        self.wall(front, -TERRACE_IN, [TERRACE, ceiling], Look::Terrace, 2.2);
        // The slab of the terrace, with lamps under it.
        let y = [TERRACE - 0.4, TERRACE];
        self.strip(Surface::Trim, front, TERRACE_OUT, y, false, white);
        self.deck(front, [-TERRACE_IN, TERRACE_OUT], y[1], 1.0, render);
        let lamps = dressing::paint(Landmark::Wave as u8, Trim::Canopy, 0, Kind::Landmark);
        self.deck(front, [-TERRACE_IN, TERRACE_OUT], y[0], -1.0, lamps);
        self.wall(front, -TERRACE_IN, [LINTEL, y[0]], Look::Mezzanine, 2.2);
        let bays = (long / (2.0 * BAY)).round();
        let grey = mosaic(Mosaic::Grey);
        // Nobody sees them from afar.
        let pillars = if self.near { bays as usize + 1 } else { 0 };
        for k in 0..pillars {
            let s = (long * k as f64 / bays).clamp(0.6, long - 0.6);
            let k = front.at(s);
            let ground = terrain.height(k.p) - self.f.y;
            let pillar = k.out(-0.15);
            let y = [ground - 0.3, TERRACE - 0.4];
            self.drum(pillar, 0.55, [0.0, TAU], y, 12, (Surface::Trim, grey));
            let y = [TERRACE, ceiling];
            let column = k.out(-0.75);
            self.drum(column, 0.24, [0.0, TAU], y, 12, (Surface::Trim, white));
            self.solid_box(pillar, k.n, 0.5, [ground - 0.3, 3.0]);
        }
        if self.near {
            self.pavement(front, terrain);
            let edge = Face(
                front
                    .0
                    .iter()
                    .map(|k| Knot {
                        p: k.out(TERRACE_OUT - 0.12),
                        ..*k
                    })
                    .collect(),
            );
            for w in edge.0.windows(2) {
                let v = [(w[0], 0.0), (w[1], 0.0), (w[1], 1.0), (w[0], 1.0)].map(|(k, v)| {
                    self.spot(k.p, TERRACE + v, [k.n[0], 0.0, k.n[1]], [k.s, v], metal(0))
                });
                self.fill(Surface::Bars, v);
            }
        }
    }

    /// Stone laid from the shops to the sidewalk, as the ground goes.
    fn pavement(&mut self, front: &Face, terrain: &Terrain) {
        const STEP: f64 = 1.8;
        /// The lots lie as high as the kerbs.
        const LIFT: f64 = crate::ground::KERB_M + 0.02;
        const OUT: [f64; 4] = [-TERRACE_IN, -1.0, 1.2, 3.2];
        let color = dressing::paint(Landmark::Wave as u8, Trim::Concrete, 0, Kind::Landmark);
        let count = (front.long() / STEP).ceil();
        let rows: Vec<Vec<Vertex>> = (0..=count as usize)
            .map(|k| {
                let s = front.long() * k as f64 / count;
                let knot = front.at(s);
                OUT.map(|o| {
                    let p = knot.out(o);
                    let y = terrain.height(p) - self.f.y + LIFT;
                    self.spot(p, y, [0.0, 1.0, 0.0], [s, o], color)
                })
                .to_vec()
            })
            .collect();
        for w in rows.windows(2) {
            for k in 1..OUT.len() {
                self.fill(Surface::Trim, [w[0][k - 1], w[1][k - 1], w[1][k], w[0][k]]);
            }
        }
    }

    /// Three flights of white concrete that go back and forth beside a pillar, from the
    /// pavement to the terrace.
    fn outside_stair(&mut self, k: Knot, terrain: &Terrain) {
        const RUN: f64 = 2.4;
        const FLIGHTS: usize = 3;
        const TREADS: usize = 15;
        const LANES: [P2; 2] = [[3.05, 4.25], [TERRACE_OUT + 0.05, 2.85]];
        let own = std::mem::replace(&mut self.landmark, Landmark::HotelFoot);
        let place = Place {
            o: k.p,
            u: right(k.n),
            n: k.n,
        };
        let ground = terrain.height(k.out(3.0)) - self.f.y + crate::ground::KERB_M;
        let rise = (TERRACE - ground) / FLIGHTS as f64;
        for f in 0..FLIGHTS {
            let way = if f % 2 == 0 { 1.0 } else { -1.0 };
            let lane = LANES[f % 2];
            let low = ground + rise * f as f64;
            let (a, b) = ([-RUN * way, low], [RUN * way, low + rise]);
            self.of(towers::WHITE);
            for o in lane {
                let side = [o - 0.05, o + 0.05];
                let drop = |q: P2| [q[0], q[1] - 0.12];
                self.leaning(place, drop(a), drop(b), 0.16, side);
            }
            for t in 0..TREADS {
                let at = |t: usize| t as f64 / TREADS as f64;
                let (u0, u1) = (
                    a[0] + (b[0] - a[0]) * at(t),
                    a[0] + (b[0] - a[0]) * at(t + 1),
                );
                let y = low + rise * at(t + 1);
                self.block_on(place, [u0.min(u1), u0.max(u1)], [y - 0.09, y], lane);
            }
            // The landing where it turns, as wide as both lanes.
            let over = [b[0].min(b[0] + 1.35 * way), b[0].max(b[0] + 1.35 * way)];
            let deep = [LANES[1][0], LANES[0][1]];
            self.block_on(place, over, [b[1] - 0.22, b[1]], deep);
            self.of(towers::DARK);
            for o in [lane[0], lane[1]] {
                let bar = [o - 0.02, o + 0.02];
                for up in [0.55, 0.95] {
                    let lift = |q: P2| [q[0], q[1] + up];
                    self.leaning(place, lift(a), lift(b), 0.022, bar);
                }
                for t in 0..=5 {
                    let q = lerp(a, b, f64::from(t) / 5.0);
                    self.block_on(place, [q[0] - 0.02, q[0] + 0.02], [q[1], q[1] + 0.95], bar);
                }
            }
            let end = b[0] + 1.33 * way;
            for up in [0.55, 0.95] {
                let y = [b[1] + up - 0.02, b[1] + up + 0.02];
                self.block_on(place, [end - 0.02, end + 0.02], y, deep);
                self.block_on(place, over, y, [deep[1] - 0.04, deep[1]]);
            }
        }
        self.of(towers::CONCRETE);
        let y = [ground - 0.3, TERRACE - 0.2];
        self.block_on(place, [-0.45, 0.45], y, [2.87, 3.03]);
        self.landmark = own;
        self.solid_box(k.out(3.0), k.n, 1.6, [ground - 0.3, ground + 3.0]);
    }

    fn solid_box(&mut self, c: P2, n: P2, half: f64, y: P2) {
        let along = right(n);
        for (n, t) in [
            (n, along),
            (mul(n, -1.0), along),
            (along, n),
            (mul(along, -1.0), n),
        ] {
            let face = add(c, mul(n, half));
            let v = [(-half, y[0]), (half, y[0]), (half, y[1]), (-half, y[1])].map(|(a, h)| {
                let p = add(face, mul(t, a));
                self.spot(p, h, [n[0], 0.0, n[1]], [0.0; 2], [0; 4])
            });
            for t in quad(v) {
                self.block.collide(Surface::Facade, t);
            }
        }
    }

    /// The shops of the arcade, one a bay, each on the pavement in front of it.
    fn arcade(&mut self, front: &Face, terrain: &Terrain) {
        const SHOP: u8 = 64;
        /// What there is in it, from the Rua Araújo on.
        const TRADES: [&str; 17] = [
            "lanchonete",
            "papelaria",
            "arte",
            "bar",
            "salao",
            "padaria",
            "vitrine",
            "igreja",
            "barbearia",
            "roupas",
            "lanchonete",
            "arte",
            "farmacia",
            "bar",
            "lavanderia",
            "quilo",
            "servico",
        ];
        let count = (front.long() / BAY).round() as usize;
        let mut used = std::collections::BTreeMap::new();
        for k in 0..count {
            let wide = front.long() / count as f64;
            let piece = front.piece(wide * k as f64, wide * (k + 1) as f64);
            let trade = self.shops.trade(TRADES[k % TRADES.len()]).unwrap_or(0);
            let turn = used.entry(trade).or_insert(0usize);
            let mut names = self.shops.cells_of(trade);
            let many = names.len().max(1);
            // A name of its own for each, away from the first ones of the sheet.
            let cell = names.nth((many / 2 + *turn) % many).unwrap_or(0);
            *turn += 1;
            let ends = [piece.0[0], piece.0[piece.0.len() - 1]].map(|k| k.out(-TERRACE_IN));
            let ground = ends.map(|p| terrain.height(p) - self.f.y);
            let sill = f64::midpoint(ground[0], ground[1]);
            let color = [
                Landmark::Wave as u8,
                Kind::Landmark as u8 | SHOP,
                cell,
                (wide * 16.0).round().clamp(1.0, 255.0) as u8,
            ];
            let start = SHOP_U * k as f64;
            for w in piece.0.windows(2) {
                let foot = ground[0].min(ground[1]) - 0.4;
                let v =
                    [(w[0], foot), (w[1], foot), (w[1], LINTEL), (w[0], LINTEL)].map(|(k, h)| {
                        let u = start + k.s - piece.0[0].s;
                        self.spot(
                            k.out(-TERRACE_IN),
                            h,
                            [k.n[0], 0.0, k.n[1]],
                            [u, h - sill],
                            color,
                        )
                    });
                self.fill(Surface::Facade, v);
                if self.near {
                    for t in quad(v) {
                        self.block.collide(Surface::Facade, t);
                    }
                }
            }
        }
    }
}

/// Draws all of it. Nothing, and false, when the outline is not the one it knows.
pub(super) fn emit(
    body: &Body,
    terrain: &Terrain,
    (shops, near): (&Shops, bool),
    block: &mut BlockBuilder,
) -> bool {
    let Some(blade) = Blade::new(&body.rings[0]) else {
        return false;
    };
    let mut m = Model {
        f: Frame {
            corner: [0.0; 2],
            x: [1.0, 0.0],
            z: [0.0, 1.0],
            size: [0.0; 2],
            y: body.street,
        },
        landmark: Landmark::Wave,
        shops,
        near,
        finish: 0,
        block,
    };
    let Blade { front, rear } = &blade;
    let bay = front.long() / (front.long() / BAY).round();
    m.wall(front, -SHADE_OUT, [FOOT - 0.9, TOP], Look::Front, bay);
    if near {
        m.sunshades(front);
    }
    m.rear(rear);
    for spiral in SPIRALS {
        m.spiral(rear, spiral);
    }
    m.lifts(rear);
    m.gables(&blade);
    m.roof(&blade);
    m.base(front, terrain);
    m.arcade(front, terrain);
    if near {
        m.outside_stair(front.at(STAIR_AT), terrain);
    }
    if near {
        // Solid all round, except the arcade, which has its own walls.
        let walls = body.rings[0]
            .iter()
            .zip(body.rings[0].iter().cycle().skip(1));
        for (p, q) in walls {
            let middle = lerp(*p, *q, 0.5);
            let on_front = front
                .0
                .windows(2)
                .any(|w| crate::geo::project(middle, w[0].p, w[1].p).1 < 1.0);
            let n = mul(right(unit(sub(*q, *p))), -1.0);
            let low = if on_front { FOOT - 0.9 } else { -4.0 };
            let v = [(*p, low), (*q, low), (*q, TOP), (*p, TOP)]
                .map(|(p, h)| m.spot(p, h, [n[0], 0.0, n[1]], [0.0; 2], [0; 4]));
            for t in quad(v) {
                m.block.collide(Surface::Facade, t);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half an S with straight ends and a round stair behind.
    fn outline() -> Vec<P2> {
        let front = |k: usize| {
            let t = k as f64 / 40.0;
            [-70.0 + 140.0 * t, 12.0 * (TAU * t).sin()]
        };
        // Left of the way is out, and z goes down the map: the front goes east.
        let line: Vec<P2> = (0..=40).map(front).collect();
        let way = |k: usize| unit(sub(line[(k + 1).min(40)], line[k.saturating_sub(1)]));
        let behind = |k: usize| add(line[k], mul(right(way(k)), DEEP));
        let mut ring = line.clone();
        ring.extend((0..=40).rev().map(behind));
        ring
    }

    #[test]
    fn the_blade_keeps_its_width() {
        let Some(blade) = Blade::new(&outline()) else {
            panic!("no two long faces");
        };
        let (f, r) = (&blade.front, &blade.rear);
        assert_eq!(f.0.len(), r.0.len());
        for (a, b) in f.0.iter().zip(r.0.iter().rev()) {
            assert!((dist(a.p, b.p) - DEEP).abs() < 1e-6);
            assert!(dot(a.n, b.n) < -0.999);
        }
        for w in f.0.windows(2) {
            assert!(cross(w[0].n, w[1].n).abs() < 0.12, "a corner on the curve");
        }
    }

    #[test]
    fn a_box_is_not_it() {
        let square = [[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [0.0, 30.0]];
        assert!(Blade::new(&square).is_none());
    }

    #[test]
    fn the_pieces_of_the_rear_follow_one_another() {
        assert!(REAR.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
