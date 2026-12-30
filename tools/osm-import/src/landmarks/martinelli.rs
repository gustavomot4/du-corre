//! Edifício Martinelli, 1929: rose render in four bodies over one base, a slate
//! mansard with white dormers, the terrace and the house of its owner on the roof.
//! Outline of the map; storeys, bands and the roof from photographs that were only
//! looked at (docs/mapa.md). Walls in `tower_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::towers::CONCRETE;
use super::walls::{Lace, Place, Window};
use super::{Frame, Model, P3};
use crate::buildings::Body;
use crate::geo::{P2, add, cross, dot, mul, sub, unit};
use crate::mesh::quad;
use crate::terrain::Terrain;

const ROSE_BAYS: u8 = 38;
const ROSE_BASE: u8 = 39;
const ROSE_STONE: u8 = 40;
const TERRACE: u8 = 43;
const HOUSE: u8 = 44;
const RED: u8 = 45;
const SLATE: u8 = 19;
const LIME: u8 = 21;
const STEEL: u8 = 17;

/// The left end of the front, for who looks at it from the Avenida São João.
const CORNER: P2 = [2145.3, -1755.0];
const ALONG: P2 = [-0.8633, -0.5046];
const INTO: P2 = [-0.5046, 0.8633];

/// Tops of the base, of the plain floors, of the ones between pilasters, of the great
/// cornice and of the slates.
const BASE: f64 = 17.6;
const PLAIN: f64 = 72.3;
const PILASTERS: f64 = 83.8;
const CORNICE: f64 = 85.4;
pub(super) const ROOF: f64 = 89.8;
const BAY: f64 = 2.9;

/// The base goes straight along the street; over it the bodies stand apart.
const FOOT: [P2; 8] = [
    [0.0, 0.0],
    [66.7, 0.0],
    [69.4, 2.7],
    [68.4, 19.6],
    [47.7, 19.6],
    [47.7, 31.6],
    [-3.3, 30.0],
    [-1.9, 2.3],
];

