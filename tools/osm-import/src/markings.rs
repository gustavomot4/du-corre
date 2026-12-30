//! Road paint: where crossings, stop lines and lane lines go. The plan also
//! tells the props where traffic stops and which kerb must stay free.

use std::collections::BTreeMap;

use dc_world::{Phase, Right, Signal, StreetClass, Surface, Timing};

use crate::avenue;
use crate::geo::{P2, Rect, add, dist, dot, mul, right, unit};
use crate::graph::Rights;
use crate::ground::{KERB_M, drape, vertex};
use crate::lettering::{self, ARROW_M, Strokes, Ways};
use crate::mesh::{BlockBuilder, Vertex};
use crate::osm::{Node, Osm, Way};
use crate::poly::{self, Shape, Shapes};
use crate::signals::{self, Site};
use crate::streets::{Edge, Network};
use crate::terrain::{CELL_M, Terrain};

pub const WHITE_PAINT: [u8; 4] = [235, 235, 228, 255];
pub const YELLOW_PAINT: [u8; 4] = [230, 170, 40, 255];
/// Where a cycle lane shares the asphalt.
const RED_PAINT: [u8; 4] = [122, 34, 24, 255];
/// Lights closer than this never let two streets go at once, m.
const ONE_PLAN_M: f64 = 40.0;
/// Crossings with lights this near to each other are of one corner, m.
const ONE_CORNER_M: f64 = 30.0;
/// Above the road: enough against z-fighting, too little to be seen as a step.
const RAISE_M: f64 = 0.02;
const LINE_M: f64 = 0.12;
const DASH_M: f64 = 2.0;
const GAP_M: f64 = 4.0;
const STOP_M: f64 = 0.4;
/// Junction nodes joined by less than this are one junction to a driver.
const INNER_M: f64 = 30.0;

/// Traffic that has to stop: at a junction arm or at a crossing.
#[derive(Debug, Clone, Copy)]
pub struct Approach {
    pub edge: usize,
    /// Station of the stop line.
    pub at: f64,
    /// Travelling from the start of the edge to its end.
    pub forward: bool,
    /// With traffic lights, when it goes.
    pub phase: Option<Phase>,
}

/// Traffic that has to give way where there are no lights.
#[derive(Debug, Clone, Copy)]
pub struct Halt {
    pub edge: usize,
    /// Station of the stop line, painted only for who has to stop.
    pub at: f64,
    pub forward: bool,
    /// Never `Right::First`.
    pub right: Right,
}

/// What paint lies on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bed {
    Road,
    Deck,
    /// A cycle track as high as the sidewalks.
    Track,
}

#[derive(Debug)]
struct Mark {
    shape: Shape,
    bounds: Rect,
    yellow: bool,
    bed: Bed,
}

#[derive(Debug, Default)]
pub struct Plan {
    marks: Vec<Mark>,
    pub approaches: Vec<Approach>,
    /// Stretches of each edge taken by a crossing and its stop lines.
    pub clear: Vec<Vec<(f64, f64)>>,
    pub zebras: Vec<Crosswalk>,
    pub halts: Vec<Halt>,
    /// By node of the network: it is part of a junction with lights.
    pub lit: Vec<bool>,
    /// Words and arrows painted, for the summary.
    pub words: usize,
    pub arrows: usize,
}

/// A painted crossing over the whole width of an edge.
#[derive(Debug, Clone, Copy)]
pub struct Crosswalk {
    pub edge: usize,
    /// Station of its middle.
    pub at: f64,
    pub long: f64,
    /// With traffic lights, when the traffic it cuts goes.
    pub phase: Option<Phase>,
}

struct Zebra {
    at: f64,
    long: f64,
    signal: bool,
    /// The junction it belongs to: at the start or at the end of the edge.
    slot: Option<usize>,
    /// Which directions have to stop: along the edge, against it.
    stops: [bool; 2],
}

fn signal(n: &Node) -> bool {
    n.tags.is("highway", "traffic_signals")
        || n.tags.is("crossing", "traffic_signals")
        || n.tags.yes("crossing:signals")
}

fn painted_crossing(n: &Node) -> bool {
    n.tags.is("highway", "crossing")
        && !n.tags.is_any("crossing", &["unmarked", "no"])
        && !n.tags.is("crossing:markings", "no")
}

/// Junction nodes that belong together, each with the lowest index of its group.
pub fn groups(net: &Network) -> Vec<usize> {
    let mut group: Vec<usize> = (0..net.nodes.len()).collect();
    loop {
        let mut changed = false;
        for e in net
            .edges
            .iter()
            .filter(|e| e.length() < INNER_M && !e.bridge)
        {
            let low = group[e.start].min(group[e.end]);
            for n in [e.start, e.end] {
                changed |= group[n] != low;
                group[n] = low;
            }
        }
        if !changed {
            return group;
        }
    }
}

