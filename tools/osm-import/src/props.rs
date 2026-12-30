//! Street furniture and trees. Every candidate is tested against the same
//! polygons the ground is made of, so nothing stands on a carriageway.

use std::collections::{BTreeMap, HashMap};

use dc_world::{BLANK, GATE_HALF_M, NO_LABEL, NameTable, Prop, PropKind, StreetClass};

use crate::avenue::{self, Median};
use crate::buildings::{AUGUSTA, Buildings, is_nightlife};
use crate::canopy::Canopy;
use crate::decks::Decks;
use crate::geo::{P2, Rect, Region, add, dist, draw, inside, mul, right, sub, unit, yaw_of};
use crate::ground::{KERB_M, Partition, ROSE_GARDEN, is_green, is_paved_square, sidewalk_width};
use crate::markings::{Plan, inside_junction};
use crate::osm::Osm;
use crate::paving::CycleLanes;
use crate::poly;
use crate::shrink::{Greens, Row};
use crate::station::Station;
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;
use crate::wires::{Pole, Wires};
use crate::woods::Woods;
use crate::yards::Yards;
use crate::{old_town, plates, signs};

/// From the kerb to the middle of a post.
const POST_M: f64 = 0.7;
/// From the kerb to a trunk; the limit asked for is 1.2 m.
const TRUNK_M: f64 = 1.3;
/// The same for the columns of the avenue.
const COLUMN_M: f64 = 0.42;
/// Before a name written from the foot of a column up, in the table of names:
/// `street_names.gd` gives it one line as wide as its cell.
const UPRIGHT: char = '|';
const LIGHT_EVERY_M: f64 = 32.0;
/// Avenues with the cables underground.
const BURIED: [&str; 1] = [avenue::NAME];
/// Where paper lanterns on red posts light the street.
const LANTERN_STREETS: [&str; 6] = [
    "Rua Galvão Bueno",
    "Viaduto Cidade de Osaka",
    "Rua dos Estudantes",
    "Rua da Glória",
    "Rua Thomáz Gonzaga",
    "Praça da Liberdade",
];
/// From the edge of a cycle lane to anything that stands.
const CYCLE_ROOM_M: f64 = 0.25;
/// Carriageways at least this wide are lit from both sides.
const WIDE_M: f64 = 10.5;

struct Cell {
    road: Vec<Vec<P2>>,
    grass: Vec<Vec<P2>>,
    pavement: Vec<Vec<P2>>,
    wood: Vec<Vec<P2>>,
    path: Vec<Vec<P2>>,
}

/// What a candidate is tested against.
pub struct Site<'a> {
    cells: HashMap<(i32, i32), Cell>,
    region: Region,
    houses: &'a Buildings,
    decks: &'a Decks,
    lanes: &'a CycleLanes,
    yards: &'a Yards,
    woods: &'a Woods,
}

pub fn block_of(p: P2) -> (i32, i32) {
    let id = dc_world::BlockId::containing(p[0] as f32, p[1] as f32);
    (id.x, id.z)
}

impl<'a> Site<'a> {
    pub fn new(scene: &Scene<'a>) -> Self {
        let &Scene {
            parts,
            region,
            houses,
            decks,
            lanes,
            yards,
            woods,
            ..
        } = scene;
        let rings = |s: &poly::Shapes| s.iter().flat_map(poly::to_rings).collect::<Vec<_>>();
        let cells = region
            .blocks()
            .zip(parts)
            .map(|(id, part)| {
                (
                    (id.x, id.z),
                    Cell {
                        road: rings(&part.road),
                        grass: rings(&part.grass),
                        pavement: rings(&part.pavement),
                        wood: rings(&part.wood),
                        path: rings(&part.path),
                    },
                )
            })
            .collect();
        Self {
            cells,
            region,
            houses,
            decks,
            lanes,
            yards,
            woods,
        }
    }

    /// Square cells over the whole map, each with a number of its own and its
    /// corner. Counted from a fixed place: what grows in them stays the same
    /// when the map gets larger.
    fn grid(&self, step: f64) -> impl Iterator<Item = (u64, P2)> + use<> {
        const FROM: P2 = [-1536.0, -1280.0];
        let r = self.region.rect();
        let range = move |axis: usize| {
            let at = |v: f64| ((v - FROM[axis]) / step).floor() as i64;
            at(r.min[axis])..at(r.max[axis])
        };
        range(1).flat_map(move |j| {
            range(0).map(move |i| {
                let number = |v: i64| (v as u64) & 0xff_ffff;
                let corner = [FROM[0] + i as f64 * step, FROM[1] + j as f64 * step];
                (number(j) << 24 | number(i), corner)
            })
        })
    }

    /// Sidewalk with nothing solid within `margin`.
    pub fn walkable(&self, p: P2, margin: f64) -> bool {
        self.region.holds(p, 3.0)
            && self
                .cells
                .get(&block_of(p))
                .is_some_and(|c| inside(p, &c.pavement))
            && !self.houses.blocked(p, margin)
            && !self.decks.covers(p, margin + 0.5)
            && !self.woods.blocked(p, margin)
            && !old_town::taken(p)
    }

    /// On a path through a park, or on the sidewalk it leads to.
    pub fn strollable(&self, p: P2, margin: f64) -> bool {
        let path = |c: &Cell| inside(p, &c.path);
        self.walkable(p, margin)
            || (self.region.holds(p, 3.0)
                && self.cells.get(&block_of(p)).is_some_and(path)
                && !self.houses.blocked(p, margin)
                && !self.woods.blocked(p, margin))
    }

    fn in_wood(&self, p: P2) -> bool {
        self.cells
            .get(&block_of(p))
            .is_some_and(|c| inside(p, &c.wood))
    }

    pub fn on_road(&self, p: P2) -> bool {
        self.cells
            .get(&block_of(p))
            .is_none_or(|c| inside(p, &c.road))
    }

    fn on_grass(&self, p: P2) -> bool {
        self.cells
            .get(&block_of(p))
            .is_some_and(|c| inside(p, &c.grass))
    }

