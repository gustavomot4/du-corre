//! Ponte Octávio Frias de Oliveira, the cable-stayed bridge of the Marginal
//! Pinheiros: two curved decks that cross one over the other between the legs of
//! an X of concrete, hung from it by 144 yellow stays.
//!
//! The decks are bridges like any other (`decks.rs`), with the heights of
//! `HEIGHTS` where they pass the mast. Here is what holds them. Measures and
//! sources are in docs/mapa.md.

use dc_world::BlockId;
use dc_world::Surface;

use crate::buildings::Kind;
use crate::decks::Decks;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, add, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

type P3 = [f64; 3];

/// One of the two carriageways: the ways it is made of, in the order of its
/// traffic, and how high its road passes the mast, m above the foot.
struct Hung {
    ways: &'static [i64],
    height: f64,
}

const DECKS: [Hung; 2] = [
    Hung {
        ways: &[96_097_835],
        height: 13.2,
    },
    Hung {
        ways: &[126_052_480],
        height: 25.0,
    },
];

/// Middle of the X, where the two decks cross, and the way its legs are spread,
/// along the river: the cycle path of the bank goes through both feet.
const MAST: P2 = [-4401.0, 5692.0];
const SPREAD: P2 = [-0.191, 0.981_59];

/// Of the mast, m.
const TALL_M: f64 = 138.0;
const WAIST_M: f64 = 87.0;
/// From the middle to the outer face of a leg: at the foot, where the two lines
/// of it would meet at the waist, and at the tip.
const OUTER_M: [f64; 3] = [38.0, 6.2, 17.7];
/// The bend at the waist takes this much above and below it.
const BEND_M: f64 = 9.0;
/// Thickness of a leg along the river: foot, waist, tip.
const THICK_M: [f64; 3] = [7.4, 6.2, 5.6];
/// And across it, towards the water.
const DEEP_M: [f64; 3] = [12.9, 6.3, 3.6];
/// The outer corner of the tip stands this much above the inner one.
const TIP_M: f64 = 5.2;
/// The way of the cyclists through each foot: height, and half of its width
/// below and above.
const GATE_M: [f64; 3] = [9.3, 4.65, 2.95];

/// From the mast to the first pillar, on either side.
const SPAN_M: f64 = 140.0;
const STAYS: usize = 18;
/// Heights of the lowest and of the highest stay on the mast.
const ANCHORS_M: [f64; 2] = [94.5, 128.8];
/// Along the deck from the mast to the first stay, and between two of them, on
/// the side of the water and on the other.
const FIRST_M: [f64; 2] = [28.0, 26.0];
const EVERY_M: [f64; 2] = [7.0, 6.5];
/// Radius of the yellow sheath and of the steel tube it comes out of.
const SHEATH_M: f64 = 0.10;
const TUBE_M: f64 = 0.17;
const TUBE_LONG_M: f64 = 4.2;

/// Details of `Trim::Stayed`; `stayed_looks.gdshaderinc` goes by them.
const PLAIN: u8 = 0;
/// The outer face, with the groove of light down its middle.
const FACE: u8 = 1;
const TUBE: u8 = 2;
const CAP: u8 = 3;
/// Colour of `Surface::Wire` for the stays. White is the black of the poles.
pub const YELLOW: [u8; 4] = [214, 200, 118, 255];

fn eased(v: [f64; 3], y: f64) -> f64 {
    if y < WAIST_M {
        v[0] + (v[1] - v[0]) * y / WAIST_M
    } else {
        v[1] + (v[2] - v[1]) * (y - WAIST_M) / (TALL_M - WAIST_M)
    }
}

/// From the middle of the X to the outer face of a leg.
fn outer(y: f64) -> f64 {
    let line = eased(OUTER_M, y);
    let from = (y - WAIST_M).abs();
    if from >= BEND_M {
        return line;
    }
    let turn = (OUTER_M[2] - OUTER_M[1]) / (TALL_M - WAIST_M) - (OUTER_M[1] - OUTER_M[0]) / WAIST_M;
    line + turn * (BEND_M - from).powi(2) / (4.0 * BEND_M)
}

fn inner(y: f64) -> f64 {
    outer(y) - eased(THICK_M, y)
}

/// One stay, from the edge of a deck to the mast.
#[derive(Debug, Clone, Copy)]
pub struct Stay {
    pub deck: P3,
    pub mast: P3,
}

