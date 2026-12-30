//! The drivable network: which OpenStreetMap ways are streets, how wide they
//! are and where they meet.

use std::collections::{BTreeMap, HashMap};

use dc_world::StreetClass;

use crate::avenue;
use crate::geo::{Buckets, P2, Rect, dist, dot, inside, lerp, project, sub, unit};
use crate::osm::{Osm, Tags, Way};
use crate::terrain::CELL_M;

/// Vertices closer than this, so widths and heights can follow the street.
const STEP_M: f64 = 8.0;
/// Narrowest island left between the two carriageways of an avenue.
const MEDIAN_M: f64 = 2.0;
/// From the end of a landing to the kerb of the street below: one grid
/// triangle that still belongs to the landing and one for the bank.
const LANDING_ROOM_M: f64 = 7.0;
const LEAST_LANDING_M: f64 = 2.0;
/// Shortest and longest ramp of a viaduct, m.
const RAMP_M: (f64, f64) = (40.0, 320.0);
/// A viaduct may begin this much later, as long as this much of it is left, m.
const SHORTER_M: f64 = 120.0;
const VIADUCT_M: f64 = 150.0;
/// By then a deck that climbs is over whatever passes beside it, m.
const CLIMB_M: f64 = 65.0;
/// A bridge takes the whole of a street this short to land on what follows, m.
const STUB_M: f64 = 30.0;
/// Kerbs of a street that changes width converge by this much per metre.
const TAPER: f64 = 0.09;

/// How a street lies below the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sunk {
    /// Between two walls, open to the sky.
    Open,
    Tube,
}

/// A stretch between two nodes. One-way streets run from the first point on.
#[derive(Debug, Clone)]
pub struct Edge {
    /// OpenStreetMap id of the first way, the seed for everything random here.
    pub way: i64,
    pub name: String,
    pub class: StreetClass,
    pub link: bool,
    pub one_way: bool,
    pub lanes: u32,
    pub cobble: bool,
    /// No crossings, no sidewalks, nobody on foot.
    pub express: bool,
    /// Of the carriageway, the part on its right where nobody drives, m.
    pub shoulder: f64,
    /// It has a surface of its own, above the ground or below it.
    pub bridge: bool,
    pub layer: i32,
    /// A track and no street (tracks.rs).
    pub rail: bool,
    pub sunk: Option<Sunk>,
    pub start: usize,
    pub end: usize,
    pub points: Vec<P2>,
    /// Distance along the street at each point.
    pub along: Vec<f64>,
    /// Half of the carriageway at each point.
    pub half: Vec<f64>,
    /// OpenStreetMap nodes on the street and where they are.
    pub nodes: Vec<(i64, f64)>,
    /// The street that goes on past the start and past the end, if any.
    pub onward: [Option<usize>; 2],
    /// Stretch at each end that lies inside the junction.
    pub trim: [f64; 2],
    landing: [f64; 2],
}

impl Edge {
    #[cfg(test)]
    pub fn sample() -> Self {
        Self {
            way: 1,
            name: String::new(),
            class: StreetClass::Residential,
            link: false,
            one_way: false,
            lanes: 2,
            cobble: false,
            express: false,
            shoulder: 0.0,
            bridge: false,
            layer: 0,
            sunk: None,
            start: 0,
            end: 1,
            points: Vec::new(),
            along: Vec::new(),
            half: Vec::new(),
            nodes: Vec::new(),
            onward: [None; 2],
            trim: [0.0; 2],
            landing: [0.0; 2],
            rail: false,
        }
    }

    /// How much of a bridge, from each end, is still ordinary ground. Zero
    /// where it continues as a bridge. Set by `Network::land_bridges`.
    pub fn landing(&self, slot: usize) -> f64 {
        self.landing[slot]
    }

