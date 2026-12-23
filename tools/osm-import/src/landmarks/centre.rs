//! The famous buildings of the old centre, in the frame of their landmark.
//! Sizes come from the parts drawn in OpenStreetMap, which these replace.

use dc_world::Surface;

use super::{Model, P3};
use crate::dressing::{self, Trim};
use crate::geo::P2;

/// `detail` of a clock with hands.
const DIAL: u8 = 1;
/// Of the round window and of a door under a pointed arch, in `Trim::Rose`.
const ROSE: u8 = 0;
const PORTAL: u8 = 1;

/// Where a roof starts and ends, over walls from the first height.
struct Roof {
    foot: f64,
    eaves: f64,
    ridge: f64,
    tile: Trim,
}

impl Model<'_> {
    /// A nave: walls and two slopes. Its ridge runs in, or from side to side.
    fn nave(&mut self, x: P2, z: P2, roof: &Roof, across: bool, bays: P2) {
        const EAVES_M: f64 = 0.5;
        self.wing(x, [roof.foot, roof.eaves], z, bays);
        let (tile, stone) = (self.trim(roof.tile, 0), self.trim(Trim::Moulding, 0));
        // Along the ridge and beside it.
        let (along, beside) = if across { (x, z) } else { (z, x) };
        let place = |a: f64, b: f64, y: f64| -> P3 { if across { [a, y, b] } else { [b, y, a] } };
        let middle = (beside[0] + beside[1]) / 2.0;
        for (edge, way) in [(beside[0] - EAVES_M, -1.0), (beside[1] + EAVES_M, 1.0)] {
            let slope = [
                place(along[0], edge, roof.eaves - 0.2),
                place(along[1], edge, roof.eaves - 0.2),
                place(along[1], middle, roof.ridge),
                place(along[0], middle, roof.ridge),
            ];
            let out = if across {
                [0.0, 1.0, way]
            } else {
                [way, 1.0, 0.0]
            };
            self.face(Surface::Trim, &slope, out, tile);
        }
        for (end, way) in [(along[0], -1.0), (along[1], 1.0)] {
            let gable = [
                place(end, beside[0], roof.eaves),
                place(end, beside[1], roof.eaves),
                place(end, middle, roof.ridge),
            ];
            let out = if across {
                [way, 0.0, 0.0]
            } else {
                [0.0, 0.0, way]
            };
            self.face(Surface::Trim, &gable, out, stone);
        }
    }

    /// A shed of iron and glass, its axis from side to side.
    fn vault(&mut self, x: P2, z: P2, y: f64, rise: f64) {
        const RIBS: usize = 10;
        let (sheet, glass) = (self.trim(Trim::Sheet, 0), self.trim(Trim::Glass, 0));
        let half = (z[1] - z[0]) / 2.0;
        let at = |k: usize| {
            let turn = std::f64::consts::PI * k as f64 / RIBS as f64;
            [z[0] + half * (1.0 - turn.cos()), y + rise * turn.sin()]
        };
        for k in 0..RIBS {
            let (a, b) = (at(k), at(k + 1));
            // The skylight runs along the top.
            let color = if k == RIBS / 2 || k == RIBS / 2 - 1 {
                glass
            } else {
                sheet
            };
            let strip = [
                [x[0], a[1], a[0]],
                [x[1], a[1], a[0]],
                [x[1], b[1], b[0]],
                [x[0], b[1], b[0]],
            ];
            let out = [0.0, 1.0, (a[0] + b[0]) / 2.0 - z[0] - half];
            self.face(Surface::Trim, &strip, out, color);
        }
        for (x, out) in [(x[0], -1.0), (x[1], 1.0)] {
            let fan: Vec<P3> = (0..=RIBS).map(|k| [x, at(k)[1], at(k)[0]]).collect();
            self.face(Surface::Trim, &fan, [out, 0.0, 0.0], glass);
        }
    }

    /// A flat picture on the front: a rose window or a door, UV from -1 to 1.
    fn picture(&mut self, [cx, z]: P2, y: P2, half: f64, detail: u8) {
        let color = self.trim(Trim::Rose, detail);
        let (cy, tall) = ((y[0] + y[1]) / 2.0, (y[1] - y[0]) / 2.0);
        let corner = |u: f64, v: f64| {
            let p = [cx + u * half, cy + v * tall, z];
            self.vertex(p, [0.0, 0.0, -1.0], [u, v], color)
        };
        let v = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        for t in crate::mesh::quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }

    fn cross(&mut self, [x, z]: P2, y: f64, tall: f64) {
        let metal = self.trim(Trim::Metal, 0);
        let r = 0.09;
        self.cuboid([x - r, x + r], [y, y + tall], [z - r, z + r], metal);
        let arm = tall * 0.3;
        let y = y + tall * 0.62;
        self.cuboid([x - arm, x + arm], [y, y + 2.0 * r], [z - r, z + r], metal);
    }

    /// Two towers, a nave across another and a dome where they meet.
    pub(super) fn cathedral(&mut self) {
        let [w, d] = self.f.size;
        let c = w / 2.0;
        let (stone, copper) = (self.trim(Trim::Moulding, 0), self.trim(Trim::Copper, 0));
        let sides = if self.near { 16 } else { 8 };
        let roof = Roof {
            foot: 16.5,
            eaves: 30.0,
            ridge: 38.5,
            tile: Trim::Copper,
        };
        let crossing = 53.8;
        self.nave(
            [c - 8.5, c + 8.5],
            [8.0, d - 17.0],
            &roof,
            false,
            [3.0, 14.0],
        );
        self.nave([0.4, w - 0.4], [48.2, 59.4], &roof, true, [8.0, 2.0]);
        // The end behind the altar.
        let end = [c, d - 17.0];
        self.lathe(end, &[[8.5, 16.5], [8.5, 29.8]], sides, stone);
        self.lathe(end, &[[9.0, 29.6], [0.1, 38.5]], sides, copper);

        let heart = [c, crossing];
        self.lathe(heart, &[[13.6, 28.0], [13.6, 45.4]], sides, stone);
        self.lathe(heart, &[[14.4, 45.4], [14.4, 46.6]], sides, stone);
        if self.near {
            for k in 0..16 {
                let (s, k) = (f64::from(k) * std::f64::consts::TAU / 16.0).sin_cos();
                let at = [c + 14.0 * k, crossing + 14.0 * s];
                self.lathe(at, &[[0.6, 30.0], [0.6, 45.4]], 5, stone);
            }
        }
        let dome = [
            [14.0, 46.6],
            [13.6, 50.0],
            [12.2, 54.6],
            [9.8, 59.2],
            [6.4, 63.0],
            [2.4, 65.2],
        ];
        self.lathe(heart, &dome, sides, copper);
        self.lathe(heart, &[[2.1, 65.0], [2.1, 69.6]], 8, stone);
        self.lathe(heart, &[[2.7, 69.6], [0.15, 75.0]], 8, copper);
        self.cross(heart, 74.8, 3.0);

        for left in [2.1, w - 14.1] {
            let (x, z) = ([left, left + 12.0], [0.0, 12.0]);
            self.wing(x, [16.5, 49.0], z, [2.0, 2.0]);
            let ledge = |v: P2| [v[0] - 0.35, v[1] + 0.35];
            for y in [30.0, 49.0] {
                self.cuboid(ledge(x), [y - 0.5, y + 0.3], ledge(z), stone);
            }
            let inner = |v: P2| [v[0] + 1.6, v[1] - 1.6];
            self.wing(inner(x), [49.0, 62.0], inner(z), [2.0, 2.0]);
            let middle = [left + 6.0, 6.0];
            self.lathe(middle, &[[5.9, 61.6], [4.3, 67.5], [0.2, 90.0]], 8, copper);
            self.cross(middle, 89.6, 3.2);
            let top = if self.near { 5 } else { 4 };
            for (dx, dz) in [(1.0, 1.0), (11.0, 1.0), (1.0, 11.0), (11.0, 11.0)] {
                let at = [left + dx, dz];
                self.lathe(at, &[[0.9, 49.0], [0.8, 54.0], [0.05, 60.5]], top, stone);
            }
        }

        // The front between them.
        let (x, z) = ([14.1, w - 14.1], 2.9);
        self.wing(x, [16.5, 31.0], [z, 9.0], [4.0, 1.0]);
        self.face(
            Surface::Trim,
            &[[x[0], 31.0, z], [x[1], 31.0, z], [c, 40.5, z]],
            [0.0, 0.0, -1.0],
            stone,
        );
        self.cross([c, z + 0.2], 40.4, 2.6);
        self.picture([c, z - 0.06], [17.6, 26.8], 4.6, ROSE);
        self.picture([c, z - 0.06], [1.0, 11.4], 3.1, PORTAL);
        for x in [8.1, w - 8.1] {
            self.picture([x, -0.06], [1.0, 8.4], 1.9, PORTAL);
        }
        self.steps([2.1, w - 2.1], 0.0, 1.2, 8);
        self.cuboid([14.1, w - 14.1], [-0.6, 1.2], [0.0, z + 0.2], stone);

        // Buttresses along the aisles, each with its needle.
        if self.near {
            for k in 0..5 {
                let z = 15.0 + 7.4 * f64::from(k);
                for (x, way) in [(0.1, -1.0), (w, 1.0)] {
                    let out: f64 = x + way * 1.5;
                    let span = [x.min(out), x.max(out)];
                    self.cuboid(span, [-0.5, 15.5], [z - 0.6, z + 0.6], stone);
                    let at = [(x + out) / 2.0, z];
                    self.lathe(at, &[[0.75, 15.5], [0.6, 18.0], [0.05, 22.5]], 4, stone);
                }
            }
        }
    }

    /// Columns over the doors, the dome of the hall and the tall house of the
    /// stage behind.
    pub(super) fn opera(&mut self) {
        let [w, _] = self.f.size;
        let c = w / 2.0;
        let (stone, copper) = (self.trim(Trim::Moulding, 0), self.trim(Trim::Copper, 0));
        let sides = if self.near { 24 } else { 10 };
        let wide = [c - 15.6, c + 15.6];
        self.steps(wide, -1.9, 1.4, 8);
        self.cuboid(wide, [-0.6, 1.4], [-1.9, 1.8], stone);
        // The loggia: a floor on pillars, eight pairs of columns and its roof.
        self.cuboid(wide, [7.4, 8.0], [-1.7, 1.8], stone);
        self.cuboid(wide, [15.6, 17.9], [-1.7, 1.8], stone);
        for k in 0..6 {
            let x = wide[0] + 1.3 + (wide[1] - wide[0] - 2.6) * f64::from(k) / 5.0;
            for dx in [-0.65, 0.65] {
                self.column([x + dx, -1.0], 0.42, [8.0, 15.6], stone);
            }
            self.cuboid([x - 1.1, x + 1.1], [1.4, 7.4], [-1.6, -0.5], stone);
        }
        self.balustrade([wide[0], -1.6], [wide[1], -1.6], 17.9);
        // Two bodies at the ends of the front, each with its own small dome.
        for x in [10.4, w - 10.4] {
            self.wing([x - 4.6, x + 4.6], [17.0, 21.4], [1.8, 11.0], [2.0, 2.0]);
            let roof = [
                [5.0, 21.4],
                [4.6, 23.4],
                [3.1, 25.4],
                [0.9, 26.4],
                [0.1, 28.6],
            ];
            self.lathe([x, 6.4], &roof, sides.min(12), copper);
        }
        self.wing([c - 11.0, c + 11.0], [17.0, 23.6], [2.6, 21.0], [5.0, 4.0]);
        self.mansard(
            [c - 11.5, c + 11.5],
            [2.2, 21.4],
            23.6,
            5.4,
            5.0,
            Trim::Copper,
        );
        // Whoever holds the lamps up there.
        for x in [c - 11.0, c + 11.0] {
            let bronze = self.trim(Trim::Metal, 0);
            let figure = [
                [0.9, 23.6],
                [0.7, 24.6],
                [0.45, 26.0],
                [0.5, 26.6],
                [0.1, 27.3],
            ];
            self.lathe([x, 2.4], &figure, 6, bronze);
        }
        let hall = [c, 40.0];
        self.lathe(
            hall,
            &[[15.2, 17.0], [15.2, 24.0], [15.9, 24.3], [15.9, 25.1]],
            sides,
            stone,
        );
        let dome = [
            [15.4, 25.1],
            [14.2, 28.4],
            [11.4, 31.6],
            [7.2, 34.0],
            [2.6, 35.2],
        ];
        self.lathe(hall, &dome, sides, copper);
        self.lathe(hall, &[[2.4, 35.0], [2.2, 37.4], [0.1, 40.0]], 10, stone);
        self.wing([c - 15.6, c + 15.6], [17.0, 29.8], [57.0, 80.0], [7.0, 5.0]);
        let roof = ([c - 16.1, c + 16.1], [56.5, 80.5]);
        self.mansard(roof.0, roof.1, 29.8, 4.6, 5.0, Trim::Copper);
    }

    /// Setbacks, a crown and the flag on top.
    pub(super) fn white_tower(&mut self) {
        let light = self.trim(Trim::Moulding, 0);
        let (x, z) = ([2.6, 14.4], [13.4, 36.6]);
        let inset = |v: P2, by: f64| [v[0] + by, v[1] - by];
        self.wing(x, [95.0, 128.0], z, [5.0, 10.0]);
        self.wing(inset(x, 1.4), [128.0, 137.0], inset(z, 3.4), [4.0, 7.0]);
        self.wing(inset(x, 2.6), [137.0, 143.0], inset(z, 6.6), [3.0, 5.0]);
        for (by, y) in [
            ((0.0, 0.0), 128.0),
            ((1.4, 3.4), 137.0),
            ((2.6, 6.6), 143.0),
        ] {
            let edge = |v: P2, by: f64| [v[0] + by - 0.3, v[1] - by + 0.3];
            self.cuboid(edge(x, by.0), [y - 0.6, y + 0.9], edge(z, by.1), light);
        }
        let top = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
        let crown = [
            [3.2, 143.0],
            [3.2, 149.0],
            [3.7, 149.4],
            [3.7, 150.4],
            [2.2, 150.6],
            [2.0, 153.4],
            [0.3, 155.0],
        ];
        self.lathe(top, &crown, if self.near { 12 } else { 6 }, light);
        // Stripes and a red corner, thirteen of them, on a very long pole.
        let metal = self.trim(Trim::Metal, 0);
        let [px, pz] = top;
        self.cuboid(
            [px - 0.12, px + 0.12],
            [155.0, 171.0],
            [pz - 0.12, pz + 0.12],
            metal,
        );
        let flag = self.trim(Trim::Rose, 2);
        for way in [-1.0, 1.0] {
            let z = pz + way * 0.03;
            let corner = |u: f64, v: f64| {
                let p = [px + (u + 1.0) * 4.5, 167.5 + v * 3.0, z];
                self.vertex(p, [0.0, 0.0, way], [u, v], flag)
            };
            let v = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            for t in crate::mesh::quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        let lamp = self.trim(Trim::Lamp, super::RED_LAMP);
        self.cuboid(
            [px - 0.3, px + 0.3],
            [171.0, 171.6],
            [pz - 0.3, pz + 0.3],
            lamp,
        );
    }

    /// Slate over its wings, and the house its owner built on the roof.
    pub(super) fn pink_tower(&mut self, top: f64) {
        let [w, _] = self.f.size;
        let light = self.trim(Trim::Moulding, 0);
        for (x, z) in [
            ([0.6, 13.4], [2.4, 22.0]),
            ([22.2, 31.0], [1.8, 22.0]),
            ([40.4, 49.6], [1.4, 20.0]),
            ([58.8, w - 0.8], [1.0, 19.0]),
        ] {
            self.mansard(x, z, top, 5.2, 2.6, Trim::Slate);
        }
        let (x, z) = ([26.0, 38.0], [9.0, 20.0]);
        self.wing(x, [top, top + 9.0], z, [4.0, 4.0]);
        self.cuboid(
            [x[0] - 0.5, x[1] + 0.5],
            [top + 8.6, top + 9.3],
            [z[0] - 0.5, z[1] + 0.5],
            light,
        );
        self.mansard(x, z, top + 9.3, 3.4, 3.0, Trim::Clay);
    }

    /// The hall in front, the shed over the tracks behind and the clock that
    /// can be seen from all over.
    pub(super) fn station(&mut self, top: f64) {
        let [w, _] = self.f.size;
        let light = self.trim(Trim::Moulding, 0);
        self.mansard([17.2, 144.3], [3.6, 20.7], top, 4.8, 6.0, Trim::Slate);
        self.vault([10.0, w - 10.0], [21.5, 59.0], top - 1.5, 13.0);
        for x in [[13.4, 25.0], [w - 27.0, w - 15.4]] {
            self.wing(x, [top - 0.5, top + 5.0], [0.6, 13.0], [3.0, 3.0]);
            self.mansard(x, [0.6, 13.0], top + 5.0, 5.0, 4.2, Trim::Slate);
        }
        let (x, z) = ([98.0, 105.9], [1.6, 9.5]);
        let ledge = |v: P2, by: f64| [v[0] - by, v[1] + by];
        self.wing(x, [top - 0.5, 41.0], z, [2.0, 2.0]);
        for (y, by) in [(24.0, 0.25), (33.0, 0.35), (41.0, 0.7)] {
            self.cuboid(ledge(x, by), [y - 0.5, y + 0.4], ledge(z, by), light);
        }
        let (cx, cz) = ((x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0);
        let dial = dressing::paint(
            self.landmark as u8,
            Trim::Clock,
            DIAL,
            crate::buildings::Kind::Landmark,
        );
        let (r, y) = (2.5, 37.2);
        for (dx, dz) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
            // To the right of whoever looks at it.
            let (sx, sz): (f64, f64) = (-dz, dx);
            let out = (x[1] - x[0]) / 2.0 + 0.1;
            let corner = |u: f64, v: f64| {
                let (a, h) = (r * (2.0 * u - 1.0), r * (2.0 * v - 1.0));
                let p = [cx + dx * out + sx * a, y + h, cz + dz * out + sz * a];
                self.vertex(p, [dx, 0.0, dz], [u, v], dial)
            };
            let v = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ];
            for t in crate::mesh::quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        let middle = [cx, cz];
        let slate = self.trim(Trim::Slate, 0);
        self.lathe(middle, &[[3.4, 41.2], [3.4, 45.6], [3.9, 46.0]], 8, light);
        let cap = [[3.9, 46.0], [3.5, 48.4], [2.2, 50.8], [1.2, 51.6]];
        self.lathe(middle, &cap, 8, slate);
        self.lathe(middle, &[[1.1, 51.4], [1.1, 53.4], [0.05, 57.5]], 8, slate);
        for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = [cx + dx * 3.7, cz + dz * 3.7];
            self.lathe(at, &[[0.6, 41.2], [0.5, 43.4], [0.05, 45.6]], 6, light);
        }
    }
}
