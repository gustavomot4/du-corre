//! Makes the city smaller without making its streets narrow.
//!
//! The places worth seeing keep their real size and move as a whole. What lies
//! between two of them gets shorter: only the streets everybody knows are left
//! there, each still heading the way it does, and the buildings that fit along
//! them. A building never changes size.

use std::collections::{HashMap, HashSet};

use crate::dem::Raster;
use crate::field::Field;
use crate::geo::{Buckets, P2, Rect, add, dist, dot, inside, lerp, mul, project, sub, unit};
use crate::osm::{Area, Osm, Tags, Way};
use crate::ramps;
use crate::streets;

/// Part of the real city that stays whole, and where it goes, m.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub from: Rect,
    pub by: P2,
}

#[derive(Debug, Clone, Copy)]
pub struct Plan {
    pub places: &'static [Place],
    /// Names of what is left between the places.
    pub streets: &'static [&'static str],
    /// OpenStreetMap ways that would end in mid air or lead nowhere.
    pub gone: &'static [i64],
    /// Builds the river, the railways, the power lines and the green boards. Too
    /// long to come through a centre that was made smaller.
    pub works: bool,
    /// Stretches of street that lead up to a bridge and stand on it too.
    pub raised: &'static [Stretch],
    /// Streets that go down to a tunnel, open to the sky.
    pub sunk: &'static [Stretch],
    /// OpenStreetMap ways that are driven below the ground. The other tunnels do
    /// not exist.
    pub tunnels: &'static [i64],
    /// Footways that go round a square and are its floor too.
    pub paved: &'static [i64],
    /// Pushes the ramps of the tunnels and the streets above them apart.
    pub room: bool,
    /// The banks of the river are slabs of concrete.
    pub lined: bool,
    /// The way from a centre that came nearer to the places that did not.
    pub slide: Option<Slide>,
    /// How the lawns and the parks of a city that did not shrink are.
    pub greens: Option<Greens>,
}

/// Next to a centre that was made smaller, an area begins where that centre
/// ends, and is where it really is further on. In between everything is drawn
/// out from south to north: the streets get longer, never wider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slide {
    /// Of the real city, m: south of the first all of it moves, north of the
    /// second nothing does.
    pub z: P2,
    /// How far, by x of the real city: x, then the move. In between, a line.
    pub by: &'static [[f64; 3]],
}

impl Slide {
    /// How much of the move counts there, from 0 to 1.
    fn share(&self, z: f64) -> f64 {
        ((z - self.z[1]) / (self.z[0] - self.z[1])).clamp(0.0, 1.0)
    }

    fn whole(&self, x: f64) -> P2 {
        let (Some(first), Some(last)) = (self.by.first(), self.by.last()) else {
            return [0.0; 2];
        };
        if x <= first[0] {
            return [first[1], first[2]];
        }
        let pair = self.by.windows(2).find(|w| x <= w[1][0]);
        pair.map_or([last[1], last[2]], |w| {
            let t = (x - w[0][0]) / (w[1][0] - w[0][0]);
            lerp([w[0][1], w[0][2]], [w[1][1], w[1][2]], t)
        })
    }

    /// Where a point of the real city goes.
    pub fn there(&self, p: P2) -> P2 {
        add(p, mul(self.whole(p[0]), self.share(p[1])))
    }

    /// Where a point of the game comes from.
    pub fn back(&self, q: P2) -> P2 {
        let mut p = q;
        // Each round is wrong by about a third of what the one before was.
        for _ in 0..24 {
            p = add(p, mul(sub(q, self.there(p)), 0.75));
        }
        p
    }

    fn push(&self, osm: &mut Osm) {
        for node in &mut osm.nodes {
            node.at = self.there(node.at);
        }
        for p in osm.areas.iter_mut().flat_map(|a| &mut a.rings).flatten() {
            *p = self.there(*p);
        }
    }
}

/// The ramp of a bridge or of a tunnel where the map calls it a street: it needs
/// the length to get there.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stretch {
    pub way: i64,
    /// From one node to the other, counted along the way from 0.
    #[serde(default)]
    pub nodes: [usize; 2],
    /// Instead of nodes, metres from the start of the way, or from its end where
    /// negative: a tunnel that is open for longer than the real one.
    pub metres: Option<[f64; 2]>,
    /// If not as many as the street has.
    pub lanes: Option<u8>,
}

impl Stretch {
    /// The way in up to three pieces, of which one gets these tags.
    fn cut(&self, way: &Way, tags: &[(&str, &str)]) -> Vec<Way> {
        let last = way.nodes.len() - 1;
        let [from, to] = self.nodes.map(|k| k.min(last));
        let mut pieces = Vec::new();
        for (a, b, up) in [(0, from, false), (from, to, true), (to, last, false)] {
            if a >= b {
                continue;
            }
            let mut piece = Way {
                nodes: way.nodes[a..=b].to_vec(),
                ..way.clone()
            };
            if up {
                for (key, value) in tags {
                    piece.tags.set(key, value);
                }
                if let Some(lanes) = self.lanes {
                    piece.tags.set("lanes", &lanes.to_string());
                }
            }
            pieces.push(piece);
        }
        pieces
    }
}

