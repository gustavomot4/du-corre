//! Bridges, viaducts and tunnels: decks with their own height function, joined to
//! the ground where they land.

use std::collections::BTreeMap;

use dc_world::{StreetClass, Surface};

use crate::geo::{P2, Rect, add, dist, lerp, mul, right, sub, unit};
use crate::ground::{KERB_M, along_street, drape, kerbs, ribbon, vertex};
use crate::mesh::{BlockBuilder, Vertex, WHITE, Wall, quad};
use crate::paving::Paving;
use crate::poly::{self, Shapes};
use crate::streets::{Edge, Network};
use crate::terrain::{CELL_M, Terrain};
use crate::trench;

mod tunnels;

/// Road surface to road surface where a bridge crosses a street.
const CLEARANCE_M: f64 = 5.4;
const THICKNESS_M: f64 = 1.0;
const LAP_M: f64 = 0.05;
const RAIL_M: f64 = 0.95;
const RAIL_WIDTH_M: f64 = 0.25;
/// Steepest ramp a deck may use to climb over a street.
const RAMP: f64 = 0.06;
/// A highway keeps its line over whatever it crosses: this much of the ramp for
/// each metre of the bridge. The street below goes down instead.
const HIGHWAY_RAMP: f64 = 1e-4;
/// The ground is open below the deck for this long after a landing.
const MOUTH_M: f64 = 12.0;
/// Ground left under the edge of a deck, below its railing, m.
const RIM_M: f64 = 0.06;
/// Beside the streets that pass below, enough for the kerb, m.
const KEPT_M: f64 = 1.0;
/// Two decks that share a seam are found this far across it, m.
const MOUTH_LAP_M: f64 = 0.05;
/// The railing is cut to size in pieces this long where a ramp leaves, m.
const FORK_M: f64 = 0.5;
/// Two carriageways that touch for this long are one viaduct, m.
const TWIN_M: f64 = 60.0;
/// Between a viaduct and the ramp that has left it, m.
const FORK_ROOM_M: f64 = 0.3;
/// Two decks nearer than this in height cannot pass one below the other, m.
const APART_M: f64 = 3.0;
/// A step smaller than this between two decks is no wall, m.
const LEVEL_M: f64 = 0.5;
/// Nearer than this to the ground a deck is part of the street below, m.
const AT_GRADE_M: f64 = 0.2;
/// Less than this over the ground a deck needs no railing, m.
const WORTH_A_RAIL_M: f64 = 0.6;
/// The railing may stand this far inside the edge of a street, m.
const LANES_IN_M: f64 = 0.15;

/// Bridge edges that touch each other.
#[derive(Debug)]
pub struct Deck {
    edges: Vec<usize>,
    surface: Terrain,
    pub road: Shapes,
    pub walk: Shapes,
    /// Seams with the ground, where there is no railing.
    seams: Vec<Vec<Vec<P2>>>,
    outline: Vec<Vec<Vec<P2>>>,
    /// Where a ramp leaves it, or the viaduct it leaves from: no railing there.
    forks: Shapes,
    pub bounds: Rect,
    /// Carries tracks instead of lanes.
    rail: bool,
    /// Of what lies below the ground, the part with a roof.
    tube: Option<tunnels::Tube>,
}

fn side_strip(e: &Edge) -> f64 {
    if e.class == StreetClass::Trunk || e.link || e.sunk.is_some() {
        0.9
    } else {
        1.8
    }
}

/// The rectangle out to the lines of the height grid.
fn on_grid(r: &Rect) -> Rect {
    let snap = |v: f64, to: fn(f64) -> f64| to(v / CELL_M) * CELL_M;
    Rect {
        min: r.min.map(|v| snap(v, f64::floor)),
        max: r.max.map(|v| snap(v, f64::ceil)),
    }
}

/// The widest strip beside a carriageway up there.
const fn side_most() -> f64 {
    1.8
}

/// What an edge would cover if it went on past one of its ends.
fn beyond(e: &Edge, slot: usize) -> poly::Shape {
    let (p, dir, half) = e.at(if slot == 0 { 0.0 } else { e.length() });
    let reach = half + side_strip(e) + 1.0;
    let out = mul(dir, if slot == 0 { -reach } else { reach });
    let side = mul(right(dir), reach);
    let (a, b) = (add(p, side), sub(p, side));
    poly::piece(&[a, add(a, out), add(b, out), b])
}

fn interpolate(e: &Edge, profile: &[f64], s: f64) -> f64 {
    let i = e
        .along
        .partition_point(|a| *a <= s)
        .clamp(1, profile.len() - 1)
        - 1;
    let t = (s - e.along[i]) / (e.along[i + 1] - e.along[i]).max(1e-9);
    profile[i] + (profile[i + 1] - profile[i]) * t.clamp(0.0, 1.0)
}

