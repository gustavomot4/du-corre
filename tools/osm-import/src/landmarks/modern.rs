//! The concrete and the glass of the avenue: the broadcaster with its wall of
//! letters, its stairs and its mast, and the block with the white louvres. Plans
//! come from OpenStreetMap, heights from the survey of the city; the rest was
//! measured on photos (docs/mapa.md).

use std::f64::consts::PI;

use dc_world::Surface;

use super::masonry::{Stone, Wall};
use super::{Landmark, Model, P3, SIGN_BROADCASTER, WHITE_ON_NAVY, unit3};
use crate::buildings::{FRONT, Kind};
use crate::dressing::{self, Shelf, Trim};
use crate::geo::{P2, add, dist, draw, lerp, mul, sub, unit};
use crate::mesh::quad;

/// Walls of `landmark_looks.gdshaderinc`: the glass of the broadcaster, and its
/// sides with windows in rows.
const CURTAIN: u8 = 47;
const ROWS: u8 = 48;

/// `detail` of `Trim::Paint`.
const PAINT_MAST: u8 = 2;
const PAINT_STEEL: u8 = 3;
const PAINT_GREEN: u8 = 4;
const PAINT_YELLOW: u8 = 5;
const PAINT_BLUE: u8 = 6;
const PAINT_WHITE: u8 = 7;
const PAINT_DARK: u8 = 8;

/// The wall of letters: from left to right, its foot and its top, and how much its
/// foot stands behind the top.
const LETTERS_X: P2 = [32.2, 63.5];
const LETTERS_Y: P2 = [2.7, 18.0];
const LEAN: f64 = 1.8;

/// The part of a convex outline above `v` = 0.
fn above_ground(shape: &[P2]) -> Vec<P2> {
    let mut out = Vec::new();
    for (k, &a) in shape.iter().enumerate() {
        let b = shape[(k + 1) % shape.len()];
        if a[1] >= 0.0 {
            out.push(a);
        }
        if (a[1] < 0.0) != (b[1] < 0.0) {
            out.push(lerp(a, b, a[1] / (a[1] - b[1])));
        }
    }
    out
}

/// A straight stroke between two points, square at its ends.
fn stroke(a: P2, b: P2, half: f64) -> Vec<P2> {
    let d = unit(sub(b, a));
    let n = [-d[1] * half, d[0] * half];
    vec![sub(a, n), sub(b, n), add(b, n), add(a, n)]
}

/// Part of an oval ring, in pieces: `from` and `to` in half turns from the right.
fn ring(c: P2, r: P2, wide: f64, from: f64, to: f64, pieces: usize) -> Vec<Vec<P2>> {
    let at = |r: P2, k: usize| {
        let (s, co) = (PI * (from + (to - from) * k as f64 / pieces as f64)).sin_cos();
        [c[0] + r[0] * co, c[1] + r[1] * s]
    };
    let inner = [r[0] - wide, r[1] - wide];
    (0..pieces)
        .map(|k| vec![at(inner, k), at(r, k), at(r, k + 1), at(inner, k + 1)])
        .collect()
}

/// "GAROA" three times, one row under the other and the last one sunk into the
/// sidewalk, with an A as tall as two rows. Metres from the lower left corner, and how
/// far each piece stands out.
fn letters() -> Vec<(Vec<P2>, f64)> {
    let mut out = Vec::new();
    for (row, (c, deep)) in [(9.7, 0.34), (4.1, 0.26), (-1.5, 0.18)]
        .into_iter()
        .enumerate()
    {
        let mut add = |shape: Vec<P2>| {
            let shape = above_ground(&shape);
            if shape.len() > 2 {
                out.push((shape, deep));
            }
        };
        // G: a round back, two arms and a tongue.
        for piece in ring([5.0, c], [4.0, 2.75], 1.35, 0.5, 1.5, 7) {
            add(piece);
        }
        add(stroke([3.4, c - 0.35], [5.0, c - 0.35], 0.55));
        add(stroke([4.55, c - 2.7], [4.55, c + 0.2], 0.45));
        // R: a stem, a bowl and a leg.
        add(stroke([13.4, c - 2.75], [13.4, c + 2.75], 0.75));
        for piece in ring([14.8, c + 1.15], [2.5, 1.6], 1.05, -0.5, 0.5, 6) {
            add(piece);
        }
        for y in [c + 2.22, c + 0.08] {
            add(stroke([13.8, y], [14.9, y], 0.52));
        }
        add(stroke([14.6, c - 0.2], [16.6, c - 2.75], 0.72));
        // O.
        for piece in ring([20.4, c], [2.9, 2.75], 1.3, 0.0, 2.0, 12) {
            add(piece);
        }
        for a in [8.6, 27.0] {
            if row == 0 {
                add(stroke([a - 3.1, 2.4], [a - 0.35, 14.0], 0.8));
                add(stroke([a + 0.35, 14.0], [a + 3.1, 2.4], 0.8));
                add(vec![[a - 1.13, 13.9], [a + 1.13, 13.9], [a, 14.9]]);
                add(stroke([a - 1.9, 7.4], [a + 1.9, 7.4], 0.75));
            } else {
                let top = c + 2.6;
                add(stroke([a - 1.5, c - 2.4], [a - 0.2, top], 0.5));
                add(stroke([a + 0.2, top], [a + 1.5, c - 2.4], 0.5));
                add(stroke([a - 2.7, c - 1.3], [a + 2.7, c - 1.3], 0.6));
            }
        }
    }
    out
}

