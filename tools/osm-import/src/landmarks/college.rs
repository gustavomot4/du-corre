//! Pátio do Colégio: the church and the college of the Jesuits as they were raised
//! again in the 1970s, the column to the founders of the city, and what makes the
//! fronts of the two offices of Justice and of the court. The plan is in
//! `college.rs`. The column is of Amadeo Zani, who died in 1944. Measures from the
//! map and from photographs that were only looked at (docs/mapa.md).

use std::f64::consts::TAU;

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model};
use crate::buildings::Body;
use crate::college::{BELL, COLUMN, CORNER, NORTH, OUT, on_map};
use crate::geo::{P2, add, dist, dot, lerp, mul, right, sub};
use crate::ground::KERB_M;
use crate::terrain::Terrain;

/// `detail` of `Trim::Ashlar`, shared with the theatre.
const SAND: u8 = 0;
const SHADE: u8 = 2;
const BRONZE: u8 = 7;
const LEAD: u8 = 11;
const FIGURE: u8 = 12;
const GREY: u8 = 15;
const STEEL: u8 = 17;
/// White lime, red tiles, blue paint and the pink of the offices of Justice.
const LIME: u8 = 21;
const TILE: u8 = 22;
const BLUE: u8 = 23;
const PINK: u8 = 24;
/// Brown stones of any shape, and the polished shaft of the column.
const RUBBLE: u8 = 25;
const ROSE: u8 = 26;
const SOOT: u8 = 27;

/// The church between its corners, the tower beside it and the wing with the museum:
/// across, from the left of who looks at them.
const CHURCH: P2 = [-14.7, 0.0];
const TOWER: P2 = [-21.2, -14.7];
const MUSEUM: P2 = [-46.5, -21.2];
/// How far behind the front of the church the other two stand.
const TOWER_BACK: f64 = 1.75;
const MUSEUM_BACK: f64 = 0.35;
/// The walls of the wings, up to the eaves.
const EAVES: f64 = 7.7;
/// How deep the wings round the court are.
const DEEP: f64 = 9.0;

/// One row of windows on a wall: its foot and its top, and the windows with their
/// middles, half widths, sills and heads.
type Row<'a> = (P2, &'a [(f64, f64, f64, f64, Lace)]);