#[derive(Debug)]
pub struct Stayed {
    /// Height of the foot.
    y: f64,
    stays: Vec<Stay>,
}

/// What the profile of a deck has to pass through: a way, where along it, and
/// the height above the ground at the mast.
pub fn wanted(e: &Edge) -> Option<(f64, f64)> {
    let hung = DECKS.iter().find(|d| d.ways.contains(&e.way))?;
    let (s, d) = e.nearest(MAST);
    (d < 30.0).then_some((s, hung.height))
}

/// Whether the stays hold this deck here, with no pillar under it.
pub fn hangs(e: &Edge, p: P2) -> bool {
    DECKS.iter().any(|d| d.ways.contains(&e.way)) && dist(p, MAST) < SPAN_M
}

/// Height of the ground the mast stands on.
pub fn foot(terrain: &Terrain) -> f64 {
    terrain.height(MAST)
}

/// The middle line of a deck, across all its edges.
pub struct Line {
    points: Vec<(P2, usize, f64)>,
}

impl Line {
    pub fn of(net: &Network, ways: &[i64]) -> Option<Self> {
        // Follows the traffic from edge to edge, whichever way each was drawn.
        let mine: Vec<usize> = (0..net.edges.len())
            .filter(|i| net.edges[*i].bridge && ways.contains(&net.edges[*i].way))
            .collect();
        let starts = |i: &&usize| {
            let e = &net.edges[**i];
            !mine.iter().any(|j| net.edges[*j].end == e.start)
        };
        let mut next = mine.iter().find(starts).copied();
        let mut points: Vec<(P2, usize, f64)> = Vec::new();
        while let Some(i) = next {
            let e = &net.edges[i];
            let new = e.points.iter().zip(&e.along).map(|(p, s)| (*p, i, *s));
            points.extend(new);
            next = mine
                .iter()
                .copied()
                .find(|j| net.edges[*j].start == e.end && !points.iter().any(|p| p.1 == *j));
        }
        points.dedup_by(|b, a| dist(a.0, b.0) < 1e-6 && a.1 == b.1);
        (points.len() > 2).then_some(Self { points })
    }

    /// Goes `far` metres from the mast, forwards or backwards: the point, the
    /// way the line runs there, the edge and the place on it.
    pub fn walk(&self, mast: P2, far: f64, forwards: bool) -> Option<(P2, P2, usize, f64)> {
        let (from, _) = self
            .points
            .windows(2)
            .enumerate()
            .map(|(k, w)| (k, crate::geo::project(mast, w[0].0, w[1].0).1))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let start = {
            let w = [self.points[from], self.points[from + 1]];
            let (t, _) = crate::geo::project(mast, w[0].0, w[1].0);
            lerp(w[0].0, w[1].0, t)
        };
        let (mut at, mut left) = (start, far);
        let mut k = if forwards { from + 1 } else { from };
        loop {
            let (p, edge, s) = self.points[k];
            let d = dist(at, p);
            if d >= left && d > 1e-9 {
                let q = lerp(at, p, left / d);
                let e = &self.points;
                let other = if forwards { k - 1 } else { k + 1 };
                let way = unit(sub(e[k].0, e[other].0));
                let way = if forwards { way } else { mul(way, -1.0) };
                let back = d - left;
                let s = if e[other].1 == edge {
                    if forwards { s - back } else { s + back }
                } else {
                    s
                };
                return Some((q, way, edge, s));
            }
            left -= d;
            at = p;
            if forwards {
                k += 1;
                if k >= self.points.len() {
                    return None;
                }
            } else {
                k = k.checked_sub(1)?;
            }
        }
    }
}

impl Stayed {
    /// The block that keeps all of it.
    pub fn home() -> BlockId {
        BlockId::containing(MAST[0] as f32, MAST[1] as f32)
    }

