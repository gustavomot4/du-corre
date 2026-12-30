//! Theatro Municipal, of 1911: steps, a portico with giants of stone, five windows
//! of coloured glass between columns of granite, bronzes on the roof, the round hall
//! under its ribbed cone and the tall house of the stage behind.
//!
//! In the frame of the landmark: x to the right as seen from the square, z away from
//! it and y up from the pavement, metres. Plan from the map, heights from photographs
//! that were only looked at. Sources in docs/mapa.md.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Model, P3};
use crate::dressing::Trim;
use crate::geo::{P2, add, lerp, mul, right, sub, unit};
use crate::ground::KERB_M;
use crate::mesh::quad;
use crate::terrain::Terrain;

/// `detail` of `Trim::Ashlar` for each material of the house.
const SAND: u8 = 0;
const STEP: u8 = 1;
const SHADE: u8 = 2;
const RENDER: u8 = 4;
/// Deep joints between long courses.
const RUSTIC: u8 = 5;
const GRANITE: u8 = 6;
const BRONZE: u8 = 7;
/// Garlands, shields and capitals.
const CARVED: u8 = 8;
/// Letters cut in the frieze.
const CUT: u8 = 9;
const SKYLIGHT: u8 = 10;
const LEAD: u8 = 11;
/// Smooth stone, for people.
const FIGURE: u8 = 12;

/// Middle of the house across, and the floor at the top of the steps.
const AXIS: f64 = 27.35;
const FLOOR: f64 = 2.2;
/// The balcony, its rail and the ledge under the roof.
const BALCONY: f64 = 9.4;
const RAIL: f64 = 1.0;
const FRIEZE: f64 = 17.3;
const LEDGE: f64 = 19.4;
const ROOF: f64 = 20.45;
const PARAPET: f64 = 21.5;
/// Half of the front between its two ends, the middle of each end and its half.
const MIDDLE: f64 = 8.4;
const END: P2 = [12.55, 4.15];
/// Half of the front, and of the whole house behind it.
const FRONT: f64 = 16.7;
const HALF: f64 = 22.05;
/// Where the sides start, and the back.
const SIDE: f64 = 11.2;
const BACK: f64 = 88.0;
/// The porches for the carriages: their half, their front and their roof.
const PORCH: f64 = 27.2;
const PORCH_FRONT: f64 = 4.7;
const PORCH_ROOF: f64 = 8.9;
/// The hall: its middle, its radius, and the levels of its roof.
const HALL: P2 = [AXIS, 43.1];
const ROUND: f64 = 15.6;
const DRUM: f64 = 27.2;
const CONE: P2 = [30.3, 35.6];
/// The house of the stage.
const STAGE: P2 = [54.6, 80.2];
const WIDE: f64 = 16.1;
const EAVES: f64 = 29.8;
const RIDGE: f64 = 38.0;

/// The steps: how deep and tall each is, and where the top one ends.
const TREAD: f64 = 0.35;
const RISE: f64 = 0.17;
const TOP: f64 = -0.7;

fn steps_down(low: f64) -> usize {
    ((FLOOR - low) / RISE).ceil().max(13.0) as usize
}

