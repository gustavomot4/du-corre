//! The famous buildings of the old centre, in the frame of their landmark.
//! Sizes come from the parts drawn in OpenStreetMap, which these replace.

use dc_world::Surface;

use super::{Model, P3};
use crate::dressing::{self, Trim};
use crate::geo::P2;

/// `detail` of a clock with hands.
const DIAL: u8 = 1;

impl Model<'_> {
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

    pub(super) fn cross(&mut self, [x, z]: P2, y: f64, tall: f64) {
        let metal = self.trim(Trim::Metal, 0);
        let r = 0.09;
        self.cuboid([x - r, x + r], [y, y + tall], [z - r, z + r], metal);
        let arm = tall * 0.3;
        let y = y + tall * 0.62;
        self.cuboid([x - arm, x + arm], [y, y + 2.0 * r], [z - r, z + r], metal);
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
