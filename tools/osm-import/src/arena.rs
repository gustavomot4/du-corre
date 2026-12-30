//! The stadium of Itaquera on the plan: the square it stands on, the hollow of the
//! pitch and the car parks round it. What stands there is in `landmarks/arena.rs`.
//! Outlines of OpenStreetMap; heights from the elevation model, flown over while it
//! was being built, and from photographs that were only looked at (docs/itaquera.md).
//!
//! In metres: to the east from the south-western corner of the building, and north.

use dc_world::PropKind;

use crate::geo::{P2, Rect, add, dist, dot, inside, lerp, mul, project, sub};
use crate::old_town::Planted;
use crate::terrain::Terrain;

pub const CORNER: P2 = [18_395.144, -1_668.577];
pub const EAST: P2 = [0.999_953, 0.009_713];
pub const NORTH: P2 = [0.009_713, -0.999_953];

/// The square above the zero of the game, and the pitch below the square.
pub const SQUARE: f64 = -28.6;
pub const PITCH: f64 = -10.0;
/// The ground goes lower than that, so that it is never seen.
const SUNK: f64 = 30.0;
/// The first row of seats and the last one of the lower ring: the middle of its
/// sides, and how much of its corners is cut.
pub const FIELD: Ring = Ring {
    x: [110.6, 192.6],
    z: [54.4, 173.4],
    cut: 7.0,
};
pub const RIM: Ring = Ring {
    x: [93.0, 210.2],
    z: [36.8, 191.0],
    cut: 17.3,
};

/// A rectangle without its corners.
#[derive(Clone, Copy)]
pub struct Ring {
    pub x: P2,
    pub z: P2,
    pub cut: f64,
}

impl Ring {
    /// From the southern end of the west side on, clockwise as seen on a map.
    pub fn corners(&self) -> [P2; 8] {
        let ([a, b], [c, d], k) = (self.x, self.z, self.cut);
        [
            [a, c + k],
            [a, d - k],
            [a + k, d],
            [b - k, d],
            [b, d - k],
            [b, c + k],
            [b - k, c],
            [a + k, c],
        ]
    }

    fn holds(&self, [x, z]: P2, by: f64) -> bool {
        let ([a, b], [c, d]) = (self.x, self.z);
        let deep = (x - a).min(b - x).min(z - c).min(d - z) - by;
        let corner = (x - a).min(b - x) + (z - c).min(d - z) - self.cut - by * 1.42;
        deep > 0.0 && corner > 0.0
    }
}

/// What is level: the square and the walks round the building.
const LEVEL: [P2; 10] = [
    [-14.0, -26.0],
    [62.0, -30.0],
    [110.0, -34.0],
    [232.0, -34.0],
    [262.0, -20.0],
    [300.0, 30.0],
    [302.0, 262.0],
    [236.0, 282.0],
    [40.0, 270.0],
    [-14.0, 270.0],
];
/// The banks of grass from there down to the streets, as long as they are.
const BANK_M: f64 = 22.0;

/// The ground of the stadium, inside of its fence.
const GROUNDS: [P2; 25] = [
    [-209.5, 261.1],
    [-136.3, 261.2],
    [-75.8, 284.8],
    [77.0, 284.6],
    [114.0, 311.1],
    [195.6, 325.3],
    [253.9, 323.3],
    [253.5, 298.3],
    [306.0, 297.0],
    [351.4, 276.1],
    [399.0, 270.6],
    [415.1, 149.5],
    [427.6, 66.1],
    [339.9, 71.5],
    [339.6, 52.9],
    [310.8, 8.2],
    [280.7, -38.6],
    [242.3, -98.6],
    [79.7, -66.1],
    [66.9, -92.6],
    [-26.2, -60.1],
    [-76.7, -30.9],
    [-105.4, 38.1],
    [-140.8, 123.3],
    [-236.0, 238.4],
];
/// The two car parks.
const WEST_PARK: [P2; 9] = [
    [-11.5, -25.2],
    [-25.4, -40.3],
    [-75.0, -11.7],
    [-96.7, 3.7],
    [-125.9, 100.5],
    [-153.1, 136.9],
    [-230.0, 221.1],
    [-219.5, 252.2],
    [-11.5, 269.1],
];
const EAST_PARK: [P2; 5] = [
    [300.4, 234.2],
    [301.3, 87.3],
    [385.8, 87.8],
    [399.7, 127.0],
    [388.6, 234.7],
];

/// The footbridge from the station of the metro, whose end it is, to the square: its
/// way and how long it is.
pub const BRIDGE: P2 = [18_875.7, -2_089.0];
pub const OVER: P2 = [0.183_44, 0.983_03];
pub const BRIDGE_M: f64 = 141.0;

pub fn on_map([east, north]: P2) -> P2 {
    add(CORNER, add(mul(EAST, east), mul(NORTH, north)))
}

fn on_plan(p: P2) -> P2 {
    let d = sub(p, CORNER);
    [dot(d, EAST), dot(d, NORTH)]
}

fn lies_in(ring: &[P2], q: P2) -> bool {
    inside(q, &[ring.to_vec()])
}

