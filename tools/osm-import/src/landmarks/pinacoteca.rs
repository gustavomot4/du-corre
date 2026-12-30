//! Pinacoteca de São Paulo, 1900: the school of Ramos de Azevedo that never got its
//! plaster. Bare brick, loggias of brick columns on two floors, the stairs of its
//! porch and a roof of tiles with glass in the middle. Outline and height of the map;
//! the rest from photographs that were only looked at (docs/mapa.md). Materials in
//! `station_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::walls::Place;
use super::{Frame, Model, P3};
use crate::buildings::Body;
use crate::dressing::Trim;
use crate::geo::P2;
use crate::luz;

const BRICK: u8 = 59;
const PLASTER: u8 = 60;
const DARK_STONE: u8 = 61;
const ROOF_GLASS: u8 = 62;
const PANE: u8 = 63;
const TILE: u8 = 22;
const RED: u8 = 45;
const BRONZE: u8 = 7;
const PALE: u8 = 32;

/// The left end of the front that looks at the station, in the plan of `luz.rs`.
const CORNER: P2 = [-3.5, -53.3];

/// Floors, the ledges over them, the eaves and the top of the parapet.
const FIRST: f64 = 3.6;
const LEDGE: P2 = [9.7, 11.1];
const SECOND: f64 = 11.5;
const EAVES: P2 = [16.7, 18.7];
pub(super) const TOP: f64 = 18.7;

/// The outline, from the left end of the front: it steps out at every pavilion.
const RING: [P2; 28] = [
    [1.4, 0.0],
    [12.5, 0.0],
    [12.5, 0.9],
    [42.0, 0.9],
    [42.0, 0.0],
    [53.4, 0.0],
    [53.4, 12.0],
    [52.6, 12.0],
    [52.6, 25.4],
    [57.1, 25.4],
    [57.1, 33.0],
    [58.6, 33.0],
    [58.6, 45.3],
    [57.0, 45.3],
    [57.0, 52.8],
    [52.5, 52.8],
    [52.5, 66.2],
    [53.7, 66.2],
    [53.7, 78.3],
    [1.4, 78.3],
    [1.4, 66.6],
    [2.4, 66.6],
    [2.4, 53.3],
    [0.4, 53.3],
    [0.4, 25.2],
    [2.0, 25.2],
    [2.0, 12.3],
    [1.4, 12.3],
];
/// The loggias of the front, along it, and the porch between them.
const LOGGIAS: [P2; 2] = [[14.9, 22.5], [32.2, 39.8]];
const PORCH: P2 = [24.0, 30.7];
const DEPTH: f64 = 3.2;

