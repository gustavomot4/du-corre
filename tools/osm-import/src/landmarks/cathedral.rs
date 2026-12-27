//! Catedral da Sé, stone by stone: two towers of 92 m, a front with a deep
//! portal and a rose of twelve petals, five bays of flying buttresses, the
//! transept, the dome and its four turrets. Length, width and height as
//! published; the parts measured on photographs that were only looked at. Sources
//! in docs/mapa.md.
//!
//! In the frame of the landmark: x to the right as seen from the square, z away
//! from it and y up from the pavement, metres. The church is the same on both
//! sides of its axis.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::{Model, P3, cross3, dot3, minus, unit3};
use crate::dressing::Trim;
use crate::geo::{P2, add, dist, lerp, mul, right, sub, unit};
use crate::mesh::quad;

/// Middle of the church across, and the floor inside.
const AXIS: f64 = 23.05;
const FLOOR: f64 = 3.0;
/// How much narrower a window is at each step in.
const JAMB: f64 = 0.27;
/// The towers: how far from the axis they start and end, and how deep they are.
const TOWER: P2 = [5.1, 17.85];
const TOWER_DEEP: f64 = 12.75;
/// The pillars at their corners.
const PIER: f64 = 3.2;
/// The two ledges of the front.
const MIDDLE: f64 = 18.1;
const LEDGE: f64 = 31.5;
/// Half of the high nave and of the whole church.
const NAVE: f64 = 13.5;
const AISLE: f64 = 20.4;
const HALF: f64 = 23.0;
const EAVES: f64 = 30.0;
const RIDGE: f64 = 39.0;
const AISLE_TOP: f64 = 17.6;
/// The arms of the cross, and where the end behind the altar starts to turn.
const ARMS: P2 = [48.3, 59.3];
const CHOIR: f64 = 90.5;
const CROSSING: f64 = 53.85;
/// Round the dome.
const DRUM: f64 = 14.0;
const DOME: P2 = [48.1, 64.4];

/// `detail` of `Trim::Tracery`: what is drawn between the stones of a window. UV
/// counts halves of its width, from the middle of where its arch springs.
#[derive(Clone, Copy)]
#[repr(u8)]
enum Lace {
    /// Two lancets under a wheel.
    Pair = 0,
    /// Four of them, for the tall ones of the towers.
    Four = 1,
    /// Leaded panes and a wheel, in the belfries.
    Leaded = 2,
    /// The rose of the front, from -1 to 1.
    Rose = 3,
    /// A rose over lancets, at the ends of the arms.
    Great = 4,
    /// Circles of glass round the relief over the doors.
    Tympanum = 5,
    Doors = 6,
    /// One pointed pane.
    Lancet = 7,
    /// Round openings one after the other, seen through.
    Parapet = 8,
    /// Slender arches side by side on a wall.
    Arcade = 9,
}

/// A wall seen from outside: where `u` = 0 is, the way `u` grows and the way out.
#[derive(Clone, Copy)]
struct Place {
    o: P2,
    u: P2,
    n: P2,
}

impl Place {
    /// Through two points, from left to right for who looks at it.
    fn between(a: P2, b: P2) -> (Self, f64) {
        let u = unit(sub(b, a));
        // In the frame z goes away from who looks at the front.
        let place = Self {
            o: a,
            u,
            n: [u[1], -u[0]],
        };
        (place, dist(a, b))
    }

    fn at(&self, u: f64, y: f64, out: f64) -> P3 {
        let p = add(self.o, add(mul(self.u, u), mul(self.n, out)));
        [p[0], y, p[1]]
    }

    fn moved(self, u: f64, out: f64) -> Self {
        let p = self.at(u, 0.0, out);
        Self {
            o: [p[0], p[2]],
            ..self
        }
    }

    fn out(&self) -> P3 {
        [self.n[0], 0.0, self.n[1]]
    }
}

/// A window with a pointed head: its middle, half of its width, its foot and where
/// the arch springs.
#[derive(Clone, Copy)]
struct Window {
    u: f64,
    half: f64,
    y: P2,
    deep: f64,
    lace: Lace,
}

impl Window {
    /// The head, from the left spring to the right one: an arch of two arcs, each
    /// round the foot of the other.
    fn head(&self, grown: f64, steps: usize) -> Vec<P2> {
        let r = 2.0 * self.half + grown;
        let turn = (self.half / r).acos();
        let left = (0..=steps).map(|k| {
            let a = turn * k as f64 / steps as f64;
            [self.u + self.half - r * a.cos(), self.y[1] + r * a.sin()]
        });
        let left: Vec<P2> = left.collect();
        let mut all = left.clone();
        all.extend(
            left.iter()
                .rev()
                .skip(1)
                .map(|p| [2.0 * self.u - p[0], p[1]]),
        );
        all
    }
}