/// The street that goes first at each group of junction nodes, the busiest one:
/// an edge of it and its direction there.
fn first_ways(net: &Network, group: &[usize]) -> Vec<Option<(usize, P2)>> {
    type Best = ((StreetClass, f64), (usize, P2));
    let mut best: Vec<Option<Best>> = vec![None; group.len()];
    for (i, e) in net.edges.iter().enumerate() {
        if e.length() < INNER_M {
            continue;
        }
        for (node, s) in [(e.start, 0.0), (e.end, e.length())] {
            let slot = &mut best[group[node]];
            let rank = (e.class, -e.width());
            if slot.is_none_or(|(r, _)| rank.partial_cmp(&r).is_some_and(|o| o.is_lt())) {
                *slot = Some((rank, (i, e.at(s).1)));
            }
        }
    }
    best.into_iter().map(|b| b.map(|(_, d)| d)).collect()
}

/// The junctions with lights, by group, for `signals` to plan.
fn sites(
    net: &Network,
    group: &[usize],
    first: &[Option<(usize, P2)>],
    signalled: &[bool],
) -> BTreeMap<usize, Site> {
    let mut nodes: BTreeMap<usize, Vec<P2>> = BTreeMap::new();
    for (node, g) in group.iter().enumerate().filter(|(_, g)| signalled[**g]) {
        nodes.entry(*g).or_default().push(net.nodes[node].at);
    }
    let mut out = BTreeMap::new();
    for (g, nodes) in nodes {
        if let Some((main, _)) = first[g] {
            let sum = nodes.iter().fold([0.0; 2], |s, p| add(s, *p));
            out.insert(
                g,
                Site {
                    main,
                    at: mul(sum, 1.0 / nodes.len() as f64),
                    across: None,
                },
            );
        }
    }
    for e in net.edges.iter().filter(|e| e.length() >= INNER_M) {
        for (node, s) in [(e.start, 0.0), (e.end, e.length())] {
            let g = group[node];
            if let (Some(site), Some((_, way))) = (out.get_mut(&g), first[g])
                && dot(way, e.at(s).1).abs() < 0.707
            {
                site.across = Some(site.across.map_or(e.class, |c| c.min(e.class)));
            }
        }
    }
    out
}

/// A few metres between the carriageways of a larger junction.
pub fn inside_junction(net: &Network, e: &Edge) -> bool {
    e.length() < INNER_M
        && [e.start, e.end]
            .iter()
            .all(|n| net.nodes[*n].ends.len() > 2)
}

/// The point lies on the carriageway of a street this one does not continue.
fn elsewhere(net: &Network, edge: usize, p: P2) -> bool {
    net.near(p, 0.0).into_iter().any(|j| {
        let o = &net.edges[j];
        let own = j == edge || net.edges[edge].onward.contains(&Some(j));
        !own && o.bridge == net.edges[edge].bridge && {
            let (s, d) = o.nearest(p);
            d < o.at(s).2 - 0.5
        }
    })
}

/// Between how many lanes the paint divides each way of a street.
fn lanes_each_way(e: &Edge) -> u32 {
    let lanes = e.lanes.min((e.width() / 2.6) as u32);
    let own = if e.one_way { lanes } else { lanes / 2 };
    own.max(1)
}

/// The middles of those lanes to the right of the centreline as one drives, as
/// shares of half of the width, from the left one; and how wide they are.
fn lane_middles(e: &Edge) -> (Vec<f64>, f64) {
    let n = f64::from(lanes_each_way(e));
    // What is left of the carriageway beside the shoulder.
    let lanes = 1.0 - e.shoulder / e.width();
    let middles = (0..lanes_each_way(e)).map(|k| {
        let t = (f64::from(k) + 0.5) / n;
        if e.one_way { 2.0 * t * lanes - 1.0 } else { t }
    });
    let ways = if e.one_way { 1.0 } else { 2.0 };
    (middles.collect(), e.width() * lanes / ways / n)
}

/// Of those lanes, in metres from the centreline, the ones somebody drives in:
/// the one by the kerb of a quiet street may be only for parked cars.
fn driven(e: &Edge, middles: &[f64], width: f64) -> Vec<f64> {
    let room = dc_world::streets::clear_room(e.class, e.width() as f32, e.one_way);
    let [inner, kerb] = room.map(f64::from);
    let left = |m: f64| (m + width / 2.0).min(kerb) - (m - width / 2.0).max(inner);
    let all = middles.iter().map(|m| m * e.width() / 2.0);
    let most = all.clone().map(left).fold(0.0, f64::max);
    // Between two rows of parked cars the way may run along the line.
    all.filter(|m| left(*m) > 1.8f64.min(most - 0.01)).collect()
}

