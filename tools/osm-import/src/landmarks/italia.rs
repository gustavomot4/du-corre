//! Edifício Itália, 1965: a lens 158 m tall behind upright ribs of concrete, that
//! stands on columns over a foot with a round nose, and the restaurant on its roof.
//! Outline and heights of the map; bays, bands and the foot from photographs that
//! were only looked at (docs/mapa.md). Its walls are in `tower_looks.gdshaderinc`.

use super::towers::{CONCRETE, DARK, GLASS, RIBBED_BAYS, SQUARES, WHITE};
use super::walls::Place;
use super::{Model, P3};
use crate::buildings::Body;
use crate::geo::{P2, add, dist, lerp, mul};

/// Where the frame of the pieces has its zero.
const MIDDLE: P2 = [1259.0, -1760.0];
/// The core below the tower, and the walls of the restaurant on the roof.
const CORE: [P2; 8] = [
    [1250.5, -1763.2],
    [1248.8, -1757.0],
    [1248.2, -1736.4],
    [1254.3, -1734.9],
    [1263.9, -1752.9],
    [1265.6, -1759.2],
    [1266.3, -1779.2],
    [1260.2, -1780.8],
];
/// The stairs and the lifts stick out of one side, behind blind slabs.
const BLIND: P2 = [1270.6, -1755.0];
const BLIND_M: f64 = 5.2;
/// The foot, where the tower begins, its first floor and the band under the roof.
const FOOT: f64 = 14.2;
const SKIRT: f64 = 19.0;
const FIRST: f64 = 23.4;
const LAST: f64 = 154.0;
const TOP: f64 = 158.6;
const RIB: f64 = 1.25;

