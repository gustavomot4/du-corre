//! Finding a way along a street by its name, from the street graph.

use crate::roads::Roads;
use crate::streets::{Street, StreetGraph};

type Point = [f32; 3];

/// A street in one direction of travel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Leg {
    pub street: usize,
    pub backwards: bool,
}

impl Leg {
    pub fn index(self) -> usize {
        self.street * 2 + usize::from(self.backwards)
    }

    pub fn from_index(index: usize) -> Self {
        Self {
            street: index / 2,
            backwards: index % 2 == 1,
        }
    }
}

impl Roads {
    /// Name of the street under (`x`, `z`), or beside it within `margin`.
    pub fn street_at(&self, at: [f32; 2], margin: f32) -> Option<&str> {
        let mut best: Option<(f32, &str)> = None;
        for index in self.around(at, self.widest_m() * 0.5 + margin) {
            let street = &self.streets[index as usize];
            if street.name.is_empty() {
                continue;
            }
            let reach = street.width_m * 0.5 + margin;
            for pair in street.points.windows(2) {
                let distance = segment_distance(at, pair[0], pair[1]);
                if distance <= reach && best.is_none_or(|(d, _)| distance < d) {
                    best = Some((distance, &street.name));
                }
            }
        }
        best.map(|(_, name)| name)
    }

    /// The closest spot on a road and the way traffic runs there, (x, z).
    pub fn nearest_road(&self, at: [f32; 2]) -> Option<(Point, [f32; 2])> {
        self.nearest(at, |index| {
            let mut best: Option<(f32, (Point, [f32; 2]))> = None;
            for pair in self.streets[index as usize].points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let t = closest_share(at, a, b);
                let spot = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
                let distance = (spot[0] - at[0]).hypot(spot[2] - at[1]);
                if best.is_none_or(|(d, _)| distance < d) {
                    best = Some((distance, (spot, direction(a, b))));
                }
            }
            best
        })
    }
}

impl StreetGraph {
    /// Lane-centre points for driving along `name`, starting at the stretch
    /// nearest to `from` (x, z) that heads towards `heading` (x, z), until the
    /// name ends. One-way streets are respected and two-way ones are driven on
    /// the right. Empty when no street has that name.
    pub fn along(&self, name: &str, from: [f32; 2], heading: [f32; 2]) -> Vec<Point> {
        let Some(first) = self.nearest_leg(name, from, heading) else {
            return Vec::new();
        };
        let mut used = vec![false; self.streets.len()];
        let mut leg = first;
        let mut out: Vec<Point> = Vec::new();
        loop {
            used[leg.street] = true;
            let points = self.lane(leg);
            let last = out.last().copied();
            // Neighbouring stretches share their joint.
            out.extend(
                points
                    .into_iter()
                    .skip_while(|p| last.is_some_and(|l| flat_distance(l, *p) < 1.0)),
            );
            let Some(next) = self.next_leg(name, leg, &used) else {
                return out;
            };
            leg = next;
        }
    }

    fn named(&self, name: &str) -> impl Iterator<Item = (usize, &Street)> {
        self.streets
            .iter()
            .enumerate()
            .filter(move |(_, street)| street.name == name && street.points.len() > 1)
    }

    fn nearest_leg(&self, name: &str, from: [f32; 2], heading: [f32; 2]) -> Option<Leg> {
        let mut best: Option<(f32, Leg)> = None;
        for (index, street) in self.named(name) {
            for backwards in [false, true] {
                if backwards && street.one_way {
                    continue;
                }
                let leg = Leg {
                    street: index,
                    backwards,
                };
                let line = self.line(leg);
                for pair in line.windows(2) {
                    let along = [pair[1][0] - pair[0][0], pair[1][2] - pair[0][2]];
                    if along[0] * heading[0] + along[1] * heading[1] <= 0.0 {
                        continue;
                    }
                    let distance = segment_distance(from, pair[0], pair[1]);
                    if best.is_none_or(|(d, _)| distance < d) {
                        best = Some((distance, leg));
                    }
                }
            }
        }
        best.map(|(_, leg)| leg)
    }

    /// The straightest unused continuation with the same name.
    fn next_leg(&self, name: &str, leg: Leg, used: &[bool]) -> Option<Leg> {
        let street = &self.streets[leg.street];
        let node = if leg.backwards {
            street.start_node
        } else {
            street.end_node
        };
        let line = self.line(leg);
        let arriving = direction(line[line.len() - 2], line[line.len() - 1]);
        let mut best: Option<(f32, Leg)> = None;
        for (index, next) in self.named(name) {
            if used[index] {
                continue;
            }
            for (backwards, starts_here) in [
                (false, next.start_node == node),
                (true, next.end_node == node && !next.one_way),
            ] {
                if !starts_here {
                    continue;
                }
                let candidate = Leg {
                    street: index,
                    backwards,
                };
                let line = self.line(candidate);
                let leaving = direction(line[0], line[1]);
                let straight = arriving[0] * leaving[0] + arriving[1] * leaving[1];
                // Anything sharper than this is a turn back, not the same way.
                if straight > -0.3 && best.is_none_or(|(s, _)| straight > s) {
                    best = Some((straight, candidate));
                }
            }
        }
        best.map(|(_, leg)| leg)
    }

    /// Centreline in the direction of travel.
    pub(crate) fn line(&self, leg: Leg) -> Vec<Point> {
        let mut points = self.streets[leg.street].points.clone();
        if leg.backwards {
            points.reverse();
        }
        points
    }