    pub fn build(net: &Network, decks: &Decks, terrain: &Terrain) -> Option<Self> {
        let y = foot(terrain);
        let mut stays = Vec::new();
        for hung in &DECKS {
            let line = Line::of(net, hung.ways)?;
            for forwards in [false, true] {
                let toward = {
                    let (p, ..) = line.walk(MAST, 40.0, forwards)?;
                    dot(sub(p, MAST), across())
                };
                let shore = usize::from(toward > 0.0);
                for k in 0..STAYS {
                    let far = FIRST_M[shore] + EVERY_M[shore] * k as f64;
                    let Some((p, way, edge, s)) = line.walk(MAST, far, forwards) else {
                        continue;
                    };
                    let e = &net.edges[edge];
                    let half = e.at(s).2 + 0.55;
                    let road = decks.height(net, terrain, edge, s);
                    let up = ANCHORS_M[0]
                        + (ANCHORS_M[1] - ANCHORS_M[0]) * k as f64 / (STAYS - 1) as f64;
                    for hand in [-1.0, 1.0] {
                        let q = add(p, mul(right(way), hand * half));
                        // Each edge hangs from the leg on its side.
                        let leg = dot(mul(right(way), hand), SPREAD).signum();
                        // The two decks have their stays side by side.
                        let beside = if hung.height > 20.0 { 0.45 } else { -0.45 };
                        let t = leg * (outer(up) - eased(THICK_M, up) / 2.0 + beside);
                        let out = toward.signum() * (eased(DEEP_M, up) / 2.0 + 0.1);
                        let m = add(MAST, add(mul(SPREAD, t), mul(across(), out)));
                        stays.push(Stay {
                            deck: [q[0], road + 0.35, q[1]],
                            mast: [m[0], y + up, m[1]],
                        });
                    }
                }
            }
        }
        Some(Self { y, stays })
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        if id != Self::home() {
            return;
        }
        let mut solid = Carver {
            y: self.y,
            near,
            block,
        };
        for leg in [-1.0, 1.0] {
            solid.leg(leg);
        }
        solid.beams();
        for stay in &self.stays {
            stay.emit(near, block);
        }
    }
}

/// From the water to the city.
fn across() -> P2 {
    mul(right(SPREAD), -1.0)
}

struct Carver<'a> {
    y: f64,
    near: bool,
    block: &'a mut BlockBuilder,
}

