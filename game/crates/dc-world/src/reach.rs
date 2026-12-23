//! The shortest drive from one place to any other, and the places along the
//! streets where a car can pull over.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::path::{Leg, direction, flat_distance};
use crate::streets::{StreetClass, StreetGraph};

type Point = [f32; 3];

/// Starting against the way the car faces, as if it had driven this far.
const TURN_ROUND_M: f32 = 60.0;
/// Turning back at a dead end. Anywhere else it is not allowed.
const DEAD_END_M: f32 = 40.0;
/// Every junction costs a little, so a zigzag loses to a straight avenue.
const JUNCTION_M: f32 = 8.0;
/// How far from the kerb a stopping place is: beside the parked cars.
const KERB_M: f32 = 3.2;
/// Stops keep this far from the junctions at both ends of a stretch.
const CLEAR_M: f32 = 26.0;
/// One stop per this much street.
const STOP_EVERY_M: f32 = 110.0;
/// A turn starts and ends this far from the junction, plus half a lane.
const TURN_M: f32 = 6.0;
/// Below this change of direction (cosine) a joint is rounded.
const STRAIGHT: f32 = 0.96;

/// A place at the side of a street, facing the way traffic runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    /// Name of the street.
    pub street: String,
    pub at: Point,
    /// (x, z), length 1.
    pub heading: [f32; 2],
    /// Room for cars going this way, m.
    pub width_m: f32,
    /// The stretch in `StreetGraph::streets`, and against which end it runs.
    pub stretch: usize,
    pub backwards: bool,
}

/// A way to drive somewhere.
#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    /// Lane centres, corners rounded.
    pub points: Vec<Point>,
    pub length_m: f32,
    /// Mean room for cars going this way, m: a measure of how much of it is
    /// avenue.
    pub width_m: f32,
}

/// Cost, the leg it ends on and the one before that.
type Arrival = (f32, Leg, Option<usize>);

/// Every place that can be driven to from one start.
pub struct Reach<'a> {
    graph: &'a StreetGraph,
    from: [f32; 2],
    /// The legs the drive can begin with, and what each costs extra.
    start: Vec<(Leg, f32)>,
    /// Cost of getting to the end of each leg, and the leg before it.
    best: Vec<(f32, Option<usize>)>,
}

