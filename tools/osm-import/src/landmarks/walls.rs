//! Pieces that stand on a flat wall of an old building, seen from outside:
//! sheets of stone, mouldings, windows with stepped sides, gables and statues.
//! Shared by the landmarks that are built whole.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::{Model, P3, cross3, dot3, minus, unit3};
use crate::dressing::Trim;
use crate::geo::{P2, add, dist, lerp, mul, right, sub, unit};
use crate::mesh::quad;

/// How much narrower a window is at each step in.
pub(super) const JAMB: f64 = 0.27;
/// From this `detail` of `Trim::Ashlar` on it is a coat over the wall, not a stone.
const FIRST_COAT: u8 = 21;

/// `detail` of `Trim::Tracery`: what is drawn between the stones of a window. UV
/// counts halves of its width, from the middle of where its arch springs.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum Lace {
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
    /// Wood and coloured glass under a round arch, two metres and a half wide.
    Salon = 10,
    /// An iron gate with scrolls, under a round arch.
    Gate = 11,
    /// The way through for the carriages, with glass in its arch.
    Porch = 12,
    /// Two leaves and a small light over them, under a straight lintel.
    Sash = 13,
    /// A round window.
    Eye = 14,
    /// A shield in a wreath, all of stone.
    Crest = 15,
    /// White bars and small panes, as the colony had them, under a straight lintel.
    Sashes = 16,
    /// A door of blue planks.
    Planks = 17,
    /// A door of dark wood, carved in panels.
    Panels = 18,
    /// Blue shutters under a round arch.
    Shutters = 19,
    /// Dark panes and pale bars under a round arch.
    Panes = 20,
}

impl Lace {
    /// How far apart the two arcs of the head have their middles, in halves of the
    /// width: 1 for a pointed arch and 0 for a round one. None under a lintel.
    fn arch(self) -> Option<f64> {
        match self {
            Self::Salon | Self::Gate | Self::Porch | Self::Shutters | Self::Panes => Some(0.0),
            Self::Sash | Self::Sashes | Self::Planks | Self::Panels => None,
            _ => Some(1.0),
        }
    }
}

/// A wall seen from outside: where `u` = 0 is, the way `u` grows and the way out.
#[derive(Clone, Copy)]
pub(super) struct Place {
    pub(super) o: P2,
    pub(super) u: P2,
    pub(super) n: P2,
}

impl Place {
    /// Through two points, from left to right for who looks at it.
    pub(super) fn between(a: P2, b: P2) -> (Self, f64) {
        let u = unit(sub(b, a));
        // In the frame z goes away from who looks at the front.
        let place = Self {
            o: a,
            u,
            n: [u[1], -u[0]],
        };
        (place, dist(a, b))
    }

    pub(super) fn at(&self, u: f64, y: f64, out: f64) -> P3 {
        let p = add(self.o, add(mul(self.u, u), mul(self.n, out)));
        [p[0], y, p[1]]
    }

    pub(super) fn moved(self, u: f64, out: f64) -> Self {
        let p = self.at(u, 0.0, out);
        Self {
            o: [p[0], p[2]],
            ..self
        }
    }

    pub(super) fn out(&self) -> P3 {
        [self.n[0], 0.0, self.n[1]]
    }
}

/// A window: its middle, half of its width, its foot and where the arch springs, or
/// its top if it has none.
#[derive(Clone, Copy)]
pub(super) struct Window {
    pub(super) u: f64,
    pub(super) half: f64,
    pub(super) y: P2,
    pub(super) deep: f64,
    pub(super) lace: Lace,
}

