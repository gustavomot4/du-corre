//! Praça da Sé on the plan: the esplanade before the cathedral with the zero mark of
//! the city, its rows of palms and lamps, and the beds behind them. What stands
//! there is in `landmarks/se.rs`, its paving in `se_floor.gdshaderinc`: change the
//! three together. Outlines of OpenStreetMap; the rest from photographs that were
//! only looked at (docs/mapa.md).
//!
//! In metres: ahead of the doors of the cathedral, and across to the right of who
//! comes out of them.

use dc_world::PropKind;

use crate::geo::{P2, add, dot, inside, lerp, mul, sub, unit};
use crate::old_town::Planted;

/// The foot of the front of the cathedral, and the way it looks.
const DOORS: P2 = [2222.0, -1173.0];
const AHEAD: P2 = [0.41, -0.912];
/// The zero mark of the city: ahead, across.
pub const ZERO: P2 = [52.4, -2.0];
/// The esplanade of stone slabs, up to the feet of the palms.
const ESPLANADE: [P2; 2] = [[18.0, 104.0], [-12.5, 8.5]];

const OUTLINE: [P2; 14] = [
    [17.6, -25.8],
    [188.8, -25.2],
    [175.9, 22.0],
    [119.8, 29.3],
    [123.3, 98.0],
    [180.4, 158.7],
    [162.7, 170.9],
    [151.2, 177.2],
    [140.0, 182.1],
    [126.8, 185.0],
    [-28.1, 184.8],
    [-27.8, 32.6],
    [18.6, 32.6],
    [18.5, 17.4],
];

/// The beds of grass, each in walls of ribbed concrete as low as a bench.
pub const BEDS: [&[P2]; 9] = [
    &[
        [49.6, 67.0],
        [49.5, 54.1],
        [18.9, 54.0],
        [18.9, 46.5],
        [49.5, 46.6],
        [49.4, 19.7],
        [46.0, 19.7],
        [46.0, 17.4],
        [18.5, 17.4],
        [18.6, 32.6],
        [9.7, 32.6],
        [9.7, 34.9],
        [15.2, 34.9],
        [15.3, 68.2],
        [32.0, 68.2],
        [32.0, 69.2],
        [38.2, 69.2],
        [38.2, 67.0],
    ],
    &[
        [55.4, 19.7],
        [55.5, 43.9],
        [61.7, 43.9],
        [61.7, 46.6],
        [86.5, 46.6],
        [86.5, 34.4],
        [91.7, 34.4],
        [91.6, 17.5],
        [65.9, 17.5],
        [65.9, 19.7],
    ],
    &[
        [99.1, 21.8],
        [99.2, 58.1],
        [109.8, 58.1],
        [109.8, 53.8],
        [104.1, 53.8],
        [104.1, 31.4],
        [109.8, 31.4],
        [109.7, 21.8],
    ],
    // Round the pool in the middle.
    &[
        [55.7, 121.0],
        [55.7, 130.3],
        [64.0, 130.4],
        [64.0, 137.6],
        [75.2, 137.6],
        [75.2, 135.2],
        [98.0, 135.3],
        [98.0, 132.7],
        [113.2, 132.7],
        [113.2, 121.1],
        [110.2, 121.1],
        [110.1, 91.5],
        [113.1, 91.5],
        [113.1, 73.5],
        [76.1, 73.5],
        [76.2, 77.9],
        [70.5, 77.9],
        [70.5, 76.8],
        [61.8, 76.8],
        [61.8, 88.2],
        [55.6, 88.2],
        [55.6, 91.4],
        [72.5, 91.5],
        [72.5, 85.4],
        [81.6, 85.4],
        [81.5, 81.3],
        [96.6, 81.3],
        [96.7, 91.5],
        [100.7, 91.5],
        [100.7, 121.1],
        [96.8, 121.1],
        [96.8, 127.8],
        [86.2, 127.8],
        [86.2, 129.7],
        [75.1, 129.7],
        [75.1, 127.1],
        [60.3, 127.1],
        [60.3, 121.1],
    ],
    &[
        [49.6, 91.4],
        [49.6, 83.4],
        [47.1, 83.4],
        [47.2, 89.6],
        [34.3, 89.6],
        [34.3, 83.4],
        [32.0, 83.4],
        [32.0, 85.4],
        [15.3, 85.4],
        [15.3, 79.1],
        [1.6, 79.1],
        [1.7, 99.5],
        [11.7, 99.5],
        [11.7, 101.0],
        [15.3, 101.0],
        [15.3, 117.5],
        [27.1, 117.5],
        [27.1, 141.5],
        [24.0, 141.5],
        [24.0, 146.5],
        [35.7, 146.5],
        [35.7, 144.8],
        [45.1, 144.8],
        [45.0, 139.2],
        [35.6, 139.2],
        [35.6, 136.1],
        [30.3, 136.0],
        [30.2, 126.3],
        [35.6, 126.4],
        [35.6, 121.0],
        [49.7, 121.0],
        [49.7, 119.0],
        [29.4, 119.0],
        [29.4, 114.8],
        [19.2, 114.8],
        [19.1, 98.4],
        [2.9, 98.3],
        [2.9, 92.1],
        [17.1, 92.1],
        [17.1, 88.7],
        [25.0, 88.7],
        [25.1, 95.3],
        [49.6, 95.3],
    ],
    &[[13.5, 125.5], [-6.4, 125.5], [-6.3, 164.1], [13.6, 164.1]],
    &[
        [-7.3, 81.0],
        [-7.5, 32.6],
        [-27.8, 32.6],
        [-27.8, 45.9],
        [-13.6, 45.9],
        [-13.6, 56.9],
        [-27.8, 56.9],
        [-27.9, 80.9],
    ],
    &[
        [113.4, 181.6],
        [113.3, 152.9],
        [93.1, 152.9],
        [93.1, 161.6],
        [71.0, 161.6],
        [70.9, 152.8],
        [64.0, 152.8],
        [64.0, 158.1],
        [61.6, 158.1],
        [61.6, 181.5],
    ],
    &[
        [50.2, 181.5],
        [50.1, 158.0],
        [40.4, 158.0],
        [40.4, 161.5],
        [23.0, 161.5],
        [23.0, 170.6],
        [-6.2, 170.6],
        [-6.2, 181.4],
    ],
];