impl Model<'_> {
    /// A wall cut in equal bays, each with the same window.
    fn bays(&mut self, p: Place, [from, to]: P2, count: usize, y: P2, w: Window) {
        let step = (to - from) / count as f64;
        for k in 0..count {
            let a = from + step * k as f64;
            let w = Window {
                u: a + step / 2.0,
                ..w
            };
            if self.near && matches!(w.lace, Lace::Sash) {
                self.plain_window(p, [a, a + step], y, w);
            } else {
                self.pierced(p, [a, a + step], y, w);
            }
        }
    }

    /// `pierced` with one straight step under a lintel: there are hundreds of them.
    pub(super) fn plain_window(&mut self, p: Place, [from, to]: P2, y: P2, w: Window) {
        let (l, r) = (w.u - w.half, w.u + w.half);
        for (u, y) in [
            ([from, l], y),
            ([r, to], y),
            ([l, r], [y[0], w.y[0]]),
            ([l, r], [w.y[1], y[1]]),
        ] {
            self.sheet(p, u, y, 0.0);
        }
        self.lace(p, w, -w.deep);
        let shade = self.shade(SHADE - 1);
        let side = [p.u[0], 0.0, p.u[1]];
        for (a, b, toward) in [
            ([l, w.y[0]], [l, w.y[1]], side),
            ([r, w.y[0]], [r, w.y[1]], side.map(|v| -v)),
            ([l, w.y[1]], [r, w.y[1]], [0.0, -1.0, 0.0]),
            ([l, w.y[0]], [r, w.y[0]], [0.0, 1.0, 0.0]),
        ] {
            let v =
                [(a, 0.0), (b, 0.0), (b, -w.deep), (a, -w.deep)].map(|(c, o)| p.at(c[0], c[1], o));
            self.face(Surface::Trim, &v, toward, shade);
        }
    }

    /// A rail on fat little posts, between two heights.
    fn rail(&mut self, p: Place, [from, to]: P2, y: f64) {
        self.of(SAND);
        if !self.near {
            self.sheet(p, [from, to], [y, y + RAIL], 0.0);
            return;
        }
        self.block_on(p, [from, to], [y, y + 0.16], [-0.17, 0.17]);
        self.block_on(p, [from, to], [y + RAIL - 0.16, y + RAIL], [-0.19, 0.19]);
        let stone = self.stone();
        let count = ((to - from) / 0.46).floor().max(1.0);
        for k in 0..count as usize {
            let c = p.at(from + (to - from) * (k as f64 + 0.5) / count, 0.0, 0.0);
            let shape = [
                [0.06, y + 0.14],
                [0.125, y + 0.34],
                [0.05, y + 0.62],
                [0.09, y + 0.86],
            ];
            self.lathe([c[0], c[2]], &shape, 5, stone);
        }
    }

    /// `rail` with a square post at each end and at every `u` between.
    fn balcony(&mut self, p: Place, posts: &[f64], y: f64) {
        for w in posts.windows(2) {
            self.rail(p, [w[0] + 0.3, w[1] - 0.3], y);
        }
        for u in if self.near { posts } else { &[] } {
            self.of(SAND);
            self.block_on(p, [u - 0.32, u + 0.32], [y, y + RAIL + 0.04], [-0.26, 0.26]);
        }
    }

    /// The rail of the roof where no one gets close: its posts are only drawn.
    fn parade(&mut self, p: Place, u: P2, y: f64) {
        self.of(SAND);
        if !self.near {
            self.sheet(p, u, [y, y + RAIL], 0.0);
            return;
        }
        let (a, b) = (p.at(u[0], 0.0, 0.0), p.at(u[1], 0.0, 0.0));
        self.balustrade([a[0], a[2]], [b[0], b[2]], y);
        let count = ((u[1] - u[0]) / 4.5).round().max(1.0);
        for k in 0..=count as usize {
            let c = u[0] + (u[1] - u[0]) * k as f64 / count;
            self.block_on(p, [c - 0.3, c + 0.3], [y, y + RAIL + 0.04], [-0.24, 0.24]);
        }
    }

    /// A ledge with a row of brackets under it. `u` is the wall, `out` how far it goes.
    pub(super) fn cornice(&mut self, p: Place, u: P2, y: P2, out: f64) {
        self.bracketed(p, u, y, out, 0.72);
    }

    fn bracketed(&mut self, p: Place, u: P2, y: P2, out: f64, step: f64) {
        self.of(SAND);
        let tall = y[1] - y[0];
        if !self.near {
            self.sheet(p, u, y, out * 0.7);
            return;
        }
        self.block_on(p, u, [y[0], y[0] + tall * 0.3], [-0.2, out * 0.35]);
        self.block_on(p, u, [y[0] + tall * 0.6, y[1]], [-0.2, out]);
        self.block_on(
            p,
            u,
            [y[0] + tall * 0.3, y[0] + tall * 0.6],
            [-0.2, out * 0.42],
        );
        let count = ((u[1] - u[0]) / step).round().max(1.0);
        for k in 0..count as usize {
            let c = u[0] + (u[1] - u[0]) * (k as f64 + 0.5) / count;
            let half = step * 0.2;
            self.block_on(
                p,
                [c - half, c + half],
                [y[0] + tall * 0.32, y[0] + tall * 0.62],
                [0.0, out * 0.85],
            );
        }
    }

    /// Letters cut in the stone, `tall` metres high, round `u`.
    pub(super) fn carved(&mut self, p: Place, text: &str, u: f64, y: f64, tall: f64) {
        self.of(CUT);
        self.letters(p, text, u, y, tall);
    }

    /// The same of whatever the pieces are made of now.
    pub(super) fn letters(&mut self, p: Place, text: &str, u: f64, y: f64, tall: f64) {
        if !self.near {
            return;
        }
        const GAP: f64 = 0.42;
        let width = |c: char| glyph(c).0;
        let whole: f64 = text.chars().map(|c| width(c) + GAP).sum::<f64>() - GAP;
        let mut at = u - whole * tall / 2.0;
        for c in text.chars() {
            let (wide, strokes) = glyph(c);
            for s in strokes {
                let point = |v: P2| [at + v[0] * tall, y + v[1] * tall];
                let (a, b) = (point(s[0]), point(s[1]));
                let d = mul(unit(sub(b, a)), tall * 0.045);
                let n = right(d);
                let (a, b) = (sub(a, d), add(b, d));
                self.slabs(p, &[sub(a, n), sub(b, n), add(b, n), add(a, n)], 0.0);
            }
            at += (wide + GAP) * tall;
        }
    }

    /// Someone of bronze, or of stone, who stands and looks along `n`. `arms` are the
    /// two hands, across, up and out, in parts of the height, from the left as seen.
    pub(super) fn muse(&mut self, c: P2, y: f64, tall: f64, n: P2, arms: [P3; 2]) {
        let color = self.stone();
        if !self.near {
            self.lathe(c, &[[tall * 0.15, y], [0.05, y + tall * 1.1]], 3, color);
            return;
        }
        let u = right(n);
        let at = |a: f64, h: f64, o: f64| {
            let p = add(c, add(mul(u, a * tall), mul(n, o * tall)));
            [p[0], y + h * tall, p[1]]
        };
        let r = |a: f64, b: f64| [a * tall, b * tall];
        // The gown, one leg forward, the bust, the neck and the head.
        let gown = [
            [0.13, 0.0],
            [0.135, 0.06],
            [0.1, 0.3],
            [0.105, 0.48],
            [0.075, 0.58],
            [0.095, 0.72],
            [0.085, 0.79],
            [0.03, 0.83],
        ];
        self.lathe(c, &gown.map(|[r, h]| [r * tall, y + h * tall]), 9, color);
        self.limb(
            at(0.05, 0.05, 0.09),
            at(0.03, 0.46, 0.04),
            r(0.055, 0.075),
            6,
            color,
        );
        self.limb(
            at(-0.09, 0.02, -0.02),
            at(-0.06, 0.5, 0.0),
            r(0.08, 0.05),
            5,
            color,
        );
        self.limb(
            at(0.0, 0.8, 0.0),
            at(0.0, 0.87, 0.015),
            r(0.032, 0.03),
            6,
            color,
        );
        let head = [
            [0.02, 0.855],
            [0.052, 0.885],
            [0.058, 0.925],
            [0.045, 0.965],
            [0.01, 0.985],
        ];
        let top = at(0.0, 0.0, 0.015);
        self.lathe(
            [top[0], top[2]],
            &head.map(|[r, h]| [r * tall, y + h * tall]),
            7,
            color,
        );
        for (hand, way) in arms.into_iter().zip([-1.0, 1.0]) {
            let shoulder = [way * 0.1, 0.785, 0.0];
            let elbow = [0, 1, 2]
                .map(|k| f64::midpoint(shoulder[k], hand[k]) + [way * 0.05, -0.03, 0.02][k]);
            let [s, e, h] = [shoulder, elbow, hand].map(|v| at(v[0], v[1], v[2]));
            self.limb(s, e, r(0.036, 0.028), 6, color);
            self.limb(e, h, r(0.028, 0.02), 6, color);
        }
    }

    /// Someone who sits on the slope of a pediment, turned to one side.
    pub(super) fn seated(&mut self, c: P2, y: f64, tall: f64, way: f64) {
        let color = self.stone();
        if !self.near {
            self.lathe(c, &[[tall * 0.3, y], [0.05, y + tall]], 3, color);
            return;
        }
        let at = |a: f64, h: f64, o: f64| [c[0] + a * way * tall, y + h * tall, c[1] - o * tall];
        let r = |a: f64, b: f64| [a * tall, b * tall];
        // Rock and drapery, thighs, shins, back, head and two arms.
        let rock = [[0.3, -0.1], [0.27, 0.12], [0.2, 0.32], [0.05, 0.36]];
        self.lathe(c, &rock.map(|[r, h]| [r * tall, y + h * tall]), 8, color);
        for o in [0.02, 0.17] {
            self.limb(
                at(0.0, 0.36, o),
                at(0.3, 0.34 + o * 0.4, o),
                r(0.1, 0.075),
                7,
                color,
            );
            self.limb(
                at(0.3, 0.36 + o * 0.4, o),
                at(0.38, -0.12, o),
                r(0.075, 0.05),
                6,
                color,
            );
        }
        self.limb(
            at(-0.02, 0.3, 0.08),
            at(0.02, 0.74, 0.08),
            r(0.12, 0.12),
            8,
            color,
        );
        self.limb(
            at(0.02, 0.74, 0.08),
            at(0.03, 0.85, 0.08),
            r(0.1, 0.035),
            7,
            color,
        );
        let head = at(0.04, 0.0, 0.08);
        let shape = [
            [0.03, 0.82],
            [0.075, 0.87],
            [0.08, 0.93],
            [0.05, 0.985],
            [0.01, 1.0],
        ];
        self.lathe(
            [head[0], head[2]],
            &shape.map(|[r, h]| [r * tall, y + h * tall]),
            7,
            color,
        );
        for (o, hand) in [(-0.05, [0.3, 0.62]), (0.21, [0.34, 0.86])] {
            self.limb(
                at(0.02, 0.72, o),
                at(0.16, 0.54, o + 0.03),
                r(0.045, 0.036),
                6,
                color,
            );
            self.limb(
                at(0.16, 0.54, o + 0.03),
                at(hand[0], hand[1], o),
                r(0.036, 0.026),
                6,
                color,
            );
        }
    }

    /// A giant to his waist, on a stone that narrows down, who holds the balcony up.
    fn atlas(&mut self, c: P2, n: P2) {
        let u = right(n);
        let place = Place {
            o: c,
            u: mul(u, -1.0),
            n,
        };
        self.of(SAND);
        if !self.near {
            self.sheet(place, [-0.5, 0.5], [FLOOR, 8.6], 0.4);
            return;
        }
        self.block_on(place, [-0.62, 0.62], [FLOOR, 3.5], [-0.75, 0.55]);
        self.of(FIGURE);
        let at = |a: f64, h: f64, o: f64| place.at(a, h, o);
        let color = self.stone();
        self.of(SAND);
        self.block_on(place, [-0.42, 0.42], [3.5, 8.6], [-0.75, -0.35]);
        self.of(FIGURE);
        self.limb(
            at(0.0, 3.5, 0.0),
            at(0.0, 6.1, 0.05),
            [0.27, 0.46],
            8,
            color,
        );
        // The cloth round his hips, then ribs, chest and bent head.
        self.limb(
            at(0.0, 5.9, 0.05),
            at(0.0, 6.5, 0.05),
            [0.52, 0.44],
            9,
            color,
        );
        self.limb(
            at(0.0, 6.45, 0.05),
            at(0.0, 7.3, 0.16),
            [0.40, 0.56],
            9,
            color,
        );
        self.limb(
            at(0.0, 7.3, 0.16),
            at(0.0, 7.75, 0.2),
            [0.56, 0.28],
            9,
            color,
        );
        let head = at(0.0, 0.0, 0.36);
        let shape = [
            [0.12, 7.45],
            [0.25, 7.65],
            [0.27, 7.9],
            [0.2, 8.15],
            [0.03, 8.25],
        ];
        self.lathe([head[0], head[2]], &shape, 8, color);
        for way in [-1.0, 1.0] {
            let elbow = at(way * 0.82, 8.0, 0.3);
            self.limb(at(way * 0.45, 7.35, 0.16), elbow, [0.22, 0.17], 7, color);
            self.limb(elbow, at(way * 0.25, 8.5, 0.05), [0.17, 0.13], 7, color);
        }
    }

    /// A column of the ground floor, drum over drum.
    fn banded(&mut self, c: P2, r: f64, y: P2) {
        if !self.near && r < 0.5 {
            return;
        }
        self.of(SAND);
        let stone = self.stone();
        let place = Place {
            o: c,
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        let wide = r * 1.3;
        if !self.near {
            self.lathe(c, &[[r, y[0]], [r, y[1]]], 4, stone);
            return;
        }
        self.block_on(place, [-wide, wide], [y[0], y[0] + 1.15], [-wide, wide]);
        self.block_on(place, [-wide, wide], [y[1] - 0.25, y[1]], [-wide, wide]);
        let (low, high) = (y[0] + 1.15, y[1] - 0.25);
        const BANDS: i32 = 4;
        self.lathe(
            c,
            &[[r * 1.22, low], [r * 1.22, low + 0.2], [r, low + 0.3]],
            14,
            stone,
        );
        self.lathe(
            c,
            &[[r * 0.96, low + 0.2], [r * 0.88, high - 0.3]],
            14,
            stone,
        );
        for k in 0..BANDS {
            let foot = low + 0.45 + (high - low - 1.6) * f64::from(k) / f64::from(BANDS);
            let wide = r * (1.13 - 0.02 * f64::from(k));
            self.lathe(c, &[[wide, foot], [wide, foot + 0.56]], 14, stone);
            for y in [foot, foot + 0.56] {
                self.lathe(c, &[[wide, y], [r * 0.8, y + 0.001]], 14, stone);
            }
        }
        self.lathe(
            c,
            &[[r * 1.0, high - 0.5], [r * 1.0, high - 0.4]],
            14,
            stone,
        );
        self.lathe(
            c,
            &[
                [r * 0.9, high - 0.26],
                [r * 1.28, high - 0.05],
                [r * 1.28, high],
            ],
            14,
            stone,
        );
    }

    /// Granite with a carved capital, on a square foot.
    pub(super) fn granite(&mut self, c: P2, r: f64, y: P2) {
        if !self.near && r < 0.4 {
            return;
        }
        let place = Place {
            o: c,
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        let cap = r * 2.1;
        if !self.near {
            self.of(GRANITE);
            let shaft = self.stone();
            self.lathe(c, &[[r, y[0]], [r, y[1]]], 3, shaft);
            return;
        }
        let sides = if r > 0.4 { 16 } else { 8 };
        self.of(SAND);
        let stone = self.stone();
        {
            let foot = [
                [r * 1.45, y[0]],
                [r * 1.45, y[0] + r * 0.3],
                [r * 1.2, y[0] + r * 0.4],
                [r * 1.3, y[0] + r * 0.6],
                [r, y[0] + r * 0.8],
            ];
            let foot = if r > 0.4 { &foot[..] } else { &foot[1..] };
            self.lathe(c, foot, sides, stone);
        }
        self.of(GRANITE);
        let shaft = self.stone();
        self.lathe(
            c,
            &[
                [r, y[0]],
                [r * 0.99, y[0] + (y[1] - y[0]) * 0.4],
                [r * 0.85, y[1] - cap],
            ],
            sides,
            shaft,
        );
        self.of(CARVED);
        let leaves = self.stone();
        let bell = [
            [r * 0.95, y[1] - cap],
            [r * 1.2, y[1] - cap * 0.66],
            [r * 0.98, y[1] - cap * 0.6],
            [r * 1.35, y[1] - cap * 0.28],
            [r * 1.05, y[1] - cap * 0.22],
            [r * 1.45, y[1] - cap * 0.1],
        ];
        if r > 0.4 {
            self.lathe(c, &bell, 10, leaves);
        } else {
            self.lathe(c, &[bell[0], bell[3], bell[4], bell[5]], 6, leaves);
        }
        let half = r * 1.4;
        self.block_on(
            place,
            [-half, half],
            [y[1] - cap * 0.12, y[1]],
            [-half, half],
        );
    }

    /// A curved ledge: the band between a line of points and the same line `thick`
    /// further out.
    fn bow(&mut self, p: Place, points: &[P2], thick: f64, out: P2) {
        if !self.near {
            return;
        }
        let stone = self.stone();
        let normal = |k: usize| {
            let (a, b) = (
                points[k.saturating_sub(1)],
                points[(k + 1).min(points.len() - 1)],
            );
            let d = unit(sub(b, a));
            [-d[1], d[0]]
        };
        for k in 1..points.len() {
            let (a, b) = (points[k - 1], points[k]);
            let (na, nb) = (normal(k - 1), normal(k));
            let (c, d) = (add(a, mul(na, thick)), add(b, mul(nb, thick)));
            self.slabs(p, &[a, b, d, c], out[1]);
            for (e, f, way) in [(c, d, 1.0), (a, b, -1.0)] {
                let n = lerp(na, nb, 0.5);
                let toward = [p.u[0] * n[0] * way, n[1] * way, p.u[1] * n[0] * way];
                let v = [
                    p.at(e[0], e[1], out[0]),
                    p.at(f[0], f[1], out[0]),
                    p.at(f[0], f[1], out[1]),
                    p.at(e[0], e[1], out[1]),
                ];
                self.face(Surface::Trim, &v, toward, stone);
            }
        }
    }

    /// The steps, and the lamps of iron at their feet.
    fn way_up(&mut self, low: f64) {
        // Thirteen steps of 17 cm, and more where the ground is lower.
        let all = steps_down(low);
        let count = if self.near { all } else { 3 };
        self.of(STEP);
        let stone = self.stone();
        let half = 17.4;
        for k in 0..count {
            let left = all as f64 * (1.0 - (k as f64 + 1.0) / count as f64);
            let y = [low - 1.0, FLOOR - RISE * left];
            self.cuboid(
                [AXIS - half, AXIS + half],
                y,
                [TOP - TREAD * (left + 1.0), 4.3],
                stone,
            );
        }
        if !self.near {
            return;
        }
        let run = TREAD * all as f64 + 0.3;
        let foot = FLOOR - RISE * all as f64;
        for way in [-1.0, 1.0] {
            // A slope of stone beside them, and the foot of the lamp.
            self.of(SAND);
            let x = |o: f64| AXIS + way * (half + o);
            let stone = self.stone();
            let (near, far) = (x(0.0), x(1.3));
            let line = [
                [TOP + 0.4, FLOOR + 0.75],
                [TOP, FLOOR + 0.75],
                [TOP - run, foot + 0.75],
                [TOP - run - 0.2, foot + 0.75],
            ];
            for w in line.windows(2) {
                let ([za, ya], [zb, yb]) = (w[0], w[1]);
                let top = [[near, ya, za], [far, ya, za], [far, yb, zb], [near, yb, zb]];
                self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], stone);
                for (x, s) in [(near, -way), (far, way)] {
                    let side = [
                        [x, low - 1.0, za],
                        [x, ya, za],
                        [x, yb, zb],
                        [x, low - 1.0, zb],
                    ];
                    self.face(Surface::Trim, &side, [s, 0.0, 0.0], stone);
                }
            }
            let end = TOP - run - 0.2;
            let front = [
                [near, low - 1.0, end],
                [far, low - 1.0, end],
                [far, 0.75, end],
                [near, 0.75, end],
            ];
            self.face(Surface::Trim, &front, [0.0, 0.0, -1.0], stone);
            self.candelabrum([x(0.65), TOP - run + 0.6], foot + 0.75);
        }
    }

    /// The great lamps before the steps: iron, with one light on top and two on arms.
    pub(super) fn candelabrum(&mut self, c: P2, y: f64) {
        self.of(BRONZE);
        let iron = self.stone();
        let sides = if self.near { 9 } else { 4 };
        let shape = [
            [0.62, y],
            [0.62, y + 0.35],
            [0.38, y + 0.6],
            [0.52, y + 1.1],
            [0.24, y + 1.7],
            [0.34, y + 2.1],
            [0.2, y + 2.6],
            [0.24, y + 3.4],
            [0.13, y + 3.6],
            [0.1, y + 7.0],
            [0.2, y + 7.1],
            [0.09, y + 7.3],
        ];
        if self.near {
            self.lathe(c, &shape, sides, iron);
        } else {
            self.lathe(c, &[[0.5, y], [0.15, y + 2.6], [0.1, y + 7.3]], sides, iron);
        }
        let lamp = self.trim(Trim::Lamp, 1);
        let globe = |m: &mut Self, p: P2, y: f64, r: f64| {
            let sides = if m.near { 8 } else { 4 };
            let shape = [
                [0.05, y],
                [r, y + r * 0.8],
                [r * 0.9, y + r * 1.5],
                [0.05, y + r * 2.2],
            ];
            m.lathe(p, &shape, sides, lamp);
        };
        globe(self, c, y + 7.3, 0.34);
        if !self.near {
            return;
        }
        for way in [-1.0, 1.0] {
            let at = |o: f64, h: f64| [c[0] + way * o, y + h, c[1]];
            // An arm that curls up and lets its lamp hang.
            for w in [[0.0, 5.7], [0.5, 6.2], [0.95, 6.15], [1.15, 5.8]].windows(2) {
                self.limb(
                    at(w[0][0], w[0][1]),
                    at(w[1][0], w[1][1]),
                    [0.05, 0.045],
                    5,
                    iron,
                );
            }
            self.limb(at(0.1, 6.6), at(0.7, 6.15), [0.03, 0.03], 4, iron);
            globe(self, [c[0] + way * 1.15, c[1]], y + 5.15, 0.26);
        }
    }

    /// The front of the house, from one end to the other.
    fn play_front(&mut self) {
        // A wall `z` metres in, whose u counts from the axis.
        let wall = |z: f64| Place {
            o: [AXIS, z],
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        // Ground floor: five gates in a wall of long courses.
        let back = wall(4.3);
        let gate = Window {
            u: 0.0,
            half: 1.05,
            y: [FLOOR, 5.85],
            deep: 0.5,
            lace: Lace::Gate,
        };
        self.of(RUSTIC);
        for (from, to, u) in [
            (-17.0, -MIDDLE, -12.1),
            (-MIDDLE, -2.6, -5.15),
            (-2.6, 2.6, 0.0),
            (2.6, MIDDLE, 5.15),
            (MIDDLE, 17.0, 12.1),
        ] {
            self.pierced(back, [from, to], [0.0, 8.7], Window { u, ..gate });
        }
        for way in [-1.0, 1.0] {
            for (u, r) in [(1.95, 0.42), (3.45, 0.42), (7.35, 0.42)] {
                self.banded([AXIS + way * u, 2.35], r, [FLOOR, 8.6]);
            }
            for (u, r) in [(9.15, 0.6), (15.95, 0.6)] {
                self.banded([AXIS + way * u, 1.0], r, [FLOOR, 8.6]);
            }
            for u in [10.55, 14.55] {
                self.atlas([AXIS + way * u, 1.35], [0.0, -1.0]);
            }
            // The wall that closes the portico at each end.
            let x = AXIS + way * 17.0;
            self.of(RUSTIC);
            let stone = self.stone();
            self.cuboid([x - 0.45, x + 0.45], [0.0, 8.7], [0.3, 4.4], stone);
        }
        // The balcony: its floor steps forward at both ends.
        self.of(SAND);
        let stone = self.stone();
        self.cuboid(
            [AXIS - MIDDLE, AXIS + MIDDLE],
            [8.6, BALCONY],
            [1.55, 4.4],
            stone,
        );
        for way in [-1.0, 1.0] {
            let (a, b) = (AXIS + way * MIDDLE, AXIS + way * 17.1);
            self.cuboid([a.min(b), a.max(b)], [8.6, BALCONY], [0.1, 4.4], stone);
            self.cuboid(
                [a.min(b) - 0.1, a.max(b) + 0.1],
                [BALCONY - 0.3, BALCONY],
                [-0.05, 1.0],
                stone,
            );
        }
        self.cuboid(
            [AXIS - MIDDLE, AXIS + MIDDLE],
            [BALCONY - 0.3, BALCONY],
            [1.4, 2.0],
            stone,
        );
        self.balcony(
            wall(1.75),
            &[-MIDDLE, -7.35, -3.45, -1.95, 1.95, 3.45, 7.35, MIDDLE],
            BALCONY,
        );

        // First floor: three windows under round arches.
        let upper = wall(3.3);
        let window = Window {
            u: 0.0,
            half: 1.32,
            y: [BALCONY, 14.0],
            deep: 0.45,
            lace: Lace::Salon,
        };
        self.of(RENDER);
        for u in [-5.15, 0.0, 5.15] {
            let u0 = if u < 0.0 { -MIDDLE } else { u - 2.6 };
            let u1 = if u > 0.0 { MIDDLE } else { u + 2.6 };
            self.of(RENDER);
            self.pierced(upper, [u0, u1], [BALCONY, FRIEZE], Window { u, ..window });
            if self.near {
                self.of(CARVED)
                    .hood(upper, Window { u, ..window }, [0.62, 1.05], 0.2);
                self.of(SAND)
                    .hood(upper, Window { u, ..window }, [1.05, 1.2], 0.26);
            }
            for way in [-1.0, 1.0] {
                let c = u + way * 1.92;
                self.of(SAND);
                self.block_on(upper, [c - 0.36, c + 0.36], [BALCONY, 10.6], [0.0, 0.62]);
                self.block_on(upper, [c - 0.38, c + 0.38], [13.85, 14.2], [0.0, 0.62]);
                self.granite([AXIS + c, 3.3 - 0.34], 0.23, [10.6, 13.85]);
            }
        }
        for u in [-2.58, 2.58] {
            self.disc(upper, [u, 16.1], 0.62, 0.08, Lace::Crest);
            self.of(CARVED)
                .ring(upper, [u, 16.1], [0.6, 0.82], [0.0, 0.16]);
        }
        self.of(RENDER)
            .sheet(upper, [-MIDDLE, MIDDLE], [FRIEZE, LEDGE], 0.0);
        self.of(SAND).block_on(
            upper,
            [-MIDDLE, MIDDLE],
            [FRIEZE - 0.1, FRIEZE + 0.18],
            [0.0, 0.16],
        );
        self.carved(
            upper.moved(0.0, 0.04),
            "THEATRO MVNICIPAL",
            0.0,
            17.86,
            0.78,
        );
        self.cornice(upper, [-MIDDLE, MIDDLE], [LEDGE - 0.3, ROOF], 1.15);
        self.balcony(wall(2.75), &[-MIDDLE + 0.3, -2.6, 2.6, MIDDLE - 0.3], ROOF);
        for u in [-2.6, 2.6] {
            // A child and a lion, more or less.
            self.of(BRONZE);
            let at = [AXIS + u, 2.75];
            self.seated(add(at, [0.25, 0.0]), PARAPET, 1.25, u.signum());
            self.muse(
                add(at, [-0.25, 0.0]),
                PARAPET,
                1.95,
                [0.0, -1.0],
                [[-0.22, 0.95, 0.1], [0.2, 0.62, 0.1]],
            );
        }
        for way in [-1.0, 1.0] {
            self.pavilion(way);
        }
    }

    /// One end of the front, with its two great columns and its bronzes.
    fn pavilion(&mut self, way: f64) {
        let [middle, half] = END;
        let c = AXIS + way * middle;
        let wall = |z: f64| Place {
            o: [c, z],
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        let p = wall(2.3);
        let window = Window {
            u: 0.0,
            half: 1.4,
            y: [BALCONY, 14.1],
            deep: 0.5,
            lace: Lace::Salon,
        };
        self.of(RENDER);
        self.pierced(p, [-half, half], [BALCONY, LEDGE], window);
        self.of(SAND);
        self.hood(p, window, [0.55, 1.1], 0.24);
        for s in [-1.0, 1.0] {
            let u = s * 2.0;
            self.of(SAND);
            self.block_on(p, [u - 0.36, u + 0.36], [BALCONY, 10.6], [0.0, 0.6]);
            self.block_on(p, [u - 0.4, u + 0.4], [13.9, 14.3], [0.0, 0.62]);
            self.granite([c + u, 2.3 - 0.34], 0.24, [10.6, 13.9]);
            // The great ones, from the balcony to the frieze.
            let u = s * 3.35;
            self.of(SAND);
            self.block_on(p, [u - 0.72, u + 0.72], [BALCONY, 10.9], [0.1, 1.95]);
            self.granite([c + u, 1.15], 0.45, [10.9, 18.1]);
            self.of(CARVED);
            self.block_on(p, [u - 0.6, u + 0.6], [18.1, LEDGE - 0.2], [0.0, 1.75]);
            // The flat post behind, and someone who leans on the arch.
            self.of(SAND);
            self.block_on(p, [u - 0.5, u + 0.5], [BALCONY, 18.1], [0.0, 0.18]);
            if self.near {
                self.of(FIGURE);
                self.seated([c + s * 2.05, 2.2], 14.55, 1.75, s);
            }
        }
        // The shield over the window, and the name of an art.
        if self.near {
            self.disc(p, [0.0, 16.9], 0.78, 0.46, Lace::Crest);
            self.of(CARVED)
                .ring(p, [0.0, 16.9], [0.72, 1.05], [0.0, 0.5]);
            for s in [-1.0, 1.0] {
                self.of(CARVED).block_on(
                    p,
                    [s * 1.95 - 0.28, s * 1.95 + 0.28],
                    [17.0, 17.75],
                    [0.0, 0.8],
                );
            }
        }
        self.of(RENDER)
            .block_on(p, [-2.55, 2.55], [17.75, LEDGE - 0.2], [0.0, 0.85]);
        let name = if way < 0.0 { "MVSICA" } else { "DRAMA" };
        self.carved(p.moved(0.0, 0.89), name, 0.0, 18.2, 0.55);
        // Walls that come back to the front and to the porch.
        for (x, z, n) in [
            (c - way * half, [2.3, 3.4], -way),
            (c + way * half, [2.3, SIDE], way),
        ] {
            let _ = n;
            let side = if n > 0.0 {
                Place {
                    o: [x, z[0]],
                    u: [0.0, 1.0],
                    n: [1.0, 0.0],
                }
            } else {
                Place {
                    o: [x, z[1]],
                    u: [0.0, -1.0],
                    n: [-1.0, 0.0],
                }
            };
            let wide = z[1] - z[0];
            self.of(RENDER);
            if wide > 3.0 {
                let u = if n > 0.0 { 4.9 } else { wide - 4.9 };
                let w = Window {
                    u,
                    half: 1.25,
                    y: [BALCONY + 0.4, 14.2],
                    ..window
                };
                self.pierced(side, [0.0, wide], [8.6, LEDGE], w);
                self.of(SAND).hood(side, w, [0.55, 0.95], 0.24);
                for s in [-1.0, 1.0] {
                    let at = u + s * 1.75;
                    self.of(SAND).block_on(
                        side,
                        [at - 0.3, at + 0.3],
                        [BALCONY - 0.2, 14.3],
                        [0.0, 0.25],
                    );
                }
                self.cornice(side, [0.0, wide], [LEDGE - 0.3, ROOF], 1.0);
                let edge = if n > 0.0 {
                    [1.6, wide + 0.3]
                } else {
                    [-0.3, wide - 1.6]
                };
                self.balcony(
                    side.moved(0.0, 0.2),
                    &[edge[0], f64::midpoint(edge[0], edge[1]), edge[1]],
                    ROOF,
                );
            } else {
                self.sheet(side, [0.0, wide], [8.6, ROOF], 0.0);
            }
        }
        // The balcony swells round the columns.
        self.balcony(wall(0.35), &[-half + 0.2, -2.55, 2.55, half - 0.2], BALCONY);
        for s in [-1.0, 1.0] {
            let x = c + s * (half - 0.2);
            let side = Place {
                o: [x, 0.35],
                u: [0.0, 1.0],
                n: [1.0, 0.0],
            };
            self.rail(side, [0.3, 1.5], BALCONY);
        }
        // The ledge over the columns.
        let top = wall(0.55);
        self.cornice(top, [-half - 0.1, half + 0.1], [LEDGE - 0.2, ROOF], 0.75);
        self.of(SAND);
        let stone = self.stone();
        self.cuboid(
            [c - half - 0.1, c + half + 0.1],
            [LEDGE - 0.2, ROOF],
            [0.6, 3.4],
            stone,
        );
        self.crown(c, way);
    }

    /// Two pieces of a broken arch, a shield between them and three women of bronze.
    fn crown(&mut self, c: f64, way: f64) {
        let p = Place {
            o: [c, 0.7],
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        self.of(RENDER);
        let render = self.stone();
        self.cuboid([c - 3.5, c + 3.5], [ROOF, 22.7], [1.5, 3.6], render);
        self.of(SAND);
        let stone = self.stone();
        self.cuboid([c - 3.65, c + 3.65], [22.55, 22.85], [1.35, 3.7], stone);
        self.cuboid([c - 1.75, c + 1.75], [ROOF, 23.4], [0.9, 3.4], stone);
        let steps = if self.near { 9 } else { 3 };
        for s in [-1.0, 1.0] {
            // From the end of the ledge up to beside the shield.
            let arc: Vec<P2> = (0..=steps)
                .map(|k| {
                    let a = PI / 2.0 * f64::from(k) / f64::from(steps);
                    [
                        s * (4.1 - 2.15 * (1.0 - a.cos())),
                        ROOF + 0.05 + 1.45 * a.sin(),
                    ]
                })
                .collect();
            let arc: Vec<P2> = if s > 0.0 {
                arc.into_iter().rev().collect()
            } else {
                arc
            };
            self.of(SAND).bow(p, &arc, 0.32, [-1.0, 0.55]);
            // What it covers.
            let mut fill = vec![[s * 1.7, ROOF], [s * 4.1, ROOF]];
            let mut rim = arc.clone();
            if (rim[0][0] - s * 4.1).abs() > 1.0 {
                rim.reverse();
            }
            fill.extend(rim);
            self.of(CARVED).slabs(p, &fill, 0.0);
            // A shell on each corner.
            let corner = [c + s * 3.2, 2.1];
            self.of(CARVED);
            let shell = self.stone();
            if self.near {
                self.lathe(
                    corner,
                    &[[0.5, 22.85], [0.42, 23.3], [0.05, 23.75]],
                    7,
                    shell,
                );
            }
        }
        // The round top of the shield.
        let arc: Vec<P2> = (0..=steps * 2)
            .map(|k| {
                let a = PI * (1.0 - f64::from(k) / f64::from(steps * 2));
                [1.65 * a.cos(), 22.95 + 1.15 * a.sin()]
            })
            .collect();
        let mut fill = vec![[1.65, ROOF], [-1.65, ROOF]];
        fill.extend(&arc);
        self.of(CARVED).slabs(p, &fill, 0.25);
        self.of(SAND).bow(p, &arc, 0.34, [-2.4, 0.75]);
        for s in [-1.0, 1.0] {
            self.block_on(
                p,
                [s * 1.95 - 0.35, s * 1.95 + 0.35],
                [22.7, 23.0],
                [-2.4, 0.75],
            );
        }
        self.disc(p, [0.0, 22.1], 0.86, 0.36, Lace::Crest);
        self.of(CARVED)
            .ring(p, [0.0, 22.1], [0.82, 1.3], [0.2, 0.62]);
        // One stands and lifts what she holds; two sit below her.
        self.of(SAND);
        let foot = [c, 1.55];
        self.lathe(foot, &[[0.75, 24.2], [0.7, 24.75], [0.1, 24.8]], 10, stone);
        self.of(BRONZE);
        let bronze = self.stone();
        let lift = [way * 0.13, 1.13, 0.05];
        let hang = [-way * 0.26, 0.66, 0.1];
        let arms = if way < 0.0 {
            [lift, hang]
        } else {
            [hang, lift]
        };
        self.muse(foot, 24.75, 3.75, [0.0, -1.0], arms);
        if self.near {
            // A wreath, or a torch.
            let hand = [c + way * 0.13 * 3.75, 24.75 + 1.13 * 3.75, 1.4];
            if way < 0.0 {
                let ring = |k: usize| {
                    let (s, cs) = (TAU * k as f64 / 10.0).sin_cos();
                    [hand[0] + 0.3 * cs, hand[1] + 0.3 + 0.3 * s, hand[2]]
                };
                for k in 0..10 {
                    self.limb(ring(k), ring(k + 1), [0.06, 0.06], 4, bronze);
                }
            } else {
                self.limb(
                    hand,
                    [hand[0] + 0.12, hand[1] + 0.8, hand[2]],
                    [0.06, 0.15],
                    6,
                    bronze,
                );
                self.lathe(
                    [hand[0] + 0.12, hand[2]],
                    &[
                        [0.17, hand[1] + 0.75],
                        [0.2, hand[1] + 1.0],
                        [0.03, hand[1] + 1.35],
                    ],
                    6,
                    bronze,
                );
            }
            let staff = [c - way * 0.95, 24.8, 1.2];
            self.limb(
                staff,
                [staff[0] - way * 0.12, 28.6, 1.3],
                [0.04, 0.03],
                4,
                bronze,
            );
        }
        for s in [-1.0, 1.0] {
            self.seated([c + s * 1.35, 1.5], 23.75, 2.15, s);
        }
    }

    /// The way in for the carriages on one side, with a terrace on it.
    fn porch(&mut self, way: f64) {
        let front = Place {
            o: [AXIS, PORCH_FRONT],
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        let span = |a: f64, b: f64| if way > 0.0 { [a, b] } else { [-b, -a] };
        let top = PORCH_ROOF - 0.75;
        let arch = Window {
            u: way * 24.0,
            half: 1.55,
            y: [-0.2, 4.9],
            deep: 0.9,
            lace: Lace::Porch,
        };
        let side = Window {
            u: way * 18.5,
            half: 1.25,
            y: [0.9, 5.6],
            deep: 0.6,
            lace: Lace::Porch,
        };
        self.of(RUSTIC);
        self.pierced(front, span(21.6, PORCH), [-3.0, top], arch);
        self.of(RUSTIC);
        self.pierced(front, span(17.2, 20.0), [-3.0, top], side);
        self.block_on(front, span(19.8, 21.9), [-3.0, top], [-0.4, 0.55]);
        self.block_on(
            front,
            span(PORCH - 1.1, PORCH + 0.15),
            [-3.0, top],
            [-0.4, 0.3],
        );
        // The outer side and the back.
        let x = AXIS + way * PORCH;
        let (a, b) = ([x, PORCH_FRONT], [x, SIDE]);
        let (outer, wide) = if way > 0.0 {
            Place::between(a, b)
        } else {
            Place::between(b, a)
        };
        self.of(RUSTIC);
        self.pierced(
            outer,
            [0.0, wide],
            [-3.0, top],
            Window {
                u: wide / 2.0,
                ..arch
            },
        );
        let back = Place {
            o: [AXIS, SIDE],
            u: [-1.0, 0.0],
            n: [0.0, 1.0],
        };
        let flip = |[a, b]: P2| [-b, -a];
        self.pierced(
            back,
            flip(span(HALF, PORCH)),
            [-3.0, top],
            Window {
                u: -way * 24.7,
                ..arch
            },
        );
        // Its roof, the ledge round it and the rail of the terrace.
        self.of(SAND);
        let stone = self.stone();
        let (l, r) = (AXIS + way * 16.6, AXIS + way * (PORCH + 0.25));
        self.cuboid(
            [l.min(r), l.max(r)],
            [top, top + 0.4],
            [PORCH_FRONT - 0.2, SIDE + 0.2],
            stone,
        );
        let r = r + way * 0.3;
        self.cuboid(
            [l.min(r), l.max(r)],
            [top + 0.4, PORCH_ROOF],
            [PORCH_FRONT - 0.55, SIDE + 0.45],
            stone,
        );
        let mut posts = [17.0, 20.85, 24.0, PORCH - 0.1].map(|u| u * way);
        posts.sort_by(f64::total_cmp);
        self.balcony(front.moved(0.0, 0.2), &posts, PORCH_ROOF);
        self.balcony(outer, &[0.0, wide / 2.0, wide], PORCH_ROOF);
        let mut posts = [HALF, PORCH - 0.1].map(|u| -u * way);
        posts.sort_by(f64::total_cmp);
        self.balcony(back.moved(0.0, 0.1), &posts, PORCH_ROOF);
        // Someone of bronze over the pier, and small lamps on the corners.
        self.of(SAND);
        self.block_on(front, span(20.0, 21.7), [PORCH_ROOF, 10.35], [-1.0, 0.45]);
        self.of(BRONZE);
        self.seated([AXIS + way * 20.85, PORCH_FRONT + 0.2], 10.4, 2.0, way);
        if self.near {
            let (iron, lamp) = (self.stone(), self.trim(Trim::Lamp, 1));
            for z in [PORCH_FRONT, SIDE] {
                let at = [x - way * 0.1, z];
                self.lathe(
                    at,
                    &[[0.2, 9.9], [0.07, 10.2], [0.05, 11.3], [0.14, 11.4]],
                    6,
                    iron,
                );
                self.lathe(at, &[[0.12, 11.4], [0.22, 11.7], [0.05, 12.0]], 6, lamp);
            }
        }
        // The door from the first floor to the terrace.
        let wall = Place {
            o: [AXIS, SIDE],
            u: [1.0, 0.0],
            n: [0.0, -1.0],
        };
        let door = Window {
            u: way * 19.3,
            half: 0.85,
            y: [PORCH_ROOF, 13.2],
            deep: 0.4,
            lace: Lace::Sash,
        };
        self.of(RENDER);
        self.pierced(wall, span(FRONT, HALF), [-3.0, LEDGE], door);
        self.of(SAND);
        self.gable(
            wall,
            [door.u - 1.5, door.u + 1.5],
            [13.75, 14.7],
            [0.0, 0.4],
        );
        self.block_on(
            wall,
            [door.u - 1.5, door.u + 1.5],
            [13.45, 13.75],
            [0.0, 0.4],
        );
        self.cornice(wall, span(FRONT, HALF), [LEDGE - 0.3, ROOF], 1.0);
        let mut posts = [FRONT + 0.6, HALF + 0.1].map(|u| u * way);
        posts.sort_by(f64::total_cmp);
        self.balcony(wall.moved(0.0, 0.2), &posts, ROOF);
    }

    /// The long side of the house.
    fn flank(&mut self, way: f64, foot: f64) {
        let x = AXIS + way * HALF;
        // u = 0 at the front corner of the right side and at the back of the left one.
        let (p, wide) = if way > 0.0 {
            Place::between([x, SIDE], [x, BACK])
        } else {
            Place::between([x, BACK], [x, SIDE])
        };
        let span = |a: f64, b: f64| {
            let (a, b) = (a - SIDE, b - SIDE);
            if way > 0.0 {
                [a, b]
            } else {
                [wide - b, wide - a]
            }
        };
        let low = Window {
            u: 0.0,
            half: 0.7,
            y: [3.2, 6.6],
            deep: 0.35,
            lace: Lace::Sash,
        };
        let tall = Window {
            u: 0.0,
            half: 0.72,
            y: [10.3, 14.0],
            deep: 0.35,
            lace: Lace::Sash,
        };
        let small = Window {
            u: 0.0,
            half: 0.55,
            y: [16.6, 18.1],
            deep: 0.3,
            lace: Lace::Sash,
        };
        const GROUND: f64 = 8.6;
        for (z, count, set) in [
            ([SIDE, 25.2], 5, 0.0),
            ([45.9, 60.4], 5, 0.0),
            ([60.4, 78.3], 6, -0.9),
            ([78.3, BACK], 3, 0.0),
        ] {
            let q = p.moved(0.0, set);
            let u = span(z[0], z[1]);
            self.of(RUSTIC).bays(q, u, count, [-3.0, GROUND], low);
            self.of(RENDER).bays(q, u, count, [GROUND, 15.6], tall);
            self.of(RENDER).bays(q, u, count, [15.6, LEDGE], small);
            self.of(SAND)
                .block_on(q, u, [GROUND, GROUND + 0.45], [-0.3, 0.3]);
            if self.near {
                self.block_on(q, u, [15.45, 15.7], [0.0, 0.16]);
                // Long and short stones up both corners, gables and a balcony.
                self.of(RUSTIC);
                for e in [[u[0], u[0] + 1.1], [u[1] - 1.1, u[1]]] {
                    self.block_on(q, e, [GROUND + 0.45, LEDGE - 0.3], [-0.3, 0.14]);
                }
                let step = (u[1] - u[0]) / count as f64;
                self.of(SAND);
                for k in 0..count {
                    let c = u[0] + step * (k as f64 + 0.5);
                    self.block_on(q, [c - 1.15, c + 1.15], [14.45, 14.65], [0.0, 0.32]);
                    self.gable(q, [c - 1.15, c + 1.15], [14.65, 15.3], [0.0, 0.3]);
                    self.block_on(q, [c - 1.0, c + 1.0], [9.75, 9.95], [0.0, 0.28]);
                }
            }
            if set == 0.0 && count == 5 {
                let c = f64::midpoint(u[0], u[1]);
                let half = (u[1] - u[0]) * 0.31;
                self.of(SAND)
                    .block_on(q, [c - half, c + half], [8.9, 9.2], [0.0, 1.15]);
                self.balcony(q.moved(0.0, 1.0), &[c - half, c, c + half], 9.2);
            }
            self.bracketed(q, u, [LEDGE - 0.3, ROOF], 1.0, 1.3);
            self.parade(q.moved(0.0, 0.2), [u[0] + 0.3, u[1] - 0.3], ROOF);
        }
        self.loggia(p, span(25.2, 45.9), foot);
        // What closes the steps between the blocks.
        self.of(RENDER);
        for z in [60.4, 78.3] {
            let u = span(z, z + 0.01)[0];
            let to = if (z < 70.0) == (p.u[1] > 0.0) {
                p.u
            } else {
                mul(p.u, -1.0)
            };
            for (finish, y) in [(RUSTIC, [-3.0, GROUND]), (RENDER, [GROUND, ROOF])] {
                self.of(finish);
                let stone = self.stone();
                let v = [
                    p.at(u, y[0], 0.0),
                    p.at(u, y[1], 0.0),
                    p.at(u, y[1], -0.95),
                    p.at(u, y[0], -0.95),
                ];
                self.face(Surface::Trim, &v, [to[0], 0.0, to[1]], stone);
            }
        }
    }

    /// The open gallery in the middle of a side: piers below, granite above and a row
    /// of arches under the roof.
    fn loggia(&mut self, p: Place, u: P2, foot: f64) {
        const BAYS: usize = 5;
        const DEEP: f64 = 2.6;
        let step = (u[1] - u[0]) / BAYS as f64;
        let back = p.moved(0.0, -DEEP);
        let gate = Window {
            u: 0.0,
            half: 1.05,
            y: [1.0, 5.4],
            deep: 0.3,
            lace: Lace::Gate,
        };
        let window = Window {
            u: 0.0,
            half: 1.1,
            y: [9.5, 13.0],
            deep: 0.3,
            lace: Lace::Salon,
        };
        self.of(RUSTIC).bays(back, u, BAYS, [-3.0, 8.6], gate);
        self.of(RENDER).bays(back, u, BAYS, [9.2, 14.6], window);
        // Behind the arches it is dark: the gallery goes on above its ceiling.
        self.of(SHADE).sheet(back, u, [14.6, LEDGE], 0.0);
        self.of(SAND);
        // Floors of the gallery, the beam over the columns and the wall of arches.
        self.block_on(p, u, [-3.0, 1.0], [-DEEP, 0.6]);
        self.block_on(p, u, [8.2, 9.2], [-DEEP, 0.35]);
        self.block_on(p, u, [14.6, 15.3], [-DEEP, 0.15]);
        for k in 0..=BAYS {
            let c = u[0] + step * k as f64;
            let c = c.clamp(u[0] + 0.5, u[1] - 0.5);
            self.of(RUSTIC)
                .block_on(p, [c - 0.55, c + 0.55], [1.0, 8.2], [-0.85, 0.2]);
            for d in [-0.42, 0.42] {
                let at = p.at((c + d).clamp(u[0] + 0.35, u[1] - 0.35), 0.0, -0.3);
                self.granite([at[0], at[2]], 0.27, [9.9, 14.6]);
            }
            self.of(SAND)
                .block_on(p, [c - 0.75, c + 0.75], [9.2, 9.9], [-0.65, 0.05]);
            if self.near {
                // Heads of stone on the edge of the roof.
                self.of(SAND)
                    .block_on(p, [c - 0.3, c + 0.3], [ROOF, PARAPET + 0.1], [-0.3, 0.3]);
                self.of(FIGURE);
                let c = p.at(c, 0.0, 0.0);
                let color = self.stone();
                let bust = [
                    [0.2, 0.0],
                    [0.3, 0.7],
                    [0.33, 0.95],
                    [0.1, 1.08],
                    [0.17, 1.25],
                    [0.02, 1.48],
                ];
                self.lathe(
                    [c[0], c[2]],
                    &bust.map(|[r, h]| [r, PARAPET + 0.1 + h]),
                    6,
                    color,
                );
            }
        }
        for k in 0..BAYS {
            let a = u[0] + step * k as f64;
            self.rail(p.moved(0.0, -0.3), [a + 0.75, a + step - 0.75], 9.2);
            // An arch one can see through: its face, its soffit and its ledge.
            let arch = Window {
                u: a + step / 2.0,
                half: 1.45,
                y: [15.3, 16.5],
                deep: 0.0,
                lace: Lace::Porch,
            };
            self.of(RENDER);
            self.sheet(p, [a, arch.u - arch.half], [15.3, LEDGE], 0.0);
            self.sheet(p, [arch.u + arch.half, a + step], [15.3, LEDGE], 0.0);
            let steps = self.arc_steps();
            for e in arch.head(0.0, steps).windows(2) {
                self.slabs(p, &[e[0], e[1], [e[1][0], LEDGE], [e[0][0], LEDGE]], 0.0);
                if self.near {
                    let toward = sub([arch.u, arch.y[1]], lerp(e[0], e[1], 0.5));
                    let toward = [p.u[0] * toward[0], toward[1], p.u[1] * toward[0]];
                    let v = [
                        p.at(e[0][0], e[0][1], 0.0),
                        p.at(e[1][0], e[1][1], 0.0),
                        p.at(e[1][0], e[1][1], -0.7),
                        p.at(e[0][0], e[0][1], -0.7),
                    ];
                    let shade = self.trim(Trim::Ashlar, SHADE);
                    self.face(Surface::Trim, &v, toward, shade);
                }
            }
            self.of(SAND).hood(p, arch, [0.0, 0.3], 0.14);
        }
        self.bracketed(p, u, [LEDGE - 0.3, ROOF], 1.0, 1.3);
        // Steps along it, down to the street.
        self.of(STEP);
        let count = ((1.0 - foot) / RISE).ceil().max(0.0) as usize;
        for k in 1..count {
            let k = k as f64;
            self.block_on(p, u, [foot - 1.0, 1.0 - RISE * k], [0.6, 0.6 + 0.32 * k]);
        }
    }

    /// The round wall of the hall, a ring of glass and the ribbed cone.
    fn hall(&mut self) {
        let sides = if self.near { 32 } else { 10 };
        let at = |k: usize, r: f64| {
            let a = TAU * k as f64 / sides as f64;
            [HALL[0] + r * a.cos(), HALL[1] + r * a.sin()]
        };
        for k in 0..sides {
            let (a, b) = (at(k, ROUND), at(k + 1, ROUND));
            // Nothing is seen of what the stage hides.
            if a[1] > STAGE[0] && b[1] > STAGE[0] {
                continue;
            }
            let (p, wide) = Place::between(b, a);
            let p = if (p.n[0] * (a[0] - HALL[0]) + p.n[1] * (a[1] - HALL[1])) > 0.0 {
                p
            } else {
                Place::between(a, b).0
            };
            self.of(RENDER)
                .sheet(p, [0.0, wide], [ROOF - 1.0, DRUM], 0.0);
            if !self.near {
                continue;
            }
            if k % 2 == 0 {
                self.disc(p, [wide / 2.0, 24.4], 0.72, 0.06, Lace::Eye);
                self.of(SAND)
                    .ring(p, [wide / 2.0, 24.4], [0.7, 1.0], [0.0, 0.16]);
            } else {
                self.of(SAND);
                for u in [0.35, wide - 0.35] {
                    self.block_on(p, [u - 0.28, u + 0.28], [ROOF, DRUM - 0.3], [-0.1, 0.16]);
                }
            }
        }
        self.of(SAND);
        let stone = self.stone();
        let r = ROUND;
        let ledge = [
            [r + 0.1, DRUM - 0.35],
            [r + 0.3, DRUM - 0.2],
            [r + 0.3, DRUM + 0.2],
            [r + 0.85, DRUM + 0.4],
            [r + 0.85, DRUM + 0.8],
            [r - 0.6, DRUM + 0.9],
        ];
        if self.near {
            self.lathe(HALL, &ledge, sides, stone);
        } else {
            self.lathe(
                HALL,
                &[[r + 0.7, DRUM], [r + 0.7, DRUM + 0.9]],
                sides,
                stone,
            );
        }
        self.of(SKYLIGHT);
        let glass = self.stone();
        self.fan(
            &[
                [r - 0.6, DRUM + 0.9],
                [r - 1.5, DRUM + 2.3],
                [r - 1.5, CONE[0]],
            ],
            sides,
            glass,
        );
        self.of(LEAD);
        let lead = self.stone();
        self.fan(
            &[
                [r - 1.1, CONE[0] - 0.05],
                [r - 1.1, CONE[0] + 0.12],
                [2.7, CONE[1]],
            ],
            sides,
            lead,
        );
        let y = CONE[1];
        let lantern = [
            [2.75, y - 0.15],
            [2.55, y + 0.1],
            [2.55, y + 0.6],
            [3.1, y + 1.7],
            [3.1, y + 1.9],
            [2.6, y + 1.95],
            [0.5, y + 2.6],
            [0.12, y + 3.1],
            [0.06, y + 6.2],
        ];
        self.of(SAND);
        let stone = self.stone();
        if self.near {
            self.lathe(HALL, &lantern[..6], 20, stone);
            self.lathe(HALL, &lantern[5..], 10, lead);
        } else {
            self.lathe(HALL, &[[2.6, y], [3.1, y + 1.9], [0.1, y + 3.1]], 6, stone);
        }
        // The straight walls from the hall to the stage.
        for way in [-1.0, 1.0] {
            let x = AXIS + way * (ROUND - 0.1);
            let (a, b) = ([x, HALL[1]], [x, STAGE[0]]);
            let (p, wide) = if way > 0.0 {
                Place::between(a, b)
            } else {
                Place::between(b, a)
            };
            self.of(RENDER)
                .sheet(p, [0.0, wide], [ROOF - 1.0, DRUM], 0.0);
            self.of(SAND)
                .block_on(p, [0.0, wide], [DRUM - 0.3, DRUM + 0.8], [-0.5, 0.6]);
        }
    }

    /// `lathe` round the hall whose ribs run up to its middle.
    fn fan(&mut self, profile: &[P2], sides: usize, color: [u8; 4]) {
        const RIBS: f64 = 64.0;
        for w in profile.windows(2) {
            let slope = unit(sub(w[1], w[0]));
            for k in 0..sides {
                let corner = |k: usize, [r, y]: P2| {
                    let (s, c) = (TAU * k as f64 / sides as f64).sin_cos();
                    let n = [slope[1] * c, -slope[0], slope[1] * s];
                    let uv = [RIBS * k as f64 / sides as f64, y];
                    self.vertex([HALL[0] + r * c, y, HALL[1] + r * s], n, uv, color)
                };
                let v = [
                    corner(k, w[0]),
                    corner(k + 1, w[0]),
                    corner(k + 1, w[1]),
                    corner(k, w[1]),
                ];
                for t in quad(v) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
    }

    /// The house of the stage: a gable at each end, urns, and lamps up the slopes.
    fn stage(&mut self) {
        let (l, r) = (AXIS - WIDE, AXIS + WIDE);
        let rim = [[l, STAGE[0]], [r, STAGE[0]], [r, STAGE[1]], [l, STAGE[1]]];
        let small = Window {
            u: 0.0,
            half: 0.6,
            y: [25.6, 27.2],
            deep: 0.25,
            lace: Lace::Sash,
        };
        if !self.near {
            self.wing([l, r], [ROOF, EAVES], STAGE, [7.0, 6.0]);
        }
        for k in 0..4 {
            let (p, wide) = Place::between(rim[k], rim[(k + 1) % 4]);
            let count = if k % 2 == 0 { 7 } else { 6 };
            if self.near {
                self.of(RENDER);
                self.sheet(p, [0.0, wide], [ROOF - 1.0, 24.6], 0.0);
                self.bays(p, [0.0, wide], count, [24.6, EAVES - 0.9], small);
            }
            self.bracketed(p, [0.0, wide], [EAVES - 1.1, EAVES], 0.9, 1.3);
            if self.near {
                self.of(SAND)
                    .block_on(p, [0.0, wide], [24.4, 24.7], [0.0, 0.2]);
                let step = wide / count as f64;
                for k in 0..=count {
                    let u = (step * k as f64).clamp(0.4, wide - 0.4);
                    self.block_on(p, [u - 0.35, u + 0.35], [ROOF, EAVES - 1.1], [0.0, 0.18]);
                }
            }
            if k % 2 == 1 {
                continue;
            }
            // The gable, its coping and what stands on it.
            let m = wide / 2.0;
            self.of(RENDER)
                .slabs(p, &[[0.0, EAVES], [wide, EAVES], [m, RIDGE]], 0.0);
            for way in [-1.0, 1.0] {
                self.of(SAND)
                    .coping(p, [m + way * (m + 0.3), EAVES], [m, RIDGE], 0.6);
                self.urn(p, m + way * (m - 0.6), EAVES + 0.4, 2.2);
                let lamp = self.trim(Trim::Lamp, 1);
                for k in 1..if self.near { 8 } else { 1 } {
                    let t = f64::from(k) / 8.0;
                    let c = p.at(m + way * m * (1.0 - t), 0.0, 0.0);
                    let y = EAVES + (RIDGE - EAVES) * t + 0.75;
                    self.lathe(
                        [c[0], c[2]],
                        &[[0.12, y], [0.2, y + 0.25], [0.04, y + 0.5]],
                        6,
                        lamp,
                    );
                }
            }
            self.urn(p, m, RIDGE + 0.6, 3.6);
        }
        self.of(LEAD);
        let lead = self.stone();
        for way in [-1.0, 1.0] {
            let x = AXIS + way * (WIDE + 0.3);
            let slope = [
                [x, EAVES, STAGE[0]],
                [x, EAVES, STAGE[1]],
                [AXIS, RIDGE, STAGE[1]],
                [AXIS, RIDGE, STAGE[0]],
            ];
            self.shell(&slope, [way, 1.5, 0.0], lead);
        }
    }

    fn urn(&mut self, p: Place, u: f64, y: f64, tall: f64) {
        let c = p.at(u, 0.0, -0.1);
        self.of(CARVED);
        let stone = self.stone();
        let shape = [
            [0.26, 0.0],
            [0.26, 0.16],
            [0.12, 0.2],
            [0.1, 0.28],
            [0.2, 0.42],
            [0.22, 0.6],
            [0.1, 0.68],
            [0.16, 0.78],
            [0.13, 0.9],
            [0.01, 1.0],
        ];
        let shape = shape.map(|[r, h]| [r * tall, y + h * tall]);
        if self.near {
            self.lathe([c[0], c[2]], &shape, 8, stone);
        } else {
            self.lathe([c[0], c[2]], &[shape[0], shape[9]], 3, stone);
        }
    }

    fn far_end(&mut self) {
        let p = Place {
            o: [AXIS, BACK],
            u: [-1.0, 0.0],
            n: [0.0, 1.0],
        };
        let light = Window {
            u: 0.0,
            half: 0.7,
            y: [3.2, 6.6],
            deep: 0.35,
            lace: Lace::Sash,
        };
        let u = [-HALF, HALF];
        self.of(RUSTIC).bays(p, u, 13, [-3.0, 8.6], light);
        self.of(RENDER).bays(
            p,
            u,
            13,
            [8.6, 15.6],
            Window {
                y: [10.3, 14.0],
                ..light
            },
        );
        self.of(RENDER).bays(
            p,
            u,
            13,
            [15.6, LEDGE],
            Window {
                half: 0.55,
                y: [16.6, 18.1],
                ..light
            },
        );
        self.of(SAND).block_on(p, u, [8.6, 9.05], [-0.3, 0.3]);
        self.bracketed(p, u, [LEDGE - 0.3, ROOF], 1.0, 1.3);
        self.parade(p.moved(0.0, 0.2), u, ROOF);
    }

    /// The whole house.
    pub(super) fn theatre(&mut self, terrain: &Terrain) {
        // The square falls to one side. The steps climb from its lowest corner, and at
        // the highest one a good part of them still shows.
        let ground: Vec<f64> = [-17.0, 0.0, 17.0]
            .map(|x| self.f.plan(AXIS + x, -5.5))
            .map(|p| terrain.height(p) + KERB_M - self.f.y)
            .to_vec();
        let (low, high) = ground
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), g| (l.min(*g), h.max(*g)));
        let lift = (high - 0.75).max(0.0);
        self.f.y += lift;
        let low = (low - lift).min(0.0);
        let beside = [-HALF - 2.0, HALF + 2.0]
            .map(|x| terrain.height(self.f.plan(AXIS + x, 35.0)) + KERB_M - self.f.y);
        self.way_up(low);
        self.play_front();
        for way in [-1.0, 1.0] {
            self.porch(way);
        }
        if self.near {
            for (way, foot) in [(-1.0, beside[0]), (1.0, beside[1])] {
                self.flank(way, foot);
            }
            self.far_end();
        } else {
            let x = [AXIS - HALF, AXIS + HALF];
            self.wing(x, [-3.0, ROOF], [SIDE, BACK], [13.0, 19.0]);
        }
        // The flat roof between the rails, and the skylight before the hall.
        self.of(LEAD);
        let lead = self.stone();
        let flat = |m: &mut Self, x: P2, z: P2, y: f64, color: [u8; 4]| {
            let v = [
                [x[0], y, z[0]],
                [x[1], y, z[0]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ];
            m.face(Surface::Trim, &v, [0.0, 1.0, 0.0], color);
        };
        flat(
            self,
            [AXIS - FRONT, AXIS + FRONT],
            [3.0, SIDE],
            ROOF - 0.05,
            lead,
        );
        flat(
            self,
            [AXIS - HALF, AXIS + HALF],
            [SIDE, BACK],
            ROOF - 0.05,
            lead,
        );
        self.of(SKYLIGHT);
        let glass = self.stone();
        let (z, y) = ([15.0, 25.0], [ROOF + 0.3, ROOF + 1.6]);
        for (a, b, way) in [(z[0], 20.0, -1.0), (z[1], 20.0, 1.0)] {
            let v = [
                [AXIS - 6.0, y[0], a],
                [AXIS + 6.0, y[0], a],
                [AXIS + 6.0, y[1], b],
                [AXIS - 6.0, y[1], b],
            ];
            self.shell(&v, [0.0, 1.0, way], glass);
        }
        self.hall();
        self.stage();
        if self.near {
            self.house_walls(low);
        }
    }

    /// What a car hits besides the outline.
    fn house_walls(&mut self, low: f64) {
        // The steps are a slope, with a wall on each side.
        let count = steps_down(low) as f64;
        let foot = FLOOR - RISE * count;
        let (l, r, z) = (AXIS - 17.4, AXIS + 17.4, [TOP - TREAD * count, TOP]);
        let slope: [P3; 4] = [
            [l, foot, z[0]],
            [r, foot, z[0]],
            [r, FLOOR, z[1]],
            [l, FLOOR, z[1]],
        ];
        let flat: [P3; 4] = [
            [l, FLOOR, z[1]],
            [r, FLOOR, z[1]],
            [r, FLOOR, 0.4],
            [l, FLOOR, 0.4],
        ];
        for corners in [slope, flat] {
            let v = corners.map(|p| self.vertex(p, [0.0, 1.0, 0.0], [0.0; 2], [0; 4]));
            for t in quad(v) {
                self.block.collide(Surface::Concrete, t);
            }
        }
        for x in [l, l - 1.3, r, r + 1.3] {
            let v = [
                [x, foot - 1.0, z[0] - 0.2],
                [x, foot + 0.8, z[0] - 0.2],
                [x, FLOOR + 0.8, z[1]],
                [x, foot - 1.0, 0.4],
            ];
            let v = v.map(|p| self.vertex(p, [1.0, 0.0, 0.0], [0.0; 2], [0; 4]));
            for t in quad(v) {
                self.block.collide(Surface::Concrete, t);
            }
        }
    }
}

/// Width and strokes of a Roman capital one unit tall.
pub(super) fn glyph(c: char) -> (f64, Vec<[P2; 2]>) {
    let line = |points: &[P2]| points.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>();
    let join = |parts: &[&[P2]]| parts.iter().flat_map(|p| line(p)).collect::<Vec<_>>();
    match c {
        'A' => (
            0.8,
            join(&[
                &[[0.0, 0.0], [0.4, 1.0], [0.8, 0.0]],
                &[[0.16, 0.36], [0.64, 0.36]],
            ]),
        ),
        'B' => (
            0.56,
            join(&[
                &[
                    [0.0, 0.0],
                    [0.0, 1.0],
                    [0.36, 1.0],
                    [0.5, 0.88],
                    [0.5, 0.66],
                    [0.36, 0.54],
                    [0.0, 0.54],
                ],
                &[
                    [0.36, 0.54],
                    [0.56, 0.4],
                    [0.56, 0.14],
                    [0.38, 0.0],
                    [0.0, 0.0],
                ],
            ]),
        ),
        'C' => (
            0.72,
            line(&[
                [0.72, 0.84],
                [0.5, 1.0],
                [0.2, 0.93],
                [0.0, 0.65],
                [0.0, 0.35],
                [0.2, 0.07],
                [0.5, 0.0],
                [0.72, 0.16],
            ]),
        ),
        'D' => (
            0.72,
            line(&[
                [0.0, 0.0],
                [0.0, 1.0],
                [0.38, 1.0],
                [0.66, 0.8],
                [0.72, 0.5],
                [0.66, 0.2],
                [0.38, 0.0],
                [0.0, 0.0],
            ]),
        ),
        'E' => (
            0.52,
            join(&[
                &[[0.52, 0.0], [0.0, 0.0], [0.0, 1.0], [0.52, 1.0]],
                &[[0.0, 0.52], [0.42, 0.52]],
            ]),
        ),
        'F' => (
            0.5,
            join(&[
                &[[0.0, 0.0], [0.0, 1.0], [0.5, 1.0]],
                &[[0.0, 0.52], [0.4, 0.52]],
            ]),
        ),
        'G' => (
            0.76,
            line(&[
                [0.74, 0.84],
                [0.5, 1.0],
                [0.24, 0.96],
                [0.02, 0.66],
                [0.02, 0.34],
                [0.24, 0.04],
                [0.5, 0.0],
                [0.76, 0.14],
                [0.76, 0.46],
                [0.46, 0.46],
            ]),
        ),
        'H' => (
            0.7,
            join(&[
                &[[0.0, 0.0], [0.0, 1.0]],
                &[[0.7, 0.0], [0.7, 1.0]],
                &[[0.0, 0.52], [0.7, 0.52]],
            ]),
        ),
        'I' => (0.0, line(&[[0.0, 0.0], [0.0, 1.0]])),
        'J' => (
            0.46,
            line(&[
                [0.46, 1.0],
                [0.46, 0.2],
                [0.3, 0.0],
                [0.12, 0.0],
                [0.0, 0.14],
            ]),
        ),
        'L' => (0.5, line(&[[0.0, 1.0], [0.0, 0.0], [0.5, 0.0]])),
        'M' => (
            0.9,
            line(&[[0.0, 0.0], [0.1, 1.0], [0.45, 0.1], [0.8, 1.0], [0.9, 0.0]]),
        ),
        'N' => (
            0.72,
            line(&[[0.0, 0.0], [0.0, 1.0], [0.72, 0.0], [0.72, 1.0]]),
        ),
        'O' => (
            0.84,
            line(&[
                [0.42, 1.0],
                [0.14, 0.88],
                [0.0, 0.5],
                [0.14, 0.12],
                [0.42, 0.0],
                [0.7, 0.12],
                [0.84, 0.5],
                [0.7, 0.88],
                [0.42, 1.0],
            ]),
        ),
        'P' => (
            0.52,
            line(&[
                [0.0, 0.0],
                [0.0, 1.0],
                [0.36, 1.0],
                [0.52, 0.86],
                [0.52, 0.62],
                [0.36, 0.48],
                [0.0, 0.48],
            ]),
        ),
        'R' => (
            0.6,
            join(&[
                &[
                    [0.0, 0.0],
                    [0.0, 1.0],
                    [0.36, 1.0],
                    [0.52, 0.86],
                    [0.52, 0.62],
                    [0.36, 0.48],
                    [0.0, 0.48],
                ],
                &[[0.3, 0.48], [0.6, 0.0]],
            ]),
        ),
        'S' => (
            0.52,
            line(&[
                [0.5, 0.86],
                [0.26, 1.0],
                [0.04, 0.84],
                [0.08, 0.62],
                [0.44, 0.42],
                [0.5, 0.18],
                [0.26, 0.0],
                [0.0, 0.14],
            ]),
        ),
        'T' => (
            0.66,
            join(&[&[[0.0, 1.0], [0.66, 1.0]], &[[0.33, 1.0], [0.33, 0.0]]]),
        ),
        'U' => (
            0.66,
            line(&[
                [0.0, 1.0],
                [0.0, 0.26],
                [0.16, 0.03],
                [0.33, 0.0],
                [0.5, 0.03],
                [0.66, 0.26],
                [0.66, 1.0],
            ]),
        ),
        'V' => (0.76, line(&[[0.0, 1.0], [0.38, 0.0], [0.76, 1.0]])),
        _ => (0.5, Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_of_the_front_is_drawn() {
        for c in "THEATROMVNICIPALMVSICADRAMAFERROSOROCABANA".chars() {
            let (wide, strokes) = glyph(c);
            assert!(!strokes.is_empty(), "{c}");
            for p in strokes.iter().flatten() {
                assert!(
                    (0.0..=wide).contains(&p[0]) && (0.0..=1.0).contains(&p[1]),
                    "{c}"
                );
            }
        }
    }
}