impl Model<'_> {
    pub(super) fn italia(&mut self, body: &Body) {
        self.over_the_roof(body, MIDDLE);
        let ring = self.rim(body);
        let blind = self.local(BLIND);
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            if dist(lerp(a, b, 0.5), blind) < BLIND_M {
                self.of(WHITE);
                self.sheet(p, [0.0, long], [SKIRT - 5.0, TOP + 3.5], 0.0);
                continue;
            }
            self.of(CONCRETE);
            self.sheet(p, [0.0, long], [SKIRT, FIRST], 0.0);
            self.sheet(p, [0.0, long], [LAST, TOP], 0.0);
            self.of(RIBBED_BAYS);
            self.glazed(p, [0.0, long], [FIRST, LAST], -0.25, from);
            if self.near {
                self.of(CONCRETE);
                let first = (from / RIB).ceil() as usize;
                let last = ((from + long) / RIB).ceil() as usize;
                for i in first..last {
                    let u = i as f64 * RIB - from;
                    self.block_on(p, [u - 0.11, u + 0.11], [FIRST, LAST], [-0.25, 0.14]);
                }
            }
            from += long;
        }
        self.of(CONCRETE);
        let rows = [([SKIRT, SKIRT + 0.5], 0.18), ([FIRST - 1.0, FIRST], 0.16)];
        self.hoops(&ring, &rows);
        self.hoops(&ring, &[([TOP - 0.9, TOP], 0.3)]);
        let color = self.stone();
        let under: Vec<P3> = ring.iter().map(|q| [q[0], SKIRT, q[1]]).collect();
        self.lens_lid(&under, -1.0, color);
        // The terrace under it: a dark core and round columns.
        let core = CORE.map(|q| self.local(q));
        self.of(DARK).upright(&core, [FOOT, SKIRT]);
        if self.near {
            self.of(CONCRETE);
            let color = self.stone();
            let mut to_next = 3.0;
            for k in 0..ring.len() {
                let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
                while to_next < long {
                    let c = p.at(to_next, 0.0, -1.5);
                    self.column([c[0], c[2]], 0.55, [FOOT, SKIRT], color);
                    to_next += 7.8;
                }
                to_next -= long;
            }
        }
        self.restaurant(&core);
    }

    /// Glass under a flat lid, and the mast on top.
    fn restaurant(&mut self, core: &[P2]) {
        let (low, high) = (TOP - 0.8, TOP + 6.2);
        let c = lerp(core[0], core[4], 0.5);
        let wide: Vec<P2> = core.iter().map(|q| lerp(c, *q, 1.08)).collect();
        self.of(GLASS).upright(&wide, [low, high]);
        self.of(DARK);
        let rows = [([high - 0.9, high], 0.55), ([low + 2.2, low + 3.1], 0.2)];
        self.hoops(&wide, &rows);
        let dark = self.stone();
        let lid: Vec<P3> = wide.iter().map(|q| [q[0], high, q[1]]).collect();
        self.lens_lid(&lid, 1.0, dark);
        if !self.near {
            return;
        }
        let mast = |y: f64| [c[0] + 0.8, high + y, c[1] + 0.5];
        for (x, z) in [(0.0, 0.0), (1.6, 0.0), (0.8, 1.4)] {
            let foot = [c[0] + x, high, c[1] + z];
            self.limb(foot, mast(8.0), [0.07, 0.05], 4, dark);
        }
        for y in [2.0, 4.0, 5.6] {
            let at = mast(y);
            let end = [at[0] + 1.3, at[1] + 0.2, at[2] + 0.7];
            self.limb(at, end, [0.35, 0.35], 6, dark);
        }
        self.limb(mast(8.0), mast(15.0), [0.06, 0.02], 4, dark);
    }

    /// Walls round a closed line, plain.
    pub(super) fn upright(&mut self, ring: &[P2], y: P2) {
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            self.glazed(p, [0.0, long], y, 0.0, from);
            from += long;
        }
    }

    /// A lid that every corner sees from the middle.
    pub(super) fn lens_lid(&mut self, rim: &[P3], up: f64, color: [u8; 4]) {
        let part = 1.0 / rim.len() as f64;
        let c = rim
            .iter()
            .fold([0.0; 2], |c, q| add(c, mul([q[0], q[2]], part)));
        for k in 0..rim.len() {
            let (a, b) = (rim[k], rim[(k + 1) % rim.len()]);
            self.shell(&[[c[0], a[1], c[1]], a, b], [0.0, up, 0.0], color);
        }
    }

    /// The foot: shops behind white fins, a ribbon of glass and a smooth wall over it.
    pub(super) fn italia_foot(&mut self, body: &Body) {
        const BAY: f64 = 2.4;
        let top = self.over_the_roof(body, MIDDLE);
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            self.of(GLASS);
            self.glazed(p, [0.0, long], [low, top], -0.55, from);
            if self.near {
                self.of(WHITE);
                let first = (from / BAY).ceil() as usize;
                let last = ((from + long) / BAY).ceil() as usize;
                for i in first..last {
                    let u = i as f64 * BAY - from;
                    self.block_on(p, [u - 0.12, u + 0.12], [low, 4.3], [-0.55, 0.1]);
                    self.block_on(p, [u - 0.05, u + 0.05], [6.2, 9.2], [-0.55, -0.2]);
                }
            }
            from += long;
        }
        let rows = [
            ([4.3, 6.2], 0.0),
            ([4.1, 4.35], 1.3),
            ([9.2, top + 1.0], 0.0),
        ];
        self.of(WHITE).hoops(&ring, &rows);
    }

    /// The wing round the back, nearly blind: squares in relief with a slit in each.
    pub(super) fn italia_wing(&mut self, body: &Body) {
        let top = self.over_the_roof(body, MIDDLE);
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        self.of(GLASS).upright(&ring, [low, 5.0]);
        self.of(SQUARES).upright(&ring, [5.0, top + 0.8]);
        let rows = [([4.6, 5.5], 0.4), ([top, top + 0.9], 0.15)];
        self.of(CONCRETE).hoops(&ring, &rows);
    }
}