/// Parks and verges as they are: grass with trees on it, and no railing. Without
/// this a park is a small forest behind bars, and what lies between two streets
/// an empty lot.
#[derive(Debug, Clone, Copy)]
pub struct Greens {
    /// OpenStreetMap areas that do have a railing.
    pub railed: &'static [i64],
    pub lawns: &'static [Lawn],
    pub palms: &'static [Row],
}

/// Palms in line, from one to the other.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub from: P2,
    pub to: P2,
    /// Aimed at, m.
    pub every: f64,
}

/// A piece of park with trees of its own.
#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lawn {
    pub at: P2,
    /// How far it goes from there, m.
    pub reach: f64,
    /// Of the places where a tree could stand, the share that has one.
    pub trees: f64,
    /// The empty lots in it are part of it, not yards behind a wall.
    #[serde(default)]
    pub whole: bool,
}

impl Greens {
    const IN_A_PARK: f64 = 0.42;
    const ON_A_VERGE: f64 = 0.22;

    /// The share of the places for a tree that have one.
    pub fn trees(&self, p: P2, in_park: bool) -> f64 {
        let own = self.lawns.iter().find(|l| dist(l.at, p) < l.reach);
        own.map_or(
            if in_park {
                Self::IN_A_PARK
            } else {
                Self::ON_A_VERGE
            },
            |l| l.trees,
        )
    }
}

/// A street between the places keeps at least this much of its length.
const LEAST: f64 = 0.38;
/// What a stretch that went below that is asked to keep.
const ASKED: f64 = 0.4;
const ROUNDS: usize = 12;
/// Streets closer than this keep the distance between them, m.
const ABREAST_M: f64 = 32.0;
/// How much more a street resists turning than getting shorter.
const STRAIGHT: f64 = 16.0;
/// Between a building that was moved and the carriageway, m.
const PAVEMENT_M: f64 = 2.0;
/// Part of a building that may be over something else, for walls that touch.
const OVERLAP: f64 = 0.04;
/// The same for one of a place, which only a street that moved can take away.
const RUN_OVER: f64 = 0.12;
/// A building follows the streets nearer than this, m.
const FRONTAGE_M: f64 = 60.0;
const FIELD_M: f64 = 32.0;

#[derive(Debug, Default)]
pub struct Shrunk {
    /// From the game to the real city.
    back: Option<[Raster; 2]>,
    slide: Option<Slide>,
    /// Buildings between the places: how many are left and how many went.
    pub kept: usize,
    pub dropped: usize,
}

impl Shrunk {
    /// Where a point of the game is in the real city.
    pub fn back(&self, p: P2) -> P2 {
        match (&self.back, &self.slide) {
            (Some([x, z]), _) => [p[0] + x.at(p), p[1] + z.at(p)],
            (None, Some(slide)) => slide.back(p),
            (None, None) => p,
        }
    }
}

impl Plan {
    fn place(&self, p: P2) -> Option<P2> {
        let within = |r: &Rect| (0..2).all(|k| r.min[k] <= p[k] && p[k] <= r.max[k]);
        self.places
            .iter()
            .find(|place| within(&place.from))
            .map(|place| place.by)
    }

    /// Of the real city, everything `map` is made from.
    pub fn source(&self, map: &Rect) -> Rect {
        let mut rect = *map;
        for place in self.places {
            rect.grow_to(place.from.min);
            rect.grow_to(place.from.max);
        }
        rect
    }
}

/// One wish about how nodes move: `dir · Σ c·D = want`.
struct Wish {
    nodes: [(usize, f64); 3],
    dir: P2,
    want: f64,
    weight: f64,
}

impl Wish {
    fn of(&self, d: &[P2]) -> f64 {
        self.nodes
            .iter()
            .map(|(i, c)| c * dot(self.dir, d[*i]))
            .sum()
    }
}

/// Moves the nodes that are not `held` so that all wishes are met as well as
/// possible: least squares by conjugate gradients.
fn settle(wishes: &[Wish], held: &[bool], moves: &mut [P2]) {
    let pull = |residual: &[f64]| {
        let mut out = vec![[0.0; 2]; held.len()];
        for (wish, r) in wishes.iter().zip(residual) {
            for (i, c) in wish.nodes.iter().filter(|(i, _)| !held[*i]) {
                out[*i] = add(out[*i], mul(wish.dir, c * r * wish.weight));
            }
        }
        out
    };
    let mut weight = vec![[1e-9f64; 2]; held.len()];
    for wish in wishes {
        for (i, c) in wish.nodes {
            for k in 0..2 {
                weight[i][k] += wish.weight * (c * wish.dir[k]).powi(2);
            }
        }
    }
    let ease = |g: &[P2]| -> Vec<P2> {
        let each = g.iter().zip(&weight);
        each.map(|(g, w)| [g[0] / w[0], g[1] / w[1]]).collect()
    };
    let sum = |a: &[P2], b: &[P2]| a.iter().zip(b).map(|(a, b)| dot(*a, *b)).sum::<f64>();
    let short: Vec<f64> = wishes.iter().map(|w| w.want - w.of(moves)).collect();
    let mut g = pull(&short);
    let mut z = ease(&g);
    let mut p = z.clone();
    let mut size = sum(&g, &z);
    let goal = size * 1e-16;
    for _ in 0..20_000 {
        if size <= goal || size <= 0.0 {
            break;
        }
        let along: Vec<f64> = wishes.iter().map(|w| w.of(&p)).collect();
        let q = pull(&along);
        let step = size / sum(&p, &q);
        for i in 0..moves.len() {
            moves[i] = add(moves[i], mul(p[i], step));
            g[i] = sub(g[i], mul(q[i], step));
        }
        z = ease(&g);
        let next = sum(&g, &z);
        for (p, z) in p.iter_mut().zip(&z) {
            *p = add(*z, mul(*p, next / size));
        }
        size = next;
    }
}