impl StreetGraph {
    /// Works out the drives from `from` (x, z), respecting one-way streets.
    /// `heading` (x, z) is where the car faces. `None` without streets.
    ///
    /// From a one-way street that runs off the map, where nothing could be
    /// driven to, the drives begin on the nearest street with a way round.
    pub fn reach(&self, from: [f32; 2], heading: [f32; 2]) -> Option<Reach<'_>> {
        let leaving = self.leaving();
        let first = self.reach_along(self.nearest_street(from, None)?, from, heading, &leaving);
        let reached = first.best.iter().filter(|b| b.0.is_finite()).count();
        if reached * 2 >= self.legs().count() {
            return Some(first);
        }
        let rounds = self.rounds(&leaving);
        match self.nearest_street(from, Some(&rounds)) {
            Some(street) => Some(self.reach_along(street, from, heading, &leaving)),
            None => Some(first),
        }
    }

    /// The legs that leave from each node.
    pub(crate) fn leaving(&self) -> Vec<Vec<usize>> {
        let mut leaving: Vec<Vec<usize>> = Vec::new();
        for leg in self.legs() {
            let node = self.ends(leg).0 as usize;
            if leaving.len() <= node {
                leaving.resize(node + 1, Vec::new());
            }
            leaving[node].push(leg.index());
        }
        leaving
    }

    /// What can be driven right after a leg, and whether it means turning back,
    /// which is for dead ends only.
    pub(crate) fn after(&self, leg: Leg, leaving: &[Vec<usize>]) -> Vec<(usize, bool)> {
        let node = self.ends(leg).1 as usize;
        let onward = leaving.get(node).map_or(&[][..], Vec::as_slice);
        let back = |index: usize| Leg::from_index(index).street == leg.street;
        let dead_end = onward.iter().all(|&n| back(n));
        onward
            .iter()
            .filter(|&&n| dead_end || !back(n))
            .map(|&n| (n, back(n)))
            .collect()
    }

    /// Which legs lead to the part of the map where one can drive from anywhere
    /// to anywhere and back: from the others, one-way streets cut by the edge of
    /// the map, there is no return. Indexed as `Leg::index`.
    fn rounds(&self, leaving: &[Vec<usize>]) -> Vec<bool> {
        let size = self.streets.len() * 2;
        let mut onward = vec![Vec::new(); size];
        let mut backward = vec![Vec::new(); size];
        for leg in self.legs() {
            for (next, _) in self.after(leg, leaving) {
                onward[leg.index()].push(next);
                backward[next].push(leg.index());
            }
        }
        let flood = |from: usize, links: &[Vec<usize>]| {
            let mut seen = vec![false; size];
            let mut open = vec![from];
            seen[from] = true;
            while let Some(here) = open.pop() {
                for &next in &links[here] {
                    if !seen[next] {
                        seen[next] = true;
                        open.push(next);
                    }
                }
            }
            seen
        };
        let mut best = (0, vec![false; size]);
        let mut known = vec![false; size];
        for leg in self.legs() {
            if known[leg.index()] {
                continue;
            }
            let (there, back) = (flood(leg.index(), &onward), flood(leg.index(), &backward));
            let both: Vec<bool> = there.iter().zip(&back).map(|(a, b)| *a && *b).collect();
            for (known, both) in known.iter_mut().zip(&both) {
                *known |= *both;
            }
            let count = both.iter().filter(|b| **b).count();
            if count > best.0 {
                best = (count, back);
            }
            if best.0 * 2 >= self.legs().count() {
                break;
            }
        }
        best.1
    }

    fn reach_along(
        &self,
        street: usize,
        from: [f32; 2],
        heading: [f32; 2],
        leaving: &[Vec<usize>],
    ) -> Reach<'_> {
        let mut best = vec![(f32::INFINITY, None); self.streets.len() * 2];
        let mut queue = BinaryHeap::new();
        let mut start = Vec::new();
        for leg in self.legs().filter(|l| l.street == street) {
            let line = self.line(leg);
            let (along, way) = project(&line, from);
            let facing = way[0] * heading[0] + way[1] * heading[1];
            let turn = if facing < 0.0 && !self.streets[street].one_way {
                TURN_ROUND_M
            } else {
                0.0
            };
            best[leg.index()].0 = turn + length(&line) - along;
            queue.push(Reverse((order(best[leg.index()].0), leg.index())));
            start.push((leg, turn));
        }
        while let Some(Reverse((cost, index))) = queue.pop() {
            let so_far = best[index].0;
            if order(so_far) < cost {
                continue;
            }
            let here = Leg::from_index(index);
            for (next, back) in self.after(here, leaving) {
                let leg = Leg::from_index(next);
                let turn = if back { DEAD_END_M } else { JUNCTION_M };
                let total = so_far + turn + length(&self.line(leg));
                if total < best[next].0 {
                    best[next] = (total, Some(index));
                    queue.push(Reverse((order(total), next)));
                }
            }
        }
        Reach {
            graph: self,
            from,
            start,
            best,
        }
    }

    /// Where a car can pull over: on named streets, clear of the corners, with
    /// a way to get there and another to leave.
    pub fn stops(&self) -> Vec<Stop> {
        let mut out = Vec::new();
        let rounds = self.rounds(&self.leaving());
        // A handful of streets may have no way round at all.
        let few = rounds.iter().filter(|r| **r).count() * 2 < self.legs().count();
        for leg in self.legs().filter(|l| few || rounds[l.index()]) {
            let street = &self.streets[leg.street];
            if street.name.is_empty()
                || matches!(street.class, StreetClass::Trunk | StreetClass::Service)
            {
                continue;
            }
            let line = self.line(leg);
            let room = length(&line) - 2.0 * CLEAR_M;
            if room <= 0.0 {
                continue;
            }
            let aside = (street.width_m * 0.5 - KERB_M).max(0.0);
            let count = (room / STOP_EVERY_M).ceil().max(1.0);
            for index in 0..count as usize {
                let (p, way) = at(&line, CLEAR_M + room * (index as f32 + 0.5) / count);
                out.push(Stop {
                    street: street.name.clone(),
                    // To the right of the way, as in `lane`.
                    at: [p[0] - way[1] * aside, p[1], p[2] + way[0] * aside],
                    heading: way,
                    width_m: self.room(leg),
                    stretch: leg.street,
                    backwards: leg.backwards,
                });
            }
        }
        out
    }

    /// What comes after a stop when driving straight on, for up to `wanted`
    /// metres, along the lanes.
    pub fn onward(&self, stop: &Stop, wanted: f32) -> Vec<Point> {
        let mut leg = Leg {
            street: stop.stretch,
            backwards: stop.backwards,
        };
        if leg.street >= self.streets.len() {
            return Vec::new();
        }
        let lane = self.lane(leg);
        let mut points = cut(&lane, project(&lane, flat(stop.at)).0, f32::INFINITY);
        while length(&points) < wanted {
            let node = self.ends(leg).1;
            let line = self.line(leg);
            let arriving = direction(line[line.len() - 2], line[line.len() - 1]);
            let next = self
                .legs()
                .filter(|l| self.ends(*l).0 == node && l.street != leg.street)
                .map(|l| {
                    let line = self.line(l);
                    let leaving = direction(line[0], line[1]);
                    (arriving[0] * leaving[0] + arriving[1] * leaving[1], l)
                })
                .filter(|(straight, _)| *straight > 0.5)
                .max_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, next)) = next else {
                break;
            };
            leg = next;
            join(&mut points, self.lane(leg), self.room(leg) * 0.5);
        }
        cut(&points, 0.0, wanted)
    }

    /// Width a car going this way can use, past the parked ones, m.
    fn room(&self, leg: Leg) -> f32 {
        let [inner, kerb] = self.streets[leg.street].clear_room();
        kerb - inner
    }

    fn legs(&self) -> impl Iterator<Item = Leg> + '_ {
        self.streets
            .iter()
            .enumerate()
            .filter(|(_, street)| street.points.len() > 1)
            .flat_map(|(street, s)| {
                let ways = if s.one_way { 1 } else { 2 };
                [false, true]
                    .into_iter()
                    .take(ways)
                    .map(move |backwards| Leg { street, backwards })
            })
    }

    /// Nodes a leg leaves from and arrives at.
    pub(crate) fn ends(&self, leg: Leg) -> (u32, u32) {
        let street = &self.streets[leg.street];
        if leg.backwards {
            (street.end_node, street.start_node)
        } else {
            (street.start_node, street.end_node)
        }
    }

    /// The street nearest to a point (x, z), among those with a marked leg.
    pub(crate) fn nearest_street(&self, to: [f32; 2], among: Option<&[bool]>) -> Option<usize> {
        let away = |street: usize| {
            let points = &self.streets[street].points;
            let (along, _) = project(points, to);
            let (p, _) = at(points, along);
            (p[0] - to[0]).hypot(p[2] - to[1])
        };
        (0..self.streets.len())
            .filter(|&i| self.streets[i].points.len() > 1)
            .filter(|&i| among.is_none_or(|a| a[i * 2] || a[i * 2 + 1]))
            .map(|i| (away(i), i))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i)| i)
    }
}

