//! Estação da Luz on the plan: the building by the park, the shed behind it and the
//! cutting the trains come in by, below the streets. What stands there is in
//! `landmarks/luz.rs`. Outlines and tracks of OpenStreetMap; the depth from
//! photographs that were only looked at (docs/mapa.md).
//!
//! In metres: along the front to the west, as seen from the park, and in from it.

use dc_world::PropKind;

use crate::geo::{P2, Rect, add, dot, mul, sub};
use crate::old_town::Planted;
use crate::terrain::Terrain;

/// The eastern corner of the front; along it, and in. This part of the city was moved
/// (`plan.rs`), and these are places of the game.
pub const CORNER: P2 = [2167.955, -2522.447];
pub const WEST: P2 = [-0.962_802, -0.270_21];
pub const IN: P2 = [-0.270_21, 0.962_802];

/// The cutting: its ends, and its walls to the north and to the south.
pub const ENDS: P2 = [-60.0, 214.0];
pub const WALLS: P2 = [19.7, 55.3];
/// Floor of the tracks below the street, and of the platforms.
pub const TRACKS: f64 = -5.6;
pub const PLATFORMS: f64 = -4.45;
/// The ground goes lower than that, so that it is never seen.
const SUNK: f64 = 30.0;
/// And from a little outside the walls on: the bank a cell of it makes stays behind
/// them.
const BEYOND: f64 = 1.1;
/// Paving laid from the walls outwards, over that bank.
pub const COVER: f64 = 6.9;

pub fn on_map([west, into]: P2) -> P2 {
    add(CORNER, add(mul(WEST, west), mul(IN, into)))
}

fn on_plan(p: P2) -> P2 {
    let d = sub(p, CORNER);
    [dot(d, WEST), dot(d, IN)]
}

fn within(p: P2, by: f64) -> bool {
    let [x, z] = on_plan(p);
    (ENDS[0] - by..ENDS[1] + by).contains(&x) && (WALLS[0] - by..WALLS[1] + by).contains(&z)
}

/// Digs the cutting.
pub fn sink(terrain: &mut Terrain) {
    let ring = [
        on_map([ENDS[0], WALLS[0]]),
        on_map([ENDS[1], WALLS[0]]),
        on_map([ENDS[1], WALLS[1]]),
        on_map([ENDS[0], WALLS[1]]),
    ];
    let bounds = Rect::around(&ring).grown(8.0);
    let nodes: Vec<(usize, usize)> = terrain.nodes_in(&bounds).collect();
    for (i, j) in nodes {
        if within(terrain.node(i, j), BEYOND) {
            let at = j * terrain.nx + i;
            terrain.heights[at] -= SUNK;
        }
    }
}

/// Where nobody but us puts anything.
pub fn taken(p: P2) -> bool {
    within(p, COVER + 0.5)
}

/// The forecourt towards the park, from the kerb to the walls.
const FORECOURT: [P2; 4] = [[-58.0, -4.0], [150.0, -4.0], [150.0, 14.5], [-58.0, 14.5]];
/// And the side of Rua Mauá.
const BEHIND: [P2; 4] = [[-58.0, 60.0], [214.0, 60.0], [214.0, 66.0], [-58.0, 66.0]];

/// The square where Avenida Cásper Líbero arrives.
const ARRIVAL: [P2; 4] = [[56.0, 66.0], [106.0, 66.0], [106.0, 104.0], [56.0, 104.0]];
/// The square over the metro, with its domes of glass.
const METRO: [P2; 4] = [[-64.0, 74.0], [62.0, 74.0], [62.0, 152.0], [-64.0, 152.0]];
/// And the ground of the Pinacoteca, up to the street.
const MUSEUM: [P2; 4] = [[-66.0, -27.0], [6.0, -27.0], [6.0, -134.0], [-66.0, -134.0]];

/// The three domes of the metro: two are cut along a straight line.
pub const DOMES: [&[P2]; 3] = [
    &[
        [-29.0, 121.6],
        [-24.8, 123.1],
        [-22.2, 127.1],
        [-20.5, 132.3],
        [-20.4, 136.2],
        [-21.6, 139.1],
        [-23.2, 141.4],
        [-26.1, 142.5],
        [-29.5, 142.4],
        [-32.1, 141.7],
        [-34.3, 139.9],
        [-36.4, 136.3],
        [-37.9, 130.7],
        [-37.0, 126.8],
        [-35.8, 124.1],
        [-33.4, 122.0],
    ],
    &[
        [-21.2, 112.6],
        [-30.1, 88.8],
        [-24.5, 92.0],
        [-20.3, 96.4],
        [-18.5, 100.7],
        [-17.3, 105.8],
        [-17.7, 111.2],
    ],
    &[
        [-47.3, 122.8],
        [-56.2, 99.0],
        [-58.3, 105.1],
        [-58.6, 111.1],
        [-57.1, 115.6],
        [-54.6, 120.2],
        [-50.8, 124.0],
    ],
];