    /// Ground with no carriageway within `kerb`, no building within `wall`, no
    /// cycle lane beside it and no bridge above.
    pub fn free(&self, p: P2, kerb: f64, wall: f64) -> bool {
        self.region.holds(p, 2.0)
            && !self.on_road(p)
            && (0..16).all(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 16.0).sin_cos();
                !self.on_road(add(p, [kerb * c, kerb * s]))
            })
            && !self.houses.blocked(p, wall)
            && !self.yards.blocked(p, wall.min(0.7))
            && !self.decks.covers(p, 2.5)
            && !self.woods.blocked(p, wall.min(0.7))
            && !old_town::taken(p)
            && self.lanes.clear(p, CYCLE_ROOM_M)
    }

    /// On the raised track of the map's cycle lanes, clear of the roads.
    fn on_track(&self, p: P2) -> bool {
        self.region.holds(p, 2.0)
            && !self.lanes.clear(p, 0.0)
            && !self.decks.covers(p, 1.0)
            && (0..8).all(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 8.0).sin_cos();
                !self.on_road(add(p, [0.1 * c, 0.1 * s]))
            })
    }

    /// Distance from the centreline to the real kerb, which junction corners
    /// and tapers move away from the nominal width.
    pub fn kerb(&self, p: P2, outward: P2, half: f64) -> Option<f64> {
        let at = |o: f64| add(p, mul(outward, o));
        let mut o = (half - 0.6).max(0.0);
        if !self.on_road(at(o)) {
            return None;
        }
        while self.on_road(at(o)) {
            o += 0.1;
            if o > half + 3.0 {
                return None;
            }
        }
        Some(o - 0.05)
    }
}

/// Everything placed so far, to keep distances.
#[derive(Default)]
pub struct Placed {
    props: Vec<(P2, Prop)>,
    near: HashMap<(i32, i32), Vec<usize>>,
    /// The poles of each stretch of street, in order.
    rows: Vec<Vec<Pole>>,
}

impl Placed {
    const CELL: f64 = 16.0;

    fn key(p: P2) -> (i32, i32) {
        (
            (p[0] / Self::CELL).floor() as i32,
            (p[1] / Self::CELL).floor() as i32,
        )
    }

    /// Whether anything of a kind listed is closer than its distance (≤ 16 m).
    pub fn crowded(&self, p: P2, limits: &[(PropKind, f64)]) -> bool {
        let (i, j) = Self::key(p);
        (i - 1..=i + 1).any(|i| {
            (j - 1..=j + 1).any(|j| {
                self.near.get(&(i, j)).is_some_and(|list| {
                    list.iter().any(|k| {
                        let (q, prop) = &self.props[*k];
                        limits
                            .iter()
                            .any(|(kind, d)| *kind == prop.kind && dist(p, *q) < *d)
                    })
                })
            })
        })
    }

    pub fn put(&mut self, kind: PropKind, p: P2, y: f64, facing: P2, scale: f64) {
        self.near
            .entry(Self::key(p))
            .or_default()
            .push(self.props.len());
        let prop = Prop {
            kind,
            position: [0.0, y as f32, 0.0],
            yaw: yaw_of(facing),
            scale: scale as f32,
            labels: BLANK,
            phase: None,
        };
        self.props.push((p, prop));
    }

    /// Writes on what was put last.
    pub fn label(&mut self, labels: [u16; 2]) {
        if let Some((_, prop)) = self.props.last_mut() {
            prop.labels = labels;
        }
    }

    /// In the order they were put.
    pub fn of_kind(&mut self, kind: PropKind) -> impl Iterator<Item = &mut Prop> {
        let all = self.props.iter_mut().map(|(_, prop)| prop);
        all.filter(move |p| p.kind == kind)
    }
}

/// Everything that is already in place when the props come.
pub struct Scene<'a> {
    pub net: &'a Network,
    pub osm: &'a Osm,
    pub parts: &'a [Partition],
    pub region: Region,
    pub houses: &'a Buildings,
    pub decks: &'a Decks,
    pub terrain: &'a Terrain,
    pub plan: &'a Plan,
    pub median: &'a Median,
    pub lanes: &'a CycleLanes,
    pub yards: &'a Yards,
    pub woods: &'a Woods,
    pub greens: Option<Greens>,
    pub canopy: Option<&'a Canopy>,
}

/// Props by block, positions relative to its corner.
pub type ByBlock = BTreeMap<(i32, i32), Vec<Prop>>;

/// What `place` leaves behind.
pub struct Set {
    pub props: ByBlock,
    pub wires: Wires,
    /// What the plates at the corners say.
    pub names: NameTable,
    pub plates: plates::Count,
    pub signs: signs::Count,
}