impl Reach<'_> {
    /// About how far the drive to a stop is, m. `None` if no street leads
    /// there.
    pub fn length_to(&self, stop: &Stop) -> Option<f32> {
        self.arrive_at(stop).map(|(cost, ..)| cost)
    }

    /// The drive to a stop, ending in the lane beside it.
    pub fn drive_to(&self, stop: &Stop) -> Option<Drive> {
        let (_, last, before) = self.arrive_at(stop)?;
        Some(self.drive(last, before, flat(stop.at)))
    }

    /// The drive to the street nearest to a point (x, z), from either side.
    pub fn drive_near(&self, to: [f32; 2]) -> Option<Drive> {
        let street = self.graph.nearest_street(to, None)?;
        let both = [false, true].map(|backwards| Leg { street, backwards });
        let (_, last, before) = both
            .into_iter()
            .take(if self.graph.streets[street].one_way {
                1
            } else {
                2
            })
            .filter_map(|leg| self.arrival(leg, to))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some(self.drive(last, before, to))
    }

    fn arrive_at(&self, stop: &Stop) -> Option<Arrival> {
        let leg = Leg {
            street: stop.stretch,
            backwards: stop.backwards,
        };
        self.arrival(leg, flat(stop.at))
    }

    fn drive(&self, last: Leg, before: Option<usize>, to: [f32; 2]) -> Drive {
        let mut legs = vec![last];
        let mut previous = before;
        while let Some(index) = previous {
            legs.push(Leg::from_index(index));
            previous = self.best[index].1;
        }
        legs.reverse();
        let mut points: Vec<Point> = Vec::new();
        let mut room = 0.0;
        let final_leg = legs.len() - 1;
        for (index, leg) in legs.into_iter().enumerate() {
            let lane = self.graph.lane(leg);
            let from = if index == 0 {
                project(&lane, self.from).0
            } else {
                0.0
            };
            let until = if index == final_leg {
                project(&lane, to).0
            } else {
                f32::INFINITY
            };
            let part = cut(&lane, from, until);
            room += self.graph.room(leg) * length(&part);
            join(&mut points, part, self.graph.room(leg) * 0.5);
        }
        let length_m = length(&points);
        Drive {
            points,
            length_m,
            width_m: room / length_m.max(1.0),
        }
    }

    fn arrival(&self, leg: Leg, to: [f32; 2]) -> Option<Arrival> {
        let line = self.graph.line(leg);
        let (along, _) = project(&line, to);
        let (cost, before) = self.best[leg.index()];
        let mut found: Option<Arrival> = None;
        let mut offer = |cost: f32, before: Option<usize>| {
            if cost.is_finite() && found.is_none_or(|(c, ..)| cost < c) {
                found = Some((cost, leg, before));
            }
        };
        if before.is_some() {
            offer(cost - length(&line) + along, before);
        }
        if let Some((_, turn)) = self.start.iter().find(|(l, _)| *l == leg) {
            let from = project(&line, self.from).0;
            if along >= from {
                offer(turn + along - from, None);
            } else if before.is_none()
                && let Some((round, last)) = self.round_the_block(leg)
            {
                // Behind the car on the same street.
                offer(round + along, Some(last));
            }
        }
        found
    }

    /// Cheapest leg that leads back into the beginning of `leg`.
    fn round_the_block(&self, leg: Leg) -> Option<(f32, usize)> {
        let node = self.graph.ends(leg).0;
        self.graph
            .legs()
            .filter(|l| self.graph.ends(*l).1 == node && l.street != leg.street)
            .map(|l| (self.best[l.index()].0 + JUNCTION_M, l.index()))
            .filter(|(cost, _)| cost.is_finite())
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

fn flat(p: Point) -> [f32; 2] {
    [p[0], p[2]]
}

/// Adds a leg to the way. Where it turns, both lose their ends to a curve;
/// lane centres would otherwise cross each other at the junction.
fn join(way: &mut Vec<Point>, mut part: Vec<Point>, half_lane: f32) {
    let (Some(&last), true) = (way.last(), part.len() > 1) else {
        way.extend(part);
        return;
    };
    let before = way[..way.len() - 1]
        .iter()
        .rev()
        .find(|p| flat_distance(**p, last) > 0.5);
    let arriving = before.map_or([0.0; 2], |b| direction(*b, last));
    let leaving = direction(part[0], part[1]);
    if arriving[0] * leaving[0] + arriving[1] * leaving[1] < STRAIGHT && before.is_some() {
        let back = (TURN_M + half_lane).min(0.45 * length(way));
        let on = (TURN_M + half_lane).min(0.45 * length(&part));
        *way = cut(way, 0.0, length(way) - back);
        part = cut(&part, on, f32::INFINITY);
        if let (Some(&a), Some(&b)) = (way.last(), part.first()) {
            way.extend(bend(a, arriving, b, leaving));
        }
    }
    for point in part {
        if way.last().is_none_or(|l| flat_distance(*l, point) > 0.5) {
            way.push(point);
        }
    }
}

/// Points of a curve that leaves `a` and reaches `b` in the given directions.
fn bend(a: Point, from: [f32; 2], b: Point, to: [f32; 2]) -> Vec<Point> {
    let reach = flat_distance(a, b) * 0.38;
    let c = [a[0] + from[0] * reach, a[1], a[2] + from[1] * reach];
    let d = [b[0] - to[0] * reach, b[1], b[2] - to[1] * reach];
    (1..8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let u = 1.0 - t;
            let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            [0, 1, 2].map(|i| {
                weights[0] * a[i] + weights[1] * c[i] + weights[2] * d[i] + weights[3] * b[i]
            })
        })
        .collect()
}