/// How the ground of a place around the station is paved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Floor {
    Granite,
    Concrete,
}

pub fn outlines() -> Vec<Vec<P2>> {
    [FORECOURT, BEHIND, ARRIVAL, MUSEUM, METRO]
        .map(|ring| ring.map(on_map).to_vec())
        .into()
}

fn lies_in(ring: &[P2; 4], [x, z]: P2) -> bool {
    let far = ring[2];
    let (a, b) = (ring[0][0].min(far[0]), ring[0][0].max(far[0]));
    let (c, d) = (ring[0][1].min(far[1]), ring[0][1].max(far[1]));
    (a..b).contains(&x) && (c..d).contains(&z)
}

/// Neither walls of yards nor grass.
pub fn is_open(p: P2) -> bool {
    let [x, z] = on_plan(p);
    (-66.0..218.0).contains(&x) && (-6.0..68.0).contains(&z)
        || lies_in(&ARRIVAL, [x, z])
        || lies_in(&MUSEUM, [x, z])
        || lies_in(&METRO, [x, z])
}

pub fn holds(p: P2) -> bool {
    let [x, z] = on_plan(p);
    (-60.0..214.0).contains(&x) && ((-6.0..15.0).contains(&z) || (59.0..67.0).contains(&z))
        || lies_in(&ARRIVAL, [x, z])
        || lies_in(&MUSEUM, [x, z])
        || lies_in(&METRO, [x, z])
}

pub fn floor(p: P2) -> Option<Floor> {
    let q = on_plan(p);
    if lies_in(&MUSEUM, q) || lies_in(&METRO, q) {
        return Some(Floor::Concrete);
    }
    holds(p).then_some(Floor::Granite)
}

pub fn planted() -> Vec<Planted> {
    let mut out = Vec::new();
    for k in 0..6 {
        out.push(Planted {
            kind: PropKind::TripleLamp,
            at: on_map([8.0 + 27.0 * f64::from(k), -3.2]),
            scale: 1.0,
        });
    }
    for x in [-50.0, -40.0, -30.0] {
        out.push(Planted {
            kind: PropKind::Palm,
            at: on_map([x, 2.0]),
            scale: 0.8,
        });
    }
    // Trees and lamps between the cars of the Pinacoteca, and around the domes.
    for (k, at) in [
        [-56.0, -44.0],
        [-46.0, -40.0],
        [-20.0, -40.0],
        [-9.0, -43.0],
        [1.0, -40.0],
        [-14.0, 80.0],
        [-24.0, 80.0],
        [-34.0, 80.0],
        [-8.0, 116.0],
        [4.0, 118.0],
        [16.0, 116.0],
        [28.0, 118.0],
        [40.0, 116.0],
        [52.0, 118.0],
        [2.0, 134.0],
        [18.0, 136.0],
        [34.0, 134.0],
        [50.0, 136.0],
        [-46.0, 140.0],
        [-58.0, 142.0],
        [-10.0, 146.0],
    ]
    .into_iter()
    .enumerate()
    {
        out.push(Planted {
            kind: PropKind::Grove,
            at: on_map(at),
            scale: 0.72 + 0.07 * (k % 4) as f64,
        });
    }
    for at in [
        [-51.0, -36.5],
        [-36.0, -36.5],
        [-25.0, -36.5],
        [-4.0, -36.5],
        [-12.0, 100.0],
        [-38.0, 90.0],
        [-40.0, 114.0],
        [-8.0, 130.0],
        [10.0, 126.0],
        [26.0, 126.0],
        [42.0, 126.0],
    ] {
        out.push(Planted {
            kind: PropKind::OldLamp,
            at: on_map(at),
            scale: 1.0,
        });
    }
    for at in [
        [8.0, 121.0],
        [24.0, 121.0],
        [44.0, 121.0],
        [-14.0, 104.0],
        [-40.0, 104.0],
    ] {
        out.push(Planted {
            kind: PropKind::Bush,
            at: on_map(at),
            scale: 1.2,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{dist, right};

    #[test]
    fn west_is_to_the_right_of_who_looks_at_the_front() {
        assert!(dist(right(IN), WEST) < 1e-4);
        assert!(taken(on_map([80.0, 40.0])) && !taken(on_map([80.0, 5.0])));
        for thing in planted() {
            assert!(!taken(thing.at));
        }
    }
}
