//! Where a map can write the names of the streets: straight pieces, with how
//! long the street is, so that a map seen from afar only names what fits.

use std::collections::{BTreeMap, HashMap};

use crate::path::{direction, flat_distance};
use crate::streets::{StreetClass, StreetGraph};

type Point = [f32; 3];

/// One name per this much street, m.
const EVERY_M: f32 = 420.0;
/// The text lies along this much of the street, m.
const BASE_M: f32 = 160.0;
/// Two stretches are the same straight up to this turn (cosine).
const STRAIGHT: f32 = 0.9;

#[derive(Debug, Clone, PartialEq)]
pub struct StreetLabel {
    pub name: String,
    /// (x, z), m.
    pub at: [f32; 2],
    /// The way the street runs, (x, z), length 1, never to the left: the text
    /// is read from there.
    pub along: [f32; 2],
    /// The whole straight, m.
    pub length_m: f32,
    pub class: StreetClass,
}

impl StreetGraph {
    /// The widest and longest first.
    pub fn labels(&self) -> Vec<StreetLabel> {
        let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, street) in self.streets.iter().enumerate() {
            if !street.name.is_empty() && street.points.len() > 1 {
                by_name.entry(&street.name).or_default().push(i);
            }
        }
        let mut out = Vec::new();
        for (name, stretches) in by_name {
            for (line, class) in self.straights(&stretches) {
                write_along(name, &line, class, &mut out);
            }
        }
        out.sort_by(|a, b| {
            a.class
                .cmp(&b.class)
                .then(b.length_m.total_cmp(&a.length_m))
                .then(a.name.cmp(&b.name))
        });
        out
    }

    /// The stretches of one street joined end to end while they go straight on.
    fn straights(&self, stretches: &[usize]) -> Vec<(Vec<Point>, StreetClass)> {
        let mut at_node: HashMap<u32, Vec<usize>> = HashMap::new();
        for &i in stretches {
            let street = &self.streets[i];
            at_node.entry(street.start_node).or_default().push(i);
            at_node.entry(street.end_node).or_default().push(i);
        }
        let mut free: Vec<bool> = vec![false; self.streets.len()];
        for &i in stretches {
            free[i] = true;
        }
        let mut out = Vec::new();
        for &first in stretches {
            if !std::mem::take(&mut free[first]) {
                continue;
            }
            let street = &self.streets[first];
            let mut line = street.points.clone();
            let mut class = street.class;
            // On from the end, then the same from the start, turned round.
            for mut node in [street.end_node, street.start_node] {
                while let Some((next, points)) = self.straight_on(&line, node, &at_node, &free) {
                    free[next] = false;
                    let street = &self.streets[next];
                    class = class.min(street.class);
                    node = if street.start_node == node {
                        street.end_node
                    } else {
                        street.start_node
                    };
                    line.extend(points.into_iter().skip(1));
                }
                line.reverse();
            }
            out.push((line, class));
        }
        out
    }

    fn straight_on(
        &self,
        line: &[Point],
        node: u32,
        at_node: &HashMap<u32, Vec<usize>>,
        free: &[bool],
    ) -> Option<(usize, Vec<Point>)> {
        let arriving = direction(line[line.len() - 2], line[line.len() - 1]);
        at_node
            .get(&node)?
            .iter()
            .filter(|&&i| free[i])
            .filter_map(|&i| {
                let street = &self.streets[i];
                let mut points = street.points.clone();
                if street.start_node != node {
                    points.reverse();
                }
                let leaving = direction(points[0], points[1]);
                let straight = arriving[0] * leaving[0] + arriving[1] * leaving[1];
                (straight > STRAIGHT).then_some((straight, i, points))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, i, points)| (i, points))
    }
}

fn write_along(name: &str, line: &[Point], class: StreetClass, out: &mut Vec<StreetLabel>) {
    let length_m: f32 = line.windows(2).map(|w| flat_distance(w[0], w[1])).sum();
    let count = (length_m / EVERY_M).round().max(1.0);
    let half = (BASE_M * 0.5).min(length_m * 0.5);
    for i in 0..count as usize {
        let middle = length_m * (i as f32 + 0.5) / count;
        let [a, b] = [middle - half, middle + half].map(|d| point_at(line, d));
        let mut along = direction(a, b);
        if along[0] < 0.0 {
            along = along.map(|v| -v);
        }
        let at = point_at(line, middle);
        out.push(StreetLabel {
            name: name.to_owned(),
            at: [at[0], at[2]],
            along,
            length_m,
            class,
        });
    }
}

fn point_at(line: &[Point], distance: f32) -> Point {
    let mut left = distance.max(0.0);
    for pair in line.windows(2) {
        let long = flat_distance(pair[0], pair[1]);
        if left <= long && long > 0.0 {
            let t = left / long;
            return [0, 1, 2].map(|i| pair[0][i] + (pair[1][i] - pair[0][i]) * t);
        }
        left -= long;
    }
    line[line.len() - 1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streets::Street;

    fn street(name: &str, class: StreetClass, nodes: [u32; 2], ends: [[f32; 2]; 2]) -> Street {
        Street {
            name: name.to_owned(),
            class,
            width_m: 8.0,
            one_way: false,
            bus_lane: false,
            start_node: nodes[0],
            end_node: nodes[1],
            points: ends.iter().map(|p| [p[0], 0.0, p[1]]).collect(),
        }
    }

    #[test]
    fn stretches_in_a_line_share_one_name_and_a_corner_starts_another() {
        use StreetClass::{Primary, Residential};
        let graph = StreetGraph {
            streets: vec![
                street("A", Residential, [0, 1], [[0.0, 0.0], [0.0, 100.0]]),
                // Drawn against the first one, and further on it turns.
                street("B", Primary, [3, 2], [[200.0, 0.0], [100.0, 0.0]]),
                street("B", Primary, [1, 2], [[0.0, 0.0], [100.0, 0.0]]),
                street("B", Primary, [3, 4], [[200.0, 0.0], [200.0, 80.0]]),
                street("", Primary, [4, 5], [[200.0, 80.0], [300.0, 80.0]]),
            ],
        };
        let labels = graph.labels();
        let told: Vec<_> = labels
            .iter()
            .map(|l| (l.name.as_str(), l.at, l.length_m))
            .collect();
        assert_eq!(
            told,
            [
                ("B", [100.0, 0.0], 200.0),
                ("B", [200.0, 40.0], 80.0),
                ("A", [0.0, 50.0], 100.0),
            ]
        );
        assert!(labels.iter().all(|l| l.along[0] >= 0.0));
    }

    #[test]
    fn a_long_avenue_says_its_name_more_than_once() {
        let graph = StreetGraph {
            streets: vec![street(
                "A",
                StreetClass::Primary,
                [0, 1],
                [[2000.0, 0.0], [0.0, 0.0]],
            )],
        };
        let labels = graph.labels();
        assert_eq!(labels.len(), 5);
        assert!(labels.iter().all(|l| l.along == [1.0, 0.0]));
        assert!((labels[0].at[0] - 1800.0).abs() < 0.1);
    }
}
