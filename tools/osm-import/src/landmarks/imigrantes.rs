//! Hospedaria dos Imigrantes, 1888, in Brás: a U of two storeys with an arcade along
//! the front, a taller middle with a fan window over the door and a round garden with
//! a fountain. The plan is the outline of OpenStreetMap, in the frame of the building;
//! heights were measured on photos (docs/radial-leste.md).

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::Model;
use super::industrias::{Lie, arch, bays, row};
use super::masonry::{Carving, Finish, Hole, Leaf, Stone, Wall};
use crate::dressing::Trim;
use crate::geo::P2;
use crate::terrain::Terrain;

const CREAM: [Stone; 2] = [Stone::HostelCream, Stone::HostelWhite];

/// The middle of the front, and half of its taller part.
const MIDDLE: f64 = 52.2;
const HALF: f64 = 7.1;
/// The front of the middle, that of the arcade and the wall behind it.
const FACE: f64 = 1.2;
const ARCADE: f64 = 2.6;
const BEHIND: f64 = 5.7;
const FLOOR: f64 = 1.0;
const BAND: f64 = 6.0;
const EAVES: f64 = 10.6;

fn shut(deep: f64, frame: f64) -> Finish {
    Finish {
        leaf: Leaf::Louvres,
        deep,
        frame,
        sill: frame > 0.0,
    }
}

fn passage() -> Finish {
    Finish {
        leaf: Leaf::Open,
        deep: 1.01,
        frame: 0.0,
        sill: false,
    }
}