fn across() -> P2 {
    let a = unit(AHEAD);
    [-a[1], a[0]]
}

/// On the map, a point of the plan.
pub fn on_map([ahead, side]: P2) -> P2 {
    add(DOORS, add(mul(unit(AHEAD), ahead), mul(across(), side)))
}

/// And back.
fn on_plan(p: P2) -> P2 {
    let d = sub(p, DOORS);
    [dot(d, unit(AHEAD)), dot(d, across())]
}

/// Where the front of a monument looks, and the way from left to right behind it.
pub fn axes() -> [P2; 2] {
    [across(), unit(AHEAD)]
}

pub fn holds(p: P2) -> bool {
    inside(on_plan(p), &[OUTLINE.to_vec()])
}

/// Before the doors, where nobody may put a stand.
pub fn is_esplanade(p: P2) -> bool {
    let [ahead, side] = on_plan(p);
    (13.0..106.0).contains(&ahead) && (-20.5..19.0).contains(&side)
}

fn is_bed(q: P2) -> bool {
    BEDS.iter().any(|ring| inside(q, &[ring.to_vec()]))
}

/// The square is planted by hand; only its beds are left to the usual gardener.
pub fn taken(p: P2) -> bool {
    let q = on_plan(p);
    let near_wall = |d: P2| !is_bed(add(q, d));
    // Nothing between the mark and the doors: that is the picture people take.
    let view = (-1.0..24.0).contains(&q[0]) && (-28.0..28.0).contains(&q[1]);
    view || inside(q, &[OUTLINE.to_vec()])
        && [[0.7, 0.0], [-0.7, 0.0], [0.0, 0.7], [0.0, -0.7]]
            .into_iter()
            .any(near_wall)
}