impl Model<'_> {
    pub(super) fn broadcaster(&mut self, foot: f64) {
        const TOP: f64 = 85.0;
        /// Of the part on the right and of the wing at the back.
        const RIGHT_TOP: f64 = 50.3;
        const BACK_TOP: f64 = 47.6;
        const GLASS: f64 = 4.4;
        let concrete = self.dressed(Stone::Boards);
        let roof = self.trim(Trim::Concrete, 0);
        let (left, turn, right) = (3.9, 41.0, 63.5);

        // The glass, over the stairs and behind the letters.
        self.pane(
            [[left, GLASS], [turn, GLASS]],
            [0.0, -1.0],
            [13.0, TOP],
            CURTAIN,
        );
        self.pane(
            [[turn, GLASS], [right, GLASS]],
            [0.0, -1.0],
            [16.5, RIGHT_TOP],
            CURTAIN,
        );
        let plain = |a: P2, b: P2, y: P2| (Wall::new(a, b), y);
        for (wall, y) in [
            plain([left, 51.0], [left, GLASS], [foot, TOP]),
            plain([right, GLASS - 3.0], [right, 51.8], [foot, RIGHT_TOP]),
            plain([turn, GLASS], [turn, 14.0], [RIGHT_TOP, TOP]),
        ] {
            self.oblong(wall, [0.0, wall.long], y, 0.0, concrete);
        }
        for (a, b, out, y) in [
            ([turn, 14.0], [turn, 51.0], [1.0, 0.0], [RIGHT_TOP, TOP]),
            ([turn, 51.0], [left, 51.0], [0.0, 1.0], [BACK_TOP, TOP]),
            ([right, 51.8], [turn, 51.8], [0.0, 1.0], [foot, RIGHT_TOP]),
            ([turn, 51.8], [turn, 110.7], [1.0, 0.0], [foot, BACK_TOP]),
            (
                [left + 2.2, 110.7],
                [left + 2.2, 51.0],
                [-1.0, 0.0],
                [foot, BACK_TOP],
            ),
            (
                [turn, 110.7],
                [left + 2.2, 110.7],
                [0.0, 1.0],
                [10.0, BACK_TOP],
            ),
            ([47.0, 118.6], [0.0, 118.6], [0.0, 1.0], [foot, 10.2]),
            ([47.0, 110.7], [47.0, 118.6], [1.0, 0.0], [foot, 10.2]),
            ([0.0, 118.6], [0.0, 110.3], [-1.0, 0.0], [foot, 10.2]),
        ] {
            self.pane([a, b], out, y, ROWS);
        }
        for (x, z, y) in [
            ([left, turn], [GLASS, 51.0], TOP),
            ([turn, right], [GLASS, 51.8], RIGHT_TOP),
            ([left + 2.2, turn], [51.0, 110.7], BACK_TOP),
            ([0.0, 47.0], [110.3, 118.6], 10.2),
        ] {
            self.flat(x, z, y, 1.0, roof);
            self.mouldings(x, z, &[([y - 0.2, y + 0.9], 0.02)], concrete);
            self.flat(x, z, y + 0.9, 1.0, roof);
        }
        self.wall_of_letters(GLASS);
        self.grand_stairs([left, LETTERS_X[0]], GLASS);

        // The machines, and what everybody looks for from the other end of the avenue.
        let louvres = self.trim(Trim::Slats, 0);
        self.cuboid([10.0, 36.0], [TOP + 0.9, TOP + 7.6], [12.0, 38.0], louvres);
        self.great_mast([23.0, 25.0], TOP + 7.6);
    }

    /// A flat roof, looking up or down.
    pub(super) fn flat(&mut self, x: P2, z: P2, y: f64, up: f64, color: [u8; 4]) {
        let corners = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        self.face(
            Surface::Trim,
            &corners.map(|p| [p[0], y, p[1]]),
            [0.0, up, 0.0],
            color,
        );
    }

    fn wall_of_letters(&mut self, behind: f64) {
        let concrete = self.dressed(Stone::Boards);
        let proud = self.dressed(Stone::Letters);
        let [x0, x1] = LETTERS_X;
        let tall = LETTERS_Y[1] - LETTERS_Y[0];
        // `u` along the wall, `v` above its foot, `out` in front of it.
        let at = |u: f64, v: f64, out: f64| -> P3 {
            [
                x0 + u,
                LETTERS_Y[0] + v,
                0.2 + LEAN * (1.0 - v / tall) - out,
            ]
        };
        let long = x1 - x0;
        let front = [
            at(1.9, 0.0, 0.0),
            at(long, 0.0, 0.0),
            at(long, tall, 0.0),
            at(0.0, tall, 0.0),
        ];
        let toward = [0.0, -0.1, -1.0];
        self.face(Surface::Trim, &front, toward, concrete);
        for (u, out) in [([1.9, 0.0], -1.0), ([long, long], 1.0)] {
            let (low, high) = (at(u[0], 0.0, 0.0), at(u[1], tall, 0.0));
            let side = [
                low,
                high,
                [high[0], high[1], behind],
                [low[0], low[1], behind],
            ];
            self.face(Surface::Trim, &side, [out, 0.0, 0.0], concrete);
        }
        let top = [
            front[3],
            front[2],
            [x1, LETTERS_Y[1], behind],
            [x0, LETTERS_Y[1], behind],
        ];
        self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], concrete);
        let under = [
            front[0],
            front[1],
            [x1, LETTERS_Y[0], behind],
            [x0 + 1.9, LETTERS_Y[0], behind],
        ];
        self.face(Surface::Trim, &under, [0.0, -1.0, 0.0], concrete);
        for (shape, deep) in letters() {
            let lifted: Vec<P3> = shape.iter().map(|p| at(p[0], p[1], deep)).collect();
            self.face(Surface::Trim, &lifted, toward, proud);
            if !self.near {
                continue;
            }
            let n = shape.len() as f64;
            let middle = shape
                .iter()
                .fold([0.0; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
            for (k, a) in shape.iter().enumerate() {
                let b = shape[(k + 1) % shape.len()];
                let away = sub(lerp(*a, b, 0.5), middle);
                let edge = [
                    at(a[0], a[1], 0.0),
                    at(b[0], b[1], 0.0),
                    at(b[0], b[1], deep),
                    at(a[0], a[1], deep),
                ];
                self.face(Surface::Trim, &edge, [away[0], away[1], 0.0], concrete);
            }
        }

        // The glass it stands on, between posts that lean like it, and the plants.
        let foot = 2.6;
        self.pane(
            [[x0 + 1.9, foot], [x1, foot]],
            [0.0, -1.0],
            [-0.6, LETTERS_Y[0]],
            Landmark::GlassTower as u8,
        );
        if self.near {
            let mut u = 2.0;
            while u < long {
                self.bar(
                    [x0 + u, 0.0, foot - 0.1],
                    [x0 + u + 0.55, LETTERS_Y[0], 1.7],
                    0.09,
                    concrete,
                );
                u += 2.9;
            }
        }
        let bed = self.dressed(Stone::Boards);
        self.cuboid([x0 + 3.0, x1 - 1.0], [-0.4, 0.42], [0.25, 1.5], bed);
        let hedge = self.trim(Trim::Hedge, 0);
        self.cuboid([x0 + 3.1, x1 - 1.1], [0.42, 0.95], [0.35, 1.4], hedge);
    }

    /// Up to the first floor in the open, under a slab as wide as they are.
    fn grand_stairs(&mut self, x: P2, front: f64) {
        const LANDING: f64 = 4.2;
        const CEILING: f64 = 11.6;
        const DEEP: f64 = 17.0;
        let stone = self.dressed(Stone::Plinth);
        let concrete = self.dressed(Stone::Boards);
        let dark = self.dressed(Stone::BrownGranite);
        let z = [1.0, 9.6];
        let steps = if self.near { 26 } else { 1 };
        let (run, rise) = ((z[1] - z[0]) / f64::from(steps), LANDING / f64::from(steps));
        for k in 0..steps {
            let (d, h) = (z[0] + run * f64::from(k), rise * f64::from(k + 1));
            // The first one goes down to a sidewalk that slopes.
            let low = if k == 0 { -0.8 } else { h - rise };
            let riser = [[x[0], low, d], [x[1], low, d], [x[1], h, d], [x[0], h, d]];
            self.face(Surface::Trim, &riser, [0.0, 0.0, -1.0], stone);
            self.flat(x, [d, d + run], h, 1.0, stone);
        }
        self.flat(x, [z[1], DEEP], LANDING, 1.0, stone);
        // The hall behind them, all glass, and its dark sides.
        self.pane(
            [[x[0], DEEP], [x[1], DEEP]],
            [0.0, -1.0],
            [LANDING, CEILING],
            Landmark::GlassTower as u8,
        );
        for (x, near, out) in [(x[0] + 0.5, 0.6, 1.0), (x[1] + 0.02, 2.1, -1.0)] {
            let side = [
                [x, -0.8, near],
                [x, -0.8, DEEP],
                [x, CEILING, DEEP],
                [x, CEILING, near],
            ];
            self.face(Surface::Trim, &side, [out, 0.0, 0.0], dark);
        }
        // Between them and the slanted end of the wall of letters.
        let gap = [
            [x[1], -0.8, 2.1],
            [x[1] + 1.95, -0.8, 2.1],
            [x[1] + 1.95, LETTERS_Y[0], 2.1],
            [x[1], LETTERS_Y[1], 2.1],
        ];
        self.face(Surface::Trim, &gap, [0.0, 0.0, -1.0], concrete);
        // The end of the side wall, which is what is seen of it from the sidewalk.
        self.cuboid(
            [x[0], x[0] + 0.5],
            [-0.5, CEILING],
            [0.6, front + 0.1],
            concrete,
        );
        // The slab over it all.
        let slab = [CEILING, CEILING + 1.5];
        self.cuboid(
            [x[0] - 0.4, x[1] + 1.3],
            slab,
            [-1.7, front + 0.2],
            concrete,
        );
        self.flat(x, [front, DEEP], CEILING, -1.0, concrete);
        self.sign(
            [x[1] - 9.2, 0.0, -1.76],
            [x[1] - 0.4, 0.0, -1.76],
            [slab[0] + 0.25, slab[1] - 0.25],
            SIGN_BROADCASTER,
            WHITE_ON_NAVY,
            false,
        );
        if self.near {
            for k in 0..5 {
                let u = lerp([x[0] + 1.4, 0.0], [x[1] - 0.8, 0.0], f64::from(k) / 4.0)[0];
                self.steel_rail([u, 0.0, z[0]], [u, LANDING, z[1]]);
            }
        }
    }

    /// Two pipes on posts, white.
    fn steel_rail(&mut self, a: P3, b: P3) {
        let steel = self.trim(Trim::Paint, PAINT_STEEL);
        let at = |t: f64| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        for k in 0..=5 {
            let p = at(f64::from(k) / 5.0);
            self.cuboid(
                [p[0] - 0.03, p[0] + 0.03],
                [p[1], p[1] + 1.0],
                [p[2] - 0.03, p[2] + 0.03],
                steel,
            );
        }
        for up in [0.55, 1.0] {
            let raised = |p: P3| [p[0], p[1] + up, p[2]];
            self.bar(raised(a), raised(b), 0.035, steel);
        }
    }

    /// Four legs wide apart that meet high up, braced and with platforms, painted red
    /// and white; a thin lattice goes on from there.
    fn great_mast(&mut self, [cx, cz]: P2, foot: f64) {
        const LEVELS: [P2; 5] = [
            [0.0, 7.6],
            [15.0, 5.0],
            [29.0, 3.1],
            [41.0, 1.9],
            [51.0, 1.3],
        ];
        const THIN: [P2; 4] = [[51.0, 1.3], [66.0, 0.75], [80.0, 0.32], [90.0, 0.10]];
        const SIDES: [P2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let red = self.trim(Trim::Paint, PAINT_MAST);
        let at =
            |[h, r]: P2, k: usize| [cx + r * SIDES[k % 4][0], foot + h, cz + r * SIDES[k % 4][1]];
        for w in LEVELS.windows(2) {
            let (low, high) = (w[0], w[1]);
            let thick = 0.09 + 0.022 * low[1];
            for k in 0..4 {
                self.bar(at(low, k), at(high, k), thick, red);
                if self.near {
                    self.bar(at(low, k), at(high, k + 1), thick * 0.5, red);
                    self.bar(at(low, k + 1), at(high, k), thick * 0.5, red);
                }
                self.bar(at(high, k), at(high, k + 1), thick * 0.6, red);
            }
        }
        let dark = self.trim(Trim::Metal, 0);
        for [h, r] in [LEVELS[2], LEVELS[3], LEVELS[4], THIN[1]] {
            let r = r + 0.55;
            self.cuboid(
                [cx - r, cx + r],
                [foot + h, foot + h + 0.25],
                [cz - r, cz + r],
                dark,
            );
        }
        self.lattice([cx, cz], foot, &THIN);
        let lamp = self.trim(Trim::Lamp, super::RED_LAMP);
        for (h, r) in [(29.0, 3.9), (51.0, 2.0), (90.0, 0.25)] {
            let h = foot + h + 0.3;
            self.cuboid(
                [cx - r, cx - r + 0.5],
                [h, h + 0.5],
                [cz - r, cz - r + 0.5],
                lamp,
            );
        }
    }

    /// Four faces of latticework that go through these heights and half widths.
    pub(super) fn lattice(&mut self, [cx, cz]: P2, foot: f64, levels: &[P2]) {
        let color = dressing::paint(
            self.landmark as u8,
            Trim::Metal,
            super::LATTICE,
            Kind::Landmark,
        );
        let mut cell = 0.0;
        for w in levels.windows(2) {
            let ([h0, r0], [h1, r1]) = (w[0], w[1]);
            let cells = ((h1 - h0) / (r0 + r1)).round().max(1.0);
            for (dx, dz) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                let (sx, sz): (f64, f64) = (-dz, dx);
                let corner = |r: f64, h: f64, k: f64, u: f64, v: f64| {
                    self.vertex(
                        [cx + r * (dx + k * sx), foot + h, cz + r * (dz + k * sz)],
                        [dx, 0.0, dz],
                        [u, v],
                        color,
                    )
                };
                let v = [
                    corner(r0, h0, -1.0, 0.0, cell),
                    corner(r0, h0, 1.0, 1.0, cell),
                    corner(r1, h1, 1.0, 1.0, cell + cells),
                    corner(r1, h1, -1.0, 0.0, cell + cells),
                ];
                for t in quad(v) {
                    self.block.draw(Surface::Bars, t);
                }
            }
            cell += cells;
        }
    }

    /// Four faces of dark mesh that lean in, on a tray of concrete that rests on arms
    /// over an open floor.
    pub(super) fn pyramid(&mut self, ground: f64) {
        const TRAY: f64 = 7.3;
        const TOP: f64 = 99.5;
        let [w, d] = self.f.size;
        // How far each side stands out at the foot: left, right, front, back.
        let (l, r, f, b) = (3.0, 12.0, 16.0, 0.0);
        let rows = if self.near { 24 } else { 8 };
        let color = [self.landmark as u8, Kind::Landmark as u8 | FRONT, 199, 32];
        let ring = |t: f64| {
            let s = 1.0 - t;
            [
                [-l * s, -f * s],
                [w + r * s, -f * s],
                [w + r * s, d + b * s],
                [-l * s, d + b * s],
            ]
        };
        let rise = TOP - TRAY;
        let normals = [
            [0.0, f, -rise],
            [rise, r, 0.0],
            [0.0, b, rise],
            [-rise, l, 0.0],
        ]
        .map(unit3);
        for row in 0..rows {
            let t = [row, row + 1].map(|k| f64::from(k) / f64::from(rows));
            let (low, high) = (ring(t[0]), ring(t[1]));
            let y = t.map(|t| TRAY + t * rise);
            for k in 0..4 {
                let n = (k + 1) % 4;
                // The lines lean with the edges.
                let wide = dist(ring(0.0)[k], ring(0.0)[n]);
                let v = [
                    (low[k], y[0], 0.0),
                    (low[n], y[0], wide),
                    (high[n], y[1], wide),
                    (high[k], y[1], 0.0),
                ]
                .map(|(p, h, u)| self.vertex([p[0], h, p[1]], normals[k], [u, h], color));
                for t in quad(v) {
                    self.block.draw(Surface::Facade, t);
                }
            }
        }
        // A strip of steel down each edge.
        let steel = self.trim(Trim::Paint, PAINT_STEEL);
        let (low, high) = (ring(0.0), ring(1.0));
        for k in 0..2 {
            self.bar(
                [low[k][0], TRAY, low[k][1]],
                [high[k][0], TOP, high[k][1]],
                0.09,
                steel,
            );
        }
        let dark = self.trim(Trim::Metal, 0);
        self.cuboid([0.0, w], [TOP - 0.2, TOP], [0.0, d], dark);
        self.cuboid([w * 0.25, w * 0.75], [TOP, TOP + 4.5], [3.0, 14.0], dark);
        self.mast([w * 0.5, 8.0], TOP + 4.5, 12.0, [0.5, 0.15]);

        // The tray and its arms.
        let concrete = self.dressed(Stone::Boards);
        let (x, z) = ([-l - 0.7, w + r + 0.7], [-f - 1.0, d]);
        self.cuboid(x, [TRAY - 1.0, TRAY], z, concrete);
        let arms = 5;
        let wall = -7.0;
        for k in 0..arms {
            let c = lerp(
                [x[0] + 1.6, 0.0],
                [x[1] - 1.6, 0.0],
                f64::from(k) / f64::from(arms - 1),
            )[0];
            // Thin at the edge, deep where it meets its pillar.
            let side = [
                [z[0] + 0.2, TRAY - 1.0],
                [z[0] + 0.2, TRAY - 1.5],
                [wall - 1.0, 2.6],
                [wall - 1.0, ground],
                [wall + 1.4, ground],
                [wall + 1.4, TRAY - 1.0],
            ];
            for out in [-1.0, 1.0] {
                let x = c + out * 0.5;
                let sheet: Vec<P3> = side.iter().map(|p| [x, p[1], p[0]]).collect();
                self.face(Surface::Trim, &sheet[..3], [out, 0.0, 0.0], concrete);
                let rest = [sheet[0], sheet[2], sheet[4], sheet[5]];
                self.face(Surface::Trim, &rest, [out, 0.0, 0.0], concrete);
                self.face(Surface::Trim, &sheet[2..5], [out, 0.0, 0.0], concrete);
            }
            for n in 0..3 {
                let (a, b) = (side[n], side[n + 1]);
                let edge = [
                    [c - 0.5, a[1], a[0]],
                    [c + 0.5, a[1], a[0]],
                    [c + 0.5, b[1], b[0]],
                    [c - 0.5, b[1], b[0]],
                ];
                self.face(Surface::Trim, &edge, [0.0, -0.4, -1.0], concrete);
            }
        }
        // The hall under it, and what lights the mesh.
        self.box_of(
            [x[0] + 1.0, x[1] - 1.0],
            [wall + 1.4, d],
            [ground, TRAY - 1.0],
            Landmark::GlassTower as u8,
        );
        self.stop(
            Wall::new([x[0] + 1.0, wall - 1.0], [x[1] - 1.0, wall - 1.0]),
            [ground, TRAY],
        );
        if self.near {
            for k in 0..6 {
                let u = lerp([x[0] + 3.0, 0.0], [x[1] - 2.0, 0.0], f64::from(k) / 5.0)[0];
                self.bar(
                    [u, TRAY, z[0] + 0.3],
                    [u + 0.5, TRAY + 0.5, z[0] - 0.7],
                    0.03,
                    dark,
                );
                self.cuboid(
                    [u + 0.25, u + 0.75],
                    [TRAY + 0.45, TRAY + 0.7],
                    [z[0] - 0.9, z[0] - 0.6],
                    dark,
                );
            }
            self.flag([x[0] - 1.6, z[0] - 0.6], 0.0);
            self.lathe(
                [x[0] - 3.4, z[0] - 0.6],
                &[[0.07, 0.0], [0.04, 9.6]],
                6,
                steel,
            );
        }
    }

    /// Behind the pyramid and as tall as it, wider on the left: floors with pale edges
    /// beside an end of polished granite.
    pub(super) fn brown_slab(&mut self, foot: f64) {
        const TOP: f64 = 104.0;
        const STOREY: f64 = 5.6;
        let stone = self.dressed(Stone::BrownGranite);
        let pale = self.dressed(Stone::Letters);
        let window = self.trim(Trim::Window, 0);
        let [w, d] = self.f.size;
        // The end that sticks out towards the avenue, and the rest.
        let (left, turn) = (-9.5, -5.6);
        for (x, z) in [([left, turn], [-3.6, d]), ([turn, w], [0.0, d])] {
            for wall in Wall::round(x, z) {
                self.oblong(wall, [0.0, wall.long], [foot, TOP], 0.0, stone);
            }
        }
        self.flat([left, w], [-3.6, d], TOP, 1.0, self.trim(Trim::Concrete, 0));
        // The floors in between.
        let front = Wall::new([turn, 0.0], [w, 0.0]);
        let floors = ((TOP - 9.0) / STOREY) as usize;
        for n in 1..floors {
            let y = STOREY * n as f64 + 3.0;
            self.oblong(
                front,
                [0.0, front.long],
                [y + 2.6, y + STOREY],
                0.02,
                window,
            );
            if self.near {
                self.lump(front, [0.0, front.long], [y, y + 2.6], [0.0, 0.9], pale);
            } else {
                self.oblong(front, [0.0, front.long], [y, y + 2.6], 0.03, pale);
            }
        }
        // The grille of the machines on top.
        let louvres = self.trim(Trim::Slats, 0);
        self.oblong(front, [0.0, front.long], [TOP - 8.0, TOP], 0.04, louvres);
    }

    /// What goes round the shops of the block and what stands on its terrace.
    pub(super) fn podium(&mut self) {
        /// Of the box of louvres, over the sidewalk.
        const OUT: f64 = 1.25;
        const LOUVRES: P2 = [6.4, 13.7];
        const SLATS: usize = 12;
        const TERRACE: f64 = 14.4;
        let [w, d] = self.f.size;
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let post = self.dressed(Stone::BluePost);
        let round = Wall::round([-OUT, w + OUT], [-OUT, d + OUT]);
        for wall in round {
            let all = [-0.22, wall.long + 0.22];
            // The floor and the roof of the box.
            self.lump(
                wall,
                all,
                [LOUVRES[0] - 0.35, LOUVRES[0]],
                [-OUT, 0.22],
                white,
            );
            self.lump(wall, all, [LOUVRES[1], TERRACE], [-OUT, 0.22], white);
            let every = (LOUVRES[1] - LOUVRES[0]) / SLATS as f64;
            for k in 1..SLATS {
                let y = LOUVRES[0] + every * k as f64;
                self.lump(wall, all, [y - 0.07, y + 0.07], [-0.12, 0.22], white);
            }
            // The canopy of the shops leans outwards.
            let (low, high) = (0.9, 1.75);
            let at = |u: f64, y: f64, out: f64| wall.at(u, y, out);
            let (a, b) = (-low, wall.long + low);
            let (c, e) = (-high, wall.long + high);
            let fascia = [
                at(a, 3.75, low),
                at(b, 3.75, low),
                at(e, 4.9, high),
                at(c, 4.9, high),
            ];
            let n = wall.normal();
            self.face(Surface::Trim, &fascia, [n[0], -0.4, n[2]], white);
            let under = [
                at(a, 3.75, low),
                at(b, 3.75, low),
                at(wall.long, 3.75, -OUT),
                at(0.0, 3.75, -OUT),
            ];
            let lamps = self.trim(Trim::Canopy, 0);
            self.face(Surface::Trim, &under, [0.0, -1.0, 0.0], lamps);
            let over = [
                at(c, 4.9, high),
                at(e, 4.9, high),
                at(wall.long, 4.9, -OUT),
                at(0.0, 4.9, -OUT),
            ];
            self.face(Surface::Trim, &over, [0.0, 1.0, 0.0], white);
            if self.near {
                let bays = (wall.long / 2.95).round();
                for k in 0..=bays as usize {
                    let u = wall.long * k as f64 / bays;
                    self.lump(wall, [u - 0.08, u + 0.08], LOUVRES, [-0.5, -0.12], white);
                    if k % 3 == 1 {
                        self.lump(
                            wall,
                            [u - 0.35, u + 0.35],
                            [4.9, LOUVRES[0] - 0.35],
                            [-OUT, -OUT + 0.5],
                            post,
                        );
                    }
                }
            }
        }
        self.pavilions(TERRACE);
    }

    fn pavilions(&mut self, y: f64) {
        let [w, d] = self.f.size;
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let floor = self.trim(Trim::Concrete, 0);
        let glass = Landmark::GlassTower as u8;
        // Over the roof that any body has.
        self.flat([-1.4, w + 1.4], [-1.4, d + 1.4], y + 0.05, 1.0, floor);
        if self.near {
            for wall in Wall::round([-0.9, w + 0.9], [-0.9, d + 0.9]) {
                let steel = self.trim(Trim::Paint, PAINT_STEEL);
                let posts = (wall.long / 2.95).round();
                for k in 0..posts as usize {
                    let u = wall.long * k as f64 / posts;
                    self.lump(wall, [u - 0.03, u + 0.03], [y, y + 1.0], [0.0, 0.06], steel);
                }
                for up in [0.35, 0.65, 1.0] {
                    let rail = [y + up - 0.03, y + up + 0.03];
                    self.lump(wall, [0.0, wall.long], rail, [0.0, 0.06], steel);
                }
            }
        }
        // The long pavilion: glass far behind a row of columns, and a thin roof.
        let (x, z) = ([50.0, 105.0], [3.4, 15.0]);
        let roof = [y + 3.7, y + 4.15];
        self.cuboid(x, roof, z, white);
        let hall = ([x[0] + 1.0, x[1] - 6.0], [z[0] + 3.2, z[1]]);
        self.box_of(hall.0, hall.1, [y, roof[0]], glass);
        for k in 0..10 {
            let u = x[0] + 1.2 + f64::from(k) * 5.8;
            self.lathe([u, z[0] + 0.9], &[[0.2, y], [0.2, roof[0]]], 8, white);
        }
        // The white box in the air, open to the terrace at its end.
        let (x, z) = ([10.0, 57.0], [1.6, 14.6]);
        let box_y = [y + 2.5, y + 8.6];
        for wall in Wall::round(x, z) {
            self.lump(wall, [0.0, wall.long], box_y, [-0.3, 0.0], white);
        }
        self.flat(x, z, box_y[1], 1.0, floor);
        self.flat(x, z, box_y[0], -1.0, white);
        self.pane(
            [[x[1] + 0.02, z[0] + 0.9], [x[1] + 0.02, z[1] - 0.9]],
            [1.0, 0.0],
            [box_y[0] + 0.6, box_y[1] - 0.8],
            glass,
        );
        self.box_of(
            [x[0] + 6.0, x[1] - 4.0],
            [z[0] + 5.0, z[1]],
            [y, box_y[0]],
            glass,
        );
        for k in 0..8 {
            let u = x[0] + 1.4 + f64::from(k) * 6.3;
            self.lathe([u, z[0] + 1.0], &[[0.2, y], [0.2, box_y[0]]], 8, white);
        }

        // The dome over the ramps, between them and the tower.
        let c = [w * 0.5, 33.0];
        let r = 9.0;
        let n = if self.near { 8 } else { 4 };
        let sides = if self.near { 20 } else { 10 };
        let profile: Vec<P2> = (0..=n)
            .map(|k| {
                let (s, co) = (f64::from(k) * PI / 2.0 / f64::from(n)).sin_cos();
                [r * co, y + 0.6 + r * 0.62 * s]
            })
            .collect();
        self.lathe(c, &[[r + 0.3, y], [r + 0.3, y + 0.6]], sides, floor);
        let copper = self.trim(Trim::Copper, 1);
        self.lathe(c, &profile, sides, copper);

        // Bushes at the corner of the Rua Augusta, and the flag.
        let leaf = self.trim(Trim::Hedge, 0);
        for k in 0..14u64 {
            let at = |n: u64| draw(0xC0_4A_11, k * 4 + n);
            let r = 0.9 + 1.0 * at(0);
            let c = [w - 2.6 - 14.0 * at(1), 2.6 + 9.0 * at(2)];
            let tall = r * (1.0 + 0.5 * at(3));
            let blob = [
                [r * 0.75, y],
                [r, y + tall * 0.45],
                [r * 0.7, y + tall * 0.85],
                [0.05, y + tall],
            ];
            self.lathe(c, &blob, if self.near { 8 } else { 5 }, leaf);
        }
        self.flag([w - 7.0, 1.2], y);
    }

    /// Upright walls round a box, all of one look.
    fn box_of(&mut self, x: P2, z: P2, y: P2, look: u8) {
        for wall in Wall::round(x, z) {
            let out = wall.out();
            let end = add(wall.from, mul(wall.way, wall.long));
            self.pane([wall.from, end], out, y, look);
        }
    }

    /// Green, yellow and blue, on a pole.
    pub(super) fn flag(&mut self, [x, z]: P2, foot: f64) {
        let steel = self.trim(Trim::Paint, PAINT_STEEL);
        self.lathe([x, z], &[[0.07, foot], [0.04, foot + 11.0]], 6, steel);
        if !self.near {
            return;
        }
        let (low, tall, long) = (foot + 8.4, 2.4, 3.4);
        let middle = [x + 0.1 + long / 2.0, low + tall / 2.0];
        let diamond = [
            [middle[0] - long * 0.42, middle[1]],
            [middle[0], middle[1] - tall * 0.38],
            [middle[0] + long * 0.42, middle[1]],
            [middle[0], middle[1] + tall * 0.38],
        ];
        let disc: Vec<P2> = (0..12)
            .map(|k| {
                let (s, c) = (f64::from(k) * PI / 6.0).sin_cos();
                [middle[0] + tall * 0.24 * c, middle[1] + tall * 0.24 * s]
            })
            .collect();
        let sheet = [
            [x + 0.1, low],
            [x + 0.1 + long, low],
            [x + 0.1 + long, low + tall],
            [x + 0.1, low + tall],
        ];
        for side in [-1.0, 1.0] {
            for (shape, paint, off) in [
                (&sheet[..], PAINT_GREEN, 0.01),
                (&diamond[..], PAINT_YELLOW, 0.03),
                (&disc[..], PAINT_BLUE, 0.05),
            ] {
                let color = self.trim(Trim::Paint, paint);
                let points: Vec<P3> = shape.iter().map(|p| [p[0], p[1], z + side * off]).collect();
                self.face(Surface::Trim, &points, [0.0, 0.0, side], color);
            }
        }
    }

    /// On the walls of the long tower: a ledge at each floor, the boxes that cool the
    /// offices, and the clock the whole avenue goes by.
    pub(super) fn slab(&mut self) {
        const STOREY: f64 = 3.5;
        const FIRST: f64 = 11.0;
        const TOP: f64 = 88.0;
        let [w, d] = self.f.size;
        let light = self.trim(Trim::Moulding, 0);
        let walls = Wall::round([0.0, w], [0.0, d]);
        if self.near {
            for (n, wall) in walls.into_iter().enumerate().step_by(2) {
                for k in 1..22 {
                    let y = FIRST + STOREY * f64::from(k);
                    self.lump(
                        wall,
                        [0.0, wall.long],
                        [y - 0.42, y - 0.12],
                        [0.0, 0.38],
                        light,
                    );
                }
                let color = self.trim(Trim::Conditioner, 0);
                for k in 0..(wall.long / 1.65) as u64 * 21 {
                    let seed = k ^ ((n as u64) << 32);
                    if draw(0x51AB, seed) > 0.13 {
                        continue;
                    }
                    let u = (k / 21) as f64 * 1.65 + 0.5;
                    let y = FIRST + STOREY * ((k % 21) as f64 + 1.0) + 0.62;
                    let p = |u: f64| {
                        let at = wall.at(u, 0.0, 0.0);
                        self.f.plan(at[0], at[2])
                    };
                    let o = wall.out();
                    let box_out = Shelf {
                        a: p(u),
                        b: p(u + 0.62),
                        outward: add(mul(self.f.x, o[0]), mul(self.f.z, o[1])),
                        out: [0.0, 0.34],
                        y: [self.f.y + y, self.f.y + y + 0.42],
                        v0: self.f.y + y,
                    };
                    let faces = dressing::FRONT | dressing::ENDS | dressing::BOTTOM | dressing::TOP;
                    box_out.emit(self.block, Surface::Trim, faces, color);
                }
            }
        }
        // The clock, on a frame of steel.
        let (x, z) = ([w * 0.62, w * 0.62 + 20.0], [d * 0.5 - 2.6, d * 0.5 + 2.6]);
        let y = [TOP + 5.0, TOP + 13.0];
        let steel = self.trim(Trim::Paint, PAINT_DARK);
        for z in z {
            for k in 0..=4 {
                let u = x[0] + 1.0 + f64::from(k) * 4.5;
                self.bar([u, TOP, z], [u, y[0], z], 0.13, steel);
                if self.near && k < 4 {
                    self.bar([u, TOP, z], [u + 4.5, y[0], z], 0.07, steel);
                    self.bar([u + 4.5, TOP, z], [u, y[0], z], 0.07, steel);
                }
            }
        }
        self.cuboid(x, y, z, steel);
        let clock = self.trim(Trim::Clock, 0);
        let faces = [
            ([x[0], z[0] - 0.05], [x[1], z[0] - 0.05], -1.0),
            ([x[1], z[1] + 0.05], [x[0], z[1] + 0.05], 1.0),
        ];
        for (a, b, out) in faces {
            let v = [
                (a, y[0], [0.0, 0.0]),
                (b, y[0], [1.0, 0.0]),
                (b, y[1], [1.0, 1.0]),
                (a, y[1], [0.0, 1.0]),
            ]
            .map(|(p, h, uv): (P2, f64, P2)| {
                self.vertex([p[0], h, p[1]], [0.0, 0.0, out], uv, clock)
            });
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        for (k, share) in [0.12, 0.42, 0.93].into_iter().enumerate() {
            let half = 3.0 + k as f64;
            let c = w * share;
            let concrete = self.trim(Trim::Concrete, 0);
            self.cuboid(
                [c - half, c + half],
                [TOP, TOP + 3.5],
                [d * 0.3, d * 0.7],
                concrete,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_letter_goes_below_the_wall_or_past_its_ends() {
        for (shape, deep) in letters() {
            assert!(shape.len() > 2 && deep > 0.0);
            for [u, v] in shape {
                assert!((-1e-9..LETTERS_Y[1] - LETTERS_Y[0]).contains(&v), "{v}");
                assert!((0.5..LETTERS_X[1] - LETTERS_X[0] - 0.4).contains(&u), "{u}");
            }
        }
    }
}
