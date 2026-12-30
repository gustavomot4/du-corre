//! Praça Antônio Prado: the three kiosks of dark wood under tents of tin, and the
//! clock on its iron column. From photographs that were only looked at (docs/mapa.md).

use std::f64::consts::TAU;

use dc_world::Surface;

use super::Model;
use super::walls::Place;
use crate::buildings::{Body, Kind};
use crate::dressing::{self, Trim};
use crate::geo::{P2, add, dist, mul};
use crate::mesh::quad;

const WOOD: u8 = 42;
const DARK: u8 = 33;
const LAMP_GLASS: u8 = 21;
/// Beside the first of them.
const CLOCK: P2 = [2181.0, -1745.6];
const CLOCK_BY: P2 = [2184.6, -1752.6];

impl Model<'_> {
    pub(super) fn wooden_kiosk(&mut self, body: &Body) {
        let ring = &body.rings[0];
        let open = &ring[..ring.len() - usize::from(dist(ring[0], ring[ring.len() - 1]) < 0.01)];
        let c = open.iter().fold([0.0; 2], |c, q| add(c, *q));
        let c = mul(c, 1.0 / open.len() as f64);
        self.over_the_roof(body, c);
        const R: f64 = 2.35;
        let sides = 8;
        let corner = |k: usize, r: f64| {
            let (s, cs) = (TAU * (k as f64 + 0.5) / sides as f64).sin_cos();
            [r * cs, r * s]
        };
        self.of(WOOD);
        for k in 0..sides {
            let (p, long) = Place::between(corner(k, R), corner(k + 1, R));
            self.glazed(p, [0.0, long], [-0.4, 2.9], 0.0, 0.0);
            self.block_on(p, [-0.09, 0.09], [-0.2, 2.9], [-0.1, 0.09]);
            self.block_on(p, [0.0, long], [2.55, 2.8], [-0.1, 0.12]);
        }
        self.of(DARK);
        let tin = self.stone();
        // Two tents, one over the other, with a hem that hangs.
        for (y, wide, up, rise) in [(2.75, R + 0.95, 1.25, 0.95), (3.75, 1.75, 0.08, 1.75)] {
            let tent = [
                [wide, y - 0.28],
                [wide, y],
                [wide * 0.62 + up * 0.38, y + rise * 0.32],
                [wide * 0.28 + up * 0.72, y + rise * 0.72],
                [up, y + rise],
            ];
            self.spire([0.0; 2], &tent, sides, tin);
        }
        self.of(WOOD);
        let wood = self.stone();
        self.spire([0.0; 2], &[[1.3, 3.5], [1.3, 3.8]], sides, wood);
        self.of(DARK);
        let knob = [[0.05, 5.4], [0.16, 5.6], [0.05, 5.8], [0.01, 6.4]];
        self.lathe([0.0; 2], &knob, 6, tin);
        if self.near {
            self.of(LAMP_GLASS);
            let pale = self.stone();
            for k in [0, 4] {
                let q = corner(k, R + 0.2);
                self.lathe(
                    q,
                    &[[0.03, 2.05], [0.07, 2.1], [0.06, 2.28], [0.01, 2.34]],
                    6,
                    pale,
                );
            }
            if dist(c, CLOCK_BY) < 6.0 {
                self.street_clock(self.local(CLOCK));
            }
        }
    }

    fn street_clock(&mut self, c: P2) {
        self.of(DARK);
        let iron = self.stone();
        let post = [
            [0.42, -0.3],
            [0.42, 0.5],
            [0.24, 0.6],
            [0.19, 3.2],
            [0.32, 3.45],
            [0.32, 3.6],
        ];
        self.lathe(c, &post, 10, iron);
        self.cuboid(
            [c[0] - 0.75, c[0] + 0.75],
            [3.6, 4.05],
            [c[1] - 0.2, c[1] + 0.2],
            iron,
        );
        let dial = dressing::paint(self.landmark as u8, Trim::Clock, 1, Kind::Landmark);
        let (y, r) = (4.75, 0.62);
        for way in [-1.0, 1.0] {
            let z = c[1] + way * 0.18;
            let corner = |u: f64, v: f64| {
                let x = c[0] + way * r * (2.0 * u - 1.0);
                self.vertex(
                    [x, y + r * (2.0 * v - 1.0), z],
                    [0.0, 0.0, way],
                    [u, v],
                    dial,
                )
            };
            let v = [
                corner(0.0, 0.0),
                corner(1.0, 0.0),
                corner(1.0, 1.0),
                corner(0.0, 1.0),
            ];
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        // The round case the two dials stand in.
        let rim = |k: usize, z: f64| {
            let (s, cs) = (TAU * k as f64 / 20.0).sin_cos();
            [c[0] + 0.74 * cs, y + 0.74 * s, c[1] + z]
        };
        for k in 0..20 {
            let (s, cs) = (TAU * (k as f64 + 0.5) / 20.0).sin_cos();
            let hoop = [
                rim(k, -0.17),
                rim(k + 1, -0.17),
                rim(k + 1, 0.17),
                rim(k, 0.17),
            ];
            self.shell(&hoop, [cs, s, 0.0], iron);
            for (z, way) in [(-0.17, -1.0), (0.17, 1.0)] {
                let face = [[c[0], y, c[1] + z], rim(k, z), rim(k + 1, z)];
                self.shell(&face, [0.0, 0.0, way], iron);
            }
        }
    }
}