/// What stands in rows and groves on the paving.
pub fn planted() -> Vec<Planted> {
    let mut out = Vec::new();
    let mut put = |kind, q: P2, scale| {
        out.push(Planted {
            kind,
            at: on_map(q),
            scale,
        });
    };
    let [ahead, side] = ESPLANADE;
    for k in 0..13_u32 {
        let s = 23.0 + 5.72 * f64::from(k);
        // Two centuries of storms: no two of them are as tall.
        for (row, t) in [(0, side[0] - 3.2), (1, side[1] + 3.2)] {
            let tall = [1.12, 1.2, 1.05, 1.16, 1.0][((k + 3 * row) % 5) as usize];
            put(PropKind::Palm, [s, t], tall);
        }
    }
    for k in 0..7_u32 {
        let s = lerp(
            [ahead[0] + 3.0, 0.0],
            [ahead[1] - 3.0, 0.0],
            f64::from(k) / 6.0,
        )[0];
        put(PropKind::TripleLamp, [s, side[0] + 0.7], 1.0);
        put(PropKind::TripleLamp, [s, side[1] - 0.7], 1.0);
    }
    // The old trees that close the esplanade.
    for (k, q) in [
        [109.0, -17.0],
        [110.0, -7.5],
        [109.5, 4.0],
        [111.0, 14.0],
        [120.0, -20.0],
        [121.0, -10.5],
        [120.0, 8.0],
        [122.0, 18.0],
        [132.0, -16.0],
        [133.0, -5.0],
        [134.0, 7.0],
        [132.5, 19.0],
        [145.0, -20.0],
        [146.0, -9.0],
        [147.0, 5.0],
        [146.0, 16.0],
        [158.0, -15.0],
        [159.0, -2.0],
        [160.0, 11.0],
        [171.0, -18.0],
        [172.0, -5.0],
        [170.0, 9.0],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Grove, q, 1.15 + 0.08 * (k % 4) as f64);
    }
    for q in [
        [52.5, 31.0],
        [52.5, 50.0],
        [52.5, 72.0],
        [95.5, 24.0],
        [95.5, 44.0],
        [95.5, 64.0],
        [75.0, 64.0],
        [30.0, 73.5],
        [10.0, 73.5],
        [116.5, 40.0],
        [116.5, 66.0],
        [116.5, 90.0],
        [117.0, 115.0],
        [117.0, 140.0],
        [52.5, 104.0],
        [52.5, 128.0],
        [55.5, 148.0],
        [18.0, 150.0],
        [-15.0, 100.0],
        [-15.0, 130.0],
        [-15.0, 160.0],
    ] {
        put(PropKind::TripleLamp, q, 1.0);
    }
    // And the gardens, thick with trees where the square looks at the palace.
    for (k, q) in [
        [22.0, 25.0],
        [44.0, 24.0],
        [25.0, 60.0],
        [36.0, 62.0],
        [12.0, 45.0],
        [59.0, 40.0],
        [76.0, 42.0],
        [83.0, 36.0],
        [102.0, 27.0],
        [101.5, 41.0],
        [104.0, 55.8],
        [58.5, 83.0],
        [68.0, 81.0],
        [106.0, 86.0],
        [105.5, 95.5],
        [106.0, 107.0],
        [105.0, 127.0],
        [92.0, 131.5],
        [69.5, 132.5],
        [58.0, 126.0],
        [40.5, 141.8],
        [31.5, 119.5],
        [21.0, 91.0],
        [8.0, 88.0],
        [24.0, 104.0],
        [38.0, 92.5],
        [-1.0, 131.0],
        [8.5, 137.0],
        [-1.0, 146.0],
        [8.0, 155.0],
        [-20.0, 39.0],
        [-10.5, 51.0],
        [-20.0, 66.0],
        [-14.0, 75.0],
        [67.5, 170.0],
        [80.0, 172.0],
        [93.0, 170.0],
        [104.0, 163.0],
        [106.0, 175.0],
        [44.0, 170.0],
        [32.0, 174.0],
        [14.0, 176.0],
        [0.0, 176.0],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Grove, q, 1.0 + 0.09 * (k % 5) as f64);
    }
    // Low palms and shrubs along the walls beside the esplanade.
    for (k, q) in [
        [24.0, 19.4],
        [29.0, 21.0],
        [34.5, 19.2],
        [40.0, 20.6],
        [58.0, 21.8],
        [63.5, 22.4],
        [70.0, 19.6],
        [76.0, 20.8],
        [82.5, 19.4],
        [88.5, 21.2],
        [101.5, 24.0],
        [101.5, 33.0],
        [101.5, 45.0],
        [58.5, 122.6],
        [105.0, 78.0],
        [90.0, 77.0],
        [105.0, 100.0],
        [105.5, 112.0],
    ]
    .into_iter()
    .enumerate()
    {
        put(PropKind::Bush, q, 1.0 + 0.2 * (k % 3) as f64);
    }
    for k in 0..6 {
        put(
            PropKind::Bin,
            [24.0 + 14.6 * f64::from(k), side[1] + 1.2],
            1.0,
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::dist;

    #[test]
    fn the_plan_and_the_map_are_the_same_place() {
        let q = [73.0, -11.0];
        assert!(dist(on_plan(on_map(q)), q) < 1e-9);
        // Who comes out of the doors has the palace of justice on the right.
        assert!(on_plan([2323.0, -1076.0])[1] > 100.0);
        assert!(holds(on_map(ZERO)) && taken(on_map(ZERO)));
        // Grass is for the gardener, the way between two beds is not.
        assert!(!taken(on_map([30.0, 25.0])) && taken(on_map([52.5, 60.0])));
    }

    #[test]
    fn nothing_hides_the_zero_mark() {
        for thing in planted() {
            assert!(holds(thing.at), "{:?}", on_plan(thing.at));
            assert!(dist(on_plan(thing.at), ZERO) > 8.0);
        }
    }
}
