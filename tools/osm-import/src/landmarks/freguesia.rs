//! Matriz de Nossa Senhora do Ó, on the ridge of the Freguesia: one tower with a clock
//! and a green spire on the left of a front with a deep porch, and a dome behind. Plan
//! and heights are those of the laser survey of the city; the drawing of the front was
//! read off photographs that were only looked at (docs/noroeste.md).
//!
//! In the frame of the building: x to the right as seen from the square, z into it.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::industrias::{arch, bays, row};
use super::masonry::{Finish, Hole, Iron, Leaf, Stone, Wall};
use super::{Model, P3};
use crate::dressing::Trim;
use crate::geo::P2;

const RENDER: [Stone; 2] = [Stone::FreguesiaYellow, Stone::FreguesiaCream];

/// The front, and how far the storeys behind it go up.
const FACE: f64 = 3.3;
const FRONT: P2 = [3.5, 15.5];
const TOWER: P2 = [-0.6, 3.5];
const MIDDLE: f64 = 7.05;
const SHELF: f64 = 10.8;
const CORNICE: f64 = 17.0;
const NONE: [&[(Hole, Finish)]; 4] = [&[], &[], &[], &[]];

fn glass(deep: f64) -> Finish {
    Finish {
        leaf: Leaf::Stained,
        deep,
        frame: 0.17,
        sill: true,
    }
}

fn dark(deep: f64) -> Finish {
    Finish {
        leaf: Leaf::Open,
        deep,
        frame: 0.0,
        sill: false,
    }
}

fn around(c: f64, h: f64) -> P2 {
    [c - h, c + h]
}