/// The streets that are left, by node.
struct Skeleton {
    ids: Vec<i64>,
    at: Vec<P2>,
    held: Vec<bool>,
    moves: Vec<P2>,
    /// Ends, half width, and which way they came from.
    lines: Vec<(usize, usize, f64, usize)>,
}

impl Skeleton {
    fn new(osm: &Osm, plan: &Plan) -> Self {
        let mut out = Self {
            ids: Vec::new(),
            at: Vec::new(),
            held: Vec::new(),
            moves: Vec::new(),
            lines: Vec::new(),
        };
        let mut known: HashMap<i64, usize> = HashMap::new();
        for (w, way) in osm.ways.iter().enumerate() {
            let Some(width) = streets::usual_width(&way.tags) else {
                continue;
            };
            let mut last = None;
            for id in &way.nodes {
                let Some(node) = osm.node(*id) else { continue };
                let i = *known.entry(*id).or_insert_with(|| {
                    let place = plan.place(node.at);
                    out.ids.push(*id);
                    out.at.push(node.at);
                    out.held.push(place.is_some());
                    out.moves.push(place.unwrap_or_default());
                    out.ids.len() - 1
                });
                if let Some(last) = last.filter(|l| *l != i) {
                    out.lines.push((last, i, width / 2.0, w));
                }
                last = Some(i);
            }
        }
        out
    }

    fn solve(&mut self) {
        let free = |(a, b, ..): &&(usize, usize, f64, usize)| !(self.held[*a] && self.held[*b]);
        let lines: Vec<_> = self.lines.iter().filter(free).copied().collect();
        let mut firm = self.abreast();
        // Whatever hangs from nothing stays where it is.
        for i in (0..self.at.len()).filter(|i| !self.held[*i]) {
            for dir in [[1.0, 0.0], [0.0, 1.0]] {
                firm.push(Wish {
                    nodes: [(i, 1.0), (i, 0.0), (i, 0.0)],
                    dir,
                    want: 0.0,
                    weight: 1e-8,
                });
            }
        }
        let mut insist = vec![0.0f64; lines.len()];
        for _ in 0..ROUNDS {
            let mut wishes = Vec::new();
            for ((a, b, ..), insist) in lines.iter().zip(&insist) {
                let (d, length) = (
                    unit(sub(self.at[*b], self.at[*a])),
                    dist(self.at[*a], self.at[*b]),
                );
                if length < 0.01 {
                    continue;
                }
                let nodes = [(*b, 1.0), (*a, -1.0), (*a, 0.0)];
                let asked = if *insist > 0.0 { ASKED - 1.0 } else { 0.0 };
                wishes.push(Wish {
                    nodes,
                    dir: [-d[1], d[0]],
                    want: 0.0,
                    weight: STRAIGHT / length,
                });
                wishes.push(Wish {
                    nodes,
                    dir: d,
                    want: asked * length,
                    weight: (1.0 + insist).powi(2) / length,
                });
            }
            let all = wishes.len();
            wishes.append(&mut firm);
            settle(&wishes, &self.held, &mut self.moves);
            firm = wishes.split_off(all);
            let mut crushed = 0;
            for ((a, b, ..), insist) in lines.iter().zip(&mut insist) {
                let was = sub(self.at[*b], self.at[*a]);
                let is = add(was, sub(self.moves[*b], self.moves[*a]));
                if dot(is, was) < LEAST * dot(was, was) {
                    *insist = *insist * 2.0 + 4.0;
                    crushed += 1;
                }
            }
            if crushed == 0 {
                break;
            }
        }
    }