pub fn place(scene: &Scene, station: Option<&Station>) -> Set {
    let &Scene {
        net,
        osm,
        houses,
        terrain,
        plan,
        woods,
        region,
        ..
    } = scene;
    let site = Site::new(scene);
    let ground = |p: P2| terrain.height(p) + KERB_M;
    let mut placed = Placed::default();

    let columns = traffic_lights(net, plan, &site, &ground, &mut placed);
    on_the_median(scene.median, &site, &ground, &mut placed);
    bus_stops(net, osm, &site, &ground, &mut placed);
    for (i, e) in net.edges.iter().enumerate() {
        street_lights(net, i, e, terrain, plan, &site, &mut placed);
    }
    gates(net, osm, &site, &ground, &mut placed);
    for thing in old_town::planted() {
        if region.holds(thing.at, 2.0) {
            let turn = draw(thing.at[0].to_bits(), 7) * std::f64::consts::TAU;
            let facing = [turn.cos(), turn.sin()];
            placed.put(thing.kind, thing.at, ground(thing.at), facing, thing.scale);
        }
    }
    if let Some(greens) = scene.greens {
        palms(greens.palms, &site, &ground, &mut placed);
    }
    if let Some(canopy) = scene.canopy {
        measured_trees(canopy, region, &site, &ground, &mut placed);
    }
    mapped_trees(osm, &site, &ground, &mut placed);
    for (i, e) in net.edges.iter().enumerate().filter(|(_, e)| !e.bridge) {
        poles(i, e, plan, &site, &ground, &mut placed);
        // Where they were measured, a street without trees has none.
        if scene.canopy.is_none() {
            street_trees(net, i, e, plan, &site, &ground, &mut placed);
        }
    }
    park_furniture(woods, &site, &ground, &mut placed);
    match scene.canopy {
        Some(canopy) => edge_of_the_wood(canopy, net, &site, &ground, &mut placed),
        None => {
            forest(woods, &site, &ground, &mut placed);
            park_trees(osm, scene.greens, &site, &ground, &mut placed);
        }
    }
    // Last, so that what a car can knock over never takes a tree's place. What
    // is there to be read goes before the rest.
    let (names, plates) = plates::place(scene, &site, &ground, &mut placed, &columns);
    for (prop, text) in placed.of_kind(PropKind::Column).zip(&columns) {
        prop.labels[0] = names.find(text).unwrap_or(NO_LABEL);
    }
    let signs = signs::place(scene, &site, &ground, &mut placed);
    for (i, e) in net.edges.iter().enumerate().filter(|(_, e)| !e.bridge) {
        clutter(net, i, e, plan, &site, &ground, &mut placed);
    }
    let station = station.map_or_else(Vec::new, Station::lamps);
    for (p, y) in houses.ceiling_lights().into_iter().chain(station) {
        placed.put(PropKind::Downlight, p, y, [0.0, -1.0], 1.0);
    }
    for (p, y, color) in houses.neon_lights(net, terrain) {
        // Not over a carriageway, where nothing would hold it.
        if !site.on_road(p) {
            placed.put(PropKind::Neon, p, y, [0.0, -1.0], f64::from(color));
        }
    }

    let wires = Wires::string(&placed.rows, houses);
    // Only now: until here they are lamps like any other to what keeps away.
    for (p, prop) in &mut placed.props {
        let lit = |i: usize| LANTERN_STREETS.contains(&net.edges[i].name.as_str());
        let near = || nearest_edge(net, *p, 14.0, |_| true);
        if prop.kind == PropKind::StreetLight && near().is_some_and(lit) {
            prop.kind = PropKind::Lantern;
        }
        let avenue = |i: usize| avenue::is_avenue(&net.edges[i]);
        if prop.kind == PropKind::StreetLight && near().is_some_and(avenue) {
            prop.kind = PropKind::AvenueLight;
        }
        if prop.kind == PropKind::StreetLight
            && let Some(kind) = near().and_then(|i| old_town::lamp_of(&net.edges[i].name))
        {
            prop.kind = kind;
        }
    }
    let mut props = ByBlock::new();
    for (p, mut prop) in placed.props {
        let id = dc_world::BlockId::containing(p[0] as f32, p[1] as f32);
        let (x, z) = id.origin();
        prop.position[0] = (p[0] - f64::from(x)) as f32;
        prop.position[2] = (p[1] - f64::from(z)) as f32;
        props.entry((id.x, id.z)).or_default().push(prop);
    }
    Set {
        props,
        wires,
        names,
        plates,
        signs,
    }
}

/// At the stop line, on the right-hand kerb; wide roads get one on each side. The
/// avenue has its black columns, and what is written on each comes back.
fn traffic_lights(
    net: &Network,
    plan: &Plan,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) -> Vec<String> {
    const APART: [(PropKind, f64); 2] = [(PropKind::TrafficLight, 5.0), (PropKind::Column, 5.0)];
    let mut names = Vec::new();
    for a in plan.approaches.iter().filter(|a| a.phase.is_some()) {
        let e = &net.edges[a.edge];
        let (p, d, half) = e.at(a.at);
        let travel = if a.forward { d } else { mul(d, -1.0) };
        let both = e.one_way && 2.0 * half >= 9.0;
        let avenue = avenue::is_avenue(e);
        for (side, wanted) in [(1.0, true), (-1.0, both)] {
            let outward = mul(right(travel), side);
            if !wanted {
                continue;
            }
            let Some(kerb) = site.kerb(p, outward, half) else {
                continue;
            };
            let from_kerb = if avenue { COLUMN_M } else { POST_M };
            let q = add(p, mul(outward, kerb + from_kerb));
            // On the median it stands at the edge of the cycle track.
            let track = avenue && side < 0.0 && site.on_track(q);
            if !(track || site.free(q, 0.3, 0.2)) || placed.crowded(q, &APART) {
                continue;
            }
            let kind = if avenue {
                PropKind::Column
            } else {
                PropKind::TrafficLight
            };
            placed.put(kind, q, ground(q), mul(travel, -1.0), 1.0);
            if let Some((_, light)) = placed.props.last_mut() {
                light.phase = a.phase;
            }
            if avenue {
                let name = avenue::next_street(net, a);
                let text = name.map(|n| format!("{UPRIGHT}{}", plates::short(&n)));
                names.push(text.unwrap_or_default());
            }
        }
    }
    names
}

/// The masts and the railings of the avenue.
fn on_the_median(median: &Median, site: &Site, ground: &impl Fn(P2) -> f64, placed: &mut Placed) {
    for (p, d) in &median.masts {
        if site.on_track(*p) {
            placed.put(PropKind::Mast, *p, ground(*p), *d, 1.0);
        }
    }
    for (p, out) in &median.rails {
        if site.on_track(*p) && !placed.crowded(*p, &[(PropKind::Column, 1.3)]) {
            placed.put(PropKind::Railing, *p, ground(*p), *out, 1.0);
            // Its X, to the right of the way it faces.
            let along = mul(right(*out), avenue::RAIL_M / 2.0);
            let rise = ground(add(*p, along)) - ground(sub(*p, along));
            placed.label(Prop::sloping((rise / avenue::RAIL_M) as f32));
        }
    }
}

