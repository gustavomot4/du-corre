//! Mercado Municipal de São Paulo, 1933, by the office of Ramos de Azevedo: arches
//! between banded piers all the way round, two pavilions on Rua da Cantareira with a
//! dome of slate and copper behind each, and a small house of offices at each end.
//! Outline and heights of the map; the rest from photographs that were only looked at
//! (docs/mapa.md). Materials in `market_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model, P3};
use crate::buildings::Body;
use crate::dressing::Trim;
use crate::geo::P2;
use crate::market;
use crate::mesh::quad;

const STONE: u8 = 72;
const BANDED: u8 = 73;
const LEADED: u8 = 74;
const SLATE: u8 = 75;
const COPPER: u8 = 76;
const GRANITE: u8 = 66;
const DOORS: u8 = 67;
const SHED: u8 = 50;
const SKYLIGHT: u8 = 51;
const STEEL: u8 = 17;

/// The outline: a rectangle with a yard cut into its back.
const RING: [P2; 8] = [
    [0.0, 0.0],
    [152.3, 0.0],
    [152.3, 101.0],
    [97.3, 101.0],
    [97.3, 81.1],
    [56.4, 81.1],
    [56.4, 101.2],
    [0.0, 101.2],
];
/// The ledge at the foot of the piers, the frieze, the cornice and the parapet.
const PLINTH: f64 = 0.9;
const LEDGE: P2 = [3.0, 3.5];
const FRIEZE: P2 = [12.9, 14.5];
const EAVES: f64 = 15.4;
const PARAPET: f64 = 17.2;
pub(super) const TOP: f64 = 15.5;
/// The pier at each corner, and where the pavilions stand along the front.
const PIER: f64 = 5.5;
const PAVILIONS: [P2; 2] = [[33.9, 50.4], [101.9, 118.4]];
/// How far a pavilion comes out, and how far behind its front its dome stands.
const OUT: f64 = 0.8;
const DOME_AT: f64 = 9.4;

