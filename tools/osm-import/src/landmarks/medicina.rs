//! The two sister buildings of the Faculdade de Medicina, of 1931 on the Avenida Doutor
//! Arnaldo: pale stone after the English colleges, a porch under a square tower with a
//! clock and three storeys of windows in long wings. In the frame of the building;
//! heights were measured on a photo (docs/vila-madalena.md).

use std::f64::consts::PI;

use super::Model;
use super::industrias::{arch, row};
use super::masonry::{Finish, Hole, Leaf, Stone, Wall};
use crate::dressing::Trim;
use crate::geo::P2;
use crate::terrain::Terrain;

const RENDER: [Stone; 2] = [Stone::MedicinaPale, Stone::MedicinaCut];
/// Half of the block of the entrance, of its tower and of its porch.
const BLOCK: f64 = 7.45;
const TOWER: f64 = 5.3;
const PORCH: f64 = 3.65;
/// Where the walls of each end.
const WINGS: f64 = 13.6;
const SHOULDERS: f64 = 14.5;
const PORCH_TOP: f64 = 15.6;
const TOP: f64 = 20.5;
/// The floor of the door over the ground before it.
const FLOOR: f64 = 0.95;

/// What tells one from the other: the middle of the entrance, where its face, the long
/// wing and the wing behind lie.
struct Plan {
    middle: f64,
    face: f64,
    wing: P2,
    rear: [P2; 2],
}

fn pane(leaf: Leaf, sill: bool) -> Finish {
    Finish {
        leaf,
        deep: 0.32,
        frame: 0.16,
        sill,
    }
}

