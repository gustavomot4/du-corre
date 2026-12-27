//! Who goes first where streets meet without traffic lights. Decided here once:
//! the drivers of `dc-traffic` give way by it, and the importer puts the signs
//! and the paint where they do.

use std::collections::{BTreeMap, HashMap};

use crate::streets::{StreetClass, StreetGraph};

/// Two ways that go on from each other at least this straight, as a cosine.
const AHEAD: f32 = 0.75;
/// The direction of a street at a junction is read this far into it, m.
const READ_M: f32 = 8.0;

/// What somebody who arrives at a junction without lights has to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Right {
    /// Goes first, or meets nobody.
    #[default]
    First,
    /// Joins the street that goes first, side by side with it.
    Merge,
    /// Crosses it or turns into it.
    Stop,
}

/// The right of whoever leaves each street, at both of its ends.
#[derive(Debug, Clone, Default)]
pub struct RightOfWay {
    /// By street: arriving at its start and at its end.
    ends: Vec<[Right; 2]>,
}

/// A street seen from one of its junctions.
struct Arm {
    street: usize,
    at_end: bool,
    /// Unit vector on the ground, out of the junction.
    away: [f32; 2],
    arrives: bool,
    leaves: bool,
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn length(points: &[[f32; 3]]) -> f32 {
    let steps = points.windows(2);
    steps
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]))
        .sum()
}

/// Out of the junction, from a few metres in.
fn away(points: &[[f32; 3]], at_end: bool) -> [f32; 2] {
    let at = |k: usize| points[if at_end { points.len() - 1 - k } else { k }];
    let from = at(0);
    let mut way = [0.0, 0.0];
    for k in 1..points.len() {
        let p = at(k);
        way = [p[0] - from[0], p[2] - from[2]];
        if way[0].hypot(way[1]) >= READ_M {
            break;
        }
    }
    let size = way[0].hypot(way[1]).max(1e-6);
    way.map(|v| v / size)
}

impl RightOfWay {
    pub fn new(graph: &StreetGraph) -> Self {
        let mut arms: BTreeMap<u32, Vec<Arm>> = BTreeMap::new();
        let mut whole: HashMap<&str, f32> = HashMap::new();
        for (street, s) in graph.streets.iter().enumerate() {
            // Whoever comes out of a yard gives way without being told.
            if s.class == StreetClass::Service || s.points.len() < 2 {
                continue;
            }
            *whole.entry(&s.name).or_default() += length(&s.points);
            for (node, at_end) in [(s.start_node, false), (s.end_node, true)] {
                arms.entry(node).or_default().push(Arm {
                    street,
                    at_end,
                    away: away(&s.points, at_end),
                    arrives: at_end || !s.one_way,
                    leaves: !at_end || !s.one_way,
                });
            }
        }
        let long = |street: usize| match graph.streets[street].name.as_str() {
            "" => 0.0,
            name => whole.get(name).copied().unwrap_or(0.0),
        };
        let mut ends = vec![[Right::First; 2]; graph.streets.len()];
        for arms in arms.values().filter(|arms| arms.len() > 2) {
            let Some((main, onward)) = first(graph, arms, &long) else {
                continue;
            };
            for (k, arm) in arms.iter().enumerate().filter(|(_, a)| a.arrives) {
                if k == main || Some(k) == onward {
                    continue;
                }
                let beside = dot(arm.away, arms[main].away) > AHEAD;
                ends[arm.street][usize::from(arm.at_end)] =
                    if beside { Right::Merge } else { Right::Stop };
            }
        }
        Self { ends }
    }

    /// The right of whoever arrives at the end of a street, or at its start
    /// coming the other way.
    pub fn at(&self, street: usize, at_end: bool) -> Right {
        let ends = self.ends.get(street);
        ends.map_or(Right::First, |e| e[usize::from(at_end)])
    }
}