impl Model<'_> {
    pub(super) fn martinelli(&mut self, body: &Body, terrain: &Terrain) {
        self.f = Frame {
            corner: CORNER,
            x: ALONG,
            z: INTO,
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        self.rose_base(low, terrain);
        self.rose_floors(&ring);
        self.tiled_floor();
        self.owners_house();
    }

    fn rose_base(&mut self, low: f64, terrain: &Terrain) {
        let mut from = 0.0;
        for k in 0..FOOT.len() {
            let (p, long) = Place::between(FOOT[k], FOOT[(k + 1) % FOOT.len()]);
            self.of(ROSE_BASE);
            let bays = (long / BAY).round().max(1.0);
            self.below_the_square(p, long / bays, bays as usize, low, terrain);
            // Stretched a little, so that each side has whole bays.
            let color = self.stone();
            let v = [(0.0, 0.0), (long, 0.0), (long, BASE), (0.0, BASE)].map(|(u, h)| {
                let uv = [from + u / long * bays * BAY, h];
                self.vertex(p.at(u, h, 0.0), p.out(), uv, color)
            });
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
            from += bays * BAY;
            if self.near && long > 5.0 {
                self.of(ROSE_STONE);
                for i in 0..=bays as usize {
                    let u = long * i as f64 / bays;
                    self.block_on(p, [u - 0.42, u + 0.42], [low, 11.3], [-0.1, 0.26]);
                }
                // Iron and glass over the shops.
                self.of(RED);
                if k != 3 && k != 4 {
                    for i in 0..(bays / 3.0) as usize {
                        let u = long / bays * 3.0 * i as f64 + 0.6;
                        let wide = long / bays * 3.0 - 1.2;
                        self.block_on(p, [u, u + wide], [4.35, 4.62], [0.0, 2.3]);
                    }
                }
            }
        }
        self.of(ROSE_STONE);
        let rows = [
            ([11.3, 11.9], 0.35),
            ([16.7, 17.2], 0.55),
            ([17.2, BASE + 0.1], 1.1),
        ];
        self.hoops(&FOOT, &rows);
        let color = self.stone();
        let lid: Vec<P3> = FOOT.iter().map(|q| [q[0], BASE, q[1]]).collect();
        self.lens_lid(&lid, 1.0, color);
        for k in 0..FOOT.len() {
            let (a, b) = (FOOT[k], FOOT[(k + 1) % FOOT.len()]);
            let out = mul(Place::between(a, b).0.n, 0.7);
            self.balustrade(add(a, out), add(b, out), BASE + 0.1);
        }
    }

    /// The avenue falls towards the valley: the shops go down with it, and where it is
    /// deep enough there is one more floor of them.
    fn below_the_square(&mut self, p: Place, wide: f64, bays: usize, low: f64, terrain: &Terrain) {
        const FLOOR: f64 = 4.6;
        let color = self.stone();
        for i in 0..bays {
            let u = [wide * i as f64, wide * (i + 1) as f64];
            let c = p.at((u[0] + u[1]) / 2.0, 0.0, 0.8);
            let ground = terrain.height(self.f.plan(c[0], c[2])) - self.f.y;
            // Of the pictures of a shop: all of it, or only the panes near its floor.
            let v0 = if ground < -3.4 {
                [low + FLOOR, FLOOR]
            } else {
                [0.6, 0.9]
            };
            let v = [
                (u[0], low, 0),
                (u[1], low, 0),
                (u[1], 0.0, 1),
                (u[0], 0.0, 1),
            ]
            .map(|(a, h, k)| {
                let uv = [(a / wide) * BAY, v0[k]];
                self.vertex(p.at(a, h, 0.0), p.out(), uv, color)
            });
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
    }

    /// Where two walls make a corner that sticks out.
    fn sticks_out(ring: &[P2], k: usize) -> bool {
        let n = ring.len();
        let before = unit(sub(ring[k], ring[(k + n - 1) % n]));
        let after = unit(sub(ring[(k + 1) % n], ring[k]));
        cross(before, after) > 0.5
    }

    fn rose_floors(&mut self, ring: &[P2]) {
        let n = ring.len();
        // Walls of the map in short pieces are one wall here.
        let corners: Vec<P2> = (0..n)
            .filter(|k| {
                let before = unit(sub(ring[*k], ring[(k + n - 1) % n]));
                let after = unit(sub(ring[(k + 1) % n], ring[*k]));
                dot(before, after) < 0.985
            })
            .map(|k| ring[k])
            .collect();
        let n = corners.len();
        for k in 0..n {
            let (p, long) = Place::between(corners[k], corners[(k + 1) % n]);
            if long < 2.6 {
                self.of(ROSE_STONE);
                self.sheet(p, [0.0, long], [BASE, PILASTERS], 0.0);
                continue;
            }
            let bays = (long / BAY).round().max(1.0);
            let from = 60.0 * BAY - (long - bays * BAY) / 2.0;
            self.of(ROSE_BAYS);
            self.glazed(p, [0.0, long], [BASE, PLAIN], 0.0, from);
            self.glazed(p, [0.0, long], [PLAIN + 1.2, PILASTERS], 0.0, from);
            self.of(ROSE_STONE);
            self.sheet(p, [0.0, long], [PLAIN, PLAIN + 1.2], 0.05);
            if !self.near {
                continue;
            }
            for (end, at) in [(k, 0.0), ((k + 1) % n, long)] {
                if Self::sticks_out(&corners, end) {
                    let u = if at > 0.0 {
                        [long - 0.95, long + 0.1]
                    } else {
                        [-0.1, 0.95]
                    };
                    self.block_on(p, u, [BASE, PLAIN], [-0.1, 0.16]);
                }
            }
            for i in 0..=bays as usize {
                let u = (long - bays * BAY) / 2.0 + BAY * i as f64;
                let u = u.clamp(0.3, long - 0.3);
                self.block_on(p, [u - 0.3, u + 0.3], [PLAIN + 1.2, PILASTERS], [-0.1, 0.3]);
            }
        }
        self.of(ROSE_STONE);
        let rows = [
            ([PLAIN, PLAIN + 0.5], 0.3),
            ([PLAIN + 0.5, PLAIN + 1.2], 0.7),
            ([PILASTERS, PILASTERS + 0.9], 0.4),
            ([PILASTERS + 0.9, CORNICE], 1.35),
        ];
        self.hoops(&corners, &rows);
        if self.near {
            // Brackets under the great cornice.
            for k in 0..n {
                let (p, long) = Place::between(corners[k], corners[(k + 1) % n]);
                let count = (long / 1.45).floor() as usize;
                for i in 0..count {
                    let u = long * (i as f64 + 0.5) / count as f64;
                    let y = [PILASTERS + 0.1, PILASTERS + 0.9];
                    self.block_on(p, [u - 0.16, u + 0.16], y, [0.3, 1.1]);
                }
            }
        }
        self.mansard_of(&corners);
    }

    /// Slates that lean in, a white dormer in each bay and a red ledge on top.
    fn mansard_of(&mut self, corners: &[P2]) {
        const LEAN: f64 = 1.25;
        let n = corners.len();
        let inner = Self::shrunk(corners, LEAN);
        for k in 0..n {
            let l = (k + 1) % n;
            let (p, long) = Place::between(corners[k], corners[l]);
            self.of(SLATE);
            let slate = self.stone();
            let roof = [
                [corners[k][0], CORNICE, corners[k][1]],
                [corners[l][0], CORNICE, corners[l][1]],
                [inner[l][0], ROOF, inner[l][1]],
                [inner[k][0], ROOF, inner[k][1]],
            ];
            self.shell(&roof, [p.n[0], 0.4, p.n[1]], slate);
            let count = ((long - 1.4) / BAY).round();
            if count < 1.0 {
                continue;
            }
            for i in 0..count as usize {
                let u = long * (i as f64 + 0.5) / count;
                self.of(LIME);
                let half = 0.72;
                if self.near {
                    let y = [CORNICE + 0.2, CORNICE + 2.75];
                    self.block_on(p, [u - half, u + half], y, [-1.2, -0.05]);
                    self.block_on(
                        p,
                        [u - half - 0.18, u + half + 0.18],
                        [y[1], y[1] + 0.28],
                        [-1.2, 0.15],
                    );
                    let w = Window {
                        u,
                        half: 0.42,
                        y: [CORNICE + 0.65, CORNICE + 2.35],
                        deep: 0.0,
                        lace: Lace::Sashes,
                    };
                    self.lace(p, w, -0.03);
                } else {
                    let y = [CORNICE + 0.2, CORNICE + 2.75];
                    self.sheet(p, [u - half, u + half], y, -0.05);
                }
            }
        }
        self.of(RED);
        self.hoops(&inner, &[([ROOF - 0.5, ROOF + 0.15], 0.35)]);
        for k in 0..n {
            let (a, b) = (inner[k], inner[(k + 1) % n]);
            self.balustrade(a, b, ROOF + 0.15);
            if self.near && Self::sticks_out(&inner, k) {
                self.obelisk(a, ROOF + 0.15, 3.3);
            }
        }
    }

    /// The same outline, `by` inside.
    fn shrunk(ring: &[P2], by: f64) -> Vec<P2> {
        let n = ring.len();
        let way = |k: usize| Place::between(ring[k], ring[(k + 1) % n]).0.n;
        (0..n)
            .map(|k| {
                let (a, b) = (way((k + n - 1) % n), way(k));
                let both = add(a, b);
                sub(ring[k], mul(both, by / (1.0 + dot(a, b)).max(0.5)))
            })
            .collect()
    }

    fn obelisk(&mut self, c: P2, y: f64, tall: f64) {
        self.of(LIME);
        let stone = self.stone();
        let shape = [
            [0.36, 0.0],
            [0.36, 0.30],
            [0.22, 0.34],
            [0.34, 0.42],
            [0.20, 0.50],
            [0.10, 0.96],
            [0.01, 1.0],
        ];
        self.spire(c, &shape.map(|[r, h]| [r, y + h * tall]), 4, stone);
    }

    /// The floor of yellow tiles over all of it.
    fn tiled_floor(&mut self) {
        self.of(TERRACE);
        let tiles = self.stone();
        // Between the light wells the bodies are plain rectangles.
        for (x, z) in [
            ([-2.4, 10.0], [1.0, 29.4]),
            ([10.0, 20.1], [7.4, 21.3]),
            ([20.1, 28.2], [1.2, 30.0]),
            ([28.2, 38.4], [7.0, 21.6]),
            ([38.4, 46.6], [1.2, 30.4]),
            ([46.6, 56.8], [7.0, 18.4]),
            ([56.8, 68.2], [1.2, 18.4]),
        ] {
            let y = ROOF + 0.05;
            let floor = [
                [x[0], y, z[0]],
                [x[1], y, z[0]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ];
            self.shell(&floor, [0.0, 1.0, 0.0], tiles);
        }
    }

    /// Two pink houses with porches, and the tower between them.
    fn owners_house(&mut self) {
        for x in [[20.6, 28.0], [38.6, 46.2]] {
            self.pink_box(x, [8.6, 19.6], [ROOF, ROOF + 7.2]);
            self.roof_porch(x, 8.6);
        }
        self.pink_box([2.0, 9.4], [9.0, 25.0], [ROOF, ROOF + 3.7]);
        self.pink_box([57.6, 66.4], [7.0, 15.6], [ROOF, ROOF + 3.7]);
        self.pink_box([29.2, 37.4], [9.2, 17.2], [ROOF, ROOF + 4.0]);
        self.pink_box([30.1, 36.5], [9.8, 16.6], [ROOF + 4.0, ROOF + 11.2]);
        self.pink_box([30.5, 36.1], [10.2, 16.2], [ROOF + 11.2, ROOF + 15.2]);
        self.of(STEEL);
        let steel = self.stone();
        let mast = |y: f64| [33.3, ROOF + y, 13.2];
        self.limb(mast(15.2), mast(24.0), [0.09, 0.03], 5, steel);
    }

    fn pink_box(&mut self, x: P2, z: P2, y: P2) {
        let c = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        self.of(HOUSE).upright(&c, y);
        self.of(LIME);
        self.hoops(&c, &[([y[1] - 0.35, y[1] + 0.1], 0.3)]);
        self.of(CONCRETE);
        let grey = self.stone();
        let lid: Vec<P3> = c.iter().map(|q| [q[0], y[1], q[1]]).collect();
        self.lens_lid(&lid, 1.0, grey);
        if !self.near {
            return;
        }
        for k in 0..4 {
            self.balustrade(c[k], c[(k + 1) % 4], y[1] + 0.1);
            if y[1] > ROOF + 11.0 {
                self.obelisk(c[k], y[1] + 0.1, 2.2);
            }
        }
    }

    /// Four square posts and a balcony in front of a house.
    fn roof_porch(&mut self, x: P2, z: f64) {
        if !self.near {
            return;
        }
        let (p, long) = Place::between([x[0], z], [x[1], z]);
        self.of(LIME);
        for k in 0..4 {
            let u = 0.3 + (long - 0.6) * f64::from(k) / 3.0;
            self.block_on(p, [u - 0.2, u + 0.2], [ROOF, ROOF + 3.3], [1.7, 2.1]);
        }
        self.block_on(p, [0.0, long], [ROOF + 3.3, ROOF + 3.65], [0.0, 2.3]);
        let (a, b) = (p.at(0.1, 0.0, 2.1), p.at(long - 0.1, 0.0, 2.1));
        self.balustrade([a[0], a[2]], [b[0], b[2]], ROOF + 3.65);
    }
}
