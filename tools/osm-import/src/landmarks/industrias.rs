//! Palácio das Indústrias, 1924, by the Parque Dom Pedro: a castle for fairs of
//! farmers and makers, with a tower like a town hall, low wings of brick with arches
//! and a cloister behind walls with teeth. The plan is the outline of OpenStreetMap,
//! in the frame of the building; heights were measured on photos
//! (docs/radial-leste.md).

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::masonry::{Carving, Finish, Hole, Leaf, Stone, Wall};
use super::{Model, P3};
use crate::dressing::{self, Trim};
use crate::geo::{P2, dist};
use crate::mesh::quad;
use crate::terrain::Terrain;

const ROSE: [Stone; 2] = [Stone::PalaceRose, Stone::PalaceMoulding];
const CREAM: [Stone; 2] = [Stone::PalaceAshlar, Stone::PalaceMoulding];
const BRICK: [Stone; 2] = [Stone::PalaceBrick, Stone::PalaceMoulding];

/// The terrace over the arches of the entrance.
const TERRACE_M: f64 = 9.6;

/// `count` places along a wall, each in the middle of its bay.
pub(super) fn bays(u: P2, count: usize) -> Vec<f64> {
    let step = (u[1] - u[0]) / count as f64;
    (0..count).map(|k| u[0] + step * (k as f64 + 0.5)).collect()
}

/// The same opening again and again along a wall.
pub(super) fn row(u: P2, count: usize, hole: Hole, finish: Finish) -> Vec<(Hole, Finish)> {
    let at = |u: f64| Hole { u, ..hole };
    bays(u, count)
        .into_iter()
        .map(|u| (at(u), finish))
        .collect()
}

pub(super) fn glazed(deep: f64, frame: f64) -> Finish {
    Finish {
        leaf: Leaf::Casement,
        deep,
        frame,
        sill: frame > 0.0,
    }
}

pub(super) fn arch(half: f64, y: P2) -> Hole {
    Hole::new(0.0, half, y).arched(half)
}

/// Terrain under a point of the frame, from the foot of the building.
pub(super) type Lie<'a> = &'a dyn Fn(P2) -> f64;