fn bus_stops(
    net: &Network,
    osm: &Osm,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    for n in &osm.nodes {
        if !n.tags.is("highway", "bus_stop") || !site.region.holds(n.at, 0.0) {
            continue;
        }
        let nearest = net
            .near(n.at, 15.0)
            .into_iter()
            .filter(|i| !net.edges[*i].bridge && net.edges[*i].class != StreetClass::Service)
            .map(|i| {
                let (s, d) = net.edges[i].nearest(n.at);
                (d - net.edges[i].at(s).2, i, s)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i, s)) = nearest else { continue };
        let (p, d, half) = net.edges[i].at(s);
        let n_side = right(d);
        // Mapped on the centreline: people board on the right.
        let side = if crate::geo::dot(sub(n.at, p), n_side) < -0.3 {
            -1.0
        } else {
            1.0
        };
        let outward = mul(n_side, side);
        let Some(kerb) = site.kerb(p, outward, half) else {
            continue;
        };
        let q = add(p, mul(outward, kerb + 1.3));
        let limits = [
            (PropKind::BusStop, 15.0),
            (PropKind::BusTotem, 15.0),
            (PropKind::TrafficLight, 3.0),
            (PropKind::Column, 3.0),
        ];
        if placed.crowded(q, &limits) {
            continue;
        }
        // People go round the shelter; where they cannot, there is only a post.
        let behind = add(q, mul(outward, 1.6));
        let shelter =
            !n.tags.is("shelter", "no") && site.free(q, 0.9, 0.3) && site.free(behind, 0.9, 0.3);
        let post = add(p, mul(outward, kerb + 0.45));
        let toward = mul(outward, -1.0);
        if shelter {
            placed.put(PropKind::BusStop, q, ground(q), toward, 1.0);
        } else if site.free(post, 0.3, 0.3) {
            placed.put(PropKind::BusTotem, post, ground(post), toward, 1.0);
        }
    }
}

/// Stations spread over the part of an edge outside junctions.
pub fn stations(e: &Edge, every: f64, margin: f64) -> Vec<f64> {
    let (a, b) = (e.trim[0] + margin, e.length() - e.trim[1] - margin);
    if b - a < every * 0.4 {
        return Vec::new();
    }
    let n = ((b - a) / every).round().max(1.0);
    (0..n as usize)
        .map(|k| a + (k as f64 + 0.5) * (b - a) / n)
        .collect()
}

pub fn in_crossing(plan: &Plan, edge: usize, s: f64, margin: f64) -> bool {
    plan.clear[edge]
        .iter()
        .any(|(a, b)| s > a - margin && s < b + margin)
}

fn street_lights(
    net: &Network,
    i: usize,
    e: &Edge,
    terrain: &Terrain,
    plan: &Plan,
    site: &Site,
    placed: &mut Placed,
) {
    if inside_junction(net, e) {
        return;
    }
    // The Augusta has them on both sidewalks, for who walks there by night.
    let wide = e.width() >= WIDE_M || e.name == AUGUSTA;
    // The first side is a coin toss, and stays the same along the way.
    let first = usize::from(draw(e.way as u64, 11) < 0.5);
    for (k, s) in stations(e, LIGHT_EVERY_M, 2.0).into_iter().enumerate() {
        for (n, side) in [1.0, -1.0].into_iter().enumerate() {
            if !wide && (k + first) % 2 != n {
                continue;
            }
            // A crossing in the way moves the post a little, not out.
            for shift in [0.0, 3.0, -3.0, 6.0, -6.0] {
                let s = s + shift;
                if s < e.trim[0] + 1.0
                    || s > e.length() - e.trim[1] - 1.0
                    || in_crossing(plan, i, s, 0.0)
                {
                    continue;
                }
                let (p, d, half) = e.at(s);
                let outward = mul(right(d), side);
                let limits = [
                    (PropKind::StreetLight, 9.0),
                    (PropKind::TrafficLight, 2.5),
                    (PropKind::Column, 2.5),
                    (PropKind::BusStop, 3.0),
                    (PropKind::BusTotem, 1.5),
                ];
                if e.bridge {
                    let deck = s > e.landing(0) + 1.0 && s < e.length() - e.landing(1) - 1.0;
                    let q = add(p, mul(outward, half + 0.33));
                    if !deck || !site.region.holds(q, 0.0) || placed.crowded(q, &limits) {
                        continue;
                    }
                    if let Some(y) = site.decks.strip_height(i, q) {
                        placed.put(PropKind::StreetLight, q, y, mul(outward, -1.0), 1.0);
                        break;
                    }
                    continue;
                }
                let Some(kerb) = site.kerb(p, outward, half) else {
                    continue;
                };
                let q = add(p, mul(outward, kerb + POST_M));
                if site.free(q, 0.3, 0.3) && !placed.crowded(q, &limits) {
                    placed.put(
                        PropKind::StreetLight,
                        q,
                        terrain.height(q) + KERB_M,
                        mul(outward, -1.0),
                        1.0,
                    );
                    break;
                }
            }
        }
    }
}

/// The street whose middle is closest, among those that will do.
fn nearest_edge(net: &Network, p: P2, reach: f64, fits: impl Fn(&Edge) -> bool) -> Option<usize> {
    let edges = net.near(p, reach).into_iter();
    edges
        .filter(|i| fits(&net.edges[*i]))
        .map(|i| (net.edges[i].nearest(p).1, i))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i)| i)
}