    /// The two carriageways of an avenue, or a street beside a viaduct.
    fn abreast(&self) -> Vec<Wish> {
        let mut index = Buckets::default();
        for (k, (a, b, ..)) in self.lines.iter().enumerate() {
            index.insert(k, &Rect::around([&self.at[*a], &self.at[*b]]));
        }
        let mut ways: Vec<HashSet<usize>> = vec![HashSet::new(); self.at.len()];
        for (a, b, _, way) in &self.lines {
            ways[*a].insert(*way);
            ways[*b].insert(*way);
        }
        let mut out = Vec::new();
        for i in 0..self.at.len() {
            for k in index.near(self.at[i], ABREAST_M) {
                let (a, b, _, way) = self.lines[k];
                if ways[i].contains(&way) || (self.held[i] && self.held[a] && self.held[b]) {
                    continue;
                }
                let (t, d) = project(self.at[i], self.at[a], self.at[b]);
                // Past its end is not beside it.
                if d > ABREAST_M || d < 0.5 || t <= 0.0 || t >= 1.0 {
                    continue;
                }
                for dir in [[1.0, 0.0], [0.0, 1.0]] {
                    out.push(Wish {
                        nodes: [(i, 1.0), (a, t - 1.0), (b, -t)],
                        dir,
                        want: 0.0,
                        weight: 2.25 / d.max(2.0),
                    });
                }
            }
        }
        out
    }

    fn moved(&self, i: usize) -> P2 {
        add(self.at[i], self.moves[i])
    }

    /// Lines that are not simply carried along with a place.
    fn is_free(&self, line: &(usize, usize, f64, usize)) -> bool {
        !(self.held[line.0] && self.held[line.1])
    }
}

/// How far everything moves, in between what is known: `anchors` are points
/// and their moves.
fn spread(rect: &Rect, places: &[(Rect, P2)], anchors: &[(P2, P2)]) -> [Raster; 2] {
    let size = |k: usize| ((rect.max[k] - rect.min[k]) / FIELD_M).ceil() as usize + 1;
    let (nx, nz) = (size(0), size(1));
    [0, 1].map(|axis| {
        let mut field = Field::new(nx, nz);
        field.bend([FIELD_M; 2], |_, _| 48.0f64.powi(4));
        for j in 0..nz {
            for i in 0..nx {
                let p = [
                    rect.min[0] + i as f64 * FIELD_M,
                    rect.min[1] + j as f64 * FIELD_M,
                ];
                let place = places
                    .iter()
                    .find(|(r, _)| (0..2).all(|k| r.min[k] <= p[k] && p[k] <= r.max[k]));
                match place {
                    Some((_, by)) => field.pull(i, j, by[axis], 1e4),
                    None => field.pull(i, j, 0.0, 1e-6),
                }
            }
        }
        for (at, by) in anchors {
            let cell = |k: usize, n: usize| {
                let c = ((at[k] - rect.min[k]) / FIELD_M).round();
                (c >= 0.0 && c < n as f64).then_some(c as usize)
            };
            if let (Some(i), Some(j)) = (cell(0, nx), cell(1, nz)) {
                field.pull(i, j, by[axis], 1.0);
            }
        }
        Raster {
            origin: rect.min,
            step: [FIELD_M; 2],
            nx,
            nz,
            values: field.solve(&vec![0.0; nx * nz], 1e-9, 5000).0,
        }
    })
}

/// What is already taken, by square metre.
struct Taken {
    origin: P2,
    nx: usize,
    nz: usize,
    cells: Vec<bool>,
}

impl Taken {
    fn new(rect: &Rect) -> Self {
        let size = |k: usize| (rect.max[k] - rect.min[k]).ceil().max(1.0) as usize;
        let (nx, nz) = (size(0), size(1));
        Self {
            origin: rect.min,
            nx,
            nz,
            cells: vec![false; nx * nz],
        }
    }

    fn within(&self, rect: &Rect) -> impl Iterator<Item = (usize, P2)> + use<> {
        let (origin, nx) = (self.origin, self.nx);
        let span = |k: usize, n: usize| {
            let clamp = |v: f64| v.clamp(0.0, n as f64) as usize;
            clamp((rect.min[k] - origin[k]).floor())..clamp((rect.max[k] - origin[k]).ceil())
        };
        let across = span(0, self.nx);
        span(1, self.nz).flat_map(move |j| {
            across.clone().map(move |i| {
                let p = [origin[0] + i as f64 + 0.5, origin[1] + j as f64 + 0.5];
                (j * nx + i, p)
            })
        })
    }

    fn street(&mut self, a: P2, b: P2, half: f64) {
        for (k, p) in self.within(&Rect::around([&a, &b]).grown(half)) {
            self.cells[k] |= project(p, a, b).1 < half;
        }
    }

    fn cover(&self, rings: &[Vec<P2>]) -> Vec<usize> {
        self.within(&Rect::around(rings.iter().flatten()))
            .filter(|(_, p)| inside(*p, rings))
            .map(|(k, _)| k)
            .collect()
    }

    /// Takes the ground of a building unless too much of it is taken.
    fn claim(&mut self, rings: &[Vec<P2>], most: f64) -> bool {
        let mine = self.cover(rings);
        let hit = mine.iter().filter(|k| self.cells[**k]).count();
        if hit as f64 > most * mine.len() as f64 {
            return false;
        }
        mine.into_iter().for_each(|k| self.cells[k] = true);
        true
    }
}

fn middle(area: &Area) -> P2 {
    let ring = &area.rings[0];
    mul(
        ring.iter().fold([0.0; 2], |s, p| add(s, *p)),
        1.0 / ring.len() as f64,
    )
}