impl Model<'_> {
    /// Walls round a box, each with its own openings, which cars run into.
    pub(super) fn chamber(
        &mut self,
        x: P2,
        z: P2,
        y: P2,
        holes: [&[(Hole, Finish)]; 4],
        stones: [Stone; 2],
    ) {
        for (w, holes) in Wall::round(x, z).into_iter().zip(holes) {
            self.pierced_wall(w, [0.0, w.long], y, holes, stones);
            if y[0] < 2.0 {
                self.stop(w, [-0.5, y[1]]);
            }
        }
    }

    /// Four slopes of tiles over a box, further out than its walls, with the boards
    /// of the eaves below and brackets that hold them.
    pub(super) fn broad_roof(&mut self, x: P2, z: P2, y: f64, out: f64, rise: f64) {
        let (x1, z1) = ([x[0] - out, x[1] + out], [z[0] - out, z[1] + out]);
        let inset = ((x1[1] - x1[0]).min(z1[1] - z1[0])) / 2.0;
        self.mansard(x1, z1, y + 0.16, rise, inset, Trim::Clay);
        let dark = self.trim(Trim::Wood, 0);
        self.cuboid(x1, [y, y + 0.16], z1, dark);
        if self.near {
            for w in Wall::round(x, z) {
                self.brackets(w, [0.3, w.long - 0.3], [y - 0.62, y], out * 0.8, 1.15, dark);
            }
        }
    }

    /// Teeth along the top of a wall.
    pub(super) fn teeth(&mut self, w: Wall, y: f64, stone: Stone) {
        let color = self.dressed(stone);
        if !self.near {
            self.lump(w, [0.0, w.long], [y, y + 0.35], [-0.35, 0.05], color);
            return;
        }
        let count = (w.long / 1.5).round().max(1.0);
        for k in 0..count as usize {
            let u = w.long * (k as f64 + 0.5) / count;
            self.lump(w, [u - 0.42, u + 0.42], [y, y + 0.72], [-0.35, 0.05], color);
            self.back(w, [u - 0.42, u + 0.42], [y, y + 0.72], -0.35, color);
        }
    }

    /// A roof with one ridge along the longer side of a box, hipped where told.
    pub(super) fn ridged(&mut self, x: P2, z: P2, y: f64, rise: f64) {
        let color = self.trim(Trim::Clay, 0);
        let out = 0.55;
        let (x, z) = ([x[0] - out, x[1] + out], [z[0] - out, z[1] + out]);
        let lengthwise = x[1] - x[0] > z[1] - z[0];
        let half = if lengthwise { z[1] - z[0] } else { x[1] - x[0] } / 2.0;
        let (a, b) = if lengthwise {
            let m = (z[0] + z[1]) / 2.0;
            ([x[0] + half, y + rise, m], [x[1] - half, y + rise, m])
        } else {
            let m = (x[0] + x[1]) / 2.0;
            ([m, y + rise, z[0] + half], [m, y + rise, z[1] - half])
        };
        let c = |i: usize, k: usize| [x[i], y, z[k]];
        let sides: [(Vec<P3>, P3); 4] = if lengthwise {
            [
                (vec![c(0, 0), c(1, 0), b, a], [0.0, 1.0, -1.0]),
                (vec![c(1, 1), c(0, 1), a, b], [0.0, 1.0, 1.0]),
                (vec![c(0, 1), c(0, 0), a], [-1.0, 1.0, 0.0]),
                (vec![c(1, 0), c(1, 1), b], [1.0, 1.0, 0.0]),
            ]
        } else {
            [
                (vec![c(0, 1), c(0, 0), a, b], [-1.0, 1.0, 0.0]),
                (vec![c(1, 0), c(1, 1), b, a], [1.0, 1.0, 0.0]),
                (vec![c(0, 0), c(1, 0), a], [0.0, 1.0, -1.0]),
                (vec![c(1, 1), c(0, 1), b], [0.0, 1.0, 1.0]),
            ]
        };
        for (face, toward) in sides {
            self.face(Surface::Trim, &face, toward, color);
        }
        if self.near {
            let lead = self.dressed(Stone::PalaceBrick);
            for p in [c(0, 0), c(0, 1), c(1, 0), c(1, 1)] {
                let near = if super::long3(super::minus(p, a)) < super::long3(super::minus(p, b)) {
                    a
                } else {
                    b
                };
                self.bar(p, near, 0.10, lead);
            }
            self.bar(a, b, 0.12, lead);
        }
    }

    /// A round piece of stone people carved, on its foot: what crowns the towers.
    fn capstone(&mut self, c: P2, y: f64, r: f64, stone: Stone) {
        let color = self.dressed(stone);
        let at = |k: f64, h: f64| [r * k, y + r * h];
        let profile = [
            at(0.78, 0.0),
            at(0.86, 0.18),
            at(0.70, 0.30),
            at(0.94, 0.62),
            at(1.0, 1.1),
            at(0.92, 1.6),
            at(0.66, 2.05),
            at(0.30, 2.30),
            at(0.0, 2.36),
        ];
        self.lathe(c, &profile, if self.near { 14 } else { 6 }, color);
        if self.near {
            for k in 0..8 {
                let (s, co) = (f64::from(k) * TAU / 8.0).sin_cos();
                let p = |r1: f64, h: f64| [c[0] + r1 * r * co, y + h * r, c[1] + r1 * r * s];
                self.bar(p(0.92, 0.4), p(1.02, 1.1), 0.09, color);
                self.bar(p(1.02, 1.1), p(0.62, 2.0), 0.08, color);
            }
        }
    }

    pub(super) fn industrias(&mut self, terrain: &Terrain) {
        let foot = self.f.y;
        let f = self.f;
        let lie = move |p: P2| terrain.height(f.plan(p[0], p[1])) - foot;
        self.low_wings();
        self.cloister();
        self.entrance();
        self.west_tower();
        self.great_hall();
        self.tall_tower();
        self.east_house();
        self.dome_of_butterflies(&lie);
        self.forecourt(&lie);
    }

    /// The wings of one floor where machines were shown.
    fn low_wings(&mut self) {
        const EAVES: f64 = 5.1;
        let shown =
            |u: P2, count: usize| row(u, count, arch(1.35, [0.9, 2.75]), glazed(0.35, 0.24));
        let light = self.dressed(Stone::PalaceMoulding);
        let parts: [(P2, P2, f64); 4] = [
            ([7.0, 88.4], [30.0, 45.7], EAVES),
            ([10.4, 26.0], [45.0, 82.1], EAVES),
            ([46.3, 62.2], [45.0, 82.1], EAVES),
            ([0.0, 7.7], [27.9, 48.5], 6.3),
        ];
        for (n, (x, z, eaves)) in parts.into_iter().enumerate() {
            let walls = Wall::round(x, z);
            let along = |k: usize| {
                let w = walls[k];
                let count = (w.long / 4.15).round().max(1.0) as usize;
                shown([0.4, w.long - 0.4], count)
            };
            let sides = [along(0), along(1), along(2), along(3)];
            // Where two wings meet there is no wall.
            let open = |k: usize| !matches!((n, k), (1 | 2, 0) | (0, 1 | 3) | (3, 1));
            for (k, w) in walls.into_iter().enumerate().filter(|(k, _)| open(*k)) {
                self.pierced_wall(w, [0.0, w.long], [-0.6, eaves], &sides[k], BRICK);
                self.stop(w, [-0.5, eaves]);
                self.lump(w, [0.0, w.long], [-0.6, 0.55], [0.0, 0.10], light);
                self.lump(w, [0.0, w.long], [eaves - 0.42, eaves], [0.0, 0.16], light);
            }
            self.ridged(x, z, eaves, if n == 3 { 2.5 } else { 3.1 });
        }
    }

    /// Four galleries round the garden, open to it, behind a wall with teeth.
    fn cloister(&mut self) {
        let (x, z) = ([74.6, 130.8], [46.0, 102.6]);
        let (ix, iz) = ([83.4, 121.9], [54.6, 94.4]);
        const HIGH: f64 = 7.9;
        const LOW: f64 = 5.2;
        let clay = self.trim(Trim::Clay, 0);
        let light = self.dressed(Stone::PalaceMoulding);
        for (k, w) in Wall::round(x, z).into_iter().enumerate() {
            if k == 0 {
                continue;
            }
            let count = (w.long / 4.7).round() as usize;
            let holes = row(
                [1.0, w.long - 1.0],
                count,
                arch(0.62, [2.3, 4.1]),
                glazed(0.35, 0.18),
            );
            self.pierced_wall(w, [0.0, w.long], [-0.6, HIGH], &holes, BRICK);
            self.stop(w, [-0.5, HIGH]);
            self.lump(w, [0.0, w.long], [-0.6, 0.9], [0.0, 0.14], light);
            self.lump(
                w,
                [0.0, w.long],
                [HIGH - 0.75, HIGH - 0.5],
                [0.0, 0.16],
                light,
            );
            self.brackets(
                w,
                [0.2, w.long - 0.2],
                [HIGH - 1.25, HIGH - 0.75],
                0.16,
                0.9,
                light,
            );
            self.teeth(w, HIGH, Stone::PalaceBrick);
        }
        // To the garden, on pillars. `round` looks outwards, so these run back.
        let [s, e, n, wst] = Wall::round(ix, iz);
        for w in [s, e, n, wst] {
            let end = w.at(w.long, 0.0, 0.0);
            let inner = Wall::new([end[0], end[2]], w.from);
            let count = (w.long / 4.3).round() as usize;
            let holes = row(
                [0.35, w.long - 0.35],
                count,
                arch(1.72, [0.75, 2.7]),
                Finish {
                    leaf: Leaf::Open,
                    deep: 0.42,
                    frame: 0.20,
                    sill: false,
                },
            );
            self.pierced_wall(inner, [0.0, w.long], [-0.6, LOW], &holes, CREAM);
            self.stop(inner, [-0.5, LOW]);
        }
        let out = 0.5;
        let high = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        let low = [
            [ix[0] + out, iz[0] + out],
            [ix[1] - out, iz[0] + out],
            [ix[1] - out, iz[1] - out],
            [ix[0] + out, iz[1] - out],
        ];
        for k in 0..4 {
            let j = (k + 1) % 4;
            let slope = [
                [high[k][0], HIGH - 0.1, high[k][1]],
                [high[j][0], HIGH - 0.1, high[j][1]],
                [low[j][0], LOW, low[j][1]],
                [low[k][0], LOW, low[k][1]],
            ];
            self.face(Surface::Trim, &slope, [0.0, 1.0, 0.0], clay);
        }
        // Two small towers where it meets the palace.
        for (x, z, top) in [
            ([88.6, 98.8], [42.6, 52.6], 14.2),
            ([129.2, 137.0], [42.0, 49.6], 11.4),
        ] {
            let windows = row(
                [0.6, z[1] - z[0] - 0.6],
                2,
                arch(0.7, [top - 4.6, top - 2.4]),
                glazed(0.3, 0.2),
            );
            let all = [&windows[..], &windows[..], &windows[..], &windows[..]];
            self.chamber(x, z, [-0.6, top], all, ROSE);
            self.mouldings(x, z, &[([top - 0.9, top - 0.6], 0.2)], light);
            self.broad_roof(x, z, top, 1.1, 2.0);
        }
    }

    /// Five arches on columns under a terrace, and the hall behind them.
    fn entrance(&mut self) {
        let light = self.dressed(Stone::PalaceMoulding);
        let front = Wall::new([98.2, 5.4], [122.0, 5.4]);
        let holes = row(
            [0.5, front.long - 0.5],
            5,
            arch(2.02, [1.0, 6.25]),
            Finish {
                leaf: Leaf::Open,
                deep: 4.4,
                frame: 0.34,
                sill: false,
            },
        );
        let y = [-0.6, TERRACE_M];
        if self.near {
            // Without the dark that `pierced_wall` puts behind an open hole.
            self.pierced_wall(front, [0.0, front.long], y, &holes, CREAM);
            for (h, _) in &holes {
                for u in [h.u - h.half - 0.23, h.u + h.half + 0.23] {
                    let c = front.at(u, 0.0, 0.22);
                    self.column([c[0], c[2]], 0.30, [1.0, 6.3], light);
                }
            }
        } else {
            self.oblong(
                front,
                [0.0, front.long],
                y,
                0.0,
                self.dressed(Stone::PalaceAshlar),
            );
        }
        // The back of the porch, with its doors.
        let back = Wall::new([98.4, 9.8], [121.9, 9.8]);
        let wood = Finish {
            leaf: Leaf::Wood,
            deep: 0.3,
            frame: 0.22,
            sill: false,
        };
        let doors: Vec<_> = bays([0.5, back.long - 0.5], 5)
            .into_iter()
            .enumerate()
            .map(|(k, u)| {
                if k % 2 == 0 {
                    (
                        Hole {
                            u,
                            ..arch(1.25, [2.2, 4.6])
                        },
                        glazed(0.3, 0.22),
                    )
                } else {
                    (
                        Hole {
                            u,
                            ..arch(1.15, [1.0, 4.4])
                        },
                        wood,
                    )
                }
            })
            .collect();
        self.pierced_wall(back, [0.0, back.long], [0.9, TERRACE_M], &doors, CREAM);
        let floor = self.dressed(Stone::PalaceMoulding);
        self.cuboid([98.2, 122.0], [-0.6, 1.0], [5.4, 9.8], floor);
        self.cuboid(
            [98.2, 122.0],
            [TERRACE_M - 0.5, TERRACE_M],
            [5.3, 12.0],
            floor,
        );
        self.stop(front, [-0.5, TERRACE_M]);
        for (y, out) in [
            ([TERRACE_M - 0.62, TERRACE_M - 0.3], 0.22),
            ([TERRACE_M - 0.3, TERRACE_M], 0.42),
        ] {
            self.lump(front, [-0.2, front.long + 0.2], y, [0.0, out], light);
        }
        for k in 0..5 {
            let u = |k: usize| 98.4 + 23.4 * k as f64 / 5.0;
            self.balustrade([u(k) + 0.25, 5.2], [u(k + 1) - 0.25, 5.2], TERRACE_M);
            self.cuboid(
                [u(k) - 0.22, u(k) + 0.22],
                [TERRACE_M, TERRACE_M + 1.25],
                [5.0, 5.44],
                light,
            );
        }
        for k in [0, 1, 3, 4] {
            let u = 98.9 + 22.8 * (f64::from(k) + 0.5) / 5.0;
            self.balustrade([u - 1.9, 5.7], [u + 1.9, 5.7], 1.0);
        }
        let steps = Wall::new([107.6, 5.3], [112.6, 5.3]);
        self.stoop(steps, [0.0, steps.long], 1.0, Stone::PalaceMoulding);
    }

    /// The square one on the left, under a hat of tiles, with a round turret.
    fn west_tower(&mut self) {
        let light = self.dressed(Stone::PalaceMoulding);
        let (x, z) = ([88.2, 98.3], [5.8, 16.0]);
        let [front, right, _, left] = Wall::round(x, z);
        let middle = front.long / 2.0;
        // The stone of the ground floor.
        let big = (
            Hole {
                u: middle,
                ..arch(1.75, [1.6, 4.9])
            },
            glazed(0.45, 0.42),
        );
        for w in [front, left] {
            self.pierced_wall(w, [0.0, w.long], [-0.6, 9.4], &[big], CREAM);
            self.stop(w, [-0.5, 9.4]);
        }
        self.pierced_wall(right, [0.0, right.long], [9.4, 16.6], &[], ROSE);
        // Three windows under one arch, twice.
        for w in [front, left] {
            let three: Vec<_> = [-1.45, 0.0, 1.45]
                .map(|d| {
                    (
                        Hole {
                            u: middle + d,
                            ..arch(0.56, [10.9, 13.0])
                        },
                        glazed(0.35, 0.14),
                    )
                })
                .to_vec();
            self.pierced_wall(w, [0.0, w.long], [9.4, 16.6], &three, ROSE);
            let head = Hole {
                u: middle,
                ..arch(2.65, [10.4, 13.0])
            };
            self.archivolt(w, head, [0.0, 0.42], 0.16, light);
            let sun = Hole::new(middle, 1.0, [13.95, 14.95]);
            self.carving(w, sun, 0.05, Carving::Garland);
        }
        self.mouldings(
            x,
            z,
            &[
                ([9.2, 9.6], 0.26),
                ([10.25, 10.45], 0.16),
                ([16.5, 16.8], 0.12),
                ([18.0, 18.5], 0.55),
                ([18.5, 18.8], 0.70),
            ],
            light,
        );
        for w in [front, right, left] {
            self.oblong(w, [0.0, w.long], [16.6, 18.8], 0.0, light);
            self.brackets(w, [0.2, w.long - 0.2], [17.2, 18.0], 0.42, 0.62, light);
            self.oblong(
                w,
                [0.0, w.long],
                [18.8, 20.2],
                -0.05,
                self.dressed(Stone::PalaceAshlar),
            );
        }
        self.cuboid(
            [x[0] + 0.1, x[1] - 0.1],
            [19.0, 19.2],
            [z[0] + 0.1, z[1] - 0.1],
            light,
        );
        for w in [front, left] {
            self.lump(w, [-0.1, w.long + 0.1], [20.2, 20.4], [-0.4, 0.12], light);
        }
        let (tx, tz) = ([x[0] + 1.4, x[1] - 1.4], [z[0] + 1.4, z[1] - 1.4]);
        let high = row(
            [0.5, tx[1] - tx[0] - 0.5],
            2,
            Hole::new(0.0, 1.25, [20.6, 22.0]),
            glazed(0.3, 0.16),
        );
        let all = [&high[..], &high[..], &high[..], &high[..]];
        self.chamber(tx, tz, [19.0, 23.0], all, ROSE);
        self.broad_roof(tx, tz, 23.0, 1.9, 2.5);
        // The turret on its corner.
        let c = [98.2, 5.9];
        let rose = self.dressed(Stone::PalaceRose);
        let sides = if self.near { 16 } else { 6 };
        self.lathe(
            c,
            &[[0.1, 7.2], [0.7, 8.0], [1.35, 9.2], [1.55, 9.6]],
            sides,
            light,
        );
        self.lathe(c, &[[1.42, 9.6], [1.42, 13.6]], sides, rose);
        self.lathe(
            c,
            &[[1.42, 13.5], [1.62, 13.7], [1.62, 14.4], [1.9, 14.6]],
            sides,
            light,
        );
        self.lathe(
            c,
            &[[1.95, 14.6], [0.9, 15.4], [0.0, 15.8]],
            sides,
            self.trim(Trim::Clay, 0),
        );
        // Saints in their niches, on both sides of the big window.
        for u in [1.0, front.long - 1.7] {
            let niche = Hole {
                u,
                ..arch(0.62, [3.0, 5.4])
            };
            self.archivolt(front, niche, [0.0, 0.2], 0.18, light);
            let p = front.at(u, 0.0, 0.25);
            self.statue([p[0], p[2]], 3.0, 2.2, light);
            self.lump(front, [u - 0.75, u + 0.75], [2.5, 3.0], [0.0, 0.8], light);
        }
    }

    /// Mouldings round the head and the sides of an opening that is not there.
    pub(super) fn archivolt(&mut self, w: Wall, h: Hole, off: P2, out: f64, color: [u8; 4]) {
        let steps = if self.near { 12 } else { 5 };
        let rim = |off: f64| {
            let mut line = vec![[h.u - h.half - off, h.y[0]]];
            line.extend((0..=steps).map(|k| {
                let (s, c) = (f64::from(k) * PI / f64::from(steps)).sin_cos();
                [h.u - (h.half + off) * c, h.y[1] + (h.rise + off) * s]
            }));
            line.push([h.u + h.half + off, h.y[0]]);
            line
        };
        let (a, b) = (rim(off[0]), rim(off[1]));
        for k in 1..a.len() {
            self.plate(w, &[a[k - 1], a[k], b[k], b[k - 1]], out, color);
            if self.near {
                for (line, sign) in [(&a, -1.0), (&b, 1.0)] {
                    let (p, q) = (line[k - 1], line[k]);
                    let side = [
                        w.at(p[0], p[1], 0.0),
                        w.at(q[0], q[1], 0.0),
                        w.at(q[0], q[1], out),
                        w.at(p[0], p[1], out),
                    ];
                    let m = [(p[0] + q[0]) / 2.0 - h.u, (p[1] + q[1]) / 2.0 - h.y[1]];
                    let toward = [
                        w.way[0] * m[0] * sign,
                        m[1] * sign + 0.01,
                        w.way[1] * m[0] * sign,
                    ];
                    self.face(Surface::Trim, &side, toward, color);
                }
            }
        }
    }

    /// Somebody in a long robe, of stone.
    pub(super) fn statue(&mut self, c: P2, y: f64, tall: f64, color: [u8; 4]) {
        let at = |r: f64, h: f64| [r * tall, y + h * tall];
        let profile = [
            at(0.15, 0.0),
            at(0.13, 0.2),
            at(0.12, 0.45),
            at(0.15, 0.66),
            at(0.14, 0.78),
            at(0.05, 0.84),
            at(0.065, 0.90),
            at(0.06, 0.96),
            at(0.0, 1.0),
        ];
        self.lathe(c, &profile, if self.near { 9 } else { 4 }, color);
    }

    /// The hall in the middle, higher than all but the towers.
    fn great_hall(&mut self) {
        let light = self.dressed(Stone::PalaceMoulding);
        let stone = self.dressed(Stone::PalaceAshlar);
        let (x, z) = ([99.6, 131.0], [16.0, 44.4]);
        const TOP: f64 = 17.6;
        let windows = |long: f64| {
            let count = (long / 4.4).round().max(1.0) as usize;
            let mut all = row(
                [0.8, long - 0.8],
                count,
                arch(1.0, [10.8, 13.8]),
                glazed(0.4, 0.28),
            );
            all.truncate(count);
            all
        };
        let low = |long: f64| {
            let count = (long / 4.4).round().max(1.0) as usize;
            row(
                [0.8, long - 0.8],
                count,
                arch(1.0, [2.0, 5.2]),
                glazed(0.4, 0.28),
            )
        };
        for (k, w) in Wall::round(x, z).into_iter().enumerate() {
            let (a, b) = (low(w.long), windows(w.long));
            self.pierced_wall(
                w,
                [0.0, w.long],
                [-0.6, 9.4],
                if k == 0 { &[] } else { &a },
                BRICK,
            );
            self.pierced_wall(
                w,
                [0.0, w.long],
                [9.4, TOP],
                if k == 0 { &[] } else { &b },
                CREAM,
            );
            self.brackets(
                w,
                [0.3, w.long - 0.3],
                [TOP - 1.2, TOP - 0.5],
                0.34,
                0.75,
                light,
            );
            self.stop(w, [-0.5, TOP]);
        }
        self.mouldings(
            x,
            z,
            &[
                ([9.2, 9.6], 0.2),
                ([TOP - 0.5, TOP - 0.15], 0.45),
                ([TOP - 0.15, TOP], 0.6),
            ],
            light,
        );
        self.cuboid(
            [x[0] + 0.3, x[1] - 0.3],
            [TOP - 0.4, TOP],
            [z[0] + 0.3, z[1] - 0.3],
            light,
        );
        // The front of three tall windows, under the frieze and the great eaves.
        let (fx, fz) = ([103.4, 122.6], [9.9, 24.0]);
        const EAVES: f64 = 21.2;
        let [front, right, back, left] = Wall::round(fx, fz);
        let tall = Finish {
            leaf: Leaf::Casement,
            deep: 0.4,
            frame: 0.36,
            sill: true,
        };
        let three: Vec<_> = [6.5, 10.45, 14.4]
            .map(|u| (Hole::new(u, 1.12, [10.6, 15.4]), tall))
            .to_vec();
        self.pierced_wall(
            front,
            [5.2, front.long - 1.6],
            [TERRACE_M, 17.4],
            &three,
            CREAM,
        );
        for u in [[0.0, 5.2], [front.long - 1.6, front.long]] {
            self.oblong(
                front,
                u,
                [TERRACE_M, EAVES],
                0.0,
                self.dressed(Stone::PalaceRose),
            );
        }
        self.oblong(front, [5.2, front.long - 1.6], [17.4, EAVES], 0.0, stone);
        for w in [right, back, left] {
            self.oblong(
                w,
                [0.0, w.long],
                [TERRACE_M, EAVES],
                0.0,
                self.dressed(Stone::PalaceRose),
            );
        }
        for u in [5.4, 8.45, 12.4, front.long - 1.9] {
            self.lump(
                front,
                [u - 0.3, u + 0.3],
                [TERRACE_M, 17.4],
                [0.0, 0.18],
                light,
            );
        }
        self.frieze(front, [5.6, front.long - 2.0], [17.9, 19.5]);
        for y in [[17.4, 17.8], [19.6, 19.9]] {
            self.lump(front, [5.2, front.long - 1.6], y, [0.0, 0.22], light);
        }
        self.broad_roof(fx, [fz[0], fz[1]], EAVES, 2.6, 1.5);
        // What rises behind the eaves: the attic of the skylight and the clock.
        let (ax, az) = ([104.0, 124.4], [13.4, 36.0]);
        self.chamber(ax, az, [TOP - 0.4, 24.2], [&[], &[], &[], &[]], CREAM);
        self.mouldings(ax, az, &[([23.7, 24.2], 0.34), ([24.2, 24.4], 0.2)], light);
        self.mansard(ax, az, 24.3, 3.4, 7.0, Trim::Slate);
        let (cx, cz) = ([111.2, 116.4], [11.9, 14.6]);
        self.chamber(cx, cz, [21.4, 27.0], [&[], &[], &[], &[]], CREAM);
        self.mouldings(cx, cz, &[([26.2, 26.5], 0.2), ([27.0, 27.25], 0.18)], light);
        let c = [(cx[0] + cx[1]) / 2.0, cz[0] - 0.12];
        self.dial(c, 24.7, 0.95);
        for x in [cx[0], cx[1] - 0.7] {
            self.cuboid([x, x + 0.7], [27.2, 28.0], [cz[0], cz[1]], stone);
        }
        self.broad_roof([cx[0] + 1.3, cx[1] - 1.3], cz, 27.9, 0.4, 0.6);
        // The turret on the right, with a crown of its own.
        let (tx, tz) = ([120.0, 122.6], [10.6, 13.2]);
        self.chamber(tx, tz, [20.6, 24.6], [&[], &[], &[], &[]], ROSE);
        self.mouldings(tx, tz, &[([23.4, 23.8], 0.2), ([24.4, 24.8], 0.42)], light);
        self.chamber(
            [120.4, 122.2],
            [11.0, 12.8],
            [24.8, 26.4],
            [&[], &[], &[], &[]],
            CREAM,
        );
        self.capstone([121.3, 11.9], 26.4, 0.95, Stone::PalaceCarved);
    }

    /// People at work, in a band: figures that lean and stoop between two rules.
    fn frieze(&mut self, w: Wall, u: P2, y: P2) {
        let color = self.dressed(Stone::PalaceCarved);
        self.oblong(w, u, y, 0.06, color);
        if !self.near {
            return;
        }
        let tall = y[1] - y[0] - 0.12;
        let count = ((u[1] - u[0]) / 0.62) as usize;
        for k in 0..count {
            let luck = |n: u64| crate::geo::draw(77, k as u64 * 7 + n);
            let at = u[0] + (u[1] - u[0]) * (k as f64 + 0.3 + 0.4 * luck(1)) / count as f64;
            let lean = 0.5 * (luck(2) - 0.5);
            let h = tall * (0.72 + 0.26 * luck(3));
            let p = |du: f64, dy: f64, out: f64| w.at(at + du, y[0] + 0.05 + dy * h, out);
            self.bar(p(0.0, 0.0, 0.1), p(lean * 0.3, 0.48, 0.14), 0.10, color);
            self.bar(p(lean * 0.3, 0.48, 0.14), p(lean, 0.82, 0.16), 0.13, color);
            self.bar(p(lean, 0.84, 0.17), p(lean * 1.1, 1.0, 0.17), 0.085, color);
            let reach = if luck(4) > 0.5 { 0.42 } else { -0.42 };
            self.bar(
                p(lean, 0.74, 0.18),
                p(lean + reach, 0.55 + 0.5 * luck(5), 0.2),
                0.05,
                color,
            );
        }
    }

    /// The clock, whose hands go with the hour of the game.
    pub(super) fn dial(&mut self, c: P2, y: f64, r: f64) {
        let light = self.dressed(Stone::PalaceMoulding);
        let rim = |k: f64, r: f64, z: f64| {
            let (s, co) = (k * TAU / 20.0).sin_cos();
            [c[0] + r * co, y + r * s, c[1] + z]
        };
        for k in 0..20 {
            let (a, b) = (f64::from(k), f64::from(k + 1));
            let band = [
                rim(a, r, -0.05),
                rim(b, r, -0.05),
                rim(b, r * 1.22, -0.05),
                rim(a, r * 1.22, -0.05),
            ];
            self.face(Surface::Trim, &band, [0.0, 0.0, -1.0], light);
        }
        let clock = self.trim(Trim::Clock, 1);
        let v = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|p: P2| {
            self.vertex(
                [c[0] + p[0] * r, y + p[1] * r, c[1]],
                [0.0, 0.0, -1.0],
                [(p[0] + 1.0) / 2.0, (p[1] + 1.0) / 2.0],
                clock,
            )
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }

    /// The tall one: rose, then cream with a window, then a storey on brackets, a
    /// lantern under broad eaves and the crown.
    fn tall_tower(&mut self) {
        let light = self.dressed(Stone::PalaceMoulding);
        let (x, z) = ([103.3, 108.7], [9.5, 14.9]);
        let none: [&[(Hole, Finish)]; 4] = [&[], &[], &[], &[]];
        let wide = x[1] - x[0];
        let slits = row(
            [1.5, wide - 1.5],
            2,
            arch(0.32, [18.2, 19.6]),
            glazed(0.3, 0.12),
        );
        let door = [(
            Hole {
                u: wide / 2.0,
                ..arch(0.8, [TERRACE_M, 11.2])
            },
            glazed(0.3, 0.2),
        )];
        self.pierced_wall(
            Wall::round(x, z)[0],
            [0.0, wide],
            [TERRACE_M, 14.0],
            &door,
            ROSE,
        );
        self.pierced_wall(
            Wall::round(x, z)[0],
            [0.0, wide],
            [14.0, 22.2],
            &slits,
            ROSE,
        );
        for w in &Wall::round(x, z)[1..] {
            self.oblong(
                *w,
                [0.0, w.long],
                [TERRACE_M, 22.2],
                0.0,
                self.dressed(Stone::PalaceRose),
            );
        }
        let window = [(Hole::new(wide / 2.0, 0.62, [23.6, 26.0]), glazed(0.3, 0.2))];
        self.chamber(x, z, [22.2, 28.6], [&window[..]; 4], CREAM);
        self.mouldings(x, z, &[([22.0, 22.4], 0.24)], light);
        for w in Wall::round(x, z) {
            // A little roof and a balcony at each window.
            let m = w.long / 2.0;
            self.lump(w, [m - 1.0, m + 1.0], [23.2, 23.45], [0.0, 0.75], light);
            let c = |u: f64| w.at(u, 0.0, 0.68);
            let (a, b) = (c(m - 0.95), c(m + 0.95));
            self.balustrade([a[0], a[2]], [b[0], b[2]], 23.45);
            let clay = self.trim(Trim::Clay, 0);
            for s in [-1.0, 1.0] {
                let slope = [
                    w.at(m, 27.6, 0.0),
                    w.at(m + s * 1.3, 26.8, 0.0),
                    w.at(m + s * 1.3, 26.8, 0.9),
                    w.at(m, 27.6, 0.9),
                ];
                self.face(Surface::Trim, &slope, [0.0, 1.0, 0.0], clay);
            }
            self.plate(
                w,
                &[[m - 1.3, 26.8], [m + 1.3, 26.8], [m, 27.6]],
                0.88,
                light,
            );
            self.brackets(w, [0.15, w.long - 0.15], [28.6, 30.0], 0.42, 0.66, light);
        }
        let grow = |v: P2, by: f64| [v[0] - by, v[1] + by];
        self.chamber(x, z, [28.6, 30.0], none, ROSE);
        let (bx, bz) = (grow(x, 0.45), grow(z, 0.45));
        self.mouldings(x, z, &[([29.9, 30.3], 0.55)], light);
        self.chamber(bx, bz, [30.2, 32.6], none, ROSE);
        self.mouldings(bx, bz, &[([30.9, 31.1], 0.1), ([32.4, 32.7], 0.16)], light);
        if self.near {
            // Round shafts on the corners.
            for c in [
                [bx[0], bz[0]],
                [bx[1], bz[0]],
                [bx[1], bz[1]],
                [bx[0], bz[1]],
            ] {
                self.lathe(
                    c,
                    &[
                        [0.05, 28.9],
                        [0.42, 30.0],
                        [0.42, 32.7],
                        [0.55, 32.9],
                        [0.5, 33.4],
                        [0.0, 33.7],
                    ],
                    9,
                    light,
                );
            }
        }
        let (lx, lz) = (grow(x, -0.45), grow(z, -0.45));
        let arches = row(
            [0.7, wide - 1.6],
            1,
            arch(0.72, [33.2, 34.5]),
            glazed(0.35, 0.2),
        );
        self.chamber(lx, lz, [32.6, 36.4], [&arches[..]; 4], ROSE);
        for c in [
            [lx[0], lz[0]],
            [lx[1], lz[0]],
            [lx[1], lz[1]],
            [lx[0], lz[1]],
        ] {
            self.pillar(c, 0.34, [32.7, 36.3], light);
        }
        self.broad_roof(lx, lz, 36.4, 1.2, 1.1);
        let (cx, cz) = ([104.2, 107.8], [10.4, 14.0]);
        self.chamber(cx, cz, [36.6, 39.4], none, ROSE);
        self.mouldings(cx, cz, &[([37.6, 37.9], 0.14), ([39.2, 39.6], 0.3)], light);
        self.chamber([104.6, 107.4], [10.8, 13.6], [39.6, 40.5], none, CREAM);
        self.capstone([106.0, 12.2], 40.5, 1.35, Stone::PalaceCarved);
        let iron = self.trim(Trim::Metal, 0);
        self.bar([106.0, 43.6, 12.2], [106.0, 45.6, 12.2], 0.04, iron);
        // The pole of iron that a dragon holds, on the left.
        let pole = [101.2, 9.9];
        self.bar(
            [pole[0], 29.0, pole[1]],
            [pole[0], 48.6, pole[1]],
            0.07,
            iron,
        );
        for (y0, y1) in [(29.6, 31.4), (36.6, 38.6), (38.6, 38.6)] {
            self.bar([x[0], y0, z[0] + 0.4], [pole[0], y1, pole[1]], 0.05, iron);
        }
        if self.near {
            self.dragon([101.9, 31.6, 9.9], iron);
        }
    }

    /// It climbs the pole: a body in coils, two wings and a tail.
    fn dragon(&mut self, [x, y, z]: P3, iron: [u8; 4]) {
        let n = 16;
        let spine: Vec<P3> = (0..=n)
            .map(|k| {
                let t = f64::from(k) / f64::from(n);
                [
                    x - 0.35 + 0.55 * (t * 7.0).sin() * (1.0 - 0.4 * t),
                    y + 3.0 * t,
                    z + 0.15 * (t * 5.0).cos(),
                ]
            })
            .collect();
        for (k, p) in spine.windows(2).enumerate() {
            let t = k as f64 / f64::from(n);
            self.bar(p[0], p[1], 0.05 + 0.15 * (t * PI).sin(), iron);
        }
        let head = spine[n as usize];
        self.bar(head, [head[0] - 0.75, head[1] + 0.1, head[2]], 0.13, iron);
        let shoulder = spine[11];
        for s in [-1.0, 1.0] {
            let tip = [shoulder[0] + 1.1, shoulder[1] + 0.9, shoulder[2] + s * 0.7];
            for d in [0.0, 0.45, 0.9] {
                self.bar(shoulder, [tip[0], tip[1] - d, tip[2]], 0.045, iron);
            }
            self.bar(tip, [tip[0], tip[1] - 0.9, tip[2]], 0.035, iron);
        }
    }

    /// The house of brown brick on the right: a pier with a team of oxen on it, and
    /// a loggia of wood under tiles.
    fn east_house(&mut self) {
        let light = self.dressed(Stone::PalaceMoulding);
        let (x, z) = ([123.0, 129.4], [1.0, 16.2]);
        let small = row([0.8, 5.6], 1, arch(0.45, [4.4, 6.6]), glazed(0.3, 0.18));
        let side = row([1.0, 14.2], 3, arch(0.8, [3.0, 5.6]), glazed(0.3, 0.2));
        self.chamber(x, z, [-0.6, 13.6], [&small, &side, &[], &side], BRICK);
        self.mouldings(
            x,
            z,
            &[([-0.6, 0.9], 0.12), ([9.2, 9.5], 0.14), ([13.4, 13.8], 0.3)],
            light,
        );
        let (px, pz) = ([122.8, 129.6], [0.8, 8.0]);
        self.chamber(
            px,
            pz,
            [13.6, 17.0],
            [&[], &[], &[], &[]],
            [Stone::PalaceCarved, Stone::PalaceMoulding],
        );
        self.mouldings(
            px,
            pz,
            &[
                ([13.7, 14.2], 0.3),
                ([15.9, 16.3], 0.35),
                ([16.7, 17.1], 0.62),
            ],
            light,
        );
        for w in Wall::round(px, pz) {
            self.brackets(w, [0.3, w.long - 0.3], [14.4, 15.9], 0.3, 1.2, light);
        }
        self.oxen([126.2, 4.2], 17.1, light);
        // The lower half with its balcony.
        let (hx, hz) = ([129.4, 135.2], [2.6, 15.0]);
        let big = [
            (
                Hole {
                    u: 2.3,
                    ..arch(1.05, [2.2, 4.4])
                },
                glazed(0.35, 0.3),
            ),
            (
                Hole {
                    u: 4.9,
                    ..arch(0.36, [3.0, 4.7])
                },
                glazed(0.3, 0.12),
            ),
        ];
        let door = [(Hole::new(2.6, 0.62, [7.6, 9.9]), glazed(0.3, 0.26))];
        for (k, w) in Wall::round(hx, hz).into_iter().enumerate() {
            let (low, high): (&[_], &[_]) = match k {
                0 => (&big, &door),
                1 => (&side, &side),
                _ => (&[], &[]),
            };
            self.pierced_wall(w, [0.0, w.long], [-0.6, 7.0], low, BRICK);
            let raised: Vec<_> = high
                .iter()
                .map(|(h, f)| {
                    if h.y[0] < 7.0 {
                        (
                            Hole {
                                y: [h.y[0] + 5.0, h.y[1] + 4.6],
                                ..*h
                            },
                            *f,
                        )
                    } else {
                        (*h, *f)
                    }
                })
                .collect();
            self.pierced_wall(w, [0.0, w.long], [7.0, 12.0], &raised, BRICK);
            self.stop(w, [-0.5, 12.0]);
        }
        self.mouldings(hx, hz, &[([-0.6, 0.8], 0.12), ([6.8, 7.2], 0.2)], light);
        self.frieze(
            Wall::new([129.4, 2.5], [135.2, 2.5]),
            [0.6, 5.2],
            [10.4, 11.4],
        );
        let (bx, bz) = ([128.6, 138.0], [0.2, 15.0]);
        self.cuboid(bx, [6.7, 7.05], [bz[0], hz[0]], light);
        self.cuboid([hx[1], bx[1]], [6.7, 7.05], [hz[0], 12.0], light);
        for (a, b) in [
            ([bx[0], bz[0] + 0.1], [bx[1], bz[0] + 0.1]),
            ([bx[1] - 0.1, bz[0]], [bx[1] - 0.1, 12.0]),
        ] {
            self.balustrade(a, b, 7.05);
        }
        for c in [
            [128.8, 0.4],
            [131.9, 0.4],
            [134.9, 0.4],
            [137.8, 0.4],
            [137.8, 4.2],
            [137.8, 8.0],
            [137.8, 11.8],
        ] {
            self.cuboid(
                [c[0] - 0.16, c[0] + 0.16],
                [7.05, 11.9],
                [c[1] - 0.16, c[1] + 0.16],
                light,
            );
        }
        self.broad_roof([128.8, 137.8], [0.4, 14.6], 11.9, 1.5, 1.7);
    }

    /// Two oxen, the one who leads them and what they pull.
    fn oxen(&mut self, c: P2, y: f64, color: [u8; 4]) {
        if !self.near {
            self.cuboid(
                [c[0] - 2.2, c[0] + 2.2],
                [y, y + 2.6],
                [c[1] - 1.2, c[1] + 1.2],
                color,
            );
            return;
        }
        for s in [-0.75, 0.75] {
            let p = |x: f64, h: f64| [c[0] + x, y + h, c[1] + s];
            self.bar(p(-1.5, 1.45), p(1.1, 1.6), 0.42, color);
            self.bar(p(1.1, 1.7), p(1.9, 2.2), 0.28, color);
            self.bar(p(1.9, 2.25), p(2.45, 1.95), 0.19, color);
            for h in [-0.25, 0.25] {
                let horn = |x: f64, up: f64, k: f64| [c[0] + x, y + up, c[1] + s + h * k];
                self.bar(horn(1.95, 2.4, 0.6), horn(2.05, 2.85, 1.7), 0.045, color);
            }
            for x in [-1.35, -1.0, 0.75, 1.1] {
                self.bar(p(x, 0.0), p(x, 1.3), 0.12, color);
            }
        }
        self.statue([c[0] + 0.2, c[1] - 1.5], y, 2.3, color);
        self.statue([c[0] - 1.9, c[1] + 0.2], y + 0.8, 2.6, color);
        self.cuboid(
            [c[0] - 2.6, c[0] - 1.4],
            [y, y + 0.9],
            [c[1] - 0.9, c[1] + 0.9],
            color,
        );
    }

    /// The dome where butterflies live, in the garden of the cloister: glass between
    /// bars, in triangles.
    fn dome_of_butterflies(&mut self, lie: Lie) {
        let c = [102.4, 71.8];
        let ground = lie(c);
        const R: f64 = 8.4;
        const RINGS: usize = 5;
        let red = self.dressed(Stone::PalaceIron);
        let glass = self.trim(Trim::Glass, 0);
        let point = |ring: usize, k: usize, of: usize| -> P3 {
            // Three quarters of a ball.
            let down = 2.05 * ring as f64 / RINGS as f64;
            let turn = TAU * (k as f64 + 0.5 * (ring % 2) as f64) / of as f64;
            [
                c[0] + R * down.sin() * turn.cos(),
                ground + R * (0.46 + down.cos()),
                c[1] + R * down.sin() * turn.sin(),
            ]
        };
        const OF: usize = 12;
        let top = [c[0], ground + R * 1.46, c[1]];
        for ring in 1..=RINGS {
            for k in 0..OF {
                let (a, b) = (point(ring, k, OF), point(ring, k + 1, OF));
                let shift = ring % 2;
                let faces: Vec<[P3; 3]> = if ring == 1 {
                    vec![[a, b, top]]
                } else {
                    let up = |j: usize| point(ring - 1, (k + j) % OF, OF);
                    vec![
                        [a, b, up(shift + usize::from(shift == 0))],
                        [a, up(shift), up(shift + 1)],
                    ]
                };
                for f in &faces {
                    let m = [0, 1, 2].map(|i| (f[0][i] + f[1][i] + f[2][i]) / 3.0);
                    let out = [m[0] - c[0], m[1] - ground - R * 0.46, m[2] - c[1]];
                    self.face(Surface::Trim, f, out, glass);
                    if self.near {
                        self.bar(f[0], f[1], 0.09, red);
                        self.bar(f[0], f[2], 0.09, red);
                    }
                }
            }
        }
    }

    /// The way to the door, the basin at the foot of the west tower and the benches.
    fn forecourt(&mut self, lie: Lie) {
        if !self.near {
            return;
        }
        let red = self.dressed(Stone::PalaceBrick);
        let light = self.dressed(Stone::PalaceMoulding);
        let step = 3.0;
        for k in 0..13 {
            let z = [2.4 - step * f64::from(k + 1), 2.4 - step * f64::from(k)];
            let x = [107.4, 112.8];
            let c = |i: usize, j: usize| [x[i], lie([x[i], z[j]]) + 0.19, z[j]];
            self.face(
                Surface::Trim,
                &[c(0, 0), c(1, 0), c(1, 1), c(0, 1)],
                [0.0, 1.0, 0.0],
                red,
            );
        }
        // Half a ring of stone full of water.
        let c = [92.6, 5.4];
        let ground = lie([c[0], c[1] - 5.0]);
        let rim = |k: f64, r: f64| {
            let (s, co) = (PI * k / 14.0).sin_cos();
            [c[0] - r * co, c[1] - r * s]
        };
        let water = self.trim(Trim::Paint, 0);
        for k in 0..14 {
            let (a, b) = (f64::from(k), f64::from(k + 1));
            let (p, q) = (rim(a, 8.2), rim(b, 8.2));
            let (i, j) = (rim(a, 7.7), rim(b, 7.7));
            let at = |p: P2, y: f64| [p[0], ground + y, p[1]];
            self.face(
                Surface::Trim,
                &[at(i, 0.62), at(j, 0.62), at(q, 0.62), at(p, 0.62)],
                [0.0, 1.0, 0.0],
                light,
            );
            let out = [p[0] + q[0] - 2.0 * c[0], 0.0, p[1] + q[1] - 2.0 * c[1]];
            self.face(
                Surface::Trim,
                &[at(p, -0.4), at(q, -0.4), at(q, 0.62), at(p, 0.62)],
                out,
                light,
            );
            self.face(
                Surface::Trim,
                &[at(i, 0.3), at(j, 0.3), at(j, 0.62), at(i, 0.62)],
                out.map(|v| -v),
                light,
            );
            self.face(
                Surface::Trim,
                &[[c[0], ground + 0.45, c[1]], at(i, 0.45), at(j, 0.45)],
                [0.0, 1.0, 0.0],
                water,
            );
            let edge = Wall::new(p, q);
            self.stop(edge, [ground - 0.4, ground + 0.62]);
        }
        for x in [89.6, 95.8] {
            let c = [x, 1.4];
            let y = ground + 0.4;
            self.lathe(
                c,
                &[
                    [0.5, y],
                    [0.2, y + 0.5],
                    [0.16, y + 1.1],
                    [0.75, y + 1.35],
                    [0.8, y + 1.5],
                    [0.0, y + 1.42],
                ],
                14,
                light,
            );
        }
        // Along the avenue, a fence of iron painted red.
        let fence = [[139.4, -34.0], [139.4, 100.0]];
        let count = (dist(fence[0], fence[1]) / 6.0).ceil() as usize;
        let color = dressing::paint(
            self.landmark as u8,
            Trim::Metal,
            1,
            crate::buildings::Kind::Landmark,
        );
        let post = self.dressed(Stone::PalaceIron);
        for k in 0..count {
            let p =
                [k, k + 1].map(|k| crate::geo::lerp(fence[0], fence[1], k as f64 / count as f64));
            let y = p.map(lie);
            let long = dist(p[0], p[1]);
            let v = [(0, 0.0, 0.1), (1, long, 0.1), (1, long, 2.0), (0, 0.0, 2.0)].map(
                |(i, u, h): (usize, f64, f64)| {
                    self.vertex(
                        [p[i][0], y[i] + 0.15 + h, p[i][1]],
                        [1.0, 0.0, 0.0],
                        [u, h],
                        color,
                    )
                },
            );
            for t in quad(v) {
                self.block.draw(Surface::Bars, t);
                self.block.collide(Surface::Facade, t);
            }
            self.cuboid(
                [p[0][0] - 0.07, p[0][0] + 0.07],
                [y[0] - 0.2, y[0] + 2.4],
                [p[0][1] - 0.07, p[0][1] + 0.07],
                post,
            );
        }
    }
}