    pub fn length(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The shoulder there, which gives way first where the road gets narrow.
    pub fn shoulder_at(&self, s: f64) -> f64 {
        if self.shoulder <= 0.0 {
            return 0.0;
        }
        let spare = 2.0 * self.at(s).2 - f64::from(self.lanes) * 3.1;
        self.shoulder.min(spare.max(0.0))
    }

    pub fn width(&self) -> f64 {
        2.0 * self.half.iter().sum::<f64>() / self.half.len().max(1) as f64
    }

    /// Position, unit direction and half width at a distance from the start.
    pub fn at(&self, s: f64) -> (P2, P2, f64) {
        let s = s.clamp(0.0, self.length());
        let i = self
            .along
            .partition_point(|a| *a <= s)
            .clamp(1, self.points.len() - 1)
            - 1;
        let span = self.along[i + 1] - self.along[i];
        let t = if span > 0.0 {
            (s - self.along[i]) / span
        } else {
            0.0
        };
        (
            lerp(self.points[i], self.points[i + 1], t),
            unit(sub(self.points[i + 1], self.points[i])),
            self.half[i] + (self.half[i + 1] - self.half[i]) * t,
        )
    }

    /// Nearest point: (distance along, distance from the centreline).
    pub fn nearest(&self, p: P2) -> (f64, f64) {
        let mut best = (0.0, f64::MAX);
        for i in 0..self.points.len() - 1 {
            let (t, d) = project(p, self.points[i], self.points[i + 1]);
            if d < best.1 {
                best = (self.along[i] + t * (self.along[i + 1] - self.along[i]), d);
            }
        }
        best
    }

    /// Rank when two streets disagree about a height: 0 wins.
    pub fn rank(&self) -> u8 {
        self.class as u8 * 2 + u8::from(self.link)
    }

    /// Turns the geometry around; ends and direction of traffic stay.
    fn reverse(&mut self) {
        let length = self.length();
        self.points.reverse();
        self.half.reverse();
        self.nodes.reverse();
        for n in &mut self.nodes {
            n.1 = length - n.1;
        }
        self.measure();
    }

    fn measure(&mut self) {
        self.along = std::iter::once(0.0)
            .chain(self.points.windows(2).scan(0.0, |s, w| {
                *s += dist(w[0], w[1]);
                Some(*s)
            }))
            .collect();
    }
}

#[derive(Debug, Clone, Default)]
pub struct Junction {
    pub at: P2,
    /// (edge, whether it starts here).
    pub ends: Vec<(usize, bool)>,
}

/// A bridge over another street.
#[derive(Debug, Clone, Copy)]
pub struct Crossing {
    pub along: f64,
    pub below: usize,
    pub below_along: f64,
}

/// A street for people only, a "calçadão". Shops look at it, and nothing else
/// here knows it: it has no traffic, no kerb and no markings.
#[derive(Debug, Clone)]
pub struct Mall {
    pub name: String,
    pub points: Vec<P2>,
}

impl Mall {
    /// Nearest point and how far it is.
    pub fn nearest(&self, p: P2) -> (P2, f64) {
        let pieces = self.points.windows(2).map(|w| {
            let (t, d) = project(p, w[0], w[1]);
            (lerp(w[0], w[1], t), d)
        });
        pieces
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((p, f64::MAX))
    }
}

/// Every way for people with a name of its own. Squares count by their outline,
/// which runs along the buildings around them.
fn malls_of(osm: &Osm) -> Vec<Mall> {
    // A street that lost its cars keeps its lanes in the survey, like the one between
    // the two buildings of the museum.
    let walked =
        |t: &Tags| t.is("highway", "pedestrian") || t.is("highway", "footway") && t.has("lanes");
    let is_mall = |t: &Tags| walked(t) && !t.yes("tunnel") && t.layer() == 0;
    osm.ways
        .iter()
        .filter(|w| is_mall(&w.tags))
        .filter_map(|w| {
            let points = osm.points(w);
            let name = w.tags.get("name")?.to_owned();
            (points.len() > 1).then_some(Mall { name, points })
        })
        .collect()
}

#[derive(Debug, Default, Clone)]
pub struct Network {
    pub edges: Vec<Edge>,
    pub nodes: Vec<Junction>,
    pub malls: Vec<Mall>,
    /// Malls by where they run, and the junctions where a street crosses.
    malls_near: Buckets,
    corners: Buckets,
    /// Bridges turned into crossings at street level.
    pub flattened: Vec<usize>,
    /// Edges by where their carriageway is.
    near: Buckets,
}

struct Kind {
    class: StreetClass,
    link: bool,
    express: bool,
}

fn kind_of(tags: &Tags) -> Option<Kind> {
    let highway = tags.get("highway")?;
    let (base, link) = match highway.strip_suffix("_link") {
        Some(base) => (base, true),
        None => (highway, false),
    };
    let class = match base {
        "motorway" | "trunk" => StreetClass::Trunk,
        "primary" => StreetClass::Primary,
        "secondary" => StreetClass::Secondary,
        "tertiary" => StreetClass::Tertiary,
        "unclassified" | "residential" | "living_street" => StreetClass::Residential,
        "service" => StreetClass::Service,
        _ => return None,
    };
    if tags.yes("tunnel") || tags.layer() < 0 || tags.yes("area") {
        return None;
    }
    // An avenue goes on under a footbridge or a station; a lane under a roof is
    // somebody's garage.
    if tags.yes("covered") && class > StreetClass::Tertiary {
        return None;
    }
    if class == StreetClass::Service {
        let private = tags.is_any("access", &["private", "no", "customers", "permit"]);
        let street = matches!(tags.get("service"), None | Some("alley"));
        if private || !street || tags.has("indoor") {
            return None;
        }
    }
    Some(Kind {
        class,
        link,
        express: highway == "motorway",
    })
}

/// Kerb to kerb. `width` when it makes sense, else lanes, else a figure that is
/// usual in São Paulo, where the lanes tag leaves out the parked cars.
fn width_of(tags: &Tags, kind: &Kind, one_way: bool) -> f64 {
    use StreetClass::{Primary, Residential, Secondary, Service, Tertiary, Trunk};
    let lanes = tags.number("lanes").filter(|n| (1.0..=8.0).contains(n));
    if tags.is("name", avenue::NAME) && one_way && lanes == Some(4.0) {
        return avenue::CARRIAGEWAY_M;
    }
    let (lane, least) = match (kind.class, kind.link) {
        (Service, _) => (2.8, if one_way { 4.0 } else { 4.6 }),
        (_, true) => (3.5, 4.8),
        (Trunk, _) => (3.4, 7.0),
        (Primary, _) => (3.35, 7.0),
        (Secondary, _) => (3.3, 7.0),
        (Tertiary, _) => (3.2, 7.2),
        (Residential, _) => (3.2, if one_way { 7.0 } else { 7.6 }),
    };
    if let Some(w) = tags.metres("width")
        && w >= 3.0
        && w >= lanes.unwrap_or(1.0) * 2.5
        && w < 40.0
    {
        return w;
    }
    let parked = |side: &str| {
        ["parking:both", side]
            .iter()
            .any(|k| tags.is_any(k, &["lane", "street_side", "half_on_kerb"]))
    };
    let parking =
        2.1 * f64::from(u8::from(parked("parking:left")) + u8::from(parked("parking:right")));
    match lanes {
        Some(n) => (n * lane + parking).clamp(least, 26.0),
        None => least,
    }
}

/// Only what the map measured: an expressway of the city has none.
fn shoulder_of(tags: &Tags, kind: &Kind, one_way: bool) -> f64 {
    tags.metres("shoulder:width")
        .filter(|_| kind.express && one_way)
        .map_or(0.0, |m| m.clamp(0.0, 3.5))
}

/// Kerb to kerb, for the ways that are streets.
pub fn usual_width(tags: &Tags) -> Option<f64> {
    let one_way = tags.has("oneway") && !tags.is("oneway", "no");
    kind_of(tags).map(|kind| width_of(tags, &kind, one_way))
}

struct Raw {
    way: i64,
    tags_name: String,
    class: StreetClass,
    link: bool,
    one_way: bool,
    lanes: u32,
    cobble: bool,
    express: bool,
    shoulder: f64,
    bridge: bool,
    layer: i32,
    sunk: Option<Sunk>,
    width: f64,
    ids: Vec<i64>,
}

impl Raw {
    fn joins(&self, other: &Self) -> bool {
        self.tags_name == other.tags_name
            && self.class == other.class
            && self.link == other.link
            && self.one_way == other.one_way
            && self.lanes == other.lanes
            && self.cobble == other.cobble
            && self.express == other.express
            && (self.shoulder - other.shoulder).abs() < 0.05
            && self.bridge == other.bridge
            && self.layer == other.layer
            && self.sunk == other.sunk
            && (self.width - other.width).abs() < 0.05
    }
}

fn collect(osm: &Osm) -> Vec<Raw> {
    let mut uses: HashMap<i64, u32> = HashMap::new();
    let mut picked: Vec<(&Way, Kind)> = Vec::new();
    for way in &osm.ways {
        if let Some(kind) = kind_of(&way.tags)
            && way.nodes.len() > 1
        {
            for (i, id) in way.nodes.iter().enumerate() {
                // An end always splits, so it weighs as two.
                let end = i == 0 || i + 1 == way.nodes.len();
                *uses.entry(*id).or_default() += if end { 2 } else { 1 };
            }
            picked.push((way, kind));
        }
    }
    let mut raw = Vec::new();
    for (way, kind) in picked {
        let tags = &way.tags;
        let sunk = match tags.get("sunk") {
            Some("open") => Some(Sunk::Open),
            Some("tube") => Some(Sunk::Tube),
            _ => None,
        };
        let reversed = tags.is("oneway", "-1");
        let one_way = reversed
            || tags.is_any("oneway", &["yes", "true", "1"])
            || tags.is_any("junction", &["roundabout", "circular"]);
        let shoulder = shoulder_of(tags, &kind, one_way);
        let width = width_of(tags, &kind, one_way) + shoulder;
        let lanes = tags
            .number("lanes")
            .filter(|n| (1.0..=8.0).contains(n))
            .map_or(if one_way { 1 } else { 2 }, |n| n as u32);
        let mut ids: Vec<i64> = way
            .nodes
            .iter()
            .copied()
            .filter(|id| osm.node(*id).is_some())
            .collect();
        ids.dedup();
        if reversed {
            ids.reverse();
        }
        let mut from = 0;
        for i in 1..ids.len() {
            if uses.get(&ids[i]).is_some_and(|n| *n > 1) || i + 1 == ids.len() {
                raw.push(Raw {
                    way: way.id,
                    tags_name: tags.get("name").unwrap_or_default().to_owned(),
                    class: kind.class,
                    link: kind.link,
                    one_way,
                    lanes,
                    cobble: tags.is_any(
                        "surface",
                        &["cobblestone", "sett", "paving_stones", "unhewn_cobblestone"],
                    ),
                    express: kind.express,
                    shoulder,
                    bridge: tags.yes("bridge"),
                    sunk,
                    layer: if sunk.is_some() {
                        // Everything else passes above.
                        -1
                    } else if tags.yes("bridge") {
                        tags.layer().max(1)
                    } else {
                        0
                    },
                    width,
                    ids: ids[from..=i].to_vec(),
                });
                from = i;
            }
        }
    }
    raw
}

/// Joins stretches that only met because the mapper split the way.
fn merge(mut raw: Vec<Raw>) -> Vec<Raw> {
    let ends = |raw: &[Raw]| {
        let mut map: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
        for (i, r) in raw.iter().enumerate() {
            map.entry(r.ids[0]).or_default().push(i);
            map.entry(r.ids[r.ids.len() - 1]).or_default().push(i);
        }
        map
    };
    let mut map = ends(&raw);
    let nodes: Vec<i64> = map.keys().copied().collect();
    for node in nodes {
        let Some([a, b]) = map
            .get(&node)
            .and_then(|e| <[usize; 2]>::try_from(e.as_slice()).ok())
        else {
            continue;
        };
        if a == b || !raw[a].joins(&raw[b]) {
            continue;
        }
        let last = |r: &Raw| r.ids[r.ids.len() - 1];
        let (first, second) = match (last(&raw[a]) == node, raw[b].ids[0] == node) {
            (true, true) => (a, b),
            (false, false) => (b, a),
            _ if raw[a].one_way => continue,
            // Two-way streets drawn towards each other: turn one around.
            (true, false) => {
                raw[b].ids.reverse();
                (a, b)
            }
            (false, true) => {
                raw[a].ids.reverse();
                (a, b)
            }
        };
        // A loop would swallow its own node.
        if raw[first].ids[0] == last(&raw[second]) {
            continue;
        }
        let tail = std::mem::take(&mut raw[second].ids);
        let far = tail[tail.len() - 1];
        raw[first].ids.extend_from_slice(&tail[1..]);
        map.remove(&node);
        if let Some(e) = map.get_mut(&far) {
            for i in e.iter_mut().filter(|i| **i == second) {
                *i = first;
            }
        }
    }
    raw.retain(|r| r.ids.len() > 1);
    raw
}

impl Network {
    /// `footprints` are the buildings: a service way that runs through one is
    /// an entrance, not a street.
    pub fn build(osm: &Osm, footprints: &[Vec<Vec<P2>>], index: &Buckets) -> Self {
        let mut raw = merge(collect(osm));
        let place = |id: &i64| osm.node(*id).map_or([0.0, 0.0], |n| n.at);
        raw.retain(|r| {
            if r.class != StreetClass::Service {
                return true;
            }
            let points: Vec<P2> = r.ids.iter().map(place).collect();
            let mut covered = 0;
            for w in points.windows(2) {
                let middle = lerp(w[0], w[1], 0.5);
                if index
                    .near(middle, 0.0)
                    .iter()
                    .any(|b| inside(middle, &footprints[*b]))
                {
                    covered += 1;
                }
            }
            covered * 4 < points.len()
        });
        drop_loose_service(&mut raw, &place);

        let mut nodes: Vec<Junction> = Vec::new();
        let mut known: HashMap<i64, usize> = HashMap::new();
        let mut edges = Vec::with_capacity(raw.len());
        for r in raw {
            let mut join = |id: i64| {
                *known.entry(id).or_insert_with(|| {
                    nodes.push(Junction {
                        at: place(&id),
                        ends: Vec::new(),
                    });
                    nodes.len() - 1
                })
            };
            let (start, end) = (join(r.ids[0]), join(r.ids[r.ids.len() - 1]));
            let mut points = Vec::new();
            let mut marks = Vec::new();
            let mut s = 0.0;
            for (i, id) in r.ids.iter().enumerate() {
                let p = place(id);
                if i > 0 {
                    let from = place(&r.ids[i - 1]);
                    let d = dist(from, p);
                    let n = (d / STEP_M).ceil().max(1.0) as usize;
                    points.extend((1..n).map(|k| lerp(from, p, k as f64 / n as f64)));
                    s += d;
                }
                points.push(p);
                marks.push((*id, s));
            }
            if s < 0.05 {
                continue;
            }
            let half = vec![r.width / 2.0; points.len()];
            let mut edge = Edge {
                way: r.way,
                name: r.tags_name,
                class: r.class,
                link: r.link,
                one_way: r.one_way,
                lanes: r.lanes,
                cobble: r.cobble,
                express: r.express,
                shoulder: r.shoulder,
                bridge: r.bridge,
                layer: r.layer,
                rail: false,
                sunk: r.sunk,
                start,
                end,
                points,
                along: Vec::new(),
                half,
                nodes: marks,
                onward: [None; 2],
                trim: [0.0; 2],
                landing: [0.0; 2],
            };
            edge.measure();
            nodes[start].ends.push((edges.len(), true));
            nodes[end].ends.push((edges.len(), false));
            edges.push(edge);
        }
        let mut network = Self {
            edges,
            nodes,
            ..Self::default()
        };
        network.pair_onward();
        network.reindex();
        network.fit_widths();
        network.reindex();
        network.raise_ramps();
        // Twice, for the stubs that became part of a bridge.
        for _ in 0..2 {
            network.lengthen_bridges();
            network.reindex();
        }
        network.shorten_viaducts();
        network.reindex();
        network.flatten_bridges();
        network.trim_junctions();
        network.land_bridges();
        network.malls = malls_of(osm);
        for (i, mall) in network.malls.iter().enumerate() {
            for w in mall.points.windows(2) {
                network.malls_near.insert(i, &Rect::around(w));
            }
        }
        for (i, node) in network.nodes.iter().enumerate() {
            if node.ends.len() > 2 {
                network.corners.insert(i, &Rect::around([&node.at]));
            }
        }
        network
    }

