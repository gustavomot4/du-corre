//! São José do Belém, 1897, in the middle of its square: two slender towers with
//! spires, a gable between them, arches of striped stone and Saint Joseph on a rock.
//! In the frame of the building, from the outline of OpenStreetMap; heights were
//! measured on photos (docs/radial-leste.md).

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::Model;
use super::industrias::{Lie, arch, row};
use super::masonry::{Finish, Hole, Leaf, Stone, Wall};
use crate::geo::P2;
use crate::terrain::Terrain;

const CREAM: [Stone; 2] = [Stone::BelemCream, Stone::BelemRed];
/// The width of the front and the middle of it.
const WIDE: f64 = 18.4;
const MIDDLE: f64 = WIDE / 2.0;
const NONE: [&[(Hole, Finish)]; 4] = [&[], &[], &[], &[]];

fn glass(frame: f64) -> Finish {
    Finish {
        leaf: Leaf::Stained,
        deep: 0.3,
        frame,
        sill: true,
    }
}

impl Model<'_> {
    pub(super) fn belem(&mut self, terrain: &Terrain) {
        let foot = self.f.y;
        let f = self.f;
        let lie = move |p: P2| terrain.height(f.plan(p[0], p[1])) - foot;
        self.belem_front();
        for x in [2.3, WIDE - 2.3] {
            self.slender_tower([x, 4.3]);
        }
        self.belem_body();
        self.saint_on_a_rock(&lie);
    }

    /// Stones of two colours in turn round the head of an opening.
    fn striped(&mut self, w: Wall, h: Hole, off: P2, out: f64) {
        if !self.near {
            return;
        }
        let colors = [Stone::BelemRed, Stone::BelemCream].map(|s| self.dressed(s));
        let steps = 13;
        let at = |k: f64, off: f64| {
            let (s, c) = (k * PI / f64::from(steps)).sin_cos();
            [h.u - (h.half + off) * c, h.y[1] + (h.rise + off) * s]
        };
        for k in 0..steps {
            let (a, b) = (f64::from(k), f64::from(k + 1));
            let piece = [at(a, off[0]), at(b, off[0]), at(b, off[1]), at(a, off[1])];
            self.plate(w, &piece, out, colors[k as usize % 2]);
        }
        let hole = Hole { ..h };
        self.archivolt(w, hole, [off[1], off[1] + 0.09], out + 0.04, colors[0]);
    }

    /// Small arches side by side under a sloping or a level cornice.
    fn small_arches(&mut self, w: Wall, a: P2, b: P2) {
        if !self.near {
            return;
        }
        let red = self.dressed(Stone::BelemRed);
        let count = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.62).round().max(1.0);
        for k in 0..count as usize {
            let t = (k as f64 + 0.5) / count;
            let (u, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            self.lump(w, [u - 0.09, u + 0.09], [y - 0.5, y], [0.0, 0.12], red);
        }
    }

    /// The gable, the door in its round arches and three windows over it.
    fn belem_front(&mut self) {
        let cream = self.dressed(Stone::BelemCream);
        let red = self.dressed(Stone::BelemRed);
        let (x, z) = ([4.0, WIDE - 4.0], 0.7);
        let w = Wall::new([x[0], z], [x[1], z]);
        let m = MIDDLE - x[0];
        let door = Hole {
            u: m,
            ..arch(1.15, [0.3, 3.4])
        };
        let wood = Finish {
            leaf: Leaf::Wood,
            deep: 0.9,
            frame: 0.0,
            sill: false,
        };
        self.pierced_wall(w, [0.0, w.long], [-1.5, 7.4], &[(door, wood)], CREAM);
        for (k, off) in [0.12, 0.62, 1.12].into_iter().enumerate() {
            let out = 0.12 + 0.12 * k as f64;
            self.striped(w, door, [off, off + 0.42], out);
        }
        for s in [-1.0, 1.0] {
            for v in [1.45, 1.95, 2.45] {
                let u = m + s * v;
                self.lump(w, [u - 0.13, u + 0.13], [0.0, 3.3], [0.0, 0.2], cream);
                self.lump(w, [u - 0.2, u + 0.2], [3.2, 3.45], [0.0, 0.28], red);
            }
        }
        let trio = [
            (
                Hole {
                    u: m - 1.7,
                    ..arch(0.45, [8.8, 11.6])
                },
                glass(0.14),
            ),
            (
                Hole {
                    u: m,
                    ..arch(0.62, [8.8, 13.2])
                },
                glass(0.14),
            ),
            (
                Hole {
                    u: m + 1.7,
                    ..arch(0.45, [8.8, 11.6])
                },
                glass(0.14),
            ),
        ];
        self.pierced_wall(w, [0.0, w.long], [7.4, 15.0], &trio, CREAM);
        for (h, _) in trio {
            self.striped(w, h, [0.16, 0.5], 0.08);
        }
        self.lump(w, [0.0, w.long], [7.2, 7.4], [0.0, 0.2], red);
        self.lump(w, [m - 3.4, m + 3.4], [7.55, 8.2], [0.0, 0.05], cream);
        self.lump(w, [m - 2.6, m + 2.6], [8.55, 8.75], [0.0, 0.18], red);
        // The gable, with its slopes and a cross.
        let (low, high) = (15.0, 19.6);
        self.plate(w, &[[0.0, low], [w.long, low], [m, high]], 0.0, cream);
        let behind = Wall::new([x[1], z + 1.0], [x[0], z + 1.0]);
        self.plate(behind, &[[0.0, low], [w.long, low], [m, high]], 0.0, cream);
        for s in [-1.0, 1.0] {
            let edge = [m + s * (m + 0.15), low - 0.15];
            let line = |t: f64, up: f64| {
                [
                    edge[0] + (m - edge[0]) * t,
                    edge[1] + (high - edge[1]) * t + up,
                ]
            };
            let band = [
                line(0.0, 0.0),
                line(1.0, 0.0),
                line(1.0, 0.42),
                line(0.0, 0.42),
            ];
            self.plate(w, &band, 0.26, red);
            let q = |p: P2, out: f64| w.at(p[0], p[1], out);
            let top = [
                q(band[3], 0.26),
                q(band[2], 0.26),
                q(band[2], -1.2),
                q(band[3], -1.2),
            ];
            self.face(Surface::Trim, &top, [0.0, 1.0, 0.0], red);
            let under = [
                q(band[0], 0.26),
                q(band[1], 0.26),
                q(band[1], 0.0),
                q(band[0], 0.0),
            ];
            self.face(Surface::Trim, &under, [0.0, -1.0, 0.0], red);
            let (a, b) = if s < 0.0 {
                (line(0.05, 0.0), line(0.97, 0.0))
            } else {
                (line(0.97, 0.0), line(0.05, 0.0))
            };
            self.small_arches(w, a, b);
        }
        self.lump(w, [m - 1.1, m + 1.1], [15.4, 15.6], [0.0, 0.14], red);
        self.plate(w, &[[m - 1.0, 15.6], [m + 1.0, 15.6], [m, 16.9]], 0.06, red);
        let at = |u: f64, y: f64| w.at(m + u, y, -0.4);
        self.bar(at(0.0, 19.9), at(0.0, 21.6), 0.09, red);
        self.bar(at(-0.5, 21.0), at(0.5, 21.0), 0.09, red);
        // What stands behind it as far as the towers.
        self.cuboid(x, [-1.5, 15.0], [z + 1.0, 7.0], cream);
        for k in 0..2 {
            let deep = 0.5 + 0.4 * f64::from(2 - k);
            let y = 0.15 * f64::from(k + 1);
            self.cuboid(
                [MIDDLE - 2.8, MIDDLE + 2.8],
                [-1.0, y],
                [z - deep, z],
                cream,
            );
        }
        self.stop(w, [-0.5, 7.0]);
    }

    /// Square up to the roof, then eight sides with an opening in each, and a spire.
    fn slender_tower(&mut self, c: P2) {
        let cream = self.dressed(Stone::BelemCream);
        let red = self.dressed(Stone::BelemRed);
        let half = 2.2;
        let around = |h: f64| ([c[0] - h, c[0] + h], [c[1] - h, c[1] + h]);
        let (x, z) = around(half);
        let low = [(
            Hole {
                u: half,
                ..arch(0.55, [2.2, 4.6])
            },
            glass(0.16),
        )];
        let pair = [half - 0.55, half + 0.55].map(|u| {
            (
                Hole {
                    u,
                    ..arch(0.34, [9.0, 13.2])
                },
                glass(0.0),
            )
        });
        self.chamber(x, z, [-1.5, 7.4], [&low[..]; 4], CREAM);
        self.chamber(x, z, [7.4, 16.6], [&pair[..]; 4], CREAM);
        for w in Wall::round(x, z) {
            self.striped(w, low[0].0, [0.18, 0.5], 0.08);
            let over = Hole {
                u: half,
                ..arch(1.05, [9.0, 13.4])
            };
            self.striped(w, over, [0.0, 0.38], 0.12);
            for s in [-1.0, 1.0] {
                let u = half + s * 1.24;
                self.lump(w, [u - 0.2, u + 0.2], [8.8, 13.4], [0.0, 0.12], red);
            }
            self.lump(w, [half - 0.2, half + 0.2], [9.0, 13.4], [0.0, 0.1], cream);
            self.lump(w, [half - 1.5, half + 1.5], [8.6, 8.85], [0.0, 0.2], red);
            // Four leaves cut through the stone.
            if !self.near {
                continue;
            }
            for (du, dy) in [(0.0, 0.27), (0.0, -0.27), (0.27, 0.0), (-0.27, 0.0)] {
                let dark = self.dressed(Stone::Lead);
                let ring: Vec<P2> = (0..8)
                    .map(|k| {
                        let (s, co) = (f64::from(k) * TAU / 8.0).sin_cos();
                        [half + du + 0.24 * co, 14.0 + dy + 0.24 * s]
                    })
                    .collect();
                self.plate(w, &ring, 0.05, dark);
            }
            for u in [0.3, 2.0 * half - 0.3] {
                self.lump(w, [u - 0.36, u + 0.36], [-1.0, 7.2], [0.0, 0.34], cream);
                self.lump(w, [u - 0.32, u + 0.32], [7.4, 16.0], [0.0, 0.2], cream);
                self.lump(w, [u - 0.36, u + 0.36], [0.0, 0.7], [0.0, 0.42], red);
            }
            self.lump(w, [0.0, w.long], [7.15, 7.4], [0.0, 0.42], red);
            // A small gable on each side.
            self.lump(w, [-0.1, w.long + 0.1], [16.4, 16.65], [0.0, 0.26], red);
            self.small_arches(w, [0.6, 16.4], [w.long - 0.6, 16.4]);
            self.plate(w, &[[0.0, 16.6], [w.long, 16.6], [half, 19.0]], 0.1, cream);
            for s in [-1.0, 1.0] {
                let foot = [half + s * (half + 0.15), 16.6];
                let p = |t: f64, up: f64| [foot[0] + (half - foot[0]) * t, foot[1] + 2.5 * t + up];
                self.plate(
                    w,
                    &[p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.28), p(0.0, 0.28)],
                    0.2,
                    red,
                );
                let q = |p: P2, out: f64| w.at(p[0], p[1], out);
                let slope = [
                    q(p(0.0, 0.28), 0.2),
                    q(p(1.0, 0.28), 0.2),
                    q(p(1.0, 0.28), -half),
                    q(p(0.0, 0.28), -half),
                ];
                self.face(Surface::Trim, &slope, [0.0, 1.0, 0.0], cream);
            }
        }
        let corner = |k: usize, r: f64| {
            let (s, co) = ((k as f64 + 0.5) * TAU / 8.0).sin_cos();
            [c[0] + r * co, c[1] + r * s]
        };
        if !self.near {
            let cream = self.dressed(Stone::BelemCream);
            self.lathe(c, &[[1.62, 16.8], [1.62, 25.0]], 8, cream);
        }
        for k in 0..if self.near { 8 } else { 0 } {
            let w = Wall::new(corner(k, 1.62), corner(k + 1, 1.62));
            let slit = Hole {
                u: w.long / 2.0,
                ..arch(0.26, [20.0, 23.4])
            };
            let dark = Finish {
                leaf: Leaf::Open,
                deep: 0.25,
                frame: 0.0,
                sill: false,
            };
            self.pierced_wall(w, [0.0, w.long], [16.8, 25.0], &[(slit, dark)], CREAM);
            self.archivolt(w, slit, [0.0, 0.14], 0.07, red);
            self.lump(w, [-0.04, 0.1], [19.0, 24.6], [0.0, 0.1], red);
        }
        let ring = |m: &mut Self, r: f64, y: P2, color| {
            m.lathe(
                c,
                &[[0.0, y[0]], [r, y[0]], [r, y[1]], [0.0, y[1]]],
                8,
                color,
            );
        };
        ring(self, 1.85, [24.5, 24.8], red);
        ring(self, 2.0, [24.8, 25.1], red);
        ring(self, 1.78, [19.3, 19.55], red);
        let lead = self.dressed(Stone::Lead);
        self.lathe(c, &[[1.85, 25.1], [0.09, 32.4], [0.0, 32.6]], 8, lead);
        let at = |u: f64, y: f64| [c[0] + u, y, c[1]];
        self.lathe(c, &[[0.0, 32.3], [0.2, 32.5], [0.0, 32.75]], 6, lead);
        self.bar(at(0.0, 32.6), at(0.0, 34.0), 0.045, lead);
        self.bar(at(-0.38, 33.4), at(0.38, 33.4), 0.045, lead);
    }

    /// The nave with its two low aisles, the arms and the choir.
    fn belem_body(&mut self) {
        let red = self.dressed(Stone::BelemRed);
        for (x, z, tall, rise, sides) in [
            ([4.7, 14.5], [7.0, 26.4], 13.0, 3.6, 5),
            ([0.8, 19.0], [26.4, 37.0], 13.0, 3.6, 2),
            ([4.9, 15.2], [37.0, 43.0], 10.5, 2.8, 1),
        ] {
            let walls = Wall::round(x, z);
            let round = |w: Wall, count: usize| {
                let hole = arch(0.62, [tall - 3.4, tall - 2.2]);
                row([0.6, w.long - 0.6], count, hole, glass(0.12))
            };
            let holes = [
                Vec::new(),
                round(walls[1], sides),
                round(walls[2], 3),
                round(walls[3], sides),
            ];
            self.chamber(
                x,
                z,
                [-1.5, tall],
                [&holes[0], &holes[1], &holes[2], &holes[3]],
                CREAM,
            );
            for (w, holes) in walls.into_iter().zip(&holes) {
                for (h, _) in holes {
                    self.striped(w, *h, [0.14, 0.44], 0.08);
                }
                self.lump(w, [0.0, w.long], [tall - 0.25, tall], [0.0, 0.28], red);
                self.small_arches(w, [0.2, tall - 0.25], [w.long - 0.2, tall - 0.25]);
            }
            self.ridged(x, z, tall, rise);
        }
        for (x, side) in [([0.1, 4.7], 3), ([14.5, 19.0], 1)] {
            let z = [7.0, 26.4];
            let w = Wall::round(x, z)[side];
            let low = row([0.4, w.long - 0.4], 5, arch(0.6, [2.6, 5.0]), glass(0.14));
            let mut holes = NONE;
            holes[side] = &low;
            self.chamber(x, z, [-1.5, 7.6], holes, CREAM);
            for (h, _) in &low {
                self.striped(w, *h, [0.16, 0.48], 0.08);
            }
            self.lump(w, [0.0, w.long], [7.35, 7.6], [0.0, 0.28], red);
            for k in 0..=5 {
                let u = 0.4 + (w.long - 0.8) * f64::from(k) / 5.0;
                self.lump(
                    w,
                    [u - 0.28, u + 0.28],
                    [-1.0, 7.0],
                    [0.0, 0.3],
                    self.dressed(Stone::BelemCream),
                );
            }
            // A roof that leans on the nave.
            let (low, high) = if side == 3 {
                (x[0] - 0.4, x[1])
            } else {
                (x[1] + 0.4, x[0])
            };
            let clay = self.trim(crate::dressing::Trim::Clay, 0);
            let roof = [
                [low, 7.6, z[0]],
                [low, 7.6, z[1]],
                [high, 9.4, z[1]],
                [high, 9.4, z[0]],
            ];
            self.face(Surface::Trim, &roof, [low - high, 6.0, 0.0], clay);
        }
        // The ends of the arms are gables.
        for (w, _) in [
            (Wall::new([19.0, 26.4], [19.0, 37.0]), 0),
            (Wall::new([0.8, 37.0], [0.8, 26.4]), 1),
        ] {
            let cream = self.dressed(Stone::BelemCream);
            let m = w.long / 2.0;
            self.plate(
                w,
                &[[-0.3, 13.0], [w.long + 0.3, 13.0], [m, 18.0]],
                0.05,
                cream,
            );
            for s in [-1.0, 1.0] {
                let foot = m + s * (m + 0.35);
                let p = |t: f64, up: f64| [foot + (m - foot) * t, 12.9 + 5.2 * t + up];
                self.plate(
                    w,
                    &[p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.36), p(0.0, 0.36)],
                    0.2,
                    red,
                );
                let q = |p: P2, out: f64| w.at(p[0], p[1], out);
                let slope = [
                    q(p(0.0, 0.36), 0.2),
                    q(p(1.0, 0.36), 0.2),
                    q(p(1.0, 0.36), -m),
                    q(p(0.0, 0.36), -m),
                ];
                let clay = self.trim(crate::dressing::Trim::Clay, 0);
                self.face(Surface::Trim, &slope, [0.0, 1.0, 0.0], clay);
            }
        }
    }

    /// Saint Joseph with the child, of bronze, on a block of rough granite.
    fn saint_on_a_rock(&mut self, lie: Lie) {
        let c = [12.6, -18.0];
        let g = lie(c);
        let rock = self.dressed(Stone::MatrizPink);
        let bronze = self.dressed(Stone::Lead);
        let sides = if self.near { 9 } else { 5 };
        self.lathe(
            c,
            &[
                [1.75, g - 0.4],
                [1.8, g + 0.5],
                [1.45, g + 1.3],
                [1.5, g + 1.9],
                [1.1, g + 2.5],
                [0.0, g + 2.6],
            ],
            sides,
            rock,
        );
        self.statue(c, g + 2.5, 2.9, bronze);
        if self.near {
            let at = |x: f64, y: f64, z: f64| [c[0] + x, g + 2.5 + y, c[1] + z];
            self.lathe(
                [c[0] - 0.36, c[1] - 0.12],
                &[
                    [0.16, g + 4.25],
                    [0.2, g + 4.6],
                    [0.08, g + 4.8],
                    [0.13, g + 4.95],
                    [0.0, g + 5.08],
                ],
                7,
                bronze,
            );
            self.bar(at(0.42, 1.9, -0.1), at(0.55, 3.4, -0.1), 0.03, bronze);
            self.lathe(
                [c[0] - 0.4, c[1] - 0.5],
                &[
                    [0.5, g + 2.4],
                    [0.42, g + 2.9],
                    [0.2, g + 3.3],
                    [0.0, g + 3.4],
                ],
                7,
                bronze,
            );
            for w in Wall::round([c[0] - 1.3, c[0] + 1.3], [c[1] - 1.3, c[1] + 1.3]) {
                self.stop(w, [g - 0.4, g + 2.4]);
            }
        }
    }
}
