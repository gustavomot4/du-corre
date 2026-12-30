//! Pátio do Colégio on the plan, where São Paulo began in 1554: the open square
//! between the college of the Jesuits, the two offices of Justice and the court.
//! What stands there is in `landmarks/college.rs`, its paving in
//! `college_floor.gdshaderinc`: change the three together. Outlines of
//! OpenStreetMap; the rest from photographs that were only looked at (docs/mapa.md).
//!
//! In metres: along the front of the college to the north, and out into the square.

use dc_world::PropKind;

use crate::geo::{P2, add, dot, inside, mul, sub};
use crate::old_town::Planted;

/// The southern corner of the front of the church, the way north along it and the
/// way it looks.
pub const CORNER: P2 = [2363.9, -1454.5];
pub const NORTH: P2 = [-0.3865, -0.9223];
pub const OUT: P2 = [-0.9223, 0.3865];
/// The column to the founders.
pub const COLUMN: P2 = [25.0, 22.0];
/// The bell of peace, by the slope.
pub const BELL: P2 = [64.3, 5.8];

/// What is paved: up to the walls, and to the kerbs on the other sides.
const SQUARE: [P2; 10] = [
    [-9.0, 42.0],
    [-9.0, -4.0],
    [2.0, -4.0],
    [46.5, -4.0],
    [50.0, -8.0],
    [72.0, -8.0],
    [72.0, 25.0],
    [57.0, 31.5],
    [33.0, 41.0],
    [20.0, 45.0],
];
/// Where nobody but us puts a post or a tree.
const KEPT: [P2; 8] = [
    [-7.0, 34.0],
    [-7.0, -4.0],
    [71.0, -8.0],
    [71.0, 17.5],
    [57.0, 23.5],
    [33.0, 32.5],
    [20.0, 35.5],
    [5.0, 36.0],
];

pub fn on_map([north, out]: P2) -> P2 {
    add(CORNER, add(mul(NORTH, north), mul(OUT, out)))
}

fn on_plan(p: P2) -> P2 {
    let d = sub(p, CORNER);
    [dot(d, NORTH), dot(d, OUT)]
}

pub fn outline() -> Vec<P2> {
    SQUARE.map(on_map).to_vec()
}

pub fn holds(p: P2) -> bool {
    inside(on_plan(p), &[SQUARE.to_vec()])
}

pub fn taken(p: P2) -> bool {
    inside(on_plan(p), &[KEPT.to_vec()])
}

/// The old trees by the slope, the hedges of the column and the posts.
pub fn planted() -> Vec<Planted> {
    let mut out = Vec::new();
    let mut put = |kind, q: P2, scale| {
        out.push(Planted {
            kind,
            at: on_map(q),
            scale,
        });
    };
    for (k, q) in [
        [52.5, -3.0],
        [59.0, -5.0],
        [66.5, -4.0],
        [69.0, 1.5],
        [69.0, 11.0],
        [62.0, 14.5],
        [54.5, 5.0],
        [55.5, 17.5],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Grove, q, 1.05 + 0.08 * (k % 4) as f64);
    }
    for q in [
        [-5.0, 9.0],
        [-5.0, 32.0],
        [12.0, 32.5],
        [40.0, 26.0],
        [49.5, 11.0],
        [58.5, 0.5],
    ] {
        put(PropKind::TripleLamp, q, 1.0);
    }
    // One hedge at each corner of the steps.
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        for (x, z) in [(6.6, 5.0), (6.6, 6.6), (5.0, 6.6)] {
            put(PropKind::Bush, [COLUMN[0] + a * x, COLUMN[1] + b * z], 0.85);
        }
    }
    for q in [[2.0, 2.5], [48.0, 5.0], [36.0, 28.0]] {
        put(PropKind::Bin, q, 1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::dist;

    #[test]
    fn the_plan_goes_there_and_back() {
        for q in [COLUMN, BELL, [0.0, 0.0]] {
            assert!(dist(on_plan(on_map(q)), q) < 0.02);
        }
    }

    #[test]
    fn everything_stands_on_the_square_and_off_the_column() {
        for thing in planted() {
            assert!(holds(thing.at) && taken(thing.at), "{:?}", thing.at);
            assert!(dist(on_plan(thing.at), COLUMN) > 6.0, "{:?}", thing.at);
        }
    }
}