impl Model<'_> {
    pub(super) fn pinacoteca(&mut self, body: &Body) {
        self.f = Frame {
            corner: luz::on_map(CORNER),
            x: luz::WEST.map(|v| -v),
            z: luz::IN.map(|v| -v),
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.5;
        let n = RING.len();
        for k in 0..n {
            let (p, long) = Place::between(RING[k], RING[(k + 1) % n]);
            if k == 2 {
                self.loggia_front(p, long, low);
            } else {
                self.of(BRICK).sheet(p, [0.0, long], [low, TOP], 0.0);
                if long > 5.0 {
                    self.school_wall(p, long);
                }
            }
            self.dentils(p, long);
        }
        self.of(BRICK);
        self.hoops(
            &RING,
            &[
                ([FIRST - 0.35, FIRST], 0.14),
                ([LEDGE[0], LEDGE[0] + 0.5], 0.16),
                ([EAVES[0], EAVES[0] + 0.5], 0.18),
            ],
        );
        self.of(DARK_STONE);
        self.hoops(
            &RING,
            &[
                ([LEDGE[1] - 0.3, LEDGE[1]], 0.42),
                ([EAVES[1] - 0.45, EAVES[1]], 0.95),
            ],
        );
        self.school_parapet();
        self.school_roof();
        self.museum_porch(low);
    }

    /// Small blocks under the eaves, all the way round.
    fn dentils(&mut self, p: Place, long: f64) {
        if !self.near {
            return;
        }
        self.of(BRICK);
        let count = (long / 0.62).floor() as usize;
        for k in 0..count {
            let u = long * (k as f64 + 0.5) / count as f64;
            self.block_on(p, [u - 0.13, u + 0.13], [17.75, 18.2], [0.0, 0.4]);
        }
    }

    /// A tall window with a frame of brick, and the dark of the room.
    fn school_window(&mut self, p: Place, u: f64, half: f64, y: P2) {
        self.of(PANE)
            .glazed(p, [u - half, u + half], y, 0.02, 7.0 * u.floor());
        if self.near {
            self.of(BRICK);
            for side in [u - half - 0.28, u + half + 0.02] {
                self.block_on(
                    p,
                    [side, side + 0.26],
                    [y[0] - 0.1, y[1] + 0.3],
                    [0.0, 0.16],
                );
            }
            self.block_on(
                p,
                [u - half - 0.3, u + half + 0.3],
                [y[1], y[1] + 0.42],
                [0.0, 0.22],
            );
            self.of(DARK_STONE);
            self.block_on(
                p,
                [u - half - 0.35, u + half + 0.35],
                [y[0] - 0.24, y[0]],
                [0.0, 0.26],
            );
        }
    }

    /// Bays between tall pilasters: small windows at the street, two rows of tall ones.
    fn school_wall(&mut self, p: Place, long: f64) {
        let bays = (long / 7.4).round().max(1.0);
        let wide = long / bays;
        for k in 0..bays as usize {
            let m = wide * (k as f64 + 0.5);
            // Three windows, or two with columns beside them in the pavilions.
            let grand = long < 12.6;
            let places: &[f64] = if grand {
                &[-0.85, 0.85]
            } else {
                &[-1.95, 0.0, 1.95]
            };
            for d in places {
                self.school_window(p, m + d, 0.62, [4.6, 8.9]);
                self.school_window(p, m + d, 0.55, [12.3, 15.9]);
                self.of(PANE)
                    .glazed(p, [m + d - 0.5, m + d + 0.5], [1.1, 2.4], 0.02, 3.0);
            }
            if grand && self.near {
                self.of(BRICK);
                let brick = self.stone();
                for (d, y) in [
                    (-2.5, [FIRST + 0.1, LEDGE[0]]),
                    (2.5, [FIRST + 0.1, LEDGE[0]]),
                ]
                .into_iter()
                .chain([(-2.5, [SECOND, EAVES[0]]), (2.5, [SECOND, EAVES[0]])])
                {
                    let c = p.at(m + d, 0.0, 0.18);
                    self.column([c[0], c[2]], 0.42, y, brick);
                }
            }
        }
        self.of(BRICK);
        for k in 0..=bays as usize {
            let u = (wide * k as f64).clamp(0.55, long - 0.55);
            self.block_on(p, [u - 0.55, u + 0.55], [0.0, LEDGE[0]], [-0.05, 0.3]);
            self.block_on(p, [u - 0.5, u + 0.5], [LEDGE[1], EAVES[0]], [-0.05, 0.28]);
        }
    }

    /// The front between its pavilions: open rooms behind columns, on two floors.
    fn loggia_front(&mut self, p: Place, long: f64, low: f64) {
        let from = RING[2][0];
        let holes = LOGGIAS.map(|h| h.map(|v| v - from));
        let porch = PORCH.map(|v| v - from);
        self.of(BRICK);
        self.sheet(p, [0.0, long], [low, FIRST], 0.0);
        self.sheet(p, [0.0, long], [LEDGE[0] - 0.4, SECOND], 0.0);
        self.sheet(p, [0.0, long], [EAVES[0] - 0.4, TOP], 0.0);
        let mut u = 0.0;
        for h in holes.into_iter().chain([[long, long]]) {
            for y in [[FIRST, LEDGE[0] - 0.4], [SECOND, EAVES[0] - 0.4]] {
                self.sheet(p, [u, h[0]], y, 0.0);
            }
            u = h[1];
        }
        for h in holes {
            for y in [[FIRST, LEDGE[0] - 0.4], [SECOND, EAVES[0] - 0.4]] {
                self.open_room(p, h, y);
            }
        }
        // Small windows at the street, and those over the porch.
        for h in holes {
            for d in [1.6, 6.0] {
                self.school_window(p, h[0] + d, 0.5, [1.1, 2.4]);
            }
        }
        let m = f64::midpoint(porch[0], porch[1]);
        for d in [-0.95, 0.95] {
            self.school_window(p, m + d, 0.62, [12.3, 15.9]);
        }
        self.of(BRICK);
        for u in [0.6, holes[0][1] + 0.65, holes[1][0] - 0.65, long - 0.6] {
            self.block_on(p, [u - 0.5, u + 0.5], [low, LEDGE[0]], [-0.05, 0.26]);
            self.block_on(p, [u - 0.45, u + 0.45], [LEDGE[1], EAVES[0]], [-0.05, 0.24]);
        }
    }

    /// One loggia: a pale room with its floor and ceiling, four columns, the two of the
    /// middle close to each other, and a low wall of pierced stone.
    fn open_room(&mut self, p: Place, u: P2, y: P2) {
        self.of(PLASTER);
        self.sheet(p, u, y, -DEPTH);
        let plaster = self.stone();
        let c = |u: f64, y: f64, out: f64| p.at(u, y, out);
        let side = [p.u[0], 0.0, p.u[1]];
        for (u, toward) in [(u[0], side), (u[1], side.map(|v| -v))] {
            let wall = [
                c(u, y[0], 0.0),
                c(u, y[0], -DEPTH),
                c(u, y[1], -DEPTH),
                c(u, y[1], 0.0),
            ];
            self.face(Surface::Trim, &wall, toward, plaster);
        }
        for (h, up) in [(y[0], 1.0), (y[1], -1.0)] {
            let slab = [
                c(u[0], h, 0.0),
                c(u[1], h, 0.0),
                c(u[1], h, -DEPTH),
                c(u[0], h, -DEPTH),
            ];
            self.face(Surface::Trim, &slab, [0.0, up, 0.0], plaster);
        }
        let m = f64::midpoint(u[0], u[1]);
        self.of(PANE);
        for d in [-1.9, 1.9] {
            self.sheet(
                p,
                [m + d - 0.6, m + d + 0.6],
                [y[0], y[0] + 3.2],
                -DEPTH + 0.04,
            );
        }
        self.of(BRICK);
        let brick = self.stone();
        for d in [u[0] + 0.45, m - 0.52, m + 0.52, u[1] - 0.45] {
            let q = p.at(d, 0.0, -0.45);
            self.column([q[0], q[2]], 0.40, y, brick);
        }
        self.of(PALE);
        for part in [[u[0] + 0.85, m - 0.95], [m + 0.95, u[1] - 0.85]] {
            self.block_on(p, part, [y[0], y[0] + 0.18], [-0.6, -0.3]);
            self.block_on(p, part, [y[0] + 0.82, y[0] + 1.0], [-0.62, -0.26]);
            let count = 5;
            for k in 0..=count {
                let at =
                    part[0] + 0.12 + (part[1] - part[0] - 0.24) * f64::from(k) / f64::from(count);
                self.block_on(
                    p,
                    [at - 0.11, at + 0.11],
                    [y[0] + 0.18, y[0] + 0.82],
                    [-0.56, -0.34],
                );
            }
        }
    }

    fn school_parapet(&mut self) {
        self.of(BRICK);
        let n = RING.len();
        for k in 0..n {
            let (p, long) = Place::between(RING[k], RING[(k + 1) % n]);
            self.block_on(p, [0.0, long], [TOP, TOP + 0.75], [-0.75, -0.25]);
            if long < 5.0 || !self.near {
                continue;
            }
            // Stepped blocks at each end and in the middle of a pavilion.
            let mut at = vec![0.6, long - 0.6];
            if long < 14.0 {
                at.push(long / 2.0);
            } else {
                at.extend([long * 0.3, long * 0.7]);
            }
            for u in at {
                self.block_on(p, [u - 0.9, u + 0.9], [TOP, TOP + 1.15], [-0.85, -0.1]);
                self.block_on(
                    p,
                    [u - 0.5, u + 0.5],
                    [TOP + 1.15, TOP + 1.7],
                    [-0.8, -0.15],
                );
            }
        }
    }

    /// Four slopes of old tiles, and glass over the courts in the middle.
    fn school_roof(&mut self) {
        let ring = |inset: f64, y: f64| -> [P3; 4] {
            let (x, z) = ([1.6 + inset, 53.2 - inset], [1.2 + inset, 77.4 - inset]);
            [
                [x[0], y, z[0]],
                [x[1], y, z[0]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ]
        };
        const OUT: [P3; 4] = [
            [0.0, 1.0, -0.4],
            [0.4, 1.0, 0.0],
            [0.0, 1.0, 0.4],
            [-0.4, 1.0, 0.0],
        ];
        let (low, high) = (ring(0.0, TOP + 0.1), ring(13.0, 22.6));
        let (sill, top) = (ring(13.0, 23.2), ring(17.0, 24.6));
        for k in 0..4 {
            let l = (k + 1) % 4;
            self.of(TILE);
            let tile = self.stone();
            self.face(
                Surface::Trim,
                &[low[k], low[l], high[l], high[k]],
                OUT[k],
                tile,
            );
            self.of(PALE);
            let pale = self.stone();
            let out = [OUT[k][0], 0.0, OUT[k][2]];
            self.face(
                Surface::Trim,
                &[high[k], high[l], sill[l], sill[k]],
                out,
                pale,
            );
            self.of(ROOF_GLASS);
            let glass = self.stone();
            self.face(
                Surface::Trim,
                &[sill[k], sill[l], top[l], top[k]],
                OUT[k],
                glass,
            );
        }
        self.of(ROOF_GLASS);
        let glass = self.stone();
        self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], glass);
        // The arms to the east and to the west have their own.
        self.of(TILE);
        let tile = self.stone();
        for (x, z) in [([52.0, 57.6], [25.6, 52.6]), ([0.6, 3.0], [25.4, 53.0])] {
            let y = TOP + 0.12;
            let lid = [
                [x[0], y, z[0]],
                [x[1], y, z[0]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ];
            self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], tile);
        }
    }

    /// Two columns, a pediment with the name on it, and stairs down to each side.
    fn museum_porch(&mut self, low: f64) {
        let [l, r] = PORCH;
        let (p, _) = Place::between([l, 0.9], [r, 0.9]);
        let long = r - l;
        const OUT: f64 = 1.7;
        self.of(PALE)
            .block_on(p, [-0.6, long + 0.6], [low, FIRST], [0.0, 4.6]);
        self.of(PLASTER);
        self.sheet(
            p,
            [long / 2.0 - 1.15, long / 2.0 + 1.15],
            [FIRST, 7.9],
            0.03,
        );
        self.of(PANE);
        self.sheet(
            p,
            [long / 2.0 - 0.85, long / 2.0 + 0.85],
            [FIRST, 7.4],
            0.06,
        );
        self.of(BRICK);
        let brick = self.stone();
        for u in [0.5, long - 0.5] {
            let c = p.at(u, 0.0, OUT - 0.5);
            self.column([c[0], c[2]], 0.46, [FIRST, 9.3], brick);
            self.block_on(p, [u - 0.45, u + 0.45], [FIRST, 9.3], [0.0, 0.3]);
        }
        self.block_on(p, [0.0, long], [9.3, 10.7], [0.0, OUT]);
        self.of(DARK_STONE);
        self.block_on(p, [-0.35, long + 0.35], [10.7, 11.0], [0.0, OUT + 0.4]);
        self.of(BRICK)
            .gable(p, [-0.1, long + 0.1], [11.0, 12.1], [0.0, OUT]);
        self.of(DARK_STONE);
        for (a, b) in [
            ([-0.4, 11.0], [long / 2.0, 12.3]),
            ([long + 0.4, 11.0], [long / 2.0, 12.3]),
        ] {
            let c = |q: P2, up: f64, out: f64| p.at(q[0], q[1] + up, out);
            let stone = self.stone();
            let front = [
                c(a, 0.0, OUT + 0.4),
                c(b, 0.0, OUT + 0.4),
                c(b, 0.3, OUT + 0.4),
                c(a, 0.3, OUT + 0.4),
            ];
            self.face(Surface::Trim, &front, p.out(), stone);
            let top = [
                c(a, 0.3, OUT + 0.4),
                c(b, 0.3, OUT + 0.4),
                c(b, 0.3, 0.0),
                c(a, 0.3, 0.0),
            ];
            self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], stone);
        }
        self.of(RED);
        self.letters(
            p.moved(0.0, OUT + 0.08),
            "PINACOTECA",
            long / 2.0,
            9.65,
            0.72,
        );
        // The landing has a wall of pierced stone, and a flight at each end.
        let steps = if self.near { 20 } else { 1 };
        for way in [-1.0, 1.0] {
            let from = long / 2.0 + way * (long / 2.0 + 0.6);
            self.of(PALE);
            let run = 6.4;
            for k in 0..steps {
                let (k, n) = (k as f64, f64::from(steps));
                let (a, b) = (from + way * run * k / n, from + way * run * (k + 1.0) / n);
                let y = FIRST * (1.0 - (k + if steps == 1 { 0.5 } else { 1.0 }) / n);
                self.block_on(p, [a.min(b), a.max(b)], [low, y.max(0.06)], [1.6, 4.3]);
            }
            for out in [[1.3, 1.6], [4.3, 4.6]] {
                self.stair_rail(p, [from, from + way * run], out, low);
            }
            for (u, y) in [(from, FIRST), (from + way * run, 0.0)] {
                for out in [1.45, 4.45] {
                    self.of(PALE);
                    self.block_on(
                        p,
                        [u - 0.42, u + 0.42],
                        [low, y + 1.45],
                        [out - 0.42, out + 0.42],
                    );
                    self.block_on(
                        p,
                        [u - 0.5, u + 0.5],
                        [y + 1.45, y + 1.62],
                        [out - 0.5, out + 0.5],
                    );
                    let c = p.at(u, 0.0, out);
                    self.stone_urn([c[0], c[2]], y + 1.62);
                }
            }
        }
        self.of(PALE);
        self.block_on(p, [0.0, long], [FIRST + 0.85, FIRST + 1.02], [4.28, 4.62]);
        self.block_on(p, [0.0, long], [FIRST, FIRST + 0.2], [4.3, 4.6]);
        if self.near {
            for k in 0..=9 {
                let u = 0.2 + (long - 0.4) * f64::from(k) / 9.0;
                self.block_on(
                    p,
                    [u - 0.14, u + 0.14],
                    [FIRST + 0.2, FIRST + 0.85],
                    [4.34, 4.56],
                );
            }
        }
    }

    /// The wall beside a flight, which comes down with it.
    fn stair_rail(&mut self, p: Place, u: P2, out: P2, low: f64) {
        self.of(PALE);
        let pale = self.stone();
        let c = |u: f64, y: f64, o: f64| p.at(u, y, o);
        let (a, b) = (FIRST + 0.95, 0.95);
        for (o, n) in [(out[0], -1.0), (out[1], 1.0)] {
            let face = [
                c(u[0], low, o),
                c(u[1], low, o),
                c(u[1], b, o),
                c(u[0], a, o),
            ];
            self.face(Surface::Trim, &face, p.out().map(|v| v * n), pale);
        }
        let top = [
            c(u[0], a, out[0]),
            c(u[1], b, out[0]),
            c(u[1], b, out[1]),
            c(u[0], a, out[1]),
        ];
        self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], pale);
    }

    /// A dark urn with a clipped bush in it.
    fn stone_urn(&mut self, c: P2, y: f64) {
        if !self.near {
            return;
        }
        self.of(BRONZE);
        let dark = self.stone();
        let urn = [
            [0.20, y],
            [0.20, y + 0.08],
            [0.09, y + 0.18],
            [0.24, y + 0.38],
            [0.27, y + 0.62],
            [0.36, y + 0.70],
        ];
        self.lathe(c, &urn, 8, dark);
        let leaf = self.trim(Trim::Hedge, 0);
        let ball = [
            [0.12, y + 0.68],
            [0.34, y + 0.84],
            [0.34, y + 1.02],
            [0.18, y + 1.2],
            [0.02, y + 1.24],
        ];
        self.lathe(c, &ball, 8, leaf);
    }
}