/// The gates the map marks over a street, with a pillar on each sidewalk. One on a
/// bridge stands where the ground ends.
fn gates(net: &Network, osm: &Osm, site: &Site, ground: &impl Fn(P2) -> f64, placed: &mut Placed) {
    let marked = |n: &&crate::osm::Node| n.tags.is("ceremonial_gate", "torii");
    for n in osm.nodes.iter().filter(marked) {
        let Some(i) = nearest_edge(net, n.at, 25.0, |e| !e.bridge) else {
            continue;
        };
        let e = &net.edges[i];
        let (from, to) = (e.trim[0] + 2.0, e.length() - e.trim[1] - 2.0);
        if from > to {
            continue;
        }
        let (p, d, half) = e.at(e.nearest(n.at).0.clamp(from, to));
        let out = half + 0.75;
        let feet = [1.0, -1.0].map(|side| add(p, mul(right(d), side * out)));
        if feet.iter().all(|q| site.free(*q, 0.3, 0.1)) {
            // On the lower of the two, so that neither foot hangs.
            let y = ground(feet[0]).min(ground(feet[1]));
            placed.put(PropKind::Gate, p, y, d, out / f64::from(GATE_HALF_M));
        }
    }
}

/// Concrete posts with wires, on one side of every street whose cables are not
/// buried.
fn poles(
    i: usize,
    e: &Edge,
    plan: &Plan,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    let wired = !matches!(e.class, StreetClass::Trunk | StreetClass::Service);
    if !wired || e.link || BURIED.contains(&e.name.as_str()) || old_town::is_buried(&e.name) {
        return;
    }
    let mut row = Vec::new();
    let side = if draw(e.way as u64, 12) < 0.5 {
        1.0
    } else {
        -1.0
    };
    for s in stations(e, 36.0, 5.0) {
        let (p, d, half) = e.at(s + 7.0);
        let outward = mul(right(d), side);
        if in_crossing(plan, i, s + 7.0, 0.5) {
            continue;
        }
        let Some(kerb) = site.kerb(p, outward, half) else {
            continue;
        };
        let q = add(p, mul(outward, kerb + POST_M));
        let limits = [
            (PropKind::StreetLight, 6.0),
            (PropKind::TrafficLight, 4.0),
            (PropKind::Column, 4.0),
            (PropKind::BusStop, 3.0),
            (PropKind::BusTotem, 1.5),
            (PropKind::Pole, 14.0),
        ];
        if site.free(q, 0.3, 0.3) && !placed.crowded(q, &limits) {
            placed.put(PropKind::Pole, q, ground(q), mul(outward, -1.0), 1.0);
            row.push(Pole {
                at: q,
                ground: ground(q),
                outward,
            });
        }
    }
    if !row.is_empty() {
        placed.rows.push(row);
    }
}

const AWAY_FROM_POSTS: [(PropKind, f64); 7] = [
    (PropKind::Gate, 9.0),
    (PropKind::StreetLight, 4.0),
    (PropKind::TrafficLight, 6.0),
    (PropKind::Column, 6.0),
    (PropKind::BusStop, 4.0),
    (PropKind::BusTotem, 1.5),
    (PropKind::Pole, 3.0),
];

fn tree(
    q: P2,
    seed: u64,
    spacing: f64,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    let mut limits = AWAY_FROM_POSTS.to_vec();
    limits.extend([
        (PropKind::Tree, spacing),
        (PropKind::Grove, spacing),
        (PropKind::Bench, 1.3),
        (PropKind::GardenLamp, 1.3),
    ]);
    if site.free(q, 1.2, 1.2) && !site.woods.covers(q, 1.6) && !placed.crowded(q, &limits) {
        let turn = draw(seed, 21) * std::f64::consts::TAU;
        let facing = [turn.cos(), turn.sin()];
        let kind = if site.on_grass(q) || site.in_wood(q) {
            PropKind::Grove
        } else {
            PropKind::Tree
        };
        placed.put(kind, q, ground(q), facing, 0.8 + 0.6 * draw(seed, 22));
    }
}

/// Royal palms in a line.
fn palms(rows: &[Row], site: &Site, ground: &impl Fn(P2) -> f64, placed: &mut Placed) {
    for (n, row) in rows.iter().enumerate() {
        let long = dist(row.from, row.to);
        let count = (long / row.every).round().max(1.0) as u64;
        for k in 0..=count {
            let q = crate::geo::lerp(row.from, row.to, k as f64 / count as f64);
            if !site.free(q, 0.6, 0.6) {
                continue;
            }
            let seed = 0x9a1 << 48 | (n as u64) << 16 | k;
            let turn = draw(seed, 1) * std::f64::consts::TAU;
            let scale = 0.82 + 0.22 * draw(seed, 2);
            placed.put(
                PropKind::Palm,
                q,
                ground(q),
                [turn.cos(), turn.sin()],
                scale,
            );
        }
    }
}

fn mapped_trees(osm: &Osm, site: &Site, ground: &impl Fn(P2) -> f64, placed: &mut Placed) {
    for n in osm.nodes.iter().filter(|n| n.tags.is("natural", "tree")) {
        tree(n.at, n.id as u64, 2.5, site, ground, placed);
    }
    for w in osm.ways.iter().filter(|w| w.tags.is("natural", "tree_row")) {
        let points = osm.points(w);
        for (k, pair) in points.windows(2).enumerate() {
            let n = (dist(pair[0], pair[1]) / 8.0).round().max(1.0) as usize;
            for m in 0..n {
                let q = crate::geo::lerp(pair[0], pair[1], (m as f64 + 0.5) / n as f64);
                tree(
                    q,
                    w.id as u64 ^ ((k * 97 + m) as u64) << 40,
                    4.0,
                    site,
                    ground,
                    placed,
                );
            }
        }
    }
}

