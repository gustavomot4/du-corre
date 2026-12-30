//! Matriz do Bom Jesus do Brás, on the Avenida Rangel Pestana: two towers with clocks,
//! a portico of paired columns and a gable with scrolls between them. The house with
//! the red roof on its left shares the outline of OpenStreetMap, and so it is here.
//! In the frame of the building; heights were measured on photos
//! (docs/radial-leste.md).

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::industrias::{Lie, arch, bays, glazed, row};
use super::masonry::{Finish, Hole, Leaf, Stone, Wall};
use super::{Model, P3};
use crate::dressing::Trim;
use crate::geo::P2;
use crate::mesh::quad;
use crate::terrain::Terrain;

const RENDER: [Stone; 2] = [Stone::MatrizRender, Stone::MatrizMoulding];
const PINK: [Stone; 2] = [Stone::MatrizRender, Stone::MatrizPink];
const PALE: [Stone; 2] = [Stone::PalaceMoulding, Stone::PalaceCarved];

/// The front, without the house beside it.
const FRONT: P2 = [11.5, 39.5];
const MIDDLE: f64 = 25.5;
/// Where the towers stand, and how high the great cornice is.
const FACE: f64 = 2.6;
const CORNICE: f64 = 17.0;

fn stained(deep: f64) -> Finish {
    Finish {
        leaf: Leaf::Stained,
        deep,
        frame: 0.18,
        sill: true,
    }
}

/// An opening onto a second wall behind the first one.
fn hollow() -> Finish {
    Finish {
        leaf: Leaf::Open,
        deep: 1.01,
        frame: 0.0,
        sill: false,
    }
}