impl Model<'_> {
    pub(super) fn matriz_do_o(&mut self) {
        self.front_of_1901();
        self.porch_of_1901();
        self.tower_of_the_o();
        self.nave_of_1901();
        self.dome_of_1901();
        self.railing_of_the_o();
    }

    /// The two cornices of the front, along any wall.
    fn shelf_of_the_o(&mut self, x: P2, z: P2, y: f64) {
        let light = self.dressed(Stone::FreguesiaCream);
        let rows = [
            ([y - 0.75, y - 0.6], 0.07),
            ([y - 0.32, y - 0.16], 0.16),
            ([y - 0.16, y - 0.05], 0.32),
            ([y - 0.05, y + 0.06], 0.40),
        ];
        self.mouldings(x, z, &rows, light);
    }

    /// A flat pillar over both storeys, with its foot and its head.
    fn pilaster(&mut self, w: Wall, u: f64, half: f64, y: P2) {
        let light = self.dressed(Stone::FreguesiaCream);
        self.lump(w, around(u, half), y, [0.0, 0.14], light);
        if self.near {
            for (low, high, more) in [
                (y[0], y[0] + 0.35, 0.08),
                (y[1] - 0.5, y[1] - 0.4, 0.05),
                (y[1] - 0.22, y[1], 0.09),
            ] {
                self.lump(
                    w,
                    around(u, half + more),
                    [low, high],
                    [0.0, 0.14 + more],
                    light,
                );
            }
        }
    }

    fn front_of_1901(&mut self) {
        let light = self.dressed(Stone::FreguesiaCream);
        let foot = self.dressed(Stone::FreguesiaFoot);
        // Upstairs four windows in the middle and one on the right.
        let window = |x: f64| {
            let hole = Hole {
                u: x - FRONT[0],
                ..arch(0.4, [11.95, 13.5])
            };
            (hole, glass(0.25))
        };
        let upper = [4.85, 6.5, 7.6, 9.25, 13.25].map(window);
        let depth = [FACE, 8.2];
        self.chamber(
            FRONT,
            depth,
            [SHELF, CORNICE],
            [&upper, &[], &[], &[]],
            RENDER,
        );
        let across = Wall::new([FRONT[0], FACE], [FRONT[1], FACE]);
        let u = |x: f64| x - FRONT[0];
        // Downstairs the porch and a niche with a saint.
        let porch = Hole {
            u: u(MIDDLE),
            ..arch(2.7, [0.45, 6.05])
        };
        let niche = Hole {
            u: u(13.25),
            ..arch(0.52, [5.55, 7.1])
        };
        let holes = [(porch, dark(1.01)), (niche, dark(0.4))];
        self.pierced_front(across, &holes[..]);
        for w in &Wall::round(FRONT, depth)[1..3] {
            self.pierced_wall(*w, [0.0, w.long], [-1.5, SHELF], &[], RENDER);
            self.stop(*w, [-0.5, CORNICE]);
        }
        self.archivolt(across, porch, [0.0, 0.42], 0.14, light);
        for (x, half) in [(4.0, 0.3), (10.85, 0.42), (15.1, 0.4)] {
            self.pilaster(across, u(x), half, [0.9, SHELF - 0.8]);
            self.pilaster(across, u(x), half, [SHELF + 0.1, CORNICE - 0.8]);
        }
        self.lump(
            across,
            [u(10.3), across.long],
            [-1.5, 0.9],
            [0.0, 0.2],
            foot,
        );
        self.shelf_of_the_o(FRONT, depth, SHELF);
        self.shelf_of_the_o(FRONT, depth, CORNICE);
        if self.near {
            self.saint_of_the_niche(across, u(13.25));
            // A small gable on the window over the niche, and a band under them all.
            let c = u(13.25);
            let gable = [[c - 0.85, 14.45], [c + 0.85, 14.45], [c, 15.05]];
            self.plate(across, &gable, 0.2, light);
            self.lump(across, around(c, 0.9), [14.3, 14.45], [0.0, 0.26], light);
            self.lump(
                across,
                [0.7, across.long - 0.5],
                [11.4, 11.52],
                [0.0, 0.1],
                light,
            );
            let teeth = [0.3, across.long - 0.3];
            self.brackets(across, teeth, [16.42, 16.68], 0.2, 0.44, light);
        }
        self.gable_of_1901();
        // The parapet beside it, with balusters in the middle.
        let p = |x: f64| [x, FACE + 0.25];
        for x in [12.25, 15.2] {
            self.cuboid(
                around(x, 0.3),
                [CORNICE, 18.55],
                around(FACE + 0.25, 0.25),
                light,
            );
        }
        self.balustrade(p(12.5), p(15.0), CORNICE + 0.05);
        self.cuboid(FRONT, [CORNICE - 0.1, CORNICE + 0.1], depth, light);
    }

    /// The wall of the ground floor, which the porch takes most of.
    fn pierced_front(&mut self, w: Wall, holes: &[(Hole, Finish)]) {
        self.pierced_wall(w, [0.0, w.long], [-1.5, SHELF], holes, RENDER);
        let porch = &holes[0].0;
        for (from, to) in [(0.0, porch.u - porch.half), (porch.u + porch.half, w.long)] {
            let p = w.at(from, 0.0, 0.0);
            let piece = Wall {
                from: [p[0], p[2]],
                long: to - from,
                ..w
            };
            self.stop(piece, [-0.5, SHELF]);
        }
    }

    fn saint_of_the_niche(&mut self, w: Wall, u: f64) {
        let light = self.dressed(Stone::FreguesiaCream);
        let hole = Hole {
            u,
            ..arch(0.52, [5.55, 7.1])
        };
        let yellow = self.dressed(Stone::FreguesiaYellow);
        self.oblong(w, around(u, 0.6), [5.5, 7.8], -0.39, yellow);
        self.archivolt(w, hole, [0.0, 0.2], 0.12, light);
        self.lump(w, around(u, 0.85), [5.3, 5.52], [-0.3, 0.3], light);
        self.lump(w, around(u, 0.5), [4.95, 5.3], [0.0, 0.18], light);
        self.lump(w, around(u, 0.95), [7.95, 8.1], [0.0, 0.26], light);
        self.plate(
            w,
            &[[u - 0.95, 8.1], [u + 0.95, 8.1], [u, 8.75]],
            0.2,
            light,
        );
        let c = w.at(u, 0.0, -0.12);
        self.statue([c[0], c[2]], 5.52, 1.55, self.dressed(Stone::MatrizSaint));
    }

    /// A triangle with a round medallion, and the cross on it.
    fn gable_of_1901(&mut self) {
        const HALF: f64 = 5.15;
        const RISE: f64 = 2.75;
        const DEEP: f64 = 1.7;
        let light = self.dressed(Stone::FreguesiaCream);
        let yellow = self.dressed(Stone::FreguesiaYellow);
        let z = FACE - 0.36;
        let w = Wall::new([MIDDLE - HALF, z], [MIDDLE + HALF, z]);
        let y = CORNICE + 0.02;
        self.cuboid(around(MIDDLE, HALF), [y - 0.3, y], [z, FACE + 0.1], light);
        self.plate(
            w,
            &[[0.3, y], [w.long - 0.3, y], [HALF, y + RISE - 0.1]],
            -0.26,
            yellow,
        );
        let behind = Wall::new([MIDDLE + HALF, z + DEEP], [MIDDLE - HALF, z + DEEP]);
        self.plate(
            behind,
            &[[0.0, y], [w.long, y], [HALF, y + RISE]],
            0.0,
            yellow,
        );
        for (a, dir) in [(0.0, 1.0), (w.long, -1.0)] {
            let up = |u: f64| y + RISE * ((u - a) * dir / HALF);
            for (low, high, out) in [(0.12, 0.42, 0.0), (-0.12, 0.14, -0.14)] {
                let band = [
                    [a, up(a) + low],
                    [HALF, up(HALF) + low],
                    [HALF, up(HALF) + high],
                    [a, up(a) + high],
                ];
                self.plate(w, &band, out, light);
                let under = [
                    w.at(a, band[0][1], out),
                    w.at(HALF, band[1][1], out),
                    w.at(HALF, band[1][1], -0.3),
                    w.at(a, band[0][1], -0.3),
                ];
                self.face(Surface::Trim, &under, [0.0, -1.0, 0.0], light);
            }
            let top = [
                w.at(a, y + 0.42, 0.0),
                w.at(HALF, y + RISE + 0.42, 0.0),
                w.at(HALF, y + RISE + 0.42, -DEEP),
                w.at(a, y + 0.42, -DEEP),
            ];
            self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], light);
        }
        if self.near {
            let wall = Wall::new([MIDDLE - HALF, z + 0.26], [MIDDLE + HALF, z + 0.26]);
            for r in [0.52, 0.2] {
                let ring = Hole {
                    u: HALF,
                    half: r,
                    y: [y + 1.05, y + 1.05],
                    rise: r,
                };
                self.archivolt(wall, ring, [0.0, 0.12], 0.08, light);
                let lower = Hole { rise: -r, ..ring };
                self.archivolt(wall, lower, [0.0, 0.12], 0.08, light);
            }
        }
        let top = y + RISE + 0.4;
        self.cuboid(
            around(MIDDLE, 0.28),
            [top - 0.3, top + 0.3],
            around(z + 0.4, 0.28),
            light,
        );
        self.iron_cross([MIDDLE, top + 0.3, z + 0.4], 1.75);
    }

    fn iron_cross(&mut self, [x, y, z]: P3, tall: f64) {
        let iron = self.dressed(Stone::Lead);
        let half = tall * 0.018 + 0.015;
        self.bar([x, y, z], [x, y + tall, z], half, iron);
        let arm = tall * 0.24;
        let at = y + tall * 0.68;
        self.bar([x - arm, at, z], [x + arm, at, z], half, iron);
    }

    /// Two metres deep, up four steps, with the doors at the back.
    fn porch_of_1901(&mut self) {
        let light = self.dressed(Stone::FreguesiaCream);
        let yellow = self.dressed(Stone::FreguesiaYellow);
        let foot = self.dressed(Stone::FreguesiaFoot);
        const BACK: f64 = FACE + 2.2;
        let (x, y) = (around(MIDDLE, 2.75), [0.45, 8.9]);
        let inner = Wall::new([x[0], BACK], [x[1], BACK]);
        let u = inner.long / 2.0;
        let door = Hole::new(u, 1.2, [0.45, 4.3]);
        let wood = Finish {
            leaf: Leaf::Wood,
            deep: 0.25,
            frame: 0.3,
            sill: false,
        };
        let light_over = Hole::new(u, 1.2, [4.55, 5.45]);
        self.pierced_wall(
            inner,
            [0.0, inner.long],
            [0.0, 4.5],
            &[(door, wood)],
            RENDER,
        );
        self.pierced_wall(
            inner,
            [0.0, inner.long],
            [4.5, y[1]],
            &[(light_over, glass(0.2).bare())],
            RENDER,
        );
        self.stop(inner, [0.0, 4.0]);
        for (a, b) in [([x[0], BACK], [x[0], FACE]), ([x[1], FACE], [x[1], BACK])] {
            // The sides, seen from inside.
            let w = Wall::new(b, a);
            self.oblong(w, [0.0, w.long], y, 0.0, yellow);
        }
        let ceiling = [
            [x[0], y[1], FACE],
            [x[1], y[1], FACE],
            [x[1], y[1], BACK],
            [x[0], y[1], BACK],
        ];
        self.face(Surface::Trim, &ceiling, [0.0, -1.0, 0.0], light);
        for k in 0..4 {
            let high = 0.115 * f64::from(k + 1);
            let z = [
                FACE - 1.4 + 0.35 * f64::from(k),
                if k == 3 { BACK } else { FACE + 0.1 },
            ];
            self.cuboid(around(MIDDLE, 2.95), [-1.5, high], z, foot);
        }
        if self.near {
            let hood = [[u - 1.75, 5.85], [u + 1.75, 5.85], [u, 6.6]];
            self.lump(inner, around(u, 1.75), [5.65, 5.85], [0.0, 0.28], light);
            self.plate(inner, &hood, 0.2, light);
        }
    }

    /// The clock, the bells and the spire, over a plain foot.
    fn tower_of_the_o(&mut self) {
        let light = self.dressed(Stone::FreguesiaCream);
        let foot = self.dressed(Stone::FreguesiaFoot);
        let green = self.dressed(Stone::FreguesiaSpire);
        let z = [FACE, 7.9];
        let c = [(TOWER[0] + TOWER[1]) / 2.0, (z[0] + z[1]) / 2.0];
        let half = (TOWER[1] - TOWER[0]) / 2.0;
        let slit = [(
            Hole {
                u: half,
                ..arch(0.4, [11.95, 13.5])
            },
            glass(0.25),
        )];
        let low = [(
            Hole {
                u: half,
                ..arch(0.45, [2.6, 4.6])
            },
            glass(0.25),
        )];
        self.chamber(TOWER, z, [-1.5, SHELF], [&low, &[], &[], &low], RENDER);
        self.chamber(TOWER, z, [SHELF, CORNICE], [&slit, &[], &[], &slit], RENDER);
        self.chamber(TOWER, z, [CORNICE, 22.6], NONE, RENDER);
        for (w, seen) in Wall::round(TOWER, z)
            .into_iter()
            .zip([true, false, false, true])
        {
            if seen {
                self.lump(w, [0.0, w.long], [-1.5, 0.9], [0.0, 0.2], foot);
                for u in [0.42, w.long - 0.42] {
                    self.pilaster(w, u, 0.34, [0.9, SHELF - 0.8]);
                    self.pilaster(w, u, 0.34, [SHELF + 0.1, CORNICE - 0.8]);
                }
            }
            for u in [0.36, w.long - 0.36] {
                self.pilaster(w, u, 0.28, [CORNICE + 0.1, 22.0]);
            }
            self.clock_on(w, [w.long / 2.0, 20.4], 0.78);
        }
        self.shelf_of_the_o(TOWER, z, SHELF);
        self.shelf_of_the_o(TOWER, z, CORNICE);
        self.shelf_of_the_o(TOWER, z, 23.1);
        self.cuboid(TOWER, [22.5, 23.15], z, light);
        // The bells, behind an arch on each side.
        let h = 1.85;
        let (x, z) = (around(c[0], h), around(c[1], h));
        let open = [(
            Hole {
                u: h,
                ..arch(0.62, [24.35, 26.15])
            },
            Finish {
                leaf: Leaf::Louvres,
                deep: 0.3,
                frame: 0.18,
                sill: true,
            },
        )];
        self.chamber(x, z, [23.1, 27.9], [&open[..]; 4], RENDER);
        for w in Wall::round(x, z) {
            for u in [0.32, w.long - 0.32] {
                self.pilaster(w, u, 0.24, [23.2, 27.5]);
            }
            if self.near {
                // A curved brow over each arch.
                let brow = Hole {
                    u: h,
                    half: 0.95,
                    y: [27.15, 27.15],
                    rise: 0.5,
                };
                self.archivolt(w, brow, [0.0, 0.2], 0.26, light);
            }
        }
        self.shelf_of_the_o(x, z, 28.2);
        self.cuboid(x, [27.8, 28.25], z, light);
        // Eight small openings under the spire.
        let corner = |k: usize, r: f64| {
            let (s, co) = ((k as f64 + 0.5) * TAU / 8.0).sin_cos();
            [c[0] + r * co, c[1] + r * s]
        };
        for k in 0..8 {
            let w = Wall::new(corner(k, 1.72), corner(k + 1, 1.72));
            let hole = Hole {
                u: w.long / 2.0,
                ..arch(0.2, [28.85, 29.4])
            };
            let hole = [(hole, dark(0.2))];
            self.pierced_wall(w, [0.0, w.long], [28.2, 30.0], &hole, RENDER);
        }
        self.lathe(
            c,
            &[[1.72, 29.85], [1.98, 30.0], [2.0, 30.2], [0.0, 30.25]],
            8,
            light,
        );
        let spire = [[1.9, 30.2], [1.55, 30.75], [0.2, 35.0], [0.0, 35.05]];
        self.lathe(c, &spire, 8, green);
        let ball = [[0.1, 34.9], [0.26, 35.2], [0.1, 35.5], [0.0, 35.6]];
        self.lathe(c, &ball, 8, light);
        self.iron_cross([c[0], 35.5, c[1]], 2.7);
    }

    /// The nave with its windows over the aisles, the two arms and what is lower.
    fn nave_of_1901(&mut self) {
        let light = self.dressed(Stone::FreguesiaCream);
        let foot = self.dressed(Stone::FreguesiaFoot);
        let (x, z) = ([3.2, 12.2], [8.2, 29.6]);
        let high = row(
            [0.8, z[1] - z[0] - 0.4],
            6,
            arch(0.5, [12.4, 14.0]),
            glass(0.25),
        );
        self.chamber(x, z, [10.0, 16.2], [&[], &high, &[], &high], RENDER);
        self.mouldings(x, z, &[([15.4, 15.55], 0.08), ([15.95, 16.2], 0.35)], light);
        self.ridged(x, z, 16.2, 1.6);
        for (x, out) in [([-0.9, 3.4], 0), ([12.0, 15.9], 1)] {
            let z = [7.9, 38.4];
            let holes = row(
                [0.6, z[1] - z[0] - 0.6],
                9,
                arch(0.5, [4.4, 6.4]),
                glass(0.25),
            );
            let holes: [&[(Hole, Finish)]; 4] = if out == 0 {
                [&[], &[], &[], &holes]
            } else {
                [&[], &holes, &[], &[]]
            };
            self.chamber(x, z, [-1.5, 10.5], holes, RENDER);
            let w = Wall::round(x, z)[if out == 0 { 3 } else { 1 }];
            self.lump(w, [0.0, w.long], [-1.5, 0.9], [0.0, 0.18], foot);
            if self.near {
                for u in bays([0.6 - 1.63, w.long - 0.6 + 1.63], 10) {
                    self.pilaster(w, u.clamp(0.4, w.long - 0.4), 0.3, [0.9, 9.9]);
                }
            }
            self.shelf_of_the_o(x, z, 10.5);
            // A slope of tiles against the nave.
            let (eave, wall) = if out == 0 { (x[0], 3.2) } else { (x[1], 12.2) };
            let tiles = self.trim(Trim::Clay, 0);
            let slope = [
                [eave, 10.5, z[0]],
                [wall, 11.5, z[0]],
                [wall, 11.5, z[1]],
                [eave, 10.5, z[1]],
            ];
            self.face(Surface::Trim, &slope, [0.0, 1.0, 0.0], tiles);
        }
        // The arms, then the low rooms beside them and the sacristy at the back.
        let window = |long: f64, count: usize, y: P2| {
            row([0.5, long - 0.5], count, arch(0.42, y), glass(0.22))
        };
        for (x, z, tall, rise) in [
            ([-4.0, -0.7], [14.4, 22.2], 10.2, 0.9),
            ([15.7, 18.7], [14.4, 22.2], 10.2, 0.9),
            ([-4.9, -0.7], [22.2, 35.0], 3.7, 0.7),
            ([15.7, 20.8], [22.8, 38.2], 3.7, 0.7),
            ([-0.2, 15.7], [38.4, 47.2], 8.4, 1.3),
        ] {
            let low = tall < 5.0;
            let y = if low { [1.1, 2.2] } else { [4.4, 6.4] };
            let holes = [0, 1, 2, 3].map(|k| {
                let long = Wall::round(x, z)[k].long;
                window(long, ((long / 3.2) as usize).max(1), y)
            });
            let holes = [&holes[0][..], &holes[1][..], &holes[2][..], &holes[3][..]];
            self.chamber(x, z, [-1.5, tall], holes, RENDER);
            self.mouldings(x, z, &[([-1.5, 0.9], 0.12)], foot);
            self.mouldings(
                x,
                z,
                &[([tall - 0.7, tall - 0.55], 0.07), ([tall - 0.2, tall], 0.3)],
                light,
            );
            self.ridged(x, z, tall, rise);
        }
    }

    /// Eight sides over the crossing, a dome on them and a lantern.
    fn dome_of_1901(&mut self) {
        let light = self.dressed(Stone::FreguesiaCream);
        let lead = self.dressed(Stone::FreguesiaDome);
        let (x, z) = ([3.2, 12.4], [29.6, 38.4]);
        self.chamber(x, z, [10.0, 16.8], NONE, RENDER);
        self.shelf_of_the_o(x, z, 16.8);
        self.cuboid(x, [16.6, 16.9], z, light);
        let c = [7.8, 34.0];
        let corner = |k: usize, r: f64| {
            let (s, co) = ((k as f64 + 0.5) * TAU / 8.0).sin_cos();
            [c[0] + r * co, c[1] + r * s]
        };
        const DRUM: f64 = 4.45;
        for k in 0..8 {
            let w = Wall::new(corner(k, DRUM), corner(k + 1, DRUM));
            let hole = Hole {
                u: w.long / 2.0,
                ..arch(0.5, [17.6, 18.6])
            };
            let hole = [(hole, glass(0.2))];
            self.pierced_wall(w, [0.0, w.long], [16.8, 19.8], &hole, RENDER);
        }
        self.lathe(
            c,
            &[
                [DRUM, 19.6],
                [DRUM + 0.3, 19.75],
                [DRUM + 0.32, 20.0],
                [0.0, 20.05],
            ],
            8,
            light,
        );
        let steps = if self.near { 7 } else { 4 };
        let round: Vec<P2> = (0..=steps)
            .map(|k| {
                let (s, co) = (f64::from(k) * PI / 2.0 / f64::from(steps)).sin_cos();
                [0.62 + 3.75 * co, 20.0 + 3.55 * s]
            })
            .chain([[0.0, 23.56]])
            .collect();
        self.lathe(c, &round, if self.near { 24 } else { 8 }, lead);
        let lantern = [
            [0.7, 23.4],
            [0.7, 23.7],
            [0.5, 23.8],
            [0.5, 25.1],
            [0.75, 25.25],
            [0.72, 25.4],
        ];
        self.lathe(c, &lantern, 8, light);
        self.lathe(c, &[[0.72, 25.4], [0.4, 25.9], [0.0, 26.4]], 8, lead);
        self.iron_cross([c[0], 26.3, c[1]], 1.9);
    }

    /// Iron on a low wall between the church and its square.
    fn railing_of_the_o(&mut self) {
        let looks = [Stone::FreguesiaFoot, Stone::FreguesiaCream];
        let front = Wall::new([-2.4, -1.6], [18.8, -1.6]);
        self.garden_fence(front, &[(MIDDLE + 2.4, 2.2, true)], looks, Iron::Posts(2.1));
        let left = Wall::new([-2.4, 13.8], [-2.4, -1.6]);
        let right = Wall::new([18.8, -1.6], [18.8, 13.8]);
        for w in [left, right] {
            self.garden_fence(w, &[], looks, Iron::Posts(2.1));
        }
    }
}