fn street_trees(
    net: &Network,
    i: usize,
    e: &Edge,
    plan: &Plan,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    // How often a spot really has a tree.
    let share = match e.class {
        StreetClass::Residential => 0.55,
        StreetClass::Tertiary | StreetClass::Secondary | StreetClass::Primary => 0.75,
        StreetClass::Trunk | StreetClass::Service => return,
    };
    if e.link || sidewalk_width(e) < 2.5 {
        return;
    }
    let bars = is_nightlife(net, e);
    for (n, side) in [1.0, -1.0].into_iter().enumerate() {
        for (k, s) in stations(e, 14.0, 6.0).into_iter().enumerate() {
            let seed = (e.way as u64) ^ ((i as u64) << 36) ^ ((k * 2 + n) as u64) << 52;
            if draw(seed, 23) > share {
                continue;
            }
            let s = s + (draw(seed, 24) - 0.5) * 5.0;
            if in_crossing(plan, i, s, 2.5) {
                continue;
            }
            let (p, d, half) = e.at(s);
            let outward = mul(right(d), side);
            let Some(kerb) = site.kerb(p, outward, half) else {
                continue;
            };
            let q = add(p, mul(outward, kerb + TRUNK_M));
            // Among the bars of the Augusta the city planted thin palms.
            if bars && draw(seed, 25) < 0.6 {
                if site.free(q, 0.5, 0.5) && !placed.crowded(q, &AWAY_FROM_POSTS) {
                    let turn = draw(seed, 21) * std::f64::consts::TAU;
                    let scale = 0.36 + 0.14 * draw(seed, 22);
                    let facing = [turn.cos(), turn.sin()];
                    placed.put(PropKind::Palm, q, ground(q), facing, scale);
                }
                continue;
            }
            tree(q, seed, 8.0, site, ground, placed);
        }
    }
}

/// One kind of light thing along the sidewalks.
struct Habit {
    kind: PropKind,
    every_m: f64,
    /// Share of the places that really have one, on busy and on quiet streets.
    busy: f64,
    quiet: f64,
    /// Where the bars are.
    night: f64,
    from_kerb_m: f64,
}

/// In the order they take their places. All of it stays between the kerb and
/// the first line people walk on.
const HABITS: [Habit; 5] = [
    Habit {
        kind: PropKind::Phone,
        every_m: 105.0,
        busy: 0.6,
        quiet: 0.2,
        night: 0.6,
        from_kerb_m: 1.0,
    },
    Habit {
        kind: PropKind::Bin,
        every_m: 44.0,
        busy: 0.75,
        quiet: 0.25,
        night: 0.75,
        from_kerb_m: 0.55,
    },
    Habit {
        kind: PropKind::Bags,
        every_m: 24.0,
        busy: 0.22,
        quiet: 0.42,
        night: 0.2,
        from_kerb_m: 0.75,
    },
    Habit {
        kind: PropKind::Cone,
        every_m: 38.0,
        busy: 0.12,
        quiet: 0.16,
        night: 0.1,
        from_kerb_m: 0.4,
    },
    Habit {
        kind: PropKind::Table,
        every_m: 5.5,
        busy: 0.0,
        quiet: 0.0,
        night: 0.7,
        from_kerb_m: 0.95,
    },
];

/// Telephones, bins, rubbish and the cones that keep a parking place.
fn clutter(
    net: &Network,
    i: usize,
    e: &Edge,
    plan: &Plan,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    if e.link || e.class == StreetClass::Service || sidewalk_width(e) < 1.8 {
        return;
    }
    let quiet = e.class == StreetClass::Residential;
    let night = is_nightlife(net, e);
    // From one, as there was a kind before them: the draws stay as they were.
    for (h, habit) in (1u64..).zip(&HABITS) {
        let share = match (night, quiet) {
            (true, _) => habit.night,
            (_, true) => habit.quiet,
            _ => habit.busy,
        };
        for (n, side) in [1.0, -1.0].into_iter().enumerate() {
            for (k, s) in stations(e, habit.every_m, 4.0).into_iter().enumerate() {
                let seed = (e.way as u64) ^ ((i as u64) << 34) ^ ((k * 2 + n) as u64) << 50 ^ h;
                if draw(seed, 31) > share {
                    continue;
                }
                let s = s + (draw(seed, 32) - 0.5) * habit.every_m * 0.6;
                // Cones come in pairs, a parked car apart.
                let pair = if habit.kind == PropKind::Cone { 2 } else { 1 };
                for m in 0..pair {
                    let s = s + f64::from(m) * 4.4;
                    if s < e.trim[0] + 2.0
                        || s > e.length() - e.trim[1] - 2.0
                        || in_crossing(plan, i, s, 2.0)
                    {
                        continue;
                    }
                    let (p, d, half) = e.at(s);
                    let outward = mul(right(d), side);
                    let Some(kerb) = site.kerb(p, outward, half) else {
                        continue;
                    };
                    let q = add(p, mul(outward, kerb + habit.from_kerb_m));
                    let radius = habit.kind.loose().map_or(0.3, |l| f64::from(l.radius_m));
                    if !site.free(q, radius.min(habit.from_kerb_m - 0.1), radius + 0.1)
                        || !site.walkable(q, radius)
                        || placed.crowded(q, &AWAY_FROM_ANYTHING)
                    {
                        continue;
                    }
                    let facing = match habit.kind {
                        // Whoever calls stands on the sidewalk.
                        PropKind::Phone => outward,
                        _ => {
                            let turn = draw(seed, 33) * std::f64::consts::TAU;
                            [turn.cos(), turn.sin()]
                        }
                    };
                    placed.put(habit.kind, q, ground(q), facing, 1.0);
                }
            }
        }
    }
}

/// What a light thing leaves around everything else.
pub const AWAY_FROM_ANYTHING: [(PropKind, f64); 15] = [
    (PropKind::Gate, 7.2),
    (PropKind::Table, 1.9),
    (PropKind::Tree, 1.5),
    (PropKind::StreetLight, 1.2),
    (PropKind::TrafficLight, 2.0),
    (PropKind::Column, 2.0),
    (PropKind::Pole, 1.2),
    (PropKind::BusStop, 3.5),
    (PropKind::BusTotem, 1.5),
    (PropKind::Bin, 2.5),
    (PropKind::Bags, 3.0),
    (PropKind::Sign, 2.5),
    (PropKind::NamePost, 1.6),
    (PropKind::Phone, 2.5),
    (PropKind::Cone, 1.5),
];