/// The ways with `turn:lanes`, by the nodes on them.
fn arrows_by_node(osm: &Osm) -> BTreeMap<i64, Vec<&Way>> {
    let mut out: BTreeMap<i64, Vec<&Way>> = BTreeMap::new();
    let told = |w: &&Way| {
        ["turn:lanes", "turn:lanes:forward", "turn:lanes:backward"]
            .iter()
            .any(|k| w.tags.has(k))
    };
    for way in osm.ways.iter().filter(told) {
        for node in &way.nodes {
            out.entry(*node).or_default().push(way);
        }
    }
    out
}

/// What each lane may do at the end of an edge, from the left as drivers see it.
/// A stretch may be several ways: the one that counts has its last two nodes.
fn lane_turns(e: &Edge, forward: bool, ways: &BTreeMap<i64, Vec<&Way>>) -> Option<Vec<Ways>> {
    let mut ids: Vec<i64> = e.nodes.iter().map(|(id, _)| *id).collect();
    if !forward {
        ids.reverse();
    }
    let [.., before, last] = ids[..] else {
        return None;
    };
    ways.get(&last)?.iter().find_map(|way| {
        let pair = |a: i64, b: i64| way.nodes.windows(2).any(|w| w == [a, b]);
        let key = match (pair(before, last), pair(last, before)) {
            (true, _) if way.tags.has("turn:lanes:forward") => "turn:lanes:forward",
            (_, true) if way.tags.has("turn:lanes:backward") => "turn:lanes:backward",
            // Without a side it is for the only way there is.
            (true, _) | (_, true) if e.one_way => "turn:lanes",
            _ => return None,
        };
        Some(way.tags.get(key)?.split('|').map(Ways::parse).collect())
    })
}

fn ends(net: &Network, edge: usize) -> [usize; 2] {
    let e = &net.edges[edge];
    [e.start, e.end]
}

/// Whoever has a place within `reach` of another's follows the same first one.
fn join(leads: &mut BTreeMap<usize, usize>, places: &[(usize, P2)], reach: f64) {
    for (k, (a, p)) in places.iter().enumerate() {
        for (b, _) in places[k + 1..].iter().filter(|(_, q)| dist(*p, *q) < reach) {
            let (a, b) = (leads[a], leads[b]);
            if a != b {
                for led in leads.values_mut().filter(|led| **led == a.max(b)) {
                    *led = a.min(b);
                }
            }
        }
    }
}