impl Window {
    /// The head, from the left spring to the right one: two arcs, or a straight line.
    pub(super) fn head(&self, grown: f64, steps: usize) -> Vec<P2> {
        let Some(apart) = self.lace.arch().map(|a| a * self.half) else {
            let (half, y) = (self.half + grown, self.y[1] + grown);
            return vec![[self.u - half, y], [self.u + half, y]];
        };
        let r = self.half + apart + grown;
        let turn = (apart / r).acos();
        let left = (0..=steps).map(|k| {
            let a = turn * k as f64 / steps as f64;
            [self.u + apart - r * a.cos(), self.y[1] + r * a.sin()]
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
    /// Whatever the pieces are made of now.
    pub(super) fn stone(&self) -> [u8; 4] {
        self.trim(Trim::Ashlar, self.finish)
    }

    /// From here on the pieces are of this: a `detail` of `Trim::Ashlar`.
    pub(super) fn of(&mut self, finish: u8) -> &mut Self {
        self.finish = finish;
        self
    }

    /// A round bar between two points, thinner at one end: an arm, a torch, a pipe.
    pub(super) fn limb(&mut self, a: P3, b: P3, r: P2, sides: usize, color: [u8; 4]) {
        let way = unit3(minus(b, a));
        let side = if way[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = unit3(cross3(way, side));
        let v = cross3(way, u);
        let ring = |c: P3, r: f64, k: usize| {
            let (s, cs) = (TAU * k as f64 / sides as f64).sin_cos();
            let n = [0, 1, 2].map(|i| u[i] * cs + v[i] * s);
            ([0, 1, 2].map(|i| c[i] + n[i] * r), n)
        };
        for k in 0..sides {
            let v = [
                ring(a, r[0], k),
                ring(a, r[0], k + 1),
                ring(b, r[1], k + 1),
                ring(b, r[1], k),
            ]
            .map(|(p, n)| self.vertex(p, n, [k as f64 * 0.1, p[1]], color));
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
    }

    /// Stone in the shade of a hole, 1 a little and 2 deep in it.
    pub(super) fn shade(&self, deep: u8) -> [u8; 4] {
        // Lime and render are the same all through.
        if self.finish >= FIRST_COAT {
            return self.stone();
        }
        self.trim(Trim::Ashlar, if deep == 0 { 0 } else { deep + 1 })
    }

    /// `face` whose UV keeps the height above the pavement when it leans, for the lamps
    /// of the night.
    pub(super) fn shell(&mut self, points: &[P3], toward: P3, color: [u8; 4]) {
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

    pub(super) fn arc_steps(&self) -> usize {
        if self.near { 7 } else { 2 }
    }

    /// A piece of flat wall by its corners.
    pub(super) fn slabs(&mut self, p: Place, corners: &[P2], out: f64) {
        let v: Vec<P3> = corners.iter().map(|c| p.at(c[0], c[1], out)).collect();
        let color = self.stone();
        self.face(Surface::Trim, &v, p.out(), color);
    }

    pub(super) fn sheet(&mut self, p: Place, u: P2, y: P2, out: f64) {
        self.slabs(
            p,
            &[[u[0], y[0]], [u[1], y[0]], [u[1], y[1]], [u[0], y[1]]],
            out,
        );
    }

    /// The glass of a window, or what is carved in its place.
    pub(super) fn lace(&mut self, p: Place, w: Window, out: f64) {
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
    pub(super) fn disc(&mut self, p: Place, c: P2, r: f64, out: f64, lace: Lace) {
        let color = self.trim(Trim::Tracery, lace as u8);
        let sides = if !self.near {
            8
        } else if r > 1.5 {
            28
        } else {
            16
        };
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
    pub(super) fn ring(&mut self, p: Place, c: P2, r: P2, out: P2) {
        if !self.near {
            return;
        }
        let sides = if r[1] > 1.6 { 28 } else { 16 };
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
    pub(super) fn pierced(&mut self, p: Place, u: P2, y: P2, w: Window) {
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
    pub(super) fn hood(&mut self, p: Place, w: Window, off: P2, out: f64) {
        if !self.near {
            return;
        }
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
    pub(super) fn block_on(&mut self, p: Place, u: P2, y: P2, out: P2) {
        if !self.near && (y[1] - y[0]).min(u[1] - u[0]) < 0.75 {
            return;
        }
        // From afar its sides are nothing if it hardly stands out.
        let flat = !self.near && out[1] - out[0] < 1.0;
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
            if (k < 4 || y[0] > 2.0) && !(flat && k > 0) {
                self.face(Surface::Trim, &face, toward, color);
            }
        }
    }

    /// A triangle that stands on a wall, with its own thickness.
    pub(super) fn gable(&mut self, p: Place, u: P2, y: P2, out: P2) {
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

    /// Someone in a long robe, arms folded, who looks along `n`.
    pub(super) fn figure(&mut self, c: P2, y: f64, tall: f64, n: P2) {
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

    /// Mouldings round a flat outline, given from left to right as seen from
    /// outside. Each row sticks out this much between two heights.
    pub(super) fn courses(&mut self, rim: &[P2], closed: bool, rows: &[(f64, P2)]) {
        let n = rim.len();
        for (out, y) in rows {
            for k in 0..if closed { n } else { n - 1 } {
                let (p, wide) = Place::between(rim[k], rim[(k + 1) % n]);
                self.block_on(p, [-*out, wide + *out], *y, [-0.3, *out]);
            }
        }
    }

    /// `lathe` with flat sides that look straight ahead, and one shade for each.
    pub(super) fn spire(&mut self, c: P2, profile: &[P2], sides: usize, color: [u8; 4]) {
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

    /// The stones that cover the slope of a gable, from its foot to its top.
    pub(super) fn coping(&mut self, p: Place, a: P2, b: P2, out: f64) {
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

    /// Stone one sees through, with a rail.
    pub(super) fn parapet(&mut self, p: Place, u: P2, y: P2) {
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