/// A jittered grid over parks, squares and wide medians.
fn park_trees(
    osm: &Osm,
    greens: Option<Greens>,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    const STEP: f64 = 8.0;
    // Sports grounds are bare; cemeteries have trees between the graves.
    let of = |test: &dyn Fn(&crate::osm::Area) -> bool| {
        let areas = osm.areas.iter().filter(|a| test(a));
        areas
            .map(|a| (Rect::around(a.rings.iter().flatten()), &a.rings))
            .collect::<Vec<_>>()
    };
    let bare = of(&|a| {
        a.tags.is_any(
            "leisure",
            &["pitch", "track", "playground", "swimming_pool"],
        )
    });
    let dense =
        of(&|a| is_green(a) && (a.tags.is("natural", "wood") || a.tags.is("leisure", "park")));
    let squares = of(&is_paved_square);
    // The roses keep the house in sight: few trees, and none by its walls.
    let roses = of(&|a| a.id == ROSE_GARDEN);
    let graves = of(&crate::graves::is_cemetery);
    let within = |p: P2, list: &[(Rect, &Vec<Vec<P2>>)]| {
        list.iter()
            .any(|(b, rings)| b.contains(p) && inside(p, rings))
    };
    for (cell, corner) in site.grid(STEP) {
        {
            let seed = 0x7ee << 48 | cell;
            let q = [
                corner[0] + (0.15 + 0.7 * draw(seed, 1)) * STEP,
                corner[1] + (0.15 + 0.7 * draw(seed, 2)) * STEP,
            ];
            let grass = site.on_grass(q);
            let share = if grass && within(q, &bare) {
                0.0
            } else if let Some(greens) = greens.filter(|_| grass) {
                greens.trees(q, within(q, &dense))
            } else if within(q, &roses) {
                if site.houses.blocked(q, 13.0) {
                    0.0
                } else {
                    0.25
                }
            } else if grass && within(q, &dense) {
                0.85
            } else if grass {
                0.45
            } else if within(q, &graves) {
                0.2
            } else if within(q, &squares) {
                0.16
            } else {
                0.0
            };
            if draw(seed, 3) < share {
                // Not in the way of whoever crosses the square.
                if site.woods.off_path(q, 0.6).is_none() {
                    tree(q, seed, 5.0, site, ground, placed);
                }
            }
        }
    }
    // Low lamps light the roses at night.
    for (_, corner) in site.grid(11.0) {
        let limits = [(PropKind::Tree, 2.0), (PropKind::Grove, 2.0)];
        if within(corner, &roses) && site.free(corner, 2.0, 2.5) && !placed.crowded(corner, &limits)
        {
            placed.put(
                PropKind::GardenLamp,
                corner,
                ground(corner),
                [1.0, 0.0],
                1.0,
            );
        }
    }
}

/// Benches and lamps along the paths of the parks, looking at them.
fn park_furniture(woods: &Woods, site: &Site, ground: &impl Fn(P2) -> f64, placed: &mut Placed) {
    const LAMP_EVERY_M: f64 = 17.0;
    const BENCH_EVERY_M: f64 = 12.0;
    let rows = [
        (PropKind::GardenLamp, LAMP_EVERY_M, 0.35, 9.0),
        (PropKind::Bench, BENCH_EVERY_M, 0.42, 6.0),
    ];
    for (kind, every, aside, apart) in rows {
        for (i, path) in woods.paths.iter().enumerate() {
            let mut s = every * 0.4;
            let mut from = 0.0;
            let mut k = 0u64;
            for w in path.line.windows(2) {
                let length = dist(w[0], w[1]);
                while s < from + length {
                    let seed = 0xbe << 48 | (i as u64) << 20 | k << 4 | kind as u64;
                    let d = unit(sub(w[1], w[0]));
                    let p = add(w[0], mul(d, s - from));
                    let first = if (k + i as u64).is_multiple_of(2) {
                        1.0
                    } else {
                        -1.0
                    };
                    for side in [first, -first] {
                        let out = mul(right(d), side);
                        let q = add(p, mul(out, path.half + aside));
                        // Out of the way where another path comes in.
                        let clear = woods
                            .off_path(q, 3.0)
                            .is_none_or(|away| away > aside - 0.08);
                        let limits = [
                            (kind, apart),
                            (PropKind::GardenLamp, 1.7),
                            (PropKind::Bench, 1.7),
                            (PropKind::Tree, 1.3),
                            (PropKind::Grove, 1.3),
                        ];
                        let green = site.in_wood(q) || site.on_grass(q);
                        if clear && green && site.free(q, 2.0, 0.9) && !placed.crowded(q, &limits) {
                            placed.put(kind, q, ground(q), mul(out, -1.0), 1.0);
                            break;
                        }
                    }
                    k += 1;
                    s += every * (0.85 + 0.3 * draw(seed, 1));
                }
                from += length;
            }
        }
    }
}

/// Trees that close above the paths, and what grows in their shade: thick
/// where people see it from, thin where nobody goes.
fn forest(woods: &Woods, site: &Site, ground: &impl Fn(P2) -> f64, placed: &mut Placed) {
    let kinds = [
        // Cell, share, room to the paths, to the others and to the walls.
        (PropKind::Grove, 4.6, 0.92, 0.55, 3.1, 1.2),
        (PropKind::Bush, 1.9, 0.75, 0.55, 1.15, 0.75),
    ];
    for (kind, step, share, room, apart, wall) in kinds {
        for (cell, corner) in site.grid(step) {
            let seed = (0xf0e + kind as u64) << 48 | cell;
            let q = [
                corner[0] + (0.1 + 0.8 * draw(seed, 1)) * step,
                corner[1] + (0.1 + 0.8 * draw(seed, 2)) * step,
            ];
            if !site.in_wood(q) {
                continue;
            }
            let away = woods.off_path(q, 9.0).unwrap_or(9.0);
            // The undergrowth thins out away from the light of the paths, but
            // closes the view through the railing.
            let edge = site.yards.blocked(q, 3.0);
            let share = match kind {
                PropKind::Bush if edge => 0.95,
                PropKind::Bush => share * (1.1 - 0.075 * away),
                _ => share,
            };
            let limits = [
                (kind, apart),
                (PropKind::Tree, apart),
                (
                    PropKind::Grove,
                    if kind == PropKind::Bush { 0.6 } else { apart },
                ),
                (PropKind::Bench, 1.35),
                (PropKind::GardenLamp, 1.0),
            ];
            if away < room
                || draw(seed, 3) > share
                || !site.free(q, 1.2, wall)
                || site.woods.covers(q, 1.6)
                || placed.crowded(q, &limits)
            {
                continue;
            }
            let turn = draw(seed, 21) * std::f64::consts::TAU;
            let tall = draw(seed, 22);
            let scale = match kind {
                PropKind::Bush => 0.7 + 0.75 * tall,
                // Many stay low; a few come out above all others.
                _ => 0.72 + 0.35 * tall + 0.45 * tall.powi(4),
            };
            placed.put(kind, q, ground(q), [turn.cos(), turn.sin()], scale);
        }
    }
}