impl Plan {
    pub fn new(net: &Network, osm: &Osm, rights: &Rights) -> Self {
        let group = groups(net);
        let first = first_ways(net, &group);
        let mut signalled = vec![false; net.nodes.len()];
        for e in &net.edges {
            for (id, s) in &e.nodes {
                if !osm.node(*id).is_some_and(signal) {
                    continue;
                }
                for (slot, node) in [e.start, e.end].into_iter().enumerate() {
                    let d = if slot == 0 { *s } else { e.length() - s };
                    if d <= e.trim[slot] + INNER_M && net.nodes[node].ends.len() > 2 {
                        signalled[group[node]] = true;
                    }
                }
            }
        }
        let mut plan = Self {
            clear: vec![Vec::new(); net.edges.len()],
            lit: group.iter().map(|g| signalled[*g]).collect(),
            ..Self::default()
        };
        let zebras: Vec<(usize, Zebra)> = net
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.class != StreetClass::Service)
            .flat_map(|(i, e)| {
                let lights = [e.start, e.end].map(|n| signalled[group[n]]);
                zebras(net, osm, e, lights).into_iter().map(move |z| (i, z))
            })
            .collect();
        // Junctions first, then the crossings that have lights to themselves.
        let junctions = sites(net, &group, &first, &signalled);
        let mut all: Vec<Site> = junctions.values().copied().collect();
        let lonely = |z: &Zebra| z.slot.is_none() && z.signal;
        for (i, z) in zebras.iter().filter(|(_, z)| lonely(z)) {
            all.push(Site {
                main: *i,
                at: net.edges[*i].at(z.at).0,
                across: None,
            });
        }
        let timings = signals::timings(net, &all);
        let by_group: BTreeMap<usize, Timing> = junctions
            .keys()
            .copied()
            .zip(timings.iter().copied())
            .collect();
        // Lights this near follow one plan, whatever street they are on: that of
        // the first junction around, which may follow another in its turn.
        let slot_of = |i: usize, z: &Zebra| z.slot.map(|slot| group[ends(net, i)[slot]]);
        let mut near: Vec<(usize, P2)> = junctions.iter().map(|(g, s)| (*g, s.at)).collect();
        let mut leads: BTreeMap<usize, usize> = junctions.keys().map(|g| (*g, *g)).collect();
        join(&mut leads, &near, ONE_PLAN_M);
        near.clear();
        for (i, z) in zebras.iter().filter(|(_, z)| z.signal) {
            if let Some(g) = slot_of(*i, z).filter(|g| junctions.contains_key(g)) {
                near.push((g, net.edges[*i].at(z.at).0));
            }
        }
        join(&mut leads, &near, ONE_CORNER_M);
        let shown = |g: usize, d: P2| {
            let g = leads.get(&g).copied().unwrap_or(g);
            by_group.get(&g).map(|t| {
                let way = first[g].map(|(_, d)| d);
                (*t, way.is_some_and(|w| dot(w, d).abs() < 0.707))
            })
        };
        let around = |p: P2| {
            let corner = near.iter().find(|(_, q)| dist(*q, p) < ONE_CORNER_M);
            let site = || junctions.iter().find(|(_, s)| dist(s.at, p) < ONE_PLAN_M);
            corner.map(|(g, _)| *g).or_else(|| site().map(|(g, _)| *g))
        };
        let mut own = timings.iter().skip(junctions.len());
        for (i, z) in &zebras {
            let e = &net.edges[*i];
            let phase = match slot_of(*i, z) {
                _ if !z.signal => None,
                None => {
                    let alone = own.next().map(|t| (*t, false));
                    let (p, d, _) = e.at(z.at);
                    around(p).and_then(|g| shown(g, d)).or(alone)
                }
                Some(g) => shown(g, e.at(z.at).1),
            };
            let phase = phase.map(|(timing, second)| Phase { timing, second });
            plan.zebra(net, *i, e, z, phase);
        }
        plan.agree(net);
        for (i, e) in net.edges.iter().enumerate() {
            for (slot, right) in rights[i].into_iter().enumerate() {
                if right != Right::First {
                    plan.halt(net, i, e, slot == 1, right);
                }
            }
        }
        let turns = arrows_by_node(osm);
        for (i, e) in net.edges.iter().enumerate() {
            if e.class == StreetClass::Service || inside_junction(net, e) {
                continue;
            }
            for forward in [true, false] {
                if (forward || !e.one_way)
                    && let Some(turns) = lane_turns(e, forward, &turns)
                {
                    plan.turns(net, i, e, forward, &turns);
                }
            }
        }
        for (i, e) in net.edges.iter().enumerate() {
            if e.class == StreetClass::Service {
                continue;
            }
            if !inside_junction(net, e) {
                plan.lanes(net, i, e);
            }
        }
        plan
    }

    /// Two lights across each other that would open together: where streets meet at an
    /// angle, or at two junctions a few metres apart. The lesser street takes the
    /// plan of the other and goes when that one stands, if fewer clash that way.
    fn agree(&mut self, net: &Network) {
        /// Lights this near are seen, and driven, as one junction.
        const ACROSS_M: f64 = 38.0;
        const JUNCTION_M: f64 = 45.0;
        type Head = (P2, P2, StreetClass, Phase);
        let place = |edge: usize, at: f64| {
            let e = &net.edges[edge];
            let (p, d, _) = e.at(at);
            (
                p,
                d,
                if avenue::is_avenue(e) {
                    None
                } else {
                    Some(e.class)
                },
            )
        };
        let mut heads: Vec<Head> = self
            .approaches
            .iter()
            .filter_map(|a| {
                let (p, d, class) = place(a.edge, a.at);
                Some((p, d, class?, a.phase?))
            })
            .collect();
        let near: Vec<(usize, usize)> = (0..heads.len())
            .flat_map(|i| (i + 1..heads.len()).map(move |j| (i, j)))
            .filter(|(i, j)| {
                let (a, b) = (&heads[*i], &heads[*j]);
                dist(a.0, b.0) < ACROSS_M && dot(a.1, b.1).abs() < 0.5
            })
            .collect();
        let clashes = |heads: &[Head]| -> Vec<(usize, usize)> {
            let goes = |p: &Phase, t: u32| p.signal(f64::from(t), false) != Signal::Stop;
            let both = |(i, j): &&(usize, usize)| {
                (0..600).any(|t| goes(&heads[*i].3, t) && goes(&heads[*j].3, t))
            };
            near.iter().filter(both).copied().collect()
        };
        let mut left = clashes(&heads);
        'again: while !left.is_empty() {
            for (i, j) in left.clone() {
                let lesser = if heads[i].2 > heads[j].2 {
                    [i, j]
                } else {
                    [j, i]
                };
                for (own, other) in [(lesser[0], lesser[1]), (lesser[1], lesser[0])] {
                    let (at, along, _, old) = heads[own];
                    let new = Phase {
                        second: !heads[other].3.second,
                        ..heads[other].3
                    };
                    let turned = |(p, d): (P2, P2), phase: Phase| {
                        phase == old && dist(p, at) < JUNCTION_M && dot(d, along).abs() > 0.5
                    };
                    let mut trial = heads.clone();
                    for h in trial.iter_mut().filter(|h| turned((h.0, h.1), h.3)) {
                        h.3 = new;
                    }
                    let then = clashes(&trial);
                    if then.len() >= left.len() {
                        continue;
                    }
                    for a in &mut self.approaches {
                        let (p, d, class) = place(a.edge, a.at);
                        if class.is_some() && a.phase.is_some_and(|phase| turned((p, d), phase)) {
                            a.phase = Some(new);
                        }
                    }
                    for z in &mut self.zebras {
                        let (p, d, class) = place(z.edge, z.at);
                        if class.is_some() && z.phase.is_some_and(|phase| turned((p, d), phase)) {
                            z.phase = Some(new);
                        }
                    }
                    (heads, left) = (trial, then);
                    continue 'again;
                }
            }
            break;
        }
    }

    fn zebra(&mut self, net: &Network, i: usize, e: &Edge, z: &Zebra, phase: Option<Phase>) {
        let reach = z.long / 2.0;
        let (mut from, mut to) = (z.at - reach - 0.6, z.at + reach + 0.6);
        if z.long > 0.0 {
            self.zebras.push(Crosswalk {
                edge: i,
                at: z.at,
                long: z.long,
                phase,
            });
            // Bars lie along the traffic, evenly over the width.
            let (p, d, half) = e.at(z.at);
            let n = right(d);
            let count = ((2.0 * half - 0.5) / 0.9).floor().max(1.0);
            for k in 0..count as usize {
                let o = (k as f64 - (count - 1.0) / 2.0) * 0.9;
                let c = |a: f64, b: f64| add(p, add(mul(n, o + a * 0.2), mul(d, b * reach)));
                let bar = poly::piece(&[c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0), c(-1.0, -1.0)]);
                self.push(e, z.at, bar, false);
            }
        }
        for (forward, stops) in [(true, z.stops[0]), (false, z.stops[1])] {
            if !stops {
                continue;
            }
            let sign = if forward { -1.0 } else { 1.0 };
            let at = z.at + sign * if z.long > 0.0 { reach + 1.6 } else { 0.0 };
            if at < 0.5 || at > e.length() - 0.5 || elsewhere(net, i, e.at(at).0) {
                continue;
            }
            // Traffic keeps right, so it stops on the right of the centreline.
            let (a, b) = match (e.one_way, forward) {
                (true, _) => (-0.97, 0.97),
                (false, true) => (0.04, 0.97),
                (false, false) => (-0.97, -0.04),
            };
            let (_, _, half) = e.at(at);
            let (centre, width) = ((a + b) / 2.0, (b - a) * half);
            self.strip(
                e,
                [at - STOP_M / 2.0, at + STOP_M / 2.0],
                [centre, 0.0],
                width,
                false,
            );
            self.approaches.push(Approach {
                edge: i,
                at,
                forward,
                phase,
            });
            (from, to) = (from.min(at - STOP_M), to.max(at + STOP_M));
        }
        self.clear[i].push((from, to));
    }

    /// The stop line and the word before it, unless there are lights.
    fn halt(&mut self, net: &Network, i: usize, e: &Edge, forward: bool, right: Right) {
        let slot = usize::from(forward);
        let node = [e.start, e.end][slot];
        let free = e.length() - e.trim[0] - e.trim[1];
        if self.lit[node] || inside_junction(net, e) || free < 7.0 {
            return;
        }
        // A crossing by the junction already has a line.
        let from_end = |s: f64| if forward { e.length() - s } else { s };
        let painted = self
            .approaches
            .iter()
            .filter(|a| a.edge == i && a.forward == forward && a.phase.is_none())
            .map(|a| a.at)
            .find(|s| from_end(*s) < e.trim[slot] + 20.0);
        let at = painted.unwrap_or_else(|| from_end(e.trim[slot] + 1.2));
        self.halts.push(Halt {
            edge: i,
            at,
            forward,
            right,
        });
        if right != Right::Stop {
            return;
        }
        if painted.is_none() {
            let (a, b) = match (e.one_way, forward) {
                (true, _) => (-0.97, 0.97),
                (false, true) => (0.04, 0.97),
                (false, false) => (-0.97, -0.04),
            };
            let half = e.at(at).2;
            let ends = [at - STOP_M / 2.0, at + STOP_M / 2.0];
            self.strip(e, ends, [(a + b) / 2.0, 0.0], (b - a) * half, false);
            self.clear[i].push((at - STOP_M, at + STOP_M));
        }
        let (middles, width) = lane_middles(e);
        for aside in driven(e, &middles, width) {
            let word = lettering::word("PARE", width - 0.5);
            // Its top is 2 m before the line.
            if self.letters(net, i, e, forward, (at, 3.8, aside), &word) {
                self.words += 1;
            }
        }
    }

    /// Paint for whoever drives one way along an edge: `from_line` before a
    /// station, m, and `aside` to the right of the centreline. False where it
    /// would not lie on this street alone.
    fn letters(
        &mut self,
        net: &Network,
        i: usize,
        e: &Edge,
        forward: bool,
        (line, from_line, aside): (f64, f64, f64),
        strokes: &Strokes,
    ) -> bool {
        let sign = if forward { 1.0 } else { -1.0 };
        let long = strokes.iter().flatten().map(|p| p[1]).fold(0.0, f64::max);
        let (foot, top) = (line - sign * from_line, line - sign * (from_line - long));
        let ends = [foot.min(top), foot.max(top)];
        let crossed = |(a, b): &(f64, f64)| *a < ends[1] && *b > ends[0];
        if ends[0] < e.trim[0] || ends[1] > e.length() - e.trim[1] {
            return false;
        }
        if self.clear[i].iter().any(crossed) || elsewhere(net, i, e.at(foot).0) {
            return false;
        }
        let travel = mul(e.at((foot + top) / 2.0).1, sign);
        let at = add(e.at(foot).0, mul(right(travel), aside));
        for stroke in lettering::lay(strokes, at, travel) {
            self.push(e, foot, poly::piece(&stroke), false);
        }
        true
    }

    /// The arrows of the lanes, twice before the junction.
    fn turns(&mut self, net: &Network, i: usize, e: &Edge, forward: bool, turns: &[Ways]) {
        let slot = usize::from(forward);
        let (middles, _) = lane_middles(e);
        // Painted lines that do not agree with the tag would only confuse.
        if turns.len() != middles.len() || net.nodes[[e.start, e.end][slot]].ends.len() < 3 {
            return;
        }
        let from_end = |s: f64| if forward { e.length() - s } else { s };
        let line = self
            .approaches
            .iter()
            .filter(|a| a.edge == i && a.forward == forward)
            .map(|a| a.at)
            .find(|s| from_end(*s) < e.trim[slot] + 20.0)
            .unwrap_or_else(|| from_end(e.trim[slot] + 1.2));
        for before in [8.0, 25.0] {
            // The street may widen on its way to the junction.
            let back = before + ARROW_M / 2.0;
            let half = e.at(if forward { line - back } else { line + back }).2;
            for (ways, middle) in turns.iter().zip(&middles).filter(|(w, _)| w.any()) {
                let place = (line, before + ARROW_M, middle * half);
                if self.letters(net, i, e, forward, place, &lettering::arrow(*ways)) {
                    self.arrows += 1;
                }
            }
        }
    }

    fn lanes(&mut self, net: &Network, i: usize, e: &Edge) {
        let mut buses = Vec::new();
        let start = if e.trim[0] <= 0.5 {
            0.0
        } else {
            e.trim[0] + 1.0
        };
        let end = e.length()
            - if e.trim[1] <= 0.5 {
                0.0
            } else {
                e.trim[1] + 1.0
            };
        let mut taken = self.clear[i].clone();
        taken.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut free = Vec::new();
        let mut from = start;
        for (a, b) in taken {
            free.push((from, a.min(end)));
            from = from.max(b);
        }
        free.push((from, end));
        for (a, b) in free.into_iter().filter(|(a, b)| b - a > 7.0) {
            let sides: &[f64] = if e.one_way { &[0.0] } else { &[-1.0, 1.0] };
            if !e.one_way {
                if e.class <= StreetClass::Tertiary {
                    for side in [-LINE_M, LINE_M] {
                        self.strip(e, [a, b], [0.0, side], LINE_M, true);
                    }
                } else if e.width() > 5.5 {
                    self.dashes(e, [a, b], 0.0, true);
                }
            }
            if e.shoulder > 0.0 {
                self.shoulder(e, [a, b]);
                continue;
            }
            let n = lanes_each_way(e);
            for k in 1..n {
                let t = f64::from(k) / f64::from(n);
                for side in sides {
                    let at = if e.one_way { 2.0 * t - 1.0 } else { side * t };
                    // Seen from behind the wheel, the last one is by the kerb.
                    if k + 1 == n && avenue::has_bus_lane(e) {
                        self.bus_line(e, [a, b], at);
                    } else {
                        self.dashes(e, [a, b], at, false);
                    }
                }
            }
            if avenue::has_bus_lane(e) {
                buses.push([a, b]);
            }
        }
        let (middles, width) = lane_middles(e);
        let word = lettering::word("ÔNIBUS", width - 0.5);
        for [a, b] in buses.into_iter().filter(|[a, b]| b - a > 40.0) {
            let Some(kerb) = middles.last() else { continue };
            let mut foot = a + 26.0;
            while foot < b - 12.0 {
                let place = (foot, 0.0, kerb * e.at(foot).2);
                self.words += usize::from(self.letters(net, i, e, true, place, &word));
                foot += 85.0;
            }
        }
    }

    /// A highway: whole lines at both ends of the lanes, the right one with the
    /// shoulder behind it, and dashes between.
    fn shoulder(&mut self, e: &Edge, [a, b]: [f64; 2]) {
        const EDGE_M: f64 = 0.15;
        /// From the left kerb to its line.
        const LEFT_M: f64 = 0.45;
        let aside = e.shoulder_at((a + b) / 2.0);
        let n = lanes_each_way(e);
        for k in 1..n {
            let t = f64::from(k) / f64::from(n);
            self.dashes_at(e, [a, b], [2.0 * t - 1.0, -t * aside], false);
        }
        self.strip(e, [a, b], [-1.0, LEFT_M], EDGE_M, false);
        if aside > 1.0 {
            self.strip(e, [a, b], [1.0, -aside], EDGE_M, false);
        }
    }

    /// The line of the bus lane of the avenue: thick, whole along the block and
    /// broken near the corners, where others may cross it.
    fn bus_line(&mut self, e: &Edge, [a, b]: [f64; 2], across: f64) {
        const WIDE_M: f64 = 0.25;
        const BROKEN_M: f64 = 22.0;
        let broken = BROKEN_M.min((b - a) / 3.0);
        let place = [across, 0.0];
        self.strip(e, [a + broken, b - broken], place, WIDE_M, false);
        for from in [a, b - broken] {
            for k in 0..(broken / 2.0) as usize {
                let s = from + k as f64 * 2.0 + 0.5;
                self.strip(e, [s, s + 1.0], place, WIDE_M, false);
            }
        }
    }

    fn dashes(&mut self, e: &Edge, ends: [f64; 2], across: f64, yellow: bool) {
        self.dashes_at(e, ends, [across, 0.0], yellow);
    }

    fn dashes_at(&mut self, e: &Edge, [a, b]: [f64; 2], across: P2, yellow: bool) {
        let n = ((b - a + GAP_M) / (DASH_M + GAP_M)).floor().max(1.0);
        let period = (b - a + GAP_M) / n;
        for k in 0..n as usize {
            let s = a + k as f64 * period;
            self.strip(e, [s, (s + DASH_M).min(b)], across, LINE_M, yellow);
        }
    }

    /// Paint along the street: `across` is a share of the half width plus metres.
    fn strip(&mut self, e: &Edge, [a, b]: [f64; 2], across: [f64; 2], width: f64, yellow: bool) {
        let stations: Vec<f64> = std::iter::once(a)
            .chain(
                e.along
                    .iter()
                    .copied()
                    .filter(|s| *s > a + 0.05 && *s < b - 0.05),
            )
            .chain([b])
            .collect();
        let rim: Vec<[P2; 2]> = stations
            .iter()
            .map(|s| {
                let (p, _, half) = e.at(*s);
                let (n1, n2) = (right(e.at(s - 0.02).1), right(e.at(s + 0.02).1));
                let n = unit(add(n1, n2));
                let miter = 1.0 / dot(n, n1).max(0.6);
                let o = across[0] * half + across[1];
                [-0.5, 0.5].map(|k| add(p, mul(n, miter * (o + k * width))))
            })
            .collect();
        for (w, s) in rim.windows(2).zip(stations.windows(2)) {
            let shape = poly::piece(&[w[0][0], w[1][0], w[1][1], w[0][1]]);
            self.push(e, (s[0] + s[1]) / 2.0, shape, yellow);
        }
    }

    fn push(&mut self, e: &Edge, s: f64, shape: Shape, yellow: bool) {
        let deck = e.bridge && s > e.landing(0) && s < e.length() - e.landing(1);
        let bed = if deck { Bed::Deck } else { Bed::Road };
        self.lay(shape, yellow, bed);
    }

    /// Paint on a raised cycle track.
    pub fn raised(&mut self, shape: Shape, yellow: bool) {
        self.lay(shape, yellow, Bed::Track);
    }

    fn lay(&mut self, shape: Shape, yellow: bool, bed: Bed) {
        self.marks.push(Mark {
            bounds: poly::bounds(&shape),
            shape,
            yellow,
            bed,
        });
    }

    /// Paint that touches a rectangle: `[white, yellow]`.
    pub fn within(&self, cell: &Rect, bed: Bed) -> [Shapes; 2] {
        [false, true].map(|yellow| {
            self.marks
                .iter()
                .filter(|m| m.yellow == yellow && m.bed == bed && m.bounds.overlaps(cell))
                .map(|m| m.shape.clone())
                .collect()
        })
    }
}