/// A cost that a heap can order, in centimetres.
fn order(cost: f32) -> u32 {
    (cost * 100.0) as u32
}

pub(crate) fn length(line: &[Point]) -> f32 {
    line.windows(2).map(|p| flat_distance(p[0], p[1])).sum()
}

/// Distance along a line of the point nearest to `p` (x, z), and the way the
/// line runs there.
pub(crate) fn project(line: &[Point], p: [f32; 2]) -> (f32, [f32; 2]) {
    let mut best = (f32::INFINITY, 0.0, [1.0, 0.0]);
    let mut walked = 0.0;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let t = crate::path::closest_share(p, a, b);
        let away = (p[0] - a[0] - t * (b[0] - a[0])).hypot(p[1] - a[2] - t * (b[2] - a[2]));
        let long = flat_distance(a, b);
        if away < best.0 {
            best = (away, walked + t * long, direction(a, b));
        }
        walked += long;
    }
    (best.1, best.2)
}

/// Point and direction at a distance along a line.
pub(crate) fn at(line: &[Point], distance: f32) -> (Point, [f32; 2]) {
    let mut left = distance.max(0.0);
    let mut last = ([0.0; 3], [1.0, 0.0]);
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let long = flat_distance(a, b);
        let t = if long > 0.0 {
            (left / long).min(1.0)
        } else {
            0.0
        };
        last = ([0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t), direction(a, b));
        if left <= long {
            break;
        }
        left -= long;
    }
    last
}