impl Model<'_> {
    fn stone(&self) -> [u8; 4] {
        self.trim(Trim::Ashlar, 0)
    }

    /// Stone in the shade of a hole, 1 a little and 2 deep in it.
    fn shade(&self, deep: u8) -> [u8; 4] {
        self.trim(Trim::Ashlar, if deep == 0 { 0 } else { deep + 1 })
    }

    /// `face` whose UV keeps the height above the pavement when it leans, for the lamps
    /// of the night.
    fn shell(&mut self, points: &[P3], toward: P3, color: [u8; 4]) {
        let n = unit3(cross3(
            minus(points[1], points[0]),
            minus(points[2], points[0]),
        ));
        let n = if dot3(n, toward) < 0.0 {
            n.map(|v| -v)
        } else {
            n
        };
        let along = unit3([n[2], 0.0, -n[0]]);
        let v: Vec<_> = points
            .iter()
            .map(|p| self.vertex(*p, n, [dot3(*p, along), p[1]], color))
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(Surface::Trim, [v[0], v[k], v[k + 1]]);
        }
    }

    fn arc_steps(&self) -> usize {
        if self.near { 7 } else { 2 }
    }

    /// A piece of flat wall by its corners.
    fn slabs(&mut self, p: Place, corners: &[P2], out: f64) {
        let v: Vec<P3> = corners.iter().map(|c| p.at(c[0], c[1], out)).collect();
        let color = self.stone();
        self.face(Surface::Trim, &v, p.out(), color);
    }

    fn sheet(&mut self, p: Place, u: P2, y: P2, out: f64) {
        self.slabs(
            p,
            &[[u[0], y[0]], [u[1], y[0]], [u[1], y[1]], [u[0], y[1]]],
            out,
        );
    }

    /// The glass of a window, or what is carved in its place.
    fn lace(&mut self, p: Place, w: Window, out: f64) {
        let color = self.trim(Trim::Tracery, w.lace as u8);
        let uv = |c: P2| [(c[0] - w.u) / w.half, (c[1] - w.y[1]) / w.half];
        let mut rim = vec![[w.u + w.half, w.y[0]], [w.u - w.half, w.y[0]]];
        rim.extend(w.head(0.0, self.arc_steps()));
        let v: Vec<_> = rim
            .iter()
            .map(|c| self.vertex(p.at(c[0], c[1], out), p.out(), uv(*c), color))
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(Surface::Trim, [v[0], v[k], v[k + 1]]);
        }
    }

    /// A round picture on a wall: UV from -1 to 1.
    fn disc(&mut self, p: Place, c: P2, r: f64, out: f64, lace: Lace) {
        let color = self.trim(Trim::Tracery, lace as u8);
        let sides = if self.near { 28 } else { 8 };
        let at = |k: usize| {
            let (s, c) = (TAU * k as f64 / sides as f64).sin_cos();
            [c, s]
        };
        let corner = |m: &Self, d: P2| {
            let v = p.at(c[0] + r * d[0], c[1] + r * d[1], out);
            m.vertex(v, p.out(), d, color)
        };
        for k in 0..sides {
            let t = [
                corner(self, [0.0; 2]),
                corner(self, at(k)),
                corner(self, at(k + 1)),
            ];
            self.block.draw(Surface::Trim, t);
        }
    }

    /// A ring of stone round a circle, `wide` across and `out` thick.
    fn ring(&mut self, p: Place, c: P2, r: P2, out: P2) {
        if !self.near {
            return;
        }
        let sides = 28;
        let color = self.stone();
        let at = |k: usize, r: f64, o: f64| {
            let (s, cs) = (TAU * k as f64 / sides as f64).sin_cos();
            (p.at(c[0] + r * cs, c[1] + r * s, o), [cs, s])
        };
        for k in 0..sides {
            let face = [(k, r[0]), (k + 1, r[0]), (k + 1, r[1]), (k, r[1])]
                .map(|(k, r)| at(k, r, out[1]).0);
            self.face(Surface::Trim, &face, p.out(), color);
            for (r, way) in [(r[0], -1.0), (r[1], 1.0)] {
                let (_, d) = at(k, r, 0.0);
                let toward = p.at(d[0] * way, d[1] * way, 0.0);
                let toward = [toward[0] - p.o[0], toward[1], toward[2] - p.o[1]];
                let edge = [(k, out[0]), (k + 1, out[0]), (k + 1, out[1]), (k, out[1])]
                    .map(|(k, o)| at(k, r, o).0);
                self.face(Surface::Trim, &edge, toward, color);
            }
        }
    }

    /// A wall with one window in it, as deep as the wall is thick. From afar only
    /// the picture of the window, a hand in front of the wall.
    fn pierced(&mut self, p: Place, u: P2, y: P2, w: Window) {
        if !self.near {
            self.sheet(p, u, y, 0.0);
            self.lace(p, w, 0.06);
            return;
        }
        // The hole is wider outside: it narrows in steps down to the glass.
        let steps = if w.deep > 0.6 { 3 } else { 2 };
        let cut = |k: usize| Window {
            half: w.half + JAMB * (steps - k) as f64,
            y: [w.y[0] - JAMB * 0.5 * (steps - k) as f64, w.y[1]],
            ..w
        };
        let mouth = cut(0);
        let (l, r) = (w.u - mouth.half, w.u + mouth.half);
        if l > u[0] {
            self.sheet(p, [u[0], l], y, 0.0);
        }
        if r < u[1] {
            self.sheet(p, [r, u[1]], y, 0.0);
        }
        if mouth.y[0] > y[0] {
            self.sheet(p, [l, r], [y[0], mouth.y[0]], 0.0);
        }
        for e in mouth.head(0.0, self.arc_steps()).windows(2) {
            self.slabs(p, &[e[0], e[1], [e[1][0], y[1]], [e[0][0], y[1]]], 0.0);
        }
        self.lace(p, w, -w.deep);
        let rim = |w: &Window, steps: usize| {
            let mut v = vec![[w.u - w.half, w.y[0]]];
            v.extend(w.head(0.0, steps));
            v.extend([[w.u + w.half, w.y[0]], [w.u - w.half, w.y[0]]]);
            v
        };
        let middle = [w.u, f64::midpoint(w.y[0], w.y[1])];
        for k in 0..steps {
            let (a, b) = (
                rim(&cut(k), self.arc_steps()),
                rim(&cut(k + 1), self.arc_steps()),
            );
            let at = |k: usize| -w.deep * k as f64 / steps as f64;
            let color = self.shade(if k == 0 { 1 } else { 2 });
            for (e, f) in a.windows(2).zip(b.windows(2)) {
                let toward = sub(middle, lerp(e[0], e[1], 0.5));
                let toward = [p.u[0] * toward[0], toward[1], p.u[1] * toward[0]];
                let side = [
                    (e[0], at(k)),
                    (e[1], at(k)),
                    (e[1], at(k + 1)),
                    (e[0], at(k + 1)),
                ]
                .map(|(c, out)| p.at(c[0], c[1], out));
                self.face(Surface::Trim, &side, toward, color);
                let ring = [e[0], e[1], f[1], f[0]].map(|c| p.at(c[0], c[1], at(k + 1)));
                self.face(Surface::Trim, &ring, p.out(), color);
            }
        }
        self.hood(p, mouth, [0.0, 0.24], 0.16);
    }

    /// A moulding that follows the head of a window, from and to these many metres
    /// off its edge.
    fn hood(&mut self, p: Place, w: Window, off: P2, out: f64) {
        let steps = self.arc_steps();
        let (inner, outer) = (w.head(off[0], steps), w.head(off[1], steps));
        let color = self.stone();
        for (a, b) in inner.windows(2).zip(outer.windows(2)) {
            self.slabs(p, &[a[0], a[1], b[1], b[0]], out);
            let up = sub(lerp(b[0], b[1], 0.5), [w.u, w.y[1]]);
            for (e, way) in [(b, 1.0), (a, -1.0)] {
                let edge = [
                    p.at(e[0][0], e[0][1], 0.0),
                    p.at(e[1][0], e[1][1], 0.0),
                    p.at(e[1][0], e[1][1], out),
                    p.at(e[0][0], e[0][1], out),
                ];
                let toward = [p.u[0] * up[0] * way, up[1] * way, p.u[1] * up[0] * way];
                self.face(Surface::Trim, &edge, toward, color);
            }
        }
    }

    /// A box on a wall: along it, up, and out of it.
    fn block_on(&mut self, p: Place, u: P2, y: P2, out: P2) {
        let color = self.stone();
        let c = |u: f64, y: f64, o: f64| p.at(u, y, o);
        let side = [p.u[0], 0.0, p.u[1]];
        let faces = [
            (
                [
                    c(u[0], y[0], out[1]),
                    c(u[1], y[0], out[1]),
                    c(u[1], y[1], out[1]),
                    c(u[0], y[1], out[1]),
                ],
                p.out(),
            ),
            (
                [
                    c(u[0], y[0], out[0]),
                    c(u[0], y[0], out[1]),
                    c(u[0], y[1], out[1]),
                    c(u[0], y[1], out[0]),
                ],
                side.map(|v| -v),
            ),
            (
                [
                    c(u[1], y[0], out[0]),
                    c(u[1], y[0], out[1]),
                    c(u[1], y[1], out[1]),
                    c(u[1], y[1], out[0]),
                ],
                side,
            ),
            (
                [
                    c(u[0], y[1], out[0]),
                    c(u[1], y[1], out[0]),
                    c(u[1], y[1], out[1]),
                    c(u[0], y[1], out[1]),
                ],
                [0.0, 1.0, 0.0],
            ),
            (
                [
                    c(u[0], y[0], out[0]),
                    c(u[1], y[0], out[0]),
                    c(u[1], y[0], out[1]),
                    c(u[0], y[0], out[1]),
                ],
                [0.0, -1.0, 0.0],
            ),
        ];
        for (k, (face, toward)) in faces.into_iter().enumerate() {
            if k < 4 || y[0] > 2.0 {
                self.face(Surface::Trim, &face, toward, color);
            }
        }
    }

    /// A triangle that stands on a wall, with its own thickness.
    fn gable(&mut self, p: Place, u: P2, y: P2, out: P2) {
        let color = self.stone();
        let m = f64::midpoint(u[0], u[1]);
        let c = [[u[0], y[0]], [u[1], y[0]], [m, y[1]]];
        self.slabs(p, &c, out[1]);
        if !self.near {
            return;
        }
        for (a, b, way) in [(c[0], c[2], -1.0), (c[1], c[2], 1.0)] {
            let slope = [
                p.at(a[0], a[1], out[0]),
                p.at(b[0], b[1], out[0]),
                p.at(b[0], b[1], out[1]),
                p.at(a[0], a[1], out[1]),
            ];
            self.face(
                Surface::Trim,
                &slope,
                [p.u[0] * way, 1.0, p.u[1] * way],
                color,
            );
        }
    }

    /// The stone flower on top of things.
    fn finial(&mut self, c: P2, y: f64, tall: f64) {
        if !self.near {
            return;
        }
        let stone = self.stone();
        let r = tall * 0.055;
        let stem = [
            [r * 1.6, y - 0.1],
            [r, y + tall * 0.25],
            [r * 2.6, y + tall * 0.32],
            [r, y + tall * 0.42],
            [r * 0.9, y + tall * 0.9],
            [0.01, y + tall],
        ];
        self.lathe(c, &stem, 5, stone);
        let (a, b) = (y + tall * 0.6, y + tall * 0.72);
        let w = tall * 0.2;
        self.cuboid([c[0] - w, c[0] + w], [a, b], [c[1] - r, c[1] + r], stone);
        self.cuboid([c[0] - r, c[0] + r], [a, b], [c[1] - w, c[1] + w], stone);
    }

    /// A little house of stone for a saint, and the needle over it.
    fn pinnacle(&mut self, c: P2, r: f64, y: P2) {
        let stone = self.stone();
        let tall = y[1] - y[0];
        let level = |s: f64| y[0] + tall * s;
        if !self.near {
            let shape = [[r, y[0]], [r * 0.85, level(0.4)], [0.05, y[1]]];
            self.lathe(c, &shape, 4, stone);
            return;
        }
        let half = |k: f64| ([c[0] - r * k, c[0] + r * k], [c[1] - r * k, c[1] + r * k]);
        let (x, z) = half(1.0);
        self.cuboid(x, [y[0], level(0.03)], z, stone);
        // Four posts, and someone between them.
        let d = r * 0.8;
        for (dx, dz) in [(-d, -d), (d, -d), (d, d), (-d, d)] {
            let at = [c[0] + dx, c[1] + dz];
            self.lathe(
                at,
                &[[r * 0.17, level(0.03)], [r * 0.17, level(0.22)]],
                6,
                stone,
            );
        }
        self.figure(c, level(0.03), tall * 0.165, [0.0, -1.0]);
        // Under four gables, a shaft with four more and the needle.
        for (k, low, high, top) in [(1.0, 0.22, 0.27, 0.36), (0.62, 0.36, 0.52, 0.60)] {
            let (x, z) = half(k);
            self.cuboid(x, [level(low), level(high)], z, stone);
            let corners = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
            for n in 0..4 {
                let (p, wide) = Place::between(corners[n], corners[(n + 1) % 4]);
                self.gable(
                    p,
                    [0.0, wide],
                    [level(high), level(top)],
                    [-wide * 0.5, 0.05],
                );
            }
            for q in corners {
                let foot = level(high) - 0.1;
                let spike = [
                    [r * 0.13, foot],
                    [r * 0.11, level(top)],
                    [0.01, level(top + 0.06)],
                ];
                self.lathe(q, &spike, 4, stone);
            }
        }
        let needle = [
            [r * 0.5, level(0.52)],
            [r * 0.34, level(0.66)],
            [r * 0.24, level(0.8)],
            [0.05, level(0.95)],
        ];
        self.lathe(c, &needle, 8, stone);
        self.finial(c, level(0.93), tall * 0.07);
    }

    /// Someone in a long robe, arms folded, who looks along `n`.
    fn figure(&mut self, c: P2, y: f64, tall: f64, n: P2) {
        let stone = self.shade(1);
        let u = right(n);
        let part = |m: &mut Self, side: f64, out: f64, shape: &[P2], sides: usize| {
            let at = add(c, add(mul(u, side * tall), mul(n, out * tall)));
            let shape: Vec<P2> = shape
                .iter()
                .map(|[r, h]| [r * tall, y + h * tall])
                .collect();
            m.lathe(at, &shape, sides, stone);
        };
        part(
            self,
            0.0,
            0.0,
            &[
                [0.14, 0.0],
                [0.15, 0.05],
                [0.105, 0.4],
                [0.11, 0.62],
                [0.1, 0.78],
                [0.04, 0.84],
            ],
            8,
        );
        for way in [-1.0, 1.0] {
            // The cloak that falls from each shoulder, and the forearm.
            part(
                self,
                way * 0.1,
                -0.01,
                &[
                    [0.03, 0.12],
                    [0.07, 0.3],
                    [0.075, 0.7],
                    [0.06, 0.79],
                    [0.01, 0.83],
                ],
                6,
            );
            part(
                self,
                way * 0.05,
                0.1,
                &[[0.01, 0.52], [0.045, 0.55], [0.045, 0.62], [0.01, 0.65]],
                5,
            );
        }
        let head = [
            [0.035, 0.83],
            [0.058, 0.88],
            [0.062, 0.92],
            [0.05, 0.965],
            [0.01, 0.99],
        ];
        part(self, 0.0, 0.015, &head, 7);
    }

    /// Someone on a bracket, in a pointed niche on a wall.
    fn niche(&mut self, p: Place, u: f64, y: P2) {
        let tall = y[1] - y[0];
        let half = tall * 0.17;
        let w = Window {
            u,
            half,
            y: [y[0] + tall * 0.2, y[0] + tall * 0.7],
            deep: 0.0,
            lace: Lace::Lancet,
        };
        // Its back is only dark, with three small arches over the head.
        let dark = self.shade(2);
        let mut back = vec![[u + half, w.y[0]], [u - half, w.y[0]]];
        back.extend(w.head(0.0, self.arc_steps()));
        let back: Vec<P3> = back.iter().map(|c| p.at(c[0], c[1], 0.03)).collect();
        self.face(Surface::Trim, &back, p.out(), dark);
        self.hood(p, w, [0.0, 0.17], 0.42);
        self.hood(p, w, [0.17, 0.36], 0.22);
        for way in [-1.0, 1.0] {
            let a = u + way * (half + 0.09);
            self.block_on(p, [a - 0.09, a + 0.09], [w.y[0], w.y[1]], [0.0, 0.42]);
            self.block_on(
                p,
                [a + way * 0.18 - 0.09, a + way * 0.18 + 0.09],
                [y[0] + 0.4, w.y[1]],
                [0.0, 0.22],
            );
        }
        let foot = p.at(u, 0.0, 0.42);
        let foot = [foot[0], foot[2]];
        let stone = self.stone();
        let bracket = [
            [0.06, y[0]],
            [0.3, y[0] + tall * 0.07],
            [0.3, y[0] + tall * 0.12],
            [0.62, y[0] + tall * 0.19],
            [0.62, w.y[0]],
            [0.01, w.y[0]],
        ];
        self.lathe(foot, &bracket, 8, stone);
        self.figure(foot, w.y[0], tall * 0.6, p.n);
    }

    /// Mouldings round a flat outline, given from left to right as seen from
    /// outside. Each row sticks out this much between two heights.
    fn courses(&mut self, rim: &[P2], closed: bool, rows: &[(f64, P2)]) {
        let n = rim.len();
        for (out, y) in rows {
            for k in 0..if closed { n } else { n - 1 } {
                let (p, wide) = Place::between(rim[k], rim[(k + 1) % n]);
                self.block_on(p, [-*out, wide + *out], *y, [-0.3, *out]);
            }
        }
    }

    /// One tower. `way` is the side of the axis it stands on.
    fn tower(&mut self, way: f64) {
        let x = |v: f64| AXIS + way * v;
        let (a, b) = (x(TOWER[0]).min(x(TOWER[1])), x(TOWER[0]).max(x(TOWER[1])));
        let rim = [[a, 0.0], [b, 0.0], [b, TOWER_DEEP], [a, TOWER_DEEP]];
        for k in 0..4 {
            // Nothing is seen of the side against the nave.
            if k == 2 {
                continue;
            }
            let (p, wide) = Place::between(rim[k], rim[(k + 1) % 4]);
            let inner = (k == 1) == (way < 0.0) && k != 0;
            let (l, r) = (PIER, wide - PIER);
            let back = p.moved(0.0, -0.8);
            let middle = wide / 2.0;
            for (y, w) in [
                (
                    [-3.0, MIDDLE],
                    Window {
                        u: middle,
                        half: 1.5,
                        y: [8.6, 13.6],
                        deep: 0.7,
                        lace: Lace::Pair,
                    },
                ),
                (
                    [MIDDLE, LEDGE],
                    Window {
                        u: middle,
                        half: 1.45,
                        y: [19.8, 27.0],
                        deep: 0.7,
                        lace: Lace::Four,
                    },
                ),
            ] {
                if inner {
                    self.sheet(back, [l, r], y, 0.0);
                } else {
                    self.pierced(back, [l, r], y, w);
                }
                // One pier from foot to top from afar.
                let y = match (self.near, y[0] < 0.0) {
                    (true, _) => y,
                    (false, true) => [y[0], LEDGE],
                    (false, false) => continue,
                };
                for (from, to) in [(0.0, l), (r, wide)] {
                    self.block_on(p, [from, to], y, [-0.85, 0.0]);
                }
            }
            if !inner && self.near {
                self.block_on(back, [l, r], [7.75, 8.1], [0.0, 0.3]);
                for u in [l / 2.0, wide - l / 2.0] {
                    self.niche(p, u, [9.9, 16.6]);
                    // Three blind arches under a gable on the piers above.
                    self.gable(p, [u - 0.95, u + 0.95], [26.2, 28.6], [0.0, 0.18]);
                    for s in [-0.95, 0.95] {
                        self.block_on(p, [u + s - 0.09, u + s + 0.09], [18.9, 27.0], [0.0, 0.2]);
                        self.gable(p, [u + s - 0.3, u + s + 0.3], [27.0, 28.1], [0.0, 0.2]);
                    }
                }
            }
        }
        let bands: &[(f64, P2)] = if self.near {
            &[
                (0.35, [-3.0, 2.6]),
                (0.2, [2.6, 3.0]),
                (0.75, [MIDDLE - 0.3, MIDDLE + 0.12]),
                (0.45, [MIDDLE - 0.55, MIDDLE - 0.3]),
                (0.2, [MIDDLE - 0.8, MIDDLE - 0.55]),
                (0.95, [LEDGE, LEDGE + 0.45]),
                (0.6, [LEDGE - 0.35, LEDGE]),
                (0.28, [LEDGE - 0.75, LEDGE - 0.35]),
            ]
        } else {
            &[
                (0.4, [MIDDLE - 0.35, MIDDLE + 0.12]),
                (0.6, [LEDGE - 0.2, LEDGE + 0.45]),
            ]
        };
        self.courses(&rim, true, bands);
        let c = [f64::midpoint(a, b), TOWER_DEEP / 2.0];
        let stone = self.stone();
        self.cuboid([a, b], [LEDGE, LEDGE + 0.45], [0.0, TOWER_DEEP], stone);
        self.belfry(c);
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let d = TOWER_DEEP / 2.0 - 1.45;
            self.pinnacle([c[0] + sx * d, c[1] + sz * d], 1.3, [LEDGE + 0.4, 51.6]);
        }
    }

    /// The eight sides with their open windows, and the copper spire.
    fn belfry(&mut self, c: P2) {
        const FLAT: f64 = 5.15;
        const HEAD: f64 = 58.3;
        let foot = LEDGE + 0.4;
        let corner = |k: usize, r: f64| {
            let a = (k as f64 - 0.5) * PI / 4.0 - PI / 2.0;
            let r = r / (PI / 8.0).cos();
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        };
        let rim: Vec<P2> = (0..8).map(|k| corner(k, FLAT)).collect();
        for k in 0..8 {
            let (p, wide) = Place::between(rim[k], rim[(k + 1) % 8]);
            let m = wide / 2.0;
            // The blind arcade below, then the tall opening.
            self.sheet(p, [0.0, wide], [foot, 38.0], 0.0);
            let color = self.trim(Trim::Tracery, Lace::Arcade as u8);
            let v = [
                (0.25, 32.9),
                (wide - 0.25, 32.9),
                (wide - 0.25, 37.2),
                (0.25, 37.2),
            ]
            .map(|(u, y)| self.vertex(p.at(u, y, 0.05), p.out(), [u, y - 32.9], color));
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
            let w = Window {
                u: m,
                half: 1.05,
                y: [38.9, 52.7],
                deep: 0.55,
                lace: Lace::Leaded,
            };
            self.pierced(p, [0.0, wide], [38.0, HEAD], w);
            self.gable(p, [-0.12, wide + 0.12], [HEAD, 62.9], [-0.55, 0.0]);
            if self.near {
                self.disc(p, [m, 57.0], 0.95, 0.07, Lace::Rose);
                self.ring(p, [m, 57.0], [0.92, 1.2], [0.0, 0.16]);
                // The needle-shaped gable that stands in each window.
                self.spandrel(p, m, 1.12, [38.6, 45.8]);
                self.block_on(p, [0.0, wide], [38.0, 38.35], [0.0, 0.25]);
                let top = p.at(m, 0.0, -0.25);
                self.finial([top[0], top[2]], 62.7, 3.4);
            }
        }
        if self.near {
            // Slender shafts on the corners, up to where the gables start.
            let stone = self.stone();
            for k in 0..8 {
                let at = corner(k, FLAT + 0.05);
                self.lathe(
                    at,
                    &[[0.24, 38.0], [0.24, HEAD + 0.4], [0.02, 60.6]],
                    6,
                    stone,
                );
            }
        }
        let copper = self.trim(Trim::Copper, 0);
        let sides = 8;
        // Turned so that its flats look the same way as the belfry's.
        self.spire(c, &[[4.75, 57.6], [1.28, 79.4]], sides, copper);
        let collar = [
            [1.5, 79.4],
            [1.5, 79.8],
            [1.05, 80.1],
            [0.42, 86.0],
            [0.75, 86.3],
            [0.75, 86.7],
            [0.24, 87.0],
        ];
        if self.near {
            self.spire(c, &collar, sides, copper);
        } else {
            self.spire(c, &[[1.5, 79.4], [0.3, 87.0]], 4, copper);
        }
        let r = 0.2;
        for (x, y, z) in [
            (r, [87.0, 92.0], r),
            (1.25, [89.4, 89.9], r),
            (r, [89.4, 89.9], 1.25),
        ] {
            self.cuboid([c[0] - x, c[0] + x], y, [c[1] - z, c[1] + z], copper);
        }
        if self.near {
            for (y, r) in [(81.6, 0.95), (83.2, 0.78), (84.8, 0.6)] {
                for k in 0..4 {
                    let a = f64::from(k) * PI / 2.0 + PI / 4.0;
                    let at = [c[0] + r * a.cos(), c[1] + r * a.sin()];
                    self.lathe(
                        at,
                        &[[0.03, y - 0.2], [0.17, y], [0.02, y + 0.25]],
                        4,
                        copper,
                    );
                }
            }
        }
    }

    /// `lathe` with flat sides that look straight ahead, and one shade for each.
    fn spire(&mut self, c: P2, profile: &[P2], sides: usize, color: [u8; 4]) {
        let at = |k: usize, r: f64| {
            let a = (k as f64 - 0.5) * TAU / sides as f64 - PI / 2.0;
            let r = r / (PI / sides as f64).cos();
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        };
        for w in profile.windows(2) {
            for k in 0..sides {
                let corners =
                    [(k, w[0]), (k + 1, w[0]), (k + 1, w[1]), (k, w[1])].map(|(k, [r, y])| {
                        let p = at(k, r);
                        [p[0], y, p[1]]
                    });
                let m = lerp(at(k, 1.0), at(k + 1, 1.0), 0.5);
                let toward = [m[0] - c[0], 0.2, m[1] - c[1]];
                self.shell(&corners, toward, color);
            }
        }
    }

    /// Two leaning stones that meet over a small arch, inside a window.
    fn spandrel(&mut self, p: Place, u: f64, half: f64, y: P2) {
        for way in [-1.0, 1.0] {
            let v = [
                [u + way * half, y[0]],
                [u + way * (half - 0.3), y[0]],
                [u, y[1] - 1.0],
                [u, y[1]],
            ];
            self.slabs(p, &v, -0.12);
            let color = self.stone();
            for (a, b, s) in [(v[1], v[2], -1.0), (v[0], v[3], 1.0)] {
                let side = [
                    p.at(a[0], a[1], -0.12),
                    p.at(b[0], b[1], -0.12),
                    p.at(b[0], b[1], -0.7),
                    p.at(a[0], a[1], -0.7),
                ];
                let toward = [p.u[0] * way * s, 0.3 * s, p.u[1] * way * s];
                self.face(Surface::Trim, &side, toward, color);
            }
        }
    }

    /// Between the towers: the portal, the gallery, the rose and the gable.
    fn front(&mut self) {
        let half = TOWER[0];
        let (p, wide) = Place::between([AXIS - half, 0.9], [AXIS + half, 0.9]);
        let m = wide / 2.0;
        // Arches one inside the other, down to the doors.
        const RINGS: usize = 6;
        let mouth = Window {
            u: m,
            half: 4.75,
            y: [FLOOR, 9.2],
            deep: 0.0,
            lace: Lace::Doors,
        };
        let inner = Window {
            half: 2.95,
            ..mouth
        };
        let steps = self.arc_steps() + 2;
        let head = mouth.head(0.0, steps);
        for e in head.windows(2) {
            self.slabs(p, &[e[0], e[1], [e[1][0], MIDDLE], [e[0][0], MIDDLE]], 0.0);
        }
        for (a, b) in [(0.0, m - mouth.half), (m + mouth.half, wide)] {
            self.sheet(p, [a, b], [0.0, MIDDLE], 0.0);
        }
        let rings = if self.near { RINGS } else { 1 };
        let stone = self.stone();
        let deep = 3.3;
        for k in 0..rings {
            let t = |k: usize| k as f64 / rings as f64;
            let shape = |t: f64| Window {
                half: mouth.half + (inner.half - mouth.half) * t,
                ..mouth
            };
            let (a, b) = (shape(t(k)), shape(t(k + 1)));
            let (z0, z1) = (-deep * t(k), -deep * t(k + 1));
            let outline = |w: &Window| {
                let mut v = vec![[w.u - w.half, FLOOR]];
                v.extend(w.head(0.0, steps));
                v.push([w.u + w.half, FLOOR]);
                v
            };
            let (oa, ob) = (outline(&a), outline(&b));
            for (e, f) in oa.windows(2).zip(ob.windows(2)) {
                // The soffit of the outer one, then the face of the next.
                let toward = sub([m, 8.0], lerp(e[0], e[1], 0.5));
                let toward = [p.u[0] * toward[0], toward[1], p.u[1] * toward[0]];
                let soffit = [
                    p.at(e[0][0], e[0][1], z0),
                    p.at(e[1][0], e[1][1], z0),
                    p.at(e[1][0], e[1][1], z1),
                    p.at(e[0][0], e[0][1], z1),
                ];
                let dark = self.shade(if k < 2 { 1 } else { 2 });
                self.face(Surface::Trim, &soffit, toward, dark);
                let ring = [e[0], e[1], f[1], f[0]].map(|c| p.at(c[0], c[1], z1));
                self.face(Surface::Trim, &ring, p.out(), dark);
            }
            if self.near {
                // A shaft in each angle, and every other one with someone on it.
                for way in [-1.0, 1.0] {
                    let q = p.at(m + way * (b.half + 0.16), 0.0, z1 + 0.18);
                    let at = [q[0], q[2]];
                    let top = if k % 2 == 0 { 5.6 } else { 9.3 };
                    self.lathe(
                        at,
                        &[
                            [0.24, FLOOR],
                            [0.24, FLOOR + 0.5],
                            [0.13, FLOOR + 0.6],
                            [0.13, top - 0.3],
                            [0.25, top],
                        ],
                        6,
                        stone,
                    );
                    if k % 2 == 0 {
                        self.figure(at, 5.6, 2.3, p.n);
                        self.lathe(at, &[[0.28, 8.3], [0.26, 8.9], [0.05, 9.7]], 6, stone);
                    }
                }
                self.hood(p.moved(0.0, z1), b, [0.05, 0.17], 0.09);
            }
        }
        // The doors, under a lintel, and the circles of glass over them.
        self.lace(
            p,
            Window {
                y: [8.6, 9.2],
                lace: Lace::Tympanum,
                ..inner
            },
            -deep,
        );
        let color = self.trim(Trim::Tracery, Lace::Doors as u8);
        let v = [
            (m - inner.half, FLOOR),
            (m + inner.half, FLOOR),
            (m + inner.half, 8.6),
            (m - inner.half, 8.6),
        ]
        .map(|(u, y)| {
            let uv = [(u - m) / inner.half, (y - FLOOR) / (8.6 - FLOOR)];
            self.vertex(p.at(u, y, -deep - 0.12), p.out(), uv, color)
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
        if self.near {
            self.block_on(
                p,
                [m - inner.half, m + inner.half],
                [8.35, 8.75],
                [-deep - 0.2, -deep + 0.25],
            );
            for u in [m - 1.05, m + 1.05] {
                self.block_on(
                    p,
                    [u - 0.14, u + 0.14],
                    [FLOOR, 8.4],
                    [-deep - 0.2, -deep + 0.2],
                );
            }
            // The wall over the arch is all slender ribs.
            for k in 0..15 {
                let u = 0.35 + f64::from(k) * (wide - 0.7) / 14.0;
                let off = (u - m).abs().min(mouth.half);
                let r = 2.0 * mouth.half;
                let arch = mouth.y[1] + (r * r - (off + mouth.half).powi(2)).max(0.0).sqrt();
                if arch + 0.7 < 17.0 {
                    self.block_on(p, [u - 0.07, u + 0.07], [arch + 0.7, 17.2], [0.0, 0.12]);
                }
            }
            self.hood(p, mouth, [0.0, 0.35], 0.2);
            // The cross over the doors.
            for (u, y) in [([-0.11, 0.11], [9.0, 11.6]), ([-0.75, 0.75], [10.6, 10.82])] {
                self.block_on(p, u.map(|u| m + u), y, [-deep, -deep + 0.2]);
            }
        }
        self.gallery(p, wide);
        // The rose, in a wall that goes up to a point.
        let back = p.moved(0.0, -0.35);
        let (rose, r) = ([m, 27.2], 3.25);
        self.sheet(back, [0.0, wide], [MIDDLE + 1.6, 33.4], 0.0);
        let dark = self.shade(2);
        let low = [
            [0.0, MIDDLE],
            [wide, MIDDLE],
            [wide, MIDDLE + 1.6],
            [0.0, MIDDLE + 1.6],
        ];
        let low = low.map(|c| back.at(c[0], c[1], 0.0));
        self.face(Surface::Trim, &low, p.out(), dark);
        self.slabs(back, &[[0.0, 33.4], [wide, 33.4], [m, 42.8]], 0.0);
        self.disc(back, rose, r, 0.06, Lace::Rose);
        self.ring(back, rose, [r, r + 0.35], [0.0, 0.55]);
        if self.near {
            self.ring(back, rose, [r + 0.35, r + 0.9], [0.0, 0.3]);
            for u in [m - 3.45, m + 3.45] {
                self.lace(
                    back,
                    Window {
                        u,
                        half: 0.42,
                        y: [20.2, 21.8],
                        deep: 0.0,
                        lace: Lace::Lancet,
                    },
                    0.05,
                );
            }
            for k in 0..11 {
                let u = 0.5 + f64::from(k) * (wide - 1.0) / 10.0;
                let top = 42.8 - (u - m).abs() * (42.8 - 33.4) / m - 0.8;
                let off = (u - m).abs();
                let low = if off < 4.1 {
                    27.2 + (4.15_f64.powi(2) - off * off).sqrt()
                } else {
                    21.5
                };
                self.block_on(back, [u - 0.07, u + 0.07], [low, top], [0.0, 0.13]);
            }
        }
        for way in [-1.0, 1.0] {
            self.coping(back, [m + way * m, 33.0], [m, 42.8], 0.45);
        }
        let top = back.at(m, 0.0, 0.0);
        self.finial([top[0], top[2]], 43.4, 2.6);
    }

    /// The stones that cover the slope of a gable, from its foot to its top.
    fn coping(&mut self, p: Place, a: P2, b: P2, out: f64) {
        const TALL: f64 = 0.75;
        let stone = self.stone();
        let way = (a[0] - b[0]).signum();
        let lift = |c: P2, y: f64, out: f64| p.at(c[0], c[1] + y, out);
        let front = [
            lift(a, 0.0, out),
            lift(a, TALL, out),
            lift(b, TALL, out),
            lift(b, 0.0, out),
        ];
        self.face(Surface::Trim, &front, p.out(), stone);
        for (y, up) in [(TALL, 1.0), (0.0, -1.0)] {
            if self.near || up > 0.0 {
                let side = [
                    lift(a, y, out),
                    lift(b, y, out),
                    lift(b, y, -0.6),
                    lift(a, y, -0.6),
                ];
                let toward = [p.u[0] * way * up, up, p.u[1] * way * up];
                self.face(Surface::Trim, &side, toward, stone);
            }
        }
    }

    /// The balcony over the portal.
    fn gallery(&mut self, p: Place, wide: f64) {
        self.block_on(p, [0.0, wide], [MIDDLE - 0.3, MIDDLE + 0.2], [-0.4, 0.55]);
        self.parapet(
            p.moved(0.0, 0.42),
            [0.0, wide],
            [MIDDLE + 0.2, MIDDLE + 1.5],
        );
    }

    /// Stone one sees through, with a rail.
    fn parapet(&mut self, p: Place, u: P2, y: P2) {
        let color = self.trim(Trim::Tracery, Lace::Parapet as u8);
        for way in [1.0, -1.0] {
            let n = p.out().map(|v| v * way);
            let v = [(u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1])].map(|(a, h)| {
                self.vertex(
                    p.at(a, h, way * 0.02),
                    n,
                    [a, (h - y[0]) / (y[1] - y[0])],
                    color,
                )
            });
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        if self.near {
            self.block_on(p, u, [y[1] - 0.05, y[1] + 0.12], [-0.12, 0.12]);
        }
    }

    /// One bay of a long side: the aisle, its pier, the arch that flies over it and
    /// the high wall. From `a` to `b` on the line of the nave, left to right.
    fn bay(&mut self, a: P2, b: P2, last: bool) {
        let (high, wide) = Place::between(a, b);
        let out = AISLE - NAVE;
        let m = wide / 2.0;
        let low = high.moved(0.0, out);
        let window = Window {
            u: m,
            half: 1.15,
            y: [5.6, 12.6],
            deep: 0.5,
            lace: Lace::Pair,
        };
        self.pierced(low, [0.0, wide], [-3.0, AISLE_TOP], window);
        let light = Window {
            u: m,
            half: 1.15,
            y: [22.4, 26.0],
            deep: 0.45,
            lace: Lace::Pair,
        };
        self.pierced(high, [0.0, wide], [AISLE_TOP, EAVES], light);
        // The roof of the aisle, and the gutter of the nave with its parapet.
        let slate = self.trim(Trim::Copper, 0);
        let lean = [
            low.at(0.0, AISLE_TOP, 0.2),
            low.at(wide, AISLE_TOP, 0.2),
            high.at(wide, 21.4, 0.0),
            high.at(0.0, 21.4, 0.0),
        ];
        self.shell(&lean, [high.n[0], 1.0, high.n[1]], slate);
        if self.near {
            self.block_on(high, [0.0, wide], [EAVES - 0.5, EAVES + 0.1], [-0.4, 0.45]);
        }
        self.parapet(
            high.moved(0.0, 0.3),
            [0.0, wide],
            [EAVES + 0.1, EAVES + 1.25],
        );
        if self.near {
            self.block_on(
                low,
                [0.0, wide],
                [AISLE_TOP - 0.4, AISLE_TOP + 0.1],
                [-0.3, 0.35],
            );
            self.block_on(low, [0.0, wide], [-3.0, 2.4], [0.0, 0.3]);
            self.block_on(low, [m - 1.4, m + 1.4], [5.2, 5.6], [0.0, 0.25]);
            // A small gable of copper in front of the roof.
            let crest = [
                high.at(m - 1.5, EAVES + 0.1, 0.1),
                high.at(m + 1.5, EAVES + 0.1, 0.1),
                high.at(m, EAVES + 3.0, 0.1),
            ];
            self.shell(&crest, high.out(), slate);
            for way in [-1.0, 1.0] {
                let slope = [
                    high.at(m + way * 1.5, EAVES + 0.1, 0.1),
                    high.at(m, EAVES + 3.0, 0.1),
                    high.at(m, EAVES + 3.0, -4.0),
                ];
                self.shell(&slope, [high.u[0] * way, 1.0, high.u[1] * way], slate);
            }
        }
        for u in if last { vec![0.0, wide] } else { vec![0.0] } {
            self.pier(high.moved(u, 0.0), out);
        }
    }

    /// What holds the high wall up.
    fn pier(&mut self, p: Place, out: f64) {
        let deep = HALF - AISLE;
        self.block_on(p, [-0.75, 0.75], [-3.0, AISLE_TOP], [out, out + deep]);
        if self.near {
            self.block_on(
                p,
                [-0.62, 0.62],
                [AISLE_TOP, 20.2],
                [out + 0.3, out + deep - 0.25],
            );
            self.block_on(p, [-0.95, 0.95], [-3.0, 3.2], [out, out + deep + 0.35]);
            self.block_on(p, [-0.85, 0.85], [11.6, 12.0], [out, out + deep + 0.12]);
            // Its top is two small gables side by side.
            for o in [out + 0.3, out + 1.35] {
                let side = Place {
                    o: p.o,
                    u: p.n,
                    n: mul(p.u, -1.0),
                };
                self.gable(side, [o, o + 1.0], [20.2, 21.5], [-0.62, 0.62]);
                let far = Place {
                    o: p.o,
                    u: p.n,
                    n: p.u,
                };
                self.slabs(far, &[[o, 20.2], [o + 1.0, 20.2], [o + 0.5, 21.5]], 0.62);
            }
        }
        // The arch: a straight back and a round belly, 0.9 m thick.
        let steps = if self.near { 7 } else { 1 };
        let stone = self.stone();
        let from = [out + 0.5, 19.4];
        let to = [0.0, 27.8];
        let back = |t: f64| lerp(from, to, t);
        let belly = |t: f64| {
            let q = back(t);
            [
                q[0],
                q[1] - 1.0 - 1.9 * (1.0 - (1.0 - t).powi(2)).max(0.0).sqrt() * t,
            ]
        };
        for k in 0..steps {
            let (a, b) = (k as f64 / steps as f64, (k + 1) as f64 / steps as f64);
            let ring = [back(a), back(b), belly(b), belly(a)];
            for way in [-1.0, 1.0] {
                let v = ring.map(|[o, y]| p.at(way * 0.45, y, o));
                self.face(Surface::Trim, &v, [p.u[0] * way, 0.0, p.u[1] * way], stone);
            }
            for (c, d, up) in [(back(a), back(b), 1.0), (belly(a), belly(b), -1.0)] {
                let v = [
                    p.at(-0.45, c[1], c[0]),
                    p.at(0.45, c[1], c[0]),
                    p.at(0.45, d[1], d[0]),
                    p.at(-0.45, d[1], d[0]),
                ];
                self.face(Surface::Trim, &v, [0.0, up, 0.0], stone);
            }
        }
    }

    /// The arm of the cross on one side.
    fn arm(&mut self, way: f64) {
        let x = AXIS + way * HALF;
        let (a, b) = ([x, ARMS[0]], [x, ARMS[1]]);
        let (p, wide) = if way > 0.0 {
            Place::between(a, b)
        } else {
            Place::between(b, a)
        };
        let m = wide / 2.0;
        let great = Window {
            u: m,
            half: 3.0,
            y: [8.4, 20.6],
            deep: 0.9,
            lace: Lace::Great,
        };
        self.pierced(p, [0.0, wide], [-3.0, EAVES], great);
        self.slabs(p, &[[0.0, EAVES], [wide, EAVES], [m, 41.2]], 0.0);
        self.disc(p, [m, 33.6], 1.25, 0.05, Lace::Rose);
        self.ring(p, [m, 33.6], [1.2, 1.6], [0.0, 0.2]);
        // The two walls that go back to the nave, and two slopes of copper.
        let copper = self.trim(Trim::Copper, 0);
        for (u, s) in [(0.0, -1.0), (wide, 1.0)] {
            let side = [
                p.at(u, -3.0, 0.0),
                p.at(u, EAVES, 0.0),
                p.at(u, EAVES, NAVE - HALF),
                p.at(u, -3.0, NAVE - HALF),
            ];
            let stone = self.stone();
            self.face(Surface::Trim, &side, [p.u[0] * s, 0.0, p.u[1] * s], stone);
            let slope = [
                p.at(u, EAVES, -0.4),
                p.at(m, 41.2, -0.4),
                p.at(m, 41.2, -HALF),
                p.at(u, EAVES, -HALF),
            ];
            self.shell(&slope, [p.u[0] * s, 1.0, p.u[1] * s], copper);
            self.coping(p, [u, EAVES - 0.3], [m, 41.2], 0.4);
            // A tall needle at each corner.
            let q = p.at(u + s * 0.2, 0.0, 0.1);
            let q = [q[0], q[2]];
            self.block_on(p, [u - 0.95, u + 0.95], [-3.0, EAVES], [-0.9, 0.95]);
            self.pinnacle(q, 0.95, [EAVES, 41.0]);
        }
        self.block_on(p, [0.0, wide], [EAVES - 0.45, EAVES], [0.0, 0.35]);
        self.block_on(p, [0.0, wide], [6.9, 7.5], [0.0, 0.35]);
        let top = p.at(m, 0.0, -0.1);
        self.finial([top[0], top[2]], 41.8, 2.8);
        if self.near {
            // The side door.
            let door = Window {
                u: m,
                half: 1.3,
                y: [1.2, 4.0],
                deep: 0.0,
                lace: Lace::Lancet,
            };
            self.lace(p, door, 0.04);
            self.hood(p, door, [0.0, 0.5], 0.4);
            for s in [-1.0, 1.0] {
                let u = m + s * 1.55;
                self.block_on(p, [u - 0.25, u + 0.25], [0.0, 4.0], [0.0, 0.4]);
            }
        }
    }

    /// Eight sides that lean in like a pointed vault, with ribs on the edges, a
    /// blind arch on each and a lantern on top.
    fn dome(&mut self) {
        let c = [AXIS, CROSSING];
        let stone = self.stone();
        let copper = self.trim(Trim::Copper, 0);
        let sides = if self.near { 32 } else { 12 };
        self.lathe(c, &[[DRUM - 0.5, 28.0], [DRUM - 0.5, 42.4]], sides, stone);
        self.lathe(
            c,
            &[
                [DRUM + 0.1, 42.4],
                [DRUM + 0.7, 42.9],
                [DRUM + 0.7, 43.4],
                [DRUM - 0.2, 43.5],
                [DRUM - 0.2, DOME[0]],
            ],
            sides,
            stone,
        );
        // Small arches all round, then a crown of little gables.
        let count = 40;
        let at = |k: f64, r: f64| {
            let a = TAU * k / f64::from(count);
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        };
        for k in 0..count {
            // From left to right for who is outside.
            let (a, b) = (
                at(f64::from(k), DRUM - 0.12),
                at(f64::from(k + 1), DRUM - 0.12),
            );
            let (p, wide) = Place::between(a, b);
            let w = Window {
                u: wide / 2.0,
                half: 0.52,
                y: [44.0, 46.1],
                deep: 0.0,
                lace: Lace::Lancet,
            };
            // Every other one is enough from afar.
            if self.near || k % 2 == 0 {
                self.lace(p, w, 0.05);
            }
            if self.near {
                self.lathe(
                    a,
                    &[[0.24, 43.5], [0.15, 43.8], [0.15, 46.0], [0.3, 46.4]],
                    6,
                    stone,
                );
                if k % 5 < 2 {
                    let (l, r) = if k % 5 == 0 {
                        (0.0, wide * 2.0)
                    } else {
                        (0.0, 0.0)
                    };
                    if r > l {
                        self.gable(p, [l, r], [47.3, 49.6], [-0.3, 0.25]);
                    }
                }
            }
        }
        self.lathe(
            c,
            &[
                [DRUM + 0.1, 47.2],
                [DRUM + 0.35, 47.5],
                [DRUM + 0.35, 48.0],
                [DRUM - 0.6, 48.2],
            ],
            sides,
            stone,
        );

        let rise = DOME[1] - DOME[0];
        let r = DRUM - 0.5;
        // Rounder than a circle at the foot and a little pointed at the top.
        let shape = |t: f64| -> P2 {
            let a = t * PI / 2.0;
            [
                2.35 + (r - 2.35) * a.cos().powf(0.92),
                DOME[0] + rise * a.sin(),
            ]
        };
        let rows = if self.near { 12 } else { 5 };
        let across = if self.near { 4 } else { 2 };
        let bend = |s: f64| {
            // 0 on an edge and 1 on the next: flatter than round.
            let a = (s - 0.5) * PI / 4.0;
            1.0 - 0.45 * (1.0 - (PI / 8.0).cos() / a.cos())
        };
        let point = |side: usize, s: f64, t: f64, grown: f64| -> P3 {
            let a = (side as f64 + s - 0.5) * PI / 4.0;
            let [r, y] = shape(t);
            let r = r * bend(s) + grown;
            [c[0] + r * a.cos(), y, c[1] + r * a.sin()]
        };
        for side in 0..8 {
            for i in 0..rows {
                for j in 0..across {
                    let (t, s) = (
                        (i as f64 / rows as f64, (i + 1) as f64 / rows as f64),
                        (
                            j as f64 / f64::from(across),
                            f64::from(j + 1) / f64::from(across),
                        ),
                    );
                    let corner = |s: f64, t: f64| {
                        let q = point(side, s, t, 0.0);
                        let a = (side as f64 + s - 0.5) * PI / 4.0;
                        let up = (t * PI / 2.0).sin();
                        let flat = (1.0 - up * up).max(0.0).sqrt();
                        let u = (side as f64 + s) * PI / 4.0 * r;
                        self.vertex(q, [a.cos() * flat, up, a.sin() * flat], [u, q[1]], copper)
                    };
                    let v = [
                        corner(f64::from(j) / f64::from(across), t.0),
                        corner(s.1, t.0),
                        corner(s.1, t.1),
                        corner(s.0, t.1),
                    ];
                    for t in quad(v) {
                        self.block.draw(Surface::Trim, t);
                    }
                }
            }
            if self.near {
                self.dome_ribs(side, &point, copper);
            }
        }
        self.lantern(c, copper);
    }

    /// The rib on one edge of the dome and the blind arch of the side after it.
    fn dome_ribs(
        &mut self,
        side: usize,
        point: &dyn Fn(usize, f64, f64, f64) -> P3,
        copper: [u8; 4],
    ) {
        let strip = |m: &mut Self, path: &[(f64, f64)], wide: f64| {
            for w in path.windows(2) {
                let (p, q) = (w[0], w[1]);
                let d = unit([(q.0 - p.0) * 10.0, (q.1 - p.1) * 24.0]);
                let off = [d[1] * wide / 10.0, -d[0] * wide / 24.0];
                let at = |(s, t): (f64, f64), k: f64, g: f64| {
                    point(side, s + off[0] * k, (t + off[1] * k).max(0.0), g)
                };
                let top = [
                    at(p, -1.0, 0.2),
                    at(p, 1.0, 0.2),
                    at(q, 1.0, 0.2),
                    at(q, -1.0, 0.2),
                ];
                let mid = lerp([top[0][0], top[0][2]], [top[2][0], top[2][2]], 0.5);
                let out = [mid[0] - AXIS, 4.0, mid[1] - CROSSING];
                m.shell(&top, out, copper);
                for k in [-1.0, 1.0] {
                    let edge = [at(p, k, 0.0), at(q, k, 0.0), at(q, k, 0.2), at(p, k, 0.2)];
                    let toward = minus(at(p, k, 0.1), at(p, -k, 0.1));
                    m.shell(&edge, toward, copper);
                }
            }
        };
        let rib: Vec<(f64, f64)> = (0..=12).map(|k| (0.0, f64::from(k) / 12.0)).collect();
        strip(self, &rib, 0.22);
        // From near the foot of one rib to a point in the middle, and down again.
        let arch: Vec<(f64, f64)> = (-8..=8)
            .map(|k| {
                let u = f64::from(k) / 8.0;
                (0.5 + 0.34 * u, 0.02 + 0.56 * (1.0 - u.abs().powf(1.8)))
            })
            .collect();
        strip(self, &arch, 0.13);
    }

    fn lantern(&mut self, c: P2, copper: [u8; 4]) {
        let foot = DOME[1] - 0.3;
        let sides = if self.near { 8 } else { 6 };
        self.spire(
            c,
            &[
                [2.7, foot],
                [2.7, foot + 0.6],
                [1.9, foot + 0.7],
                [1.9, foot + 5.0],
            ],
            sides,
            copper,
        );
        self.spire(c, &[[2.3, foot + 5.0], [2.3, foot + 5.4]], sides, copper);
        let cap = [
            [2.1, foot + 5.4],
            [1.95, foot + 6.3],
            [1.35, foot + 7.3],
            [0.4, foot + 7.9],
            [0.12, foot + 8.4],
        ];
        self.lathe(c, &cap, sides, copper);
        self.cross(c, foot + 8.2, 2.4);
        if !self.near {
            return;
        }
        for k in 0..8 {
            let a = f64::from(k) * PI / 4.0;
            let post = [
                c[0] + 2.35 * (a + PI / 8.0).cos(),
                c[1] + 2.35 * (a + PI / 8.0).sin(),
            ];
            self.lathe(
                post,
                &[[0.16, foot + 0.5], [0.16, foot + 5.2], [0.02, foot + 7.0]],
                5,
                copper,
            );
            let n = [a.cos(), a.sin()];
            let u = right(n);
            let p = Place {
                o: sub(add(c, mul(n, 1.93)), mul(u, 0.8)),
                u,
                n,
            };
            let w = Window {
                u: 0.8,
                half: 0.5,
                y: [foot + 1.1, foot + 3.5],
                deep: 0.0,
                lace: Lace::Lancet,
            };
            self.lace(p, w, 0.04);
        }
    }

    /// The four turrets round the drum.
    fn turret(&mut self, c: P2) {
        let stone = self.stone();
        let copper = self.trim(Trim::Copper, 0);
        const R: f64 = 2.15;
        let corner = |k: usize, r: f64| {
            let a = (k as f64 - 0.5) * PI / 4.0 - PI / 2.0;
            let r = r / (PI / 8.0).cos();
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        };
        for (grown, y, light) in [
            (0.25, [28.0, 42.6], [34.0, 38.6]),
            (0.0, [42.6, 49.4], [44.4, 47.4]),
        ] {
            for k in 0..8 {
                let (p, wide) = Place::between(corner(k, R + grown), corner(k + 1, R + grown));
                self.sheet(p, [0.0, wide], y, 0.0);
                let w = Window {
                    u: wide / 2.0,
                    half: 0.42,
                    y: light,
                    deep: 0.0,
                    lace: Lace::Lancet,
                };
                if self.near || grown == 0.0 {
                    self.lace(p, w, 0.04);
                }
                if grown == 0.0 {
                    self.gable(p, [-0.05, wide + 0.05], [49.4, 52.2], [-0.4, 0.05]);
                    if self.near && k % 2 == 0 {
                        let top = p.at(wide / 2.0, 0.0, -0.2);
                        self.finial([top[0], top[2]], 52.0, 1.6);
                    }
                }
            }
        }
        if self.near {
            let ledge = [
                [R + 0.3, 42.6],
                [R + 0.75, 42.9],
                [R + 0.75, 43.3],
                [R, 43.4],
            ];
            self.spire(c, &ledge, 8, stone);
        }
        self.spire(c, &[[R - 0.25, 49.2], [0.12, 60.4]], 8, copper);
        self.finial(c, 60.0, 2.2);
    }

    /// Steps in front and round the corners, three metres up.
    fn great_steps(&mut self) {
        const COUNT: usize = 17;
        let stone = self.trim(Trim::Ashlar, 1);
        let count = if self.near { COUNT } else { 3 };
        for k in 0..count {
            let t = (k as f64 + 1.0) / count as f64;
            let out = 0.4 * COUNT as f64 * (1.0 - t) + 1.2;
            let y = [-1.0, FLOOR * t];
            let x = [AXIS - TOWER[1] - out + 1.0, AXIS + TOWER[1] + out - 1.0];
            self.cuboid(x, y, [-out, 5.0], stone);
        }
    }

    /// All of it. Its own walls are the ones that stop the cars.
    pub(super) fn cathedral(&mut self) {
        self.great_steps();
        for way in [-1.0, 1.0] {
            self.tower(way);
            self.arm(way);
            // The aisles end beside the towers.
            let end = [AXIS + way * (TOWER[1] - 0.1), AXIS + way * HALF].map(|x| [x, TOWER_DEEP]);
            let (p, wide) = if way > 0.0 {
                Place::between(end[0], end[1])
            } else {
                Place::between(end[1], end[0])
            };
            self.sheet(p, [0.0, wide], [-3.0, AISLE_TOP + 0.1], 0.0);
            // Five bays on each side of the crossing.
            for (from, to) in
                [([TOWER_DEEP, ARMS[0] - 0.9]), ([ARMS[1] + 0.9, CHOIR])].map(|[a, b]| (a, b))
            {
                let step = (to - from) / 5.0;
                for k in 0..5 {
                    let z = |k: usize| from + step * k as f64;
                    let x = AXIS + way * NAVE;
                    let (a, b) = ([x, z(k)], [x, z(k + 1)]);
                    if way > 0.0 {
                        self.bay(a, b, k == 4 && to < CHOIR);
                    } else {
                        self.bay(b, a, k == 0);
                    }
                }
            }
        }
        // Behind the altar: five sides of a round end.
        let c = [AXIS, CHOIR];
        const TURNS: usize = 5;
        let round = |k: usize| {
            let a = PI * k as f64 / TURNS as f64;
            [c[0] + NAVE * a.cos(), c[1] + NAVE * a.sin()]
        };
        for k in 0..TURNS {
            self.apse_bay(c, round(k), round(k + 1));
        }
        self.front();
        self.roofs(&(0..=TURNS).map(round).collect::<Vec<_>>());
        self.dome();
        for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            self.turret([AXIS + sx * 11.2, CROSSING + sz * 11.2]);
        }
        if self.near {
            self.church_walls();
        }
    }

    /// One side of the round end: its aisle is wider than its high wall.
    fn apse_bay(&mut self, c: P2, a: P2, b: P2) {
        let (high, wide) = Place::between(a, b);
        let grown = AISLE / NAVE;
        let far = |p: P2| add(c, mul(sub(p, c), grown));
        let (low, long) = Place::between(far(a), far(b));
        let light = Window {
            u: wide / 2.0,
            half: 1.15,
            y: [22.4, 26.0],
            deep: 0.45,
            lace: Lace::Pair,
        };
        self.pierced(high, [0.0, wide], [AISLE_TOP, EAVES], light);
        let window = Window {
            u: long / 2.0,
            half: 1.3,
            y: [5.6, 12.4],
            deep: 0.5,
            lace: Lace::Pair,
        };
        self.pierced(low, [0.0, long], [-3.0, AISLE_TOP], window);
        let copper = self.trim(Trim::Copper, 0);
        let lean = [
            low.at(0.0, AISLE_TOP, 0.0),
            low.at(long, AISLE_TOP, 0.0),
            high.at(wide, 21.4, 0.0),
            high.at(0.0, 21.4, 0.0),
        ];
        self.shell(&lean, [high.n[0], 1.0, high.n[1]], copper);
        if self.near {
            self.block_on(high, [0.0, wide], [EAVES - 0.5, EAVES + 0.1], [-0.4, 0.45]);
        }
        self.parapet(
            high.moved(0.0, 0.3),
            [0.0, wide],
            [EAVES + 0.1, EAVES + 1.25],
        );
        if self.near {
            self.block_on(
                low,
                [0.0, long],
                [AISLE_TOP - 0.4, AISLE_TOP + 0.1],
                [-0.3, 0.35],
            );
        }
        // The piers look straight away from the altar.
        let n = unit(sub(b, c));
        let p = Place {
            o: b,
            u: right(n),
            n,
        };
        let p = Place {
            u: mul(p.u, -1.0),
            ..p
        };
        self.pier(p, AISLE - NAVE);
    }

    /// The nave and the choir under two slopes, and the hip over the round end.
    fn roofs(&mut self, round: &[P2]) {
        let copper = self.trim(Trim::Copper, 0);
        for (z0, z1) in [(1.2, ARMS[0]), (ARMS[1], CHOIR)] {
            for way in [-1.0, 1.0] {
                let slope = [
                    [AXIS + way * NAVE, EAVES, z0],
                    [AXIS + way * NAVE, EAVES, z1],
                    [AXIS, RIDGE, z1],
                    [AXIS, RIDGE, z0],
                ];
                self.shell(&slope, [way, 1.0, 0.0], copper);
            }
        }
        for w in round.windows(2) {
            let m = lerp(w[0], w[1], 0.5);
            let hip = [
                [w[0][0], EAVES, w[0][1]],
                [w[1][0], EAVES, w[1][1]],
                [AXIS, RIDGE, CHOIR],
            ];
            self.shell(&hip, [m[0] - AXIS, 3.0, m[1] - CHOIR], copper);
        }
    }

    /// What a car hits: the walls, the piers and the steps as a slope.
    fn church_walls(&mut self) {
        let mut rim = vec![
            [AXIS + TOWER[1], 0.0],
            [AXIS + TOWER[1], TOWER_DEEP],
            [AXIS + HALF, TOWER_DEEP],
            [AXIS + HALF, CHOIR],
        ];
        rim.extend((1..5).map(|k| {
            let a = PI * f64::from(k) / 10.0;
            [AXIS + HALF * a.cos(), CHOIR + HALF * a.sin()]
        }));
        rim.push([AXIS, CHOIR + HALF]);
        let mirrored: Vec<P2> = rim
            .iter()
            .rev()
            .skip(1)
            .map(|p| [2.0 * AXIS - p[0], p[1]])
            .collect();
        rim.extend(mirrored);
        let n = rim.len();
        for k in 0..n {
            let (p, wide) = Place::between(rim[k], rim[(k + 1) % n]);
            let corner = |u: f64, y: f64| self.vertex(p.at(u, y, 0.0), p.out(), [0.0; 2], [0; 4]);
            let v = [
                corner(0.0, -3.0),
                corner(wide, -3.0),
                corner(wide, 30.0),
                corner(0.0, 30.0),
            ];
            for t in quad(v) {
                self.block.collide(Surface::Facade, t);
            }
        }
        let far = 7.0;
        let (l, r) = (AXIS - TOWER[1], AXIS + TOWER[1]);
        let slopes: [([P3; 4], P3); 3] = [
            (
                [
                    [l - far, 0.0, -far],
                    [r + far, 0.0, -far],
                    [r, FLOOR, 0.0],
                    [l, FLOOR, 0.0],
                ],
                [0.0, 1.0, -0.4],
            ),
            (
                [
                    [l - far, 0.0, -far],
                    [l, FLOOR, 0.0],
                    [l, FLOOR, 5.0],
                    [l - far, 0.0, 5.0],
                ],
                [-0.4, 1.0, 0.0],
            ),
            (
                [
                    [r + far, 0.0, -far],
                    [r, FLOOR, 0.0],
                    [r, FLOOR, 5.0],
                    [r + far, 0.0, 5.0],
                ],
                [0.4, 1.0, 0.0],
            ),
        ];
        for (corners, n) in slopes {
            let v = corners.map(|p| self.vertex(p, n, [0.0; 2], [0; 4]));
            for t in quad(v) {
                self.block.collide(Surface::Concrete, t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::dot;

    const WINDOW: Window = Window {
        u: 4.0,
        half: 1.5,
        y: [2.0, 6.0],
        deep: 0.5,
        lace: Lace::Pair,
    };

    #[test]
    fn a_pointed_arch_meets_in_the_middle() {
        let head = WINDOW.head(0.0, 6);
        assert_eq!(head.len(), 13);
        let top = head[6];
        assert!((top[0] - WINDOW.u).abs() < 1e-9);
        assert!((top[1] - WINDOW.y[1] - 1.5 * 3.0_f64.sqrt()).abs() < 1e-9);
        for (p, x) in [(head[0], 2.5), (head[12], 5.5)] {
            assert!(dist(p, [x, WINDOW.y[1]]) < 1e-9);
        }
        for (a, b) in head.iter().zip(head.iter().rev()) {
            assert!((a[0] + b[0] - 2.0 * WINDOW.u).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
        }
    }

    #[test]
    fn a_wall_faces_away_from_the_church() {
        // The front, from left to right for who stands in the square.
        let (front, wide) = Place::between([0.0, 0.0], [10.0, 0.0]);
        assert!((wide - 10.0).abs() < 1e-9);
        assert!(dot(front.n, [0.0, -1.0]) > 0.999);
        let p = front.at(2.0, 3.0, 1.0);
        assert!(dist([p[0], p[2]], [2.0, -1.0]) < 1e-9 && (p[1] - 3.0).abs() < 1e-9);
    }
}
