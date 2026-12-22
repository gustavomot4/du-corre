//! Cars left along the kerb of the quieter streets, always in the same places.

use std::collections::HashMap;

use dc_world::StreetGraph;

use crate::chance::Chance;
use crate::geometry::{Line, Point, Pose, dot};

const SPOT_M: f32 = 5.6;
/// Clear of corners, m.
const CORNER_M: f32 = 11.0;
const CELL_M: f32 = 64.0;
const AXLES_M: f32 = 2.49;
/// Nobody parks where the street turns more than this (cosine) over the length
/// around the place: a car could not get past.
const BEND_REACH_M: f32 = 9.0;
const BEND: f32 = 0.94;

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
            let sides = street.parked_sides();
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
                    let before = line.heading((s - BEND_REACH_M).max(0.0));
                    let after = line.heading((s + BEND_REACH_M).min(line.length()));
                    if dot(before, after) < BEND {
                        continue;
                    }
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
    use dc_world::StreetClass;

    #[test]
    fn cars_are_left_by_the_kerb_of_quiet_streets_only() {
        let ends = [[0.0, 0.0], [0.0, 120.0]];
        let quiet = street(StreetClass::Residential, 8.0, false, [0, 1], ends);
        let avenue = street(StreetClass::Primary, 13.0, true, [0, 1], ends);
        assert_eq!((quiet.parked_sides(), avenue.parked_sides()), (2, 0));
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
