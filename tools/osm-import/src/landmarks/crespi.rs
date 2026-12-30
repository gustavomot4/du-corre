//! Cotonifício Rodolfo Crespi and the stadium of the Rua Javari, in Mooca. Of the mill
//! stands the block on the corner of Rua Taquari: four floors of brick and iron
//! windows, with a stair tower at the far end. The football ground has one covered
//! stand, as it was in 1941. Plans from OpenStreetMap, heights from photos and the
//! city's laser scan (docs/radial-leste.md).

use dc_world::Surface;

use super::Model;
use super::industrias::{Lie, bays};
use super::masonry::{Finish, Hole, Leaf, Stone, Wall};
use crate::dressing::Trim;
use crate::geo::{P2, dist, lerp};
use crate::mesh::quad;
use crate::terrain::Terrain;

const BRICK: [Stone; 2] = [Stone::MillBrick, Stone::MillPale];
const FLOORS: [f64; 5] = [0.0, 5.0, 9.6, 14.2, 18.4];

impl Model<'_> {
    pub(super) fn crespi(&mut self) {
        let brick = self.dressed(Stone::MillBrick);
        let pale = self.dressed(Stone::MillPale);
        // The corner is cut where the two streets meet.
        let line = [
            [0.4, 40.8],
            [0.4, 0.1],
            [76.6, 0.1],
            [78.8, 2.2],
            [78.0, 41.1],
            [0.4, 40.8],
        ];
        for (k, ends) in line.windows(2).enumerate() {
            let w = Wall::new(ends[0], ends[1]);
            self.stop(w, [-0.5, 5.0]);
            let count = (w.long / 4.5).round().max(1.0) as usize;
            for (floor, y) in FLOORS.windows(2).enumerate() {
                let low = if floor == 0 { -1.5 } else { y[0] };
                let mut holes = Vec::new();
                for u in bays([0.0, w.long], count) {
                    let wide = w.long / count as f64;
                    let each = if wide > 3.4 { 3 } else { 2 };
                    let half = (wide - 1.5) / f64::from(each) / 2.0;
                    for j in 0..each {
                        let u = u + (f64::from(j) - f64::from(each - 1) / 2.0) * half * 2.0;
                        // Shop doors here and there at the street.
                        let sill = if floor == 0 { 1.3 } else { 1.0 };
                        let hole = Hole::new(u, half - 0.13, [y[0] + sill, y[1] - 0.95]);
                        let finish = Finish {
                            leaf: Leaf::Barred,
                            deep: 0.32,
                            frame: 0.0,
                            sill: false,
                        };
                        holes.push((hole, finish));
                    }
                }
                self.pierced_wall(w, [0.0, w.long], [low, y[1]], &holes, BRICK);
                for u in bays([0.0, w.long], count) {
                    let half = (w.long / count as f64 - 1.3) / 2.0;
                    let sill = y[0] + if floor == 0 { 1.3 } else { 1.0 };
                    self.lump(
                        w,
                        [u - half, u + half],
                        [sill - 0.16, sill],
                        [0.0, 0.1],
                        pale,
                    );
                    self.lump(
                        w,
                        [u - half, u + half],
                        [y[1] - 0.95, y[1] - 0.6],
                        [0.0, 0.07],
                        pale,
                    );
                }
                self.lump(
                    w,
                    [0.0, w.long],
                    [y[1] - 0.22, y[1] - 0.04],
                    [0.0, 0.14],
                    brick,
                );
            }
            for n in 0..=count {
                let u = (w.long * n as f64 / count as f64).clamp(0.34, w.long - 0.34);
                self.lump(w, [u - 0.38, u + 0.38], [-1.5, 19.6], [0.0, 0.3], brick);
                self.lump(w, [u - 0.44, u + 0.44], [19.3, 19.6], [0.0, 0.4], pale);
            }
            self.oblong(w, [0.0, w.long], [18.4, 19.4], 0.0, brick);
            self.lump(w, [0.0, w.long], [19.0, 19.3], [-0.3, 0.2], pale);
            self.back(w, [0.0, w.long], [18.4, 19.3], -0.3, brick);
            // The corner has a taller piece with three points.
            if k == 2 {
                self.lump(w, [-0.2, w.long + 0.2], [19.3, 20.8], [-0.4, 0.3], brick);
                self.back(w, [-0.2, w.long + 0.2], [19.3, 20.8], -0.4, brick);
                self.lump(w, [0.7, w.long - 0.7], [20.8, 21.6], [-0.4, 0.3], brick);
                self.back(w, [0.7, w.long - 0.7], [20.8, 21.6], -0.4, brick);
            }
        }
        let roof = self.trim(Trim::Concrete, 0);
        let lid: Vec<_> = line[..5].iter().map(|p| [p[0], 18.5, p[1]]).collect();
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], roof);
        // The stair tower, with a window and a tank inside.
        let (x, z) = ([71.0, 78.1], [34.0, 41.0]);
        let window = |y: P2| {
            [(
                Hole::new(3.5, 0.8, y),
                Finish {
                    leaf: Leaf::Barred,
                    deep: 0.3,
                    frame: 0.0,
                    sill: true,
                },
            )]
        };
        let slit = window([20.4, 22.0]);
        self.chamber(x, z, [18.4, 23.6], [&slit[..]; 4], BRICK);
        for w in Wall::round(x, z) {
            for u in [0.36, w.long - 0.36] {
                self.lump(w, [u - 0.38, u + 0.38], [18.4, 24.0], [0.0, 0.3], brick);
            }
            self.lump(w, [0.0, w.long], [23.2, 23.7], [0.0, 0.34], pale);
            self.lump(w, [0.0, w.long], [23.7, 24.2], [-0.3, 0.1], brick);
            self.back(w, [0.0, w.long], [23.7, 24.2], -0.3, brick);
        }
        self.cuboid(x, [23.4, 23.6], z, roof);
        // A canopy over the doors of the shop on the Rua Javari.
        let sheet = self.dressed(Stone::MillPale);
        self.cuboid([46.0, 60.0], [4.1, 4.5], [-2.2, 0.1], sheet);
    }

    /// The covered stand, with its back to the Rua Javari, and the ground round the
    /// pitch: lines, goals, a rail and the wall of the street.
    pub(super) fn javari(&mut self, terrain: &Terrain) {
        let foot = self.f.y;
        let f = self.f;
        let lie = move |p: P2| terrain.height(f.plan(p[0], p[1])) - foot;
        self.wooden_stand();
        self.pitch_of_the_javari(&lie);
    }

    fn wooden_stand(&mut self) {
        let white = self.dressed(Stone::WhitePlaster);
        let maroon = self.dressed(Stone::Maroon);
        let iron = self.trim(Trim::Paint, 1);
        let x = [0.1, 62.4];
        // Steps go down to the pitch, which is behind the front of the frame.
        const ROWS: usize = 12;
        for k in 0..ROWS {
            let z = [2.4 + 0.8 * k as f64, 2.4 + 0.8 * (k + 1) as f64];
            let y = 6.0 - 0.38 * k as f64;
            let color = if k % 3 == 1 { maroon } else { white };
            let tread = [
                [x[0], y, z[0]],
                [x[1], y, z[0]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ];
            self.face(Surface::Trim, &tread, [0.0, 1.0, 0.0], white);
            let rise = [
                [x[0], y - 0.38, z[1]],
                [x[1], y - 0.38, z[1]],
                [x[1], y, z[1]],
                [x[0], y, z[1]],
            ];
            self.face(Surface::Trim, &rise, [0.0, 0.0, 1.0], color);
            for x in x {
                let end = [[x, -1.0, z[0]], [x, -1.0, z[1]], [x, y, z[1]], [x, y, z[0]]];
                let out = if x < 1.0 { -1.0 } else { 1.0 };
                self.face(Surface::Trim, &end, [out, 0.0, 0.0], white);
            }
        }
        // The low wall by the grass, white with a band.
        let front = Wall::new([x[1], 12.0], [x[0], 12.0]);
        self.oblong(front, [0.0, front.long], [-1.0, 1.6], 0.0, white);
        self.lump(front, [0.0, front.long], [1.0, 1.6], [0.0, 0.06], maroon);
        self.lump(front, [0.0, front.long], [1.6, 2.4], [-0.15, 0.05], white);
        self.back(front, [0.0, front.long], [1.6, 2.4], -0.15, white);
        self.stop(front, [-0.5, 2.4]);
        let back = Wall::new([x[0], 1.6], [x[1], 1.6]);
        self.oblong(back, [0.0, back.long], [-1.5, 8.2], 0.0, white);
        self.back(back, [0.0, back.long], [5.6, 8.2], -0.15, white);
        self.lump(back, [0.0, back.long], [-1.5, 1.1], [0.0, 0.08], maroon);
        self.lump(back, [0.0, back.long], [7.8, 8.2], [-0.2, 0.1], maroon);
        self.stop(back, [-0.5, 5.0]);
        // Black posts with struts, and a roof of tiles that leans back.
        let posts = 11;
        for k in 0..posts {
            let x = x[0] + 0.5 + (x[1] - x[0] - 1.0) * f64::from(k) / f64::from(posts - 1);
            self.bar([x, 4.2, 6.6], [x, 9.4, 6.6], 0.08, iron);
            self.bar([x, 8.0, 1.6], [x, 8.9, 1.6], 0.07, iron);
            self.bar([x, 8.9, 0.6], [x, 10.6, 12.6], 0.07, iron);
            self.bar([x, 7.6, 6.6], [x, 10.3, 10.4], 0.055, iron);
            self.bar([x, 7.6, 6.6], [x, 9.1, 2.6], 0.055, iron);
        }
        for (z, y) in [(1.6, 8.98), (6.6, 9.7), (12.4, 10.5)] {
            self.bar([x[0], y, z], [x[1], y, z], 0.06, iron);
        }
        let clay = self.trim(Trim::Clay, 0);
        let sheet = self.trim(Trim::Sheet, 0);
        let (a, b) = ([9.05, 0.2], [10.75, 12.9]);
        let slab = |y: f64| {
            [
                [x[0] - 0.6, a[0] + y, a[1]],
                [x[1] + 0.6, a[0] + y, a[1]],
                [x[1] + 0.6, b[0] + y, b[1]],
                [x[0] - 0.6, b[0] + y, b[1]],
            ]
        };
        self.face(Surface::Trim, &slab(0.12), [0.0, 1.0, 0.0], clay);
        self.face(Surface::Trim, &slab(0.0), [0.0, -1.0, 0.0], sheet);
        let edge = Wall::new([x[1] + 0.6, b[1]], [x[0] - 0.6, b[1]]);
        self.lump(
            edge,
            [0.0, edge.long],
            [b[0] - 0.1, b[0] + 0.24],
            [-0.1, 0.04],
            maroon,
        );
    }

    /// The lines lie on the grass, which is 15 cm over the ground of the map.
    fn pitch_of_the_javari(&mut self, lie: Lie) {
        let white = self.dressed(Stone::WhitePlaster);
        let maroon = self.dressed(Stone::Maroon);
        if !self.near {
            return;
        }
        // Inside of the lines, 5 m from the rail.
        let (x, z) = ([-17.0, 88.0], [21.5, 86.0]);
        let (mx, mz) = ((x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0);
        let mut lines: Vec<[P2; 2]> = vec![
            [[x[0], z[0]], [x[1], z[0]]],
            [[x[1], z[0]], [x[1], z[1]]],
            [[x[1], z[1]], [x[0], z[1]]],
            [[x[0], z[1]], [x[0], z[0]]],
            [[mx, z[0]], [mx, z[1]]],
        ];
        for (end, inwards) in [(x[0], 1.0), (x[1], -1.0)] {
            for (deep, half) in [(16.5, 20.15), (5.5, 9.16)] {
                let q = end + inwards * deep;
                lines.extend([
                    [[end, mz - half], [q, mz - half]],
                    [[q, mz - half], [q, mz + half]],
                    [[q, mz + half], [end, mz + half]],
                ]);
            }
        }
        for k in 0..24 {
            let at = |k: i32| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 24.0).sin_cos();
                [mx + 9.15 * c, mz + 9.15 * s]
            };
            lines.push([at(k), at(k + 1)]);
        }
        for [a, b] in lines {
            let long = dist(a, b);
            let n = (long / 4.0).ceil().max(1.0) as usize;
            let side = [(b[1] - a[1]) / long * 0.07, -(b[0] - a[0]) / long * 0.07];
            for k in 0..n {
                let p = [k, k + 1].map(|k| lerp(a, b, k as f64 / n as f64));
                let y = p.map(|p| lie(p) + 0.2);
                let strip = [
                    [p[0][0] - side[0], y[0], p[0][1] - side[1]],
                    [p[1][0] - side[0], y[1], p[1][1] - side[1]],
                    [p[1][0] + side[0], y[1], p[1][1] + side[1]],
                    [p[0][0] + side[0], y[0], p[0][1] + side[1]],
                ];
                self.face(Surface::Trim, &strip, [0.0, 1.0, 0.0], white);
            }
        }
        for (x, back) in [(x[0], -1.4), (x[1], 1.4)] {
            let g = lie([x, mz]);
            let at = |dx: f64, y: f64, dz: f64| [x + dx, g + y, mz + dz];
            for s in [-3.66, 3.66] {
                self.bar(at(0.0, 0.0, s), at(0.0, 2.44, s), 0.06, white);
                self.bar(at(0.0, 2.44, s), at(back * 0.6, 2.44, s), 0.03, white);
                self.bar(at(back * 0.6, 2.44, s), at(back, 0.0, s), 0.03, white);
            }
            self.bar(at(0.0, 2.44, -3.66), at(0.0, 2.44, 3.66), 0.06, white);
            self.bar(at(back, 0.05, -3.66), at(back, 0.05, 3.66), 0.03, white);
        }
        // A rail of wire round the pitch and the wall of the ground outside it.
        let ring = [
            [-20.5, 14.5],
            [91.5, 14.5],
            [91.5, 89.5],
            [-20.5, 89.5],
            [-20.5, 14.5],
        ];
        for ends in ring.windows(2) {
            let n = (dist(ends[0], ends[1]) / 5.0).ceil() as usize;
            for k in 0..n {
                let p = [k, k + 1].map(|k| lerp(ends[0], ends[1], k as f64 / n as f64));
                let y = p.map(lie);
                self.wire(p, y, 1.9);
                self.cuboid(
                    [p[0][0] - 0.05, p[0][0] + 0.05],
                    [y[0] - 0.2, y[0] + 2.1],
                    [p[0][1] - 0.05, p[0][1] + 0.05],
                    maroon,
                );
            }
        }
        let walls = [
            [[-24.6, 14.4], [-24.6, 96.6]],
            [[-24.6, 96.6], [103.8, 96.6]],
            [[103.8, 96.6], [103.8, 18.0]],
        ];
        for [a, b] in walls {
            let n = (dist(a, b) / 8.0).ceil() as usize;
            for k in 0..n {
                let p = [k, k + 1].map(|k| lerp(a, b, k as f64 / n as f64));
                let g = p.map(lie);
                let (low, high) = (g[0].min(g[1]) - 0.5, g[0].max(g[1]) + 2.8);
                for w in [Wall::new(p[0], p[1]), Wall::new(p[1], p[0])] {
                    self.lump(w, [0.0, w.long], [low, low + 1.6], [0.0, 0.1], maroon);
                    self.lump(w, [0.0, w.long], [low + 1.6, high], [0.0, 0.1], white);
                    self.lump(w, [0.0, w.long], [high - 0.15, high], [0.0, 0.16], maroon);
                }
                self.stop(Wall::new(p[0], p[1]), [low, high]);
            }
        }
        // The front on the street: a board over the gates.
        let g = lie([18.0, -16.0]);
        let street = Wall::new([-3.6, -16.9], [48.6, -17.0]);
        self.cuboid([-3.6, 48.6], [g - 1.0, g + 3.1], [-16.9, -9.6], white);
        self.lump(
            street,
            [0.0, street.long],
            [g + 2.6, g + 4.6],
            [-0.25, 0.35],
            maroon,
        );
        self.back(
            street,
            [0.0, street.long],
            [g + 2.6, g + 4.6],
            -0.25,
            maroon,
        );
        self.lump(
            street,
            [0.0, street.long],
            [g + 2.45, g + 2.7],
            [-0.25, 0.4],
            white,
        );
        self.lump(
            street,
            [0.0, street.long],
            [g - 0.4, g + 0.9],
            [0.0, 0.12],
            maroon,
        );
        let rust = self.dressed(Stone::Maroon);
        for u in [12.0, 16.5, 21.0, 34.0] {
            self.lump(street, [u, u + 3.4], [g, g + 2.4], [0.0, 0.2], rust);
            self.lump(street, [u - 0.12, u], [g, g + 2.45], [0.0, 0.26], white);
        }
    }

    fn wire(&mut self, p: [P2; 2], y: P2, tall: f64) {
        let long = dist(p[0], p[1]);
        let color = self.trim(Trim::Metal, 0);
        let w = Wall::new(p[0], p[1]);
        let v = [
            (0, 0.0, 0.0),
            (1, long, 0.0),
            (1, long, tall),
            (0, 0.0, tall),
        ]
        .map(|(i, u, h): (usize, f64, f64)| {
            self.vertex(
                [p[i][0], y[i] + 0.1 + h, p[i][1]],
                w.normal(),
                [u, h],
                color,
            )
        });
        for t in quad(v) {
            self.block.draw(Surface::Bars, t);
            self.block.collide(Surface::Facade, t);
        }
    }
}