impl Model<'_> {
    pub(super) fn market(&mut self, body: &Body) {
        // The map has a scrap of it beside the true outline.
        if body.rings[0].len() < 10 {
            return;
        }
        self.f = Frame {
            corner: market::CORNER,
            x: market::ALONG,
            z: market::IN,
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.5;
        for k in 0..RING.len() {
            let (p, long) = Place::between(RING[k], RING[(k + 1) % RING.len()]);
            self.mk_mass(p, long, low);
            if k == 0 {
                let [a, b] = PAVILIONS;
                self.mk_bays(p, [PIER, a[0]], 2, low);
                self.mk_bays(p, [a[1], b[0]], 4, low);
                self.mk_bays(p, [b[1], long - PIER], 2, low);
                for u in PAVILIONS {
                    self.mk_pavilion(p, u, low);
                }
            } else {
                let count = ((long - 2.0 * PIER) / 13.0).round().max(1.0) as usize;
                self.mk_bays(p, [PIER, long - PIER], count, low);
            }
            for u in [[0.0, PIER], [long - PIER, long]] {
                self.mk_corner(p, u, low);
            }
        }
        self.of(STONE);
        self.hoops(
            &RING,
            &[
                ([FRIEZE[0], FRIEZE[0] + 0.35], 0.22),
                ([FRIEZE[1], FRIEZE[1] + 0.35], 0.6),
                ([FRIEZE[1] + 0.35, EAVES], 1.25),
            ],
        );
        self.mk_roof();
        for u in PAVILIONS {
            self.mk_dome([f64::midpoint(u[0], u[1]), DOME_AT]);
        }
    }

    /// The top of a wall: frieze, blocks under the cornice, parapet with its posts.
    fn mk_mass(&mut self, p: Place, long: f64, low: f64) {
        self.of(STONE);
        self.sheet(p, [0.0, long], [FRIEZE[0], EAVES], 0.0);
        self.block_on(p, [0.0, long], [EAVES - 0.2, PARAPET], [-0.55, -0.15]);
        self.block_on(p, [0.0, long], [PARAPET, PARAPET + 0.2], [-0.7, 0.0]);
        self.of(GRANITE);
        self.block_on(p, [0.0, long], [low, PLINTH], [0.0, 0.1]);
        if !self.near {
            return;
        }
        self.of(STONE);
        let count = (long / 0.95) as usize;
        for k in 0..count {
            let u = long * (k as f64 + 0.5) / count as f64;
            self.block_on(p, [u - 0.2, u + 0.2], [14.05, 14.5], [0.0, 0.55]);
        }
    }

    /// Arches of large wedges, one a bay, between banded piers.
    fn mk_bays(&mut self, p: Place, u: P2, count: usize, low: f64) {
        let bay = (u[1] - u[0]) / count as f64;
        for k in 0..count {
            let q = p.moved(u[0] + bay * k as f64, 0.0);
            self.mk_arch(q, bay, low);
        }
        for k in 1..count {
            let c = u[0] + bay * k as f64;
            self.mk_pier(p, [c - 1.35, c + 1.35], low, 0.4);
        }
    }

    fn mk_pier(&mut self, p: Place, u: P2, low: f64, out: f64) {
        self.of(BANDED);
        self.block_on(p, u, [low, FRIEZE[0]], [0.0, out]);
        self.sheet(p, u, [low, FRIEZE[0]], out);
        self.of(STONE);
        self.block_on(p, [u[0] - 0.15, u[1] + 0.15], LEDGE, [0.0, out + 0.35]);
        self.block_on(
            p,
            [u[0] + 0.3, u[1] - 0.3],
            [12.1, FRIEZE[1]],
            [0.0, out + 0.12],
        );
        self.block_on(p, u, [EAVES, PARAPET + 0.75], [-0.75, 0.1]);
    }

    /// The corners are double piers, with a block over them.
    fn mk_corner(&mut self, p: Place, u: P2, low: f64) {
        self.of(BANDED).sheet(p, u, [low, FRIEZE[0]], 0.0);
        self.mk_pier(p, u, low, 0.45);
        self.of(BANDED);
        let inner = [u[0] + 1.0, u[1] - 1.0];
        self.block_on(p, inner, [LEDGE[1], FRIEZE[0]], [0.4, 0.85]);
        self.of(STONE);
        self.block_on(p, u, [EAVES, PARAPET + 1.1], [-0.9, 0.2]);
        self.block_on(p, inner, [EAVES, PARAPET + 1.6], [-0.9, 0.5]);
    }

    fn mk_arch(&mut self, p: Place, bay: f64, low: f64) {
        let m = bay / 2.0;
        let w = Window {
            u: m,
            half: 4.35,
            y: [low, 7.5],
            deep: 0.85,
            lace: Lace::Porch,
        };
        self.of(STONE);
        // From afar the hole is only glass over a wall.
        self.mk_hole(p, bay, low, w);
        let q = p.moved(0.0, -w.deep);
        self.of(LEADED);
        let lunette = Window { y: [7.5, 7.5], ..w };
        let steps = self.arc_steps();
        self.slabs(q, &lunette.head(0.0, steps), 0.0);
        self.of(STONE);
        self.sheet(q, [m - w.half, m + w.half], [low, 7.5], 0.0);
        self.of(DOORS);
        self.sheet(q, [m - 1.15, m + 1.15], [low + 0.5, 4.4], 0.05);
        if !self.near {
            return;
        }
        self.of(STONE);
        for d in [-1.45, 1.45] {
            let head = 7.5 + (w.half * w.half - d * d).sqrt();
            self.block_on(q, [m + d - 0.17, m + d + 0.17], [7.5, head], [0.0, 0.25]);
        }
        self.block_on(q, [m - w.half, m + w.half], [7.1, 7.55], [0.0, 0.34]);
        self.block_on(q, [m - w.half, m + w.half], [6.3, 6.5], [0.0, 0.14]);
        for side in [m - 1.55, m + 1.15] {
            self.block_on(q, [side, side + 0.4], [low + 0.5, 4.6], [0.0, 0.2]);
        }
        self.block_on(q, [m - 1.9, m + 1.9], [4.6, 5.0], [0.0, 0.45]);
        self.gable(q, [m - 1.95, m + 1.95], [5.0, 6.05], [0.0, 0.4]);
        for way in [-1.0, 1.0] {
            let band = [
                [m + way * 2.05, 5.0],
                [m + way * 2.05, 5.2],
                [m, 6.3],
                [m, 6.05],
            ];
            self.slabs(q, &band, 0.46);
        }
        // Wedges of stone round the arch, and the console on its key.
        let wedges = 17;
        for k in 0..wedges {
            let at = |t: f64, r: f64| {
                let a = std::f64::consts::PI * t / f64::from(wedges);
                [m - r * a.cos(), 7.5 + r * a.sin()]
            };
            let (a, b) = (f64::from(k) + 0.06, f64::from(k) + 0.94);
            let (r, s) = (w.half + 0.08, w.half + 1.35);
            let part = [at(a, r), at(b, r), at(b, s), at(a, s)];
            self.slabs(p, &part, 0.16);
        }
        for way in [-1.0, 1.0] {
            // Below the spring the wedges go on as courses.
            let side = if way < 0.0 {
                [m - w.half - 1.35, m - w.half - 0.08]
            } else {
                [m + w.half + 0.08, m + w.half + 1.35]
            };
            let mut y = 0.95;
            while y < 7.2 {
                self.block_on(p, side, [y, y + 0.55], [0.0, 0.16]);
                y += 0.64;
            }
            self.mk_scroll(p, [m + way * 4.7, 11.7], 0.62);
        }
        self.block_on(p, [m - 0.42, m + 0.42], [11.6, 12.6], [0.0, 0.62]);
        self.block_on(p, [m - 0.62, m + 0.62], [12.6, FRIEZE[1]], [0.0, 0.8]);
        self.mk_scroll(p.moved(0.0, 0.7), [m, 13.3], 0.75);
        self.block_on(p, [m - 0.8, m + 0.8], [EAVES, PARAPET + 0.6], [-0.75, 0.05]);
    }

    /// A wall with an arched hole down to the ground.
    fn mk_hole(&mut self, p: Place, bay: f64, low: f64, w: Window) {
        let (l, r) = (w.u - w.half, w.u + w.half);
        self.sheet(p, [0.0, l], [low, FRIEZE[0]], 0.0);
        self.sheet(p, [r, bay], [low, FRIEZE[0]], 0.0);
        let steps = self.arc_steps();
        let head = w.head(0.0, steps);
        for e in head.windows(2) {
            self.slabs(
                p,
                &[e[0], e[1], [e[1][0], FRIEZE[0]], [e[0][0], FRIEZE[0]]],
                0.0,
            );
        }
        if !self.near {
            return;
        }
        let stone = self.stone();
        let mut edge = vec![[l, low]];
        edge.extend(head);
        edge.push([r, low]);
        for e in edge.windows(2) {
            let mid = [
                f64::midpoint(e[0][0], e[1][0]),
                f64::midpoint(e[0][1], e[1][1]),
            ];
            let toward = [w.u - mid[0], (w.y[1] - mid[1]).min(0.0)];
            let toward = [p.u[0] * toward[0], toward[1], p.u[1] * toward[0]];
            let side = [
                p.at(e[0][0], e[0][1], 0.0),
                p.at(e[1][0], e[1][1], 0.0),
                p.at(e[1][0], e[1][1], -w.deep),
                p.at(e[0][0], e[0][1], -w.deep),
            ];
            self.face(Surface::Trim, &side, toward, stone);
        }
    }

    /// A round of leaves in relief.
    fn mk_scroll(&mut self, p: Place, [u, y]: P2, r: f64) {
        self.of(STONE);
        self.ring(p, [u, y], [0.62 * r, r], [0.0, 0.12]);
        let stone = self.stone();
        for k in 0..6 {
            let (s, c) = (std::f64::consts::TAU * f64::from(k) / 6.0).sin_cos();
            let at = |t: f64| p.at(u + c * t * r, y + s * t * r, 0.05);
            self.limb(at(0.05), at(0.62), [0.16 * r, 0.08 * r], 4, stone);
        }
    }

    /// A pavilion: a tall window under a cornice that rises in a curve.
    fn mk_pavilion(&mut self, front: Place, u: P2, low: f64) {
        let p = front.moved(u[0], OUT);
        let long = u[1] - u[0];
        let m = long / 2.0;
        const SIDE: f64 = 3.3;
        const RISE: f64 = 3.0;
        self.of(STONE);
        for (side, way) in [(0.0, -1.0), (long, 1.0)] {
            let stone = self.stone();
            let wall = [
                p.at(side, low, -OUT),
                p.at(side, low, 0.0),
                p.at(side, PARAPET, 0.0),
                p.at(side, PARAPET, -OUT),
            ];
            let toward = [p.u[0] * way, 0.0, p.u[1] * way];
            self.face(Surface::Trim, &wall, toward, stone);
        }
        let tall = Window {
            u: m,
            half: 3.5,
            y: [LEDGE[1] + 1.6, 9.4],
            deep: 0.8,
            lace: Lace::Panes,
        };
        self.pierced(p, [0.0, long], [low, FRIEZE[0]], tall);
        let q = p.moved(0.0, -0.74);
        self.of(LEADED);
        let steps = self.arc_steps();
        if self.near {
            let mut glass = vec![[m - tall.half, tall.y[0]]];
            glass.extend(tall.head(0.0, steps));
            glass.push([m + tall.half, tall.y[0]]);
            self.slabs(q, &glass, 0.0);
            self.of(STONE);
            for d in [-1.15, 1.15] {
                let head = 9.4 + (tall.half * tall.half - d * d).sqrt();
                self.block_on(
                    q,
                    [m + d - 0.17, m + d + 0.17],
                    [tall.y[0], head],
                    [0.0, 0.3],
                );
            }
            self.block_on(q, [m - 3.5, m + 3.5], [8.9, 9.3], [0.0, 0.34]);
            self.hood(p, tall, [0.3, 1.2], 0.2);
        }
        self.of(DOORS);
        self.sheet(p, [m - 1.5, m + 1.5], [low + 0.5, 4.3], 0.04);
        self.of(STONE);
        if self.near {
            self.block_on(p, [m - 2.1, m + 2.1], [4.3, 4.75], [0.0, 0.5]);
        }
        for side in [[0.0, SIDE], [long - SIDE, long]] {
            self.mk_pier(p, side, low, 0.45);
            self.of(STONE);
            self.block_on(p, side, [FRIEZE[1], EAVES], [-0.6, 1.5]);
            self.block_on(p, side, [EAVES, 18.3], [-1.6, 0.35]);
            self.block_on(p, [side[0] - 0.2, side[1] + 0.2], [18.3, 18.7], [-1.8, 0.6]);
            let c = p.at(f64::midpoint(side[0], side[1]), 0.0, -0.6);
            let stone = self.stone();
            if self.near {
                let knob = [
                    [0.95, 18.7],
                    [0.95, 19.9],
                    [1.2, 20.0],
                    [1.2, 20.25],
                    [0.5, 20.4],
                    [0.8, 20.75],
                    [0.8, 21.05],
                    [0.4, 21.4],
                    [0.05, 21.5],
                ];
                self.lathe([c[0], c[2]], &knob, 10, stone);
            }
        }
        // The curved cornice and the relief under it.
        let steps = if self.near { 12 } else { 4 };
        let (l, r) = (SIDE - 0.1, long - SIDE + 0.1);
        let arc = |k: usize, up: f64| {
            let t = 2.0 * k as f64 / steps as f64 - 1.0;
            let x = m + (r - l) / 2.0 * t;
            [x, 14.6 + RISE * (1.0 - t * t) + up]
        };
        self.of(STONE);
        let stone = self.stone();
        for k in 0..steps {
            let (a, b) = (arc(k, 0.0), arc(k + 1, 0.0));
            self.slabs(p, &[[a[0], FRIEZE[0]], [b[0], FRIEZE[0]], b, a], 0.0);
            for (up, out) in [([0.0, 0.4], 0.75), ([0.4, 1.0], 1.45)] {
                let (a, b, c, d) = (
                    arc(k, up[0]),
                    arc(k + 1, up[0]),
                    arc(k + 1, up[1]),
                    arc(k, up[1]),
                );
                self.slabs(p, &[a, b, c, d], out);
                for (e, f, way) in [(a, b, -1.0), (d, c, 1.0)] {
                    let lid = [
                        p.at(e[0], e[1], out),
                        p.at(f[0], f[1], out),
                        p.at(f[0], f[1], -1.4),
                        p.at(e[0], e[1], -1.4),
                    ];
                    self.face(Surface::Trim, &lid, [0.0, way, 0.0], stone);
                }
            }
            let (a, b) = (arc(k, 1.0), arc(k + 1, 1.0));
            let back = [[a[0], EAVES], [b[0], EAVES], b, a];
            let v = back.map(|c| p.at(c[0], c[1], -1.4));
            self.face(Surface::Trim, &v, p.out().map(|n| -n), stone);
        }
        if self.near {
            for d in [-2.4, 0.0, 2.4] {
                self.mk_scroll(p, [m + d, if d == 0.0 { 15.6 } else { 14.6 }], 0.8);
            }
            self.block_on(p, [m - 0.7, m + 0.7], [13.0, 14.4], [0.0, 0.4]);
        }
    }

    /// Slate between ribs of green copper, a lantern and a flag.
    fn mk_dome(&mut self, c: P2) {
        const R: f64 = 7.6;
        let sides = if self.near { 24 } else { 8 };
        self.of(STONE);
        let stone = self.stone();
        let drum = [
            [R + 0.2, EAVES],
            [R + 0.2, 18.6],
            [R + 0.75, 18.8],
            [R + 0.75, 19.2],
            [R, 19.3],
        ];
        self.lathe(c, &drum, sides, stone);
        let shape = [
            [R, 19.3],
            [7.35, 20.8],
            [6.6, 22.6],
            [5.3, 24.4],
            [3.7, 25.7],
            [2.3, 26.3],
        ];
        self.of(SLATE);
        let slate = self.stone();
        self.lathe(c, &shape, sides, slate);
        self.of(COPPER);
        let copper = self.stone();
        if self.near {
            for k in 0..8 {
                let (s, co) = (std::f64::consts::TAU * (f64::from(k) + 0.5) / 8.0).sin_cos();
                for w in shape.windows(2) {
                    let at = |q: P2| -> P3 {
                        [c[0] + (q[0] + 0.02) * co, q[1], c[1] + (q[0] + 0.02) * s]
                    };
                    self.limb(at(w[0]), at(w[1]), [0.2, 0.17], 4, copper);
                }
            }
        }
        self.of(STONE);
        let ring = [
            [2.35, 26.2],
            [2.35, 26.7],
            [1.85, 26.8],
            [1.85, 28.0],
            [2.25, 28.1],
            [2.25, 28.4],
        ];
        self.lathe(c, &ring, sides / 2, stone);
        if self.near {
            self.of(LEADED);
            for k in 0..8 {
                let (s, co) = (std::f64::consts::TAU * f64::from(k) / 8.0).sin_cos();
                let mid = [c[0] + 1.88 * co, c[1] + 1.88 * s];
                let (p, _) = Place::between(
                    [mid[0] - s * 0.3, mid[1] + co * 0.3],
                    [mid[0] + s * 0.3, mid[1] - co * 0.3],
                );
                let p = Place { n: [co, s], ..p };
                self.sheet(p, [0.0, 0.6], [27.0, 27.8], 0.0);
            }
        }
        self.of(COPPER);
        let cap = [[2.2, 28.4], [1.8, 29.2], [1.0, 29.8], [0.2, 30.1]];
        self.lathe(c, &cap, sides / 2, copper);
        self.of(STEEL);
        let steel = self.stone();
        self.limb(
            [c[0], 30.0, c[1]],
            [c[0], 35.0, c[1]],
            [0.08, 0.05],
            5,
            steel,
        );
        let flag = self.trim(Trim::Rose, 2);
        for way in [-1.0, 1.0] {
            let corner = |u: f64, v: f64| {
                let p = [c[0] + (u + 1.0) * 1.2, 34.1 + v * 0.8, c[1] + way * 0.02];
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
    }

    /// Long roofs side by side, with a strip of glass on the ridge of each.
    fn mk_roof(&mut self) {
        self.of(SHED);
        let skin = self.stone();
        let (a, b) = (0.6, 151.7);
        for (x, z) in [
            ([a, b], [0.6, 81.0]),
            ([a, 56.0], [81.0, 100.6]),
            ([97.6, b], [81.0, 100.6]),
        ] {
            let lid = [
                [x[0], EAVES, z[0]],
                [x[1], EAVES, z[0]],
                [x[1], EAVES, z[1]],
                [x[0], EAVES, z[1]],
            ];
            self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], skin);
        }
        for k in 0..3 {
            let z = [21.0, 39.0].map(|v| v + 20.0 * f64::from(k));
            let m = f64::midpoint(z[0], z[1]);
            let (l, r) = (6.0, 146.3);
            let y = |v: f64| EAVES + 4.2 * (1.0 - (v - m).abs() / 9.0);
            for (from, way) in [(z[0], -1.0), (z[1], 1.0)] {
                let turn = m + way * 2.6;
                for (finish, p, q) in [(SHED, from, turn), (SKYLIGHT, turn, m)] {
                    self.of(finish);
                    let skin = self.stone();
                    let v = [[l, y(p), p], [r, y(p), p], [r, y(q), q], [l, y(q), q]];
                    self.shell(&v, [0.0, 1.0, way * 0.4], skin);
                }
            }
            self.of(STONE);
            let stone = self.stone();
            for (x, way) in [(l, -1.0), (r, 1.0)] {
                let v = [[x, EAVES, z[0]], [x, EAVES, z[1]], [x, y(m), m]];
                self.face(Surface::Trim, &v, [way, 0.0, 0.0], stone);
            }
        }
    }

    /// One of the two houses beside the market: two floors, arches over grilles.
    pub(super) fn market_office(&mut self, body: &Body) {
        self.f = Frame {
            corner: market::CORNER,
            x: market::ALONG,
            z: market::IN,
            size: [1.0, 1.0],
            y: body.street,
        };
        let low = body.foot - body.street - 0.5;
        const HIGH: f64 = 8.6;
        let ring = self.rim(body);
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            self.of(STONE).sheet(p, [0.0, long], [low, HIGH], 0.0);
            let count = (long / 5.2).round() as usize;
            for j in 0..count {
                let bay = long / count as f64;
                let u = bay * (j as f64 + 0.5);
                let w = Window {
                    u,
                    half: 1.15,
                    y: [5.0, 6.4],
                    deep: 0.0,
                    lace: Lace::Gate,
                };
                self.lace(p, w, 0.04);
                self.of(LEADED);
                self.sheet(p, [u - 1.2, u + 1.2], [1.1, 3.5], 0.04);
                self.of(STONE);
                if self.near {
                    self.hood(p, w, [0.0, 0.3], 0.14);
                    self.block_on(p, [u - 1.5, u + 1.5], [4.7, 5.0], [0.0, 0.25]);
                    self.block_on(p, [u - 1.4, u + 1.4], [3.5, 3.8], [0.0, 0.18]);
                    self.block_on(p, [u - 1.4, u + 1.4], [0.85, 1.1], [0.0, 0.22]);
                    for d in [-0.42, 0.42] {
                        self.block_on(p, [u + d - 0.08, u + d + 0.08], [1.1, 3.5], [0.0, 0.14]);
                    }
                }
                self.of(BANDED);
                let side = bay * j as f64;
                self.block_on(p, [side, side + 0.75], [0.6, 7.6], [0.0, 0.26]);
                self.block_on(p, [side + bay - 0.75, side + bay], [0.6, 7.6], [0.0, 0.26]);
            }
            self.of(STONE);
            self.block_on(p, [0.0, long], [HIGH, 10.2], [-0.5, -0.1]);
        }
        self.of(GRANITE);
        self.hoops(&ring, &[([-0.4, 0.6], 0.12)]);
        self.of(STONE);
        self.hoops(
            &ring,
            &[([7.6, 7.9], 0.3), ([8.1, HIGH], 0.75), ([10.1, 10.3], 0.06)],
        );
        self.of(68);
        let felt = self.stone();
        let lid: Vec<P3> = ring.iter().map(|q| [q[0], HIGH, q[1]]).collect();
        let c = ring.iter().fold([0.0; 2], |c, q| {
            let n = ring.len() as f64;
            [c[0] + q[0] / n, c[1] + q[1] / n]
        });
        for k in 0..lid.len() {
            let v = [[c[0], HIGH, c[1]], lid[k], lid[(k + 1) % lid.len()]];
            self.face(Surface::Trim, &v, [0.0, 1.0, 0.0], felt);
        }
    }
}
