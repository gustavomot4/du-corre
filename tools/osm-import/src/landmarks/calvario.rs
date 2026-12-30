//! Igreja do Calvário, of 1926 over Praça Benedito Calixto: a white front with brown
//! capitals, a gable with scrolls between four saints, and a square belfry behind its
//! right side. In the frame of the building; heights were measured on photos
//! (docs/vila-madalena.md). The panels over the doors are of an artist: here they are
//! plain ones, with a cross.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::Model;
use super::industrias::{arch, bays, row};
use super::masonry::{Finish, Hole, Leaf, Stone, Wall};
use crate::dressing::Trim;
use crate::geo::P2;
use crate::terrain::Terrain;

const RENDER: [Stone; 2] = [Stone::CalvarioCream, Stone::CalvarioWhite];
/// The front between its wings, and the walls behind it.
const FRONT: P2 = [8.4, 42.4];
const MIDDLE: f64 = 25.4;
const DEEP: f64 = 44.3;
/// The great cornice, with the saints on it.
const CORNICE: f64 = 12.3;
/// The high nave and its ridge.
const NAVE: P2 = [17.0, 33.8];
const EAVES: f64 = 17.6;
/// From the middle of the front to the pilasters of each side.
const PILASTERS: [f64; 4] = [3.2, 6.0, 12.9, 15.5];
const SIDE_DOOR: f64 = 9.45;
/// The belfry: its place, and how high each piece of it goes.
const BELFRY: [P2; 2] = [[35.0, 42.2], [13.5, 20.7]];
/// The terrace of the doors, and how far the steps go before it.
const TERRACE_M: f64 = 5.4;
const STEP: P2 = [0.32, 0.16];

fn dark(deep: f64) -> Finish {
    Finish {
        leaf: Leaf::Louvres,
        deep,
        frame: 0.0,
        sill: false,
    }
}

fn blind(deep: f64) -> Finish {
    Finish {
        leaf: Leaf::Open,
        deep: deep.max(1.01),
        frame: 0.0,
        sill: false,
    }
}

