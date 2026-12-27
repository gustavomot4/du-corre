//! Where somebody driving along is going to be in a moment: the places further
//! on where a street could be closed in front of them.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::path::Leg;
use crate::reach::{at, length, project};
use crate::roads::Roads;
use crate::streets::StreetClass;

type Point = [f32; 3];

/// One place every so often along a street, and none this near a corner, m.
const EVERY_M: f32 = 12.0;
const CORNER_M: f32 = 13.0;
/// Turning all the way back is as unlikely as this much more road, m; going
/// straight on costs nothing.
const TURN_M: f32 = 90.0;

/// A place across a street that somebody may be about to go through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chokepoint {
    /// The middle of the room between the parked cars, on the road.
    pub at: Point,
    /// The way they would come through, (x, z).
    pub heading: [f32; 2],
    /// Room between the parked cars, or the kerbs, m.
    pub room_m: f32,
    /// How far they have to drive to get here, m.
    pub away_m: f32,
    /// How much they have to turn on the way, m of road it is worth.
    pub turns_m: f32,
}

impl Roads {
    /// Places between `reach.0` and `reach.1` metres of driving ahead of a car
    /// at `from` going towards `heading`, both (x, z).
    pub fn chokepoints(
        &self,
        from: [f32; 2],
        heading: [f32; 2],
        reach: (f32, f32),
    ) -> Vec<Chokepoint> {
        let Some(street) = self.nearest_street(from, false) else {
            return Vec::new();
        };
        let (_, way) = project(&self.streets[street].points, from);
        // Whoever goes the wrong way up a one-way street gets the same.
        let first = Leg {
            street,
            backwards: way[0] * heading[0] + way[1] * heading[1] < 0.0,
        };
        let mut known = vec![f32::INFINITY; self.streets.len() * 2];
        // What is left of the first leg starts behind the car.
        let start = -project(&self.line(first), from).0;
        let mut open = BinaryHeap::from([(Reverse(0_u32), first.index(), 0)]);
        // Where each leg begins for them, m, and the turns so far.
        let mut begins = vec![(start, 0.0_f32)];
        let mut found = Vec::new();
        while let Some((_, index, note)) = open.pop() {
            let (away, turns) = begins[note];
            if away + turns >= known[index] {
                continue;
            }
            known[index] = away + turns;
            let leg = Leg::from_index(index);
            let line = self.line(leg);
            let long = self.long_m(leg.street);
            self.along_leg(leg, (away, turns), reach, &mut found);
            if away + long > reach.1 || long <= 0.0 {
                continue;
            }
            let arriving = at(&line, long).1;
            for &(next, back) in self.after(leg) {
                if back {
                    continue;
                }
                let onward = at(&self.line(Leg::from_index(next)), 0.0).1;
                let straight = arriving[0] * onward[0] + arriving[1] * onward[1];
                let turns = turns + TURN_M * 0.5 * (1.0 - straight);
                let cost = (away + long + turns).max(0.0);
                open.push((Reverse((cost * 100.0) as u32), next, begins.len()));
                begins.push((away + long, turns));
            }
        }
        found
    }

    /// The places on one leg that begins `begins.0` metres from the car.
    fn along_leg(
        &self,
        leg: Leg,
        begins: (f32, f32),
        reach: (f32, f32),
        out: &mut Vec<Chokepoint>,
    ) {
        let street = &self.streets[leg.street];
        if street.class == StreetClass::Service {
            return;
        }
        let long = length(&street.points);
        // The room is told for the way the traffic runs.
        let [inner, kerb] = street.clear_room();
        let near = if street.one_way { inner } else { -kerb };
        let (room_m, aside) = (kerb - near, (kerb + near) * 0.5);
        let mut along = CORNER_M;
        while along <= long - CORNER_M {
            let away_m = begins.0 + along;
            if (reach.0..reach.1).contains(&away_m) {
                let forwards = if leg.backwards { long - along } else { along };
                let (p, way) = at(&street.points, forwards);
                let heading = if leg.backwards {
                    [-way[0], -way[1]]
                } else {
                    way
                };
                out.push(Chokepoint {
                    at: [p[0] - way[1] * aside, p[1], p[2] + way[0] * aside],
                    heading,
                    room_m,
                    away_m,
                    turns_m: begins.1,
                });
            }
            along += EVERY_M;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streets::{Street, StreetGraph};

    fn street(nodes: [u32; 2], points: [[f32; 2]; 2], one_way: bool) -> Street {
        Street {
            name: String::new(),
            class: StreetClass::Secondary,
            width_m: 9.0,
            one_way,
            bus_lane: false,
            start_node: nodes[0],
            end_node: nodes[1],
            points: points.map(|[x, z]| [x, 0.0, z]).to_vec(),
        }
    }

    /// West to east, with a street to the south halfway.
    fn tee() -> Roads {
        Roads::from(StreetGraph {
            streets: vec![
                street([1, 2], [[0.0, 0.0], [100.0, 0.0]], false),
                street([2, 3], [[100.0, 0.0], [300.0, 0.0]], true),
                street([2, 4], [[100.0, 0.0], [100.0, 200.0]], false),
            ],
        })
    }

    #[test]
    fn what_lies_ahead_is_found_on_every_branch_and_straight_on_costs_least() {
        let all = tee().chokepoints([20.0, 1.0], [1.0, 0.0], (120.0, 200.0));
        assert!(all.iter().all(|c| (120.0..200.0).contains(&c.away_m)));
        let (on, off): (Vec<&Chokepoint>, Vec<&Chokepoint>) =
            all.iter().partition(|c| c.at[0] > 101.0);
        assert!(on.len() > 3 && off.len() > 3, "{} {}", on.len(), off.len());
        assert!(
            on.iter()
                .all(|c| c.turns_m < 1.0 && c.heading == [1.0, 0.0])
        );
        assert!(off.iter().all(|c| c.turns_m > 40.0));
        // 20 m along, so 100 m further east is 120 m of driving past the start.
        let first = on.iter().map(|c| c.at[0]).fold(f32::INFINITY, f32::min);
        assert!((140.0..153.0).contains(&first), "{first}");
        // The whole two-way street, kerb to kerb.
        assert!(off.iter().all(|c| c.room_m == 9.0 && c.at[0] == 100.0));
    }

    #[test]
    fn nothing_behind_the_car_counts_and_corners_stay_free() {
        let all = tee().chokepoints([250.0, 0.0], [-1.0, 0.0], (20.0, 400.0));
        assert!(!all.is_empty());
        assert!(all.iter().all(|c| c.at[0] < 231.0), "{all:?}");
        let corner = |c: &Chokepoint| (c.at[0] - 100.0).hypot(c.at[2]);
        assert!(all.iter().all(|c| corner(c) > 12.0), "{all:?}");
    }
}