/// Lays the paint of one block, lines and what `red` covers, over a road that follows `terrain`.
pub fn paint(
    block: &mut BlockBuilder,
    marks: &[Shapes; 2],
    red: &Shapes,
    road: &Shapes,
    cell: &Rect,
    terrain: &Terrain,
) {
    // The lines go over the red, never the other way round.
    let [white, yellow] = marks;
    let coats = [
        (red, RED_PAINT, RAISE_M * 0.5),
        (white, WHITE_PAINT, RAISE_M),
        (yellow, YELLOW_PAINT, RAISE_M),
    ];
    spread(block, &coats, road, cell, terrain);
}

/// The same for the lines on a raised cycle track.
pub fn paint_track(
    block: &mut BlockBuilder,
    marks: &[Shapes; 2],
    track: &Shapes,
    cell: &Rect,
    terrain: &Terrain,
) {
    let [white, yellow] = marks;
    let raise = KERB_M + RAISE_M;
    let coats = [(white, WHITE_PAINT, raise), (yellow, YELLOW_PAINT, raise)];
    spread(block, &coats, track, cell, terrain);
}

fn spread(
    block: &mut BlockBuilder,
    coats: &[(&Shapes, [u8; 4], f64)],
    bed: &Shapes,
    cell: &Rect,
    terrain: &Terrain,
) {
    for &(shapes, color, raise) in coats {
        if shapes.is_empty() {
            continue;
        }
        drape(&poly::intersect(shapes, bed), cell, CELL_M, |t| {
            block.draw(
                Surface::Marking,
                t.map(|p| Vertex {
                    color,
                    ..vertex(terrain, p, raise)
                }),
            );
        });
    }
}