/// Height of what stands for a tree at scale 1, by the mesh `prop_meshes.gd` picks.
const GROVE_M: f64 = 10.0;
const TREE_M: f64 = 9.0;

/// Each tree of the survey, as tall as it was.
fn measured_trees(
    canopy: &Canopy,
    region: Region,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    let mut limits = AWAY_FROM_POSTS.to_vec();
    limits.extend([(PropKind::Tree, 3.0), (PropKind::Grove, 3.0)]);
    for (seed, top, tall) in canopy.apart(region) {
        // Crowns lean over the street and the roofs; the trunk is beside them.
        let steps = [0.0, 1.6, 3.2].into_iter().flat_map(|far| {
            let turns = if far == 0.0 { 1 } else { 8 };
            (0..turns).map(move |k| {
                let turn = f64::from(k) * std::f64::consts::TAU / f64::from(turns);
                mul([turn.cos(), turn.sin()], far)
            })
        });
        let stands = |q: &P2| {
            site.free(*q, 1.2, 1.2) && !site.woods.covers(*q, 1.6) && !placed.crowded(*q, &limits)
        };
        let Some(q) = steps.map(|by| add(top, by)).find(stands) else {
            continue;
        };
        let turn = draw(seed, 21) * std::f64::consts::TAU;
        let (kind, usual) = if site.walkable(q, 0.3) {
            (PropKind::Tree, TREE_M)
        } else {
            (PropKind::Grove, GROVE_M)
        };
        let scale = (tall / usual).clamp(0.6, 1.9);
        placed.put(kind, q, ground(q), [turn.cos(), turn.sin()], scale);
    }
}

/// A closed wood is trees only where it meets a street or a house, with the bushes
/// that hide its floor; `canopy.rs` does what is behind them.
fn edge_of_the_wood(
    canopy: &Canopy,
    net: &Network,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) {
    const BUSHES_M: f64 = 9.0;
    /// Near a street trees come out above the others: every so many metres, and
    /// up to where.
    const ABOVE: [(f64, f64); 2] = [(8.5, 48.0), (17.0, 120.0)];
    for (n, (step, reach)) in ABOVE.into_iter().enumerate() {
        for (cell, corner) in site.grid(step) {
            let seed = (0xab0e + n as u64) << 48 | cell;
            let q = [
                corner[0] + draw(seed, 1) * step,
                corner[1] + draw(seed, 2) * step,
            ];
            let tall = canopy.crown(q).filter(|_| canopy.covers(q));
            let Some(tall) = tall.filter(|_| nearest_edge(net, q, reach, |_| true).is_some())
            else {
                continue;
            };
            if site.region.holds(q, 2.0) {
                let turn = draw(seed, 21) * std::f64::consts::TAU;
                let scale = ((tall + 0.6 + 2.6 * draw(seed, 22)) / GROVE_M).clamp(0.8, 2.1);
                placed.put(
                    PropKind::Grove,
                    q,
                    ground(q),
                    [turn.cos(), turn.sin()],
                    scale,
                );
            }
        }
    }
    // Cell, share, room to the others and to the walls.
    let kinds: [(PropKind, f64, f64, f64, f64); 2] = [
        (PropKind::Grove, 5.0, 0.94, 3.3, 1.2),
        (PropKind::Bush, 2.4, 0.8, 1.4, 0.75),
    ];
    for (kind, step, share, apart, wall) in kinds {
        let limits = [
            (kind, apart),
            (PropKind::Tree, apart.min(2.0)),
            (
                PropKind::Grove,
                if kind == PropKind::Bush { 0.6 } else { apart },
            ),
        ];
        for (cell, corner) in site.grid(step) {
            let seed = (0xed9e + kind as u64) << 44 | cell;
            let q = [
                corner[0] + (0.1 + 0.8 * draw(seed, 1)) * step,
                corner[1] + (0.1 + 0.8 * draw(seed, 2)) * step,
            ];
            if !canopy.is_closed(q)
                || canopy.covers(q)
                || draw(seed, 3) > share
                || kind == PropKind::Bush
                    && nearest_edge(net, q, 24.0, |_| true).is_none_or(|i| {
                        let e = &net.edges[i];
                        e.nearest(q).1 > e.width() / 2.0 + BUSHES_M
                    })
                || !site.free(q, 1.4, wall)
                || site.woods.covers(q, 1.6)
                || placed.crowded(q, &limits)
            {
                continue;
            }
            let turn = draw(seed, 21) * std::f64::consts::TAU;
            let scale = match (kind, canopy.crown(q)) {
                (PropKind::Grove, Some(tall)) => {
                    (tall / GROVE_M * (0.8 + 0.35 * draw(seed, 22))).clamp(0.55, 1.9)
                }
                _ => 0.7 + 0.75 * draw(seed, 22),
            };
            placed.put(kind, q, ground(q), [turn.cos(), turn.sin()], scale);
        }
    }
}

/// Unit direction a prop faces: its local -Z.
pub fn facing(yaw: f32) -> P2 {
    let (s, c) = f64::from(yaw).sin_cos();
    unit([-s, -c])
}