    /// Streets and tracks in one, for the ground both lie on. The streets keep
    /// their numbers; nothing joins the two.
    pub fn with_rails(&self, rails: Self) -> Self {
        let mut out = self.clone();
        let (edges, nodes) = (self.edges.len(), self.nodes.len());
        for node in rails.nodes {
            out.nodes.push(Junction {
                at: node.at,
                ends: node.ends.iter().map(|(i, s)| (i + edges, *s)).collect(),
            });
        }
        for mut e in rails.edges {
            e.rail = true;
            e.start += nodes;
            e.end += nodes;
            e.onward = e.onward.map(|o| o.map(|i| i + edges));
            out.edges.push(e);
        }
        out.reindex();
        out
    }

    /// The nearest mall within `reach`, with its nearest point.
    pub fn mall_near(&self, p: P2, reach: f64) -> Option<(usize, P2, f64)> {
        let near = self.malls_near.near(p, reach).into_iter().map(|i| {
            let (q, d) = self.malls[i].nearest(p);
            (i, q, d)
        });
        near.filter(|m| m.2 < reach)
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// Whether streets cross within `reach` of a point.
    pub fn at_corner(&self, p: P2, reach: f64) -> bool {
        let mut near = self.corners.near(p, reach).into_iter();
        near.any(|i| dist(self.nodes[i].at, p) < reach)
    }

    /// A ramp leaves a viaduct halfway along, up in the air, often without being
    /// marked as a bridge. It is one down to where it meets the streets.
    fn raise_ramps(&mut self) {
        for node in &self.nodes {
            let up = node.ends.iter().map(|(i, _)| &self.edges[*i]);
            let layers: Vec<i32> = up.filter(|e| e.bridge).map(|e| e.layer).collect();
            let Some(layer) = layers.iter().copied().max().filter(|_| layers.len() > 1) else {
                continue;
            };
            for (i, _) in &node.ends {
                let e = &mut self.edges[*i];
                if !e.bridge && e.link && (RAMP_M.0..RAMP_M.1).contains(&e.length()) {
                    e.bridge = true;
                    e.layer = layer;
                }
            }
        }
    }

    /// A long viaduct that starts right beside another street begins a little
    /// further on, where there is room, instead of not existing.
    fn shorten_viaducts(&mut self) {
        for i in 0..self.edges.len() {
            for slot in 0..2 {
                let e = &self.edges[i];
                let most = SHORTER_M.min(e.length() - VIADUCT_M);
                if !e.bridge || most <= 0.0 {
                    continue;
                }
                let node = [e.start, e.end][slot];
                let [a, b] = self.nodes[node].ends[..] else {
                    continue;
                };
                let next = if a.0 == i { b.0 } else { a.0 };
                let below = self.streets_below(i, slot);
                if self.edges[next].bridge || self.clear_of(&below, i, slot, LEAST_LANDING_M) {
                    continue;
                }
                let step = (1..)
                    .map(f64::from)
                    .take_while(|t| *t < most)
                    .find(|t| self.clear_of(&below, i, slot, *t + LEAST_LANDING_M));
                if let Some(t) = step {
                    let there = usize::from(self.edges[next].start != node);
                    self.shift_end(next, there, i, node, t);
                }
            }
        }
    }

    /// Mappers often end a bridge at the kerb of the street below, or even on
    /// it. A deck needs room to land, so it takes the metres that are missing
    /// from the street that follows.
    fn lengthen_bridges(&mut self) {
        for i in 0..self.edges.len() {
            if !self.edges[i].bridge {
                continue;
            }
            for slot in 0..2 {
                let node = [self.edges[i].start, self.edges[i].end][slot];
                let [a, b] = self.nodes[node].ends[..] else {
                    continue;
                };
                let next = if a.0 == i { b.0 } else { a.0 };
                let below = self.streets_below(i, slot);
                if self.edges[next].bridge || self.clear_of(&below, i, slot, LEAST_LANDING_M) {
                    continue;
                }
                let o = &self.edges[next];
                let there = usize::from(o.start != node);
                let step = (0..80)
                    .map(|k| f64::from(k) * 0.5)
                    .take_while(|t| t + 12.0 < o.length())
                    .find(|t| self.clear_of(&below, next, there, *t));
                if let Some(t) = step {
                    self.shift_end(i, slot, next, node, t + LEAST_LANDING_M);
                } else if self.edges[next].length() < STUB_M {
                    let layer = self.edges[i].layer;
                    let stub = &mut self.edges[next];
                    (stub.bridge, stub.layer) = (true, layer);
                }
            }
        }
    }

    /// Streets a bridge crosses soon after one of its ends, with what goes
    /// straight on from them. Further along it is high enough for a street to
    /// run right beside it down here.
    fn streets_below(&self, bridge: usize, slot: usize) -> Vec<usize> {
        let length = self.edges[bridge].length();
        let from_end = |s: f64| if slot == 0 { s } else { length - s };
        let mut out: Vec<usize> = self
            .crossings_below(bridge)
            .iter()
            .filter(|c| from_end(c.along) < CLIMB_M)
            .map(|c| c.below)
            .collect();
        // What climbs to meet the street the bridge lands on is no longer below.
        let e = &self.edges[bridge];
        let landing: Vec<usize> = [e.start, e.end]
            .iter()
            .flat_map(|n| &self.nodes[*n].ends)
            .flat_map(|(i, _)| [self.edges[*i].start, self.edges[*i].end])
            .collect();
        let climbs = |i: &usize| {
            let o = &self.edges[*i];
            landing.contains(&o.start) || landing.contains(&o.end)
        };
        let more: Vec<usize> = out
            .iter()
            .flat_map(|i| self.edges[*i].onward)
            .flatten()
            .filter(|i| !climbs(i))
            .collect();
        out.extend(
            more.into_iter()
                .filter(|i| *i != bridge && !self.edges[*i].bridge),
        );
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Whether the full width of an edge, at a distance from one of its ends,
    /// keeps the room a landing needs from other streets.
    fn clear_of(&self, others: &[usize], edge: usize, slot: usize, from_end: f64) -> bool {
        self.keeps_off(others, edge, slot, from_end, |_| LANDING_ROOM_M)
    }

    /// The same, with so much room that no node of the grid carries both the
    /// landing and one of the streets, which would pull the landing down to it.
    fn apart_from(&self, others: &[usize], edge: usize, slot: usize, from_end: f64) -> bool {
        self.keeps_off(others, edge, slot, from_end, |[x, z]| {
            // Twice the reach of the triangles around a node that way.
            let reach = 2.0 * CELL_M * x.abs().max(z.abs()).max((x + z).abs());
            reach.max(LANDING_ROOM_M)
        })
    }

    fn keeps_off(
        &self,
        others: &[usize],
        edge: usize,
        slot: usize,
        from_end: f64,
        room: impl Fn(P2) -> f64,
    ) -> bool {
        let e = &self.edges[edge];
        let (p, d, half) = e.at(if slot == 0 {
            from_end
        } else {
            e.length() - from_end
        });
        let n = crate::geo::right(d);
        others.iter().filter(|j| **j != edge).all(|j| {
            let o = &self.edges[*j];
            [-1.0, 0.0, 1.0].iter().all(|k| {
                let q = crate::geo::add(p, crate::geo::mul(n, k * half));
                let (s, d) = o.nearest(q);
                let (there, _, width) = o.at(s);
                d - width >= room(unit(sub(there, q)))
            })
        })
    }

    /// A bridge that has to land right beside, or on, the street it crosses has
    /// no room for a deck on this grid. It becomes a crossing at street level.
    fn flatten_bridges(&mut self) {
        loop {
            let hopeless: Vec<usize> = (0..self.edges.len())
                .filter(|i| self.edges[*i].bridge)
                .filter(|i| {
                    let e = &self.edges[*i];
                    [e.start, e.end]
                        .into_iter()
                        .enumerate()
                        .any(|(slot, node)| {
                            let lands = self.nodes[node]
                                .ends
                                .iter()
                                .any(|(j, _)| !self.edges[*j].bridge);
                            let below = self.streets_below(*i, slot);
                            lands && !self.clear_of(&below, *i, slot, LEAST_LANDING_M)
                        })
                })
                .collect();
            if hopeless.is_empty() {
                return;
            }
            for i in hopeless {
                self.unhook(i);
                self.edges[i].bridge = false;
                self.edges[i].layer = 0;
                self.flattened.push(i);
            }
        }
    }

    /// A ramp with nowhere to land leaves the viaduct it hangs from, or that
    /// would have to come down with it.
    fn unhook(&mut self, ramp: usize) {
        if !self.edges[ramp].link {
            return;
        }
        for slot in 0..2 {
            let node = [self.edges[ramp].start, self.edges[ramp].end][slot];
            let up = |(i, _): &&(usize, bool)| *i != ramp && self.edges[*i].bridge;
            if self.nodes[node].ends.iter().filter(up).count() < 2 {
                continue;
            }
            let at = self.nodes[node].at;
            self.nodes[node].ends.retain(|(i, _)| *i != ramp);
            self.nodes.push(Junction {
                at,
                ends: vec![(ramp, slot == 0)],
            });
            let alone = self.nodes.len() - 1;
            let e = &mut self.edges[ramp];
            *(if slot == 0 { &mut e.start } else { &mut e.end }) = alone;
            e.onward[slot] = None;
        }
    }

    /// Moves a node `by` metres into `next`, for the benefit of edge `i`.
    fn shift_end(&mut self, i: usize, slot: usize, next: usize, node: usize, by: f64) {
        let mut other = self.edges[next].clone();
        let starts = other.start == node;
        if !starts {
            other.reverse();
        }
        let (at, _, half) = other.at(by);
        let split = other.along.partition_point(|a| *a < by - 0.5).max(1);
        let after = other.along.partition_point(|a| *a <= by + 0.5);
        let mut points = other.points[1..split].to_vec();
        let mut halves = other.half[1..split].to_vec();
        points.push(at);
        halves.push(half);
        other.points.splice(..after, [at]);
        other.half.splice(..after, [half]);
        let (mut moved, mut kept) = (Vec::new(), Vec::new());
        for (id, s) in other.nodes.drain(..) {
            if s <= by {
                moved.push((id, s))
            } else {
                kept.push((id, s - by))
            }
        }
        other.nodes = kept;
        other.measure();
        if !starts {
            other.reverse();
        }
        self.edges[next] = other;
        let e = &mut self.edges[i];
        if slot == 0 {
            e.reverse();
        }
        let length = e.length();
        e.points.append(&mut points);
        e.half.append(&mut halves);
        e.nodes
            .extend(moved.into_iter().map(|(id, s)| (id, s + length)));
        e.measure();
        if slot == 0 {
            e.reverse();
        }
        self.nodes[node].at = at;
    }

    /// A bridge meets the ground at a node it shares with an ordinary street.
    /// The first metres stay ground unless something already passes below.
    fn land_bridges(&mut self) {
        let mut all = vec![[0.0; 2]; self.edges.len()];
        for (i, e) in self.edges.iter().enumerate().filter(|(_, e)| e.bridge) {
            for (slot, node) in [e.start, e.end].into_iter().enumerate() {
                if !self.nodes[node]
                    .ends
                    .iter()
                    .any(|(j, _)| !self.edges[*j].bridge)
                {
                    continue;
                }
                let below = self.streets_below(i, slot);
                let most = 10.0f64.min(e.length() * 0.3);
                let mut clear = LEAST_LANDING_M;
                while clear + 0.5 <= most && self.apart_from(&below, i, slot, clear + 0.5) {
                    clear += 0.5;
                }
                all[i][slot] = clear;
            }
        }
        for (e, landing) in self.edges.iter_mut().zip(all) {
            e.landing = landing;
        }
    }

    /// Where the centreline of a bridge crosses streets of a lower layer.
    pub fn crossings_below(&self, bridge: usize) -> Vec<Crossing> {
        let e = &self.edges[bridge];
        let mut out = Vec::new();
        for (k, w) in e.points.windows(2).enumerate() {
            for j in self.near.query(&Rect::around(w)) {
                let o = &self.edges[j];
                let touching = [o.start, o.end]
                    .iter()
                    .any(|n| [e.start, e.end].contains(n));
                // A tube is so far down that nobody has to make way for it.
                if o.layer >= e.layer || touching || o.sunk == Some(Sunk::Tube) {
                    continue;
                }
                for (m, v) in o.points.windows(2).enumerate() {
                    let (r, s) = (sub(w[1], w[0]), sub(v[1], v[0]));
                    let det = crate::geo::cross(r, s);
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let gap = sub(v[0], w[0]);
                    let (t, u) = (
                        crate::geo::cross(gap, s) / det,
                        crate::geo::cross(gap, r) / det,
                    );
                    if (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u) {
                        out.push(Crossing {
                            along: e.along[k] + t * (e.along[k + 1] - e.along[k]),
                            below: j,
                            below_along: o.along[m] + u * (o.along[m + 1] - o.along[m]),
                        });
                    }
                }
            }
        }
        out
    }

    fn reindex(&mut self) {
        self.near = Buckets::default();
        for (i, e) in self.edges.iter().enumerate() {
            // Piece by piece, or a long diagonal street would be near everything.
            for (k, w) in e.points.windows(2).enumerate() {
                let reach = e.half[k].max(e.half[k + 1]);
                self.near.insert(i, &Rect::around(w).grown(reach));
            }
        }
    }

    /// Edges whose carriageway may be within `reach` of the point.
    pub fn near(&self, p: P2, reach: f64) -> Vec<usize> {
        self.near.near(p, reach)
    }

    /// Whether the point is on a carriageway of this level, with a margin.
    pub fn on_carriageway(&self, p: P2, margin: f64, bridge: bool) -> bool {
        self.near(p, margin.max(0.0)).into_iter().any(|i| {
            let e = &self.edges[i];
            e.bridge == bridge && {
                let (s, d) = e.nearest(p);
                d < e.at(s).2 + margin
            }
        })
    }

    /// Direction leaving the node along the edge, read a few metres in.
    fn leaving(&self, (edge, starts): (usize, bool)) -> P2 {
        let e = &self.edges[edge];
        let reach = 6.0f64.min(e.length());
        let (from, to) = if starts {
            (e.points[0], e.at(reach).0)
        } else {
            (e.points[e.points.len() - 1], e.at(e.length() - reach).0)
        };
        unit(sub(to, from))
    }

    fn pair_onward(&mut self) {
        for n in 0..self.nodes.len() {
            let ends = self.nodes[n].ends.clone();
            let mut pairs = Vec::new();
            for (i, a) in ends.iter().enumerate() {
                for b in &ends[i + 1..] {
                    let straight = -dot(self.leaving(*a), self.leaving(*b));
                    let (ea, eb) = (&self.edges[a.0], &self.edges[b.0]);
                    // One-way traffic must be able to go through.
                    let flows = !(ea.one_way && eb.one_way && a.1 == b.1);
                    if a.0 == b.0 || !flows || straight < 0.75 {
                        continue;
                    }
                    let same = !ea.name.is_empty() && ea.name == eb.name;
                    let kin = ea.class == eb.class && ea.link == eb.link;
                    let score =
                        straight + if same { 1.0 } else { 0.0 } + if kin { 0.3 } else { 0.0 };
                    pairs.push((score, *a, *b));
                }
            }
            pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
            for (_, a, b) in pairs {
                let slot = |starts: bool| usize::from(!starts);
                if self.edges[a.0].onward[slot(a.1)].is_none()
                    && self.edges[b.0].onward[slot(b.1)].is_none()
                {
                    self.edges[a.0].onward[slot(a.1)] = Some(b.0);
                    self.edges[b.0].onward[slot(b.1)] = Some(a.0);
                }
            }
        }
    }

    /// Leaves room for the median between opposite carriageways and tapers
    /// every change of width.
    fn fit_widths(&mut self) {
        let mut fitted: Vec<Vec<f64>> = Vec::with_capacity(self.edges.len());
        for (i, e) in self.edges.iter().enumerate() {
            let mut half = e.half.clone();
            if e.one_way && !e.link && e.class <= StreetClass::Tertiary {
                let least = f64::from(e.lanes) * 2.7 / 2.0;
                for (k, h) in half.iter_mut().enumerate() {
                    let (p, dir, _) = e.at(e.along[k]);
                    for j in self.near(p, 26.0) {
                        let o = &self.edges[j];
                        if j == i
                            || !o.one_way
                            || o.link
                            || o.bridge != e.bridge
                            || o.name != e.name
                        {
                            continue;
                        }
                        let (s, d) = o.nearest(p);
                        let (_, other, other_half) = o.at(s);
                        let beside = s > 0.5 && s < o.length() - 0.5;
                        if beside && dot(dir, other) < -0.9 && d < *h + other_half + MEDIAN_M {
                            let share = e.half[k] / (e.half[k] + other_half);
                            *h = h.min(((d - MEDIAN_M) * share).max(least));
                        }
                    }
                }
            }
            fitted.push(half);
        }
        for (e, half) in self.edges.iter_mut().zip(fitted) {
            e.half = half;
        }
        // Tapers: no point may be wider than a neighbour plus the taper, also
        // across nodes. A few sweeps settle chains of short edges.
        for _ in 0..6 {
            for i in 0..self.edges.len() {
                for (slot, onward) in self.edges[i].onward.into_iter().enumerate() {
                    let Some(j) = onward else { continue };
                    let node = [self.edges[i].start, self.edges[i].end][slot];
                    let end_of = |e: &Edge| if e.start == node { 0 } else { e.half.len() - 1 };
                    let (a, b) = (end_of(&self.edges[i]), end_of(&self.edges[j]));
                    let h = self.edges[i].half[a].min(self.edges[j].half[b]);
                    self.edges[i].half[a] = h;
                    self.edges[j].half[b] = h;
                }
                let e = &mut self.edges[i];
                for k in 1..e.half.len() {
                    e.half[k] =
                        e.half[k].min(e.half[k - 1] + TAPER * (e.along[k] - e.along[k - 1]));
                }
                for k in (1..e.half.len()).rev() {
                    e.half[k - 1] =
                        e.half[k - 1].min(e.half[k] + TAPER * (e.along[k] - e.along[k - 1]));
                }
            }
        }
    }

    /// How far each end lies inside other streets.
    fn trim_junctions(&mut self) {
        let mut trims = Vec::with_capacity(self.edges.len());
        for (i, e) in self.edges.iter().enumerate() {
            let mut trim = [0.0; 2];
            for (slot, t) in trim.iter_mut().enumerate() {
                let node = [e.start, e.end][slot];
                let reach = e.length().min(40.0);
                let mut s = 0.0;
                while s < reach {
                    let (p, dir, half) = e.at(if slot == 0 { s } else { e.length() - s });
                    let side = crate::geo::right(dir);
                    let covered = [-0.9, 0.0, 0.9].iter().any(|k| {
                        let q = crate::geo::add(p, crate::geo::mul(side, k * half));
                        self.near(q, 0.0).into_iter().any(|j| {
                            let o = &self.edges[j];
                            if j == i || e.onward[slot] == Some(j) || o.bridge != e.bridge {
                                return false;
                            }
                            let (at, d) = o.nearest(q);
                            let (_, other, other_half) = o.at(at);
                            let meets = o.start == node || o.end == node;
                            // Side by side is not a junction.
                            d < other_half && (meets || dot(dir, other).abs() < 0.9)
                        })
                    });
                    if !covered && s > 0.0 {
                        break;
                    }
                    s += 0.5;
                }
                *t = s;
            }
            trims.push(trim);
        }
        for (e, trim) in self.edges.iter_mut().zip(trims) {
            e.trim = trim;
        }
    }
}

/// Service ways that do not reach a street, or barely exist, are courtyards.
fn drop_loose_service(raw: &mut Vec<Raw>, place: &impl Fn(&i64) -> P2) {
    loop {
        let mut degree: HashMap<i64, (u32, u32)> = HashMap::new();
        for r in raw.iter() {
            for id in [r.ids[0], r.ids[r.ids.len() - 1]] {
                let d = degree.entry(id).or_default();
                d.0 += 1;
                d.1 += u32::from(r.class != StreetClass::Service);
            }
        }
        // Streets that pass through without ending count too: `collect` has
        // already split them at every shared node.
        let before = raw.len();
        raw.retain(|r| {
            if r.class != StreetClass::Service {
                return true;
            }
            let length: f64 = r
                .ids
                .windows(2)
                .map(|w| dist(place(&w[0]), place(&w[1])))
                .sum();
            let at = |id: i64| degree.get(&id).copied().unwrap_or_default();
            let ends = [at(r.ids[0]), at(r.ids[r.ids.len() - 1])];
            let connected = ends.iter().filter(|e| e.0 > 1).count();
            // A dead end must be long enough to be worth driving into.
            connected == 2 || (connected == 1 && length > 35.0)
        });
        if raw.len() == before {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::Projection;

    fn network(ways: &str) -> Network {
        // 0.001 degrees is about 111 m near the equator.
        let mut xml = String::from("<osm>");
        for (id, x, z) in [
            (1, 0.0, 0.0),
            (2, 1.0, 0.0),
            (3, 2.0, 0.0),
            (4, 1.0, 1.0),
            (5, 1.0, -1.0),
            (6, 3.0, 0.0),
        ] {
            xml += &format!(
                r#"<node id="{id}" lat="{}" lon="{}"/>"#,
                -z * 0.001,
                x * 0.001
            );
        }
        xml += ways;
        xml += "</osm>";
        let osm = Osm::parse(&xml, Projection::new(0.0, 0.0)).unwrap_or_default();
        Network::build(&osm, &[], &Buckets::default())
    }

    #[test]
    fn an_avenue_goes_on_under_a_roof_and_a_lane_does_not() {
        let of = |highway: &str| {
            let net = network(&format!(
                r#"<way id="1"><nd ref="1"/><nd ref="2"/><tag k="highway" v="{highway}"/><tag k="covered" v="yes"/></way>"#
            ));
            net.edges.len()
        };
        assert_eq!([of("trunk"), of("tertiary_link")], [1, 1]);
        assert_eq!([of("residential"), of("service")], [0, 0]);
    }

    #[test]
    fn crossing_streets_split_and_mapper_splits_heal() {
        let net = network(
            r#"<way id="1"><nd ref="1"/><nd ref="2"/><nd ref="3"/><tag k="highway" v="primary"/><tag k="name" v="A"/></way>
               <way id="2"><nd ref="4"/><nd ref="2"/><nd ref="5"/><tag k="highway" v="residential"/></way>
               <way id="3"><nd ref="3"/><nd ref="6"/><tag k="highway" v="primary"/><tag k="name" v="A"/></way>"#,
        );
        assert_eq!(net.edges.len(), 4);
        let a: Vec<_> = net.edges.iter().filter(|e| e.name == "A").collect();
        assert_eq!(a.len(), 2);
        // Ways 1 and 3 became one street of 222 m past the crossing.
        assert!(a.iter().any(|e| (e.length() - 222.0).abs() < 2.0));
        assert!(a.iter().all(|e| e.onward.iter().flatten().count() == 1));
        // The side street starts half an avenue away from the node.
        let side = net.edges.iter().find(|e| e.name.is_empty());
        assert!(side.is_some_and(|e| e.trim.iter().any(|t| (3.4..4.6).contains(t))));
    }

    #[test]
    fn one_way_follows_the_traffic_and_tunnels_disappear() {
        let net = network(
            r#"<way id="1"><nd ref="1"/><nd ref="2"/><tag k="highway" v="tertiary"/><tag k="oneway" v="-1"/></way>
               <way id="2"><nd ref="2"/><nd ref="3"/><tag k="highway" v="primary"/><tag k="tunnel" v="yes"/></way>
               <way id="3"><nd ref="4"/><nd ref="5"/><tag k="highway" v="service"/><tag k="service" v="parking_aisle"/></way>"#,
        );
        assert_eq!(net.edges.len(), 1);
        assert!(net.edges[0].one_way);
        assert!(net.edges[0].points[0][0] > 100.0);
    }
}
