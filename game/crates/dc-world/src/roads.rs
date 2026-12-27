//! The street graph with what every search through it needs again, worked out
//! once: a police chase asks for dozens of drives per second.

use std::ops::Deref;

use crate::path::Leg;
use crate::reach::{at, length, project};
use crate::streets::StreetGraph;

/// A finished street graph: it derefs to it, and nobody can change it any more.
#[derive(Debug, Clone, Default)]
pub struct Roads {
    graph: StreetGraph,
    /// What can be driven right after each leg, and whether it means turning
    /// back. Those of leg `i` go from `first[i]` to `first[i + 1]`.
    next: Vec<(usize, bool)>,
    first: Vec<usize>,
    /// Length of each street, m.
    long: Vec<f32>,
    /// The box around each street: least x and z, most x and z.
    boxes: Vec<[f32; 4]>,
    /// See `Roads::leads_round`.
    rounds: Vec<bool>,
}

impl Deref for Roads {
    type Target = StreetGraph;

    fn deref(&self) -> &StreetGraph {
        &self.graph
    }
}

impl From<StreetGraph> for Roads {
    fn from(graph: StreetGraph) -> Self {
        let leaving = leaving(&graph);
        let mut next = Vec::new();
        let mut first = vec![0];
        // The wrong way up a one-way street as well: some do come out of it.
        for leg in (0..graph.streets.len() * 2).map(Leg::from_index) {
            next.extend(after(&graph, leg, &leaving));
            first.push(next.len());
        }
        let long = graph.streets.iter().map(|s| length(&s.points)).collect();
        let boxes = graph
            .streets
            .iter()
            .map(|s| {
                let empty = [f32::INFINITY, f32::INFINITY, -f32::INFINITY, -f32::INFINITY];
                s.points.iter().fold(empty, |b, p| {
                    [
                        b[0].min(p[0]),
                        b[1].min(p[2]),
                        b[2].max(p[0]),
                        b[3].max(p[2]),
                    ]
                })
            })
            .collect();
        let mut roads = Self {
            graph,
            next,
            first,
            long,
            boxes,
            rounds: Vec::new(),
        };
        roads.rounds = roads.find_rounds();
        roads
    }
}

impl Roads {
    /// What can be driven right after a leg, and whether it means turning back,
    /// which is for dead ends only.
    pub(crate) fn after(&self, leg: Leg) -> &[(usize, bool)] {
        &self.next[self.first[leg.index()]..self.first[leg.index() + 1]]
    }

    pub(crate) fn long_m(&self, street: usize) -> f32 {
        self.long[street]
    }

    /// Whether a leg leads to the part of the map where one can drive from
    /// anywhere to anywhere and back: from the others, one-way streets cut by
    /// the edge of the map, there is no return.
    pub(crate) fn leads_round(&self, leg: Leg) -> bool {
        self.rounds[leg.index()]
    }

    /// The street nearest to a point (x, z), or the nearest one that leads round.
    pub(crate) fn nearest_street(&self, to: [f32; 2], round: bool) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (index, street) in self.streets.iter().enumerate() {
            let fits = !round || self.rounds[index * 2] || self.rounds[index * 2 + 1];
            if street.points.len() < 2 || !fits {
                continue;
            }
            // Most streets are out of the running by their box alone.
            let [west, north, east, south] = self.boxes[index];
            let x = (west - to[0]).max(to[0] - east).max(0.0);
            let z = (north - to[1]).max(to[1] - south).max(0.0);
            if best.is_some_and(|(away, _)| x.hypot(z) > away) {
                continue;
            }
            let (along, _) = project(&street.points, to);
            let (p, _) = at(&street.points, along);
            let away = (p[0] - to[0]).hypot(p[2] - to[1]);
            if best.is_none_or(|(least, _)| away < least) {
                best = Some((away, index));
            }
        }
        best.map(|(_, index)| index)
    }

    fn find_rounds(&self) -> Vec<bool> {
        let size = self.streets.len() * 2;
        let mut backward = vec![Vec::new(); size];
        for leg in self.legs() {
            for (next, _) in self.after(leg) {
                backward[*next].push(leg.index());
            }
        }
        let onward = |leg: usize| self.after(Leg::from_index(leg)).iter().map(|(n, _)| *n);
        let mut best = (0, vec![false; size]);
        let mut known = vec![false; size];
        let legs = self.legs().count();
        for leg in self.legs() {
            if known[leg.index()] {
                continue;
            }
            let there = flood(leg.index(), size, onward);
            let back = flood(leg.index(), size, |leg| backward[leg].iter().copied());
            let mut count = 0;
            for ((known, there), back) in known.iter_mut().zip(&there).zip(&back) {
                *known |= *there && *back;
                count += usize::from(*there && *back);
            }
            if count > best.0 {
                best = (count, back);
            }
            if best.0 * 2 >= legs {
                break;
            }
        }
        best.1
    }
}