fn carry(area: &mut Area, by: P2) {
    if by != [0.0; 2] {
        area.rings
            .iter_mut()
            .flatten()
            .for_each(|p| *p = add(*p, by));
    }
}

/// Of what lies between the places, only the streets of the plan. Other ways
/// keep the stretches inside a place. A neighbouring area may bring more of a
/// long avenue along than is wanted here: with `own`, the streets between the
/// places are only those.
fn thin_out(osm: &mut Osm, plan: &Plan, own: Option<&HashSet<i64>>) {
    let known: HashSet<&str> = plan.streets.iter().copied().collect();
    let mut left = Vec::new();
    for way in std::mem::take(&mut osm.ways) {
        if plan.gone.contains(&way.id) {
            continue;
        }
        let street = streets::usual_width(&way.tags).is_some();
        let named = way.tags.get("name").is_some_and(|n| known.contains(n));
        let ramp = way.tags.is_any("highway", &["trunk_link", "primary_link"]);
        let ours = own.is_none_or(|ids| ids.contains(&way.id));
        if street && ours && (named || ramp) {
            left.push(way);
            continue;
        }
        let stays = |id: &i64| osm.node(*id).is_some_and(|n| plan.place(n.at).is_some());
        if way.nodes.iter().all(stays) {
            left.push(way);
            continue;
        }
        for run in way.nodes.split(|id| !stays(id)).filter(|r| r.len() > 1) {
            left.push(Way {
                nodes: run.to_vec(),
                ..way.clone()
            });
        }
    }
    osm.ways = left;
}

/// Two tubes need this much from one middle to the other, m.
const TUBES_M: f64 = 10.6;

