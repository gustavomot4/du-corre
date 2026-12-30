//! Edifício Altino Arantes, 1947: the white tower with setbacks, a lantern and the
//! flag of the state, at the foot of the Avenida São João, and the Banco do Brasil
//! over the way behind its fins. Outlines and most heights of the map; windows,
//! bands and the crown from photographs that were only looked at (docs/mapa.md).
//! Walls in `tower_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::towers::{CREAM, DARK, GLASS};
use super::walls::Place;
use super::{Frame, Model, P3};
use crate::buildings::{Body, Kind};
use crate::dressing::{self, Trim};
use crate::geo::P2;
use crate::mesh::quad;

const DECO_BAYS: u8 = 36;
const DECO: u8 = 37;
const SAND_BAYS: u8 = 41;
const BRONZE: u8 = 7;
const TRAVERTINE: u8 = 18;
const STEEL: u8 = 17;

/// The left end of the front, for who comes up the avenue; along it and into it.
const CORNER: P2 = [2233.2, -1749.4];
const ALONG: P2 = [-0.6797, 0.7335];
const INTO: P2 = [0.7335, 0.6797];

/// One window, and the nine of the middle.
const BAY: f64 = 2.35;
const MIDDLE: P2 = [9.4, 30.55];
/// Tops of the wing by the square, of the lower shoulders, of the gallery with its
/// columns, of the upper shoulders, of the crown and of the box over it.
const WING: f64 = 47.5;
const SHOULDER: f64 = 59.5;
const GALLERY: P2 = [86.4, 98.7];
const UPPER: f64 = 107.2;
const CROWN: f64 = 123.0;
pub(super) const TOP: f64 = 130.4;
const BASE: f64 = 12.6;

const LOWER: [P2; 6] = [
    [0.0, 0.0],
    [40.4, 0.0],
    [40.4, 6.0],
    [39.2, 10.3],
    [33.9, 15.2],
    [5.6, 16.4],
];
const BODY: [P2; 8] = [
    [5.5, 0.0],
    [34.5, 0.0],
    [36.4, 2.0],
    [36.4, 12.4],
    [34.0, 15.0],
    [7.5, 15.0],
    [4.0, 12.0],
    [4.0, 1.5],
];
const SHOULDERS: [[P2; 6]; 2] = [
    [
        [5.5, 0.0],
        [9.4, 0.0],
        [9.4, 15.0],
        [7.5, 15.0],
        [4.0, 12.0],
        [4.0, 1.5],
    ],
    [
        [30.55, 0.0],
        [34.5, 0.0],
        [36.4, 2.0],
        [36.4, 12.4],
        [34.0, 15.0],
        [30.55, 15.0],
    ],
];
const OCTAGON: [P2; 8] = [
    [12.8, 3.4],
    [30.6, 3.4],
    [32.4, 5.4],
    [32.4, 11.5],
    [30.2, 13.6],
    [12.7, 13.6],
    [10.6, 11.1],
    [10.8, 5.5],
];
const BOX: [P2; 8] = [
    [14.4, 4.4],
    [29.0, 4.4],
    [30.6, 5.9],
    [30.6, 11.0],
    [28.9, 12.6],
    [14.3, 12.6],
    [12.4, 10.6],
    [12.5, 6.0],
];
const SHAFT: [P2; 4] = [[3.7, 6.0], [6.5, 6.1], [6.5, 10.2], [3.8, 10.1]];
const LANTERN: P2 = [21.5, 8.5];