/// Bridge edges grouped by shared nodes, lower layers first.
fn components(net: &Network, map: &Rect) -> Vec<Vec<usize>> {
    let mut group: BTreeMap<usize, usize> = net
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e.bridge && e.sunk.is_none() && Rect::around(&e.points).overlaps(map))
        .map(|(i, _)| (i, i))
        .collect();
    let all: Vec<usize> = group.keys().copied().collect();
    let boxes: Vec<Rect> = all
        .iter()
        .map(|i| Rect::around(&net.edges[*i].points).grown(12.0))
        .collect();
    let twins: Vec<[usize; 2]> = (0..all.len())
        .flat_map(|a| (0..a).map(move |b| (a, b)))
        .filter(|(a, b)| boxes[*a].overlaps(&boxes[*b]))
        .map(|(a, b)| [all[a], all[b]])
        .filter(|[a, b]| are_twins(&net.edges[*a], &net.edges[*b]))
        .collect();
    loop {
        let mut changed = false;
        for pair in &twins {
            let low = group[&pair[0]].min(group[&pair[1]]);
            for i in pair {
                changed |= group.insert(*i, low) != Some(low);
            }
        }
        for node in &net.nodes {
            let mine: Vec<usize> = node
                .ends
                .iter()
                .map(|e| e.0)
                .filter(|i| group.contains_key(i))
                .collect();
            let Some(low) = mine.iter().map(|i| group[i]).min() else {
                continue;
            };
            for i in mine {
                if group.insert(i, low) != Some(low) {
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (edge, id) in group {
        out.entry(id).or_default().push(edge);
    }
    let mut out: Vec<Vec<usize>> = out.into_values().collect();
    out.sort_by_key(|c| c.iter().map(|i| net.edges[*i].layer).max());
    out
}

/// The edges of a bridge as they are driven: each goes straight on into the
/// next. A ramp is a course of its own. The most important one comes first.
fn courses(net: &Network, edges: &[usize]) -> Vec<Vec<usize>> {
    let mut group: BTreeMap<usize, usize> = edges.iter().map(|i| (*i, *i)).collect();
    loop {
        let mut changed = false;
        for i in edges {
            for o in net.edges[*i].onward.iter().flatten() {
                let Some(there) = group.get(o).copied() else {
                    continue;
                };
                let low = there.min(group[i]);
                for k in [i, o] {
                    changed |= group.insert(*k, low) != Some(low);
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (edge, id) in group {
        out.entry(id).or_default().push(edge);
    }
    let mut out: Vec<Vec<usize>> = out.into_values().collect();
    let weight = |c: &Vec<usize>| {
        let area = |i: &usize| net.edges[*i].length() * net.edges[*i].width();
        let rank = c.iter().map(|i| net.edges[*i].rank()).min();
        (rank, -c.iter().map(area).sum::<f64>())
    };
    out.sort_by(|a, b| {
        let (a, b) = (weight(a), weight(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    out
}

/// Where along the other edge this point runs beside it, with less than
/// `room` between the two carriageways.
fn side_by_side(e: &Edge, other: &Edge, m: usize, room: f64) -> Option<f64> {
    let (s, d) = other.nearest(e.points[m]);
    let past = s <= 0.01 || s >= other.length() - 0.01;
    (!past && d < e.half[m] + other.at(s).2 + room).then_some(s)
}

/// Room for both railings and a cell of the height grid.
fn parapets(e: &Edge, other: &Edge) -> f64 {
    side_strip(e) + side_strip(other) + CELL_M
}

/// Steepest ramp of a deck where it climbs over a street.
fn ramp(e: &Edge) -> f64 {
    if e.shoulder > 0.0 && !e.link {
        (e.length() * HIGHWAY_RAMP).min(RAMP)
    } else {
        RAMP
    }
}

/// Passes on how far two points of a deck are from the ground and how high they
/// may be, if one knows better than the other.
fn closer(a: usize, b: usize, d: f64, ramp: f64, landing: &mut [f64], allowed: &mut [f64]) -> bool {
    let mut changed = false;
    for (a, b) in [(a, b), (b, a)] {
        if landing[a] + d < landing[b] - 1e-9 {
            landing[b] = landing[a] + d;
            changed = true;
        }
        if allowed[a] < f64::MAX && allowed[a] + d * ramp < allowed[b] - 1e-9 {
            allowed[b] = allowed[a] + d * ramp;
            changed = true;
        }
    }
    changed
}

/// The two carriageways of one viaduct, though they share no node.
fn are_twins(e: &Edge, other: &Edge) -> bool {
    if e.link
        || other.link
        || e.rail != other.rail
        || e.layer != other.layer
        || e.class != other.class
    {
        return false;
    }
    let room = parapets(e, other);
    let beside = (0..e.points.len()).filter(|m| side_by_side(e, other, *m, room).is_some());
    beside.count() as f64 * 8.0 > TWIN_M
}

/// A ramp stays level with the viaduct until there is room for a railing,
/// from where it leaves on. Later it goes its own way, with a wall between them.
/// Twins stay level all along.
fn abreast(
    net: &Network,
    courses: &[Vec<usize>],
    index: &BTreeMap<usize, Vec<usize>>,
) -> Vec<Term> {
    let mut out = Vec::new();
    for (k, course) in courses.iter().enumerate() {
        for i in course {
            let e = &net.edges[*i];
            let last = e.points.len() - 1;
            for o in courses[..k].iter().flatten() {
                let other = &net.edges[*o];
                let twins = are_twins(e, other);
                let room = if twins {
                    parapets(e, other)
                } else {
                    FORK_ROOM_M
                };
                let mut level = |m: usize| {
                    let Some(s) = side_by_side(e, other, m, room) else {
                        return false;
                    };
                    let j = other
                        .along
                        .partition_point(|a| *a <= s)
                        .clamp(1, other.points.len() - 1)
                        - 1;
                    let t = (s - other.along[j]) / (other.along[j + 1] - other.along[j]).max(1e-9);
                    let there = &index[o];
                    let parts = vec![(index[i][m], 1.0), (there[j], t - 1.0), (there[j + 1], -t)];
                    out.push((parts, 0.0, 300.0));
                    true
                };
                if twins {
                    (0..=last).for_each(|m| {
                        level(m);
                    });
                    continue;
                }
                // The edge of the viaduct that leaves the same node, or the next.
                let from = |node: usize| {
                    let mine = |c: &usize| {
                        let c = &net.edges[*c];
                        c.start == node || c.end == node
                    };
                    courses[..k].iter().flatten().any(mine)
                };
                if from(e.start) {
                    let _ = (1..=last).find(|m| !level(*m));
                }
                if from(e.end) {
                    let _ = (0..last).rev().find(|m| !level(*m));
                }
            }
        }
    }
    out
}

/// A wish for `Small`: `(Î£ part Â· unknown âˆ’ target)Â²`, times the weight.
type Term = (Vec<(usize, f64)>, f64, f64);

/// Least squares over a handful of unknowns, by Cholesky.
pub struct Small {
    n: usize,
    a: Vec<f64>,
    b: Vec<f64>,
}

impl Small {
    pub fn new(n: usize) -> Self {
        Self {
            n,
            a: vec![0.0; n * n],
            b: vec![0.0; n],
        }
    }

    pub fn term(&mut self, parts: &[(usize, f64)], target: f64, weight: f64) {
        for (i, ci) in parts {
            self.b[*i] += weight * ci * target;
            for (j, cj) in parts {
                self.a[i * self.n + j] += weight * ci * cj;
            }
        }
    }

    pub fn solve(mut self) -> Vec<f64> {
        let n = self.n;
        // A long bridge only ties each height to its neighbours: nothing stands
        // before the first number of a row, and nothing ever will.
        let first: Vec<usize> = (0..n)
            .map(|i| (0..i).find(|k| self.a[i * n + k] != 0.0).unwrap_or(i))
            .collect();
        for i in 0..n {
            for j in first[i]..i {
                let mut v = self.a[i * n + j];
                for k in first[i].max(first[j])..j {
                    v -= self.a[j * n + k] * self.a[i * n + k];
                }
                self.a[i * n + j] = v / self.a[j * n + j];
            }
            let mut d = self.a[i * n + i];
            for k in first[i]..i {
                d -= self.a[i * n + k] * self.a[i * n + k];
            }
            self.a[i * n + i] = d.max(1e-12).sqrt();
        }
        for i in 0..n {
            for k in first[i]..i {
                self.b[i] -= self.a[i * n + k] * self.b[k];
            }
            self.b[i] /= self.a[i * n + i];
        }
        for i in (0..n).rev() {
            self.b[i] /= self.a[i * n + i];
            let known = self.b[i];
            for k in first[i]..i {
                self.b[k] -= self.a[i * n + k] * known;
            }
        }
        self.b
    }
}

/// The heights along the edges of a deck, before they are known.
struct Unknowns {
    /// For each edge, the numbers of its points: nodes are shared.
    index: BTreeMap<usize, Vec<usize>>,
    places: Vec<P2>,
    /// What holds whatever passes below: the ends on the ground, and no kinks.
    fixed: Vec<Term>,
    /// How far each point is from the ground, and how high it may be.
    landing: Vec<f64>,
    allowed: Vec<f64>,
}

impl Unknowns {
    /// Left alone the deck would lie `rest` above the ground.
    fn new(net: &Network, terrain: &Terrain, edges: &[usize], rest: f64) -> Self {
        // Number the unknowns: nodes are shared, inner points are not.
        let mut nodes: BTreeMap<usize, usize> = BTreeMap::new();
        let mut places: Vec<P2> = Vec::new();
        let mut index: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in edges {
            let e = &net.edges[*i];
            let last = e.points.len() - 1;
            let list = (0..=last)
                .map(|k| {
                    let mut fresh = || {
                        places.push(e.points[k]);
                        places.len() - 1
                    };
                    match k {
                        0 => *nodes.entry(e.start).or_insert_with(fresh),
                        _ if k == last => *nodes.entry(e.end).or_insert_with(fresh),
                        _ => fresh(),
                    }
                })
                .collect();
            index.insert(*i, list);
        }
        let n = places.len();
        // (parts, target, weight) that hold whatever the clearances.
        let mut fixed: Vec<Term> = Vec::new();
        let mut landing = vec![f64::MAX; n];
        let mut allowed = vec![f64::MAX; n];
        for (i, list) in &index {
            let e = &net.edges[*i];
            for k in 0..list.len() {
                fixed.push((
                    vec![(list[k], 1.0)],
                    terrain.height(e.points[k]) + rest,
                    1e-4,
                ));
                for slot in 0..2 {
                    let s = if slot == 0 {
                        e.along[k]
                    } else {
                        e.length() - e.along[k]
                    };
                    if e.landing(slot) > 0.0 && s <= e.landing(slot) + 0.5 {
                        let h = terrain.height(e.points[k]);
                        fixed.push((vec![(list[k], 1.0)], h, 1e4));
                        landing[list[k]] = 0.0;
                        allowed[list[k]] = h;
                    }
                }
            }
            // A bridge hung from a mast passes it at the height it has.
            let hung = crate::stayed::wanted(e)
                .map(|(s, up)| (s, crate::stayed::foot(terrain) + up))
                .or_else(|| {
                    crate::quercia::wanted(e).map(|(s, up)| (s, crate::quercia::foot(terrain) + up))
                });
            if let Some((s, high)) = hung {
                let k = e
                    .along
                    .partition_point(|a| *a <= s)
                    .clamp(1, list.len() - 1)
                    - 1;
                let t = (s - e.along[k]) / (e.along[k + 1] - e.along[k]).max(1e-9);
                let parts = vec![(list[k], 1.0 - t), (list[k + 1], t)];
                fixed.push((parts, high, 1e2));
            }
            for slot in 0..2 {
                for back in [0.0, 1.5] {
                    let s = e.landing(slot) - back;
                    if s <= 0.0 {
                        continue;
                    }
                    let s = if slot == 0 { s } else { e.length() - s };
                    let k = e
                        .along
                        .partition_point(|a| *a <= s)
                        .clamp(1, list.len() - 1)
                        - 1;
                    let t = (s - e.along[k]) / (e.along[k + 1] - e.along[k]).max(1e-9);
                    let parts = vec![(list[k], 1.0 - t), (list[k + 1], t)];
                    fixed.push((parts, terrain.height(e.at(s).0), 1e4));
                }
            }
            for k in 1..list.len() - 1 {
                fixed.push(bend(
                    [list[k - 1], list[k], list[k + 1]],
                    [e.along[k] - e.along[k - 1], e.along[k + 1] - e.along[k]],
                ));
            }
            for (slot, onward) in e.onward.iter().enumerate() {
                let node = [e.start, e.end][slot];
                let inner = |e: &Edge, list: &[usize]| {
                    if e.start == node {
                        list[1]
                    } else {
                        list[list.len() - 2]
                    }
                };
                let Some(o) = onward else { continue };
                if let Some(other) = index.get(o)
                    && o > i
                {
                    let (a, c) = (inner(e, list), inner(&net.edges[*o], other));
                    let b = nodes[&node];
                    fixed.push(bend(
                        [a, b, c],
                        [dist(places[a], places[b]), dist(places[b], places[c])],
                    ));
                } else if !index.contains_key(o) {
                    // Leaves the ground with the slope of the street before it.
                    let before = &net.edges[*o];
                    let s = 6.0f64.min(before.length());
                    let at = if before.start == node {
                        s
                    } else {
                        before.length() - s
                    };
                    let h = terrain.height(before.at(at).0);
                    let (a, b) = (inner(e, list), nodes[&node]);
                    let (parts, _, w) = bend([a, b, b], [dist(places[a], places[b]), s]);
                    // The ground point is known, so it moves to the target.
                    let k = 2.0 / (dist(places[a], places[b]) + s) / s;
                    let mut own: Vec<(usize, f64)> = parts[..1].to_vec();
                    own.push((b, parts[1].1));
                    fixed.push((own, -k * h, w));
                }
            }
        }
        Self {
            index,
            places,
            fixed,
            landing,
            allowed,
        }
    }
}

pub struct Decks {
    pub list: Vec<Deck>,
    /// Streets that still lack clearance over the terrain given.
    pub needs: Vec<trench::Need>,
    of_edge: BTreeMap<usize, usize>,
}

impl Decks {
    /// Profiles over the current terrain. `needs` says where to dig before
    /// calling it again.
    pub fn build(net: &Network, terrain: &Terrain) -> Self {
        let mut out = Self {
            list: Vec::new(),
            needs: Vec::new(),
            of_edge: BTreeMap::new(),
        };
        for edges in tunnels::systems(net, &terrain.bounds()) {
            let profile = tunnels::profile(net, terrain, &edges);
            let first = out.list.len();
            for own in courses(net, &edges) {
                for i in &own {
                    out.of_edge.insert(*i, out.list.len());
                }
                out.hang(
                    Deck::new(net, terrain, own, &profile, &out.list[first..]),
                    first,
                );
            }
            tunnels::cover(net, &mut out.list[first..]);
        }
        for edges in components(net, &terrain.bounds()) {
            let courses = courses(net, &edges);
            let profile = out.profile(net, terrain, &courses);
            let first = out.list.len();
            for own in courses {
                for i in &own {
                    out.of_edge.insert(*i, out.list.len());
                }
                let mut deck = Deck::new(net, terrain, own, &profile, &out.list[first..]);
                deck.make_way(net, terrain);
                out.hang(deck, first);
            }
        }
        out
    }

    /// A deck that branches off those from `first` on, if it touches them.
    fn hang(&mut self, mut deck: Deck, first: usize) {
        for older in &mut self.list[first..] {
            older.open_to(&mut deck);
        }
        self.list.push(deck);
    }

    /// Height of a street at a distance along it, on the ground or on a deck.
    pub fn height(&self, net: &Network, terrain: &Terrain, edge: usize, s: f64) -> f64 {
        let p = net.edges[edge].at(s).0;
        match self.of_edge.get(&edge) {
            Some(d) => self.list[*d].surface.height(p),
            None => terrain.height(p),
        }
    }

    /// Whether a deck passes over the point or within a margin of it.
    pub fn covers(&self, p: P2, margin: f64) -> bool {
        self.list.iter().any(|d| d.near(p, margin))
    }

    /// Heights of the decks that pass over the point or within a margin of it.
    pub fn above(&self, p: P2, margin: f64) -> impl Iterator<Item = f64> + '_ {
        let over = move |d: &&Deck| d.near(p, margin);
        self.list
            .iter()
            .filter(over)
            .map(move |d| d.surface.height(p))
    }

    /// Height of a deck, by its place in the list.
    pub fn top(&self, deck: usize, p: P2) -> f64 {
        self.list[deck].surface.height(p)
    }

    /// Height of the side strip of a bridge, where the point is on it.
    pub fn strip_height(&self, edge: usize, p: P2) -> Option<f64> {
        let own = *self.of_edge.get(&edge)?;
        let deck = &self.list[own];
        if deck.tube.as_ref().is_some_and(|t| t.holds(p)) {
            return None;
        }
        // Twin viaducts may touch: the neighbour's railing is in the way.
        let beside = self
            .list
            .iter()
            .enumerate()
            .any(|(i, d)| i != own && d.near(p, 0.5));
        if beside {
            return None;
        }
        let on = |shapes: &Shapes| {
            shapes
                .iter()
                .any(|s| poly::bounds(s).contains(p) && crate::geo::inside(p, &poly::to_rings(s)))
        };
        // Room for the post between the railing and the kerb.
        let rim = |rings: &[Vec<P2>], least: f64| {
            rings.iter().all(|r| {
                (0..r.len()).all(|k| crate::geo::project(p, r[k], r[(k + 1) % r.len()]).1 > least)
            })
        };
        let roomy = deck.outline.iter().all(|r| rim(r, RAIL_WIDTH_M + 0.21));
        (roomy && on(&deck.walk) && !on(&deck.road)).then(|| deck.surface.height(p) + KERB_M)
    }

    fn profile(
        &mut self,
        net: &Network,
        terrain: &Terrain,
        courses: &[Vec<usize>],
    ) -> BTreeMap<usize, Vec<f64>> {
        let edges: Vec<usize> = courses.iter().flatten().copied().collect();
        let Unknowns {
            index,
            places,
            mut fixed,
            mut landing,
            mut allowed,
        } = Unknowns::new(net, terrain, &edges, 5.0);
        let n = places.len();
        // What is level with something else is as far from the ground as that.
        let ties = abreast(net, courses, &index);
        let level: Vec<(usize, usize, f64)> = ties
            .iter()
            .flat_map(|(parts, ..)| {
                let (own, a, b) = (parts[0].0, parts[1], parts[2]);
                let long = dist(places[a.0], places[b.0]);
                [(own, a.0, -b.1 * long), (own, b.0, -a.1 * long)]
            })
            .collect();
        fixed.extend(ties);
        // How far each point is from the ground, along the deck.
        for _ in 0..n {
            let mut changed = false;
            for (i, list) in &index {
                let e = &net.edges[*i];
                let along =
                    (1..list.len()).map(|k| (list[k - 1], list[k], e.along[k] - e.along[k - 1]));
                for (a, b, d) in along {
                    changed |= closer(a, b, d, ramp(e), &mut landing, &mut allowed);
                }
            }
            for (a, b, d) in &level {
                changed |= closer(*a, *b, *d, RAMP, &mut landing, &mut allowed);
            }
            if !changed {
                break;
            }
        }
        struct Need {
            parts: Vec<(usize, f64)>,
            height: f64,
            weight: f64,
            /// Street below, where along it and the height that would clear it,
            /// however steep.
            crossing: Option<(usize, f64, f64)>,
        }
        let at = |i: usize, s: f64| {
            let (e, list) = (&net.edges[i], &index[&i]);
            let k = e
                .along
                .partition_point(|a| *a <= s)
                .clamp(1, list.len() - 1)
                - 1;
            let t = (s - e.along[k]) / (e.along[k + 1] - e.along[k]).max(1e-9);
            [(list[k], 1.0 - t), (list[k + 1], t)]
        };
        let mut needs: Vec<Need> = Vec::new();
        for (i, list) in &index {
            let e = &net.edges[*i];
            for c in net.crossings_below(*i) {
                let parts = at(*i, c.along);
                if index.contains_key(&c.below) {
                    // Two of the same bridge: only the room between them counts.
                    let below = at(c.below, c.below_along).map(|(k, w)| (k, -w));
                    needs.push(Need {
                        parts: parts.into_iter().chain(below).collect(),
                        height: CLEARANCE_M,
                        weight: 100.0,
                        crossing: None,
                    });
                    continue;
                }
                let ceiling: f64 = parts.iter().map(|(k, w)| allowed[*k].min(1e6) * w).sum();
                let height = self.height(net, terrain, c.below, c.below_along) + CLEARANCE_M;
                needs.push(Need {
                    parts: parts.to_vec(),
                    height: height.min(ceiling),
                    weight: 100.0,
                    crossing: Some((c.below, c.below_along, height)),
                });
            }
            for k in 0..list.len() {
                // Above the terrain everywhere, however little.
                let up = ((landing[list[k]] - 10.0) * 0.05).clamp(0.0, 1.5);
                if up > 0.0 {
                    needs.push(Need {
                        parts: vec![(list[k], 1.0)],
                        height: (terrain.height(e.points[k]) + up).min(allowed[list[k]]),
                        weight: 30.0,
                        crossing: None,
                    });
                }
            }
        }
        let mut heights = vec![0.0; n];
        let mut active = vec![false; needs.len()];
        for _ in 0..30 {
            let mut system = Small::new(n);
            for (parts, target, weight) in &fixed {
                system.term(parts, *target, *weight);
            }
            for (need, _) in needs.iter().zip(&active).filter(|(_, on)| **on) {
                system.term(&need.parts, need.height, need.weight);
            }
            heights = system.solve();
            let mut changed = false;
            for (need, on) in needs.iter().zip(&mut active) {
                let h: f64 = need.parts.iter().map(|(i, w)| heights[*i] * w).sum();
                // One that holds the deck down is a wish no more.
                let wanted = h < need.height - if *on { 0.0 } else { 0.05 };
                changed |= wanted != *on;
                *on = wanted;
            }
            if !changed {
                break;
            }
        }
        for need in &needs {
            let h: f64 = need.parts.iter().map(|(i, w)| heights[*i] * w).sum();
            if let Some((street, along, clear)) = need.crossing
                && h < clear - 0.1
                && !net.edges[street].bridge
                && terrain.bounds().contains(net.edges[street].at(along).0)
            {
                self.needs.push(trench::Need {
                    street,
                    along,
                    floor: h - CLEARANCE_M,
                });
            }
        }
        index
            .into_iter()
            .map(|(i, list)| (i, list.iter().map(|k| heights[*k]).collect()))
            .collect()
    }

    /// Ground that must not exist: right after a landing it would touch the
    /// underside of the deck.
    pub fn mouths(&self, net: &Network, terrain: &Terrain) -> Shapes {
        let mut out = Shapes::new();
        for i in self.of_edge.keys() {
            let mut cut = |e: &Edge, slot: usize, from: f64, to: f64| {
                let (a, b) = if slot == 0 {
                    (from, to)
                } else {
                    (e.length() - to, e.length() - from)
                };
                if b > a {
                    ribbon(e, a, b, side_strip(e) - 0.05, &mut out);
                }
            };
            let e = &net.edges[*i];
            for slot in 0..2 {
                let l = e.landing(slot);
                if l > 0.0 {
                    let to = (l + MOUTH_M).min(e.length() - e.landing(1 - slot));
                    cut(e, slot, l, to);
                    // Many a bridge begins with a short piece of its own.
                    let onward = e.onward[1 - slot].map(|o| &net.edges[o]);
                    if let Some(o) = onward.filter(|o| o.bridge) {
                        let shared = [e.end, e.start][slot];
                        let there = usize::from(o.start != shared);
                        cut(o, there, 0.0, (l + MOUTH_M - e.length()).min(o.length()));
                    }
                }
            }
        }
        // Whatever passes below keeps its ground.
        let mut streets = Shapes::new();
        for e in net.edges.iter().filter(|e| !e.bridge) {
            ribbon(e, 0.0, e.length(), KEPT_M, &mut streets);
        }
        for i in self.of_edge.keys() {
            let e = &net.edges[*i];
            for slot in 0..2 {
                let l = e.landing(slot);
                if l > 0.0 {
                    let (a, b) = if slot == 0 {
                        (0.0, l)
                    } else {
                        (e.length() - l, e.length())
                    };
                    ribbon(e, a, b, 3.0, &mut streets);
                }
            }
        }
        // And so does what lies clear of the underside, where the bridge is short.
        let decks = || self.list.iter().filter(|d| d.tube.is_none());
        streets.extend(decks().flat_map(|d| d.clear(&out, terrain)));
        let open = poly::subtract(&poly::union(&out), &poly::union(&streets));
        let through: Vec<Shapes> = self.list.iter().map(|d| d.pierced(terrain)).collect();
        poly::join(&open, &through.into_iter().flatten().collect())
    }

    /// Keeps the ground below every deck, away from the streets.
    pub fn press(&self, net: &Network, terrain: &mut Terrain) {
        for (i, d) in &self.of_edge {
            let e = &net.edges[*i];
            let deck = &self.list[*d];
            if deck.tube.is_some() {
                continue;
            }
            for w in 0..e.points.len() - 1 {
                let r = Rect::around(&e.points[w..=w + 1]).grown(e.half[w] + 6.0);
                for (a, b) in terrain.nodes_in(&r).collect::<Vec<_>>() {
                    let p = terrain.node(a, b);
                    let (s, off) = e.nearest(p);
                    let landed =
                        |slot: usize, s: f64| e.landing(slot) > 0.0 && s < e.landing(slot) + 7.0;
                    if off > e.at(s).2 + side_strip(e) + 3.0
                        || landed(0, s)
                        || landed(1, e.length() - s)
                        || net.on_carriageway(p, 6.0, false)
                    {
                        continue;
                    }
                    let k = b * terrain.nx + a;
                    let limit = deck.surface.height(p) - THICKNESS_M - 0.4;
                    terrain.heights[k] = terrain.heights[k].min(limit);
                }
            }
        }
    }

    /// Everything a deck occupies in the plan.
    pub fn footprint(&self) -> Shapes {
        let mut all = Shapes::new();
        for d in &self.list {
            all.extend(d.in_the_open(&d.road));
            all.extend(d.in_the_open(&d.walk));
        }
        poly::union(&all)
    }
}

/// Second difference of a height over uneven spacing, as a wish to be zero.
pub fn bend(at: [usize; 3], d: [f64; 2]) -> Term {
    let (d0, d1) = (d[0].max(0.5), d[1].max(0.5));
    let k = 2.0 / (d0 + d1);
    let parts = vec![(at[0], k / d0), (at[1], -k / d0 - k / d1), (at[2], k / d1)];
    (parts, 0.0, 2e3 * (d0 + d1) / 2.0)
}

impl Deck {
    fn new(
        net: &Network,
        terrain: &Terrain,
        edges: Vec<usize>,
        profile: &BTreeMap<usize, Vec<f64>>,
        older: &[Self],
    ) -> Self {
        let mut bounds = Rect::EMPTY;
        let (mut road, mut wide, mut seam) = (Shapes::new(), Shapes::new(), Shapes::new());
        for i in &edges {
            let e = &net.edges[*i];
            for p in &e.points {
                bounds.grow_to(*p);
            }
            // A finger's width over the ground, so that no probe falls between.
            let lap = |slot: usize| (e.landing(slot) - LAP_M).max(0.0);
            let (a, b) = (lap(0), e.length() - lap(1));
            if b > a {
                ribbon(e, a, b, 0.0, &mut road);
                ribbon(e, a, b, side_strip(e), &mut wide);
            }
            for (slot, (from, to)) in [(0.0, a), (b, e.length())].into_iter().enumerate() {
                if e.landing(slot) > 0.0 {
                    ribbon(e, from, to, side_strip(e) + 1.0, &mut seam);
                }
            }
        }
        // Bends between two edges of the same bridge, up in the air: where they
        // meet a street of the ground, the ground makes the bend.
        for i in &edges {
            let e = &net.edges[*i];
            for (slot, onward) in e.onward.iter().enumerate() {
                if e.landing(slot) == 0.0 && onward.is_some_and(|o| edges.contains(&o)) {
                    let (p, h) = if slot == 0 {
                        (e.points[0], e.half[0])
                    } else {
                        (e.points[e.points.len() - 1], e.half[e.half.len() - 1])
                    };
                    let disc = |r: f64| {
                        let ring: Vec<P2> = (0..32)
                            .map(|k| {
                                let (s, c) =
                                    (f64::from(k) * std::f64::consts::TAU / 32.0).sin_cos();
                                [p[0] + r * c, p[1] + r * s]
                            })
                            .collect();
                        poly::piece(&ring)
                    };
                    road.push(disc(h));
                    wide.push(disc(h + side_strip(e)));
                }
            }
        }
        // Landings of this very bridge are ground; the deck starts after them.
        let landed = {
            let mut l = Shapes::new();
            for i in &edges {
                let e = &net.edges[*i];
                if e.landing(0) > 0.0 {
                    ribbon(e, 0.0, e.landing(0) - LAP_M, side_strip(e) + 1.0, &mut l);
                }
                if e.landing(1) > 0.0 {
                    ribbon(
                        e,
                        e.length() - e.landing(1) + LAP_M,
                        e.length(),
                        side_strip(e) + 1.0,
                        &mut l,
                    );
                }
                // Nor does a bend just before the end reach past it.
                for slot in (0..2).filter(|slot| e.landing(*slot) > 0.0) {
                    l.push(beyond(e, slot));
                }
            }
            poly::union(&l)
        };
        // Whatever ends the deck is a seam, a neighbour's landing too.
        let seams = poly::join(&poly::union(&seam), &landed);
        let road = poly::simplify(&poly::close(&poly::union(&road), 1.5), 0.03);
        let road = poly::subtract(&road, &landed);
        let wide = poly::subtract(&poly::close(&poly::union(&wide), 1.0), &landed);
        // As if it stood alone: the heights of its edges, smoothly from one to
        // the next.
        let own = |p: P2| {
            let (mut sum, mut total) = (0.0, 0.0);
            for i in &edges {
                let e = &net.edges[*i];
                let (s, d) = e.nearest(p);
                let reach = e.at(s).2 + side_strip(e) + 8.0;
                let w = (1.0 - d / reach).max(1e-4).powi(2);
                sum += w * interpolate(e, &profile[i], s);
                total += w;
            }
            sum / total
        };
        // What it shares with the viaduct it hangs from belongs to that one,
        // unless it passes below.
        let mut taken = Shapes::new();
        let beside: Vec<&Self> = older
            .iter()
            .filter(|d| d.bounds.overlaps(&bounds))
            .collect();
        for d in &beside {
            let both = poly::intersect(&poly::join(&d.road, &d.walk), &wide);
            let (mut pieces, mut apart) = (Vec::new(), false);
            drape(&both, &on_grid(&bounds.grown(12.0)), CELL_M, |t| {
                let c = lerp(lerp(t[0], t[1], 0.5), t[2], 1.0 / 3.0);
                if (d.surface.height(c) - own(c)).abs() < APART_M {
                    pieces.push(poly::piece(&t));
                } else {
                    apart = true;
                }
            });
            if apart {
                taken.extend(
                    pieces
                        .into_iter()
                        .flat_map(|p| poly::offset(&vec![p], 0.01)),
                );
            } else {
                // Two tracks of one viaduct, side by side for kilometres.
                taken.extend(poly::offset(&both, 0.01));
            }
        }
        // A little of it stays below the seam, or one could look through.
        let taken = poly::offset(&poly::union(&taken), -LAP_M);
        let (road, wide) = if taken.is_empty() {
            (road, wide)
        } else {
            let wide = poly::subtract(&wide, &taken);
            // That little is all that is left of its sides where it lies wholly
            // in the other: a railing would stand there across the carriageway.
            let body = poly::offset(&poly::offset(&wide, -LAP_M), 4.0 * LAP_M);
            let rest = poly::subtract(&road, &taken);
            (poly::intersect(&rest, &body), poly::intersect(&wide, &body))
        };
        let walk = poly::subtract(&wide, &road);
        let outline = poly::join(&road, &walk)
            .iter()
            .map(poly::to_rings)
            .collect();
        let grid = bounds.grown(12.0);
        // A long viaduct is a line across an almost empty square.
        const FAR_M: f64 = 48.0;
        let cell = |p: P2| p.map(|v| (v / FAR_M).floor() as i64);
        let mut around = std::collections::BTreeSet::new();
        for i in &edges {
            let e = &net.edges[*i];
            for w in e.points.windows(2) {
                let steps = (dist(w[0], w[1]) / 8.0).ceil().max(1.0) as usize;
                for k in 0..=steps {
                    let [x, z] = cell(lerp(w[0], w[1], k as f64 / steps as f64));
                    around.extend((-1..=1).flat_map(|i| (-1..=1).map(move |j| [x + i, z + j])));
                }
            }
        }
        let surface = Terrain::sample(&grid, |p| {
            if !around.contains(&cell(p)) {
                return terrain.height(p);
            }
            let mut from_ground = f64::MAX;
            for i in &edges {
                let e = &net.edges[*i];
                let (s, d) = e.nearest(p);
                if d < e.at(s).2 + side_strip(e) + 8.0 {
                    for slot in 0..2 {
                        let s = if slot == 0 { s } else { e.length() - s };
                        if e.landing(slot) > 0.0 {
                            from_ground = from_ground.min(s - e.landing(slot));
                        }
                    }
                }
            }
            // The triangles on the seam must be the ground's own. After them a
            // small difference, such as a tilt, fades out along the deck.
            let deck = own(p);
            let on_landing = |q: P2| {
                edges.iter().any(|i| {
                    let e = &net.edges[*i];
                    let (s, d) = e.nearest(q);
                    // An end without a landing goes on up in the air.
                    let landed =
                        |slot: usize, s: f64| e.landing(slot) > 0.0 && s < e.landing(slot) + 0.2;
                    (landed(0, s) || landed(1, e.length() - s))
                        && d < e.at(s).2 + side_strip(e) + 0.2
                })
            };
            if from_ground < 6.0 && trench::supports(p, &on_landing) {
                return terrain.height(p);
            }
            let near = beside
                .iter()
                .filter(|d| d.near(p, 8.0))
                .map(|d| (d.gap(p), d.surface.height(p)));
            if let Some((gap, top)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) {
                // The same for the seam with the viaduct.
                let t = ((gap - CELL_M * std::f64::consts::SQRT_2) / 6.0).clamp(0.0, 1.0);
                let apart = (((top - deck).abs() - 0.6) / 0.6).clamp(0.0, 1.0);
                if apart < 1.0 {
                    return top + t.max(apart) * (deck - top);
                }
            }
            let t = ((from_ground - 2.0) / 12.0).clamp(0.0, 1.0);
            let fade = 1.0 - t * t * (3.0 - 2.0 * t);
            if fade > 0.0 {
                deck + fade * (terrain.height(p) - deck).clamp(-0.25, 0.25)
            } else {
                deck
            }
        });
        Self {
            rail: edges.iter().any(|i| net.edges[*i].rail),
            edges,
            surface,
            road,
            walk,
            outline,
            seams: seams.iter().map(poly::to_rings).collect(),
            forks: Shapes::new(),
            bounds: bounds.grown(12.0),
            tube: None,
        }
    }

    /// How far a point is from the deck; nothing when it is on it.
    fn gap(&self, p: P2) -> f64 {
        if self.outline.iter().any(|r| crate::geo::inside(p, r)) {
            return 0.0;
        }
        let rings = self.outline.iter().flatten();
        let sides = rings.flat_map(|r| (0..r.len()).map(|k| (r[k], r[(k + 1) % r.len()])));
        sides
            .map(|(a, b)| crate::geo::project(p, a, b).1)
            .fold(f64::MAX, f64::min)
    }

    /// Lets a ramp in: its carriageway goes on into this one.
    fn open_to(&mut self, ramp: &mut Self) {
        if !self.bounds.overlaps(&ramp.bounds) {
            return;
        }
        let mouth = poly::intersect(&poly::offset(&ramp.road, MOUTH_LAP_M), &self.walk);
        if mouth.is_empty() {
            return;
        }
        // Across the strip and its railing, where the two are at one height.
        let reach = 2.0 * side_most();
        let strip = poly::intersect(&poly::offset(&ramp.road, reach), &self.walk);
        let mut through = Shapes::new();
        let mut shut = Shapes::new();
        drape(&strip, &on_grid(&self.bounds), CELL_M, |t| {
            let c = lerp(lerp(t[0], t[1], 0.5), t[2], 1.0 / 3.0);
            let level = (self.surface.height(c) - ramp.surface.height(c)).abs() < LEVEL_M;
            (if level { &mut through } else { &mut shut }).push(poly::piece(&t));
        });
        if through.is_empty() {
            return;
        }
        let through = poly::simplify(&poly::union(&through), 0.01);
        let shut = poly::offset(&poly::union(&shut), 0.1);
        self.road = poly::join(&self.road, &through);
        self.walk = poly::subtract(&self.walk, &through);
        self.forks = poly::join(
            &self.forks,
            &poly::subtract(&poly::offset(&ramp.road, 0.1), &shut),
        );
        ramp.forks = poly::join(&ramp.forks, &poly::offset(&through, 0.2));
    }

    /// Where a ramp leaves a street on the ground, its strip and its railing begin
    /// after the lanes that go on. The railing only comes where one could fall.
    fn make_way(&mut self, net: &Network, terrain: &Terrain) {
        if self.rail || self.walk.is_empty() {
            return;
        }
        let mut lanes = Shapes::new();
        for (i, e) in net.edges.iter().enumerate() {
            let own = e.bridge || e.rail || e.sunk.is_some() || self.edges.contains(&i);
            if own || !Rect::around(&e.points).grown(12.0).overlaps(&self.bounds) {
                continue;
            }
            let n = (e.length() / 2.0).ceil().max(1.0) as usize;
            for k in 0..n {
                let [a, b] = [k, k + 1].map(|k| e.at(e.length() * k as f64 / n as f64));
                let side = |(p, dir, half): (P2, P2, f64), way: f64| {
                    add(p, mul(right(dir), way * (half - LANES_IN_M).max(0.1)))
                };
                lanes.push(poly::piece(&[
                    side(a, -1.0),
                    side(b, -1.0),
                    side(b, 1.0),
                    side(a, 1.0),
                ]));
            }
        }
        let near_ground = |shapes: &Shapes, most: f64| {
            let mut found = Shapes::new();
            drape(shapes, &on_grid(&self.bounds), CELL_M, |t| {
                let c = lerp(lerp(t[0], t[1], 0.5), t[2], 1.0 / 3.0);
                if (self.surface.height(c) - terrain.height(c)).abs() < most {
                    found.push(poly::piece(&t));
                }
            });
            found
        };
        let strip = poly::intersect(&poly::union(&lanes), &self.walk);
        let through = near_ground(&strip, AT_GRADE_M);
        let low = poly::union(&near_ground(&self.walk, WORTH_A_RAIL_M));
        self.forks = poly::join(&self.forks, &low);
        if through.is_empty() {
            return;
        }
        let through = poly::simplify(&poly::union(&through), 0.01);
        self.walk = poly::subtract(&self.walk, &through);
        self.outline = poly::join(&self.road, &self.walk)
            .iter()
            .map(poly::to_rings)
            .collect();
        self.forks = poly::join(&self.forks, &poly::offset(&through, 0.2));
    }

    /// Where the ground, or a pavement on it, would come up through the deck.
    fn pierced(&self, terrain: &Terrain) -> Shapes {
        let whole = self.in_the_open(&poly::join(&self.road, &self.walk));
        let inner = poly::offset(&whole, -RIM_M);
        self.parts(&inner, |p| {
            terrain.height(p) + KERB_M + LAP_M - self.surface.height(p)
        })
    }

    /// Of these mouths, the ground that stays below the underside.
    fn clear(&self, mouths: &Shapes, terrain: &Terrain) -> Shapes {
        let near: Shapes = mouths
            .iter()
            .filter(|m| poly::bounds(m).overlaps(&self.bounds))
            .cloned()
            .collect();
        let whole = self.in_the_open(&poly::join(&self.road, &self.walk));
        let below = poly::intersect(&poly::union(&near), &whole);
        self.parts(&below, |p| {
            self.surface.height(p) - THICKNESS_M - LAP_M - terrain.height(p)
        })
    }

    /// The part of a shape where something above zero is, straight between the
    /// lines of the height grid.
    fn parts(&self, shape: &Shapes, over: impl Fn(P2) -> f64) -> Shapes {
        let grid = on_grid(&self.bounds);
        let mut out = Shapes::new();
        // Both surfaces are flat inside a piece, so the border is a straight cut.
        drape(shape, &grid, CELL_M, |t| {
            let over = t.map(&over);
            if over.iter().all(|r| *r <= 0.0) {
                return;
            }
            let mut ring: Vec<P2> = Vec::new();
            for i in 0..3 {
                let j = (i + 1) % 3;
                if over[i] > 0.0 {
                    ring.push(t[i]);
                }
                if (over[i] > 0.0) != (over[j] > 0.0) {
                    ring.push(lerp(t[i], t[j], over[i] / (over[i] - over[j])));
                }
            }
            out.push(poly::piece(&ring));
        });
        poly::union(&out)
    }

    pub fn near(&self, p: P2, margin: f64) -> bool {
        self.bounds.contains(p)
            && self.outline.iter().any(|rings| {
                crate::geo::inside(p, rings)
                    || rings.iter().any(|r| {
                        (0..r.len())
                            .any(|k| crate::geo::project(p, r[k], r[(k + 1) % r.len()]).1 < margin)
                    })
            })
    }

    fn on_seam(&self, p: P2) -> bool {
        self.forks.iter().any(|s| {
            poly::bounds(s).grown(0.12).contains(p) && {
                let rings = poly::to_rings(s);
                crate::geo::inside(p, &rings)
                    || rings.iter().any(|r| {
                        (0..r.len())
                            .any(|k| crate::geo::project(p, r[k], r[(k + 1) % r.len()]).1 < 0.12)
                    })
            }
        }) || self.on_landing(p)
    }

    /// Where the deck meets the ground.
    fn on_landing(&self, p: P2) -> bool {
        self.seams.iter().any(|rings| {
            crate::geo::inside(p, rings)
                || rings.iter().any(|r| {
                    (0..r.len())
                        .any(|k| crate::geo::project(p, r[k], r[(k + 1) % r.len()]).1 < 0.12)
                })
        })
    }

    /// The part of the deck inside one block.
    pub fn emit(
        &self,
        net: &Network,
        paving: &Paving,
        block: &mut BlockBuilder,
        cell: &Rect,
        terrain: &Terrain,
        detail: bool,
    ) {
        if !self.bounds.overlaps(cell) {
            return;
        }
        if let Some(tube) = &self.tube {
            self.emit_sunk(tube, paving, block, cell, terrain, detail);
            return;
        }
        let clip = poly::rect(cell);
        let (road, walk) = (
            poly::intersect(&self.road, &clip),
            poly::intersect(&self.walk, &clip),
        );
        let coarse = |s: Shapes| if detail { s } else { poly::simplify(&s, 0.4) };
        let (road, walk) = (coarse(road), coarse(walk));
        let step = if detail { CELL_M } else { 32.0 };
        let put = |block: &mut BlockBuilder, surface: Surface, solid: Surface, t: [Vertex; 3]| {
            if detail {
                block.both(surface, solid, t);
            } else {
                block.draw(surface, t);
            }
        };
        for (surface, shapes, raise) in [
            (
                Surface::Asphalt,
                &road,
                if self.rail { KERB_M } else { 0.0 },
            ),
            (Surface::Sidewalk, &walk, KERB_M),
        ] {
            drape(shapes, cell, step, |t| {
                let (surface, laid) = if self.rail {
                    (Surface::Concrete, t.map(|p| (p, WHITE)))
                } else if surface == Surface::Asphalt {
                    (surface, paving.road(t, true))
                } else {
                    (surface, paving.walk(t, None, true))
                };
                let corner = |k: usize| Vertex {
                    uv: laid[k].0,
                    color: laid[k].1,
                    ..vertex(&self.surface, t[k], raise)
                };
                let solid = if self.rail { Surface::Lot } else { surface };
                put(block, surface, solid, [corner(0), corner(1), corner(2)]);
                let below = t.map(|p| Vertex {
                    normal: [0.0, -1.0, 0.0],
                    ..vertex(&self.surface, p, -THICKNESS_M)
                });
                block.draw(Surface::Concrete, below);
            });
        }
        if detail && !self.rail {
            kerbs(&self.in_pieces(&road), cell, &self.surface, true, |wall| {
                // The road of the landing goes on; a kerb there would be a step.
                if !self.on_seam(lerp(wall.a, wall.b, 0.5)) {
                    for t in along_street(wall, paving, true).triangles() {
                        block.both(Surface::Kerb, Surface::Sidewalk, t);
                    }
                }
            });
        }
        let outline = poly::join(&road, &walk);
        let outline = if detail {
            outline
        } else {
            poly::simplify(&outline, 0.4)
        };
        let outline = if detail {
            self.in_pieces(&outline)
        } else {
            outline
        };
        kerbs(&outline, cell, &self.surface, detail, |edge| {
            let middle = lerp(edge.a, edge.b, 0.5);
            let inward = edge.normal;
            let outward = [-inward[0], -inward[1]];
            let open = !self.on_seam(middle);
            // Low decks stand on a wall, high ones show a beam.
            let bottom = |p: P2, h: f64| {
                let ground = terrain.height(p);
                if h - ground < 3.5 {
                    ground.min(h - THICKNESS_M) - 0.6
                } else {
                    h - THICKNESS_M
                }
            };
            let rail = if open { RAIL_M } else { 0.0 };
            let top = edge.bottom.map(|h| h + KERB_M + rail);
            let side = Wall {
                bottom: [
                    bottom(edge.a, edge.bottom[0]),
                    bottom(edge.b, edge.bottom[1]),
                ],
                top: if open { top } else { edge.bottom },
                normal: outward,
                v0: edge.bottom,
                ..edge
            };
            for t in side.triangles() {
                put(block, Surface::Concrete, Surface::Concrete, t);
            }
            if !open || !detail {
                return;
            }
            let shift = |p: P2| {
                [
                    p[0] + inward[0] * RAIL_WIDTH_M,
                    p[1] + inward[1] * RAIL_WIDTH_M,
                ]
            };
            let (ia, ib) = (shift(edge.a), shift(edge.b));
            let inner = Wall {
                a: ia,
                b: ib,
                bottom: edge.bottom,
                top,
                normal: inward,
                u: edge.u,
                v0: edge.bottom,
                color: WHITE,
            };
            for t in inner.triangles() {
                block.both(Surface::Concrete, Surface::Concrete, t);
            }
            let cap = |p: P2, y: f64| Vertex {
                at: [p[0], y, p[1]],
                normal: [0.0, 1.0, 0.0],
                uv: p,
                color: WHITE,
            };
            for t in quad([
                cap(edge.a, top[0]),
                cap(edge.b, top[1]),
                cap(ib, top[1]),
                cap(ia, top[0]),
            ]) {
                block.both(Surface::Concrete, Surface::Concrete, t);
            }
        });
        if detail {
            self.pillars(net, block, cell, terrain);
        }
    }

    /// The same outline with more corners near a fork, where the railing ends in
    /// the middle of a side.
    fn in_pieces(&self, shapes: &Shapes) -> Shapes {
        if self.forks.is_empty() {
            return shapes.clone();
        }
        let forks: Vec<Rect> = self
            .forks
            .iter()
            .map(|s| poly::bounds(s).grown(1.0))
            .collect();
        let cut = |ring: &Vec<poly::Pt>| {
            let mut out = Vec::new();
            for k in 0..ring.len() {
                let (a, b) = (poly::p2(ring[k]), poly::p2(ring[(k + 1) % ring.len()]));
                out.push(ring[k]);
                let side = Rect::around(&[a, b]);
                if forks.iter().any(|f| f.overlaps(&side)) {
                    let n = (dist(a, b) / FORK_M).ceil().max(1.0) as usize;
                    out.extend((1..n).map(|i| poly::pt(lerp(a, b, i as f64 / n as f64))));
                }
            }
            out
        };
        let shape = |s: &poly::Shape| s.iter().map(cut).collect();
        shapes.iter().map(shape).collect()
    }

    /// Road paint on the part of the deck inside one block.
    pub fn paint(&self, block: &mut BlockBuilder, marks: &[Shapes; 2], cell: &Rect) {
        if !self.rail && self.bounds.overlaps(cell) && marks.iter().any(|m| !m.is_empty()) {
            let road = poly::intersect(&self.road, &poly::rect(cell));
            let red = Shapes::new();
            crate::markings::paint(block, marks, &red, &road, cell, &self.surface);
        }
    }

    fn pillars(&self, net: &Network, block: &mut BlockBuilder, cell: &Rect, terrain: &Terrain) {
        const EVERY: f64 = 26.0;
        for i in &self.edges {
            let e = &net.edges[*i];
            let mut s = EVERY / 2.0;
            while s < e.length() {
                let (p, d, half) = e.at(s);
                s += EVERY;
                let foot = terrain.height(p);
                let top = self.surface.height(p) - THICKNESS_M;
                let lower_deck = net.near(p, 3.0).into_iter().any(|j| {
                    let o = &net.edges[j];
                    o.bridge && o.layer < e.layer && o.nearest(p).1 < o.half[0] + 3.0
                });
                if !cell.contains(p)
                    || top - foot < 3.0
                    || lower_deck
                    || crate::stayed::hangs(e, p)
                    || crate::quercia::hangs(e, p)
                    || net.on_carriageway(p, half * 0.3 + 1.0, false)
                {
                    continue;
                }
                let n = right(d);
                let (w, l) = ((half * 0.3).max(0.6), 0.5);
                let corner =
                    |a: f64, b: f64| [p[0] + n[0] * a + d[0] * b, p[1] + n[1] * a + d[1] * b];
                let ring = [corner(w, l), corner(-w, l), corner(-w, -l), corner(w, -l)];
                for k in 0..4 {
                    let (a, b) = (ring[k], ring[(k + 1) % 4]);
                    let out = unit(sub(lerp(a, b, 0.5), p));
                    let wall = Wall {
                        a,
                        b,
                        bottom: [foot - 0.5; 2],
                        top: [top; 2],
                        normal: out,
                        u: [0.0, dist(a, b)],
                        v0: [foot; 2],
                        color: WHITE,
                    };
                    for t in wall.triangles() {
                        block.both(Surface::Concrete, Surface::Concrete, t);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::sketch;

    /// A bridge that ends at the kerb of the avenue below takes the few metres
    /// of street that follow. The joint between the two is not a landing.
    #[test]
    fn a_deck_does_not_dip_where_two_pieces_of_a_bridge_meet() {
        let net = sketch(&[
            ("highway=primary lanes=2", &[[-90.0, 0.0], [90.0, 0.0]]),
            (
                "highway=tertiary bridge=yes layer=1",
                &[[0.0, -60.0], [0.0, 8.0]],
            ),
            ("highway=tertiary", &[[0.0, -90.0], [0.0, -60.0]]),
            ("highway=tertiary", &[[0.0, 8.0], [0.0, 14.0]]),
            (
                "highway=tertiary",
                &[[-90.0, 14.0], [0.0, 14.0], [90.0, 14.0]],
            ),
        ]);
        let pieces: Vec<&Edge> = net.edges.iter().filter(|e| e.bridge).collect();
        assert_eq!(pieces.len(), 2);
        let map = Rect::around(&[[-90.0, -90.0], [90.0, 90.0]]);
        let ground = |p: P2| if p[1].abs() < 10.0 { -6.0 } else { 0.0 };
        let decks = Decks::build(&net, &Terrain::sample(&map, ground));
        for k in 0..12 {
            let p = [0.0, f64::from(k)];
            let top = decks.above(p, 0.0).fold(f64::MIN, f64::max);
            assert!(top > -0.7, "{top} at {p:?}");
        }
    }

    /// A viaduct of two carriageways over a street, with a ramp that comes down
    /// beside the first of them.
    fn viaduct() -> (Network, Decks) {
        let trunk = "highway=trunk lanes=3 oneway=yes";
        let up = "highway=trunk lanes=3 oneway=yes bridge=yes layer=1";
        let net = sketch(&[
            (trunk, &[[-380.0, 0.0], [-300.0, 0.0]]),
            (up, &[[-300.0, 0.0], [-120.0, 0.0], [300.0, 0.0]]),
            (trunk, &[[300.0, 0.0], [380.0, 0.0]]),
            (trunk, &[[380.0, -13.0], [280.0, -13.0]]),
            (up, &[[280.0, -13.0], [-280.0, -13.0]]),
            (trunk, &[[-280.0, -13.0], [-380.0, -13.0]]),
            (
                "highway=trunk_link lanes=1 oneway=yes bridge=yes layer=1",
                &[[-120.0, 0.0], [-60.0, 9.0], [60.0, 30.0]],
            ),
            (
                "highway=residential",
                &[[60.0, 30.0], [90.0, 36.0], [120.0, 60.0]],
            ),
            (
                "highway=primary lanes=2",
                &[[-150.0, -90.0], [-150.0, 90.0]],
            ),
            ("highway=primary lanes=2", &[[150.0, -90.0], [150.0, 25.0]]),
        ]);
        let map = Rect::around(&[[-380.0, -90.0], [380.0, 90.0]]);
        let decks = Decks::build(&net, &Terrain::sample(&map, |_| 0.0));
        (net, decks)
    }

    fn top(decks: &Decks, p: P2) -> f64 {
        decks.above(p, 0.0).fold(f64::MIN, f64::max)
    }

    #[test]
    fn a_viaduct_climbs_gently_and_its_two_sides_stay_level() {
        let (_, decks) = viaduct();
        let line: Vec<f64> = (-285..=285)
            .map(|x| top(&decks, [f64::from(x), 0.0]))
            .collect();
        for w in line.windows(9) {
            assert!((w[8] - w[0]).abs() / 8.0 < RAMP + 0.02, "{} {}", w[0], w[8]);
        }
        for x in [-150, 150] {
            assert!(line[(x + 285) as usize] > CLEARANCE_M - 0.4);
        }
        for x in (-250..=250).step_by(10) {
            let [a, b] = [0.0, -13.0].map(|z| top(&decks, [f64::from(x), z]));
            assert!((a - b).abs() < 0.3, "{a} and {b} at {x}");
        }
    }

    #[test]
    fn a_ramp_leaves_a_viaduct_level_and_comes_down_by_itself() {
        let (net, decks) = viaduct();
        let i = net.edges.iter().position(|e| e.link).unwrap_or(0);
        let ramp = &net.edges[i];
        let heights: Vec<f64> = (0..ramp.length() as usize)
            .map(|s| top(&decks, ramp.at(s as f64 + 0.5).0))
            .take_while(|h| *h > f64::MIN)
            .collect();
        assert!(heights.len() > 150);
        for (s, w) in heights.windows(2).enumerate() {
            assert!(
                (w[1] - w[0]).abs() < 0.12,
                "{} to {} at {s} of {heights:?}",
                w[0],
                w[1]
            );
        }
        // It lands, and the viaduct did not come down with it.
        let there = ramp.at(170.0).0;
        assert!(heights[170] < 2.0);
        assert!(top(&decks, [there[0], 0.0]) > 4.5);
    }

    #[test]
    fn a_ramp_leaves_the_lanes_that_go_on_free() {
        let net = sketch(&[
            (
                "highway=trunk lanes=3 oneway=yes",
                &[[-100.0, 0.0], [0.0, 0.0], [160.0, 0.0]],
            ),
            (
                "highway=trunk_link lanes=1 oneway=yes bridge=yes layer=1",
                &[[0.0, 0.0], [30.0, 8.0], [90.0, 40.0], [180.0, 60.0]],
            ),
            ("highway=residential", &[[180.0, 60.0], [240.0, 60.0]]),
            ("highway=primary lanes=2", &[[100.0, 20.0], [100.0, 90.0]]),
        ]);
        let map = Rect::around(&[[-100.0, -60.0], [240.0, 120.0]]);
        let decks = Decks::build(&net, &Terrain::sample(&map, |_| 0.0));
        assert_eq!(decks.list.len(), 1);
        let deck = &decks.list[0];
        let holds = |shapes: &Shapes, p: P2| {
            shapes
                .iter()
                .any(|s| crate::geo::inside(p, &poly::to_rings(s)))
        };
        for x in 0..60 {
            for z in -4..=4 {
                let p = [f64::from(x), f64::from(z)];
                let low = deck.surface.height(p) < AT_GRADE_M / 2.0;
                assert!(!low || !holds(&deck.walk, p), "a strip at {p:?}");
            }
        }
        // Up there it has both its sides.
        assert!([-1.0, 1.0].iter().all(|side| {
            let (p, dir, half) = net.edges[deck.edges[0]].at(70.0);
            let edge = add(p, mul(right(dir), side * (half + 0.4)));
            holds(&deck.walk, edge)
        }));
    }

    /// Two layers of one knot of viaducts, held together by a ramp.
    #[test]
    fn a_bridge_may_pass_below_another_it_hangs_from() {
        let net = sketch(&[
            ("highway=primary lanes=2", &[[-300.0, 0.0], [-240.0, 0.0]]),
            (
                "highway=primary lanes=2 bridge=yes layer=1",
                &[[-240.0, 0.0], [150.0, 0.0]],
            ),
            (
                "highway=primary lanes=2 bridge=yes layer=1",
                &[[150.0, 0.0], [240.0, 0.0]],
            ),
            ("highway=primary lanes=2", &[[240.0, 0.0], [300.0, 0.0]]),
            ("highway=trunk lanes=3", &[[0.0, -400.0], [0.0, -300.0]]),
            (
                "highway=trunk lanes=3 bridge=yes layer=2",
                &[[0.0, -300.0], [0.0, 150.0]],
            ),
            (
                "highway=trunk lanes=3 bridge=yes layer=2",
                &[[0.0, 150.0], [0.0, 300.0]],
            ),
            ("highway=trunk lanes=3", &[[0.0, 300.0], [0.0, 400.0]]),
            (
                "highway=trunk_link lanes=1 bridge=yes layer=1",
                &[[0.0, 150.0], [90.0, 100.0], [150.0, 0.0]],
            ),
        ]);
        let map = Rect::around(&[[-300.0, -400.0], [300.0, 400.0]]);
        let decks = Decks::build(&net, &Terrain::sample(&map, |_| 0.0));
        let mut floors: Vec<f64> = decks.above([0.0, 0.0], 0.0).collect();
        floors.sort_by(f64::total_cmp);
        assert_eq!(floors.len(), 2, "{floors:?}");
        assert!(floors[1] - floors[0] > CLEARANCE_M - 0.6, "{floors:?}");
    }
}
