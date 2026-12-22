//! Cars left along the kerb of the quieter streets, always in the same places.

use std::collections::HashMap;

use dc_world::{Street, StreetClass, StreetGraph};

use crate::chance::Chance;
use crate::geometry::{Line, Point, Pose};
use crate::lanes::PARKED_M;

const SPOT_M: f32 = 5.6;
/// Clear of corners, m.
const CORNER_M: f32 = 11.0;
const CELL_M: f32 = 64.0;
const AXLES_M: f32 = 2.49;

/// On how many sides cars are left: none, the right one or both.
pub fn sides(street: &Street) -> u8 {
    if !matches!(
        street.class,
        StreetClass::Residential | StreetClass::Tertiary
    ) {
        return 0;
    }
    let lanes = if street.one_way { 1.0 } else { 2.0 };
    let spare = street.width_m - lanes * 2.7;
    if street.one_way {
        u8::from(spare >= PARKED_M) + u8::from(spare >= 2.0 * PARKED_M)
    } else {
        // Two-way: each side has its own kerb, or none has.
        if spare >= 2.0 * PARKED_M - 1.7 { 2 } else { 0 }
    }
}

/// Every place with a car in it, found by where it is.
#[derive(Debug, Default)]
pub struct Spots {
    pub all: Vec<Pose>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

fn cell(p: Point) -> (i32, i32) {
    (
        (p[0] / CELL_M).floor() as i32,
        (p[2] / CELL_M).floor() as i32,
    )
}

impl Spots {
    /// `share` of the places are taken.
    pub fn build(graph: &StreetGraph, share: f32) -> Self {
        let mut spots = Self::default();
        for (i, street) in graph.streets.iter().enumerate() {
            let sides = sides(street);
            let line = Line::new(street.points.clone());
            let room = line.length() - 2.0 * CORNER_M;
            if sides == 0 || room < SPOT_M {
                continue;
            }
            let mut chance = Chance::new(0x9A2C ^ (i as u64) << 20);
            let count = (room / SPOT_M) as usize;
            for side in 0..sides {
                for k in 0..count {
                    if chance.share() > share {
                        continue;
                    }
                    let s = CORNER_M
                        + (k as f32 + 0.5) * room / count as f32
                        + chance.between(-0.35, 0.35);
                    let aside = street.width_m * 0.5 - 1.02 + chance.between(-0.08, 0.1);
                    let aside = if side == 0 { aside } else { -aside };
                    let axle = |ahead: f32| line.stretch(s + ahead, s + ahead + 0.01, aside)[0];
                    let (a, b) = (axle(AXLES_M * 0.5), axle(-AXLES_M * 0.5));
                    // On the left kerb of a two-way street they face back.
                    let turned = side == 1 && !street.one_way;
                    let (front, rear) = if turned { (b, a) } else { (a, b) };
                    spots
                        .cells
                        .entry(cell(a))
                        .or_default()
                        .push(spots.all.len() as u32);
                    spots.all.push(Pose { front, rear });
                }
            }
        }
        spots
    }

    /// Indices of the places closer than `reach` to `p`.
    pub fn near(&self, p: Point, reach: f32) -> Vec<u32> {
        let low = cell([p[0] - reach, 0.0, p[2] - reach]);
        let high = cell([p[0] + reach, 0.0, p[2] + reach]);
        let mut out = Vec::new();
        for x in low.0..=high.0 {
            for z in low.1..=high.1 {
                for i in self.cells.get(&(x, z)).map_or(&[][..], Vec::as_slice) {
                    let at = self.all[*i as usize].front;
                    if (at[0] - p[0]).hypot(at[2] - p[2]) < reach {
                        out.push(*i);
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::tests::street;

    #[test]
    fn cars_are_left_by_the_kerb_of_quiet_streets_only() {
        let ends = [[0.0, 0.0], [0.0, 120.0]];
        let quiet = street(StreetClass::Residential, 8.0, false, [0, 1], ends);
        let avenue = street(StreetClass::Primary, 13.0, true, [0, 1], ends);
        assert_eq!((sides(&quiet), sides(&avenue)), (2, 0));
        let spots = Spots::build(
            &StreetGraph {
                streets: vec![quiet],
            },
            1.0,
        );
        assert!(spots.all.len() > 25, "{}", spots.all.len());
        for pose in &spots.all {
            let p = pose.middle();
            assert!((2.7..=3.15).contains(&p[0].abs()), "{p:?}");
            assert!((9.0..=111.0).contains(&p[2]));
            // Traffic keeps right: who parks on the west side heads south.
            assert_eq!(pose.heading()[1] > 0.0, p[0] < 0.0);
        }
        assert_eq!(spots.near([0.0, 0.0, 60.0], 300.0).len(), spots.all.len());
        assert!(spots.near([0.0, 0.0, 60.0], 10.0).len() < 8);
    }
}
