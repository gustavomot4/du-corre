//! Basílica de Nossa Senhora da Assunção, the church of the Mosteiro de São Bento: two
//! towers of granite under pyramids of stone, the great window with the clock over it
//! and Saint Benedict between the two doors. Outline of the map; the rest from
//! photographs that were only looked at (docs/mapa.md). Materials in
//! `bento_looks.gdshaderinc`.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::bento::{CLAY, GOLD, GRANITE, LEADED, Pane, SLABS, STONE};
use super::figures::{Man, Statue, Wear};
use super::walls::{Lace, Place, Window};
use super::{Model, P3};
use crate::buildings::Body;
use crate::geo::P2;
use crate::terrain::Terrain;

/// Old bronze, of `theatre_looks`, and slate, of `market_looks`.
const BRONZE: u8 = 7;
const SLATE: u8 = 75;

/// The towers: their middles, and half of a side.
const TOWERS: [P2; 2] = [[54.2, 3.55], [70.35, 3.3]];
const HALF: f64 = 4.05;
/// Their parts: over the doors, under the belfry, its cornice, the wall over it.
const FIRST: f64 = 6.2;
const SHAFT: f64 = 26.4;
const BELFRY: f64 = 34.2;
const CROWN: f64 = 35.5;
const TIP: f64 = 42.2;
/// The wall between them stands back, and what is on it.
const MIDDLE: f64 = 62.2;
const BACK: f64 = 1.3;
const CORNICE: f64 = 25.4;
const PARAPET: f64 = 26.8;
const CLOCK: P2 = [MIDDLE, 22.2];
/// The nave behind.
const NAVE: f64 = 19.0;
pub(super) const TOP: f64 = 19.0;

fn slit(u: f64, half: f64, y: P2) -> Window {
    Window {
        u,
        half,
        y,
        deep: 0.4,
        lace: Lace::Panes,
    }
}

fn straight(u: f64, half: f64, y: P2) -> Window {
    Window {
        lace: Lace::Sash,
        ..slit(u, half, y)
    }
}