impl Model<'_> {
    pub(super) fn calvario(&mut self, terrain: &Terrain) {
        let (f, foot) = (self.f, self.f.y);
        let lie = move |x: f64, z: f64| {
            let p = f.plan(x, z);
            terrain.height(p) - foot
        };
        // The floor clears the ground all along the doors, two steps over it.
        let along = (0..=8).map(|k| FRONT[0] + (FRONT[1] - FRONT[0]) * f64::from(k) / 8.0);
        let high = along.map(|x| lie(x, -0.5)).fold(f64::MIN, f64::max);
        let floor = high + 0.45;
        let low = (0..=6)
            .flat_map(|i| (0..=10).map(move |k| [f64::from(i) * 7.3, f64::from(k) * 6.7]))
            .map(|p| lie(p[0], p[1]))
            .fold(0.0, f64::min);
        self.f.y += floor;
        let deep = low - floor - 0.6;
        self.calvario_front(deep);
        self.calvario_gable();
        self.calvario_body(deep);
        self.calvario_belfry(deep);
        let ground = move |x: f64, z: f64| lie(x, z) - floor;
        self.calvario_terrace(&ground);
    }

    fn calvario_front(&mut self, deep: f64) {
        let white = self.dressed(Stone::CalvarioWhite);
        let brown = self.dressed(Stone::CalvarioBrown);
        let foot = self.dressed(Stone::CalvarioFoot);
        let w = Wall::new([FRONT[0], 0.0], [FRONT[1], 0.0]);
        let half = MIDDLE - FRONT[0];
        let wood = Finish {
            leaf: Leaf::Wood,
            deep: 0.55,
            frame: 0.0,
            sill: false,
        };
        let mut holes = vec![(Hole::new(half, 1.7, [0.0, 4.75]), wood)];
        for side in [-1.0, 1.0] {
            holes.push((
                Hole::new(half + side * SIDE_DOOR, 1.32, [0.0, 3.35]),
                Finish {
                    leaf: Leaf::Open,
                    deep: 0.6,
                    ..wood
                },
            ));
            for v in [4.6, 14.2] {
                let niche = arch(0.42, [1.75, 4.0]);
                holes.push((
                    Hole {
                        u: half + side * v,
                        ..niche
                    },
                    blind(1.01),
                ));
            }
        }
        holes.sort_by(|a, b| a.0.u.total_cmp(&b.0.u));
        self.pierced_wall(w, [0.0, w.long], [deep, CORNICE], &holes, RENDER);
        self.stop(w, [deep, CORNICE]);
        if self.near {
            // The bottom of the niches, not so deep as a door.
            let back = Wall::new([FRONT[0], 0.28], [FRONT[1], 0.28]);
            let cream = self.dressed(Stone::CalvarioCream);
            for side in [-1.0, 1.0] {
                for v in [4.6, 14.2] {
                    let u = half + side * v;
                    self.oblong(back, [u - 0.5, u + 0.5], [1.7, 4.6], 0.0, cream);
                    let niche = Hole {
                        u,
                        ..arch(0.42, [1.75, 4.0])
                    };
                    self.archivolt(w, niche, [0.0, 0.14], 0.08, white);
                }
            }
            // The doors in brown stone, each under a low round pediment.
            for (v, r, tall) in [
                (-SIDE_DOOR, 1.32, 3.35),
                (0.0, 1.7, 4.75),
                (SIDE_DOOR, 1.32, 3.35),
            ] {
                let u = half + v;
                for s in [-1.0, 1.0] {
                    let mut ends = [u + s * r, u + s * (r + 0.3)];
                    ends.sort_by(f64::total_cmp);
                    self.lump(w, ends, [0.0, tall + 0.3], [0.0, 0.1], brown);
                }
                self.lump(w, [u - r, u + r], [tall, tall + 0.3], [0.0, 0.1], brown);
                let y = tall + 0.55;
                self.lump(
                    w,
                    [u - r - 0.4, u + r + 0.4],
                    [y, y + 0.16],
                    [0.0, 0.3],
                    white,
                );
                let fan: Vec<P2> = (0..=10)
                    .map(|k| {
                        let (s, c) = (f64::from(k) * PI / 10.0).sin_cos();
                        [u + (r + 0.25) * c, y + 0.16 + 0.72 * s]
                    })
                    .collect();
                self.plate(w, &fan, 0.10, self.dressed(Stone::CalvarioCream));
                let hood = Hole {
                    u,
                    half: r + 0.05,
                    y: [y + 0.16, y + 0.16],
                    rise: 0.6,
                };
                self.archivolt(w, hood, [0.0, 0.24], 0.28, white);
            }
            for side in [-1.0, 1.0] {
                self.panel_with_cross(w, [half + side * SIDE_DOOR, 6.5], [1.5, 0.78]);
                self.panel_with_cross(w, [half + side * 4.6, 6.5], [0.55, 0.78]);
                self.panel_with_cross(w, [half + side * 14.2, 6.5], [0.55, 0.78]);
            }
        }
        // The brown foot, broken by the doors.
        for (a, b) in [
            (0.0, half - SIDE_DOOR - 1.65),
            (half - SIDE_DOOR + 1.65, half - 2.05),
            (half + 2.05, half + SIDE_DOOR - 1.65),
            (half + SIDE_DOOR + 1.65, w.long),
        ] {
            self.lump(w, [a, b], [deep, 1.25], [0.0, 0.07], foot);
        }
        for side in [-1.0, 1.0] {
            for v in PILASTERS {
                let u = half + side * v;
                let mut on = |r: f64, y: P2, out: f64, color: [u8; 4]| {
                    self.lump(w, [u - r, u + r], y, [0.0, out], color);
                };
                on(0.86, [deep, 1.35], 0.44, foot);
                on(0.78, [1.35, 1.62], 0.38, foot);
                on(0.64, [1.62, 8.1], 0.28, white);
                self.leafed_head(w.at(u, 0.0, 0.05), 0.52, [8.05, 9.3], brown);
            }
            for pair in [[3.2, 6.0], [12.9, 15.5]] {
                if self.near {
                    let u = [half + side * pair[0], half + side * pair[1]];
                    self.swag(w, u, 8.9, brown);
                }
            }
        }
        let rows = [
            ([9.3, 9.55], 0.34),
            ([9.55, 9.8], 0.42),
            ([10.75, 10.95], 0.42),
            ([10.95, 11.2], 0.66),
            ([11.2, 11.38], 0.78),
        ];
        self.lump(
            w,
            [0.0, w.long],
            [9.3, 11.0],
            [0.0, 0.3],
            self.dressed(RENDER[0]),
        );
        for (y, out) in rows {
            self.lump(w, [-0.2, w.long + 0.2], y, [0.0, out], white);
        }
        self.brackets(w, [0.3, w.long - 0.3], [10.62, 10.8], 0.46, 0.44, white);
        self.lump(w, [0.0, w.long], [11.38, CORNICE], [-0.6, 0.12], white);
        self.back(w, [0.0, w.long], [11.38, CORNICE], -0.6, white);
        // The balustrade on both sides of the gable, and the saints over their pairs.
        let saint = self.dressed(Stone::MatrizSaint);
        for side in [-1.0, 1.0] {
            for v in [12.9, 15.5] {
                let x = MIDDLE + side * v;
                self.cuboid([x - 0.62, x + 0.62], [CORNICE, 13.35], [-0.2, 1.0], white);
                self.cuboid([x - 0.74, x + 0.74], [13.35, 13.55], [-0.32, 1.12], white);
                self.statue([x, 0.4], 13.55, 2.35, saint);
            }
            let ends = [MIDDLE + side * 13.5, MIDDLE + side * 14.9];
            let (a, b) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
            self.balustrade([a, 0.2], [b, 0.2], CORNICE);
        }
    }

    /// A brown plate with a cross and two that kneel by it, as plain shapes.
    fn panel_with_cross(&mut self, w: Wall, c: P2, half: P2) {
        let brown = self.dressed(Stone::CalvarioBrown);
        let light = self.dressed(Stone::CalvarioWhite);
        let (u, y) = (
            [c[0] - half[0], c[0] + half[0]],
            [c[1] - half[1], c[1] + half[1]],
        );
        self.lump(w, u, y, [0.0, 0.07], brown);
        let inner = [[u[0] + 0.12, u[1] - 0.12], [y[0] + 0.12, y[1] - 0.12]];
        self.oblong(w, inner[0], inner[1], 0.08, light);
        self.oblong(w, [c[0] - 0.05, c[0] + 0.05], inner[1], 0.09, brown);
        let arm = (half[0] * 0.5).min(0.36);
        let bar = [c[1] + 0.24, c[1] + 0.34];
        self.oblong(w, [c[0] - arm, c[0] + arm], bar, 0.09, brown);
    }

    /// A garland between two capitals.
    fn swag(&mut self, w: Wall, u: P2, y: f64, color: [u8; 4]) {
        let (a, b) = (u[0].min(u[1]) + 0.7, u[0].max(u[1]) - 0.7);
        let at = |k: f64| {
            let fall = 1.0 - (2.0 * k - 1.0).powi(2);
            w.at(a + (b - a) * k, y - 0.42 * fall, 0.1)
        };
        for k in 0..6 {
            let k = f64::from(k);
            self.bar(at(k / 6.0), at((k + 1.0) / 6.0), 0.09, color);
        }
    }

    /// The upper storey in the middle, its pediment and the scrolls beside it.
    fn calvario_gable(&mut self) {
        let white = self.dressed(Stone::CalvarioWhite);
        let cream = self.dressed(Stone::CalvarioCream);
        let brown = self.dressed(Stone::CalvarioBrown);
        let (face, back) = (0.25, 1.5);
        let half = 7.2;
        let x = [MIDDLE - half, MIDDLE + half];
        let w = Wall::new([x[0], face], [x[1], face]);
        let window = Hole {
            u: half,
            ..arch(1.05, [13.4, 15.5])
        };
        let glass = Finish {
            leaf: Leaf::Stained,
            deep: 0.4,
            frame: 0.24,
            sill: true,
        };
        self.pierced_wall(
            w,
            [0.0, w.long],
            [CORNICE, 19.0],
            &[(window, glass)],
            RENDER,
        );
        let turned = Wall::new([x[1], back], [x[0], back]);
        self.oblong(turned, [0.0, turned.long], [CORNICE, 19.0], 0.0, cream);
        for (w, long) in [
            (Wall::new([x[1], face], [x[1], back]), back - face),
            (Wall::new([x[0], back], [x[0], face]), back - face),
        ] {
            self.oblong(w, [0.0, long], [CORNICE, 19.0], 0.0, cream);
        }
        for side in [-1.0, 1.0] {
            for v in [3.2, 6.0] {
                let u = half + side * v;
                self.lump(w, [u - 0.62, u + 0.62], [CORNICE, 13.3], [0.0, 0.3], white);
                self.lump(w, [u - 0.48, u + 0.48], [13.3, 17.0], [0.0, 0.2], white);
                self.leafed_head(w.at(u, 0.0, 0.04), 0.38, [16.95, 17.8], brown);
            }
            if self.near {
                let u = [half + side * 3.2, half + side * 6.0];
                self.swag(w, u, 17.5, brown);
                let niche = Hole {
                    u: half + side * 4.6,
                    ..arch(0.38, [13.9, 16.0])
                };
                self.archivolt(w, niche, [0.0, 0.12], 0.08, white);
            }
        }
        for (y, out) in [
            ([17.8, 18.05], 0.26),
            ([18.55, 18.8], 0.34),
            ([18.8, 19.05], 0.62),
        ] {
            self.lump(w, [-0.2, w.long + 0.2], y, [0.0, out], white);
        }
        self.brackets(w, [0.2, w.long - 0.2], [18.38, 18.58], 0.36, 0.42, white);
        // The pediment, its raking cornices and the shield of the order, left bare.
        let (low, high, wide) = (19.05, 22.9, half + 0.55);
        let peak = [half, high];
        let ends = [[half - wide, low], [half + wide, low]];
        self.plate(w, &[ends[0], ends[1], peak], 0.02, cream);
        self.plate(turned, &[ends[0], ends[1], peak], 0.0, cream);
        for side in [-1.0, 1.0] {
            let edge = [half + side * wide, low];
            let quad = |out: [f64; 2], lift: P2| {
                [
                    w.at(edge[0], edge[1] + lift[0], out[0]),
                    w.at(peak[0], peak[1] + lift[0], out[0]),
                    w.at(peak[0], peak[1] + lift[1], out[1]),
                    w.at(edge[0], edge[1] + lift[1], out[1]),
                ]
            };
            self.face(
                Surface::Trim,
                &quad([0.6, 0.6], [0.0, 0.45]),
                [0.0, 0.0, -1.0],
                white,
            );
            self.face(
                Surface::Trim,
                &quad([0.6, -1.4], [0.45, 0.45]),
                [side, 2.0, 0.0],
                white,
            );
            self.face(
                Surface::Trim,
                &quad([0.02, 0.6], [0.0, 0.0]),
                [-side, -2.0, 0.0],
                white,
            );
            self.pine_cone([MIDDLE + side * 6.3, 0.5], 20.1, 1.7, white);
        }
        if self.near {
            let shield = Hole {
                u: half,
                half: 0.62,
                y: [20.6, 20.6],
                rise: 0.75,
            };
            self.archivolt(w, shield, [0.0, 0.2], 0.12, brown);
            let mut leaf = |u: P2, y: P2| {
                self.bar(w.at(u[0], y[0], 0.08), w.at(u[1], y[1], 0.08), 0.07, brown)
            };
            for s in [-1.0, 1.0] {
                leaf([half + s * 0.9, half + s * 3.4], [20.0, 19.65]);
                leaf([half + s * 1.6, half + s * 2.1], [19.9, 20.5]);
                leaf([half + s * 2.4, half + s * 2.8], [19.8, 20.2]);
            }
            leaf([half, half], [20.2, 21.3]);
            leaf([half - 0.3, half + 0.3], [21.0, 21.0]);
        }
        self.cuboid(
            [MIDDLE - 0.5, MIDDLE + 0.5],
            [22.9, 24.0],
            [0.0, 1.0],
            white,
        );
        let at = |x: f64, y: f64| [MIDDLE + x, y, 0.5];
        self.bar(at(0.0, 24.0), at(0.0, 26.9), 0.13, white);
        self.bar(at(-0.85, 25.9), at(0.85, 25.9), 0.13, white);
        // The scrolls: a quarter of a wave from the shoulders of the storey down to the
        // balustrade, that ends in a curl.
        let steps = if self.near { 10 } else { 4 };
        for side in [-1.0, 1.0] {
            let at = |k: i32| {
                let t = f64::from(k) / f64::from(steps);
                let (s, c) = (t * PI / 2.0).sin_cos();
                [half + side * (7.2 + 4.6 * (1.0 - c)), 17.6 - 3.7 * s]
            };
            for k in 0..steps {
                let (a, b) = (at(k), at(k + 1));
                let piece = [[a[0], CORNICE], [b[0], CORNICE], b, a];
                let far = piece.map(|p| [w.long - p[0], p[1]]);
                self.plate(w, &piece, 0.0, cream);
                self.plate(turned, &far, 0.0, cream);
                let band = |out: P2, low: f64| {
                    [
                        w.at(a[0], a[1] - low, out[0]),
                        w.at(b[0], b[1] - low, out[0]),
                        w.at(b[0], b[1], out[1]),
                        w.at(a[0], a[1], out[1]),
                    ]
                };
                self.face(
                    Surface::Trim,
                    &band([0.16, 0.16], 0.3),
                    [0.0, 0.0, -1.0],
                    white,
                );
                self.face(
                    Surface::Trim,
                    &band([0.16, -1.25], 0.0),
                    [side, 1.0, 0.0],
                    white,
                );
            }
            let end = at(steps)[0];
            if self.near {
                let curl = Hole {
                    u: end - side * 0.75,
                    half: 0.34,
                    y: [13.15, 13.15],
                    rise: 0.34,
                };
                self.archivolt(w, curl, [0.0, 0.2], 0.2, white);
            }
            let mut ends = [end - side * 1.6, end + side * 0.12];
            ends.sort_by(f64::total_cmp);
            self.lump(w, ends, [CORNICE, 13.9], [-1.25, 0.1], white);
        }
    }

    /// Everything behind the front.
    fn calvario_body(&mut self, deep: f64) {
        let white = self.dressed(Stone::CalvarioWhite);
        let foot = self.dressed(Stone::CalvarioFoot);
        let none: &[(Hole, Finish)] = &[];
        // The aisles, with three rows of dark louvres on the right one.
        let long = DEEP;
        let mut right: Vec<(Hole, Finish)> = Vec::new();
        for u in bays([1.0, long], 8) {
            right.push((Hole::new(u, 1.15, [1.4, 3.7]), dark(0.25)));
        }
        let sides = Wall::new([FRONT[1], 0.0], [FRONT[1], DEEP]);
        self.pierced_wall(sides, [0.0, long], [deep, 4.4], &right, RENDER);
        for y in [[5.4, 7.6], [9.2, 11.2]] {
            let upper: Vec<_> = right.iter().map(|(h, f)| (Hole { y, ..*h }, *f)).collect();
            let band = if y[0] < 6.0 {
                [4.4, 8.4]
            } else {
                [8.4, CORNICE]
            };
            self.pierced_wall(sides, [0.0, long], band, &upper, RENDER);
        }
        self.stop(sides, [deep, CORNICE]);
        for k in 0..=8 {
            let u = 1.0 + (long - 1.6) * f64::from(k) / 8.0;
            self.lump(sides, [u - 0.4, u + 0.4], [deep, 11.4], [0.0, 0.26], white);
        }
        self.lump(sides, [0.0, long], [deep, 1.2], [0.0, 0.06], foot);
        self.lump(sides, [0.0, long], [11.4, CORNICE], [-0.4, 0.3], white);
        self.back(sides, [0.0, long], [11.4, CORNICE], -0.4, white);
        let left = Wall::new([FRONT[0], DEEP], [FRONT[0], 0.0]);
        self.oblong(
            left,
            [0.0, DEEP],
            [deep, CORNICE],
            0.0,
            self.dressed(RENDER[0]),
        );
        let rear = Wall::new([FRONT[1], DEEP], [FRONT[0], DEEP]);
        self.oblong(
            rear,
            [0.0, rear.long],
            [deep, CORNICE],
            0.0,
            self.dressed(RENDER[0]),
        );
        self.stop(rear, [deep, CORNICE]);
        let lid = self.trim(Trim::Clay, 0);
        self.flat(FRONT, [0.6, DEEP], CORNICE - 0.6, 1.0, lid);
        // The high nave under its own roof.
        let arched = Hole {
            u: 0.0,
            ..arch(0.8, [14.0, 15.4])
        };
        let glass = Finish {
            leaf: Leaf::Stained,
            deep: 0.25,
            frame: 0.0,
            sill: false,
        };
        let z = [1.5, DEEP];
        let clerestory = row([1.0, z[1] - z[0] - 1.0], 8, arched, glass);
        self.chamber(
            NAVE,
            z,
            [CORNICE - 0.8, EAVES],
            [none, &clerestory, none, &clerestory],
            RENDER,
        );
        self.mouldings(NAVE, z, &[([EAVES - 0.3, EAVES], 0.32)], white);
        self.ridged(NAVE, z, EAVES, 2.7);
        // The round end of the choir.
        let sides = if self.near { 18 } else { 8 };
        let cream = self.dressed(RENDER[0]);
        let round = [
            [5.4, deep],
            [5.4, 11.6],
            [5.75, 11.6],
            [5.75, 12.1],
            [5.4, 12.1],
        ];
        self.lathe([20.9, DEEP - 0.6], &round, sides, cream);
        self.lathe([20.9, DEEP - 0.6], &[[5.8, 12.1], [0.0, 14.6]], sides, lid);
        // The house on the left, lower, with teeth along its top, and the hall behind.
        let house = [[0.0, 7.9], [3.3, 44.3]];
        let small = Hole {
            u: 0.0,
            ..arch(0.55, [1.5, 3.2])
        };
        let pane = Finish {
            leaf: Leaf::Barred,
            deep: 0.24,
            frame: 0.14,
            sill: true,
        };
        let twice = |u: P2, n: usize, y: f64| {
            row(
                u,
                n,
                Hole {
                    y: [small.y[0] + y, small.y[1] + y],
                    ..small
                },
                pane,
            )
        };
        let (short, tall) = ([0.8, 7.1], [1.0, 40.0]);
        for (y, up) in [([deep, 4.6], 0.0), ([4.6, 10.2], 4.4)] {
            let front = twice(short, 2, up);
            let flank = twice(tall, 9, up);
            self.chamber(house[0], house[1], y, [&front, none, none, &flank], RENDER);
        }
        self.mouldings(
            house[0],
            house[1],
            &[([9.7, 9.95], 0.16), ([4.45, 4.65], 0.1)],
            white,
        );
        self.flat(house[0], house[1], 10.2, 1.0, lid);
        for w in Wall::round(house[0], house[1]) {
            self.teeth(w, 10.2, Stone::CalvarioWhite);
        }
        let hall = [[27.0, 44.0], [44.3, 67.8]];
        for (y, at) in [([deep, 4.4], 1.4), ([4.4, 8.4], 5.4), ([8.4, 11.6], 9.0)] {
            let pane = Hole::new(0.0, 1.15, [at, at + 2.0]);
            let flank = row([0.6, 22.9], 5, pane, dark(0.25));
            let end = row([0.6, 16.4], 4, pane, dark(0.25));
            self.chamber(hall[0], hall[1], y, [none, &flank, &end, &flank], RENDER);
        }
        self.mouldings(hall[0], hall[1], &[([11.2, 11.6], 0.25)], white);
        self.flat(hall[0], hall[1], 11.6, 1.0, lid);
    }

    /// The belfry: plain to the height of the nave, then slits between red piers, a
    /// smaller storey, and a lantern with a cross.
    fn calvario_belfry(&mut self, deep: f64) {
        let white = self.dressed(Stone::CalvarioWhite);
        let red = self.dressed(Stone::CalvarioRed);
        let [x, z] = BELFRY;
        let none: [&[(Hole, Finish)]; 4] = [&[], &[], &[], &[]];
        self.chamber(x, z, [deep.max(-1.0), 14.5], none, RENDER);
        let slits: Vec<_> = [1.9, 3.6, 5.3]
            .map(|u| (Hole::new(u, 0.55, [23.0, 26.6]), dark(0.4)))
            .to_vec();
        self.chamber(x, z, [14.5, 27.6], [&slits[..]; 4], RENDER);
        for w in Wall::round(x, z) {
            for u in [1.9, 3.6, 5.3] {
                self.oblong(w, [u - 0.55, u + 0.55], [15.2, 22.8], 0.03, red);
            }
            for u in [0.55, 6.65] {
                self.lump(w, [u - 0.5, u + 0.5], [13.0, 27.4], [0.0, 0.16], white);
            }
        }
        self.mouldings(x, z, &[([27.4, 27.8], 0.35), ([27.8, 28.3], 0.62)], white);
        let c = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
        let around = |r: f64| ([c[0] - r, c[0] + r], [c[1] - r, c[1] + r]);
        let (x, z) = around(2.35);
        let eyes: Vec<_> = [1.75, 2.95]
            .map(|u| (Hole::new(u, 0.36, [31.0, 32.6]), dark(0.3)))
            .to_vec();
        self.chamber(x, z, [28.3, 33.8], [&eyes[..]; 4], RENDER);
        for w in Wall::round(x, z) {
            for u in [0.6, 4.1] {
                self.oblong(w, [u - 0.36, u + 0.36], [28.8, 33.2], 0.03, red);
            }
        }
        self.mouldings(x, z, &[([33.6, 33.9], 0.28), ([33.9, 34.3], 0.5)], white);
        if self.near {
            let (x, z) = around(2.55);
            for w in Wall::round(x, z) {
                let [a, b] = [w.at(0.0, 0.0, 0.0), w.at(w.long, 0.0, 0.0)];
                self.balustrade([a[0], a[2]], [b[0], b[2]], 34.3);
            }
        }
        let steps = if self.near { 12 } else { 6 };
        self.lathe(
            c,
            &[[1.55, 34.3], [1.55, 34.8], [1.25, 34.8], [1.25, 35.0]],
            steps,
            white,
        );
        for k in 0..8 {
            if !self.near && k % 2 == 1 {
                continue;
            }
            let (s, co) = (f64::from(k) * TAU / 8.0).sin_cos();
            let p = [c[0] + 1.05 * co, c[1] + 1.05 * s];
            self.lathe(p, &[[0.17, 35.0], [0.17, 37.0]], 5, white);
        }
        self.lathe(
            c,
            &[[0.6, 35.0], [0.6, 37.0]],
            6,
            self.dressed(Stone::CalvarioFoot),
        );
        let dome: Vec<P2> = [[1.5, 37.0], [1.5, 37.35]]
            .into_iter()
            .chain((0..=5).map(|k| {
                let (s, co) = (f64::from(k) * PI / 10.0).sin_cos();
                [1.25 * co, 37.35 + 1.25 * s]
            }))
            .collect();
        self.lathe(c, &dome, steps, white);
        let iron = self.dressed(Stone::Lead);
        let at = |x: f64, y: f64| [c[0] + x, y, c[1]];
        self.bar(at(0.0, 38.5), at(0.0, 41.0), 0.07, iron);
        self.bar(at(-0.65, 40.2), at(0.65, 40.2), 0.07, iron);
    }

    /// The floor before the doors on its wall, stairs down from both ends of it, and
    /// the three crosses of the garden.
    fn calvario_terrace(&mut self, ground: &dyn Fn(f64, f64) -> f64) {
        let pale = self.dressed(Stone::CalvarioFoot);
        let stone = self.dressed(Stone::Marble);
        let x = [FRONT[0] - 1.0, FRONT[1] + 0.8];
        let z = [-TERRACE_M, 0.0];
        let low = (0..=6)
            .map(|k| ground(x[0] + (x[1] - x[0]) * f64::from(k) / 6.0, z[0] - 0.3))
            .fold(0.0, f64::min);
        self.cuboid(x, [low - 0.5, -0.12], z, pale);
        self.cuboid(
            [x[0] - 0.1, x[1] + 0.1],
            [-0.12, 0.0],
            [z[0] - 0.15, z[1]],
            stone,
        );
        for w in [
            Wall::new([x[0], z[0]], [x[1], z[0]]),
            Wall::new([x[1], z[0]], [x[1], z[1]]),
            Wall::new([x[0], z[1]], [x[0], z[0]]),
        ] {
            self.stop(w, [low - 0.5, 0.9]);
        }
        let edge = z[0] + 0.12;
        let wide = 3.4;
        self.balustrade([x[0] + wide + 0.3, edge], [x[1] - wide - 0.3, edge], 0.0);
        // One flight straight down at each end.
        for (a, b) in [(x[0] + 0.1, x[0] + wide), (x[1] - wide, x[1] - 0.1)] {
            let mut y = 0.0;
            let mut at = z[0] - 0.15;
            let middle = (a + b) / 2.0;
            for _ in 0..60 {
                y -= STEP[1];
                if y < ground(middle, at) - 0.05 {
                    break;
                }
                let foot = ground(middle, at - STEP[0]).min(y) - 0.4;
                self.cuboid([a, b], [foot, y], [at - STEP[0], at], stone);
                at -= STEP[0];
            }
        }
        // Dark wood, the middle one taller, out of the way of the stairs.
        let wood = self.trim(Trim::Wood, 0);
        for (v, tall) in [(-5.6, 4.6), (0.0, 6.2), (5.6, 4.6)] {
            let (px, pz) = (MIDDLE + v, z[0] - 1.6);
            let foot = ground(px, pz) - 0.3;
            let at = |x: f64, y: f64| [px + x, foot + y, pz];
            self.bar(at(0.0, 0.0), at(0.0, tall), 0.14, wood);
            let arm = tall * 0.24;
            self.bar(at(-arm, tall * 0.74), at(arm, tall * 0.74), 0.13, wood);
        }
    }
}
