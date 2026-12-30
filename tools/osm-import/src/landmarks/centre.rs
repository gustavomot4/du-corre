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
