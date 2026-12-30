//! Edifício Platina 220, of 2022, in Tatuapé: 172 m, the tallest of the city. A
//! white blade with windows strewn over it, a dark slab along its back, a dark coat
//! and a lower grey block on its front, and a box of glass at the foot. The map has
//! the outline of the tower alone; the rest is from photos (docs/radial-leste.md).
//! Its walls are drawn by `tower_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::Model;
use super::towers::{CONCRETE, DARK, GLASS, WHITE};
use super::walls::Place;
use crate::geo::P2;

/// `detail` of `Trim::Ashlar`: the white blade, its front with the blind middle, the
/// dark offices and the grey flats.
const STREWN: u8 = 60;
const HALF_BLIND: u8 = 61;
const OFFICES: u8 = 62;
const FLATS: u8 = 63;

pub(super) const TOP: f64 = 172.0;
/// From the front to the back of the white blade, in the frame of the outline.
const BLADE: P2 = [0.0, 20.4];
const BACK: P2 = [20.4, 26.0];
const COAT: P2 = [-2.2, 0.0];
const BLOCK: P2 = [-9.6, -2.2];
const BACK_TOP: f64 = 80.0;
const COAT_TOP: f64 = 86.0;
const BLOCK_TOP: f64 = 43.0;
/// The box of glass at the foot, west of it and round its front corner.
const BOX: P2 = [-24.0, 9.2];
const PORCH: f64 = 4.6;

impl Model<'_> {
    pub(super) fn platina(&mut self) {
        let w = self.f.size[0];
        // The blade, a little narrower than what it stands between.
        let x = [0.3, w - 0.3];
        self.prism(x, BLADE, [-1.5, TOP], [HALF_BLIND, STREWN, STREWN, STREWN]);
        self.prism([0.0, w], BACK, [-1.5, BACK_TOP], [OFFICES; 4]);
        self.prism([0.0, w], COAT, [-1.5, COAT_TOP], [OFFICES; 4]);
        self.prism([-0.3, w + 0.3], BLOCK, [-1.5, BLOCK_TOP], [FLATS; 4]);
        // The eaves of the blade: a white band over a dark joint.
        self.of(DARK);
        self.round_band(x, BLADE, [TOP - 4.2, TOP - 2.9], 0.02);
        self.of(WHITE);
        self.round_band(x, BLADE, [TOP - 2.9, TOP], 0.25);
        self.platina_foot();
    }

    /// Four walls and a lid. The walls go from the front one, left to right as seen
    /// from outside, and each has what is drawn on it.
    fn prism(&mut self, x: P2, z: P2, y: P2, looks: [u8; 4]) {
        let c = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        for k in 0..4 {
            let (p, long) = Place::between(c[k], c[(k + 1) % 4]);
            // UV counts from the street, so that floors meet round the corner.
            self.of(looks[k])
                .glazed(p, [0.0, long], [0.0, y[1]], 0.0, 0.0);
            self.of(CONCRETE);
            self.sheet(p, [0.0, long], [y[0], 0.0], 0.0);
        }
        self.of(CONCRETE);
        let color = self.stone();
        let lid = c.map(|q| [q[0], y[1], q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], color);
    }

    fn round_band(&mut self, x: P2, z: P2, y: P2, out: f64) {
        let c = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        for k in 0..4 {
            let (p, long) = Place::between(c[k], c[(k + 1) % 4]);
            self.sheet(p, [-out, long + out], y, out);
        }
    }

    /// Two floors of glass under a dark frame, on columns, and the awning over the
    /// doors along the front.
    fn platina_foot(&mut self) {
        let z = [BLOCK[0] - 1.5, BACK[1]];
        let x = [BOX[0], 0.0];
        let c = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        for k in [0, 2, 3] {
            let (p, long) = Place::between(c[k], c[(k + 1) % 4]);
            self.of(GLASS)
                .glazed(p, [0.0, long], [PORCH, BOX[1]], 0.0, 0.0);
            self.of(DARK);
            self.sheet(p, [0.0, long], [-1.5, PORCH], -1.6);
            self.block_on(p, [0.0, long], [PORCH - 0.5, PORCH + 0.1], [-1.6, 0.35]);
            self.block_on(p, [0.0, long], [BOX[1] - 0.2, BOX[1] + 0.25], [-0.3, 0.2]);
            if self.near {
                let posts = (long / 5.0).ceil();
                for i in 0..=posts as usize {
                    let u = 0.2 + (long - 0.4) * i as f64 / posts;
                    self.block_on(p, [u - 0.16, u + 0.16], [-0.5, BOX[1]], [-0.2, 0.12]);
                }
            }
        }
        self.of(CONCRETE);
        let color = self.stone();
        let lid = c.map(|q| [q[0], BOX[1], q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], color);
        // The pool on top of it.
        if self.near {
            let blue = self.trim(crate::dressing::Trim::Paint, 0);
            let (x, z) = ([-20.0, -14.5], [-4.0, 16.0]);
            let pool = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
            let pool = pool.map(|q| [q[0], BOX[1] + 0.08, q[1]]);
            self.face(Surface::Trim, &pool, [0.0, 1.0, 0.0], blue);
        }
        self.of(DARK);
        let w = self.f.size[0];
        let front = Place::between([0.0, BLOCK[0]], [w, BLOCK[0]]).0;
        self.block_on(front, [0.0, w], [4.4, 4.9], [0.0, 2.6]);
        self.of(GLASS)
            .glazed(front, [1.0, w - 1.0], [0.0, 4.4], 0.06, 0.0);
    }
}