/// Crossings of one edge, from its start to its end.
fn zebras(net: &Network, osm: &Osm, e: &Edge, signals: [bool; 2]) -> Vec<Zebra> {
    let long = if e.class <= StreetClass::Secondary && !e.link {
        4.0
    } else {
        3.0
    };
    let length = e.length();
    let mapped: Vec<(f64, bool)> = e
        .nodes
        .iter()
        .filter_map(|(id, s)| {
            let n = osm.node(*id)?;
            painted_crossing(n).then(|| (*s, signal(n)))
        })
        .collect();
    let lights: Vec<f64> = e
        .nodes
        .iter()
        .filter(|(id, _)| osm.node(*id).is_some_and(signal))
        .map(|(_, s)| *s)
        .collect();
    let mut used = BTreeMap::new();
    let mut out: Vec<Zebra> = Vec::new();
    let room = |s: f64, out: &[Zebra]| {
        let fits = s - long / 2.0 > e.trim[0] + 0.4 && s + long / 2.0 < length - e.trim[1] - 0.4;
        fits && out.iter().all(|z| (z.at - s).abs() > long + 5.0)
    };
    for (slot, node) in [e.start, e.end].into_iter().enumerate() {
        if net.nodes[node].ends.len() < 3 {
            continue;
        }
        let from_end = |s: f64| if slot == 0 { s } else { length - s };
        let least = e.trim[slot] + 1.0 + long / 2.0;
        let near = mapped
            .iter()
            .enumerate()
            .filter(|(_, (s, _))| from_end(*s) < e.trim[slot] + 14.0)
            .min_by(|a, b| from_end(a.1.0).total_cmp(&from_end(b.1.0)));
        let arriving = if slot == 1 {
            [true, false]
        } else {
            [false, !e.one_way]
        };
        // An edge inside a junction has no arms of its own.
        let inner = length < INNER_M;
        let (d, long) = match near {
            Some((k, (s, _))) => {
                used.insert(k, ());
                (from_end(*s).max(least), long)
            }
            None if signals[slot] && !inner && !e.link => (least + 1.0, long),
            None if signals[slot] && !inner && arriving.contains(&true) => {
                (e.trim[slot] + 2.0, 0.0)
            }
            None => continue,
        };
        let at = from_end(d);
        if room(at, &out) {
            let stops = if inner { [false; 2] } else { arriving };
            out.push(Zebra {
                at,
                long,
                signal: signals[slot],
                slot: Some(slot),
                stops,
            });
        }
    }
    for (k, (s, own)) in mapped.iter().enumerate() {
        if !used.contains_key(&k) && room(*s, &out) && length > 12.0 {
            let signal = *own || lights.iter().any(|l| (l - s).abs() < 15.0);
            out.push(Zebra {
                at: *s,
                long,
                signal,
                slot: None,
                stops: [true, !e.one_way],
            });
        }
    }
    out
}