impl Model<'_> {
    pub(super) fn abbey(&mut self, body: &Body, terrain: &Terrain) {
        let low = self.stand_on_largo(body, terrain);
        for (k, c) in TOWERS.into_iter().enumerate() {
            self.abbey_tower(c, low, k == 1);
        }
        self.great_window(low);
        self.two_doors(low);
        self.abbey_nave(body, low);
    }

    fn abbey_tower(&mut self, c: P2, low: f64, eastern: bool) {
        let ring = |h: f64| {
            [
                [c[0] - h, c[1] - h],
                [c[0] + h, c[1] - h],
                [c[0] + h, c[1] + h],
                [c[0] - h, c[1] + h],
            ]
        };
        let shaft = ring(HALF);
        for k in 0..4 {
            let (p, long) = Place::between(shaft[k], shaft[(k + 1) % 4]);
            let m = long / 2.0;
            let all = [0.0, long];
            // The front, and the side by the street, go down to the ground.
            let street = k == 0 || eastern && k == 1;
            self.of(GRANITE);
            if street {
                let small = [-0.95, 0.0, 0.95].map(|d| straight(m + d, 0.27, [2.3, 3.9]));
                self.holed(p, all, [low, FIRST], &small, Pane::Of(LEADED));
                let one = [straight(m, 0.24, [9.4, 10.8])];
                self.holed(p, all, [FIRST, 13.0], &one, Pane::Of(LEADED));
                let two = [straight(m, 0.24, [15.4, 16.9])];
                self.holed(p, all, [13.0, 19.0], &two, Pane::Of(LEADED));
            } else {
                self.sheet(p, all, [low, 19.0], 0.0);
            }
            let pair = [-0.95, 0.95].map(|d| slit(m + d, 0.58, [20.1, 24.3]));
            self.holed(p, all, [19.0, SHAFT], &pair, Pane::Of(LEADED));
            if self.near {
                // Flat strips on the corners, and the frame of the two lancets.
                self.of(STONE);
                for d in [-0.95, 0.95] {
                    self.block_on(p, [m + d - 0.05, m + d + 0.05], [20.1, 24.7], [-0.4, -0.12]);
                    self.block_on(p, [m + d - 0.58, m + d + 0.58], [22.1, 22.3], [-0.4, -0.12]);
                    self.hood(p, slit(m + d, 0.58, [20.1, 24.3]), [0.06, 0.26], 0.1);
                }
                self.block_on(p, [m - 1.8, m + 1.8], [19.7, 20.0], [0.0, 0.2]);
                self.of(GRANITE);
                for side in [[0.0, 1.15], [long - 1.15, long]] {
                    self.block_on(p, side, [FIRST, SHAFT - 0.6], [0.0, 0.16]);
                }
            }
        }
        self.of(STONE);
        self.hoops(
            &shaft,
            &[
                ([low, 0.9], 0.42),
                ([0.9, 1.25], 0.26),
                ([FIRST - 0.3, FIRST], 0.24),
                ([SHAFT - 0.6, SHAFT - 0.2], 0.24),
                ([SHAFT - 0.2, SHAFT + 0.15], 0.5),
            ],
        );
        self.abbey_belfry(c, ring(HALF - 0.28));
        // On the street corner, a coat of arms carved on a console.
        if eastern && self.near {
            let (p, long) = Place::between(shaft[0], shaft[1]);
            let u = long - 0.75;
            for (k, y) in [4.2, 4.6, 5.0].into_iter().enumerate() {
                let half = 0.3 + 0.18 * k as f64;
                self.block_on(
                    p,
                    [u - half, u + half + 0.2],
                    [y, y + 0.4],
                    [-0.5, 0.2 + 0.2 * k as f64],
                );
            }
            self.block_on(p, [u - 0.72, u + 0.98], [5.4, 7.3], [-1.5, 0.45]);
            self.block_on(p, [u - 0.9, u + 1.15], [7.3, 7.6], [-1.7, 0.7]);
            let q = p.moved(0.0, 0.45);
            self.ring(q, [u + 0.1, 6.35], [0.42, 0.62], [0.0, 0.16]);
            self.ring(q, [u + 0.1, 6.35], [0.02, 0.24], [0.0, 0.2]);
        }
    }

    /// Three arches on each side, a wall with teeth, saints on the corners and a
    /// pyramid of stone slabs under a cross.
    fn abbey_belfry(&mut self, c: P2, ring: [P2; 4]) {
        for k in 0..4 {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % 4]);
            let m = long / 2.0;
            self.of(GRANITE);
            let three = [-1.28, 0.0, 1.28].map(|d| slit(m + d, 0.5, [28.4, 31.6]));
            self.holed(p, [0.0, long], [SHAFT, BELFRY], &three, Pane::Of(LEADED));
            if !self.near {
                continue;
            }
            self.of(STONE);
            for d in [-1.28, 0.0, 1.28] {
                self.hood(p, slit(m + d, 0.5, [28.4, 31.6]), [0.05, 0.22], 0.1);
                self.block_on(p, [m + d - 0.05, m + d + 0.05], [28.4, 32.0], [-0.4, -0.15]);
                self.block_on(p, [m + d - 0.5, m + d + 0.5], [30.0, 30.2], [-0.4, -0.15]);
            }
            self.block_on(p, [m - 2.0, m + 2.0], [28.0, 28.3], [0.0, 0.2]);
            for j in 0..11 {
                let u = long * (f64::from(j) + 0.5) / 11.0;
                self.block_on(p, [u - 0.13, u + 0.13], [33.1, 33.6], [0.0, 0.24]);
            }
            // Teeth over the cornice.
            for j in 0..5 {
                let u = 1.3 + (long - 2.6) * f64::from(j) / 4.0;
                self.block_on(p, [u - 0.42, u + 0.42], [CROWN - 0.55, CROWN], [-0.4, 0.05]);
            }
        }
        self.of(STONE);
        self.hoops(
            &ring,
            &[
                ([33.6, 33.9], 0.3),
                ([33.9, BELFRY], 0.6),
                ([BELFRY, CROWN - 0.5], 0.05),
            ],
        );
        self.of(SLABS);
        let slabs = self.stone();
        let half = HALF - 0.75;
        let roof = [
            [half + 0.25, CROWN - 0.7],
            [half - 0.35, CROWN + 0.75],
            [1.55, CROWN + 3.75],
            [0.28, TIP - 0.4],
        ];
        self.spire(c, &roof, 4, slabs);
        self.of(STONE);
        let stone = self.stone();
        let ball = [
            [0.4, TIP - 0.5],
            [0.45, TIP - 0.2],
            [0.16, TIP],
            [0.27, TIP + 0.25],
            [0.03, TIP + 0.5],
        ];
        self.lathe(c, &ball, 8, stone);
        self.cross_on([c[0], TIP + 0.4, c[1]], 1.7);
        for q in ring {
            let way = [(q[0] - c[0]).signum(), (q[1] - c[1]).signum()];
            let at = [q[0] - 0.35 * way[0], q[1] - 0.35 * way[1]];
            let n = way.map(|v| v / std::f64::consts::SQRT_2);
            self.of(STONE);
            self.spire(
                at,
                &[[0.5, BELFRY], [0.5, CROWN + 0.15], [0.42, CROWN + 0.2]],
                4,
                stone,
            );
            if self.near {
                self.figure(at, CROWN + 0.1, 2.0, n);
            }
        }
    }

    /// An iron cross that faces the square.
    fn cross_on(&mut self, foot: P3, tall: f64) {
        if !self.near {
            return;
        }
        self.of(17);
        let iron = self.stone();
        let [x, y, z] = foot;
        self.limb(foot, [x, y + tall, z], [0.06, 0.05], 5, iron);
        let arm = y + 0.68 * tall;
        let half = 0.3 * tall;
        self.limb(
            [x - half, arm, z],
            [x + half, arm, z],
            [0.05, 0.05],
            5,
            iron,
        );
    }

    /// The wall between the towers: the window as tall as the nave, the clock of gold,
    /// and a shrine over the cornice.
    fn great_window(&mut self, low: f64) {
        let (p, _) = Place::between([0.0, BACK], [10.0, BACK]);
        let u = [TOWERS[0][0] + HALF, TOWERS[1][0] - HALF];
        let glass = Window {
            deep: 0.75,
            ..slit(MIDDLE, 2.75, [7.4, 15.9])
        };
        self.of(GRANITE);
        self.holed(p, u, [low, 20.4], &[glass], Pane::Of(LEADED));
        let slits = [-2.75, 2.75].map(|d| straight(MIDDLE + d, 0.24, [21.6, 23.0]));
        self.holed(p, u, [20.4, CORNICE], &slits, Pane::Of(LEADED));
        self.of(STONE);
        self.block_on(p, u, [CORNICE - 0.9, CORNICE - 0.5], [0.0, 0.25]);
        self.block_on(p, u, [CORNICE - 0.5, CORNICE], [-0.6, 0.55]);
        self.of(GRANITE);
        self.block_on(p, u, [CORNICE, PARAPET], [-0.6, 0.1]);
        self.of(STONE);
        self.block_on(p, u, [PARAPET, PARAPET + 0.25], [-0.75, 0.25]);
        self.abbey_clock(p);
        self.shrine_on_top(p);
        if !self.near {
            return;
        }
        // Rolls of stone round the arch, one inside the other, down to the balcony.
        self.of(STONE);
        for (off, out) in [([0.02, 0.3], 0.14), ([0.42, 0.75], 0.28)] {
            self.hood(p, glass, off, out);
            for way in [-1.0, 1.0] {
                let (a, b) = (2.75 + off[0], 2.75 + off[1]);
                let side = if way < 0.0 {
                    [MIDDLE - b, MIDDLE - a]
                } else {
                    [MIDDLE + a, MIDDLE + b]
                };
                self.block_on(p, side, [6.0, 15.9], [0.0, out]);
            }
        }
        // Mullions, and lace of stone in the head.
        for d in [-1.65, -0.82, 0.0, 0.82, 1.65_f64] {
            let head = 15.9 + (2.75_f64 * 2.75 - d * d).sqrt();
            let from = if d == 0.0 { 10.6 } else { 7.4 };
            let half = if d == 0.0 { 0.07 } else { 0.1 };
            self.block_on(
                p,
                [MIDDLE + d - half, MIDDLE + d + half],
                [from, head],
                [-0.75, -0.35],
            );
        }
        self.block_on(
            p,
            [MIDDLE - 2.75, MIDDLE + 2.75],
            [15.0, 15.2],
            [-0.75, -0.4],
        );
        let q = p.moved(0.0, -0.72);
        for d in [-1.235, -0.41, 0.41, 1.235] {
            self.hood(q, slit(MIDDLE + d, 0.33, [14.2, 14.6]), [0.0, 0.12], 0.3);
            self.ring(q, [MIDDLE + d, 15.65], [0.22, 0.34], [0.0, 0.3]);
        }
        for d in [-0.82, 0.0, 0.82] {
            self.ring(q, [MIDDLE + d, 16.55], [0.28, 0.4], [0.0, 0.3]);
        }
        for d in [-0.41, 0.41] {
            self.ring(q, [MIDDLE + d, 17.45], [0.26, 0.38], [0.0, 0.3]);
        }
        // The small door to the balcony.
        self.of(CLAY);
        self.block_on(p, [MIDDLE - 0.6, MIDDLE + 0.6], [7.4, 10.0], [-0.75, -0.6]);
        self.of(STONE);
        self.block_on(p, [MIDDLE - 0.82, MIDDLE - 0.6], [7.4, 10.3], [-0.75, -0.3]);
        self.block_on(p, [MIDDLE + 0.6, MIDDLE + 0.82], [7.4, 10.3], [-0.75, -0.3]);
        self.block_on(
            p,
            [MIDDLE - 0.9, MIDDLE + 0.9],
            [10.0, 10.6],
            [-0.75, -0.25],
        );
        // The console under the clock, on the key of the arch.
        self.block_on(p, [MIDDLE - 0.42, MIDDLE + 0.42], [18.6, 20.2], [0.0, 0.5]);
        self.block_on(
            p,
            [MIDDLE - 0.65, MIDDLE + 0.65],
            [20.0, 20.35],
            [0.0, 0.62],
        );
    }

    /// Two rings, twelve plates with a stroke each, a sun and two hands, all gilded.
    fn abbey_clock(&mut self, p: Place) {
        let c = CLOCK;
        self.of(GOLD);
        if !self.near {
            self.sheet(p, [c[0] - 1.3, c[0] + 1.3], [c[1] - 1.3, c[1] + 1.3], 0.1);
            return;
        }
        self.ring(p, c, [1.58, 1.72], [0.0, 0.16]);
        self.ring(p, c, [1.05, 1.13], [0.0, 0.14]);
        let gold = self.stone();
        for k in 0..12 {
            let (s, co) = (TAU * f64::from(k) / 12.0).sin_cos();
            let at = |r: f64, out: f64| p.at(c[0] + r * s, c[1] + r * co, out);
            self.limb(at(1.12, 0.06), at(1.6, 0.06), [0.17, 0.22], 4, gold);
            self.limb(at(0.3, 0.04), at(1.0, 0.04), [0.07, 0.02], 4, gold);
        }
        self.ring(p, c, [0.1, 0.34], [0.0, 0.18]);
        // Ten past ten, as on the pictures of every clock.
        for (turn, long) in [(PI * 10.17 / 6.0, 0.9), (PI / 3.0, 1.4)] {
            let (s, co) = turn.sin_cos();
            let end = p.at(c[0] + long * s, c[1] + long * co, 0.22);
            self.limb(p.at(c[0], c[1], 0.22), end, [0.08, 0.03], 4, gold);
        }
    }

    /// Our Lady between two angels, under a small canopy of stone.
    fn shrine_on_top(&mut self, p: Place) {
        let y = PARAPET + 0.25;
        self.of(STONE);
        self.block_on(p, [MIDDLE - 1.2, MIDDLE + 1.2], [y, y + 0.6], [-0.7, 0.45]);
        let c = p.at(MIDDLE, 0.0, -0.15);
        let c = [c[0], c[2]];
        if !self.near {
            let stone = self.stone();
            self.spire(c, &[[0.7, y], [0.5, y + 3.2], [0.05, y + 5.2]], 4, stone);
            return;
        }
        let stone = self.stone();
        for d in [-0.62, 0.62] {
            for o in [-0.6, 0.3] {
                let q = p.at(MIDDLE + d, 0.0, o);
                let post = [
                    [0.09, y + 0.6],
                    [0.09, y + 3.1],
                    [0.16, y + 3.2],
                    [0.02, y + 4.0],
                ];
                self.lathe([q[0], q[2]], &post, 6, stone);
            }
        }
        let hat = [
            [0.85, y + 3.0],
            [0.85, y + 3.3],
            [0.6, y + 3.4],
            [0.42, y + 4.2],
            [0.1, y + 5.0],
            [0.17, y + 5.1],
            [0.02, y + 5.4],
        ];
        self.spire(c, &hat, 8, stone);
        self.of(BRONZE);
        self.figure(c, y + 0.6, 2.3, p.n);
        for d in [-1.15, 1.15] {
            let q = p.at(MIDDLE + d, 0.0, 0.1);
            self.figure([q[0], q[2]], y + 0.25, 1.9, p.n);
        }
    }

    /// The porch: two arches with a pier between them, the saint of bronze on it, and
    /// a carved balcony that comes forward in a curve.
    fn two_doors(&mut self, low: f64) {
        const OUT: f64 = 2.4;
        const DECK: f64 = 6.0;
        let (p, _) = Place::between([0.0, BACK], [10.0, BACK]);
        let u = [TOWERS[0][0] + HALF, TOWERS[1][0] - HALF];
        let q = p.moved(0.0, OUT);
        let doors = [-1.98, 1.98].map(|d| Window {
            deep: OUT - 0.15,
            ..slit(MIDDLE + d, 1.36, [0.05, 2.9])
        });
        self.of(GRANITE);
        self.holed(q, u, [low, DECK - 0.35], &doors, Pane::Laced);
        self.firm_box(p, u, [low, 4.5], OUT);
        self.of(STONE);
        self.block_on(p, u, [DECK - 0.35, DECK], [0.0, OUT + 0.35]);
        if self.near {
            for d in doors {
                let leaf = Window {
                    lace: Lace::Panels,
                    y: [0.05, 2.9],
                    ..d
                };
                self.lace(q, leaf, 0.08 - d.deep);
                self.hood(q, d, [0.03, 0.42], 0.14);
            }
        }
        // The balcony, in five flat pieces.
        let steps = if self.near { 7 } else { 2 };
        let bow = |k: usize| {
            let t = 2.0 * k as f64 / steps as f64 - 1.0;
            let x = MIDDLE + (u[1] - u[0]) / 2.0 * t;
            let q = p.at(x, 0.0, OUT + 0.1 + 0.75 * (1.0 - t * t));
            [q[0], q[2]]
        };
        for k in 0..steps {
            let (r, long) = Place::between(bow(k), bow(k + 1));
            self.of(STONE);
            self.sheet(r, [0.0, long], [DECK - 0.35, DECK + 1.3], 0.0);
            self.sheet(
                Place {
                    n: r.n.map(|v| -v),
                    ..r
                },
                [0.0, long],
                [DECK, DECK + 1.3],
                0.25,
            );
            self.block_on(r, [0.0, long], [DECK + 1.3, DECK + 1.5], [-0.35, 0.12]);
            self.block_on(r, [0.0, long], [DECK - 0.35, DECK - 0.1], [-1.2, 0.14]);
            let stone = self.stone();
            let deck = [
                r.at(0.0, DECK, 0.0),
                r.at(long, DECK, 0.0),
                r.at(long, DECK, -1.6),
                r.at(0.0, DECK, -1.6),
            ];
            self.face(Surface::Trim, &deck, [0.0, 1.0, 0.0], stone);
            if self.near {
                self.block_on(
                    r,
                    [0.12, long - 0.12],
                    [DECK + 0.15, DECK + 1.1],
                    [0.0, 0.07],
                );
                self.ring(r, [long / 2.0, DECK + 0.62], [0.2, 0.34], [0.07, 0.15]);
            }
        }
        if !self.near {
            return;
        }
        // The pier comes forward under the saint.
        const STAND: f64 = 1.35;
        self.of(GRANITE);
        let pier = [MIDDLE - 0.52, MIDDLE + 0.52];
        self.block_on(q, pier, [low, 2.7], [0.0, STAND + 0.35]);
        self.firm_box(q, pier, [low, 2.7], STAND + 0.35);
        self.of(STONE);
        for (y, by) in [([low, 0.7], 0.12), ([2.45, 2.7], 0.08), ([2.7, 3.0], 0.2)] {
            let wide = [pier[0] - by, pier[1] + by];
            self.block_on(q, wide, y, [0.0, STAND + 0.35 + by]);
        }
        self.of(BRONZE);
        let spot = q.moved(MIDDLE, STAND - 0.25);
        self.saint_benedict(spot, 3.0);
    }

    /// Cast in bronze: a long beard and a cowl with wide sleeves, one hand up to
    /// bless and the other on the staff.
    fn saint_benedict(&mut self, p: Place, y: f64) {
        const TALL: f64 = 2.75;
        let mut man = Man::standing(0.0, 0.0, 90.0);
        man.tall = TALL;
        man.beard = true;
        man.wears = Wear::Cloak;
        man.turns = [0.0, 0.0, -6.0];
        man.feet = [[0.02, 0.0, 0.03], [0.0, 0.0, 0.03]];
        man.hands = [[0.17, -0.10, 0.10], [0.21, -0.02, 0.05]];
        let mut statue = Statue::default();
        man.model(&mut statue);
        let k = TALL;
        let part = |v: P3| v.map(|v| v * k);
        if let Some(cloth) = statue.bodies.first_mut() {
            cloth.melt(0.05);
            // The cowl to the ground, its folds, and the hood on the shoulders.
            cloth.limb(
                part([0.0, 0.70, 0.0]),
                part([0.0, 0.36, 0.0]),
                0.105 * k,
                0.125 * k,
            );
            cloth.limb(
                part([0.0, 0.36, 0.0]),
                part([0.0, 0.05, 0.0]),
                0.125 * k,
                0.15 * k,
            );
            cloth.melt(0.02);
            for x in [-0.09, -0.045, 0.0, 0.05, 0.095] {
                let out = 0.10 - 3.0 * x * x;
                cloth.limb(
                    part([x * 0.8, 0.60, out]),
                    part([x * 1.25, 0.03, out + 0.035]),
                    0.016 * k,
                    0.028 * k,
                );
            }
            cloth.limb(
                part([-0.08, 0.80, -0.03]),
                part([0.08, 0.80, -0.03]),
                0.05 * k,
                0.05 * k,
            );
            // His left is on our right.
            for (side, hand) in [(1.0, man.hands[0]), (-1.0, man.hands[1])] {
                // Sleeves that open at the wrist and hang.
                let elbow = [side * 0.165, 0.625, 0.03];
                let wrist = [side * (0.112 + hand[2]), 0.79 + hand[1], hand[0] * 0.75];
                cloth.limb(
                    part([side * 0.11, 0.78, 0.0]),
                    part(elbow),
                    0.045 * k,
                    0.055 * k,
                );
                cloth.limb(part(elbow), part(wrist), 0.055 * k, 0.045 * k);
                let hem = [wrist[0], wrist[1] - 0.16, wrist[2] - 0.02];
                cloth.limb(part(wrist), part(hem), 0.03 * k, 0.012 * k);
            }
        }
        if let Some(head) = statue.heads.first_mut() {
            // The beard falls to the chest, and the hair goes round the crown.
            head.melt(0.05);
            for x in [-0.024, 0.0, 0.024] {
                head.chain(&[
                    (part([x * 1.2, 0.880, 0.040]), 0.026 * k),
                    (part([x, 0.815, 0.068]), 0.027 * k),
                    (part([x * 0.7, 0.745, 0.088]), 0.017 * k),
                ]);
            }
            head.melt(0.012);
            let hair = |j: i32| {
                let a = PI * (1.0 + 0.125 * f64::from(j));
                part([0.050 * a.cos(), 0.935, 0.004 + 0.056 * a.sin()])
            };
            for j in 0..8 {
                head.limb(hair(j), hair(j + 1), 0.017 * k, 0.017 * k);
            }
        }
        let bronze = self.stone();
        let across = |v: P3| {
            [
                p.u[0] * v[0] + p.n[0] * v[2],
                v[1],
                p.u[1] * v[0] + p.n[1] * v[2],
            ]
        };
        for (clay, cell) in statue
            .bodies
            .iter()
            .map(|c| (c, 0.04))
            .chain(statue.heads.iter().map(|c| (c, 0.022)))
        {
            let cast = clay.cast(cell).simple(clay, cell * 0.35);
            for t in &cast.triangles {
                let v = t.map(|i| {
                    let d = cast.points[i];
                    let at = p.at(d[0], y + d[1], d[2]);
                    self.vertex(at, across(cast.normals[i]), [d[0], at[1]], bronze)
                });
                self.block.draw(Surface::Trim, v);
            }
        }
        // The staff, and its crook turned to the people.
        let x = 0.112 * k + man.hands[0][2] * k;
        let out = man.hands[0][0] * k + 0.05;
        self.limb(
            p.at(x, y, out),
            p.at(x, y + 2.75, out),
            [0.032, 0.03],
            7,
            bronze,
        );
        let turn = |k: i32| {
            let a = PI - TAU * f64::from(k) / 10.0;
            let r = 0.2 - 0.012 * f64::from(k);
            p.at(x + 0.2 + r * a.cos(), y + 2.75 + r * a.sin(), out)
        };
        for k in 0..12 {
            self.limb(turn(k), turn(k + 1), [0.028, 0.026], 6, bronze);
        }
    }

    /// The nave, its arms and the choir: plain walls of granite with round windows
    /// above, and roofs of tile.
    fn abbey_nave(&mut self, body: &Body, low: f64) {
        let ring = self.rim(body);
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            // The towers are drawn whole.
            if a[1].max(b[1]) < 7.9 && (a[1] - b[1]).abs() < 9.0 && a[1].min(b[1]) < 6.0 {
                continue;
            }
            let (p, long) = Place::between(a, b);
            self.of(GRANITE);
            let count = (long / 4.6).floor() as usize;
            let holes: Vec<Window> = (0..count)
                .map(|j| {
                    let u = long * (j as f64 + 0.5) / count as f64;
                    slit(u, 0.8, [10.8, 15.2])
                })
                .collect();
            if holes.is_empty() {
                self.sheet(p, [0.0, long], [low, NAVE], 0.0);
            } else {
                self.sheet(p, [0.0, long], [low, 9.0], 0.0);
                self.holed(p, [0.0, long], [9.0, NAVE], &holes, Pane::Of(LEADED));
            }
            self.of(STONE);
            self.block_on(p, [0.0, long], [NAVE - 0.5, NAVE], [-0.2, 0.4]);
            self.block_on(p, [0.0, long], [low, 0.9], [0.0, 0.2]);
        }
        self.tiled([56.0, 69.5], [7.6, 52.5], NAVE, 5.0, [false, true]);
        self.tiled([51.3, 75.2], [23.5, 37.1], NAVE, 5.0, [false, false]);
        // The dark roof between the towers, and the wall that closes it.
        let x = [TOWERS[0][0] + HALF, TOWERS[1][0] - HALF];
        self.of(SLATE);
        let slate = self.stone();
        let (z, y, up) = ([1.9, 8.4], 25.6, 29.2);
        let m = f64::midpoint(z[0], z[1]);
        for (from, way) in [(z[0], -1.0), (z[1], 1.0)] {
            let v = [
                [x[0], y, from],
                [x[1], y, from],
                [x[1], up, m],
                [x[0], up, m],
            ];
            self.shell(&v, [0.0, 1.0, way], slate);
        }
        self.of(GRANITE);
        let (back, long) = Place::between([x[1], z[1]], [x[0], z[1]]);
        self.sheet(back, [0.0, long], [NAVE, y], 0.0);
    }
}
