//! Bridges and viaducts: decks with their own height function, joined to the
//! ground where they land.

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

/// Road surface to road surface where a bridge crosses a street.
const CLEARANCE_M: f64 = 5.4;
const THICKNESS_M: f64 = 1.0;
const LAP_M: f64 = 0.05;
const RAIL_M: f64 = 0.95;
const RAIL_WIDTH_M: f64 = 0.25;
/// Steepest ramp a deck may use to climb over a street.
const RAMP: f64 = 0.06;
/// The ground is open below the deck for this long after a landing.
const MOUTH_M: f64 = 12.0;
/// Ground left under the edge of a deck, below its railing, m.
const RIM_M: f64 = 0.06;
/// Beside the streets that pass below, enough for the kerb, m.
const KEPT_M: f64 = 1.0;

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
    pub bounds: Rect,
}

fn side_strip(e: &Edge) -> f64 {
    if e.class == StreetClass::Trunk || e.link {
        0.9
    } else {
        1.8
    }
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
        .filter(|(_, e)| e.bridge && Rect::around(&e.points).overlaps(map))
        .map(|(i, _)| (i, i))
        .collect();
    loop {
        let mut changed = false;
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
        for j in 0..n {
            for k in 0..j {
                let f = self.a[j * n + k];
                if f != 0.0 {
                    for i in j..n {
                        self.a[i * n + j] -= f * self.a[i * n + k];
                    }
                }
            }
            let d = self.a[j * n + j].max(1e-12).sqrt();
            for i in j..n {
                self.a[i * n + j] /= d;
            }
        }
        for i in 0..n {
            for k in 0..i {
                self.b[i] -= self.a[i * n + k] * self.b[k];
            }
            self.b[i] /= self.a[i * n + i];
        }
        for i in (0..n).rev() {
            for k in i + 1..n {
                self.b[i] -= self.a[k * n + i] * self.b[k];
            }
            self.b[i] /= self.a[i * n + i];
        }
        self.b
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
        for edges in components(net, &terrain.bounds()) {
            let profile = out.profile(net, terrain, &edges);
            for i in &edges {
                out.of_edge.insert(*i, out.list.len());
            }
            out.list.push(Deck::new(net, terrain, edges, profile));
        }
        out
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
        edges: &[usize],
    ) -> BTreeMap<usize, Vec<f64>> {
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
                    terrain.height(e.points[k]) + 5.0,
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
        // How far each point is from the ground, along the deck.
        for _ in 0..n {
            let mut changed = false;
            for (i, list) in &index {
                let e = &net.edges[*i];
                for k in 1..list.len() {
                    let d = e.along[k] - e.along[k - 1];
                    for (a, b) in [(list[k - 1], list[k]), (list[k], list[k - 1])] {
                        if landing[a] + d < landing[b] - 1e-9 {
                            landing[b] = landing[a] + d;
                            changed = true;
                        }
                        if allowed[a] < f64::MAX && allowed[a] + d * RAMP < allowed[b] - 1e-9 {
                            allowed[b] = allowed[a] + d * RAMP;
                            changed = true;
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        struct Need {
            parts: [(usize, f64); 2],
            height: f64,
            /// Street below and where along it.
            crossing: Option<(usize, f64)>,
        }
        let mut needs: Vec<Need> = Vec::new();
        for (i, list) in &index {
            let e = &net.edges[*i];
            for c in net.crossings_below(*i) {
                let k = e
                    .along
                    .partition_point(|a| *a <= c.along)
                    .clamp(1, list.len() - 1)
                    - 1;
                let t = (c.along - e.along[k]) / (e.along[k + 1] - e.along[k]).max(1e-9);
                needs.push(Need {
                    parts: [(list[k], 1.0 - t), (list[k + 1], t)],
                    height: self.height(net, terrain, c.below, c.below_along) + CLEARANCE_M,
                    crossing: Some((c.below, c.below_along)),
                });
            }
            for k in 0..list.len() {
                // Above the terrain everywhere, however little.
                let up = ((landing[list[k]] - 10.0) * 0.05).clamp(0.0, 1.5);
                if up > 0.0 {
                    needs.push(Need {
                        parts: [(list[k], 1.0), (list[k], 0.0)],
                        height: terrain.height(e.points[k]) + up,
                        crossing: None,
                    });
                }
            }
        }
        let mut heights = vec![0.0; n];
        let mut active = vec![false; needs.len()];
        for _ in 0..10 {
            let mut system = Small::new(n);
            for (parts, target, weight) in &fixed {
                system.term(parts, *target, *weight);
            }
            for (need, _) in needs.iter().zip(&active).filter(|(_, on)| **on) {
                let ceiling: f64 = need
                    .parts
                    .iter()
                    .map(|(i, w)| allowed[*i].min(1e6) * w)
                    .sum();
                system.term(&need.parts, need.height.min(ceiling), 30.0);
            }
            heights = system.solve();
            let mut changed = false;
            for (need, on) in needs.iter().zip(&mut active) {
                let h: f64 = need.parts.iter().map(|(i, w)| heights[*i] * w).sum();
                if h < need.height - 0.05 && !*on {
                    *on = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for need in &needs {
            let h: f64 = need.parts.iter().map(|(i, w)| heights[*i] * w).sum();
            if let Some((street, along)) = need.crossing
                && h < need.height - 0.1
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
        let open = poly::subtract(&poly::union(&out), &poly::union(&streets));
        let through: Vec<Shapes> = self.list.iter().map(|d| d.pierced(terrain)).collect();
        poly::join(&open, &through.into_iter().flatten().collect())
    }

    /// Keeps the ground below every deck, away from the streets.
    pub fn press(&self, net: &Network, terrain: &mut Terrain) {
        for (i, d) in &self.of_edge {
            let e = &net.edges[*i];
            let deck = &self.list[*d];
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
            all.extend(d.road.iter().cloned());
            all.extend(d.walk.iter().cloned());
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
        profile: BTreeMap<usize, Vec<f64>>,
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
        let walk = poly::subtract(&wide, &road);
        let outline = poly::join(&road, &walk)
            .iter()
            .map(poly::to_rings)
            .collect();
        let grid = bounds.grown(12.0);
        let surface = Terrain::sample(&grid, |p| {
            let (mut sum, mut total) = (0.0, 0.0);
            let mut from_ground = f64::MAX;
            for i in &edges {
                let e = &net.edges[*i];
                let (s, d) = e.nearest(p);
                let reach = e.at(s).2 + side_strip(e) + 8.0;
                let w = (1.0 - d / reach).max(1e-4).powi(2);
                sum += w * interpolate(e, &profile[i], s);
                total += w;
                if d < reach {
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
            let deck = sum / total;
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
            let t = ((from_ground - 2.0) / 12.0).clamp(0.0, 1.0);
            let fade = 1.0 - t * t * (3.0 - 2.0 * t);
            if fade > 0.0 {
                deck + fade * (terrain.height(p) - deck).clamp(-0.25, 0.25)
            } else {
                deck
            }
        });
        Self {
            edges,
            surface,
            road,
            walk,
            outline,
            seams: seams.iter().map(poly::to_rings).collect(),
            bounds: bounds.grown(12.0),
        }
    }

    /// Where the ground, or a pavement on it, would come up through the deck.
    fn pierced(&self, terrain: &Terrain) -> Shapes {
        let inner = poly::offset(&poly::join(&self.road, &self.walk), -RIM_M);
        let snap = |v: f64, to: fn(f64) -> f64| to(v / CELL_M) * CELL_M;
        let mut grid = self.bounds;
        for k in 0..2 {
            grid.min[k] = snap(grid.min[k], f64::floor);
            grid.max[k] = snap(grid.max[k], f64::ceil);
        }
        let room = |p: P2| self.surface.height(p) - terrain.height(p) - KERB_M - LAP_M;
        let mut out = Shapes::new();
        // Both surfaces are flat inside a piece, so the border is a straight cut.
        drape(&inner, &grid, CELL_M, |t| {
            let rooms = t.map(room);
            if rooms.iter().all(|r| *r >= 0.0) {
                return;
            }
            let mut ring: Vec<P2> = Vec::new();
            for i in 0..3 {
                let j = (i + 1) % 3;
                if rooms[i] < 0.0 {
                    ring.push(t[i]);
                }
                if (rooms[i] < 0.0) != (rooms[j] < 0.0) {
                    ring.push(lerp(t[i], t[j], rooms[i] / (rooms[i] - rooms[j])));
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
        let clip = poly::rect(cell);
        let (road, walk) = (
            poly::intersect(&self.road, &clip),
            poly::intersect(&self.walk, &clip),
        );
        let step = if detail { CELL_M } else { 32.0 };
        let put = |block: &mut BlockBuilder, surface: Surface, solid: Surface, t: [Vertex; 3]| {
            if detail {
                block.both(surface, solid, t);
            } else {
                block.draw(surface, t);
            }
        };
        for (surface, shapes, raise) in [
            (Surface::Asphalt, &road, 0.0),
            (Surface::Sidewalk, &walk, KERB_M),
        ] {
            drape(shapes, cell, step, |t| {
                let laid = if surface == Surface::Asphalt {
                    paving.road(t, true)
                } else {
                    paving.walk(t, None, true)
                };
                let corner = |k: usize| Vertex {
                    uv: laid[k].0,
                    color: laid[k].1,
                    ..vertex(&self.surface, t[k], raise)
                };
                put(block, surface, surface, [corner(0), corner(1), corner(2)]);
                let below = t.map(|p| Vertex {
                    normal: [0.0, -1.0, 0.0],
                    ..vertex(&self.surface, p, -THICKNESS_M)
                });
                block.draw(Surface::Concrete, below);
            });
        }
        if detail {
            kerbs(&road, cell, &self.surface, true, |wall| {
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

    /// Road paint on the part of the deck inside one block.
    pub fn paint(&self, block: &mut BlockBuilder, marks: &[Shapes; 2], cell: &Rect) {
        if self.bounds.overlaps(cell) && marks.iter().any(|m| !m.is_empty()) {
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
}
