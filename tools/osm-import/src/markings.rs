//! Road paint: where crossings, stop lines and lane lines go. The plan also
//! tells the props where traffic stops and which kerb must stay free.

use std::collections::BTreeMap;

use dc_world::{Phase, StreetClass, Surface, Timing};

use crate::geo::{P2, Rect, add, dot, mul, right, unit};
use crate::ground::{drape, vertex};
use crate::mesh::{BlockBuilder, Vertex};
use crate::osm::{Node, Osm};
use crate::poly::{self, Shape, Shapes};
use crate::signals::{self, Site};
use crate::streets::{Edge, Network};
use crate::terrain::{CELL_M, Terrain};

pub const WHITE_PAINT: [u8; 4] = [235, 235, 228, 255];
pub const YELLOW_PAINT: [u8; 4] = [230, 170, 40, 255];
/// Where a cycle lane shares the asphalt.
const RED_PAINT: [u8; 4] = [168, 52, 38, 255];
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

#[derive(Debug)]
struct Mark {
    shape: Shape,
    bounds: Rect,
    yellow: bool,
    deck: bool,
}

#[derive(Debug, Default)]
pub struct Plan {
    marks: Vec<Mark>,
    pub approaches: Vec<Approach>,
    /// Stretches of each edge taken by a crossing and its stop lines.
    pub clear: Vec<Vec<(f64, f64)>>,
    pub zebras: Vec<Crosswalk>,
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
fn groups(net: &Network) -> Vec<usize> {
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

impl Plan {
    pub fn new(net: &Network, osm: &Osm) -> Self {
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
        let mut own = timings.iter().skip(junctions.len());
        for (i, z) in &zebras {
            let e = &net.edges[*i];
            let phase = match z.slot.map(|slot| group[[e.start, e.end][slot]]) {
                _ if !z.signal => None,
                None => own.next().map(|t| (*t, false)),
                Some(g) => by_group.get(&g).map(|t| {
                    let way = first[g].map(|(_, d)| d);
                    let across = way.is_some_and(|w| dot(w, e.at(z.at).1).abs() < 0.707);
                    (*t, across)
                }),
            };
            let phase = phase.map(|(timing, second)| Phase { timing, second });
            plan.zebra(net, *i, e, z, phase);
        }
        for (i, e) in net.edges.iter().enumerate() {
            if e.class == StreetClass::Service {
                continue;
            }
            if !inside_junction(net, e) {
                plan.lanes(i, e);
            }
        }
        plan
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

    fn lanes(&mut self, i: usize, e: &Edge) {
        let lanes = e.lanes.min((e.width() / 2.6) as u32);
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
            let n = if e.one_way { lanes } else { lanes / 2 };
            for k in 1..n {
                let t = f64::from(k) / f64::from(n);
                for side in sides {
                    let at = if e.one_way { 2.0 * t - 1.0 } else { side * t };
                    self.dashes(e, [a, b], at, false);
                }
            }
        }
    }

    fn dashes(&mut self, e: &Edge, [a, b]: [f64; 2], across: f64, yellow: bool) {
        let n = ((b - a + GAP_M) / (DASH_M + GAP_M)).floor().max(1.0);
        let period = (b - a + GAP_M) / n;
        for k in 0..n as usize {
            let s = a + k as f64 * period;
            self.strip(e, [s, (s + DASH_M).min(b)], [across, 0.0], LINE_M, yellow);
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
        self.marks.push(Mark {
            bounds: poly::bounds(&shape),
            shape,
            yellow,
            deck,
        });
    }

    /// Paint that touches a rectangle: `[white, yellow]`.
    pub fn within(&self, cell: &Rect, deck: bool) -> [Shapes; 2] {
        [false, true].map(|yellow| {
            self.marks
                .iter()
                .filter(|m| m.yellow == yellow && m.deck == deck && m.bounds.overlaps(cell))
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
    for (shapes, color, raise) in [
        (red, RED_PAINT, RAISE_M * 0.5),
        (white, WHITE_PAINT, RAISE_M),
        (yellow, YELLOW_PAINT, RAISE_M),
    ] {
        if shapes.is_empty() {
            continue;
        }
        drape(&poly::intersect(shapes, road), cell, CELL_M, |t| {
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