impl Model<'_> {
    pub(super) fn imigrantes(&mut self, terrain: &Terrain) {
        let foot = self.f.y;
        let f = self.f;
        let lie = move |p: P2| terrain.height(f.plan(p[0], p[1])) - foot;
        self.arcades();
        self.middle_of_the_front();
        self.sides_of_the_yard();
        self.ridged([0.8, 103.5], [ARCADE, 19.3], EAVES + 0.5, 3.6);
        self.round_garden(&lie);
    }

    /// The front between the middle and the two ends: arches below, windows above.
    fn arcades(&mut self) {
        let light = self.dressed(Stone::HostelWhite);
        let cream = self.dressed(Stone::HostelCream);
        let front = Wall::new([0.8, ARCADE], [103.5, ARCADE]);
        for ends in [[14.4, MIDDLE - HALF - 0.8], [MIDDLE + HALF - 0.8, 88.2]] {
            let hole = arch(1.02, [FLOOR, 3.75]);
            let below = row(ends, 10, hole, passage());
            self.pierced_wall(front, ends, [-1.5, BAND], &below, CREAM);
            let above = row(ends, 10, Hole::new(0.0, 0.56, [7.1, 9.2]), shut(0.22, 0.2));
            self.pierced_wall(front, ends, [BAND, EAVES], &above, CREAM);
            for u in bays(ends, 10) {
                self.archivolt(front, Hole { u, ..hole }, [0.0, 0.24], 0.09, light);
            }
            if self.near {
                let step = (ends[1] - ends[0]) / 10.0;
                for k in 0..=10 {
                    let u = ends[0] + step * f64::from(k);
                    self.lump(front, [u - 0.2, u + 0.2], [3.4, 3.72], [0.0, 0.12], light);
                    self.lump(
                        front,
                        [u - 0.24, u + 0.24],
                        [FLOOR - 0.1, 1.5],
                        [0.0, 0.1],
                        light,
                    );
                    self.lump(
                        front,
                        [u - 0.17, u + 0.17],
                        [BAND + 0.4, 10.0],
                        [0.0, 0.08],
                        light,
                    );
                }
            }
            // Rooms behind the arches.
            let back = Wall::new([0.8, BEHIND], [103.5, BEHIND]);
            let doors = row(ends, 10, arch(0.62, [FLOOR + 0.7, 3.3]), shut(0.2, 0.14));
            self.pierced_wall(back, ends, [FLOOR, BAND], &doors, CREAM);
            let x = ends.map(|u| u + 0.8);
            self.cuboid(x, [-1.5, FLOOR], [ARCADE + 0.02, BEHIND], light);
            self.cuboid(x, [BAND - 0.4, BAND - 0.02], [ARCADE + 0.02, BEHIND], cream);
            // The rail of the ramp.
            if self.near {
                for u in bays(ends, 10) {
                    for y in [FLOOR + 0.35, FLOOR + 0.62, FLOOR + 0.9] {
                        let at = |v: f64| front.at(u + v, y, -0.1);
                        self.bar(at(-1.02), at(1.02), 0.025, light);
                    }
                }
            }
        }
        self.long_mouldings(front, [14.0, 88.6], false);
    }

    /// The band between the storeys and the cornice with its low wall.
    fn long_mouldings(&mut self, w: Wall, u: P2, high: bool) {
        let light = self.dressed(Stone::HostelWhite);
        let top = if high { 1.7 } else { 0.0 };
        let long = [u[0], u[1]];
        self.lump(w, long, [BAND - 0.22, BAND + 0.02], [0.0, 0.18], light);
        self.lump(w, long, [BAND + 0.02, BAND + 0.3], [0.0, 0.34], light);
        self.lump(
            w,
            long,
            [EAVES + top - 0.62, EAVES + top - 0.45],
            [0.0, 0.1],
            light,
        );
        self.lump(
            w,
            long,
            [EAVES + top - 0.2, EAVES + top + 0.05],
            [0.0, 0.28],
            light,
        );
        self.lump(
            w,
            long,
            [EAVES + top + 0.05, EAVES + top + 0.3],
            [0.0, 0.5],
            light,
        );
        self.lump(
            w,
            long,
            [EAVES + top + 0.3, EAVES + top + 0.75],
            [-0.3, 0.05],
            light,
        );
        self.back(
            w,
            long,
            [EAVES + top + 0.05, EAVES + top + 0.75],
            -0.3,
            light,
        );
        self.brackets(
            w,
            [u[0] + 0.1, u[1] - 0.1],
            [EAVES + top - 0.42, EAVES + top - 0.2],
            0.2,
            0.45,
            light,
        );
    }

    /// The door under a fan of louvres, two pairs of windows and the shield.
    fn middle_of_the_front(&mut self) {
        let light = self.dressed(Stone::HostelWhite);
        let cream = self.dressed(Stone::HostelCream);
        let (x, z) = ([MIDDLE - HALF, MIDDLE + HALF], [FACE, 19.3]);
        let top = EAVES + 1.7;
        let w = Wall::new([x[0], FACE], [x[1], FACE]);
        let m = HALF;
        let below = [
            (
                Hole {
                    u: m - 4.55,
                    ..arch(0.88, [FLOOR, 3.5])
                },
                passage(),
            ),
            (Hole::new(m, 1.8, [FLOOR, 4.7]), passage()),
            (
                Hole {
                    u: m + 4.55,
                    ..arch(0.88, [FLOOR, 3.5])
                },
                passage(),
            ),
        ];
        self.pierced_wall(w, [0.0, w.long], [-1.5, BAND], &below, CREAM);
        let pair = |s: f64| {
            [4.0, 5.35].map(|v| {
                let hole = Hole {
                    u: m + s * v,
                    ..arch(0.46, [7.2, 9.0])
                };
                (hole, shut(0.25, 0.16))
            })
        };
        let fan = Hole {
            u: m,
            half: 1.85,
            y: [BAND + 0.32, BAND + 0.42],
            rise: 1.8,
        };
        let (mut left, right) = (pair(-1.0), pair(1.0));
        left.reverse();
        let above: Vec<_> = left
            .into_iter()
            .chain([(fan, shut(0.3, 0.0))])
            .chain(right)
            .collect();
        self.pierced_wall(w, [0.0, w.long], [BAND, top], &above, CREAM);
        self.archivolt(w, fan, [0.0, 0.38], 0.16, light);
        if self.near {
            for k in 1..8 {
                let (s, c) = (f64::from(k) * PI / 8.0).sin_cos();
                let foot = w.at(m, BAND + 0.42, -0.2);
                self.bar(
                    foot,
                    w.at(m - 1.85 * c, BAND + 0.42 + 1.8 * s, -0.2),
                    0.04,
                    light,
                );
            }
            self.archivolt(
                w,
                Hole {
                    half: 0.55,
                    rise: 0.55,
                    ..fan
                },
                [0.0, 0.08],
                -0.18,
                light,
            );
        }
        self.long_mouldings(w, [0.0, w.long], true);
        // The strips of stone beside the door and at the corners.
        for v in [-HALF + 0.42, -2.55, 2.55, HALF - 0.42] {
            let u = m + v;
            self.lump(
                w,
                [u - 0.36, u + 0.36],
                [-1.5, BAND - 0.2],
                [0.0, 0.14],
                light,
            );
            self.lump(
                w,
                [u - 0.3, u + 0.3],
                [BAND + 0.3, top - 0.6],
                [0.0, 0.12],
                light,
            );
        }
        for s in [-1.0, 1.0] {
            let hole = Hole {
                u: m + s * 4.55,
                ..arch(0.88, [FLOOR, 3.5])
            };
            self.archivolt(w, hole, [0.0, 0.26], 0.1, light);
        }
        // The shield, with what it says too small to read, under a small cornice.
        self.lump(
            w,
            [m - 1.0, m + 1.0],
            [top - 0.1, top + 0.95],
            [0.0, 0.22],
            light,
        );
        self.lump(
            w,
            [m - 1.25, m + 1.25],
            [top + 0.95, top + 1.12],
            [0.0, 0.4],
            light,
        );
        self.lump(w, [m - 0.8, m + 0.8], [9.0, 11.0], [0.0, 0.16], light);
        let garland = Hole::new(m, 0.75, [8.75, 9.6]);
        self.carving(w, garland, 0.18, Carving::Garland);
        // Its sides, over the roof of the wings, and the hall behind the door.
        for w in [
            Wall::new([x[1], z[0]], [x[1], z[1]]),
            Wall::new([x[0], z[1]], [x[0], z[0]]),
        ] {
            self.oblong(w, [0.0, w.long], [-1.5, top], 0.0, cream);
        }
        self.long_mouldings(
            Wall::new([x[1], z[0]], [x[1], z[0] + 4.0]),
            [0.0, 4.0],
            true,
        );
        self.long_mouldings(
            Wall::new([x[0], z[0] + 4.0], [x[0], z[0]]),
            [0.0, 4.0],
            true,
        );
        self.ridged([x[0] + 0.5, x[1] - 0.5], [z[0] + 0.9, z[1]], top + 0.1, 2.6);
        self.cuboid(x, [-1.5, FLOOR], [FACE + 0.02, BEHIND], light);
        self.cuboid(x, [BAND - 0.5, BAND - 0.02], [FACE + 0.02, BEHIND], cream);
        let back = Wall::new([x[0], BEHIND], [x[1], BEHIND]);
        let hall = [(
            Hole::new(m, 1.5, [FLOOR, 4.2]),
            Finish {
                leaf: Leaf::Iron,
                deep: 0.2,
                frame: 0.2,
                sill: false,
            },
        )];
        self.pierced_wall(back, [0.0, w.long], [FLOOR, BAND], &hall, CREAM);
        // Steps, and the walls of the ramp.
        for k in 0..5 {
            let y = FLOOR - 0.18 * f64::from(k);
            let z = FACE - 0.34 * f64::from(k + 1);
            self.cuboid(
                [MIDDLE - 3.0, MIDDLE + 3.0],
                [-1.5, y - 0.02],
                [z, FACE],
                light,
            );
        }
        for w in [
            Wall::new([x[1], FACE], [x[1], BEHIND]),
            Wall::new([x[0], BEHIND], [x[0], FACE]),
        ] {
            self.stop(w, [-0.5, BAND]);
        }
        self.stop(w, [-0.5, BAND]);
    }

    /// The two ends of the front and the wings that run back from them.
    fn sides_of_the_yard(&mut self) {
        let light = self.dressed(Stone::HostelWhite);
        for (x, outer) in [([0.8, 15.2], 3), ([89.1, 103.5], 1)] {
            let z = [0.0, 76.4];
            let walls = Wall::round(x, z);
            let holes = |w: Wall, y: P2, arched: bool| {
                let count = (w.long / 3.1).round().max(1.0) as usize;
                let hole = if arched {
                    arch(0.62, y)
                } else {
                    Hole::new(0.0, 0.56, y)
                };
                row([0.5, w.long - 0.5], count, hole, shut(0.2, 0.2))
            };
            for (y, y1, arched) in [
                ([-1.5, BAND], [2.0, 4.0], true),
                ([BAND, EAVES], [7.1, 9.2], false),
            ] {
                let h = walls.map(|w| holes(w, y1, arched));
                self.chamber(x, z, y, [&h[0], &h[1], &h[2], &h[3]], CREAM);
            }
            for (k, w) in walls.into_iter().enumerate() {
                if k == outer || k == 0 || k == 2 {
                    self.long_mouldings(w, [0.0, w.long], false);
                    for u in [0.3, w.long - 0.3] {
                        self.lump(
                            w,
                            [u - 0.3, u + 0.3],
                            [-1.0, EAVES - 0.6],
                            [0.0, 0.12],
                            light,
                        );
                    }
                } else {
                    let inside = [19.4, w.long];
                    self.lump(w, inside, [EAVES - 0.2, EAVES + 0.4], [0.0, 0.35], light);
                }
            }
            self.ridged(x, z, EAVES + 0.45, 3.5);
        }
        // The back of the front wing, over the yard.
        let w = Wall::new([89.1, 19.3], [15.2, 19.3]);
        let count = 24;
        for (y, y1) in [([-1.5, BAND], [2.0, 4.6]), ([BAND, EAVES], [7.1, 9.2])] {
            let holes = row(
                [0.0, w.long],
                count,
                Hole::new(0.0, 0.56, y1),
                shut(0.2, 0.0),
            );
            self.pierced_wall(w, [0.0, w.long], y, &holes, CREAM);
        }
        self.lump(
            w,
            [0.0, w.long],
            [EAVES - 0.2, EAVES + 0.4],
            [0.0, 0.35],
            light,
        );
        self.stop(w, [-0.5, BAND]);
    }

    /// Water in a round basin with a lower rim in front, and four statues.
    fn round_garden(&mut self, lie: Lie) {
        if !self.near {
            return;
        }
        let light = self.dressed(Stone::PalaceCarved);
        let white = self.dressed(Stone::HostelWhite);
        let water = self.trim(Trim::Paint, 0);
        let c = [MIDDLE, -11.5];
        let ground = lie(c);
        for (r, wall, y) in [(4.6, 0.45, 0.62), (2.7, 0.35, 1.45)] {
            let steps = 24;
            let at = |k: u32, r: f64, y: f64| {
                let (s, co) = (f64::from(k) * TAU / f64::from(steps)).sin_cos();
                [c[0] + r * co, ground + y, c[1] + r * s]
            };
            for k in 0..steps {
                let q = |r: f64, y: f64| (at(k, r, y), at(k + 1, r, y));
                let ((a, b), (i, j)) = (q(r, y), q(r - wall, y));
                let (d, e) = q(r, -0.4);
                let out = [a[0] + b[0] - 2.0 * c[0], 0.0, a[2] + b[2] - 2.0 * c[1]];
                self.face(Surface::Trim, &[a, b, j, i], [0.0, 1.0, 0.0], light);
                self.face(Surface::Trim, &[d, e, b, a], out, light);
                let (g, h) = q(r - wall, y - 0.25);
                self.face(Surface::Trim, &[g, h, j, i], out.map(|v| -v), light);
                let m = [c[0], ground + y - 0.2, c[1]];
                let (g, h) = q(r - wall, y - 0.2);
                self.face(Surface::Trim, &[m, g, h], [0.0, 1.0, 0.0], water);
                self.stop(
                    Wall::new([a[0], a[2]], [b[0], b[2]]),
                    [ground - 0.4, ground + y],
                );
            }
        }
        let jet = [
            [0.4, ground + 1.2],
            [0.22, ground + 1.7],
            [0.7, ground + 2.0],
            [0.75, ground + 2.12],
            [0.0, ground + 2.05],
        ];
        self.lathe(c, &jet, 12, light);
        for (dx, dz) in [(-8.4, 4.8), (8.4, 4.8), (-9.0, -5.0), (9.0, -5.0)] {
            let p = [c[0] + dx, c[1] + dz];
            let g = lie(p);
            let around = |c: f64, h: f64| [c - h, c + h];
            self.cuboid(
                around(p[0], 0.42),
                [g - 0.3, g + 0.2],
                around(p[1], 0.42),
                light,
            );
            self.cuboid(
                around(p[0], 0.3),
                [g + 0.2, g + 1.0],
                around(p[1], 0.3),
                light,
            );
            self.statue(p, g + 1.0, 1.75, white);
        }
        // Iron along the street, between posts.
        let post = self.dressed(Stone::HostelCream);
        for (a, b) in [
            ([2.0, -32.5], [40.0, -32.5]),
            ([64.0, -32.5], [98.0, -32.5]),
        ] {
            let count = 9;
            for k in 0..=count {
                let p = crate::geo::lerp(a, b, f64::from(k) / f64::from(count));
                let g = lie(p);
                let around = |c: f64, h: f64| [c - h, c + h];
                self.cuboid(
                    around(p[0], 0.22),
                    [g - 0.3, g + 2.5],
                    around(p[1], 0.22),
                    post,
                );
                self.cuboid(
                    around(p[0], 0.3),
                    [g + 2.5, g + 2.66],
                    around(p[1], 0.3),
                    white,
                );
                if k < count {
                    let q = crate::geo::lerp(a, b, f64::from(k + 1) / f64::from(count));
                    let w = Wall::new(p, q);
                    let y = (lie(p) + lie(q)) / 2.0;
                    self.lump(w, [0.0, w.long], [y - 0.4, y + 0.5], [-0.15, 0.15], post);
                    self.back(w, [0.0, w.long], [y - 0.4, y + 0.5], -0.15, post);
                    self.spears(w, [0.0, w.long], [y + 0.5, y + 2.3], 0.0);
                    self.stop(w, [y - 0.4, y + 2.3]);
                }
            }
        }
    }
}