/// Everything that can be reached from one leg.
fn flood<I: Iterator<Item = usize>>(
    from: usize,
    size: usize,
    links: impl Fn(usize) -> I,
) -> Vec<bool> {
    let mut seen = vec![false; size];
    let mut open = vec![from];
    seen[from] = true;
    while let Some(here) = open.pop() {
        for next in links(here) {
            if !std::mem::replace(&mut seen[next], true) {
                open.push(next);
            }
        }
    }
    seen
}

/// The legs that leave from each node.
fn leaving(graph: &StreetGraph) -> Vec<Vec<usize>> {
    let mut leaving: Vec<Vec<usize>> = Vec::new();
    for leg in graph.legs() {
        let node = graph.ends(leg).0 as usize;
        if leaving.len() <= node {
            leaving.resize(node + 1, Vec::new());
        }
        leaving[node].push(leg.index());
    }
    leaving
}

fn after(graph: &StreetGraph, leg: Leg, leaving: &[Vec<usize>]) -> Vec<(usize, bool)> {
    let node = graph.ends(leg).1 as usize;
    let onward = leaving.get(node).map_or(&[][..], Vec::as_slice);
    let back = |index: usize| Leg::from_index(index).street == leg.street;
    let dead_end = onward.iter().all(|&n| back(n));
    onward
        .iter()
        .filter(|&&n| dead_end || !back(n))
        .map(|&n| (n, back(n)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streets::{Street, StreetClass};

    /// West to east one way, with a two-way street at each end.
    fn roads() -> Roads {
        let street = |one_way, nodes: [u32; 2], points: [[f32; 2]; 2]| Street {
            name: String::new(),
            class: StreetClass::Secondary,
            width_m: 9.0,
            one_way,
            bus_lane: false,
            start_node: nodes[0],
            end_node: nodes[1],
            points: points.map(|[x, z]| [x, 0.0, z]).to_vec(),
        };
        Roads::from(StreetGraph {
            streets: vec![
                street(true, [1, 2], [[0.0, 0.0], [100.0, 0.0]]),
                street(false, [1, 3], [[0.0, 0.0], [0.0, 90.0]]),
                street(false, [2, 4], [[100.0, 0.0], [100.0, 90.0]]),
            ],
        })
    }

    fn after(street: usize, backwards: bool) -> Vec<(usize, bool)> {
        roads().after(Leg { street, backwards }).to_vec()
    }

    #[test]
    fn who_goes_the_wrong_way_still_comes_out_somewhere() {
        assert_eq!(after(0, false), vec![(4, false)]);
        // Against the traffic, out to the street in the west.
        assert_eq!(after(0, true), vec![(2, false)]);
        // Nobody else turns into it that way.
        assert_eq!(after(2, true), vec![(4, true)]);
        assert_eq!(after(1, true), vec![(0, false)]);
    }

    #[test]
    fn the_nearest_street_is_found_past_the_boxes_of_the_others() {
        let roads = roads();
        assert_eq!(roads.nearest_street([50.0, 40.0], false), Some(0));
        assert_eq!(roads.nearest_street([20.0, 40.0], false), Some(1));
        assert_eq!(roads.nearest_street([900.0, 80.0], false), Some(2));
        assert_eq!(Roads::default().nearest_street([0.0; 2], false), None);
    }

    #[test]
    fn a_short_search_finds_the_same_way_and_leaves_the_rest() {
        let roads = roads();
        let way = |most| {
            let reach = roads.reach_within([10.0, 0.0], [1.0, 0.0], most);
            reach.and_then(|r| r.drive_near([100.0, 60.0]))
        };
        assert!(way(200.0).is_some());
        assert_eq!(way(200.0), way(f32::INFINITY));
        assert_eq!(way(1.0), None);
    }
}
