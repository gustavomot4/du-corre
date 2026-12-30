//! Reasons to stop that are not the road: a bus at its stop, somebody getting
//! out at the kerb with the hazard lights on, a car that parks and another that
//! leaves its place.

use dc_world::{Block, Grid, Prop, PropKind};

use crate::geometry::{Line, Point, dot, right};
use crate::lanes::LaneNet;

/// A bus stop is on the kerb, this far from the lane at most, m.
const STOP_REACH_M: f32 = 6.5;
/// A lane this close to the street of the bars belongs to it, m.
const LIVELY_M: f32 = 9.0;
/// Half of a cycle lane, m, and how often along a lane it is looked for, m.
const RIDE_HALF_M: f32 = 1.25;
const RIDE_EVERY_M: f32 = 8.0;

/// What there is along the streets that matters to who drives.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub bus_stops: Vec<Point>,
    /// Along the streets that are full of people at night, x and z.
    pub lively: Vec<[f32; 2]>,
    /// The middles of the cycle lanes.
    pub rides: Vec<Vec<Point>>,
}

impl Places {
    /// The bus stops standing in a block of the map.
    pub fn add_block(&mut self, block: &Block) {
        let (x, z) = block.id.origin();
        let stop = |p: &&Prop| matches!(p.kind, PropKind::BusStop | PropKind::BusTotem);
        let stops = block.props.iter().filter(stop);
        self.bus_stops
            .extend(stops.map(|p| [x + p.position[0], p.position[1], z + p.position[2]]));
    }

    /// Tells the lanes what is beside them.
    pub(crate) fn settle(&self, net: &mut LaneNet) {
        let rides: Vec<Line> = self.rides.iter().map(|r| Line::new(r.clone())).collect();
        let mut grid = Grid::default();
        for (i, ride) in rides.iter().enumerate() {
            grid.add_line(i as u32, ride.points.iter().map(|p| [p[0], p[2]]));
        }
        for lane in net.lanes.iter_mut().filter(|l| !l.turn) {
            if lane.beside[1].is_none() {
                let room = room_beside(&lane.line, lane.left_m, &rides, &grid);
                lane.left_m = lane.left_m.min(room);
            }
            let (low, high) = lane.line.bounds();
            let within = |x: f32, z: f32, by: f32| {
                x > low[0] - by && x < high[0] + by && z > low[1] - by && z < high[1] + by
            };
            // Only from the lane by the kerb, and with the stop on its right.
            if lane.beside[0].is_none() {
                for at in &self.bus_stops {
                    if !within(at[0], at[2], STOP_REACH_M) {
                        continue;
                    }
                    let Some(near) = lane.line.nearest(*at, 0.0) else {
                        continue;
                    };
                    let p = lane.line.at(near.along);
                    let side = right(lane.line.heading(near.along));
                    let out = dot([at[0] - p[0], at[2] - p[2]], side);
                    let inside = near.along > 14.0 && near.along < lane.line.length() - 6.0;
                    if near.distance < STOP_REACH_M && out > 0.0 && inside {
                        lane.halts.push(near.along);
                    }
                }
                lane.halts.sort_by(f32::total_cmp);
            }
            let middle = lane.line.at(lane.line.length() * 0.5);
            lane.lively = self.lively.iter().any(|q| {
                within(q[0], q[1], LIVELY_M)
                    && lane
                        .line
                        .nearest([q[0], middle[1], q[1]], 0.0)
                        .is_some_and(|n| {
                            n.distance < LIVELY_M
                                && n.along > 1.0
                                && n.along < lane.line.length() - 1.0
                        })
            });
        }
    }
}

/// From the middle of a lane to the cycle lane beside it, m: as little as it is
/// along most of it. Only told when it is less than `most`.
fn room_beside(line: &Line, most: f32, rides: &[Line], grid: &Grid) -> f32 {
    let count = (line.length() / RIDE_EVERY_M).ceil().max(1.0) as usize;
    let mut rooms: Vec<f32> = (0..=count)
        .map(|k| {
            let p = line.at(line.length() * k as f32 / count as f32);
            let near = grid.around([p[0], p[2]], most.max(0.0) + RIDE_HALF_M);
            let near = near
                .iter()
                .filter_map(|r| rides[*r as usize].nearest(p, 0.0));
            near.map(|n| n.distance).fold(f32::INFINITY, f32::min) - RIDE_HALF_M
        })
        .collect();
    rooms.sort_by(f32::total_cmp);
    rooms[count / 4].max(0.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// People get on and off.
    Bus,
    /// Somebody gets out; the hazard lights are on.
    Drop,
    /// Into this place of `Spots`.
    Park(u32),
}

/// A stop somebody means to make.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Errand {
    pub lane: u32,
    /// Where the front axle comes to stand, along the lane, m.
    pub s: f32,
    /// How far to the right of the middle of the lane, m.
    pub aside: f32,
    /// How long it takes, once there, s.
    pub left_s: f32,
    pub why: Why,
}

impl Errand {
    /// From this far on they pull over, m.
    pub fn pulls_over(&self) -> f32 {
        match self.why {
            // Sideways first, and then some to come out straight.
            Why::Park(_) => self.aside.abs() * 2.0 + 5.0,
            _ => 16.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::tests::street;
    use dc_world::{StreetClass, StreetGraph};

    #[test]
    fn only_the_lane_beside_the_bicycles_leaves_them_room() {
        let ends = [[0.0, 0.0], [120.0, 0.0]];
        let graph = StreetGraph {
            streets: vec![street(StreetClass::Primary, 13.4, true, [0, 1], ends)],
        };
        let mut net = LaneNet::build(&graph, &[]);
        // Heading east the left is towards -z, and the last lane is 5 m from the
        // middle of the street.
        let places = Places {
            rides: vec![vec![[-10.0, 0.0, -7.3], [130.0, 0.0, -7.3]]],
            ..Places::default()
        };
        places.settle(&mut net);
        let left: Vec<f32> = net.lanes.iter().map(|l| l.left_m).collect();
        assert!(
            (left[3] - (7.3 - 5.025 - RIDE_HALF_M)).abs() < 0.01,
            "{left:?}"
        );
        assert!(
            left[..3].iter().all(|m| (m - 1.675).abs() < 0.01),
            "{left:?}"
        );
    }
}