fn minus(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn times(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn scalar(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit3(a: P3) -> P3 {
    let l = scalar(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}

impl Carver<'_> {
    /// `t` along the river, `y` above the foot, `n` towards the city.
    fn place(&self, [t, y, n]: P3) -> P3 {
        let p = add(MAST, add(mul(SPREAD, t), mul(across(), n)));
        [p[0], self.y + y, p[1]]
    }

    /// A flat face; `toward` tells which side is out, in the frame of the mast,
    /// and `u` is measured across it from the middle of the leg or beam.
    fn face(&mut self, points: [P3; 4], toward: P3, u: [f64; 4], look: (u8, u8), solid: bool) {
        let at = points.map(|p| self.place(p));
        let out = minus(self.place(toward), self.place([0.0; 3]));
        let n = unit3(times(minus(at[1], at[0]), minus(at[2], at[0])));
        let n = if scalar(n, out) < 0.0 {
            n.map(|v| -v)
        } else {
            n
        };
        let color = paint(look.0, Trim::Stayed, look.1, Kind::Landmark);
        let v: [Vertex; 4] = std::array::from_fn(|k| Vertex {
            at: at[k],
            normal: n,
            uv: [u[k], points[k][1]],
            color,
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
            if solid && self.near {
                self.block.collide(Surface::Concrete, t);
            }
        }
    }

    /// Heights at which a leg is cut into flat pieces.
    fn cuts(&self) -> Vec<f64> {
        let mut out = vec![-2.0, GATE_M[0], 30.0, 56.0, WAIST_M - BEND_M];
        let bend = if self.near { 8 } else { 3 };
        out.extend(
            (1..=bend).map(|k| WAIST_M - BEND_M + 2.0 * BEND_M * f64::from(k) / f64::from(bend)),
        );
        out.push(118.0);
        out
    }

    fn leg(&mut self, leg: f64) {
        let seed = u8::from(leg > 0.0);
        let cuts = self.cuts();
        let ring = |y: f64| {
            let (a, b, d) = (inner(y), outer(y), eased(DEEP_M, y) / 2.0);
            [[a, -d], [b, -d], [b, d], [a, d]].map(|[t, n]| [leg * t, y, n])
        };
        for w in cuts.windows(2) {
            // The feet are parted by the way of the cyclists.
            if w[1] <= GATE_M[0] {
                self.foot(leg, seed, w[0], w[1]);
                continue;
            }
            self.tube(ring(w[0]), ring(w[1]), leg, seed, w[0] < 30.0);
        }
        // The tip is cut askew, higher outside.
        let y = cuts[cuts.len() - 1];
        let low = ring(y);
        let mut high = ring(TALL_M);
        high[0][1] -= TIP_M;
        high[3][1] -= TIP_M;
        self.tube(low, high, leg, seed, false);
        let n = [-leg, 1.0, 0.0];
        let half = eased(DEEP_M, TALL_M) / 2.0;
        self.face(high, n, [-half, -half, half, half], (seed, PLAIN), false);
    }

    /// The four sides between two rings: inner, outer, and the two that look at
    /// the water and at the city.
    fn tube(&mut self, low: [P3; 4], high: [P3; 4], leg: f64, seed: u8, solid: bool) {
        for k in 0..4 {
            let j = (k + 1) % 4;
            let (out, look) = match k {
                0 => ([0.0, 0.0, -1.0], PLAIN),
                1 => ([leg, 0.0, 0.0], FACE),
                2 => ([0.0, 0.0, 1.0], PLAIN),
                _ => ([-leg, 0.0, 0.0], PLAIN),
            };
            let measure = |p: P3, q: P3| if k % 2 == 1 { q[2] } else { q[0] - p[0] };
            let from = low[k];
            let u = [
                measure(from, low[k]),
                measure(from, low[j]),
                measure(from, high[j]),
                measure(from, high[k]),
            ];
            self.face(
                [low[k], low[j], high[j], high[k]],
                out,
                u,
                (seed, look),
                solid,
            );
        }
    }

    fn foot(&mut self, leg: f64, seed: u8, low: f64, high: f64) {
        let gate = |y: f64| GATE_M[1] + (GATE_M[2] - GATE_M[1]) * y.max(0.0) / GATE_M[0];
        for side in [-1.0, 1.0] {
            let ring = |y: f64| {
                let (a, b) = (leg * inner(y), leg * outer(y));
                let (c, d) = (side * gate(y), side * eased(DEEP_M, y.max(0.0)) / 2.0);
                [[a, y, c], [b, y, c], [b, y, d], [a, y, d]]
            };
            let (l, h) = (ring(low), ring(high));
            let faces: [([usize; 2], P3, u8); 4] = [
                ([0, 1], [0.0, 0.0, -side], PLAIN),
                ([1, 2], [leg, 0.0, 0.0], FACE),
                ([2, 3], [0.0, 0.0, side], PLAIN),
                ([3, 0], [-leg, 0.0, 0.0], PLAIN),
            ];
            for ([i, j], out, look) in faces {
                let turned = look == FACE || i == 3;
                let u = [l[i], l[j], h[j], h[i]].map(|p| if turned { p[2] } else { p[0] });
                self.face([l[i], l[j], h[j], h[i]], out, u, (seed, look), true);
            }
        }
        // The ceiling of the way through.
        let (a, b, c) = (leg * inner(high), leg * outer(high), gate(high));
        let lid = [[a, high, -c], [b, high, -c], [b, high, c], [a, high, c]];
        let u = lid.map(|p| p[0]);
        self.face(lid, [0.0, -1.0, 0.0], u, (seed, PLAIN), false);
    }

    /// Below each deck, at the waist and between the arms.
    fn beams(&mut self) {
        let [lower, upper] = [DECKS[0].height, DECKS[1].height];
        // The top, how thick it is in the middle and how much more at the legs,
        // and how deep towards the water.
        for (top, thick, haunch, deep) in [
            (lower - 1.3, 2.6, 4.6, 8.0),
            (upper - 1.3, 2.6, 3.6, 6.4),
            (91.5, 9.5, 0.6, 4.4),
            (112.0, 4.2, 4.2, 3.4),
        ] {
            self.beam(top, thick, haunch, deep);
        }
    }

    fn beam(&mut self, top: f64, thick: f64, haunch: f64, deep: f64) {
        let pieces = if self.near { 16 } else { 6 };
        // Into the legs, so that no light comes through.
        let half = inner(top).max(inner(top - thick)) + 0.6;
        let span = inner(top - thick - haunch).max(half) + 0.4;
        let at = |k: usize| {
            let x = -1.0 + 2.0 * k as f64 / pieces as f64;
            let t = x * span;
            // Flat in the middle, round at the ends.
            let round = ((x.abs() - 0.55) / 0.45).max(0.0);
            (t, top - thick - haunch * round * round)
        };
        let d = deep / 2.0;
        for k in 0..pieces {
            let ((a, ya), (b, yb)) = (at(k), at(k + 1));
            for side in [-d, d] {
                let f = [[a, ya, side], [b, yb, side], [b, top, side], [a, top, side]];
                self.face(f, [0.0, 0.0, side], [a, b, b, a], (2, PLAIN), false);
            }
            let under = [[a, ya, -d], [b, yb, -d], [b, yb, d], [a, ya, d]];
            self.face(under, [0.0, -1.0, 0.0], [a, b, b, a], (2, PLAIN), false);
        }
        let lid = [
            [-span, top, -d],
            [span, top, -d],
            [span, top, d],
            [-span, top, d],
        ];
        let u = [-span, span, span, -span];
        self.face(lid, [0.0, 1.0, 0.0], u, (2, PLAIN), false);
    }
}

impl Stay {
    pub fn emit(&self, near: bool, block: &mut BlockBuilder) {
        let way = unit3(minus(self.mast, self.deck));
        let along = |d: f64| -> P3 { std::array::from_fn(|k| self.deck[k] + way[k] * d) };
        let long = scalar(minus(self.mast, self.deck), way);
        if near {
            tube(block, [along(-0.6), along(TUBE_LONG_M)], TUBE_M, way, TUBE);
            let cap = [along(TUBE_LONG_M - 0.1), along(TUBE_LONG_M + 0.9)];
            tube(block, cap, TUBE_M * 1.3, way, CAP);
        }
        // Tight enough to look straight, with a little less than a metre of sag.
        let pieces = if near { 6 } else { 2 };
        let sag = long * long * 1.8e-5;
        let point = |t: f64| {
            let mut p = along(t * long);
            p[1] -= 4.0 * sag * t * (1.0 - t);
            p
        };
        for k in 0..pieces {
            let t = [k, k + 1].map(|k| f64::from(k) / f64::from(pieces));
            let corner = |t: f64, side: f64| Vertex {
                at: point(t),
                normal: way,
                uv: [t, side * SHEATH_M],
                color: YELLOW,
            };
            for tri in quad([
                corner(t[0], -1.0),
                corner(t[1], -1.0),
                corner(t[1], 1.0),
                corner(t[0], 1.0),
            ]) {
                block.draw_as_is(Surface::Wire, tri);
            }
        }
    }
}

/// A round thing between two points, in six sides.
fn tube(block: &mut BlockBuilder, ends: [P3; 2], radius: f64, way: P3, look: u8) {
    const SIDES: usize = 6;
    let level = unit3(times(way, [0.0, 1.0, 0.0]));
    let up = times(level, way);
    let color = paint(2, Trim::Stayed, look, Kind::Landmark);
    let corner = |end: usize, k: usize| {
        let (s, c) = (k as f64 * std::f64::consts::TAU / SIDES as f64).sin_cos();
        let out: P3 = std::array::from_fn(|i| level[i] * c + up[i] * s);
        Vertex {
            at: std::array::from_fn(|i| ends[end][i] + out[i] * radius),
            normal: out,
            uv: [k as f64 * radius, end as f64],
            color,
        }
    };
    for k in 0..SIDES {
        for t in quad([
            corner(0, k),
            corner(0, k + 1),
            corner(1, k + 1),
            corner(1, k),
        ]) {
            block.draw(Surface::Trim, t);
        }
    }
}

/// Whether a point of the plan is inside one of the feet.
pub fn stands_on(p: P2) -> bool {
    let from = sub(p, MAST);
    let (t, n) = (dot(from, SPREAD).abs(), cross(from, SPREAD).abs());
    n < DEEP_M[0] / 2.0 + 0.5 && t > inner(0.0) - 0.5 && t < outer(0.0) + 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mast_has_the_measures_of_the_real_one() {
        assert!((outer(0.0) * 2.0 - 76.0).abs() < 0.01);
        assert!((outer(TALL_M) * 2.0 - 35.4).abs() < 0.01);
        assert!((eased(DEEP_M, 0.0) - 12.9).abs() < 0.01);
        // The legs never touch, and the waist is where they come closest.
        let gap = |y: f64| inner(y);
        assert!(gap(WAIST_M) > 0.8);
        assert!((0..=138).all(|y| gap(f64::from(y)) >= gap(WAIST_M) - 0.6));
    }
}