    /// The middle of the room free for this direction, past the parked cars.
    pub(crate) fn lane(&self, leg: Leg) -> Vec<Point> {
        let line = self.line(leg);
        let [inner, kerb] = self.streets[leg.street].clear_room();
        let aside = (inner + kerb) * 0.5;
        if aside == 0.0 {
            return line;
        }
        (0..line.len())
            .map(|i| {
                let before = line[i.saturating_sub(1)];
                let after = line[(i + 1).min(line.len() - 1)];
                let d = direction(before, after);
                let p = line[i];
                // To the right of the way, seen from above (x east, z south).
                [p[0] - d[1] * aside, p[1], p[2] + d[0] * aside]
            })
            .collect()
    }
}

pub(crate) fn direction(a: Point, b: Point) -> [f32; 2] {
    let d = [b[0] - a[0], b[2] - a[2]];
    let length = d[0].hypot(d[1]).max(1e-6);
    [d[0] / length, d[1] / length]
}

pub(crate) fn flat_distance(a: Point, b: Point) -> f32 {
    (b[0] - a[0]).hypot(b[2] - a[2])
}

/// How far along `a`–`b` the point nearest to `p` is, 0..=1.
pub(crate) fn closest_share(p: [f32; 2], a: Point, b: Point) -> f32 {
    let d = [b[0] - a[0], b[2] - a[2]];
    let length2 = d[0] * d[0] + d[1] * d[1];
    if length2 > 0.0 {
        (((p[0] - a[0]) * d[0] + (p[1] - a[2]) * d[1]) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn segment_distance(p: [f32; 2], a: Point, b: Point) -> f32 {
    let t = closest_share(p, a, b);
    (p[0] - a[0] - t * (b[0] - a[0])).hypot(p[1] - a[2] - t * (b[2] - a[2]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::streets::StreetClass;

    fn street(name: &str, one_way: bool, nodes: [u32; 2], points: &[[f32; 2]]) -> Street {
        Street {
            name: name.to_owned(),
            class: StreetClass::Primary,
            width_m: 8.0,
            one_way,
            bus_lane: false,
            start_node: nodes[0],
            end_node: nodes[1],
            points: points.iter().map(|p| [p[0], 0.0, p[1]]).collect(),
        }
    }

    #[test]
    fn a_one_way_avenue_is_followed_only_in_its_direction() {
        let graph = StreetGraph {
            streets: vec![
                street("Paulista", true, [2, 3], &[[100.0, 0.0], [200.0, 0.0]]),
                street("Paulista", true, [1, 2], &[[0.0, 0.0], [100.0, 0.0]]),
                // The other carriageway, coming back.
                street("Paulista", true, [3, 1], &[[200.0, -20.0], [0.0, -20.0]]),
                street("Augusta", false, [2, 9], &[[100.0, 0.0], [100.0, 90.0]]),
            ],
        };
        let east = graph.along("Paulista", [10.0, -9.0], [1.0, 0.0]);
        assert_eq!(
            east,
            vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [200.0, 0.0, 0.0]]
        );
        let west = graph.along("Paulista", [10.0, 0.0], [-1.0, 0.0]);
        assert_eq!(west.first(), Some(&[200.0, 0.0, -20.0]));
    }

    #[test]
    fn the_street_and_the_road_under_a_point_are_found() {
        let graph = Roads::from(StreetGraph {
            streets: vec![
                street("Augusta", false, [1, 2], &[[0.0, 0.0], [0.0, 90.0]]),
                street("", false, [2, 3], &[[0.0, 90.0], [50.0, 90.0]]),
            ],
        });
        assert_eq!(graph.street_at([5.0, 30.0], 2.0), Some("Augusta"));
        assert_eq!(graph.street_at([9.0, 30.0], 2.0), None);
        let Some((spot, way)) = graph.nearest_road([30.0, 80.0]) else {
            panic!("no road");
        };
        assert!(flat_distance(spot, [30.0, 0.0, 90.0]) < 0.001);
        assert_eq!(way, [1.0, 0.0]);
    }

    #[test]
    fn a_two_way_street_keeps_to_the_right_both_ways() {
        let graph = StreetGraph {
            streets: vec![street("Augusta", false, [1, 2], &[[0.0, 0.0], [0.0, 90.0]])],
        };
        // Heading south, the right-hand side is west.
        let south = graph.along("Augusta", [0.0, 5.0], [0.0, 1.0]);
        assert_eq!(south, vec![[-2.0, 0.0, 0.0], [-2.0, 0.0, 90.0]]);
        let north = graph.along("Augusta", [0.0, 5.0], [0.0, -1.0]);
        assert_eq!(north, vec![[2.0, 0.0, 90.0], [2.0, 0.0, 0.0]]);
        assert!(graph.along("Nenhuma", [0.0, 0.0], [1.0, 0.0]).is_empty());
    }

    #[test]
    fn the_way_passes_beside_the_parked_cars() {
        let mut quiet = street("Rua Calma", true, [1, 2], &[[0.0, 0.0], [0.0, 90.0]]);
        quiet.class = StreetClass::Residential;
        quiet.width_m = 6.0;
        assert_eq!(quiet.parked_sides(), 1);
        let one_way = StreetGraph {
            streets: vec![quiet.clone()],
        };
        // Heading south with cars on the west kerb: pushed to the east.
        let way = one_way.along("Rua Calma", [0.0, 5.0], [0.0, 1.0]);
        assert!(way.iter().all(|p| (p[0] - 1.05).abs() < 1e-4), "{way:?}");
        quiet.one_way = false;
        quiet.width_m = 9.0;
        assert_eq!(quiet.parked_sides(), 2);
        let both = StreetGraph {
            streets: vec![quiet],
        };
        let way = both.along("Rua Calma", [0.0, 5.0], [0.0, 1.0]);
        assert!(way.iter().all(|p| (p[0] + 1.2).abs() < 1e-4), "{way:?}");
    }
}