fn away_from(ring: &[P2], q: P2) -> f64 {
    (0..ring.len())
        .map(|k| project(q, ring[k], ring[(k + 1) % ring.len()]).1)
        .fold(f64::MAX, f64::min)
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Levels the square and digs the hollow of the pitch.
pub fn sink(terrain: &mut Terrain) {
    let around = Rect::around(&LEVEL.map(on_map));
    let bounds = WEST_PARK
        .iter()
        .fold(around, |mut r, p| {
            r.grow_to(on_map(*p));
            r
        })
        .grown(BANK_M + 4.0);
    let nodes: Vec<(usize, usize)> = terrain.nodes_in(&bounds).collect();
    for (i, j) in nodes {
        let q = on_plan(terrain.node(i, j));
        let at = j * terrain.nx + i;
        // The elevation model still has the trench of the works beside the building.
        let share = if lies_in(&WEST_PARK, q) {
            1.0
        } else {
            1.0 - smooth(away_from(&WEST_PARK, q) / BANK_M)
        };
        let was = terrain.heights[at];
        let was = was + share * (was.max(SQUARE - 0.7) - was);
        terrain.heights[at] = was;
        let away = if lies_in(&LEVEL, q) {
            0.0
        } else {
            away_from(&LEVEL, q)
        };
        if away > BANK_M {
            continue;
        }
        terrain.heights[at] = SQUARE + (was - SQUARE) * smooth(away / BANK_M);
        if RIM.holds(q, 0.6) {
            terrain.heights[at] = SQUARE - SUNK;
        }
    }
}

/// Where nobody but us puts anything.
pub fn taken(p: P2) -> bool {
    let q = on_plan(p);
    let [x, z] = q;
    (-2.0..302.0).contains(&x) && (-30.0..262.0).contains(&z)
        || lies_in(&WEST_PARK, q)
        || lies_in(&EAST_PARK, q)
}

/// Neither walls of yards nor grass.
pub fn is_open(p: P2) -> bool {
    lies_in(&GROUNDS, on_plan(p))
}

/// Slabs and asphalt, by `arena_floor.gdshaderinc`.
pub fn holds(p: P2) -> bool {
    let q = on_plan(p);
    lies_in(&LEVEL, q) || lies_in(&WEST_PARK, q) || lies_in(&EAST_PARK, q)
}

pub fn outlines() -> Vec<Vec<P2>> {
    [&LEVEL[..], &WEST_PARK, &EAST_PARK]
        .map(|ring| ring.iter().copied().map(on_map).collect())
        .into()
}

/// Tall posts of the square and of the car parks.
pub const MASTS: [P2; 22] = [
    [4.0, 20.0],
    [4.0, 64.0],
    [4.0, 160.0],
    [4.0, 206.0],
    [40.0, -16.0],
    [214.0, -26.0],
    [262.0, 6.0],
    [290.0, 60.0],
    [290.0, 112.0],
    [290.0, 164.0],
    [290.0, 216.0],
    [236.0, 262.0],
    [186.0, 266.0],
    [100.0, 262.0],
    [20.0, 262.0],
    [-60.0, 20.0],
    [-60.0, 84.0],
    [-60.0, 148.0],
    [-60.0, 212.0],
    [-140.0, 190.0],
    [343.0, 124.0],
    [343.0, 198.0],
];

pub fn planted() -> Vec<Planted> {
    let mut out = Vec::new();
    // Young trees along the banks, as they were planted for the opening.
    let rows: [(P2, P2, f64); 6] = [
        ([-70.0, 279.0], [30.0, 279.0], 9.0),
        ([84.0, 288.0], [118.0, 305.0], 9.0),
        ([124.0, 306.0], [248.0, 316.0], 10.0),
        ([310.0, 288.0], [350.0, 270.0], 9.0),
        ([84.0, -62.0], [236.0, -92.0], 11.0),
        ([404.0, 220.0], [416.0, 100.0], 10.0),
    ];
    for (n, (a, b, every)) in rows.into_iter().enumerate() {
        let count = (dist(a, b) / every).round().max(1.0) as usize;
        for k in 0..=count {
            let side = if k % 2 == 0 { 0.0 } else { 3.0 };
            out.push(Planted {
                kind: if (k + n) % 5 == 3 {
                    PropKind::Palm
                } else {
                    PropKind::Grove
                },
                at: on_map(add(lerp(a, b, k as f64 / count as f64), [0.0, side])),
                scale: 0.55 + 0.08 * ((k * 7 + n) % 4) as f64,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::right;

    #[test]
    fn east_is_to_the_right_of_who_looks_north() {
        assert!(dist(right(NORTH), EAST) < 1e-4);
        // The hollow is inside of the last row, and the square is not in it.
        assert!(RIM.holds([150.0, 110.0], 1.0) && !RIM.holds([150.0, 30.0], 0.0));
        assert!(!RIM.holds([95.0, 39.0], 0.0));
        for thing in planted() {
            assert!(
                !taken(thing.at) && is_open(thing.at),
                "{:?}",
                on_plan(thing.at)
            );
        }
        for mast in MASTS {
            assert!(holds(on_map(mast)), "{mast:?}");
        }
    }
}
