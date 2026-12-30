//! Praça da Sé: the walls of the beds, the masts and statues of the esplanade, the
//! bridge over the pool, and what crowns the famous houses round it. The mark itself
//! is in `zero_mark.rs` and the plan in `se_square.rs`. From photographs that were
//! only looked at (docs/mapa.md).
//!
//! The sculptures of 1979 belong to their authors: in their places stand plain
//! shapes of our own.

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model, P3};
use crate::buildings::Body;
use crate::dressing::Trim;
use crate::geo::{P2, dist, lerp, mul, sub};
use crate::ground::KERB_M;
use crate::mesh::quad;
use crate::se_square::{BEDS, ZERO, axes, on_map};
use crate::terrain::Terrain;

/// `detail` of `Trim::Ashlar`, shared with the theatre.
const SAND: u8 = 0;
const SHADE: u8 = 2;
const RENDER: u8 = 4;
const BRONZE: u8 = 7;
const LEAD: u8 = 11;
const FIGURE: u8 = 12;
const GREY: u8 = 15;
const RIBBED: u8 = 16;
const STEEL: u8 = 17;

impl Model<'_> {
    /// Nothing drives through this.
    pub(super) fn stands(&mut self, a: P2, b: P2, y: P2) {
        if !self.near {
            return;
        }
        let v = [
            [a[0], y[0], a[1]],
            [b[0], y[0], b[1]],
            [b[0], y[1], b[1]],
            [a[0], y[1], a[1]],
        ]
        .map(|c| self.vertex(c, [0.0, 0.0, 1.0], [0.0; 2], [0; 4]));
        for t in quad(v) {
            self.block.collide(Surface::Concrete, t);
        }
    }

    /// Everything else on the square, in its own plan: x across and z ahead.
    pub(super) fn se_square(&mut self, terrain: &Terrain) {
        if !self.near {
            return;
        }
        let [x, z] = axes();
        self.f = Frame {
            corner: on_map([0.0, 0.0]),
            x,
            z,
            size: [1.0, 1.0],
            y: terrain.height(on_map(ZERO)) + KERB_M,
        };
        let base = self.f.y;
        let up = |q: P2| terrain.height(on_map(q)) + KERB_M - base;
        let flip = |q: P2| [q[1], q[0]];
        for ring in BEDS {
            for (k, a) in ring.iter().enumerate() {
                let b = ring[(k + 1) % ring.len()];
                let n = (dist(*a, b) / 7.0).ceil().max(1.0) as usize;
                for j in 0..n {
                    let [p, q] = [j, j + 1].map(|j| lerp(*a, b, j as f64 / n as f64));
                    let (low, high) = (up(p).min(up(q)), up(p).max(up(q)));
                    let (place, long) = Place::between(flip(p), flip(q));
                    self.of(RIBBED);
                    let top = high + 0.46;
                    self.block_on(place, [-0.15, long + 0.15], [low - 0.3, top], [-0.15, 0.15]);
                    let (back, _) = Place::between(flip(q), flip(p));
                    self.sheet(back, [-0.15, long + 0.15], [low - 0.3, top], 0.15);
                    self.stands(flip(p), flip(q), [low - 0.3, top]);
                }
            }
        }
        self.masts(&up);
        self.statues(&up);
        self.footbridge(&up);
        self.shapes(&up);
    }

    /// Two poles with floodlights for the feasts, and three for the flags.
    fn masts(&mut self, up: &impl Fn(P2) -> f64) {
        for (s, t, tall) in [
            (18.8, -17.2, 23.0),
            (18.8, 13.2, 23.0),
            (99.5, -8.0, 12.0),
            (99.5, -2.0, 13.0),
            (99.5, 4.0, 12.0),
        ] {
            let y = up([s, t]);
            self.of(STEEL);
            let steel = self.stone();
            let r = if tall > 20.0 {
                [0.17, 0.09]
            } else {
                [0.06, 0.035]
            };
            self.limb([t, y - 0.3, s], [t, y + tall, s], r, 6, steel);
            self.stands([t - 0.15, s], [t + 0.15, s], [y - 0.3, y + 2.0]);
            if tall < 20.0 {
                continue;
            }
            for k in 0..4 {
                let h = y + tall - 0.3 - 0.95 * f64::from(k);
                self.of(STEEL);
                let steel = self.stone();
                self.cuboid(
                    [t - 0.85, t + 0.85],
                    [h, h + 0.08],
                    [s - 0.05, s + 0.05],
                    steel,
                );
                for side in [-0.62, 0.62] {
                    self.cuboid(
                        [t + side - 0.24, t + side + 0.24],
                        [h - 0.36, h + 0.02],
                        [s + 0.02, s + 0.36],
                        steel,
                    );
                }
            }
        }
    }

    /// Anchieta before the old trees and Paul, both of bronze.
    fn statues(&mut self, up: &impl Fn(P2) -> f64) {
        for (s, t, steps, tall) in [
            (
                105.0,
                -2.0,
                &[(2.6, 0.35), (2.1, 0.7), (1.05, 3.4), (1.25, 3.65)][..],
                3.1,
            ),
            (82.0, 0.3, &[(1.0, 0.2), (0.62, 1.35)][..], 2.2),
        ] {
            let y = up([s, t]);
            self.of(GREY);
            let stone = self.stone();
            let mut low = y - 0.3;
            for (r, h) in steps {
                self.cuboid([t - r, t + r], [low, y + h], [s - r, s + r], stone);
                low = y + h;
            }
            self.of(BRONZE);
            self.muse(
                [t, s],
                low,
                tall,
                [0.0, -1.0],
                [[-0.2, 0.62, 0.2], [0.18, 0.78, 0.2]],
            );
            let r = steps[steps.len() - 1].0;
            self.stands([t - r, s], [t + r, s], [y - 0.3, low]);
            self.stands([t, s - r], [t, s + r], [y - 0.3, low]);
        }
    }

    /// The way over the pool, between two rails of steel.
    fn footbridge(&mut self, up: &impl Fn(P2) -> f64) {
        let (s, t) = (52.5, [23.6, 36.4]);
        let y = [up([s, t[0]]) + 0.04, up([s, t[1]]) + 0.04];
        self.of(GREY);
        let stone = self.stone();
        let half = 1.6;
        let deck = [
            [t[0], y[0], s - half],
            [t[1], y[1], s - half],
            [t[1], y[1], s + half],
            [t[0], y[0], s + half],
        ];
        self.face(Surface::Trim, &deck, [0.0, 1.0, 0.0], stone);
        for side in [-1.0, 1.0] {
            let z = s + side * half;
            let edge = [
                [t[0], y[0] - 0.3, z],
                [t[1], y[1] - 0.3, z],
                [t[1], y[1], z],
                [t[0], y[0], z],
            ];
            self.of(GREY);
            let stone = self.stone();
            self.face(Surface::Trim, &edge, [0.0, 0.0, side], stone);
            self.of(STEEL);
            let steel = self.stone();
            for h in [0.35, 0.65, 0.95] {
                self.limb(
                    [t[0], y[0] + h, z],
                    [t[1], y[1] + h, z],
                    [0.025, 0.025],
                    4,
                    steel,
                );
            }
            for k in 0..=8 {
                let [x, h] = lerp([t[0], y[0]], [t[1], y[1]], f64::from(k) / 8.0);
                self.limb([x, h, z], [x, h + 0.95, z], [0.025, 0.025], 4, steel);
            }
            self.stands(
                [t[0], z],
                [t[1], z],
                [y[0].min(y[1]) - 0.3, y[0].max(y[1]) + 0.95],
            );
        }
    }

    /// Plain shapes of steel, bronze and granite in the places of the sculptures.
    fn shapes(&mut self, up: &impl Fn(P2) -> f64) {
        let foot = |m: &mut Self, s: f64, t: f64, r: f64| {
            let y = up([s, t]);
            m.of(GREY);
            let stone = m.stone();
            m.cuboid([t - r, t + r], [y - 0.4, y + 0.25], [s - r, s + r], stone);
            m.stands([t - r, s], [t + r, s], [y - 0.4, y + 1.6]);
            y + 0.25
        };
        // A bent sheet of steel, twisted a quarter turn on its way up.
        let y = foot(self, 88.0, 60.0, 1.5);
        self.of(STEEL);
        let steel = self.stone();
        let sheet = |k: usize, way: f64| -> P3 {
            let h = k as f64 / 8.0;
            let turn = h * 1.7;
            let wide = way * (0.55 + 1.1 * h);
            let lean = 1.2 * (h * std::f64::consts::PI).sin();
            [
                60.0 + wide * turn.cos() + lean * 0.4,
                y + 4.6 * h,
                88.0 + wide * turn.sin() + lean,
            ]
        };
        for k in 0..8 {
            let v = [
                sheet(k, -1.0),
                sheet(k, 1.0),
                sheet(k + 1, 1.0),
                sheet(k + 1, -1.0),
            ];
            for toward in [[0.3, 0.0, 1.0], [-0.3, 0.0, -1.0]] {
                self.face(Surface::Trim, &v, toward, steel);
            }
        }
        // Three standing slabs of granite, one leaning on the next.
        let y = foot(self, 120.0, 75.0, 2.0);
        self.of(GREY);
        let stone = self.stone();
        for (k, tall) in [2.6, 3.8, 1.9].into_iter().enumerate() {
            let t = 73.9 + 1.1 * k as f64;
            self.cuboid([t - 0.22, t + 0.22], [y, y + tall], [119.0, 121.0], stone);
        }
        // Rings of dark bronze, one in the other.
        let y = foot(self, 47.3, 114.7, 1.3);
        self.of(BRONZE);
        let bronze = self.stone();
        for (r, turn) in [(1.35, 0.3_f64), (0.95, 1.5)] {
            let ring = |k: usize| {
                let (sin, cos) = (std::f64::consts::TAU * k as f64 / 12.0).sin_cos();
                [
                    114.7 + r * cos * turn.cos(),
                    y + 1.45 + r * sin,
                    47.3 + r * cos * turn.sin(),
                ]
            };
            for k in 0..12 {
                self.limb(ring(k), ring(k + 1), [0.14, 0.14], 5, bronze);
            }
        }
    }

    /// A round corner with a dome, over the roof of the house: `at` on the map.
    pub(super) fn over_the_roof(&mut self, body: &Body, at: P2) -> f64 {
        self.f = Frame {
            corner: at,
            x: [1.0, 0.0],
            z: [0.0, -1.0],
            size: [1.0, 1.0],
            y: body.street,
        };
        body.top - body.street
    }

    /// The tower of the Palacete São Paulo: eight sides with arched windows under a
    /// dome of slate.
    pub(super) fn palacete_tower(&mut self, body: &Body) {
        let top = self.over_the_roof(body, [2217.6, -1266.4]);
        let r = 3.2;
        if !self.near {
            self.of(LEAD);
            let slate = self.stone();
            self.lathe(
                [0.0, 0.0],
                &[[r, top - 1.0], [r, top + 5.0], [0.2, top + 9.0]],
                5,
                slate,
            );
            return;
        }
        let corner = |k: usize| {
            let (sin, cos) = (std::f64::consts::FRAC_PI_4 * (k as f64 + 0.5)).sin_cos();
            [r * cos, r * sin]
        };
        for k in 0..8 {
            let (mut p, long) = Place::between(corner(k), corner(k + 1));
            if p.n[0] * corner(k)[0] + p.n[1] * corner(k)[1] < 0.0 {
                p = Place::between(corner(k + 1), corner(k)).0;
            }
            self.of(RENDER).pierced(
                p,
                [0.0, long],
                [top - 1.2, top + 4.9],
                Window {
                    u: long / 2.0,
                    half: 0.62,
                    y: [top + 1.0, top + 3.2],
                    deep: 0.25,
                    lace: Lace::Salon,
                },
            );
        }
        self.of(SAND);
        let stone = self.stone();
        let round = |rows: &[P2]| rows.iter().map(|[r, h]| [*r, top + h]).collect::<Vec<_>>();
        self.lathe(
            [0.0, 0.0],
            &round(&[[3.2, 4.6], [3.75, 4.9], [3.75, 5.2], [3.1, 5.35]]),
            16,
            stone,
        );
        self.lathe(
            [0.0, 0.0],
            &round(&[[3.2, 0.1], [3.7, 0.3], [3.7, 0.6], [3.2, 0.7]]),
            16,
            stone,
        );
        self.of(LEAD);
        let slate = self.stone();
        self.lathe(
            [0.0, 0.0],
            &round(&[
                [3.05, 5.3],
                [3.1, 6.4],
                [2.8, 7.6],
                [2.1, 8.7],
                [1.1, 9.4],
                [0.5, 9.6],
            ]),
            16,
            slate,
        );
        self.of(FIGURE);
        let stone = self.stone();
        self.lathe(
            [0.0, 0.0],
            &round(&[
                [0.5, 9.5],
                [0.55, 10.1],
                [0.2, 10.4],
                [0.1, 11.0],
                [0.02, 12.2],
            ]),
            8,
            stone,
        );
    }

    /// The dome of green tiles of the Edifício Rolim, with its lantern as tall as four
    /// storeys.
    pub(super) fn rolim_lantern(&mut self, body: &Body) {
        let top = self.over_the_roof(body, [2344.7, -1378.3]);
        let round = |rows: &[P2]| rows.iter().map(|[r, h]| [*r, top + h]).collect::<Vec<_>>();
        let green = self.trim(Trim::Copper, 0);
        self.of(RENDER);
        let render = self.stone();
        if !self.near {
            self.lathe(
                [0.0, 0.0],
                &round(&[[3.0, -0.2], [1.5, 3.0], [1.2, 11.5]]),
                4,
                render,
            );
            return;
        }
        self.lathe(
            [0.0, 0.0],
            &round(&[[2.9, -0.9], [3.5, -0.3], [3.5, 0.1], [3.0, 0.25]]),
            16,
            render,
        );
        self.lathe(
            [0.0, 0.0],
            &round(&[[3.1, 0.2], [3.0, 1.1], [2.5, 2.3], [1.9, 3.0]]),
            16,
            green,
        );
        self.lathe(
            [0.0, 0.0],
            &round(&[
                [1.9, 2.9],
                [2.1, 3.2],
                [1.55, 3.4],
                [1.3, 4.2],
                [1.25, 8.6],
                [1.7, 8.9],
                [1.75, 9.4],
                [1.3, 9.5],
                [1.25, 11.0],
                [1.65, 11.3],
                [1.6, 11.9],
                [1.0, 12.5],
                [0.6, 12.6],
            ]),
            8,
            render,
        );
        for k in 0..8 {
            let (sin, cos) = (std::f64::consts::FRAC_PI_4 * f64::from(k)).sin_cos();
            let n = [cos, sin];
            let u = [-n[1], n[0]];
            let p = Place {
                o: sub(mul(n, 1.0), mul(u, 0.2)),
                u,
                n,
            };
            // Ribs down the lantern, tiles between them.
            self.of(SAND);
            self.block_on(p, [0.0, 0.4], [top + 3.3, top + 9.2], [0.0, 0.62]);
            if k % 2 == 0 {
                let eye = [cos * 2.95, sin * 2.95];
                self.limb(
                    [eye[0], top + 1.5, eye[1]],
                    [eye[0] * 1.12, top + 1.5, eye[1] * 1.12],
                    [0.55, 0.45],
                    8,
                    render,
                );
            }
        }
    }

    /// The front of the palace of justice on the square: a porch of four columns of
    /// rose granite with its name over it, and a pediment on the roof.
    pub(super) fn palace_of_justice(&mut self, body: &Body) {
        let top = self.over_the_roof(body, [2336.2, -1072.0]);
        // From the left of who looks at it: the frame has x east and z north.
        let end = self.local([2310.8, -1083.0]);
        let (p, long) = Place::between([0.0, 0.0], end);
        let m = long / 2.0;
        self.of(SAND);
        self.block_on(p, [0.0, long], [top - 2.4, top - 1.5], [-0.2, 1.0]);
        self.block_on(p, [0.0, long], [top - 0.6, top + 0.3], [-0.2, 1.3]);
        for side in [-1.0, 1.0] {
            let c = m + side * (m - 2.6);
            self.block_on(p, [c - 2.4, c + 2.4], [top + 0.3, top + 2.2], [-1.2, 0.8]);
        }
        self.of(SAND);
        self.block_on(p, [m - 4.6, m + 4.6], [top + 0.3, top + 4.2], [-1.0, 0.9]);
        self.gable(p, [m - 5.4, m + 5.4], [top + 4.2, top + 6.6], [-1.0, 1.1]);
        self.of(GREY);
        self.block_on(p, [m - 7.4, m - 2.6], [-0.4, 5.0], [-0.2, 3.4]);
        self.block_on(p, [m + 2.6, m + 7.4], [-0.4, 5.0], [-0.2, 3.4]);
        self.block_on(p, [m - 2.8, m + 2.8], [3.6, 5.0], [-0.2, 3.4]);
        self.of(SHADE);
        self.sheet(p, [m - 2.6, m + 2.6], [0.0, 3.6], 0.2);
        for u in [-6.4, -4.0, 4.0, 6.4] {
            let c = p.at(m + u, 0.0, 2.3);
            self.granite([c[0], c[2]], 0.62, [5.0, 13.2]);
        }
        self.of(SAND);
        self.block_on(p, [m - 7.4, m + 7.4], [13.2, 14.9], [-0.2, 3.2]);
        self.block_on(p, [m - 7.8, m + 7.8], [14.9, 15.4], [-0.2, 3.7]);
        self.block_on(p, [m - 3.9, m + 3.9], [15.4, 17.3], [1.8, 2.9]);
        self.carved(p.moved(0.0, 2.92), "PALACIO DA IVSTICA", m, 16.05, 0.5);
        for way in [-1.0, 1.0] {
            let c = p.at(m + way * 5.4, 0.0, 2.2);
            self.of(FIGURE);
            self.seated([c[0], c[2]], 15.4, 2.6, way);
            for u in [4.6, 9.2] {
                let c = p.at(m + way * (m - u + 2.4), 0.0, 0.45);
                self.granite([c[0], c[2]], 0.48, [14.4, 21.4]);
            }
        }
    }
}
