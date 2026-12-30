//! The ground around Estação Júlio Prestes: the square in front of its colonnade and
//! the pavement of Rua Mauá, in the plan of `landmarks/julio.rs`.

use dc_world::PropKind;

use crate::geo::{P2, add, dot, mul, sub};
use crate::old_town::Planted;

/// The north end of the front on the square, as the plan moves it, and the plan: along
/// the front towards Rua Mauá, and into the building.
pub const CORNER: P2 = [1562.3, -2643.7];
pub const ALONG: P2 = [0.569_920, 0.821_700];
pub const IN: P2 = [0.821_700, -0.569_920];

pub fn on_map([x, z]: P2) -> P2 {
    add(CORNER, add(mul(ALONG, x), mul(IN, z)))
}

fn on_plan(p: P2) -> P2 {
    let d = sub(p, CORNER);
    [dot(d, ALONG), dot(d, IN)]
}

/// The square in front of the colonnade, and the pavement round the tower.
const SQUARE: [P2; 4] = [[-16.0, -27.0], [102.0, -27.0], [102.0, 0.5], [-16.0, 0.5]];
const CORNER_OF_MAUA: [P2; 5] = [
    [102.0, -20.0],
    [112.0, -16.0],
    [146.0, 22.0],
    [146.0, 42.0],
    [102.0, 6.0],
];

/// The yard of the cars behind, as far as the red offices.
const YARD: [P2; 9] = [
    [6.0, 60.0],
    [6.0, 90.0],
    [84.0, 98.0],
    [150.0, 100.0],
    [186.0, 128.0],
    [194.0, 116.0],
    [146.0, 56.0],
    [142.0, 44.0],
    [121.0, 60.0],
];

pub fn yard() -> Vec<P2> {
    YARD.map(on_map).to_vec()
}

pub fn outlines() -> Vec<Vec<P2>> {
    vec![
        SQUARE.map(on_map).to_vec(),
        CORNER_OF_MAUA.map(on_map).to_vec(),
        yard(),
    ]
}

pub fn holds(p: P2) -> bool {
    let [x, z] = on_plan(p);
    let square = (-16.0..102.0).contains(&x) && (-27.0..0.5).contains(&z);
    let corner = (102.0..146.0).contains(&x) && z > (x - 120.0) * 1.12 - 14.0 && z < 42.0;
    square || corner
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
    for k in 0..6 {
        put(
            PropKind::TripleLamp,
            [-4.0 + 20.0 * f64::from(k), -14.0],
            1.0,
        );
    }
    for k in 0..5 {
        put(PropKind::Grove, [6.0 + 20.0 * f64::from(k), -23.5], 0.7);
    }
    for (k, at) in [
        [20.0, 74.0],
        [44.0, 80.0],
        [68.0, 82.0],
        [100.0, 78.0],
        [124.0, 84.0],
        [150.0, 88.0],
        [172.0, 112.0],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Grove, at, 0.75 + 0.08 * (k % 3) as f64);
    }
    for at in [[32.0, 66.0], [84.0, 72.0], [116.0, 72.0], [160.0, 100.0]] {
        put(PropKind::OldLamp, at, 1.0);
    }
    put(PropKind::TripleLamp, [134.0, 8.0], 1.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{dist, right};

    #[test]
    fn the_plan_is_seen_from_the_square() {
        assert!(dist(right(IN), ALONG) < 1e-4);
        assert!(holds(on_map([50.0, -10.0])) && !holds(on_map([50.0, 10.0])));
        assert!(holds(on_map([113.0, -5.0])) && !holds(on_map([130.0, -20.0])));
        for thing in planted() {
            let [x, z] = on_plan(thing.at);
            assert!(holds(thing.at) || z > 60.0, "{x} {z}");
        }
    }
}
