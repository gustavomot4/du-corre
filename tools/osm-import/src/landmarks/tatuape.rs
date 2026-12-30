//! The two malls on the sides of the station Tatuapé: blind walls with stripes of
//! cream and pink, corners of terracotta stepped like stairs, round louvres four by
//! four and cars parked on the roof. Outlines and heights of the map; the rest is
//! from photos (docs/radial-leste.md). Their names are left out.
//! The walls are drawn by `tower_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::Model;
use super::towers::{CONCRETE, DARK, GLASS};
use super::walls::Place;
use crate::buildings::Body;

/// `detail` of `Trim::Ashlar`.
const STRIPES: u8 = 64;
const TERRACOTTA: u8 = 65;
/// Walls this long are set back between two of the wings, and have the doors.
const DOORS_M: [f64; 2] = [29.0, 34.0];
const PARAPET_M: f64 = 1.1;

impl Model<'_> {
    pub(super) fn tatuape_mall(&mut self, body: &Body) {
        let top = self.over_the_roof(body, body.rings[0][0]);
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            let doors = long > DOORS_M[0] && long < DOORS_M[1];
            let steps = long > 3.4 && long < 14.0;
            let high = top + PARAPET_M + if steps { 0.8 } else { 0.0 };
            self.of(if doors || steps { TERRACOTTA } else { STRIPES });
            self.glazed(p, [0.0, long], [0.0, high], 0.0, 0.0);
            self.sheet(p, [0.0, long], [low, 0.0], 0.0);
            if !self.near {
                continue;
            }
            self.of(CONCRETE);
            self.block_on(p, [0.0, long], [high - 0.25, high], [-0.35, 0.12]);
            if doors {
                let hall = [long * 0.22, long * 0.78];
                self.of(GLASS).glazed(p, hall, [0.0, 7.6], 0.08, 0.0);
                self.of(DARK);
                self.block_on(p, [hall[0] - 1.0, hall[1] + 1.0], [4.0, 4.6], [0.0, 5.5]);
                for u in [hall[0] - 0.6, hall[1] + 0.6] {
                    self.block_on(p, [u - 0.2, u + 0.2], [low, 4.0], [4.9, 5.3]);
                }
            }
        }
        self.of(CONCRETE);
        let color = self.stone();
        let y = self.f.y + top;
        body.slab(y, 1.0, color, &mut |t| self.block.draw(Surface::Trim, t));
    }
}
