//! The street graph turned into lanes: one line per lane of each stretch, and
//! one per turn that a junction allows.
//!
//! Lane widths follow the figures osm2streets uses (`osm2lanes`, Apache-2.0,
//! `typical_lane_width`), checked against what `tools/osm-import` paints.

use std::collections::BTreeMap;

use dc_world::{Block, PropKind, Street, StreetClass, StreetGraph};

use crate::geometry::{Line, Point, curve, direction, distance, dot};
use crate::parking;

/// Room a line of parked cars takes from the carriageway, m.
pub const PARKED_M: f32 = 2.1;
const LANE_M: f32 = 2.6;
/// Two turns whose middles come closer than this cannot be used together, m.
const CONFLICT_M: f32 = 2.1;
/// The cycle of the traffic lights, s. `signal_lens.gdshader` shows the same.
const CYCLE_S: f64 = 44.0;

/// A traffic light on the kerb: it governs who drives against `facing`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub at: Point,
    /// Unit vector on the ground, (x, z).
    pub facing: [f32; 2],
    /// Which half of the cycle it is green in.
    pub second: bool,
}

impl Light {
    /// The traffic lights standing in a block of the map.
    pub fn of_block(block: &Block) -> impl Iterator<Item = Self> + '_ {
        let (x, z) = block.id.origin();
        block
            .props
            .iter()
            .filter(|p| p.kind == PropKind::TrafficLight)
            .map(move |p| Self {
                at: [x + p.position[0], p.position[1], z + p.position[2]],
                facing: [-p.yaw.sin(), -p.yaw.cos()],
                second: p.second,
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Go,
    Hurry,
    Stop,
}

/// What a light shows at `clock` seconds.
pub fn signal(clock: f64, second: bool) -> Signal {
    let shift = if second { 0.5 } else { 0.0 };
    let t = (clock / CYCLE_S + shift).rem_euclid(1.0) * CYCLE_S;
    let half = CYCLE_S * 0.5;
    if t < half - 5.0 {
        Signal::Go
    } else if t < half - 1.5 {
        Signal::Hurry
    } else {
        Signal::Stop
    }
}

/// How much longer cars will be held at `clock`, s; 0 while they may go.
pub fn red_left(clock: f64, second: bool) -> f32 {
    if signal(clock, second) != Signal::Stop {
        return 0.0;
    }
    let shift = if second { 0.5 } else { 0.0 };
    ((1.0 - (clock / CYCLE_S + shift).rem_euclid(1.0)) * CYCLE_S) as f32
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    pub line: Line,
    /// What traffic does here, m/s.
    pub speed: f32,
    pub class: StreetClass,
    /// Lanes that can follow: turns after a street, one street after a turn.
    pub next: Vec<u32>,
    /// Stop lines with a light: how far along, and its half of the cycle.
    pub stops: Vec<(f32, bool)>,
    /// Inside a junction.
    pub turn: bool,
    /// For turns: the others that cross or join it.
    pub conflicts: Vec<u32>,
    /// How straight a turn is: 1 goes ahead, 0 is a square corner.
    pub straight: f32,
    /// The lanes of the same way beside this one, right and left.
    pub beside: [Option<u32>; 2],
}

#[derive(Debug, Clone, Default)]
pub struct LaneNet {
    pub lanes: Vec<Lane>,
}

/// One direction of a stretch, cut short of its junctions.
struct Way {
    /// Lane indices from the kerb inwards.
    lanes: Vec<u32>,
    from: u32,
    to: u32,
    street: usize,
}

/// How many lanes there are in each direction.
pub fn lanes_per_way(street: &Street) -> usize {
    let room = if street.one_way {
        street.width_m
    } else {
        street.width_m * 0.5
    };
    let parked = f32::from(parking::sides(street)) * PARKED_M;
    let parked = if street.one_way { parked } else { parked * 0.5 };
    (((room - parked) / 3.2).round() as usize).clamp(1, 5)
}

fn cruise(class: StreetClass) -> f32 {
    let kmh = match class {
        StreetClass::Trunk => 72.0,
        StreetClass::Primary => 56.0,
        StreetClass::Secondary => 50.0,
        StreetClass::Tertiary => 43.0,
        StreetClass::Residential => 35.0,
        StreetClass::Service => 18.0,
    };
    kmh / 3.6
}

impl LaneNet {
    pub fn build(graph: &StreetGraph, lights: &[Light]) -> Self {
        let mut net = Self::default();
        let centres: Vec<Line> = graph
            .streets
            .iter()
            .map(|s| Line::new(s.points.clone()))
            .collect();
        let mut meeting: BTreeMap<u32, Vec<(usize, bool)>> = BTreeMap::new();
        for (i, s) in graph.streets.iter().enumerate() {
            if s.class != StreetClass::Service && s.points.len() > 1 {
                meeting.entry(s.start_node).or_default().push((i, true));
                meeting.entry(s.end_node).or_default().push((i, false));
            }
        }
        let trim = |i: usize, at_start: bool| trim(graph, &centres, &meeting, i, at_start);
        let mut ways = Vec::new();
        for (i, street) in graph.streets.iter().enumerate() {
            if street.class == StreetClass::Service || street.points.len() < 2 {
                continue;
            }
            let length = centres[i].length();
            let (mut a, mut b) = (trim(i, true), length - trim(i, false));
            if b - a < 1.0 {
                // Junctions almost touching: keep a stub to hang the turns on.
                (a, b) = (length * 0.5 - 0.5, length * 0.5 + 0.5);
            }
            ways.push(net.add_way(street, &centres[i], i, a.max(0.0), b.min(length), false));
            if !street.one_way {
                ways.push(net.add_way(street, &centres[i], i, a.max(0.0), b.min(length), true));
            }
        }
        net.add_turns(graph, &ways);
        net.place_lights(lights);
        net
    }

    fn add_way(
        &mut self,
        street: &Street,
        centre: &Line,
        index: usize,
        a: f32,
        b: f32,
        back: bool,
    ) -> Way {
        let half = street.width_m * 0.5;
        let sides = parking::sides(street);
        // Seen from the direction of travel: the kerb is on the right, and the
        // other limit is the middle line or the far kerb.
        let kerb = half - if sides > 0 { PARKED_M } else { 0.0 };
        let inner = match (street.one_way, sides) {
            (false, _) => 0.0,
            (true, 2) => PARKED_M - half,
            (true, _) => -half,
        };
        let count = lanes_per_way(street);
        let width = (kerb - inner) / count as f32;
        let mut lanes = Vec::new();
        for k in 0..count {
            let aside = kerb - width * (k as f32 + 0.5);
            let mut points = if back {
                centre.stretch(a, b, -aside)
            } else {
                centre.stretch(a, b, aside)
            };
            if back {
                points.reverse();
            }
            lanes.push(self.lanes.len() as u32);
            self.lanes.push(Lane {
                line: Line::new(points),
                speed: cruise(street.class) * if width < LANE_M { 0.8 } else { 1.0 },
                class: street.class,
                next: Vec::new(),
                stops: Vec::new(),
                turn: false,
                conflicts: Vec::new(),
                straight: 1.0,
                beside: [None, None],
            });
        }
        for pair in lanes.windows(2) {
            self.lanes[pair[0] as usize].beside[1] = Some(pair[1]);
            self.lanes[pair[1] as usize].beside[0] = Some(pair[0]);
        }
        let (from, to) = if back {
            (street.end_node, street.start_node)
        } else {
            (street.start_node, street.end_node)
        };
        Way {
            lanes,
            from,
            to,
            street: index,
        }
    }

    fn add_turns(&mut self, graph: &StreetGraph, ways: &[Way]) {
        let mut leaving: BTreeMap<u32, Vec<&Way>> = BTreeMap::new();
        for way in ways {
            leaving.entry(way.from).or_default().push(way);
        }
        let mut by_node: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for way in ways {
            let exits = leaving.get(&way.to).map_or(&[][..], Vec::as_slice);
            for exit in exits.iter().filter(|e| e.street != way.street) {
                for (from, to) in self.pairs(way, exit) {
                    let made = self.add_turn(from, to, graph.streets[exit.street].class);
                    by_node.entry(way.to).or_default().push(made);
                }
            }
        }
        for turns in by_node.values() {
            for (i, a) in turns.iter().enumerate() {
                for b in &turns[i + 1..] {
                    if self.cross(*a, *b) {
                        self.lanes[*a as usize].conflicts.push(*b);
                        self.lanes[*b as usize].conflicts.push(*a);
                    }
                }
            }
        }
    }

    /// Which lane goes to which: ahead each keeps its own, a right turn is made
    /// from the kerb and a left turn from the middle.
    fn pairs(&self, way: &Way, exit: &Way) -> Vec<(u32, u32)> {
        let (Some(first), Some(out)) = (way.lanes.first(), exit.lanes.first()) else {
            return Vec::new();
        };
        let a = &self.lanes[*first as usize].line;
        let b = &self.lanes[*out as usize].line;
        let (into, away) = (a.heading(a.length()), b.heading(0.0));
        let ahead = dot(into, away);
        let to_right = into[0] * away[1] - into[1] * away[0] > 0.0;
        if ahead < -0.75 {
            return Vec::new();
        }
        if ahead > 0.8 {
            let last = exit.lanes.len() - 1;
            return way
                .lanes
                .iter()
                .enumerate()
                .map(|(k, lane)| (*lane, exit.lanes[k.min(last)]))
                .collect();
        }
        let pick = |lanes: &[u32]| {
            if to_right {
                lanes.first()
            } else {
                lanes.last()
            }
            .copied()
        };
        pick(&way.lanes)
            .zip(pick(&exit.lanes))
            .into_iter()
            .collect()
    }

    fn add_turn(&mut self, from: u32, to: u32, class: StreetClass) -> u32 {
        let (a, b) = (
            &self.lanes[from as usize].line,
            &self.lanes[to as usize].line,
        );
        let (start, end) = (a.at(a.length()), b.at(0.0));
        let (out, into) = (a.heading(a.length()), b.heading(0.0));
        let straight = dot(out, into).clamp(0.0, 1.0);
        let line = Line::new(curve(start, out, end, into));
        let slow = (line.length() * 0.33).clamp(3.6, 7.0);
        let index = self.lanes.len() as u32;
        let cruise = self.lanes[to as usize]
            .speed
            .min(self.lanes[from as usize].speed);
        self.lanes.push(Lane {
            line,
            speed: slow + (cruise - slow).max(0.0) * straight.powi(6),
            class,
            next: vec![to],
            stops: Vec::new(),
            turn: true,
            conflicts: Vec::new(),
            straight,
            beside: [None, None],
        });
        self.lanes[from as usize].next.push(index);
        index
    }

    fn cross(&self, a: u32, b: u32) -> bool {
        let (la, lb) = (&self.lanes[a as usize], &self.lanes[b as usize]);
        // Leaving from the same lane is just a queue.
        if distance(la.line.at(0.0), lb.line.at(0.0)) < 1.0 {
            return false;
        }
        la.line.points.iter().any(|p| {
            lb.line
                .nearest(*p, 0.0)
                .is_some_and(|n| n.distance < CONFLICT_M)
        })
    }

    fn place_lights(&mut self, lights: &[Light]) {
        /// From a light on the kerb to the furthest lane it is for, m.
        const REACH: f32 = 16.0;
        for lane in self.lanes.iter_mut().filter(|l| !l.turn) {
            let (low, high) = lane.line.bounds();
            for light in lights {
                let (x, z) = (light.at[0], light.at[2]);
                if x < low[0] - REACH
                    || x > high[0] + REACH
                    || z < low[1] - REACH
                    || z > high[1] + REACH
                {
                    continue;
                }
                let Some(near) = lane.line.nearest(light.at, 0.0) else {
                    continue;
                };
                // One that hangs before the lane begins is for who is arriving.
                if near.along < 0.5
                    || near.distance > REACH
                    || dot(lane.line.heading(near.along), light.facing) > -0.85
                {
                    continue;
                }
                if lane.stops.iter().all(|(s, _)| (s - near.along).abs() > 6.0) {
                    lane.stops.push((near.along, light.second));
                }
            }
            lane.stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
}

/// How far the junction at one end of a street reaches into it.
fn trim(
    graph: &StreetGraph,
    centres: &[Line],
    meeting: &BTreeMap<u32, Vec<(usize, bool)>>,
    street: usize,
    at_start: bool,
) -> f32 {
    let s = &graph.streets[street];
    let node = if at_start { s.start_node } else { s.end_node };
    let away = |i: usize, start: bool| {
        let p = &graph.streets[i].points;
        if start {
            direction(p[0], p[1])
        } else {
            direction(p[p.len() - 1], p[p.len() - 2])
        }
    };
    let mine = away(street, at_start);
    let mut reach: f32 = 0.0;
    for (other, start) in meeting.get(&node).map_or(&[][..], Vec::as_slice) {
        if *other == street && *start == at_start {
            continue;
        }
        let way = away(*other, *start);
        let sine = (mine[0] * way[1] - mine[1] * way[0]).abs();
        // The straight continuation of the same street is not a junction.
        if sine < 0.35 && dot(mine, way) < 0.0 {
            continue;
        }
        // Far enough for the whole width to be clear of the other street, which
        // is a long way when they meet at a narrow angle.
        let own = s.width_m * 0.5 * dot(mine, way).abs();
        let half = graph.streets[*other].width_m * 0.5;
        reach = reach.max(((half + own) / sine.max(0.1) + 1.5).min(26.0));
    }
    reach.min(centres[street].length() * 0.45)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn street(
        class: StreetClass,
        width: f32,
        one_way: bool,
        nodes: [u32; 2],
        ends: [[f32; 2]; 2],
    ) -> Street {
        Street {
            name: String::new(),
            class,
            width_m: width,
            one_way,
            start_node: nodes[0],
            end_node: nodes[1],
            points: ends.iter().map(|p| [p[0], 0.0, p[1]]).collect(),
        }
    }

    /// Two two-way streets crossing at the origin, 200 m each way.
    pub fn cross() -> StreetGraph {
        let s = |nodes, ends| street(StreetClass::Secondary, 7.0, false, nodes, ends);
        StreetGraph {
            streets: vec![
                s([1, 0], [[-200.0, 0.0], [0.0, 0.0]]),
                s([0, 2], [[0.0, 0.0], [200.0, 0.0]]),
                s([3, 0], [[0.0, -200.0], [0.0, 0.0]]),
                s([0, 4], [[0.0, 0.0], [0.0, 200.0]]),
            ],
        }
    }

    #[test]
    fn a_crossing_has_every_turn_and_knows_which_ones_clash() {
        let net = LaneNet::build(&cross(), &[]);
        let turns: Vec<&Lane> = net.lanes.iter().filter(|l| l.turn).collect();
        // Four arms, three ways out of each.
        assert_eq!(turns.len(), 12);
        assert_eq!(net.lanes.len(), 8 + 12);
        let ahead: Vec<&&Lane> = turns.iter().filter(|t| t.straight > 0.9).collect();
        assert_eq!(ahead.len(), 4);
        // Going ahead clashes with both crossing ways and with turns, never
        // with who comes the other way.
        for t in &ahead {
            let against = t
                .conflicts
                .iter()
                .filter(|c| net.lanes[**c as usize].straight > 0.9)
                .count();
            assert_eq!(against, 2);
        }
        let arriving = net
            .lanes
            .iter()
            .filter(|l| !l.turn && l.next.len() == 3)
            .count();
        assert_eq!(arriving, 4);
    }

    #[test]
    fn a_wide_avenue_keeps_its_lanes_and_a_quiet_street_gives_room_to_parked_cars() {
        let avenue = street(
            StreetClass::Primary,
            13.0,
            true,
            [0, 1],
            [[0.0, 0.0], [0.0, 100.0]],
        );
        assert_eq!(lanes_per_way(&avenue), 4);
        let quiet = street(
            StreetClass::Residential,
            8.0,
            false,
            [0, 1],
            [[0.0, 0.0], [0.0, 100.0]],
        );
        assert_eq!(lanes_per_way(&quiet), 1);
        let net = LaneNet::build(
            &StreetGraph {
                streets: vec![quiet],
            },
            &[],
        );
        for lane in &net.lanes {
            // Between the middle line and the parked cars.
            let x = lane.line.at(50.0)[0].abs();
            assert!((0.85..=2.0).contains(&x), "{x}");
        }
    }

    #[test]
    fn a_light_stops_only_who_faces_it() {
        // On the right-hand kerb of who heads east, 10 m before the crossing.
        let light = Light {
            at: [-10.0, 0.0, 4.0],
            facing: [-1.0, 0.0],
            second: true,
        };
        let net = LaneNet::build(&cross(), &[light]);
        let stopped: Vec<&Lane> = net.lanes.iter().filter(|l| !l.stops.is_empty()).collect();
        assert_eq!(stopped.len(), 1);
        assert_eq!(stopped[0].line.heading(1.0), [1.0, 0.0]);
        let p = stopped[0].line.at(stopped[0].stops[0].0);
        assert!((p[0] + 10.0).abs() < 0.1);
        assert!(stopped[0].stops[0].1);
    }

    #[test]
    fn crossing_lights_are_never_green_together() {
        for k in 0..4400 {
            let t = f64::from(k) * 0.01;
            let (a, b) = (signal(t, false), signal(t, true));
            assert!(a == Signal::Stop || b == Signal::Stop, "{t}: {a:?} {b:?}");
        }
        assert_eq!(signal(3.0, false), Signal::Go);
        assert_eq!(signal(18.0, false), Signal::Hurry);
        assert_eq!(signal(30.0, false), Signal::Stop);
    }
}