impl Model<'_> {
    pub(super) fn medicina(&mut self, terrain: &Terrain) {
        let [wide, long] = self.f.size;
        let plan = if long > 75.0 {
            Plan {
                middle: 30.9,
                face: 1.9,
                wing: [34.0, 48.1],
                rear: [[23.5, 37.7], [48.1, 89.0]],
            }
        } else {
            Plan {
                middle: 35.0,
                face: 2.3,
                wing: [34.6, 48.2],
                rear: [[28.0, 41.4], [48.2, 61.7]],
            }
        };
        let (f, foot) = (self.f, self.f.y);
        let lie = move |x: f64, z: f64| terrain.height(f.plan(x, z)) - foot;
        self.f.y += lie(plan.middle, -2.5);
        let ground = lie(plan.middle, -2.5);
        let low = (0..=5)
            .flat_map(|i| (0..=8).map(move |k| [f64::from(i) / 5.0, f64::from(k) / 8.0]))
            .map(|p| lie(p[0] * wide, p[1] * long) - ground)
            .fold(0.0, f64::min);
        let deep = low - 0.6;
        self.medicina_wings(&plan, wide, deep);
        self.medicina_block(&plan, deep);
        self.medicina_porch(&plan, deep);
        self.medicina_tower(&plan);
        let bust = [plan.middle, -13.0];
        self.bust(bust, lie(bust[0], bust[1]) - ground);
    }

    /// The long wing across and the one behind: three storeys of plain windows.
    fn medicina_wings(&mut self, plan: &Plan, wide: f64, deep: f64) {
        let light = self.dressed(Stone::MedicinaCut);
        let roof = self.dressed(Stone::Plinth);
        let across = [[0.0, wide], plan.wing];
        for [x, z] in [across, plan.rear] {
            let (w, d) = (x[1] - x[0], z[1] - z[0]);
            for (y, at, tall) in [
                ([deep, 5.9], 2.2, 2.4),
                ([5.9, 10.2], 6.9, 2.4),
                ([10.2, WINGS], 10.9, 1.7),
            ] {
                let hole = Hole::new(0.0, 0.72, [at, at + tall]);
                let holes = |long: f64| {
                    let count = (long / 3.1).round().max(1.0) as usize;
                    row([0.7, long - 0.7], count, hole, pane(Leaf::Barred, true))
                };
                let (front, side) = (holes(w), holes(d));
                self.chamber(x, z, y, [&front, &side, &front, &side], RENDER);
            }
            self.mouldings(
                x,
                z,
                &[
                    ([0.7, 0.95], 0.12),
                    ([5.9, 6.12], 0.14),
                    ([10.2, 10.4], 0.12),
                    ([12.95, 13.2], 0.34),
                    ([WINGS, WINGS + 0.25], 0.1),
                ],
                light,
            );
            self.flat(x, z, WINGS + 0.04, 1.0, roof);
        }
    }

    /// The block of the entrance, up to the shoulders of the tower.
    fn medicina_block(&mut self, plan: &Plan, deep: f64) {
        let light = self.dressed(Stone::MedicinaCut);
        let (x, z) = (
            [plan.middle - BLOCK, plan.middle + BLOCK],
            [plan.face, plan.wing[0]],
        );
        let long = z[1] - z[0];
        for (y, hole, leaf) in [
            ([deep, 5.9], Hole::new(0.0, 0.86, [1.95, 4.5]), Leaf::Barred),
            (
                [5.9, 10.2],
                Hole::new(0.0, 0.86, [6.75, 8.6]).arched(0.62),
                Leaf::Casement,
            ),
            (
                [10.2, SHOULDERS],
                Hole::new(0.0, 0.74, [11.0, 12.5]),
                Leaf::Barred,
            ),
        ] {
            let front: Vec<_> = [BLOCK - 5.45, BLOCK + 5.45]
                .map(|u| (Hole { u, ..hole }, pane(leaf, true)))
                .to_vec();
            let count = (long / 3.3).round() as usize;
            let flank = row([1.0, long - 0.6], count, hole, pane(leaf, true));
            self.chamber(x, z, y, [&front, &flank, &[], &flank], RENDER);
        }
        self.mouldings(
            x,
            z,
            &[
                ([0.7, 0.95], 0.14),
                ([6.3, 6.6], 0.2),
                ([10.15, 10.4], 0.16),
                ([13.5, 13.8], 0.34),
                ([SHOULDERS, SHOULDERS + 0.25], 0.12),
            ],
            light,
        );
        let roof = self.dressed(Stone::Plinth);
        self.flat(x, z, SHOULDERS + 0.04, 1.0, roof);
    }

    /// Steps, the door under a flat pointed arch, a band of tracery and three windows.
    fn medicina_porch(&mut self, plan: &Plan, deep: f64) {
        let light = self.dressed(Stone::MedicinaCut);
        let pale = self.dressed(Stone::MedicinaPale);
        let x = [plan.middle - PORCH, plan.middle + PORCH];
        let z = [0.0, plan.face + 0.2];
        let w = Wall::new([x[0], z[0]], [x[1], z[0]]);
        let u = PORCH;
        let door = Hole::new(u, 1.8, [FLOOR, 4.6]).arched(1.0);
        let iron = Finish {
            leaf: Leaf::Iron,
            deep: 0.8,
            frame: 0.0,
            sill: false,
        };
        self.pierced_wall(w, [0.0, w.long], [deep, 6.4], &[(door, iron)], RENDER);
        let glass = pane(Leaf::Casement, false).bare();
        let three: Vec<_> = [-1.15, 0.0, 1.15]
            .map(|v| {
                (
                    Hole {
                        u: u + v,
                        ..arch(0.46, [7.3, 8.75])
                    },
                    glass,
                )
            })
            .to_vec();
        self.pierced_wall(w, [0.0, w.long], [6.4, 10.2], &three, RENDER);
        let tall: Vec<_> = [-1.1, 0.0, 1.1]
            .map(|v| (Hole::new(u + v, 0.5, [11.35, 13.6]), glass))
            .to_vec();
        self.pierced_wall(w, [0.0, w.long], [10.2, PORCH_TOP], &tall, RENDER);
        for side in [
            Wall::new([x[1], z[0]], [x[1], z[1]]),
            Wall::new([x[0], z[1]], [x[0], z[0]]),
        ] {
            self.oblong(side, [0.0, side.long], [deep, PORCH_TOP], 0.0, pale);
            self.stop(side, [deep, PORCH_TOP]);
        }
        self.stop(w, [deep, PORCH_TOP]);
        let behind = Wall::new([x[1], z[1]], [x[0], z[1]]);
        self.oblong(
            behind,
            [0.0, behind.long],
            [SHOULDERS, PORCH_TOP],
            0.0,
            pale,
        );
        self.flat(x, z, PORCH_TOP - 0.05, 1.0, self.dressed(Stone::Plinth));
        for (y, out) in [
            ([6.4, 6.7], 0.24),
            ([10.0, 10.25], 0.16),
            ([14.6, 14.9], 0.3),
            ([PORCH_TOP - 0.2, PORCH_TOP], 0.12),
        ] {
            self.lump(w, [-0.1, w.long + 0.1], y, [0.0, out], light);
        }
        if !self.near {
            return;
        }
        self.archivolt(w, door, [0.0, 0.34], 0.14, light);
        for v in [-1.15, 0.0, 1.15] {
            let hole = Hole {
                u: u + v,
                ..arch(0.46, [7.3, 8.75])
            };
            self.archivolt(w, hole, [0.0, 0.12], 0.08, light);
        }
        // Foils in a row between two storeys, and the flat gables beside them.
        for k in 0..6 {
            let c = u - 1.5 + 0.6 * f64::from(k);
            let hole = Hole {
                u: c,
                half: 0.2,
                y: [10.55, 10.75],
                rise: 0.22,
            };
            self.archivolt(w, hole, [0.0, 0.07], 0.06, light);
        }
        for s in [-1.0, 1.0] {
            let c = u + s * 2.75;
            let gable = [[c - 0.5, 6.9], [c + 0.5, 6.9], [c, 7.9]];
            self.plate(w, &gable, 0.14, light);
            self.lump(w, [c - 0.5, c + 0.5], [6.7, 6.95], [0.0, 0.2], light);
            // The lanterns by the door.
            let lead = self.dressed(Stone::Lead);
            let l = w.at(u + s * 2.75, 0.0, 0.32);
            let (cx, cz) = (l[0], l[2]);
            self.cuboid(
                [cx - 0.17, cx + 0.17],
                [4.3, 5.1],
                [cz - 0.17, cz + 0.17],
                lead,
            );
            self.lathe([cx, cz], &[[0.24, 5.1], [0.0, 5.55]], 6, lead);
            self.bar([cx, 5.0, cz], [cx, 5.0, 0.0], 0.04, lead);
        }
        let step = self.dressed(Stone::RosyGranite);
        for k in 0..6 {
            let (k, half) = (f64::from(k), 3.4);
            let y = FLOOR - 0.16 * k;
            let out = 0.5 + 0.34 * k;
            let x = [plan.middle - half, plan.middle + half];
            self.cuboid(
                x,
                [deep, y],
                [-out - 0.34, if k < 1.0 { 0.0 } else { -out }],
                step,
            );
        }
        for s in [-1.0, 1.0] {
            let x = plan.middle + s * 3.5;
            let iron = self.dressed(Stone::Lead);
            self.bar([x, 1.85, -0.2], [x, 0.95, -2.5], 0.035, iron);
            for (y, z) in [([0.7, 1.85], -0.2), ([-0.1, 0.95], -2.5)] {
                self.bar([x, y[0], z], [x, y[1], z], 0.035, iron);
            }
        }
    }

    /// Over the porch: a great arch with tracery, a clock and a parapet.
    fn medicina_tower(&mut self, plan: &Plan) {
        let light = self.dressed(Stone::MedicinaCut);
        let x = [plan.middle - TOWER, plan.middle + TOWER];
        let z = [plan.face + 1.4, plan.face + 11.4];
        let glass = pane(Leaf::Casement, false).bare();
        let mut front: Vec<_> = [-3.8, 3.8]
            .map(|v| {
                (
                    Hole::new(TOWER + v, 0.58, [15.1, 16.5]).arched(0.45),
                    pane(Leaf::Casement, true),
                )
            })
            .to_vec();
        front.insert(
            1,
            (
                Hole {
                    u: TOWER,
                    half: 1.25,
                    y: [15.5, 16.0],
                    rise: 1.0,
                },
                glass,
            ),
        );
        let side = [2.4, 5.0, 7.6]
            .map(|u| {
                (
                    Hole::new(u, 0.58, [15.1, 16.5]).arched(0.45),
                    pane(Leaf::Casement, true),
                )
            })
            .to_vec();
        self.chamber(
            x,
            z,
            [SHOULDERS, 19.2],
            [&front, &side, &side, &side],
            RENDER,
        );
        self.mouldings(x, z, &[([17.75, 17.95], 0.16), ([19.0, 19.25], 0.3)], light);
        self.cuboid(x, [19.2, 19.85], z, self.dressed(Stone::MedicinaPale));
        let w = Wall::new([x[0], z[0]], [x[1], z[0]]);
        for wall in Wall::round(x, z) {
            for v in [0.0, wall.long - 2.4] {
                self.lump(wall, [v, v + 2.4], [19.85, TOP], [-0.35, 0.0], light);
                self.back(wall, [v, v + 2.4], [19.85, TOP], -0.35, light);
            }
            let m = wall.long / 2.0;
            self.lump(
                wall,
                [m - 1.3, m + 1.3],
                [19.85, 20.25],
                [-0.35, 0.0],
                light,
            );
            self.back(wall, [m - 1.3, m + 1.3], [19.85, 20.25], -0.35, light);
        }
        self.dial([plan.middle, z[0] - 0.12], 18.45, 0.42);
        if self.near {
            for (r, off) in [(1.25, [0.0, 0.2]), (1.7, [0.0, 0.16])] {
                let hood = Hole {
                    u: TOWER,
                    half: r,
                    y: [15.5, 16.0],
                    rise: r * 0.8,
                };
                self.archivolt(w, hood, off, 0.14, light);
            }
            // Mullions of the great window.
            for v in [-0.62, 0.0, 0.62] {
                self.bar(
                    w.at(TOWER + v, 15.5, -0.24),
                    w.at(TOWER + v, 16.8, -0.24),
                    0.05,
                    light,
                );
            }
        }
        let iron = self.dressed(Stone::Lead);
        let at = |y: f64| [plan.middle - 1.2, y, z[0] + 4.0];
        self.bar(at(19.8), at(26.0), 0.05, iron);
    }

    /// Doctor Arnaldo in bronze, on a pier of brown granite.
    fn bust(&mut self, c: P2, foot: f64) {
        let granite = self.dressed(Stone::RosyGranite);
        let around = |r: f64| ([c[0] - r, c[0] + r], [c[1] - r, c[1] + r]);
        for (r, y) in [
            (1.5, [-0.4, 0.18]),
            (0.72, [0.18, 0.55]),
            (0.46, [0.55, 2.5]),
            (0.56, [2.5, 2.72]),
        ] {
            let (x, z) = around(r);
            self.cuboid(x, [foot + y[0], foot + y[1]], z, granite);
        }
        let bronze = self.trim(Trim::Copper, 0);
        let y = foot + 2.72;
        let head: Vec<P2> = (0..=6)
            .map(|k| {
                let (s, co) = (f64::from(k) * PI / 6.0 - PI / 2.0).sin_cos();
                [0.18 * co, y + 0.93 + 0.24 * s]
            })
            .collect();
        let sides = if self.near { 10 } else { 5 };
        let chest = [
            [0.26, y],
            [0.40, y + 0.12],
            [0.42, y + 0.34],
            [0.33, y + 0.48],
            [0.14, y + 0.58],
            [0.11, y + 0.74],
        ];
        self.lathe(c, &chest, sides, bronze);
        self.lathe(c, &head, sides, bronze);
    }
}