impl Model<'_> {
    /// A wall from `u[0]` to `u[1]` in rows, whitewashed.
    fn limed(&mut self, p: Place, u: P2, rows: &[Row]) {
        for (y, windows) in rows {
            self.of(LIME);
            let mut from = u[0];
            for (k, (at, half, sill, head, lace)) in windows.iter().enumerate() {
                let to = windows
                    .get(k + 1)
                    .map_or(u[1], |next| f64::midpoint(*at, next.0));
                let w = Window {
                    u: *at,
                    half: *half,
                    y: [*sill, *head],
                    deep: if *sill > 0.1 { 0.22 } else { 0.4 },
                    lace: *lace,
                };
                if self.near && !matches!(lace, Lace::Shutters) {
                    self.plain_window(p, [from, to], *y, w);
                } else {
                    self.pierced(p, [from, to], *y, w);
                }
                from = to;
            }
            if windows.is_empty() {
                self.sheet(p, u, *y, 0.0);
            }
        }
    }

    /// The frame of a window: `wide` boards or stones, `out` of the wall.
    fn framed(&mut self, p: Place, (at, half, sill, head): (f64, f64, f64, f64), wide: f64) {
        if !self.near {
            return;
        }
        let (l, r) = (at - half, at + half);
        let out = [-0.02, 0.06];
        self.block_on(p, [l - wide, l], [sill - wide, head + wide], out);
        self.block_on(p, [r, r + wide], [sill - wide, head + wide], out);
        self.block_on(p, [l, r], [head, head + wide], out);
        if sill > 0.1 {
            self.block_on(p, [l, r], [sill - wide, sill], out);
        }
    }

    /// A bar that leans on a wall, from one point to another.
    pub(super) fn leaning(&mut self, p: Place, a: P2, b: P2, half: f64, out: P2) {
        let d = sub(b, a);
        let l = d[0].hypot(d[1]);
        let n = [-d[1] / l * half, d[0] / l * half];
        let n = if n[1] < 0.0 { mul(n, -1.0) } else { n };
        let color = self.stone();
        let c = [sub(a, n), sub(b, n), add(b, n), add(a, n)];
        self.slabs(p, &c, out[1]);
        for (e, way) in [([c[3], c[2]], 1.0), ([c[0], c[1]], -1.0)] {
            let v = [
                (e[0], out[0]),
                (e[1], out[0]),
                (e[1], out[1]),
                (e[0], out[1]),
            ]
            .map(|(q, o)| p.at(q[0], q[1], o));
            let toward = [p.u[0] * n[0] * way, n[1] * way, p.u[1] * n[0] * way];
            self.face(Surface::Trim, &v, toward, color);
        }
    }

    /// Mouldings one over the other, each farther out.
    fn entablature(&mut self, p: Place, u: P2, y: f64) {
        for (from, to, out) in [(0.0, 0.22, 0.14), (0.22, 0.46, 0.26), (0.46, 0.60, 0.42)] {
            self.block_on(p, [u[0] - out, u[1] + out], [y + from, y + to], [-0.2, out]);
        }
    }

    /// Stone feet with a cone on top, on the corners of the roofs.
    fn stone_knob(&mut self, c: P2, y: f64, tall: f64) {
        if !self.near {
            return;
        }
        let stone = self.stone();
        let shape = [
            [0.30, 0.0],
            [0.30, 0.16],
            [0.20, 0.22],
            [0.17, 0.62],
            [0.23, 0.68],
            [0.10, 0.80],
            [0.11, 0.90],
            [0.01, 1.0],
        ];
        self.lathe(c, &shape.map(|[r, h]| [r, y + h * tall]), 8, stone);
    }

    /// The college: everything the Jesuits had round their court.
    pub(super) fn college(&mut self, body: &Body) {
        // Across to the right of who looks at the front, and into the building.
        self.f = Frame {
            corner: CORNER,
            x: mul(NORTH, -1.0),
            z: mul(OUT, -1.0),
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.4;
        self.white_front(low);
        self.square_tower(low);
        self.museum_wing(low);
        self.outer_walls(body, low);
        self.wings();
    }

    fn white_front(&mut self, low: f64) {
        use Lace::{Panels, Sashes};
        let (p, _) = Place::between([CHURCH[0], 0.0], [CHURCH[1], 0.0]);
        let long = CHURCH[1] - CHURCH[0];
        let m = long / 2.0;
        let rows: [Row; 2] = [
            ([low, 5.2], &[(m, 1.15, 0.0, 3.9, Panels)]),
            (
                [5.2, 10.3],
                &[
                    (m - 4.65, 0.60, 6.35, 8.25, Sashes),
                    (m, 0.66, 6.15, 8.45, Sashes),
                    (m + 4.65, 0.60, 6.35, 8.25, Sashes),
                ],
            ),
        ];
        self.limed(p, [0.0, long], &rows);
        // The two short walls beside it, where it stands out of the others.
        for (a, b) in [
            ([CHURCH[0], TOWER_BACK], [CHURCH[0], 0.0]),
            ([CHURCH[1], 0.0], [CHURCH[1], 1.0]),
        ] {
            let (q, wide) = Place::between(a, b);
            self.sheet(q, [0.0, wide], [low, 10.3], 0.0);
        }
        self.of(RUBBLE);
        self.block_on(p, [0.0, m - 1.55], [low, 0.95], [-0.1, 0.07]);
        self.block_on(p, [m + 1.55, long], [low, 0.95], [-0.1, 0.07]);
        self.of(LIME);
        for u in [[0.0, 0.95], [long - 0.95, long]] {
            self.block_on(p, u, [0.95, 5.2], [-0.1, 0.10]);
            self.block_on(p, u, [5.8, 9.7], [-0.1, 0.10]);
        }
        self.entablature(p, [0.0, long], 5.2);
        self.entablature(p, [0.0, long], 9.7);
        // The halves of the pediment over the door, with the window between them.
        for way in [-1.0, 1.0] {
            let (a, b) = ([m + way * 3.15, 5.98], [m + way * 1.35, 6.82]);
            self.leaning(p, a, b, 0.13, [0.0, 0.32]);
        }
        self.of(GREY);
        for w in [
            (m - 4.65, 0.60, 6.35, 8.25),
            (m, 0.66, 6.15, 8.45),
            (m + 4.65, 0.60, 6.35, 8.25),
        ] {
            self.framed(p, w, 0.24);
        }
        for way in [-1.0, 1.0] {
            let u = m + way * 1.37;
            self.block_on(p, [u - 0.22, u + 0.22], [0.0, 3.7], [-0.1, 0.16]);
            self.block_on(p, [u - 0.30, u + 0.30], [3.7, 3.95], [-0.1, 0.24]);
        }
        self.block_on(p, [m - 1.75, m + 1.75], [3.95, 4.5], [-0.1, 0.18]);
        self.block_on(p, [m - 1.55, m + 1.55], [low, 0.03], [-0.1, 0.2]);
        // The pediment and its round window.
        self.of(LIME);
        self.gable(p, [-0.2, long + 0.2], [10.3, 14.1], [-1.2, 0.02]);
        self.disc(p, [m, 11.75], 0.55, 0.05, Lace::Eye);
        self.ring(p, [m, 11.75], [0.55, 0.86], [0.0, 0.10]);
        for way in [-1.0, 1.0] {
            let (a, b) = ([m + way * (m + 0.55), 10.18], [m, 14.18]);
            self.of(LIME).leaning(p, a, b, 0.17, [-1.2, 0.42]);
            let up = |q: P2| [q[0], q[1] + 0.24];
            self.of(TILE).leaning(p, up(a), up(b), 0.08, [-1.2, 0.55]);
        }
        self.nave();
        self.of(LIME);
        for (u, y, tall) in [(1.0, 10.9, 1.5), (long - 1.0, 10.9, 1.5), (m, 14.2, 1.8)] {
            self.block_on(p, [u - 0.45, u + 0.45], [y, y + tall], [-1.2, -0.3]);
            self.block_on(
                p,
                [u - 0.55, u + 0.55],
                [y + tall, y + tall + 0.14],
                [-1.3, -0.2],
            );
        }
        for u in [1.0, long - 1.0] {
            let c = p.at(u, 0.0, -0.75);
            self.stone_knob([c[0], c[2]], 12.5, 0.95);
        }
        self.of(GREY);
        let back = [-0.86, -0.64];
        self.block_on(p, [m - 0.12, m + 0.12], [16.1, 18.0], back);
        self.block_on(p, [m - 0.62, m + 0.62], [17.1, 17.34], back);
    }

    /// The long roof of the church, higher than its front, and its walls.
    fn nave(&mut self) {
        const BACK: f64 = 35.0;
        let (l, r) = CHURCH.into();
        let m = f64::midpoint(l, r);
        let (p, long) = Place::between([l, 1.0], [r, 1.0]);
        self.of(LIME);
        let shape = [
            [0.0, 9.0],
            [long, 9.0],
            [long, 11.5],
            [long / 2.0, 15.6],
            [0.0, 11.5],
        ];
        self.slabs(p, &shape, 0.0);
        let (behind, _) = Place::between([r, BACK], [l, BACK]);
        self.slabs(behind, &shape, 0.0);
        for (a, b) in [([l, BACK], [l, 1.0]), ([r, 1.0], [r, BACK])] {
            let (q, deep) = Place::between(a, b);
            self.of(LIME).sheet(q, [0.0, deep], [EAVES, 11.5], 0.0);
        }
        self.of(TILE);
        let tiles = self.stone();
        for (x, way) in [(l - 0.7, -1.0), (r + 0.7, 1.0)] {
            let roof = [
                [x, 11.28, 0.55],
                [x, 11.28, BACK + 0.5],
                [m, 15.82, BACK + 0.5],
                [m, 15.82, 0.55],
            ];
            self.shell(&roof, [way, 1.0, 0.0], tiles);
        }
    }

    fn square_tower(&mut self, low: f64) {
        use Lace::{Sashes, Shutters};
        let wide = TOWER[1] - TOWER[0];
        let m = wide / 2.0;
        let (x, z) = (TOWER, [TOWER_BACK, TOWER_BACK + wide]);
        let corners = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        for k in 0..4 {
            let (p, long) = Place::between(corners[k], corners[(k + 1) % 4]);
            let small: &[_] = &[(m, 0.5, 2.3, 3.1, Sashes)];
            let tall: &[_] = &[(m, 0.55, 6.35, 8.25, Sashes)];
            let front = k == 0;
            let rows: [Row; 4] = [
                ([low, 5.2], if front { small } else { &[] }),
                ([5.2, 9.8], if front { tall } else { &[] }),
                ([9.8, 14.9], &[]),
                (
                    [14.9, 18.7],
                    &[
                        (m - 1.25, 0.62, 15.5, 17.0, Shutters),
                        (m + 1.25, 0.62, 15.5, 17.0, Shutters),
                    ],
                ),
            ];
            self.limed(p, [0.0, long], &rows);
            if front {
                self.of(RUBBLE);
                self.block_on(p, [0.0, long], [low, 0.95], [-0.1, 0.07]);
                self.of(BLUE).framed(p, (m, 0.5, 2.3, 3.1), 0.12);
                self.of(GREY).framed(p, (m, 0.55, 6.35, 8.25), 0.22);
                self.of(LIME);
                self.entablature(p, [0.0, long], 5.2);
                self.disc(p, [m, 12.1], 0.34, 0.04, Lace::Eye);
                self.ring(p, [m, 12.1], [0.34, 0.50], [0.0, 0.06]);
            }
            self.of(LIME);
            self.entablature(p, [0.0, long], 9.7);
            self.entablature(p, [0.0, long], 14.4);
            self.entablature(p, [0.0, long], 18.4);
        }
        for [cx, cz] in corners {
            let c = [
                cx + if cx < x[0] + 1.0 { 0.35 } else { -0.35 },
                cz + if cz < z[0] + 1.0 { 0.35 } else { -0.35 },
            ];
            self.stone_knob(c, 19.0, 1.35);
        }
        let c = [f64::midpoint(x[0], x[1]), f64::midpoint(z[0], z[1])];
        self.of(TILE);
        let tiles = self.stone();
        let roof = [
            [3.15, 18.95],
            [2.55, 19.6],
            [1.75, 20.9],
            [0.95, 22.2],
            [0.12, 23.5],
        ];
        // `spire` puts a corner ahead; this one lies along the walls.
        self.spire(c, &roof, 4, tiles);
        if self.near {
            self.of(LEAD);
            let iron = self.stone();
            self.lathe(c, &[[0.05, 23.3], [0.2, 23.6], [0.05, 23.9]], 7, iron);
            self.limb(
                [c[0], 23.8, c[1]],
                [c[0], 25.3, c[1]],
                [0.035, 0.02],
                5,
                iron,
            );
            for (a, b) in [
                ([-0.45, 24.4, 0.0], [0.45, 24.4, 0.0]),
                ([0.0, 24.4, -0.45], [0.0, 24.4, 0.45]),
                ([-0.6, 24.85, 0.0], [0.7, 24.95, 0.0]),
            ] {
                let at = |v: [f64; 3]| [c[0] + v[0], v[1], c[1] + v[2]];
                self.limb(at(a), at(b), [0.025, 0.045], 4, iron);
            }
        }
    }

    /// The museum: ten windows with blue frames over four doors.
    fn museum_wing(&mut self, low: f64) {
        use Lace::{Planks, Sashes};
        let long = MUSEUM[1] - MUSEUM[0];
        let (p, _) = Place::between([MUSEUM[0], MUSEUM_BACK], [MUSEUM[1], MUSEUM_BACK]);
        let at = |k: usize| 1.45 + 2.5 * k as f64;
        let mut below = Vec::new();
        for (k, kind) in [0, 1, 2, 1, 0, 1, 2, 3, 2, 3].into_iter().enumerate() {
            match kind {
                1 => below.push((at(k), 0.62, 1.15, 3.05, Sashes)),
                2 => below.push((at(k), 0.72, 0.0, 3.0, Planks)),
                3 => below.push((at(k), 0.55, 2.15, 2.95, Sashes)),
                _ => {}
            }
        }
        let above: Vec<_> = (0..10).map(|k| (at(k), 0.58, 4.85, 6.6, Sashes)).collect();
        let rows: [Row; 2] = [([low, 4.0], &below), ([4.0, EAVES], &above)];
        self.limed(p, [0.0, long], &rows);
        self.of(BLUE);
        for (u, half, sill, head, _) in below.into_iter().chain(above) {
            self.framed(p, (u, half, sill, head), 0.13);
        }
        if self.near {
            // Low stones between the doors.
            self.of(RUBBLE);
            let mut from = 0.0;
            for k in [2, 6, 8] {
                self.block_on(p, [from, at(k) - 0.86], [low, 0.5], [-0.1, 0.05]);
                from = at(k) + 0.86;
            }
            self.block_on(p, [from, long], [low, 0.5], [-0.1, 0.05]);
            self.of(GREY);
            for k in [2, 6, 8] {
                self.block_on(p, [at(k) - 0.86, at(k) + 0.86], [low, 0.02], [-0.1, 0.12]);
            }
            // The poles for the flags at its end.
            self.of(STEEL);
            let steel = self.stone();
            for k in 0..3 {
                let x = MUSEUM[0] - 0.6 + 0.9 * f64::from(k);
                self.limb([x, -0.4, -4.5], [x, 9.5, -4.5], [0.06, 0.035], 6, steel);
            }
        }
    }

    /// The other sides, by the outline of the map: plain walls with a window now and
    /// then in each storey.
    fn outer_walls(&mut self, body: &Body, low: f64) {
        use Lace::Sashes;
        let mut ring: Vec<P2> = body.rings[0].iter().map(|p| self.local(*p)).collect();
        if dist(ring[0], ring[ring.len() - 1]) < 0.01 {
            ring.pop();
        }
        let twice: f64 = (0..ring.len())
            .map(|k| {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum();
        if twice < 0.0 {
            ring.reverse();
        }
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let front = |q: P2| q[1] < 2.5 && q[0] < 0.6 && q[0] > MUSEUM[0] - 0.3;
            if front(a) && front(b) {
                continue;
            }
            let (p, long) = Place::between(a, b);
            let n = (long / 3.6).floor() as usize;
            let step = long / n.max(1) as f64;
            let row = |sill: f64, head: f64| -> Vec<_> {
                (0..n)
                    .map(|k| (step * (k as f64 + 0.5), 0.55, sill, head, Sashes))
                    .collect()
            };
            let (below, above) = (row(1.6, 2.9), row(4.85, 6.6));
            // Only a wall towards the street of the offices, near the front.
            let blind = long < 6.0;
            let rows: [Row; 2] = [
                ([low, 4.0], if blind { &[] } else { &below }),
                ([4.0, EAVES], if blind { &[] } else { &above }),
            ];
            self.limed(p, [0.0, long], &rows);
            if !blind {
                self.of(BLUE);
                for (u, half, sill, head, _) in below.into_iter().chain(above) {
                    self.framed(p, (u, half, sill, head), 0.12);
                }
            }
            if self.near {
                self.of(RUBBLE);
                self.block_on(p, [0.0, long], [low, 0.7], [-0.1, 0.06]);
            }
        }
    }

    /// Four roofs of tiles round the court, with wide eaves on rafters.
    fn wings(&mut self) {
        const OVER: f64 = 0.95;
        let (l, r, front, back) = (-46.9, 4.4, 0.35, 47.0);
        let ring = |by: f64, y: f64| {
            [
                [l + by, y, front + by],
                [r - by, y, front + by],
                [r - by, y, back - by],
                [l + by, y, back - by],
            ]
        };
        let rise = 0.46;
        let eaves = ring(-OVER, EAVES - 0.12);
        let ridge = ring(DEEP / 2.0, EAVES - 0.12 + rise * (DEEP / 2.0 + OVER));
        let inner = ring(DEEP + 0.6, EAVES - 0.12 + rise * (OVER - 0.6));
        let court = ring(DEEP, 0.02);
        self.of(TILE);
        let tiles = self.stone();
        self.of(LIME);
        let lime = self.stone();
        self.of(SHADE);
        let boards = self.stone();
        let sides = [
            [0.0, 0.0, -1.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.0],
        ];
        for (k, out) in sides.into_iter().enumerate() {
            let j = (k + 1) % 4;
            let tilt = |way: f64| [out[0] * way, 1.0, out[2] * way];
            self.shell(&[inner[k], inner[j], ridge[j], ridge[k]], tilt(-1.0), tiles);
            let top = |v: [f64; 3]| [v[0], EAVES, v[2]];
            let into = out.map(|v| -v);
            let wall = [court[k], court[j], top(court[j]), top(court[k])];
            self.face(Surface::Trim, &wall, into, lime);
            // Under the eaves, and their edge.
            let wall = ring(0.0, EAVES - 0.02);
            let low = |v: [f64; 3]| [v[0], v[1] - 0.10, v[2]];
            // The church and its tower stand in the middle of the front.
            let cut = |v: [f64; 3], x: f64| [x, v[1], v[2]];
            let whole = [eaves[k], eaves[j], ridge[j], ridge[k], wall[j], wall[k]];
            let pieces = if k == 0 {
                let [a, b, c, d, e, f] = whole;
                let (x, y) = (MUSEUM[1], CHURCH[1]);
                vec![
                    [a, cut(b, x), cut(c, x), d, cut(e, x), f],
                    [cut(a, y), b, c, cut(d, y), e, cut(f, y)],
                ]
            } else {
                vec![whole]
            };
            for [a, b, c, d, e, f] in pieces {
                self.shell(&[a, b, c, d], tilt(1.0), tiles);
                self.face(
                    Surface::Trim,
                    &[low(a), low(b), e, f],
                    [0.0, -1.0, 0.0],
                    boards,
                );
                self.face(Surface::Trim, &[low(a), low(b), b, a], out, tiles);
            }
        }
        self.of(GREY);
        let stones = self.stone();
        self.face(Surface::Trim, &court, [0.0, 1.0, 0.0], stones);
        // Where the back stands out of the rest.
        self.of(TILE);
        let shed = [
            [l - 2.0, EAVES - 0.35, 11.2],
            [l - 2.0, EAVES - 0.35, 36.8],
            [l + 0.6, EAVES + 0.8, 36.8],
            [l + 0.6, EAVES + 0.8, 11.2],
        ];
        self.shell(&shed, [-1.0, 1.0, 0.0], tiles);
        if self.near {
            // The ends of the rafters on the side of the square.
            self.of(SHADE);
            let (p, long) = Place::between([l, front], [MUSEUM[1], front]);
            let n = (long / 0.85) as usize;
            for k in 0..n {
                let u = 0.4 + 0.85 * k as f64;
                self.block_on(p, [u, u + 0.12], [EAVES - 0.32, EAVES - 0.18], [0.0, 0.85]);
            }
        }
    }

    /// The column to the founders, on its own ground, with the bell of peace.
    pub(super) fn founders(&mut self, terrain: &Terrain) {
        if !self.near {
            self.far_column(terrain);
            return;
        }
        self.stand_at(COLUMN, terrain);
        // Steps, and four blocks that lean at the corners.
        self.of(GREY);
        for (half, y) in [
            (5.4, [-1.0, 0.18]),
            (5.0, [0.18, 0.36]),
            (4.6, [0.36, 0.54]),
        ] {
            self.cube(half, y);
        }
        self.cube(3.5, [0.5, 2.6]);
        self.cube(3.05, [2.6, 5.0]);
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let c = [x * 3.55, z * 3.55];
            let stone = self.stone();
            let block = [
                [1.45, 0.3],
                [1.35, 1.5],
                [0.9, 2.3],
                [0.7, 2.35],
                [0.0, 2.36],
            ];
            self.spire(c, &block, 4, stone);
        }
        self.cube(3.2, [5.0, 5.25]);
        self.of(BRONZE);
        self.cube(2.95, [5.25, 7.0]);
        self.procession();
        self.of(GREY);
        for (half, y) in [
            (3.15, [7.0, 7.25]),
            (2.7, [7.25, 7.9]),
            (2.25, [7.9, 8.45]),
            (1.85, [8.45, 9.0]),
        ] {
            self.cube(half, y);
        }
        self.shrine();
        // A crowd of bronze round the foot of the shaft.
        self.of(BRONZE);
        for k in 0..9 {
            let turn = TAU * f64::from(k) / 9.0;
            let (s, c) = turn.sin_cos();
            let r = 1.05 + 0.16 * f64::from(k % 3);
            let tall = 2.35 + 0.22 * f64::from((k * 2) % 3);
            let hands = match k % 3 {
                0 => [[-0.30, 0.52, 0.18], [0.24, 1.02, 0.10]],
                1 => [[-0.12, 0.56, 0.20], [0.14, 0.60, 0.20]],
                _ => [[-0.32, 0.78, 0.12], [0.20, 0.45, 0.16]],
            };
            let foot = 11.1 + 0.35 * f64::from((k * 5) % 3);
            self.muse([c * r, s * r], foot, tall, [c, s], hands);
        }
        self.of(ROSE);
        let pink = self.stone();
        self.lathe(
            [0.0; 2],
            &[[0.78, 11.2], [0.74, 13.0], [0.64, 19.4]],
            20,
            pink,
        );
        self.capital();
        self.of(BRONZE);
        let bronze = self.stone();
        let glory = [[-0.24, 1.26, 0.02], [0.30, 1.20, 0.05]];
        self.muse([0.0; 2], 22.3, 2.75, [0.0, -1.0], glory);
        for (x, y) in [(-0.66, 25.75), (0.83, 25.6)] {
            let bud = [
                [0.02, y],
                [0.16, y + 0.12],
                [0.12, y + 0.32],
                [0.01, y + 0.48],
            ];
            self.lathe([x, -0.1], &bud, 6, bronze);
        }
        // Her gown blown back.
        self.limb(
            [-0.1, 24.0, 0.1],
            [-0.55, 22.5, 0.5],
            [0.16, 0.34],
            6,
            bronze,
        );
        self.bell(terrain);
    }

    fn stand_at(&mut self, q: P2, terrain: &Terrain) {
        let at = on_map(q);
        self.f = Frame {
            corner: at,
            x: mul(NORTH, -1.0),
            z: mul(OUT, -1.0),
            size: [1.0, 1.0],
            y: terrain.height(at) + KERB_M,
        };
    }

    fn far_column(&mut self, terrain: &Terrain) {
        self.stand_at(COLUMN, terrain);
        self.of(GREY);
        self.cube(3.3, [0.0, 5.0]);
        self.of(BRONZE);
        self.cube(3.0, [5.0, 7.0]);
        self.of(GREY);
        self.cube(2.0, [7.0, 11.0]);
        self.of(ROSE);
        let pink = self.stone();
        self.lathe([0.0; 2], &[[1.1, 11.0], [0.7, 13.6], [0.8, 22.0]], 5, pink);
        self.of(BRONZE);
        let bronze = self.stone();
        self.lathe([0.0; 2], &[[0.7, 22.0], [0.2, 25.5]], 4, bronze);
    }

    /// A block round the middle.
    fn cube(&mut self, half: f64, y: P2) {
        let c = [[-half, -half], [half, -half], [half, half], [-half, half]];
        for k in 0..4 {
            let (p, long) = Place::between(c[k], c[(k + 1) % 4]);
            self.sheet(p, [0.0, long], y, 0.0);
        }
        let color = self.stone();
        for (y, up) in [(y[1], 1.0), (y[0], -1.0)] {
            let lid = c.map(|[x, z]| [x, y, z]);
            self.face(Surface::Trim, &lid, [0.0, up, 0.0], color);
        }
    }

    /// Indians, priests and the first mass, in bronze on the four sides.
    fn procession(&mut self) {
        let side = 2.95;
        let c = [[-side, -side], [side, -side], [side, side], [-side, side]];
        for k in 0..4 {
            let (p, long) = Place::between(c[k], c[(k + 1) % 4]);
            for j in 0..7_usize {
                let u = long * (j as f64 + 0.5) / 7.0;
                let at = p.at(u, 0.0, 0.10 + 0.07 * ((j * 3 + k) % 3) as f64);
                let tall = 1.52 + 0.12 * ((j * 2 + k) % 3) as f64;
                let hands = match (j + k) % 4 {
                    0 => [[-0.34, 0.72, 0.06], [0.16, 0.52, 0.10]],
                    1 => [[-0.14, 0.55, 0.12], [0.34, 0.86, 0.04]],
                    2 => [[-0.30, 0.50, 0.08], [0.32, 0.60, 0.08]],
                    _ => [[-0.10, 0.60, 0.14], [0.10, 0.62, 0.14]],
                };
                self.muse([at[0], at[2]], 5.25, tall, p.n, hands);
            }
        }
    }

    /// The round stone under the crowd, with two little columns and a medal on each
    /// side.
    fn shrine(&mut self) {
        self.of(GREY);
        let stone = self.stone();
        let drum = [
            [1.3, 8.9],
            [1.3, 10.0],
            [1.5, 10.1],
            [1.5, 10.9],
            [1.6, 11.1],
            [0.0, 11.12],
        ];
        self.lathe([0.0; 2], &drum, 18, stone);
        let c = 1.72;
        let sides = [[0.0, -c], [c, 0.0], [0.0, c], [-c, 0.0]];
        for [x, z] in sides {
            let n = [x / c, z / c];
            let u = [-n[1], n[0]];
            let p = Place { o: [x, z], u, n };
            self.of(GREY);
            self.block_on(p, [-0.62, 0.62], [9.95, 11.05], [-0.62, 0.45]);
            self.block_on(p, [-0.62, 0.62], [8.95, 9.1], [-0.62, 0.45]);
            self.of(BRONZE);
            self.ring(p, [0.0, 10.5], [0.0, 0.34], [0.45, 0.50]);
            self.of(ROSE);
            let pink = self.stone();
            for a in [-0.4, 0.4] {
                let at = p.at(a, 0.0, 0.2);
                self.lathe([at[0], at[2]], &[[0.13, 9.1], [0.11, 9.95]], 8, pink);
            }
        }
        // The band of leaves.
        self.of(BRONZE);
        let bronze = self.stone();
        self.lathe(
            [0.0; 2],
            &[[1.53, 10.3], [1.58, 10.5], [1.53, 10.75]],
            18,
            bronze,
        );
    }

    /// Garlands, four shields of pink granite and a cushion of stone.
    fn capital(&mut self) {
        self.of(BRONZE);
        let bronze = self.stone();
        self.lathe(
            [0.0; 2],
            &[[0.68, 19.2], [0.86, 19.5], [0.70, 19.8]],
            16,
            bronze,
        );
        self.of(ROSE);
        for k in 0..4 {
            let (s, c) = (TAU * f64::from(k) / 4.0).sin_cos();
            let p = Place {
                o: [c * 0.5, s * 0.5],
                u: [-s, c],
                n: [c, s],
            };
            self.ring(p, [0.0, 20.25], [0.0, 0.62], [0.0, 0.34]);
        }
        self.of(GREY);
        let stone = self.stone();
        let top = [
            [0.70, 19.6],
            [0.74, 20.8],
            [1.02, 21.0],
            [1.06, 21.35],
            [0.80, 21.5],
            [0.74, 22.0],
            [0.80, 22.1],
            [0.80, 22.3],
            [0.0, 22.32],
        ];
        self.lathe([0.0; 2], &top, 18, stone);
    }

    /// Marco da Paz: a bell in a white arch.
    fn bell(&mut self, terrain: &Terrain) {
        self.stand_at(BELL, terrain);
        self.of(LIME);
        let (p, _) = Place::between([-1.3, 0.0], [1.3, 0.0]);
        for u in [[0.0, 0.5], [2.1, 2.6]] {
            self.block_on(p, u, [-0.4, 3.0], [-0.25, 0.25]);
            self.block_on(p, u, [-0.4, 3.0], [-0.26, -0.25]);
        }
        self.block_on(p, [-0.15, 2.75], [3.0, 3.4], [-0.35, 0.35]);
        let (back, _) = Place::between([1.3, 0.25], [-1.3, 0.25]);
        self.sheet(back, [0.0, 0.5], [-0.4, 3.0], 0.0);
        self.sheet(back, [2.1, 2.6], [-0.4, 3.0], 0.0);
        self.sheet(back, [-0.15, 2.75], [3.0, 3.4], 0.1);
        self.of(BRONZE);
        let bronze = self.stone();
        let shape = [
            [0.03, 2.95],
            [0.20, 2.75],
            [0.26, 2.40],
            [0.34, 2.10],
            [0.42, 2.0],
            [0.38, 2.0],
        ];
        self.lathe([0.0, 0.0], &shape, 12, bronze);
    }

    /// What stands out of the offices of Justice, by Ramos de Azevedo: arches, a
    /// balcony, tall columns and a pediment. From `a` to `b` on the map, left to right.
    pub(super) fn office(&mut self, body: &Body, [a, b]: [P2; 2], half: f64) {
        let top = self.over_the_roof(body, a);
        let (p, long) = Place::between([0.0; 2], self.local(b));
        let m = long / 2.0;
        self.of(PINK);
        self.block_on(p, [m - half, m + half], [-0.6, 5.9], [-0.2, 0.55]);
        self.block_on(
            p,
            [m - half - 0.2, m + half + 0.2],
            [5.9, 6.5],
            [-0.2, 1.35],
        );
        for u in [-2.85, 0.0, 2.85] {
            let w = Window {
                u: m + u,
                half: 0.98,
                y: [0.1, 3.4],
                deep: 0.1,
                lace: Lace::Gate,
            };
            self.lace(p, w, 0.60);
            self.hood(p.moved(0.0, 0.55), w, [0.0, 0.3], 0.12);
            let door = Window {
                y: [6.55, 10.5],
                lace: Lace::Salon,
                half: 0.95,
                ..w
            };
            self.lace(p, door, 0.12);
            self.hood(p, door, [0.0, 0.3], 0.2);
            self.rail_between(p.moved(0.0, 1.0), [m + u - 1.2, m + u + 1.2], 6.5);
        }
        let columns = [-0.92, -0.75, -0.27, 0.27, 0.75, 0.92].map(|k| k * half);
        for u in columns {
            let c = p.at(m + u, 0.0, 0.75);
            self.pink_column([c[0], c[2]], 0.46, [6.5, 14.8]);
        }
        self.of(PINK);
        self.block_on(p, [m - half, m + half], [14.8, 16.3], [-0.2, 1.3]);
        self.cornice(p, [m - half - 0.3, m + half + 0.3], [16.3, 16.9], 1.7);
        let peak = 16.9 + half * 0.46;
        self.gable(p, [m - half, m + half], [16.9, peak], [-2.0, 1.15]);
        for way in [-1.0, 1.0] {
            let (a, b) = ([m + way * (half + 0.4), 16.95], [m, peak + 0.2]);
            self.of(PINK).leaning(p, a, b, 0.26, [-2.0, 1.75]);
        }
        self.of(SAND);
        self.disc(p, [m, 16.9 + half * 0.17], half * 0.13, 1.2, Lace::Crest);
        self.of(PINK);
        self.block_on(p, [-0.5, long + 0.5], [top - 0.5, top + 0.25], [-0.3, 0.55]);
        self.of(FIGURE);
        for way in [-1.0, 1.0] {
            let c = p.at(m + way * (half + 0.9), 0.0, 1.4);
            self.of(LEAD);
            self.candelabrum([c[0], c[2]], 0.0);
        }
        self.hipped(body, top + 0.2, 2.4);
    }

    /// A round shaft of pink render with a carved head.
    fn pink_column(&mut self, c: P2, r: f64, y: P2) {
        self.of(PINK);
        let pink = self.stone();
        if !self.near {
            self.lathe(c, &[[r, y[0]], [r, y[1]]], 4, pink);
            return;
        }
        let shaft = [
            [r * 1.4, y[0]],
            [r * 1.4, y[0] + 0.2],
            [r * 1.1, y[0] + 0.35],
            [r, y[0] + 0.5],
            [r * 0.85, y[1] - 0.95],
            [r * 1.0, y[1] - 0.85],
            [r * 0.95, y[1] - 0.75],
            [r * 1.25, y[1] - 0.4],
            [r * 1.1, y[1] - 0.35],
            [r * 1.5, y[1] - 0.1],
            [r * 1.5, y[1]],
        ];
        self.lathe(c, &shaft, 12, pink);
    }

    /// Fat little posts under a rail.
    fn rail_between(&mut self, p: Place, u: P2, y: f64) {
        self.of(PINK);
        self.block_on(p, u, [y + 0.82, y + 1.0], [-0.14, 0.14]);
        if !self.near {
            return;
        }
        let post = self.stone();
        let n = ((u[1] - u[0]) / 0.30) as usize;
        for k in 0..n {
            let c = p.at(u[0] + 0.30 * (k as f64 + 0.5), 0.0, 0.0);
            let shape = [
                [0.06, y],
                [0.11, y + 0.25],
                [0.05, y + 0.60],
                [0.09, y + 0.82],
            ];
            self.lathe([c[0], c[2]], &shape, 5, post);
        }
    }

    /// Red tiles in four slopes over the whole box of a house.
    fn hipped(&mut self, body: &Body, y: f64, rise: f64) {
        let along = body.longest_side();
        // In the frame of these houses z goes north.
        let along = [along[0], -along[1]];
        let out = right(along);
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &body.rings[0] {
            let d = self.local(*p);
            for (k, axis) in [along, out].into_iter().enumerate() {
                let v = dot(d, axis);
                low[k] = low[k].min(v);
                high[k] = high[k].max(v);
            }
        }
        let at = |a: f64, b: f64| add(mul(along, a), mul(out, b));
        let c = [
            at(low[0], low[1]),
            at(high[0], low[1]),
            at(high[0], high[1]),
            at(low[0], high[1]),
        ];
        let m = lerp(c[0], c[2], 0.5);
        self.of(TILE);
        let tiles = self.stone();
        for k in 0..4 {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let (i, j) = (lerp(a, m, 0.62), lerp(b, m, 0.62));
            let e = lerp(a, b, 0.5);
            let toward = [e[0] - m[0], 6.0, e[1] - m[1]];
            let roof = [
                [a[0], y, a[1]],
                [b[0], y, b[1]],
                [j[0], y + rise, j[1]],
                [i[0], y + rise, i[1]],
            ];
            self.shell(&roof, toward, tiles);
        }
        let lid = c.map(|q| {
            let q = lerp(q, m, 0.62);
            [q[0], y + rise, q[1]]
        });
        self.shell(&lid, [0.0, 1.0, 0.0], tiles);
    }

    /// The round corner of the dark house at the Rua Anchieta, with its little dome.
    pub(super) fn dark_corner(&mut self, body: &Body, at: P2) {
        let top = self.over_the_roof(body, at);
        self.of(LEAD);
        let lead = self.stone();
        let dome = [
            [2.7, top - 0.2],
            [2.75, top + 0.9],
            [3.0, top + 1.0],
            [2.9, top + 1.3],
            [2.4, top + 2.0],
            [1.3, top + 2.7],
            [0.3, top + 3.0],
            [0.2, top + 3.6],
            [0.0, top + 3.8],
        ];
        self.lathe([0.0; 2], &dome, if self.near { 18 } else { 6 }, lead);
        self.of(SOOT);
        let soot = self.stone();
        let round = if self.near { 18 } else { 6 };
        let bay = [[0.3, 7.0], [2.5, 8.6], [2.6, top - 0.2]];
        self.lathe([0.0; 2], &bay, round, soot);
        if self.near {
            for floor in 0..5 {
                let y = 8.6 + 3.45 * f64::from(floor);
                for turn in [-1.0, -0.45, 0.1, 0.65] {
                    // Towards the square and the Rua Anchieta.
                    let (s, c) = (turn + 0.45_f64).sin_cos();
                    let n = [c * 0.9 + s * 0.44, -c * 0.44 + s * 0.9];
                    let n = crate::geo::unit(n);
                    let p = Place {
                        o: mul(n, 2.58),
                        u: [-n[1], n[0]],
                        n,
                    };
                    let w = Window {
                        u: 0.0,
                        half: 0.46,
                        y: [y + 0.8, y + 2.6],
                        deep: 0.1,
                        lace: Lace::Sashes,
                    };
                    self.lace(p, w, 0.03);
                }
            }
        }
    }

    /// The crown of the old court: a curved attic between two towers with roofs of
    /// slate. From `a` to `b` on the map, left to right.
    pub(super) fn old_court(&mut self, body: &Body, [a, b]: [P2; 2]) {
        let top = self.over_the_roof(body, a);
        let (p, long) = Place::between([0.0; 2], self.local(b));
        let m = long / 2.0;
        self.of(GREY);
        for u in [2.9, long - 2.9] {
            self.block_on(p, [u - 2.9, u + 2.9], [top - 0.3, top + 2.6], [-5.6, 0.35]);
            self.block_on(p, [u - 3.2, u + 3.2], [top + 2.6, top + 3.0], [-5.9, 0.75]);
            let c = p.at(u, 0.0, -2.6);
            self.of(LEAD);
            let slate = self.stone();
            let roof = [
                [3.0, top + 3.0],
                [2.5, top + 4.6],
                [1.5, top + 5.6],
                [0.0, top + 5.8],
            ];
            self.lathe([c[0], c[2]], &roof, if self.near { 16 } else { 4 }, slate);
            self.of(GREY);
        }
        // The arch in the middle, in steps of stone.
        let half = m - 6.2;
        let steps = if self.near { 12 } else { 4 };
        for k in 0..steps {
            let at = |k: usize| half * (2.0 * k as f64 / f64::from(steps) - 1.0);
            let (u, v) = (at(k as usize), at(k as usize + 1));
            let rise = |u: f64| top + 0.2 + 3.0 * (1.0 - (u / half).powi(2)).max(0.0).sqrt();
            let c = [
                [m + u, top - 0.3],
                [m + v, top - 0.3],
                [m + v, rise(v)],
                [m + u, rise(u)],
            ];
            self.slabs(p, &c, 0.2);
            self.leaning(p, [m + u, rise(u)], [m + v, rise(v)], 0.2, [-1.6, 0.6]);
        }
        // The columns of the foot, in pairs beside the door.
        for u in [-6.6, -5.2, 5.2, 6.6] {
            let c = p.at(m + u, 0.0, 0.7);
            self.granite([c[0], c[2]], 0.5, [0.0, 6.6]);
        }
        self.of(GREY);
        self.block_on(p, [m - 7.6, m + 7.6], [6.6, 7.6], [-0.2, 1.4]);
    }
}
