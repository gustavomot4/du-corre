//! The ground around the Mercado Municipal, in the plan of `landmarks/market.rs`.

use dc_world::PropKind;

use crate::geo::{P2, add, dot, mul, sub};
use crate::old_town::Planted;

/// Its north corner on Rua da Cantareira, as the plan moves it, and the plan: along
/// the street towards the Parque Dom Pedro, and into the building.
pub const CORNER: P2 = [2454.9, -2206.9];
pub const ALONG: P2 = [-0.373_278, 0.927_720];
pub const IN: P2 = [0.927_720, 0.373_278];

pub fn on_map([x, z]: P2) -> P2 {
    add(CORNER, add(mul(ALONG, x), mul(IN, z)))
}

/// The yards round it, up to the pavements of the streets.
const YARD: [P2; 4] = [[-26.0, 0.5], [178.0, 0.5], [178.0, 118.0], [-26.0, 118.0]];

pub fn yard() -> Vec<P2> {
    YARD.map(on_map).to_vec()
}

pub fn holds(p: P2) -> bool {
    let d = sub(p, CORNER);
    let [x, z] = [dot(d, ALONG), dot(d, IN)];
    (-26.0..178.0).contains(&x) && (0.5..118.0).contains(&z)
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
        [-13.0, 34.0],
        [-14.0, 52.0],
        [-13.0, 70.0],
        [165.0, 40.0],
        [166.0, 58.0],
        [165.0, 76.0],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Grove, at, 0.72 + 0.07 * (k % 3) as f64);
    }
    for at in [
        [-6.0, 42.0],
        [-6.0, 80.0],
        [158.0, 48.0],
        [158.0, 84.0],
        [76.0, 90.0],
    ] {
        put(PropKind::OldLamp, at, 1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{dist, right};

    #[test]
    fn the_plan_is_seen_from_the_street() {
        assert!(dist(right(IN), ALONG) < 1e-4);
        for thing in planted() {
            assert!(holds(thing.at));
        }
    }
}