impl Model<'_> {
    pub(super) fn altino(&mut self, body: &Body) {
        self.f = Frame {
            corner: CORNER,
            x: ALONG,
            z: INTO,
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        self.of(TRAVERTINE);
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            self.sheet(p, [0.0, long], [low, BASE], 0.0);
        }
        self.windowed(&ring, [BASE, WING]);
        self.cap(&ring, WING);
        self.windowed(&LOWER, [WING, SHOULDER]);
        self.cap(&LOWER, SHOULDER);
        self.windowed(&BODY, [SHOULDER, GALLERY[1]]);
        self.cap(&BODY, GALLERY[1]);
        for side in SHOULDERS {
            self.windowed(&side, [GALLERY[1], UPPER]);
            self.cap(&side, UPPER);
        }
        self.windowed(&OCTAGON, [GALLERY[1], CROWN]);
        self.cap(&OCTAGON, CROWN);
        self.of(DECO).upright(&BOX, [CROWN, TOP]);
        self.cap(&BOX, TOP);
        self.of(DECO).upright(&SHAFT, [UPPER - 6.0, UPPER + 4.2]);
        self.cap(&SHAFT, UPPER + 4.2);
        self.street_doors();
        self.white_piers();
        self.round_lantern();
    }

    /// Walls with a window every bay, counted from the left end of each.
    fn windowed(&mut self, ring: &[P2], y: P2) {
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            // The front keeps one count from the street to the crown.
            let front = a[1].abs() < 3.6 && b[1].abs() < 3.6 && long > 3.0;
            if front {
                let from = 40.0 * BAY + a[0] - MIDDLE[0];
                self.of(DECO_BAYS);
                self.storeys(p, [0.0, long], y, from);
                continue;
            }
            let count = (long / BAY).floor();
            if count < 1.0 {
                self.of(DECO).sheet(p, [0.0, long], y, 0.0);
                continue;
            }
            let from = 40.0 * BAY - (long - count * BAY) / 2.0;
            self.of(DECO_BAYS);
            self.storeys(p, [0.0, long], y, from);
        }
    }

    /// `glazed`, whose storeys are counted from the base whatever the foot of it.
    fn storeys(&mut self, p: Place, u: P2, y: P2, from: f64) {
        let color = self.stone();
        let v = [(u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1])].map(|(a, h)| {
            let uv = [from + a - u[0], h - BASE];
            self.vertex(p.at(a, h, 0.0), p.out(), uv, color)
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }

    /// A low wall round a setback, and its floor.
    fn cap(&mut self, ring: &[P2], y: f64) {
        self.of(DECO);
        let color = self.stone();
        self.hoops(ring, &[([y - 0.5, y + 0.9], 0.12)]);
        let lid: Vec<P3> = ring.iter().map(|q| [q[0], y, q[1]]).collect();
        self.lens_lid(&lid, 1.0, color);
    }

    /// Pale stone at the street: tall doors between piers and a ledge over them.
    fn street_doors(&mut self) {
        let (p, long) = Place::between([0.0, 0.0], [42.8, 0.0]);
        self.of(TRAVERTINE);
        self.block_on(p, [-0.2, long], [BASE - 0.5, BASE + 0.35], [-0.2, 0.55]);
        self.block_on(p, [-0.1, long], [9.1, 9.35], [-0.2, 0.18]);
        for k in 0..5 {
            let u = 4.6 + 7.4 * f64::from(k);
            let hole = [u, u + 4.8];
            self.of(GLASS).glazed(p, hole, [0.05, 8.5], 0.03, 0.0);
            self.of(TRAVERTINE);
            for jamb in [[hole[0] - 0.5, hole[0]], [hole[1], hole[1] + 0.5]] {
                self.block_on(p, jamb, [0.0, 8.9], [-0.1, 0.45]);
            }
            self.block_on(p, [hole[0] - 0.5, hole[1] + 0.5], [8.5, 9.1], [-0.1, 0.45]);
            if self.near {
                // Bronze doors with a grille over them.
                self.of(BRONZE);
                self.block_on(p, hole, [3.6, 4.0], [0.0, 0.2]);
                for i in 1..4 {
                    let at = hole[0] + 1.2 * f64::from(i);
                    self.block_on(p, [at - 0.05, at + 0.05], [0.0, 8.5], [0.0, 0.14]);
                }
            }
        }
        // The bevelled corner by the square, with fins between its windows.
        let (q, wide) = Place::between([42.8, 0.0], [46.6, 4.1]);
        self.of(TRAVERTINE);
        self.block_on(q, [0.0, wide], [BASE - 0.5, BASE + 0.35], [-0.2, 0.4]);
        self.of(GLASS)
            .glazed(q, [0.9, wide - 0.9], [0.05, 3.6], 0.03, 0.0);
        for u in [1.0, wide / 2.0, wide - 1.0] {
            self.of(DECO);
            self.block_on(q, [u - 0.16, u + 0.16], [BASE, WING], [0.0, 0.34]);
        }
    }

    /// The upright lines between the windows of the front, and the gallery on them.
    fn white_piers(&mut self) {
        let (p, _) = Place::between([0.0, 0.0], [42.8, 0.0]);
        self.of(DECO);
        if self.near {
            for k in 0..=9 {
                let u = MIDDLE[0] + BAY * f64::from(k);
                let wide = if k % 3 == 0 { 0.42 } else { 0.2 };
                self.block_on(p, [u - wide, u + wide], [BASE, GALLERY[0]], [0.0, 0.26]);
                self.block_on(
                    p,
                    [u - 0.34, u + 0.34],
                    [GALLERY[0] + 0.6, GALLERY[1] - 1.6],
                    [0.0, 0.75],
                );
            }
            for k in 0..=18 {
                let u = MIDDLE[0] + BAY * f64::from(k) / 2.0;
                let y = [GALLERY[0] - 0.7, GALLERY[0] - 0.1];
                self.block_on(p, [u - 0.18, u + 0.18], y, [0.0, 0.7]);
            }
            // Slits all round the box, and the points under them.
            for k in 0..BOX.len() {
                let (q, long) = Place::between(BOX[k], BOX[(k + 1) % BOX.len()]);
                let slits = (long / 1.0).floor() as usize;
                for i in 0..slits {
                    let u = long * (i as f64 + 0.5) / slits as f64;
                    self.of(DARK);
                    self.sheet(q, [u - 0.17, u + 0.17], [CROWN + 1.2, TOP - 2.4], 0.02);
                    self.of(DECO);
                    let rib = [u + 0.3, u + 0.55];
                    self.block_on(q, rib, [CROWN + 0.6, TOP - 1.9], [0.0, 0.2]);
                }
            }
        }
        let ends = [MIDDLE[0] - 1.1, MIDDLE[1] + 1.1];
        self.block_on(p, ends, [GALLERY[0] - 0.1, GALLERY[0] + 0.7], [-0.2, 0.9]);
        self.block_on(p, ends, [GALLERY[1] - 1.6, GALLERY[1] - 0.6], [-0.2, 0.95]);
        self.block_on(p, ends, [GALLERY[1] - 0.6, GALLERY[1] + 0.4], [-0.2, 1.35]);
    }

    /// Three rings of windows under a small dome, and the flag over everything.
    fn round_lantern(&mut self) {
        let sides = if self.near { 16 } else { 6 };
        self.of(GLASS);
        let glass = self.stone();
        self.lathe(LANTERN, &[[2.3, TOP], [2.3, TOP + 11.0]], sides, glass);
        self.of(DECO);
        let white = self.stone();
        for k in 0..4 {
            let y = TOP + 3.5 * f64::from(k);
            let ring = [[2.3, y], [2.9, y + 0.1], [2.9, y + 0.75], [2.3, y + 0.85]];
            self.lathe(LANTERN, &ring, sides, white);
        }
        let dome = [
            [2.7, TOP + 11.3],
            [2.3, TOP + 12.4],
            [1.3, TOP + 13.4],
            [0.3, TOP + 13.9],
        ];
        self.lathe(LANTERN, &dome, sides, white);
        if self.near {
            for k in 0..8 {
                let (s, c) = (std::f64::consts::TAU * f64::from(k) / 8.0).sin_cos();
                let at = |y: f64| [LANTERN[0] + 2.55 * c, y, LANTERN[1] + 2.55 * s];
                self.limb(at(TOP), at(TOP + 11.2), [0.2, 0.2], 5, white);
            }
        }
        self.of(STEEL);
        let steel = self.stone();
        let mast = |y: f64| [LANTERN[0], y, LANTERN[1]];
        self.limb(mast(TOP + 13.6), mast(161.0), [0.22, 0.1], 6, steel);
        let flag = self.trim(Trim::Rose, 2);
        for way in [-1.0, 1.0] {
            let corner = |u: f64, v: f64| {
                let p = [
                    LANTERN[0] + (u + 1.0) * 4.5,
                    156.4 + v * 3.0,
                    LANTERN[1] + way * 0.03,
                ];
                self.vertex(p, [0.0, 0.0, way], [u, v], flag)
            };
            let v = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        let lamp = dressing::paint(
            self.landmark as u8,
            Trim::Lamp,
            super::RED_LAMP,
            Kind::Landmark,
        );
        let [x, z] = LANTERN;
        self.cuboid([x - 0.3, x + 0.3], [161.0, 161.6], [z - 0.3, z + 0.3], lamp);
    }

    /// Fins the colour of sand from the pavement to the roof, windows between them.
    pub(super) fn sand_fins(&mut self, body: &Body) {
        const STEP: f64 = 1.75;
        let top = self.over_the_roof(body, body.rings[0][0]);
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            self.of(SAND_BAYS);
            self.glazed(p, [0.0, long], [low, top], 0.0, from);
            self.of(CREAM);
            self.sheet(p, [0.0, long], [top - 0.4, top + 1.0], 0.5);
            if self.near && long > 3.0 {
                let count = (long / STEP).round().max(1.0);
                for i in 0..=count as usize {
                    let u = long * i as f64 / count;
                    self.block_on(p, [u - 0.24, u + 0.24], [low, top], [0.0, 0.5]);
                }
            }
            from += (long / STEP).ceil() * STEP;
        }
    }
}