/// The arm that goes first and the one it goes on into: the busier street, then
/// the one that does not end here, then the longer one by its name. The last
/// keeps a long street first along the whole of it.
fn first(
    graph: &StreetGraph,
    arms: &[Arm],
    long: &impl Fn(usize) -> f32,
) -> Option<(usize, Option<usize>)> {
    if arms.iter().filter(|a| a.arrives).count() < 2 {
        return None;
    }
    let onward = |k: usize| {
        let own = &graph.streets[arms[k].street];
        let straight = |o: &Arm| -dot(arms[k].away, o.away);
        let kin = |o: &Arm| {
            let other = &graph.streets[o.street];
            !own.name.is_empty() && own.name == other.name
        };
        let ways = arms.iter().enumerate();
        ways.filter(|(j, o)| *j != k && o.leaves && straight(o) > AHEAD)
            .max_by(|(_, a), (_, b)| {
                let by_name = kin(a).cmp(&kin(b));
                by_name.then(straight(a).total_cmp(&straight(b)))
            })
            .map(|(j, _)| j)
    };
    let arriving = (0..arms.len()).filter(|k| arms[*k].arrives);
    arriving
        .map(|k| (k, onward(k)))
        .min_by(|(a, to_a), (b, to_b)| {
            let class = |k: usize| graph.streets[arms[k].street].class;
            let ends = |k: usize, to: &Option<usize>| to.is_none_or(|j| class(j) != class(k));
            let (sa, sb) = (arms[*a].street, arms[*b].street);
            class(*a)
                .cmp(&class(*b))
                .then(ends(*a, to_a).cmp(&ends(*b, to_b)))
                .then(long(sb).total_cmp(&long(sa)))
                .then(sa.cmp(&sb))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streets::Street;

    fn street(name: &str, class: StreetClass, one_way: bool, ends: [(u32, [f32; 2]); 2]) -> Street {
        Street {
            name: name.to_owned(),
            class,
            width_m: 7.0,
            one_way,
            bus_lane: false,
            start_node: ends[0].0,
            end_node: ends[1].0,
            points: ends.iter().map(|(_, p)| [p[0], 0.0, p[1]]).collect(),
        }
    }

    const QUIET: StreetClass = StreetClass::Residential;

    /// Two streets that cross at node 0, `far` metres of the second one.
    fn cross(classes: [StreetClass; 2], far: f32) -> StreetGraph {
        let middle = (0, [0.0, 0.0]);
        StreetGraph {
            streets: vec![
                street("A", classes[0], false, [(1, [-100.0, 0.0]), middle]),
                street("A", classes[0], false, [middle, (2, [100.0, 0.0])]),
                street("B", classes[1], false, [(3, [0.0, -100.0]), middle]),
                street("B", classes[1], false, [middle, (4, [0.0, far])]),
            ],
        }
    }

    /// The rights of the four arms of `cross` at its middle.
    fn rights(graph: &StreetGraph) -> [Right; 4] {
        let right = RightOfWay::new(graph);
        [(0, true), (1, false), (2, true), (3, false)].map(|(s, end)| right.at(s, end))
    }

    const A_FIRST: [Right; 4] = [Right::First, Right::First, Right::Stop, Right::Stop];
    const B_FIRST: [Right; 4] = [Right::Stop, Right::Stop, Right::First, Right::First];

    #[test]
    fn the_busier_street_goes_first() {
        assert_eq!(
            rights(&cross([StreetClass::Tertiary, QUIET], 500.0)),
            A_FIRST
        );
        assert_eq!(rights(&cross([QUIET, StreetClass::Primary], 50.0)), B_FIRST);
    }

    #[test]
    fn of_two_equal_streets_the_longer_goes_first_and_there_is_always_one() {
        assert_eq!(rights(&cross([QUIET, QUIET], 300.0)), B_FIRST);
        assert_eq!(rights(&cross([QUIET, QUIET], 50.0)), A_FIRST);
        assert_eq!(rights(&cross([QUIET, QUIET], 100.0)), A_FIRST);
    }

    #[test]
    fn a_street_that_ends_gives_way_to_one_that_goes_on() {
        let mut graph = cross([QUIET, QUIET], 900.0);
        // Only the long arm of B is left: it ends at A.
        graph.streets.remove(2);
        let right = RightOfWay::new(&graph);
        assert_eq!(right.at(2, false), Right::Stop);
        assert_eq!([right.at(0, true), right.at(1, false)], [Right::First; 2]);
        // At the far ends nobody meets anybody.
        assert_eq!(right.at(2, true), Right::First);
    }

    #[test]
    fn whoever_joins_beside_the_traffic_only_gives_way() {
        let middle = (0, [0.0, 0.0]);
        let main = StreetClass::Primary;
        let graph = StreetGraph {
            streets: vec![
                street("A", main, true, [(1, [-100.0, 0.0]), middle]),
                street("A", main, true, [middle, (2, [100.0, 0.0])]),
                street("", main, true, [(3, [-90.0, 30.0]), middle]),
            ],
        };
        let right = RightOfWay::new(&graph);
        assert_eq!(right.at(0, true), Right::First);
        assert_eq!(right.at(2, true), Right::Merge);
    }

    #[test]
    fn nobody_gives_way_where_only_one_street_arrives() {
        let middle = (0, [0.0, 0.0]);
        let graph = StreetGraph {
            streets: vec![
                street("A", QUIET, true, [(1, [-100.0, 0.0]), middle]),
                street("A", QUIET, true, [middle, (2, [100.0, 0.0])]),
                street("B", QUIET, true, [middle, (3, [0.0, 100.0])]),
            ],
        };
        let right = RightOfWay::new(&graph);
        assert!((0..3).all(|s| right.at(s, true) == Right::First));
    }
}
