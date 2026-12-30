//! Estação Pinacoteca, on Largo General Osório: the red offices that Ramos de Azevedo
//! built for the Sorocabana in 1914, later the seat of the political police and now a
//! museum and the Memorial da Resistência. Outline and height of the map; the rest from
//! photographs that were only looked at (docs/mapa.md). Materials in
//! `julio_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model};
use crate::buildings::Body;
use crate::geo::P2;

const BRICK: u8 = 69;
const STONE: u8 = 70;
const PANES: u8 = 71;
const TILE: u8 = 22;
const DARK: u8 = 19;
const WHITE: u8 = 32;

/// Its corner on Rua Mauá nearest to the Júlio Prestes, as the plan moves it, and the
/// frame: along the street, and into the building.
const CORNER: P2 = [1686.1, -2537.5];
const ALONG: P2 = [0.997_244, 0.074_19];
const IN: P2 = [0.074_19, -0.997_244];
const SIZE: P2 = [80.8, 18.7];
/// Where the two towers stand along the front.
const TOWERS: [P2; 2] = [[20.6, 28.6], [52.2, 60.2]];
const SECOND: P2 = [4.9, 5.4];
const LEDGE: P2 = [12.5, 13.5];
const EAVES: f64 = 18.6;
const ATTIC: f64 = 21.4;
pub(super) const TOP: f64 = 24.8;