impl Model<'_> {
    pub(super) fn matriz(&mut self, terrain: &Terrain) {
        let foot = self.f.y;
        let f = self.f;
        let lie = move |p: P2| terrain.height(f.plan(p[0], p[1])) - foot;
        self.matriz_front();
        self.portico();
        self.scrolls();
        for (x, tile) in [
            (FRONT[0] + 4.2, Stone::Lead),
            (FRONT[1] - 4.2, Stone::MatrizDome),
        ] {
            self.clock_tower([x, FACE + 4.0], tile);
        }
        self.nave_of_1896();
        self.house_of_the_square();
        self.taxi_rank(&lie);
    }

    /// The two storeys of niches and doors under the towers.
    fn matriz_front(&mut self) {
        let light = self.dressed(Stone::MatrizMoulding);
        let gold = self.dressed(Stone::MatrizGold);
        let render = self.dressed(Stone::MatrizRender);
        let none: [&[(Hole, Finish)]; 4] = [&[], &[], &[], &[]];
        let depth = [FACE + 1.3, 10.4];
        self.chamber(FRONT, depth, [-1.5, 14.0], none, RENDER);
        let across = Wall::new([FRONT[0], FACE], [FRONT[1], FACE]);
        let half = MIDDLE - FRONT[0];
        for side in [-1.0, 1.0] {
            let u = |v: f64| half + side * v;
            let mut holes: Vec<(Hole, Finish)> = [7.45, 11.6]
                .map(|v| {
                    (
                        Hole {
                            u: u(v),
                            ..arch(1.45, [0.35, 9.5])
                        },
                        hollow(),
                    )
                })
                .to_vec();
            holes.sort_by(|a, b| a.0.u.total_cmp(&b.0.u));
            let mut ends = [u(5.6), u(14.0)];
            ends.sort_by(f64::total_cmp);
            self.pierced_wall(across, ends, [-1.5, 14.0], &holes, RENDER);
            for (v, door) in [(7.45, true), (11.6, false)] {
                let u = u(v);
                let inner = Wall::new([FRONT[0], FACE + 0.36], [FRONT[1], FACE + 0.36]);
                let foot = if door { 0.35 } else { 1.5 };
                let leaf = Finish {
                    leaf: if door { Leaf::Wood } else { Leaf::Barred },
                    deep: 0.3,
                    frame: 0.26,
                    sill: !door,
                };
                let hole = Hole::new(u, 0.78, [foot, 3.7]);
                self.pierced_wall(inner, [u - 1.5, u + 1.5], [0.0, 5.4], &[(hole, leaf)], PINK);
                let niche = Hole {
                    u,
                    ..arch(0.62, [6.2, 8.4])
                };
                let open = [(niche, hollow())];
                self.pierced_wall(inner, [u - 1.5, u + 1.5], [5.4, 11.1], &open, RENDER);
                if !self.near {
                    continue;
                }
                let deep = Wall::new([FRONT[0], FACE + 1.0], [FRONT[1], FACE + 1.0]);
                self.oblong(deep, [u - 0.7, u + 0.7], [6.0, 9.2], 0.0, render);
                self.archivolt(inner, niche, [0.05, 0.30], 0.10, light);
                self.lump(inner, [u - 0.95, u + 0.95], [5.95, 6.2], [0.0, 0.34], light);
                self.lump(inner, [u - 0.6, u + 0.6], [5.7, 5.95], [0.0, 0.2], light);
                let c = inner.at(u, 0.0, -0.28);
                self.statue([c[0], c[2]], 6.2, 2.15, self.dressed(Stone::MatrizSaint));
                self.hood_of_pink(inner, u, 4.0, 1.12);
                let arch = Hole {
                    u,
                    ..arch(1.45, [0.35, 9.5])
                };
                self.archivolt(across, arch, [0.0, 0.30], 0.12, light);
                self.lump(across, [u - 0.2, u + 0.2], [10.85, 11.75], [0.0, 0.3], gold);
                self.garland(across, u, 12.6, light);
            }
            // The pilasters, with their capitals.
            for v in [5.75, 9.52, 13.55] {
                let u = u(v);
                self.lump(
                    across,
                    [u - 0.46, u + 0.46],
                    [-1.5, 1.9],
                    [0.0, 0.36],
                    render,
                );
                self.lump(across, [u - 0.4, u + 0.4], [1.9, 12.7], [0.0, 0.26], light);
                self.leafed_head(across.at(u, 0.0, 0.0), 0.44, [12.6, 13.9], gold);
            }
        }
        // Along the sides of the towers.
        for (x, turn) in [(FRONT[1], true), (FRONT[0], false)] {
            let w = if turn {
                Wall::new([x, FACE], [x, 10.4])
            } else {
                Wall::new([x, 10.4], [x, FACE])
            };
            let ends = if turn { [0.0, 1.32] } else { [6.48, 7.8] };
            self.oblong(w, ends, [-1.5, 14.0], 0.0, render);
            for u in [0.5, 7.3] {
                self.lump(w, [u - 0.4, u + 0.4], [0.0, 12.7], [0.0, 0.24], light);
            }
            if turn {
                self.archivolt(
                    w,
                    Hole {
                        u: 3.9,
                        ..arch(1.6, [0.4, 9.4])
                    },
                    [0.0, 0.34],
                    0.14,
                    light,
                );
            }
        }
        self.great_cornice(FRONT, [FACE, 10.4]);
        for x in [FRONT[0] + 0.4, FRONT[1] - 0.4] {
            self.pine_cone([x, FACE + 0.3], CORNICE, 1.5, light);
        }
    }

    /// Architrave, frieze with teeth and the cornice.
    fn great_cornice(&mut self, x: P2, z: P2) {
        let light = self.dressed(Stone::MatrizMoulding);
        let render = self.dressed(Stone::MatrizRender);
        self.cuboid(x, [13.9, 16.0], z, render);
        self.mouldings(
            x,
            z,
            &[
                ([13.9, 14.15], 0.16),
                ([14.6, 14.8], 0.22),
                ([15.95, 16.2], 0.28),
                ([16.2, 16.45], 0.62),
                ([16.45, 16.8], 0.95),
                ([16.8, CORNICE], 1.05),
            ],
            light,
        );
        for w in [
            Wall::new([x[0], z[0]], [x[1], z[0]]),
            Wall::new([x[1], z[0]], [x[1], z[1]]),
        ] {
            self.brackets(w, [0.2, w.long - 0.2], [15.72, 15.98], 0.3, 0.42, light);
        }
    }

    /// Leaves of stone round the head of a column.
    pub(super) fn leafed_head(&mut self, c: P3, r: f64, y: P2, color: [u8; 4]) {
        if !self.near {
            return;
        }
        let c = [c[0], c[2]];
        let tall = y[1] - y[0];
        let at = |k: f64, h: f64| [r * k, y[0] + tall * h];
        let profile = [
            at(0.95, 0.0),
            at(1.25, 0.12),
            at(1.0, 0.2),
            at(1.4, 0.5),
            at(1.1, 0.58),
            at(1.65, 0.86),
        ];
        self.lathe(c, &profile, if self.near { 8 } else { 4 }, color);
        let half = r * 1.42;
        let around = |k: usize| [c[k] - half, c[k] + half];
        self.cuboid(around(0), [y[0] + tall * 0.84, y[1]], around(1), color);
    }

    /// A pair of wings with a head between them.
    fn garland(&mut self, w: Wall, u: f64, y: f64, color: [u8; 4]) {
        let c = w.at(u, 0.0, 0.05);
        let ball = |r: f64| {
            [
                [0.0, y - r],
                [r * 0.8, y - r * 0.6],
                [r, y],
                [r * 0.7, y + r * 0.7],
                [0.0, y + r],
            ]
        };
        self.lathe([c[0], c[2]], &ball(0.24), 7, color);
        for s in [-1.0, 1.0] {
            self.bar(
                w.at(u + s * 0.2, y, 0.04),
                w.at(u + s * 0.95, y + 0.2, 0.04),
                0.09,
                color,
            );
            self.bar(
                w.at(u + s * 0.95, y + 0.2, 0.04),
                w.at(u + s * 1.35, y - 0.25, 0.04),
                0.06,
                color,
            );
        }
    }

    /// The rosy pediment over a door: a shelf and an arc on it.
    fn hood_of_pink(&mut self, w: Wall, u: f64, y: f64, half: f64) {
        if !self.near {
            return;
        }
        let pink = self.dressed(Stone::MatrizPink);
        let k = half / 1.12;
        self.lump(
            w,
            [u - half, u + half],
            [y, y + 0.42 * k],
            [0.0, 0.16],
            pink,
        );
        self.lump(
            w,
            [u - half * 1.1, u + half * 1.1],
            [y + 0.42 * k, y + 0.6 * k],
            [0.0, 0.36],
            pink,
        );
        let hole = Hole {
            u,
            half: half * 0.86,
            y: [y + 0.6 * k, y + 0.6 * k],
            rise: 0.46 * k,
        };
        self.archivolt(w, hole, [0.0, 0.2 * k], 0.34, pink);
        let fan: Vec<P2> = (0..=8)
            .map(|i| {
                let (s, c) = (f64::from(i) * PI / 8.0).sin_cos();
                [u + hole.half * c, hole.y[1] + hole.rise * s]
            })
            .collect();
        self.plate(w, &fan, 0.12, pink);
    }

    /// Something between a vase and a pine cone, on a small block.
    pub(super) fn pine_cone(&mut self, c: P2, y: f64, tall: f64, color: [u8; 4]) {
        if !self.near {
            return;
        }
        let at = |r: f64, h: f64| [r * tall, y + h * tall];
        let around = |k: usize| [c[k] - 0.26 * tall, c[k] + 0.26 * tall];
        self.cuboid(around(0), [y, y + 0.3 * tall], around(1), color);
        let profile = [
            at(0.1, 0.3),
            at(0.08, 0.38),
            at(0.22, 0.55),
            at(0.2, 0.72),
            at(0.1, 0.9),
            at(0.0, 1.0),
        ];
        self.lathe(c, &profile, if self.near { 8 } else { 4 }, color);
    }

    /// The middle: two pairs of columns, the arch with the rose window and the
    /// pediment over them.
    fn portico(&mut self) {
        let light = self.dressed(Stone::MatrizMoulding);
        let render = self.dressed(Stone::MatrizRender);
        let gold = self.dressed(Stone::MatrizGold);
        let across = Wall::new([FRONT[0], FACE], [FRONT[1], FACE]);
        let u = MIDDLE - FRONT[0];
        let arched = Hole {
            u,
            ..arch(2.75, [0.35, 9.4])
        };
        self.pierced_wall(
            across,
            [u - 5.6, u + 5.6],
            [-1.5, 14.0],
            &[(arched, hollow())],
            RENDER,
        );
        let inner = Wall::new([FRONT[0], FACE + 0.7], [FRONT[1], FACE + 0.7]);
        let door = Hole::new(u, 1.15, [0.35, 4.9]);
        let wood = Finish {
            leaf: Leaf::Wood,
            deep: 0.3,
            frame: 0.34,
            sill: false,
        };
        self.pierced_wall(
            inner,
            [u - 2.8, u + 2.8],
            [0.0, 12.3],
            &[(door, wood)],
            PINK,
        );
        self.rose_window(inner, [u, 9.4], 1.42);
        self.hood_of_pink(inner, u, 5.3, 2.0);
        self.archivolt(across, arched, [0.0, 0.42], 0.16, light);
        self.archivolt(
            inner,
            Hole {
                u,
                ..arch(2.1, [9.3, 9.4])
            },
            [0.0, 0.4],
            0.14,
            light,
        );
        self.lump(
            across,
            [u - 0.28, u + 0.28],
            [12.1, 13.3],
            [0.0, 0.34],
            gold,
        );
        // The steps, as wide as the columns.
        for (k, z) in [(0, -0.9), (1, -0.45)] {
            let y = 0.12 + 0.12 * f64::from(k);
            self.cuboid([MIDDLE - 5.9, MIDDLE + 5.9], [-1.5, y], [z, FACE], light);
        }
        for side in [-1.0, 1.0] {
            let pair = [3.45, 5.0].map(|v| MIDDLE + side * v);
            let ends = [pair[0].min(pair[1]) - 0.8, pair[0].max(pair[1]) + 0.8];
            for x in pair {
                let around = |c: f64, h: f64| [c - h, c + h];
                self.cuboid(around(x, 0.74), [-1.5, 2.1], around(1.0, 0.74), render);
                self.cuboid(around(x, 0.82), [2.1, 2.3], around(1.0, 0.82), light);
                self.shaft([x, 1.0], 0.55, [2.3, 12.4], render);
                self.leafed_head([x, 0.0, 1.0], 0.5, [12.4, 13.9], gold);
            }
            // The entablature comes forward over each pair.
            self.great_cornice(ends, [0.3, FACE]);
        }
        self.great_cornice([MIDDLE - 5.8, MIDDLE + 5.8], [1.0, FACE]);
        self.pediment(
            Wall::new([MIDDLE - 7.0, 0.1], [MIDDLE + 7.0, 0.1]),
            CORNICE,
            4.3,
            3.4,
        );
    }

    /// A column that swells a little, on a round foot.
    fn shaft(&mut self, c: P2, r: f64, y: P2, color: [u8; 4]) {
        let sides = if self.near { 14 } else { 6 };
        let profile = [
            [r * 1.3, y[0]],
            [r * 1.32, y[0] + 0.16],
            [r * 1.12, y[0] + 0.26],
            [r * 1.2, y[0] + 0.36],
            [r, y[0] + 0.5],
            [r * 0.98, y[0] + (y[1] - y[0]) * 0.4],
            [r * 0.84, y[1]],
        ];
        self.lathe(c, &profile, sides, color);
    }

    /// Coloured glass in a round frame.
    fn rose_window(&mut self, w: Wall, c: P2, r: f64) {
        let light = self.dressed(Stone::MatrizMoulding);
        let glass = self.sized(Trim::Joinery, Leaf::Stained as u8, r);
        let n = w.normal();
        let steps = if self.near { 20 } else { 8 };
        let at = |k: u32, r: f64| {
            let (s, co) = (f64::from(k) * TAU / f64::from(steps)).sin_cos();
            [c[0] + r * co, c[1] + r * s]
        };
        for k in 0..steps {
            let v = [c, at(k, r), at(k + 1, r)].map(|p| {
                self.vertex(
                    w.at(p[0], p[1], 0.03),
                    n,
                    [p[0] - c[0], p[1] - c[1] + r],
                    glass,
                )
            });
            self.block.draw(Surface::Trim, v);
            let band = [at(k, r), at(k + 1, r), at(k + 1, r + 0.26), at(k, r + 0.26)];
            self.plate(w, &band, 0.14, light);
        }
        if self.near {
            for k in 0..8 {
                let p = at(k * steps / 8, r);
                self.bar(w.at(c[0], c[1], 0.08), w.at(p[0], p[1], 0.08), 0.045, light);
            }
        }
    }

    /// A triangle over a wall with sloping cornices, `deep` metres from front to back.
    fn pediment(&mut self, w: Wall, y: f64, rise: f64, deep: f64) {
        let light = self.dressed(Stone::MatrizMoulding);
        let render = self.dressed(Stone::MatrizRender);
        let half = w.long / 2.0;
        self.plate(
            w,
            &[[0.4, y], [w.long - 0.4, y], [half, y + rise]],
            -0.75,
            render,
        );
        const THICK: f64 = 0.62;
        for (a, dir) in [(0.0, 1.0), (w.long, -1.0)] {
            let line = |u: f64, up: f64| {
                let k = ((u - a) * dir / half).clamp(0.0, 1.0);
                [u, y + rise * k + up]
            };
            let ridge = half;
            for (out, low, thick) in [(0.0, 0.18, THICK), (-0.38, -0.2, 0.4)] {
                let face = [
                    line(a, low),
                    line(ridge, low),
                    line(ridge, low + thick),
                    line(a, low + thick),
                ];
                self.plate(w, &face, out, light);
                let under = [
                    w.at(a, face[0][1], out),
                    w.at(ridge, face[1][1], out),
                    w.at(ridge, face[1][1], -0.75),
                    w.at(a, face[0][1], -0.75),
                ];
                self.face(Surface::Trim, &under, [0.0, -1.0, 0.0], light);
            }
            let top = [
                w.at(a, y + 0.18 + THICK, 0.0),
                w.at(ridge, y + rise + 0.18 + THICK, 0.0),
                w.at(ridge, y + rise + 0.18 + THICK, -deep),
                w.at(a, y + 0.18 + THICK, -deep),
            ];
            self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], light);
            if self.near {
                let count = 11;
                for k in 0..count {
                    let p = line(
                        a + dir * half * (f64::from(k) + 0.7) / f64::from(count),
                        -0.42,
                    );
                    self.lump(
                        w,
                        [p[0] - 0.13, p[0] + 0.13],
                        [p[1], p[1] + 0.3],
                        [-0.75, -0.42],
                        light,
                    );
                }
            }
        }
        // An eye in a triangle.
        let c = [half, y + rise * 0.36];
        let ring = Hole {
            u: c[0],
            half: 0.62,
            y: [c[1], c[1]],
            rise: 0.62,
        };
        let far = Wall::new(
            [w.at(0.0, 0.0, -0.75)[0], w.at(0.0, 0.0, -0.75)[2]],
            [w.at(w.long, 0.0, -0.75)[0], w.at(w.long, 0.0, -0.75)[2]],
        );
        self.archivolt(far, ring, [0.0, 0.16], 0.1, light);
        self.plate(
            far,
            &[
                [c[0] - 0.42, c[1] + 0.02],
                [c[0] + 0.42, c[1] + 0.02],
                [c[0], c[1] + 0.5],
            ],
            0.08,
            light,
        );
    }

    /// The gable behind the pediment, whose sides curl up to the statue.
    fn scrolls(&mut self) {
        let light = self.dressed(Stone::MatrizMoulding);
        let render = self.dressed(Stone::MatrizRender);
        let gold = self.dressed(Stone::MatrizGold);
        let z = [FACE + 0.7, FACE + 1.8];
        let w = Wall::new([MIDDLE - 6.0, z[0]], [MIDDLE + 6.0, z[0]]);
        let behind = Wall::new([MIDDLE + 6.0, z[1]], [MIDDLE - 6.0, z[1]]);
        let steps = if self.near { 9 } else { 3 };
        // Half of the outline, from the edge to the middle.
        let mut line = vec![[4.6, 23.2], [2.9, 23.2]];
        for k in 1..=steps {
            let (s, c) = (f64::from(k) * PI / 2.0 / f64::from(steps)).sin_cos();
            line.push([2.9 - 1.75 * s, 23.2 + 2.9 * (1.0 - c)]);
        }
        line.extend([[1.15, 27.0], [0.0, 27.0]]);
        for side in [-1.0, 1.0] {
            for p in line.windows(2) {
                let (a, b) = (p[0], p[1]);
                let u = |v: f64| 6.0 + side * v;
                if (a[0] - b[0]).abs() > 1e-6 {
                    for (w, flip) in [(w, 1.0), (behind, -1.0)] {
                        let u = |v: f64| 6.0 + side * flip * v;
                        let piece = [
                            [u(a[0]), CORNICE],
                            [u(b[0]), CORNICE],
                            [u(b[0]), b[1]],
                            [u(a[0]), a[1]],
                        ];
                        self.plate(w, &piece, 0.0, render);
                    }
                }
                let top = [
                    w.at(u(a[0]), a[1], 0.18),
                    w.at(u(b[0]), b[1], 0.18),
                    w.at(u(b[0]), b[1], -1.25),
                    w.at(u(a[0]), a[1], -1.25),
                ];
                self.face(Surface::Trim, &top, [side, 1.0, 0.0], light);
                if self.near {
                    let edge = [
                        w.at(u(a[0]), a[1] - 0.24, 0.18),
                        w.at(u(b[0]), b[1] - 0.24, 0.18),
                        w.at(u(b[0]), b[1], 0.18),
                        w.at(u(a[0]), a[1], 0.18),
                    ];
                    self.face(Surface::Trim, &edge, [0.0, 0.0, -1.0], light);
                }
            }
            // A small temple of two columns with an urn over each.
            let c = MIDDLE + side * 4.55;
            let around = |c: f64, h: f64| [c - h, c + h];
            self.cuboid(around(c, 1.15), [CORNICE, 20.4], [z[0] - 0.7, z[1]], render);
            self.cuboid(around(c, 0.7), [20.4, 23.0], [z[0] + 0.1, z[1]], render);
            for x in [c - 0.72, c + 0.72] {
                if !self.near {
                    break;
                }
                self.shaft([x, z[0] - 0.25], 0.26, [20.4, 22.5], render);
                self.leafed_head([x, 0.0, z[0] - 0.25], 0.24, [22.5, 23.0], gold);
                self.pine_cone([x, z[0]], 24.0, 1.5, light);
            }
            self.cuboid(around(c, 1.2), [23.0, 23.6], [z[0] - 0.65, z[1]], render);
            self.cuboid(
                around(c, 1.4),
                [23.6, 24.0],
                [z[0] - 0.9, z[1] + 0.2],
                light,
            );
        }
        let ring = Hole {
            u: 6.0,
            half: 0.7,
            y: [24.2, 24.2],
            rise: 0.7,
        };
        self.archivolt(w, ring, [0.0, 0.2], 0.12, light);
        let around = |h: f64| [MIDDLE - h, MIDDLE + h];
        self.cuboid(around(1.4), [26.8, 27.15], [z[0] - 0.25, z[1] + 0.2], light);
        self.cuboid(around(0.75), [27.15, 28.3], z, render);
        self.cuboid(around(0.95), [28.3, 28.55], [z[0] - 0.2, z[1] + 0.2], light);
        // Christ with the cross.
        let bronze = self.dressed(Stone::MatrizChrist);
        let c = [MIDDLE, (z[0] + z[1]) / 2.0];
        self.statue(c, 28.55, 3.6, bronze);
        if self.near {
            let at = |x: f64, y: f64| [c[0] + x, 28.55 + y, c[1] - 0.25];
            self.bar(at(-0.38, 2.5), at(-0.72, 3.1), 0.09, bronze);
            self.bar(at(0.38, 2.5), at(0.62, 2.7), 0.09, bronze);
            self.bar(at(0.45, 1.2), at(0.72, 4.5), 0.045, bronze);
            self.bar(at(0.42, 3.95), at(0.98, 3.9), 0.045, bronze);
        }
    }

    /// Windows of coloured glass, then a clock on each side, then eight arches and a
    /// dome with a cross.
    fn clock_tower(&mut self, c: P2, tile: Stone) {
        let light = self.dressed(Stone::MatrizMoulding);
        let render = self.dressed(Stone::MatrizRender);
        let around = |h: f64| ([c[0] - h, c[0] + h], [c[1] - h, c[1] + h]);
        let (x, z) = around(3.85);
        self.cuboid(x, [CORNICE, 18.4], z, render);
        self.mouldings(x, z, &[([18.2, 18.5], 0.12)], light);
        let none: [&[(Hole, Finish)]; 4] = [&[], &[], &[], &[]];
        let (x, z) = around(3.55);
        let pair = [2.6, 4.5].map(|u| {
            (
                Hole {
                    u,
                    ..arch(0.72, [19.3, 22.1])
                },
                Finish {
                    frame: 0.0,
                    ..stained(0.35)
                },
            )
        });
        self.chamber(x, z, [18.4, 25.0], [&pair[..]; 4], RENDER);
        for w in Wall::round(x, z) {
            let over = Hole {
                u: 3.55,
                ..arch(1.85, [19.2, 22.1])
            };
            self.archivolt(w, over, [0.0, 0.34], 0.16, light);
            for u in [0.42, 6.68] {
                self.lump(w, [u - 0.4, u + 0.4], [18.5, 24.3], [0.0, 0.2], light);
                self.lump(w, [u - 0.5, u + 0.5], [24.0, 24.9], [0.0, 0.32], light);
            }
            self.lump(w, [3.4, 3.7], [19.2, 22.2], [0.0, 0.16], light);
            self.lump(w, [1.6, 5.5], [18.95, 19.25], [0.0, 0.3], light);
            self.brackets(w, [0.2, w.long - 0.2], [25.0, 25.3], 0.3, 0.42, light);
        }
        let cornice = |y: f64| {
            [
                ([y, y + 0.25], 0.16),
                ([y + 0.25, y + 0.55], 0.36),
                ([y + 0.55, y + 0.9], 0.66),
                ([y + 0.9, y + 1.05], 0.74),
            ]
        };
        self.mouldings(x, z, &cornice(25.0), light);
        let (x, z) = around(3.15);
        self.chamber(x, z, [26.0, 30.6], none, RENDER);
        for w in Wall::round(x, z) {
            self.clock_on(w, [3.15, 28.25], 1.12);
            for u in [0.4, 5.9] {
                self.lump(w, [u - 0.36, u + 0.36], [26.1, 30.4], [0.0, 0.18], light);
            }
        }
        self.mouldings(x, z, &cornice(30.6), light);
        for w in Wall::round(x, z) {
            if !self.near {
                break;
            }
            // A low gable over each clock.
            let at = |u: f64| w.long / 2.0 + u;
            self.plate(
                w,
                &[[at(-1.7), 31.65], [at(1.7), 31.65], [at(0.0), 32.45]],
                0.5,
                light,
            );
            let roof = |s: f64| {
                [
                    w.at(at(s * 1.7), 31.65, 0.5),
                    w.at(at(0.0), 32.45, 0.5),
                    w.at(at(0.0), 32.45, -0.6),
                    w.at(at(s * 1.7), 31.65, -0.6),
                ]
            };
            for s in [-1.0, 1.0] {
                self.face(Surface::Trim, &roof(s), [0.0, 1.0, 0.0], light);
            }
        }
        for (i, k) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            self.pine_cone([x[i], z[k]], 31.65, 1.3, light);
        }
        self.eight_arches(c, tile);
    }

    /// Eight arches under a dome.
    fn eight_arches(&mut self, c: P2, tile: Stone) {
        let light = self.dressed(Stone::MatrizMoulding);
        let corner = |k: usize, r: f64| {
            let (s, co) = ((k as f64 + 0.5) * TAU / 8.0).sin_cos();
            [c[0] + r * co, c[1] + r * s]
        };
        let ring = |m: &mut Self, r: f64, y: P2| {
            m.lathe(
                c,
                &[[0.0, y[0]], [r, y[0]], [r, y[1]], [0.0, y[1]]],
                8,
                light,
            )
        };
        ring(self, 2.75, [31.6, 32.5]);
        for k in 0..8 {
            let w = Wall::new(corner(k, 2.55), corner(k + 1, 2.55));
            let hole = Hole {
                u: w.long / 2.0,
                ..arch(0.52, [33.2, 35.5])
            };
            let dark = Finish {
                leaf: Leaf::Open,
                deep: 0.3,
                frame: 0.16,
                sill: false,
            };
            self.pierced_wall(w, [0.0, w.long], [32.5, 37.0], &[(hole, dark)], RENDER);
            for u in [0.12, w.long - 0.12] {
                self.lump(w, [u - 0.12, u + 0.12], [32.6, 36.8], [0.0, 0.14], light);
            }
        }
        for (r, y) in [
            (2.95, [37.0, 37.25]),
            (3.15, [37.25, 37.55]),
            (2.6, [37.55, 38.0]),
        ] {
            ring(self, r, y);
        }
        let dome: Vec<P2> = (0..=6)
            .map(|k| {
                let (s, co) = (f64::from(k) * PI / 12.0).sin_cos();
                [2.45 * co, 38.0 + 2.6 * s]
            })
            .collect();
        self.lathe(c, &dome, if self.near { 16 } else { 8 }, self.dressed(tile));
        let iron = self.dressed(Stone::Lead);
        self.lathe(
            c,
            &[[0.4, 40.5], [0.3, 40.8], [0.42, 41.1], [0.0, 41.4]],
            8,
            iron,
        );
        let at = |x: f64, y: f64| [c[0] + x, y, c[1]];
        self.bar(at(0.0, 41.2), at(0.0, 43.4), 0.07, iron);
        self.bar(at(-0.62, 42.6), at(0.62, 42.6), 0.07, iron);
    }

    /// A clock with a round frame on any wall.
    pub(super) fn clock_on(&mut self, w: Wall, c: P2, r: f64) {
        let light = self.dressed(Stone::MatrizMoulding);
        let steps = if self.near { 20 } else { 8 };
        let at = |k: u32, r: f64| {
            let (s, co) = (f64::from(k) * TAU / f64::from(steps)).sin_cos();
            [c[0] + r * co, c[1] + r * s]
        };
        for k in 0..steps {
            let band = [at(k, r), at(k + 1, r), at(k + 1, r * 1.4), at(k, r * 1.4)];
            self.plate(w, &band, 0.16, light);
        }
        let clock = self.trim(Trim::Clock, 1);
        let n = w.normal();
        let v = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|p: P2| {
            let at = w.at(c[0] + p[0] * r, c[1] + p[1] * r, 0.10);
            self.vertex(at, n, [(p[0] + 1.0) / 2.0, (p[1] + 1.0) / 2.0], clock)
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }

    /// The body of the church behind its front.
    fn nave_of_1896(&mut self) {
        let light = self.dressed(Stone::MatrizMoulding);
        for (x, z, tall, rise, windows) in [
            ([19.7, 34.7], [10.4, 35.0], 14.6, 4.2, [0, 5, 0, 5]),
            ([12.8, 38.0], [35.0, 45.4], 14.6, 3.6, [0, 2, 0, 2]),
            ([15.4, 36.1], [45.4, 57.0], 11.6, 4.0, [0, 2, 4, 2]),
        ] {
            let walls = Wall::round(x, z);
            let holes = [0, 1, 2, 3].map(|k| {
                let long = walls[k].long;
                match windows[k] {
                    0 => Vec::new(),
                    count => row(
                        [0.6, long - 0.6],
                        count,
                        arch(0.8, [6.2, 9.0]),
                        stained(0.3),
                    ),
                }
            });
            let holes = [&holes[0][..], &holes[1][..], &holes[2][..], &holes[3][..]];
            self.chamber(x, z, [-1.5, tall], holes, RENDER);
            for (w, count) in walls.into_iter().zip(windows) {
                if count > 0 && self.near {
                    for k in 0..=count {
                        let u = 0.6 + (w.long - 1.2) * k as f64 / count as f64;
                        self.lump(
                            w,
                            [u - 0.35, u + 0.35],
                            [-1.0, tall - 0.8],
                            [0.0, 0.22],
                            light,
                        );
                    }
                }
            }
            self.mouldings(
                x,
                z,
                &[([tall - 0.8, tall - 0.5], 0.2), ([tall - 0.3, tall], 0.5)],
                light,
            );
            self.ridged(x, z, tall, rise);
        }
    }

    /// Three storeys beside the church, with balconies under a steep red roof.
    fn house_of_the_square(&mut self) {
        let (x, z) = ([0.2, 11.0], [3.4, 18.2]);
        let light = self.dressed(Stone::PalaceCarved);
        let long = x[1] - x[0];
        let open = |y: P2| {
            let tall = glazed(0.25, 0.16);
            row(
                [0.7, long - 0.7],
                3,
                Hole::new(0.0, 0.55, y),
                Finish {
                    leaf: Leaf::Louvres,
                    ..tall
                },
            )
        };
        let shops = row(
            [0.4, long - 0.4],
            3,
            Hole::new(0.0, 1.35, [0.1, 3.1]),
            Finish {
                leaf: Leaf::Iron,
                deep: 0.2,
                frame: 0.0,
                sill: false,
            },
        );
        let side = |y: P2| {
            row(
                [1.0, z[1] - z[0] - 1.0],
                4,
                Hole::new(0.0, 0.5, y),
                glazed(0.2, 0.12),
            )
        };
        self.chamber(x, z, [-1.5, 3.9], [&shops, &[], &[], &[]], PALE);
        for (y, h) in [([3.9, 7.4], [4.2, 6.5]), ([7.4, 10.9], [7.7, 10.0])] {
            let (front, left) = (open(h), side([h[0] + 0.8, h[1]]));
            self.chamber(x, z, y, [&front, &[], &[], &left], PALE);
            let w = Wall::new([x[0], z[0]], [x[1], z[0]]);
            for u in bays([0.7, long - 0.7], 3) {
                self.lump(
                    w,
                    [u - 1.0, u + 1.0],
                    [h[0] - 0.24, h[0] - 0.04],
                    [0.0, 0.85],
                    light,
                );
                for s in [-0.75, 0.75] {
                    self.lump(
                        w,
                        [u + s - 0.1, u + s + 0.1],
                        [h[0] - 0.7, h[0] - 0.24],
                        [0.0, 0.55],
                        light,
                    );
                }
                if self.near {
                    let p = |u: f64, out: f64| {
                        let q = w.at(u, 0.0, out);
                        [q[0], q[2]]
                    };
                    self.balustrade(p(u - 0.98, 0.8), p(u + 0.98, 0.8), h[0] - 0.04);
                    self.balustrade(p(u - 0.98, 0.0), p(u - 0.98, 0.8), h[0] - 0.04);
                    self.balustrade(p(u + 0.98, 0.8), p(u + 0.98, 0.0), h[0] - 0.04);
                }
            }
        }
        self.mouldings(
            x,
            z,
            &[
                ([3.7, 3.95], 0.14),
                ([7.3, 7.5], 0.1),
                ([10.5, 10.75], 0.2),
                ([10.75, 11.1], 0.55),
            ],
            light,
        );
        self.leaded_roof(x, z, 11.1, 3.4, 1.7, Trim::Clay);
        let w = Wall::new([x[0], z[0]], [x[1], z[0]]);
        self.moved_dormer(w, 11.3);
    }

    fn moved_dormer(&mut self, w: Wall, y: f64) {
        for u in [3.4, 7.4] {
            let p = |v: f64| {
                let q = w.at(v, 0.0, -0.3);
                [q[0], q[2]]
            };
            self.dormer(
                Wall::new(p(u - 0.8), p(u + 0.8)),
                y,
                1.7,
                1.6,
                Stone::PalaceMoulding,
            );
        }
    }

    /// Where the taxis of the square wait: a roof on four posts, with a bench.
    fn taxi_rank(&mut self, lie: Lie) {
        if !self.near {
            return;
        }
        let wood = self.dressed(Stone::MatrizPink);
        let dark = self.dressed(Stone::PalaceBrick);
        let (x, z) = ([29.0, 34.2], [-17.0, -15.2]);
        let g = lie([31.6, -16.1]) + 0.12;
        for x in [x[0] + 0.2, x[1] - 0.2] {
            for z in [z[0] + 0.2, z[1] - 0.2] {
                self.cuboid(
                    [x - 0.06, x + 0.06],
                    [g - 0.4, g + 2.4],
                    [z - 0.06, z + 0.06],
                    dark,
                );
            }
        }
        self.mansard(
            [x[0] - 0.3, x[1] + 0.3],
            [z[0] - 0.3, z[1] + 0.3],
            g + 2.55,
            0.55,
            1.15,
            Trim::Clay,
        );
        self.cuboid(
            [x[0] - 0.25, x[1] + 0.25],
            [g + 2.38, g + 2.56],
            [z[0] - 0.25, z[1] + 0.25],
            wood,
        );
        self.cuboid(
            [x[0] + 0.5, x[1] - 0.5],
            [g + 0.42, g + 0.5],
            [z[1] - 0.6, z[1] - 0.2],
            wood,
        );
        for x in [x[0] + 0.8, x[1] - 0.8] {
            self.cuboid(
                [x - 0.05, x + 0.05],
                [g - 0.2, g + 0.42],
                [z[1] - 0.55, z[1] - 0.25],
                dark,
            );
        }
    }
}