/// The part of a line between two distances along it.
fn cut(line: &[Point], from: f32, until: f32) -> Vec<Point> {
    let whole = length(line);
    let until = until.min(whole);
    let mut out = vec![at(line, from).0];
    let mut walked = 0.0;
    for pair in line.windows(2) {
        walked += flat_distance(pair[0], pair[1]);
        if walked > from && walked < until {
            out.push(pair[1]);
        }
    }
    out.push(at(line, until).0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streets::Street;

    fn street(name: &str, one_way: bool, nodes: [u32; 2], points: &[[f32; 2]]) -> Street {
        Street {
            name: name.to_owned(),
            class: StreetClass::Secondary,
            width_m: 10.0,
            one_way,
            start_node: nodes[0],
            end_node: nodes[1],
            points: points.iter().map(|p| [p[0], 0.0, p[1]]).collect(),
        }
    }

    /// A block: Norte runs east (one-way), the others both ways.
    ///
    /// ```text
    /// 0 --Norte--> 1
    /// |            |
    /// Oeste      Leste
    /// |            |
    /// 3 ---Sul---- 2
    /// ```
    fn block() -> StreetGraph {
        StreetGraph {
            streets: vec![
                street("Norte", true, [0, 1], &[[0.0, 0.0], [200.0, 0.0]]),
                street("Leste", false, [1, 2], &[[200.0, 0.0], [200.0, 100.0]]),
                street("Sul", false, [2, 3], &[[200.0, 100.0], [0.0, 100.0]]),
                street("Oeste", false, [3, 0], &[[0.0, 100.0], [0.0, 0.0]]),
            ],
        }
    }

    fn drive(graph: &StreetGraph, from: [f32; 2], heading: [f32; 2], to: [f32; 2]) -> Vec<Point> {
        graph
            .reach(from, heading)
            .and_then(|r| r.drive_near(to))
            .map(|d| d.points)
            .unwrap_or_else(|| panic!("no way from {from:?} to {to:?}"))
    }

    #[test]
    fn a_street_that_leaves_the_map_is_no_trap() {
        let mut graph = block();
        // From the south-east corner out of the map, one way only.
        let exit = [[200.0, 100.0], [600.0, 100.0]];
        graph.streets.push(street("Saida", true, [2, 7], &exit));
        assert!(graph.stops().iter().all(|s| s.street != "Saida"));
        // Out there, the drive starts from the nearest street with a way back.
        let way = drive(&graph, [500.0, 100.0], [1.0, 0.0], [100.0, 100.0]);
        assert!(way.len() > 1, "{way:?}");
        let end = way[way.len() - 1];
        assert!((end[0] - 100.0).abs() < 1.0, "{end:?}");
    }

    #[test]
    fn a_place_ahead_on_the_same_street_is_a_straight_drive() {
        let graph = block();
        let way = drive(&graph, [20.0, 0.0], [1.0, 0.0], [150.0, 0.0]);
        assert_eq!(way, vec![[20.0, 0.0, 0.0], [150.0, 0.0, 0.0]]);
    }

    #[test]
    fn a_place_behind_on_a_one_way_street_means_going_round() {
        let graph = block();
        let way = drive(&graph, [150.0, 0.0], [1.0, 0.0], [20.0, 0.0]);
        assert_eq!(way.first(), Some(&[150.0, 0.0, 0.0]));
        assert_eq!(way.last(), Some(&[20.0, 0.0, 0.0]));
        assert!(length(&way) > 430.0, "{way:?}");
        // Round the south, on the right-hand lane.
        assert!(way.iter().any(|p| p[2] > 95.0));
    }

    #[test]
    fn two_way_streets_are_driven_on_the_right_and_from_either_end() {
        let graph = block();
        let west = drive(&graph, [150.0, 100.0], [-1.0, 0.0], [50.0, 100.0]);
        assert_eq!(west, vec![[150.0, 0.0, 97.5], [50.0, 0.0, 97.5]]);
        // Facing west, somewhere to the east: the car turns round.
        let stops = graph.stops();
        let Some(east) = stops
            .iter()
            .find(|s| s.street == "Sul" && s.at[0] > 120.0 && s.backwards)
        else {
            panic!("no eastbound stop on Sul");
        };
        let from = east.at[0] - 20.0;
        let length = |heading| {
            let reach = graph.reach([from, 100.0], [heading, 0.0]);
            reach.and_then(|r| r.length_to(east))
        };
        assert!(length(1.0).is_some_and(|l| (l - 20.0).abs() < 0.01));
        assert!(length(-1.0).is_some_and(|l| (l - 20.0 - TURN_ROUND_M).abs() < 0.01));
    }

    #[test]
    fn corners_are_rounded_without_going_back() {
        let graph = block();
        let way = drive(&graph, [100.0, 0.0], [1.0, 0.0], [200.0, 60.0]);
        // East, then right into the southbound lane, never past it.
        assert!(way.windows(2).all(|p| p[1][0] < 198.5 || p[1][2] < 8.0));
        for step in way.windows(3) {
            let a = direction(step[0], step[1]);
            let b = direction(step[1], step[2]);
            assert!(a[0] * b[0] + a[1] * b[1] > 0.8, "{step:?} in {way:?}");
        }
        let end = way.last().copied().unwrap_or_default();
        assert!(flat_distance(end, [197.5, 0.0, 60.0]) < 0.01);
    }

    #[test]
    fn driving_straight_on_after_a_stop_follows_the_street() {
        let mut graph = block();
        graph
            .streets
            .push(street("Norte", true, [1, 7], &[[200.0, 0.0], [400.0, 0.0]]));
        let stops = graph.stops();
        let Some(stop) = stops.iter().find(|s| s.street == "Norte") else {
            panic!("no stop on Norte");
        };
        let on = graph.onward(stop, 200.0);
        assert!((length(&on) - 200.0).abs() < 0.1);
        assert!(on.iter().all(|p| p[2].abs() < 0.01), "{on:?}");
        // Nothing after the end of the map.
        assert!(length(&graph.onward(stop, 900.0)) < 400.0);
    }

    #[test]
    fn a_place_no_street_leads_to_has_no_way() {
        let mut graph = block();
        graph
            .streets
            .push(street("Ilha", true, [8, 9], &[[900.0, 0.0], [990.0, 0.0]]));
        let reach = graph.reach([20.0, 0.0], [1.0, 0.0]);
        assert_eq!(reach.and_then(|r| r.drive_near([950.0, 0.0])), None);
        assert!(StreetGraph::default().reach([0.0; 2], [1.0, 0.0]).is_none());
    }

    #[test]
    fn stops_are_at_the_right_kerb_away_from_the_corners() {
        let graph = block();
        let stops = graph.stops();
        let north: Vec<_> = stops.iter().filter(|s| s.street == "Norte").collect();
        assert_eq!(north.len(), 2);
        for stop in &north {
            assert_eq!(stop.heading, [1.0, 0.0]);
            // Eastbound, the right-hand side is south.
            assert!((stop.at[2] - 1.8).abs() < 1e-4);
            assert!(stop.at[0] > CLEAR_M && stop.at[0] < 200.0 - CLEAR_M);
        }
        // Both ways on the others.
        assert_eq!(stops.iter().filter(|s| s.street == "Sul").count(), 4);
    }
}
