//! Small things that several buildings of the old centre share.

use super::Model;
use crate::dressing::Trim;
use crate::geo::P2;

impl Model<'_> {
    pub(super) fn cross(&mut self, [x, z]: P2, y: f64, tall: f64) {
        let metal = self.trim(Trim::Metal, 0);
        let r = 0.09;
        self.cuboid([x - r, x + r], [y, y + tall], [z - r, z + r], metal);
        let arm = tall * 0.3;
        let y = y + tall * 0.62;
        self.cuboid([x - arm, x + arm], [y, y + 2.0 * r], [z - r, z + r], metal);
    }
}