impl Model<'_> {
    pub(super) fn red_offices(&mut self, body: &Body) {
        self.f = Frame {
            corner: CORNER,
            x: ALONG,
            z: IN,
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.5;
        let ring = [[0.0, 0.0], [SIZE[0], 0.0], SIZE, [0.0, SIZE[1]]];
        for k in 0..4 {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % 4]);
            self.of(BRICK).sheet(p, [0.0, long], [low, EAVES], 0.0);
            if k % 2 == 1 {
                self.oso_bays(p, [0.0, long], 3);
                continue;
            }
            let [a, b] = TOWERS;
            // Seen from the yard they come the other way round.
            let [a, b] = if k == 0 {
                [a, b]
            } else {
                [[long - b[1], long - b[0]], [long - a[1], long - a[0]]]
            };
            self.oso_bays(p, [0.0, a[0]], 4);
            self.oso_bays(p, [a[1], b[0]], 5);
            self.oso_bays(p, [b[1], long], 4);
            for u in [a, b] {
                self.oso_tower_front(p, u);
            }
            self.oso_attic(p, [a[1], b[0]]);
            self.oso_marquise(p, [a[0] - 4.0, b[1] + 4.0]);
        }
        for k in 0..4 {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % 4]);
            self.of(STONE);
            for u in [[0.0, 0.95], [long - 0.95, long]] {
                self.block_on(p, u, [1.0, EAVES - 0.4], [-0.05, 0.2]);
            }
        }
        self.of(STONE);
        self.hoops(
            &ring,
            &[
                ([-0.6, 0.95], 0.14),
                ([SECOND[0], SECOND[1]], 0.12),
                ([LEDGE[0], LEDGE[0] + 0.35], 0.18),
                ([LEDGE[1] - 0.4, LEDGE[1]], 0.6),
            ],
        );
        self.of(DARK);
        self.hoops(&ring, &[([EAVES - 0.4, EAVES], 0.7)]);
        self.oso_roofs();
    }

    /// Arches at the street, tall ones over them and wide ones under the eaves.
    fn oso_bays(&mut self, p: Place, u: P2, count: usize) {
        let bay = (u[1] - u[0]) / count as f64;
        if !self.near {
            self.of(PANES);
            for y in [[8.2, 11.2], [14.4, 17.2]] {
                for k in 0..count {
                    let m = u[0] + bay * (k as f64 + 0.5);
                    self.sheet(p, [m - 1.3, m + 1.3], y, 0.04);
                }
            }
            return;
        }
        for k in 0..count {
            let m = u[0] + bay * (k as f64 + 0.5);
            let door = Window {
                u: m,
                half: 1.3,
                y: [0.2, 2.3],
                deep: 0.0,
                lace: Lace::Gate,
            };
            self.oso_window(p, door, 0.3);
            let tall = Window {
                half: 1.25,
                y: [7.9, 10.3],
                lace: Lace::Panes,
                ..door
            };
            self.oso_window(p, tall, 0.75);
            self.of(PANES);
            self.sheet(p, [m - 0.9, m + 0.9], [6.1, 7.0], 0.03);
            self.oso_wide(p, m, 1.65, [14.3, 17.4]);
            if self.near && k > 0 {
                let side = u[0] + bay * k as f64;
                self.of(BRICK);
                self.block_on(
                    p,
                    [side - 0.3, side + 0.3],
                    [SECOND[1], LEDGE[0]],
                    [0.0, 0.2],
                );
                self.of(STONE);
                self.block_on(p, [side - 0.4, side + 0.4], [9.9, 10.3], [0.0, 0.3]);
            }
        }
        if self.near {
            let count = ((u[1] - u[0]) / 0.7) as usize;
            self.of(STONE);
            for k in 0..count {
                let at = u[0] + (u[1] - u[0]) * (k as f64 + 0.5) / count as f64;
                self.block_on(p, [at - 0.16, at + 0.16], [12.85, 13.1], [0.0, 0.45]);
            }
        }
    }

    /// An arch with a double band of stone over it.
    fn oso_window(&mut self, p: Place, w: Window, band: f64) {
        self.lace(p, w, 0.04);
        if self.near {
            self.of(STONE);
            self.hood(p, w, [0.0, 0.2], 0.16);
            self.hood(p, w, [band - 0.08, band + 0.14], 0.12);
            self.block_on(
                p,
                [w.u - w.half - 0.25, w.u + w.half + 0.25],
                [w.y[0] - 0.24, w.y[0]],
                [0.0, 0.2],
            );
        }
    }

    /// A wide window under a flat arch.
    fn oso_wide(&mut self, p: Place, m: f64, half: f64, y: P2) {
        let steps = if self.near { 6 } else { 2 };
        let rise = half * 0.36;
        let at = |k: usize, by: f64| {
            let t = 2.0 * k as f64 / steps as f64 - 1.0;
            [
                m + (half + by) * t,
                y[1] - rise * t * t + by * (1.0 - 0.4 * t * t),
            ]
        };
        self.of(PANES);
        for k in 0..steps {
            let (a, b) = (at(k, 0.0), at(k + 1, 0.0));
            self.slabs(p, &[[a[0], y[0]], [b[0], y[0]], b, a], 0.04);
        }
        if !self.near {
            return;
        }
        self.of(STONE);
        for k in 0..steps {
            let part = [at(k, 0.0), at(k + 1, 0.0), at(k + 1, 0.42), at(k, 0.42)];
            self.slabs(p, &part, 0.14);
        }
        for side in [m - half - 0.3, m + half] {
            self.block_on(p, [side, side + 0.3], [y[0], y[1] - rise], [0.0, 0.14]);
        }
        self.block_on(
            p,
            [m - half - 0.35, m + half + 0.35],
            [y[0] - 0.24, y[0]],
            [0.0, 0.22],
        );
    }

    /// The narrow front of a tower, between banded strips of stone.
    fn oso_tower_front(&mut self, p: Place, u: P2) {
        let m = f64::midpoint(u[0], u[1]);
        self.of(BRICK);
        self.block_on(p, [u[0], u[1]], [0.0, TOP - 0.9], [-0.5, 0.35]);
        let q = p.moved(0.0, 0.35);
        for (y, half) in [([0.2, 2.3], 1.3), ([7.4, 10.2], 1.3)] {
            let lace = if y[0] < 1.0 { Lace::Gate } else { Lace::Panes };
            let w = Window {
                u: m,
                half,
                y,
                deep: 0.0,
                lace,
            };
            self.oso_window(q, w, 0.8);
        }
        for y in [[14.2, 16.4], [18.9, 20.5]] {
            for d in [-0.85, 0.85] {
                let w = Window {
                    u: m + d,
                    half: 0.6,
                    y,
                    deep: 0.0,
                    lace: Lace::Panes,
                };
                self.oso_window(q, w, 0.3);
            }
        }
        self.of(STONE);
        for side in [[u[0], u[0] + 1.05], [u[1] - 1.05, u[1]]] {
            self.block_on(q, side, [0.95, 23.0], [-0.05, 0.2]);
            if self.near {
                let mut y = 5.6;
                while y < 22.5 {
                    self.block_on(q, side, [y, y + 0.42], [0.1, 0.28]);
                    y += 0.95;
                }
            }
        }
        self.block_on(
            q,
            [u[0] - 0.1, u[1] + 0.1],
            [LEDGE[1] - 0.4, LEDGE[1]],
            [0.0, 0.5],
        );
        self.block_on(
            q,
            [u[0] - 0.1, u[1] + 0.1],
            [EAVES - 0.3, EAVES],
            [0.0, 0.35],
        );
        if self.near {
            // A round head over the last pair, with a relief in it.
            let head = Window {
                u: m,
                half: 2.3,
                y: [18.8, 20.6],
                deep: 0.0,
                lace: Lace::Panes,
            };
            self.hood(q, head, [0.0, 0.4], 0.3);
            self.ring(q, [m, 21.9], [0.3, 0.6], [0.0, 0.14]);
        }
        self.of(DARK);
        for u in [u[0] + 0.5, u[1] - 0.5] {
            let c = q.at(u, 0.0, -0.4);
            self.block_on(q, [u - 0.75, u + 0.75], [22.8, 23.5], [-1.1, 0.75]);
            let stone = self.stone();
            if self.near {
                let cap = [
                    [0.55, TOP],
                    [0.55, TOP + 0.9],
                    [0.8, TOP + 1.0],
                    [0.8, TOP + 1.25],
                    [0.4, TOP + 1.5],
                    [0.05, TOP + 1.9],
                ];
                self.spire([c[0], c[2]], &cap, 4, stone);
            }
        }
    }

    /// The low storey between the towers, all small windows.
    fn oso_attic(&mut self, p: Place, u: P2) {
        let q = p.moved(0.0, -0.4);
        self.of(BRICK).sheet(q, u, [EAVES, ATTIC], 0.0);
        let bay = (u[1] - u[0]) / 5.0;
        for k in 0..5 {
            let m = u[0] + bay * (f64::from(k) + 0.5);
            for d in [-1.2, 0.0, 1.2] {
                self.of(PANES);
                self.sheet(q, [m + d - 0.42, m + d + 0.42], [19.2, 20.6], 0.03);
            }
            if self.near {
                self.of(STONE);
                self.block_on(q, [m - 1.8, m + 1.8], [18.95, 19.2], [0.0, 0.14]);
                self.block_on(q, [m - 1.8, m + 1.8], [20.6, 20.8], [0.0, 0.12]);
            }
        }
        self.of(DARK);
        self.block_on(q, u, [ATTIC - 0.3, ATTIC], [-0.4, 0.55]);
    }

    fn oso_marquise(&mut self, p: Place, u: P2) {
        self.of(WHITE);
        self.block_on(p, u, [4.35, 4.75], [0.0, 3.0]);
        if !self.near {
            return;
        }
        self.of(DARK);
        let iron = self.stone();
        let count = ((u[1] - u[0]) / 4.8).round() as usize;
        for k in 0..=count {
            let at = u[0] + (u[1] - u[0]) * k as f64 / count as f64;
            let c = |y: f64, out: f64| p.at(at.clamp(u[0] + 0.2, u[1] - 0.2), y, out);
            self.limb(c(2.9, 0.05), c(3.7, 0.7), [0.09, 0.08], 5, iron);
            self.limb(c(3.7, 0.7), c(4.35, 2.3), [0.08, 0.06], 5, iron);
        }
    }

    /// Low roofs of tiles, and the two towers that go through from front to back.
    fn oso_roofs(&mut self) {
        let [w, d] = SIZE;
        let m = d / 2.0;
        let [a, b] = TOWERS;
        let mut slopes: Vec<(Vec<super::P3>, super::P3)> = Vec::new();
        for (x, hip, y) in [
            ([-0.5, a[0]], Some(0), EAVES),
            ([a[1], b[0]], None, ATTIC),
            ([b[1], w + 0.5], Some(1), EAVES),
        ] {
            let ridge = |k: usize| {
                let inset = if hip == Some(k) { 8.0 } else { 0.0 };
                let x = if k == 0 { x[0] + inset } else { x[1] - inset };
                [x, y + 2.3, m]
            };
            let e = |k: usize, z: f64| [x[k], y, z];
            for (z, way) in [(-0.4, -0.3), (d + 0.4, 0.3)] {
                slopes.push((vec![e(0, z), e(1, z), ridge(1), ridge(0)], [0.0, 1.0, way]));
            }
            if let Some(k) = hip {
                let way = if k == 0 { -0.3 } else { 0.3 };
                slopes.push((vec![e(k, -0.4), e(k, d + 0.4), ridge(k)], [way, 1.0, 0.0]));
            }
        }
        self.of(TILE);
        let tile = self.stone();
        for (slope, toward) in &slopes {
            self.shell(slope, *toward, tile);
        }
        for x in TOWERS {
            for (from, to) in [([x[0], d], [x[0], 0.0]), ([x[1], 0.0], [x[1], d])] {
                let (p, long) = Place::between(from, to);
                self.of(BRICK)
                    .sheet(p, [0.0, long], [EAVES, TOP - 0.9], 0.0);
                self.of(STONE);
                self.block_on(p, [0.0, long], [22.3, 22.6], [0.0, 0.2]);
                if self.near {
                    // A blind arch between the roof and the eaves, and corbels.
                    let w = Window {
                        u: 3.2,
                        half: 2.0,
                        y: [18.6, 19.6],
                        deep: 0.0,
                        lace: Lace::Panes,
                    };
                    self.hood(p, w, [0.0, 0.35], 0.16);
                    for k in 0..16 {
                        let u = long * (f64::from(k) + 0.5) / 16.0;
                        self.block_on(p, [u - 0.18, u + 0.18], [22.9, 23.8], [0.0, 0.3]);
                    }
                }
            }
            self.of(DARK);
            let dark = self.stone();
            let (l, r) = (x[0] - 0.6, x[1] + 0.6);
            self.cuboid([l, r], [TOP - 0.95, TOP - 0.35], [-1.0, d + 1.0], dark);
            for (side, way) in [(l, -0.3), (r, 0.3)] {
                let c = f64::midpoint(l, r);
                let v = [
                    [side, TOP - 0.35, -1.0],
                    [side, TOP - 0.35, d + 1.0],
                    [c, TOP + 0.5, d + 1.0],
                    [c, TOP + 0.5, -1.0],
                ];
                self.shell(&v, [way, 1.0, 0.0], dark);
            }
            for (z, way) in [(-1.0, -1.0), (d + 1.0, 1.0)] {
                let c = f64::midpoint(l, r);
                let v = [[l, TOP - 0.35, z], [r, TOP - 0.35, z], [c, TOP + 0.5, z]];
                self.face(Surface::Trim, &v, [0.0, 0.0, way], dark);
            }
        }
    }
}