/// Makes streets of the tunnels, and moves those that the map draws on top of
/// each other apart.
fn dig(osm: &mut Osm, plan: &Plan) {
    let mut lines: Vec<Vec<P2>> = Vec::new();
    for id in plan.tunnels {
        let whole = |way: &&mut Way| way.id == *id && !way.tags.has("sunk");
        let Some(way) = osm.ways.iter_mut().find(whole) else {
            continue;
        };
        for (key, value) in [
            ("tunnel", "no"),
            ("layer", "0"),
            ("bridge", "yes"),
            ("sunk", "tube"),
        ] {
            way.tags.set(key, value);
        }
        if plan.room {
            continue;
        }
        let ids = way.nodes.clone();
        for id in &ids[1..ids.len() - 1] {
            let Some(at) = osm.node(*id).map(|n| n.at) else {
                continue;
            };
            let near = lines
                .iter()
                .flat_map(|line| line.windows(2))
                .map(|w| {
                    let (t, d) = project(at, w[0], w[1]);
                    (d, lerp(w[0], w[1], t))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((d, there)) = near.filter(|n| n.0 < TUBES_M && n.0 > 0.01) {
                let away = mul(sub(at, there), (TUBES_M - d) / d);
                osm.shift(*id, away);
            }
        }
        lines.push(
            ids.iter()
                .filter_map(|id| osm.node(*id))
                .map(|n| n.at)
                .collect(),
        );
    }
    if plan.room {
        ramps::make_room(osm);
    }
}

pub fn apply(osm: &mut Osm, plan: &Plan, map: &Rect, own: Option<&HashSet<i64>>) -> Shrunk {
    osm.areas.retain(|area| !plan.gone.contains(&area.id));
    // A point stays, since streets go through it; what stood on it does not.
    for node in osm.nodes.iter_mut().filter(|n| plan.gone.contains(&n.id)) {
        node.tags = Tags::default();
    }
    let up: &[_] = &[("bridge", "yes"), ("layer", "1")];
    let down: &[_] = &[
        ("bridge", "yes"),
        ("sunk", "open"),
        ("tunnel", "no"),
        ("layer", "0"),
    ];
    let raised = plan.raised.iter().map(|s| (s, up));
    for (stretch, tags) in raised.chain(plan.sunk.iter().map(|s| (s, down))) {
        let whole = |way: &Way| way.id == stretch.way && !way.tags.has("sunk");
        if let Some(at) = osm.ways.iter().position(whole) {
            let mut stretch = *stretch;
            if let Some(metres) = stretch.metres {
                stretch.nodes = ramps::mark(osm, at, metres);
            }
            let pieces = stretch.cut(&osm.ways[at], tags);
            osm.ways.splice(at..=at, pieces);
        }
    }
    dig(osm, plan);
    for area in osm.areas.iter_mut().filter(|a| plan.paved.contains(&a.id)) {
        area.tags.set("area", "yes");
    }
    if plan.places.iter().all(|p| p.by == [0.0; 2]) {
        osm.ways.retain(|way| !plan.gone.contains(&way.id));
        if let Some(slide) = &plan.slide {
            slide.push(osm);
        }
        return Shrunk {
            slide: plan.slide,
            ..Shrunk::default()
        };
    }
    thin_out(osm, plan, own);
    let mut skeleton = Skeleton::new(osm, plan);
    skeleton.solve();
    let source = plan.source(map).grown(400.0);
    let places: Vec<(Rect, P2)> = plan.places.iter().map(|p| (p.from, p.by)).collect();
    let free: Vec<usize> = (0..skeleton.at.len())
        .filter(|i| !skeleton.held[*i])
        .collect();
    let anchors: Vec<(P2, P2)> = free
        .iter()
        .map(|i| (skeleton.at[*i], skeleton.moves[*i]))
        .collect();
    let there = spread(&source, &places, &anchors);
    let moved_places: Vec<(Rect, P2)> = plan
        .places
        .iter()
        .map(|p| {
            let rect = Rect {
                min: add(p.from.min, p.by),
                max: add(p.from.max, p.by),
            };
            (rect, mul(p.by, -1.0))
        })
        .collect();
    let returns: Vec<(P2, P2)> = anchors
        .iter()
        .map(|(at, by)| (add(*at, *by), mul(*by, -1.0)))
        .collect();
    let back = spread(&map.grown(400.0), &moved_places, &returns);
    let drift = |p: P2| {
        plan.place(p)
            .unwrap_or_else(|| [0, 1].map(|k| there[k].at(p)))
    };

    move_nodes(osm, plan, &skeleton, &drift);
    let (kept, dropped) = move_areas(osm, plan, &skeleton, &drift);
    Shrunk {
        back: Some(back),
        slide: None,
        kept,
        dropped,
    }
}

fn move_nodes(osm: &mut Osm, plan: &Plan, skeleton: &Skeleton, drift: &dyn Fn(P2) -> P2) {
    let on_street: HashMap<i64, P2> = skeleton
        .ids
        .iter()
        .copied()
        .zip(skeleton.moves.iter().copied())
        .collect();
    osm.retain_nodes(|node| {
        // The lights and the crossings of the streets that are gone.
        plan.place(node.at).is_some()
            || on_street.contains_key(&node.id)
            || !node.tags.has("highway")
    });
    for node in &mut osm.nodes {
        let by = on_street
            .get(&node.id)
            .copied()
            .unwrap_or_else(|| drift(node.at));
        node.at = add(node.at, by);
    }
}

/// Buildings move whole, and only the ones that find room stay. Everything else
/// that has an outline is squeezed with the ground.
fn move_areas(
    osm: &mut Osm,
    plan: &Plan,
    skeleton: &Skeleton,
    drift: &dyn Fn(P2) -> P2,
) -> (usize, usize) {
    let mut near = Buckets::default();
    let mut reach = Rect::EMPTY;
    for (k, line) in skeleton.lines.iter().enumerate() {
        if skeleton.is_free(line) {
            near.insert(
                k,
                &Rect::around([&skeleton.at[line.0], &skeleton.at[line.1]]),
            );
            reach.grow_to(skeleton.moved(line.0));
            reach.grow_to(skeleton.moved(line.1));
        }
    }
    let mut taken = Taken::new(&reach.grown(120.0));
    let lay = |taken: &mut Taken, free: bool| {
        for line in &skeleton.lines {
            if skeleton.is_free(line) == free {
                let (a, b) = (skeleton.moved(line.0), skeleton.moved(line.1));
                taken.street(a, b, line.2 + PAVEMENT_M);
            }
        }
    };
    lay(&mut taken, true);

    // Along a street, a building keeps its distance from it.
    let follow = |p: P2| -> (P2, f64) {
        let mut sum = mul(drift(p), FRONTAGE_M.powi(-2));
        let mut total = FRONTAGE_M.powi(-2);
        let mut closest = f64::MAX;
        for k in near.near(p, FRONTAGE_M) {
            let (a, b, ..) = skeleton.lines[k];
            let (t, d) = project(p, skeleton.at[a], skeleton.at[b]);
            if d < FRONTAGE_M {
                let w = d.max(3.0).powi(-3) * FRONTAGE_M;
                sum = add(sum, mul(lerp(skeleton.moves[a], skeleton.moves[b], t), w));
                total += w;
                closest = closest.min(d);
            }
        }
        (mul(sum, 1.0 / total), closest)
    };

    let is_building = |a: &Area| a.tags.yes("building") || a.tags.yes("building:part");
    // The parts of a building go where the whole goes.
    let mut outlines = Buckets::default();
    for (i, a) in osm.areas.iter().enumerate() {
        if a.tags.yes("building") && !a.tags.yes("building:part") {
            outlines.insert(i, &Rect::around(a.rings.iter().flatten()));
        }
    }
    let whole: Vec<Option<usize>> = osm
        .areas
        .iter()
        .map(|a| {
            let m = middle(a);
            a.tags.yes("building:part").then(|| {
                outlines
                    .near(m, 0.0)
                    .into_iter()
                    .find(|o| inside(m, &osm.areas[*o].rings))
            })?
        })
        .collect();

    let mut stays = vec![true; osm.areas.len()];
    let mut by = vec![[0.0; 2]; osm.areas.len()];
    let mut between: Vec<(u32, u32, usize)> = Vec::new();
    let mut held: Vec<usize> = Vec::new();
    for i in 0..osm.areas.len() {
        let area = &mut osm.areas[i];
        if !is_building(area) {
            for p in area.rings.iter_mut().flatten() {
                *p = add(*p, drift(*p));
            }
            continue;
        }
        if whole[i].is_some() {
            continue;
        }
        let m = middle(area);
        if let Some(place) = plan.place(m) {
            by[i] = place;
            held.push(i);
        } else {
            let (go, distance) = follow(m);
            by[i] = go;
            let size = crate::geo::area2(&area.rings[0]).abs() / 2.0;
            // First what stands along the streets, then the largest.
            between.push(((distance.min(1e4) / 25.0) as u32, u32::MAX - size as u32, i));
        }
        carry(area, by[i]);
    }
    // Those of a place already stood together: only the streets count.
    let ground: Vec<Vec<usize>> = held
        .iter()
        .map(|i| taken.cover(&osm.areas[*i].rings))
        .collect();
    for (i, mine) in held.iter().zip(&ground) {
        let hit = mine.iter().filter(|k| taken.cells[**k]).count();
        stays[*i] = hit as f64 <= RUN_OVER * mine.len() as f64;
    }
    for (_, mine) in held.iter().zip(ground).filter(|(i, _)| stays[**i]) {
        mine.into_iter().for_each(|k| taken.cells[k] = true);
    }
    for area in &osm.areas {
        if area.tags.is_any("leisure", &["park", "garden", "square"]) || area.tags.has("place") {
            for k in taken.cover(&area.rings) {
                taken.cells[k] = true;
            }
        }
    }
    lay(&mut taken, false);
    between.sort_unstable();
    let mut dropped = 0;
    for (.., i) in &between {
        stays[*i] = taken.claim(&osm.areas[*i].rings, OVERLAP);
        dropped += usize::from(!stays[*i]);
    }
    for i in 0..osm.areas.len() {
        if let Some(whole) = whole[i] {
            stays[i] = stays[whole];
            carry(&mut osm.areas[i], by[whole]);
        }
    }
    let mut each = stays.iter();
    osm.areas.retain(|_| each.next().copied().unwrap_or(true));
    (between.len() - dropped, dropped)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::geo::Projection;

    /// Two places a kilometre apart, the second one brought 400 m closer.
    const PLAN: Plan = Plan {
        places: &[
            Place {
                from: Rect {
                    min: [-200.0, -200.0],
                    max: [0.0, 200.0],
                },
                by: [0.0, 0.0],
            },
            Place {
                from: Rect {
                    min: [990.0, -200.0],
                    max: [1200.0, 200.0],
                },
                by: [-400.0, 0.0],
            },
        ],
        streets: &["Long", "Beside"],
        gone: &[9],
        works: false,
        raised: &[],
        sunk: &[],
        tunnels: &[],
        paved: &[],
        room: false,
        slide: None,
        lined: false,
        greens: None,
    };
    const MAP: Rect = Rect {
        min: [-256.0, -256.0],
        max: [1024.0, 256.0],
    };

    fn city() -> Osm {
        let projection = Projection::new(0.0, 0.0);
        let mut xml = String::from("<osm>");
        let mut id = 0;
        let mut node = |xml: &mut String, p: P2| {
            id += 1;
            let (lat, lon) = projection.to_geographic(p);
            *xml += &format!(r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}"/>"#);
            id
        };
        let mut ways = String::new();
        let mut way = |id: i64, nodes: &[i64], tags: &[(&str, &str)]| {
            ways += &format!(r#"<way id="{id}">"#);
            for n in nodes {
                ways += &format!(r#"<nd ref="{n}"/>"#);
            }
            for (k, v) in tags {
                ways += &format!(r#"<tag k="{k}" v="{v}"/>"#);
            }
            ways += "</way>";
        };
        // Two streets abreast from one place to the other, and a lane between.
        for (street, name, z) in [(1, "Long", 0.0), (2, "Beside", 24.0), (3, "Lane", -90.0)] {
            let line: Vec<i64> = (-1..=11)
                .map(|k| node(&mut xml, [f64::from(k) * 100.0, z]))
                .collect();
            way(street, &line, &[("highway", "residential"), ("name", name)]);
        }
        let across = [[500.0, -300.0], [500.0, 300.0]].map(|p| node(&mut xml, p));
        way(9, &across, &[("highway", "residential"), ("name", "Long")]);
        // Houses along the long street, all the way.
        for k in 0..60 {
            let x = -190.0 + f64::from(k) * 22.0;
            let ring = [[x, -26.0], [x + 14.0, -26.0], [x + 14.0, -12.0], [x, -12.0]]
                .map(|p| node(&mut xml, p));
            let closed = [ring[0], ring[1], ring[2], ring[3], ring[0]];
            way(100 + i64::from(k), &closed, &[("building", "yes")]);
        }
        Osm::parse(&(xml + &ways + "</osm>"), projection).unwrap()
    }

    fn line(osm: &Osm, name: &str) -> Vec<P2> {
        let way = osm.ways.iter().find(|w| w.tags.is("name", name)).unwrap();
        osm.points(way)
    }

    #[test]
    fn what_lies_between_two_places_gets_shorter_and_the_places_do_not() {
        let mut osm = city();
        let shrunk = apply(&mut osm, &PLAN, &MAP, None);
        let long = line(&osm, "Long");
        assert_eq!(long.len(), 13);
        // Inside the places: the same streets, only elsewhere.
        assert!(dist(long[0], [-100.0, 0.0]) < 1e-3);
        assert!(dist(long[11], [600.0, 0.0]) < 1e-3);
        assert!(dist(long[12], [700.0, 0.0]) < 1e-3);
        // Between them: straight, in order, and nothing squeezed to a point.
        for w in long.windows(2) {
            assert!(w[1][0] - w[0][0] > LEAST * 100.0 - 1.0, "{w:?}");
            assert!((w[1][1] - w[0][1]).abs() < 1.0, "{w:?}");
        }
        // Streets side by side stay as far apart as they were.
        for (a, b) in long.iter().zip(line(&osm, "Beside")) {
            assert!((b[1] - a[1] - 24.0).abs() < 1.0 && (b[0] - a[0]).abs() < 12.0);
        }
        assert!(
            shrunk.kept > 0 && shrunk.dropped > 0,
            "kept {} dropped {}",
            shrunk.kept,
            shrunk.dropped
        );
    }

    #[test]
    fn only_known_streets_cross_the_space_between() {
        let mut osm = city();
        apply(&mut osm, &PLAN, &MAP, None);
        assert!(osm.ways.iter().all(|w| w.id != 9));
        // The lane is left in pieces, each inside one of the places.
        for way in osm.ways.iter().filter(|w| w.tags.is("name", "Lane")) {
            let xs: Vec<f64> = osm.points(way).iter().map(|p| p[0]).collect();
            assert!(xs.iter().all(|x| *x < 1.0) || xs.iter().all(|x| *x > 599.0));
        }
    }

    #[test]
    fn a_building_keeps_its_size_and_stands_alone() {
        let mut osm = city();
        apply(&mut osm, &PLAN, &MAP, None);
        let mut left: Vec<Rect> = Vec::new();
        for area in osm.areas.iter().filter(|a| a.tags.yes("building")) {
            let r = Rect::around(&area.rings[0]);
            assert!((r.max[0] - r.min[0] - 14.0).abs() < 1e-3);
            assert!((r.max[1] - r.min[1] - 14.0).abs() < 1e-3);
            assert!(r.max[1] < -5.0, "off the street: {r:?}");
            left.push(r);
        }
        left.sort_by(|a, b| a.min[0].total_cmp(&b.min[0]));
        assert!(left.windows(2).all(|w| w[1].min[0] > w[0].max[0] - 1.0));
    }

    #[test]
    fn a_point_of_the_game_knows_where_it_is_in_the_city() {
        let mut osm = city();
        let shrunk = apply(&mut osm, &PLAN, &MAP, None);
        assert!(dist(shrunk.back([-50.0, 10.0]), [-50.0, 10.0]) < 0.5);
        assert!(dist(shrunk.back([700.0, 10.0]), [1100.0, 10.0]) < 0.5);
        let middle = shrunk.back([300.0, 0.0]);
        assert!((400.0..600.0).contains(&middle[0]), "{middle:?}");
    }

    #[test]
    fn nothing_changes_when_nothing_moves() {
        const STILL: Plan = Plan {
            places: &[],
            streets: &[],
            gone: &[],
            works: false,
            raised: &[],
            sunk: &[],
            tunnels: &[],
            paved: &[],
            room: false,
            slide: None,
            lined: false,
            greens: None,
        };
        let mut osm = city();
        let before = (osm.ways.len(), line(&osm, "Lane"));
        let shrunk = apply(&mut osm, &STILL, &MAP, None);
        assert_eq!(before, (osm.ways.len(), line(&osm, "Lane")));
        assert_eq!(shrunk.back([12.0, 34.0]), [12.0, 34.0]);
    }

    #[test]
    fn an_area_next_to_the_centre_is_drawn_out_and_then_is_where_it_is() {
        const SLIDE: Slide = Slide {
            z: [-3200.0, -4100.0],
            by: &[[1000.0, 100.0, 380.0], [1500.0, -20.0, 400.0]],
        };
        assert_eq!(SLIDE.there([2300.0, -3100.0]), [2280.0, -2700.0]);
        assert_eq!(SLIDE.there([900.0, -3200.0]), [1000.0, -2820.0]);
        assert_eq!(SLIDE.there([2300.0, -4100.0]), [2300.0, -4100.0]);
        assert_eq!(SLIDE.there([1200.0, -5000.0]), [1200.0, -5000.0]);
        for x in [700.0, 1150.0, 1600.0, 2500.0] {
            for z in [-2700.0, -3000.0, -3500.0, -4000.0, -4500.0] {
                let p = SLIDE.back([x, z]);
                assert!(dist(SLIDE.there(p), [x, z]) < 0.01, "{x} {z}: {p:?}");
            }
        }
    }
}
