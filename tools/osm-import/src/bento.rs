//! Largo São Bento on the plan: the pavement before the monastery, the trees, and the
//! trench of concrete where the metro sees the sky. What stands there is in
//! `landmarks/bento.rs`. Outlines of OpenStreetMap; the depth of the trench from
//! photographs that were only looked at (docs/mapa.md).
//!
//! In metres: along the front to the church, as seen from the square, and in.

use dc_world::PropKind;

use crate::geo::{P2, Rect, add, dot, inside, mul, right, sub, unit};
use crate::old_town::Planted;
use crate::terrain::Terrain;

/// The corner of the college by the viaduct; along the front, and in.
pub const CORNER: P2 = [2187.918, -1966.456];
pub const ALONG: P2 = [0.891_725, 0.452_577];
pub const IN: P2 = [0.452_577, -0.891_725];

/// The trench, convex, with the outside on the left hand of who goes round it.
pub const TRENCH: [P2; 6] = [
    [53.5, -25.0],
    [53.5, -39.0],
    [26.0, -39.0],
    [21.6, -36.5],
    [20.6, -30.5],
    [24.0, -25.0],
];
/// Its floor below the square.
pub const FLOOR: f64 = -4.6;
/// The ground goes lower than that, so that it is never seen.
const SUNK: f64 = 14.0;
/// And from a little outside the walls on.
const BEYOND: f64 = 0.6;
/// Paving laid from the walls outwards, over the bank a cell of the ground makes.
pub const COVER: f64 = 6.4;

/// From the viaduct to Rua Florêncio de Abreu, and down to the street.
const SQUARE: [P2; 14] = [
    [-20.0, -1.5],
    [0.0, 0.6],
    [77.0, 0.8],
    [73.0, -9.0],
    [66.0, -45.5],
    [45.0, -46.0],
    [29.0, -47.4],
    [19.6, -49.2],
    [8.4, -54.4],
    [-8.0, -42.4],
    [-1.7, -34.2],
    [1.1, -24.5],
    [-7.0, -20.0],
    [-20.9, -21.0],
];

pub fn on_map([x, z]: P2) -> P2 {
    add(CORNER, add(mul(ALONG, x), mul(IN, z)))
}

fn on_plan(p: P2) -> P2 {
    let d = sub(p, CORNER);
    [dot(d, ALONG), dot(d, IN)]
}

/// Metres from the walls of the trench outwards, less than none inside.
fn past_the_walls(q: P2) -> f64 {
    (0..TRENCH.len())
        .map(|k| {
            let (a, b) = (TRENCH[k], TRENCH[(k + 1) % TRENCH.len()]);
            dot(sub(q, a), outwards(a, b))
        })
        .fold(f64::MIN, f64::max)
}

pub fn outwards(a: P2, b: P2) -> P2 {
    right(unit(sub(b, a)))
}

/// The outline of the trench this much wider.
pub fn wider(by: f64) -> [P2; 6] {
    let n = TRENCH.len();
    std::array::from_fn(|k| {
        let before = outwards(TRENCH[(k + n - 1) % n], TRENCH[k]);
        let after = outwards(TRENCH[k], TRENCH[(k + 1) % n]);
        let both = add(before, after);
        add(TRENCH[k], mul(both, by / (1.0 + dot(before, after))))
    })
}

/// Digs the trench.
pub fn sink(terrain: &mut Terrain) {
    let bounds = Rect::around(&TRENCH.map(on_map)).grown(4.0);
    let nodes: Vec<(usize, usize)> = terrain.nodes_in(&bounds).collect();
    for (i, j) in nodes {
        if past_the_walls(on_plan(terrain.node(i, j))) < BEYOND {
            let at = j * terrain.nx + i;
            terrain.heights[at] -= SUNK;
        }
    }
}

/// The square as it was before the trench, at a place of the plan.
pub fn before(terrain: &Terrain, q: P2) -> f64 {
    terrain
        .weights(on_map(q))
        .iter()
        .map(|(k, w)| {
            let node = terrain.node(k % terrain.nx, k / terrain.nx);
            let dug = past_the_walls(on_plan(node)) < BEYOND;
            w * (terrain.heights[*k] + if dug { SUNK } else { 0.0 })
        })
        .sum()
}

/// Where nobody but us puts anything.
pub fn taken(p: P2) -> bool {
    past_the_walls(on_plan(p)) < COVER + 0.4
}

pub fn outline() -> Vec<P2> {
    SQUARE.map(on_map).to_vec()
}

pub fn holds(p: P2) -> bool {
    inside(on_plan(p), &[SQUARE.to_vec()])
}

pub fn planted() -> Vec<Planted> {
    let mut out = Vec::new();
    let mut put = |kind, at: P2, scale| {
        out.push(Planted {
            kind,
            at: on_map(at),
            scale,
        });
    };
    for (k, at) in [
        [6.0, -17.0],
        [11.5, -21.5],
        [5.0, -28.0],
        [10.0, -34.0],
        [4.5, -40.0],
        [13.0, -41.0],
        [38.0, -16.0],
        [63.0, -36.0],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Grove, at, 1.0 + 0.09 * (k % 4) as f64);
    }
    for at in [
        [9.0, -44.5],
        [6.5, -46.0],
        [2.5, -30.0],
        [8.0, -30.5],
        [12.0, -28.5],
    ] {
        put(PropKind::Bush, at, 1.3);
    }
    for at in [
        [-6.0, -10.0],
        [16.0, -13.0],
        [34.0, -13.5],
        [52.0, -13.0],
        [66.0, -20.0],
        [14.0, -47.0],
    ] {
        put(PropKind::TripleLamp, at, 1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::dist;

    #[test]
    fn the_plan_is_seen_from_the_square() {
        assert!(dist(right(IN), ALONG) < 1e-4);
        assert!(holds(on_map([40.0, -10.0])) && !holds(on_map([40.0, 10.0])));
        for thing in planted() {
            assert!(holds(thing.at) && !taken(thing.at), "{:?}", thing.at);
        }
    }

    #[test]
    fn the_trench_stays_clear_of_the_front_and_of_the_street() {
        assert!(past_the_walls([40.0, -32.0]) < -6.0);
        assert!((past_the_walls([40.0, -20.0]) - 5.0).abs() < 1e-6);
        for corner in wider(COVER) {
            assert!(holds(on_map(corner)), "{corner:?}");
        }
    }
}
