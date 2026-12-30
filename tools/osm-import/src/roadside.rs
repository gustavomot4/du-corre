//! What the outskirts have beside their roads: the long stairs of the hills, the
//! footbridges over the highways, fuel stations, toll plazas and the towers of
//! the Pico do Jaraguá. Places and outlines are those of the map; the shapes are
//! ours, and so is the company on the signs. An area asks for them with
//! `roadside` in its area.toml.

use dc_world::{BlockId, Prop, PropKind, Shops, Surface};

use crate::buildings::Buildings;
use crate::dressing::{self, Trim};
use crate::geo::{P2, Rect, Region, add, dist, lerp, mul, right, sub, unit, yaw_of};
use crate::ground::KERB_M;
use crate::kit::{Kit, Look, P3, Part, trim};
use crate::mesh::BlockBuilder;
use crate::osm::{Osm, Way};
use crate::poly;
use crate::streets::Network;
use crate::terrain::Terrain;

mod masts;

/// Names of shops.toml, and white on orange in trim.gdshader.
const FUEL_NAME: &str = "POSTO CARAMELO";
const ORANGE: u8 = 8;
/// How tall a palm is at its usual size.
const PALM_M: f64 = 15.0;

/// A sign and the block it hangs in.
struct Sign {
    ends: [P2; 2],
    y: [f64; 2],
    letters: bool,
}

#[derive(Default)]
pub struct Roadside {
    kit: Kit,
    signs: Vec<Sign>,
    cell: u8,
    lamps: Vec<P3>,
    /// What it is, where it stands and its scale.
    plants: Vec<(PropKind, P3, f64)>,
    /// Lines nothing else may stand on, and half of their width.
    taken: Vec<([P2; 2], f64)>,
    near: crate::geo::Buckets,
    pub count: Count,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Count {
    pub stairs: usize,
    pub footbridges: usize,
    pub roofs: usize,
    pub tolls: usize,
    pub masts: usize,
}

pub struct Around<'a> {
    pub osm: &'a Osm,
    pub net: &'a Network,
    pub houses: &'a Buildings,
    pub terrain: &'a Terrain,
    pub region: Region,
}

fn is_walk(way: &Way) -> bool {
    way.tags.is_any(
        "highway",
        &["footway", "path", "steps", "pedestrian", "cycleway"],
    )
}

/// A line one can walk along by the metre.
struct Line {
    points: Vec<P2>,
    along: Vec<f64>,
}

impl Line {
    fn new(points: Vec<P2>) -> Self {
        let mut along = vec![0.0];
        for w in points.windows(2) {
            along.push(along[along.len() - 1] + dist(w[0], w[1]));
        }
        Self { points, along }
    }

    fn length(&self) -> f64 {
        self.along[self.along.len() - 1]
    }

    /// Place and direction.
    fn at(&self, s: f64) -> (P2, P2) {
        let k = self
            .along
            .windows(2)
            .position(|w| s <= w[1])
            .unwrap_or(self.points.len() - 2);
        let (a, b) = (self.points[k], self.points[k + 1]);
        let long = (self.along[k + 1] - self.along[k]).max(1e-6);
        (lerp(a, b, (s - self.along[k]) / long), unit(sub(b, a)))
    }
}

impl Roadside {
    pub fn build(around: &Around, shops: &Shops) -> Self {
        let mut out = Self {
            cell: shops.cell(FUEL_NAME).unwrap_or(0),
            ..Self::default()
        };
        let within =
            |line: &[P2]| line.len() > 1 && line.iter().all(|p| around.region.holds(*p, 3.0));
        for way in around.osm.ways.iter().filter(|w| is_walk(w)) {
            let line = around.osm.points(way);
            if !within(&line) || way.tags.yes("tunnel") || way.tags.has("indoor") {
                continue;
            }
            if way.tags.has("bridge") && !way.tags.is("bridge", "no") {
                out.footbridge(&Line::new(line), around);
            } else if way.tags.is("highway", "steps") && way.tags.layer() == 0 {
                let half = way.tags.metres("width").unwrap_or(2.2).clamp(1.2, 5.0) / 2.0;
                out.stairs(&Line::new(line), half, around);
            }
        }
        for area in &around.osm.areas {
            if area.tags.is("building", "roof")
                && let Some(ring) = area.rings.first()
                && within(ring)
            {
                let tall = area.tags.metres("height");
                out.roof(ring, tall, area.tags.is("amenity", "fuel"), around);
            }
        }
        for node in &around.osm.nodes {
            if node.tags.is("man_made", "planter") && around.region.holds(node.at, 3.0) {
                out.planter(node, around);
            }
            if node.tags.is("barrier", "toll_booth") && around.region.holds(node.at, 30.0) {
                out.toll(node.at, around);
            }
        }
        out.masts(around);
        for (i, (ends, half)) in out.taken.iter().enumerate() {
            out.near.insert(i, &Rect::around(ends).grown(*half));
        }
        out
    }

    /// Whether something else would stand in the way.
    pub fn stands_on(&self, p: P2, margin: f64) -> bool {
        self.near.near(p, margin).into_iter().any(|i| {
            let ([a, b], half) = self.taken[i];
            crate::geo::project(p, a, b).1 < half + margin
        })
    }

    /// Lamps under the roofs and what grows in the boxes, by block.
    pub fn furnish(&self, props: &mut crate::props::ByBlock) {
        let lamps = self.lamps.iter().map(|at| (PropKind::Downlight, *at, 1.0));
        for (kind, [x, y, z], scale) in lamps.chain(self.plants.iter().copied()) {
            let id = BlockId::containing(x as f32, z as f32);
            let (x0, z0) = id.origin();
            props.entry((id.x, id.z)).or_default().push(Prop {
                kind,
                position: [x as f32 - x0, y as f32, z as f32 - z0],
                yaw: yaw_of([0.0, -1.0]),
                scale: scale as f32,
                labels: dc_world::BLANK,
                phase: None,
            });
        }
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        self.kit.emit(id, near, block);
        for sign in &self.signs {
            let middle = lerp(sign.ends[0], sign.ends[1], 0.5);
            if BlockId::containing(middle[0] as f32, middle[1] as f32) == id {
                // Any one point without letters gives the bare board.
                let crop = if sign.letters {
                    [0.0, 1.0]
                } else {
                    [0.002, 0.0021]
                };
                dressing::board(block, sign.ends, sign.y, crop, self.cell, ORANGE, false);
            }
        }
    }

    /// A box of concrete with a palm or a bush in it, along `direction`.
    fn planter(&mut self, node: &crate::osm::Node, around: &Around) {
        const THICK_M: f64 = 0.14;
        let metres = |key: &str, usual: f64| node.tags.metres(key).unwrap_or(usual);
        let half = [metres("length", 3.0) / 2.0, metres("width", 2.4) / 2.0];
        let turn = metres("direction", 0.0).to_radians();
        let d = [turn.sin(), -turn.cos()];
        let n = right(d);
        let corner = |a: f64, b: f64| {
            let p = add(node.at, add(mul(d, a * half[0]), mul(n, b * half[1])));
            around.terrain.height(p) + KERB_M
        };
        let heights =
            [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(a, b)| corner(a, b));
        let low = heights.iter().copied().fold(f64::MAX, f64::min) - 0.3;
        let top = heights.iter().copied().fold(f64::MIN, f64::max) + metres("height", 0.6);
        let concrete = trim(Trim::Concrete, 0);
        for hand in [-1.0, 1.0] {
            let long = add(node.at, mul(n, hand * (half[1] - THICK_M / 2.0)));
            let short = add(node.at, mul(d, hand * (half[0] - THICK_M / 2.0)));
            for (at, way, half) in [(long, d, half[0]), (short, n, half[1])] {
                self.kit.cuboid(
                    (at, way),
                    [half, THICK_M / 2.0],
                    [low, top],
                    concrete,
                    Part::Solid,
                );
            }
        }
        self.kit.cuboid(
            (node.at, d),
            [half[0] - 0.1, half[1] - 0.1],
            [low, top - 0.12],
            trim(Trim::Forest, 0),
            Part::Detail,
        );
        // Rooted in the ground below, as every plant is.
        let at = |p: P2| [p[0], around.terrain.height(p) + KERB_M, p[1]];
        let tall = metres("tree_height", 0.0);
        if tall > 0.0 {
            self.plants
                .push((PropKind::Palm, at(node.at), tall / PALM_M));
        }
        for hand in [-1.0, 1.0] {
            let p = add(node.at, mul(d, hand * half[0] * 0.55));
            self.plants.push((PropKind::Bush, at(p), 1.05));
        }
        let ends = [-1.0, 1.0].map(|hand| add(node.at, mul(d, hand * half[0])));
        self.taken.push((ends, half[1] + 0.2));
    }

    /// A flight of concrete that follows the hill, with landings where it rests.
    /// The ground below it is what people and cars feel.
    fn stairs(&mut self, line: &Line, half: f64, around: &Around) {
        const GOING_M: f64 = 0.34;
        const RISE_M: f64 = 0.17;
        const LEAST_M: f64 = 2.0;
        let length = line.length();
        if length < LEAST_M {
            return;
        }
        let count = (length / GOING_M).round().max(2.0) as usize;
        let going = length / count as f64;
        // Over the highest of its width: on a slope sideways the hill would show through.
        let ground = |s: f64| {
            let (p, d) = line.at(s);
            [-1.0, -0.5, 0.0, 0.5, 1.0]
                .map(|k| around.terrain.height(add(p, mul(right(d), k * half))))
                .into_iter()
                .fold(f64::MIN, f64::max)
                + KERB_M
        };
        let free = |s: f64| {
            let p = line.at(s).0;
            !around.net.on_carriageway(p, 2.2, false) && !around.houses.blocked(p, 0.3)
        };
        let mut y = ground(0.0) + 0.03;
        let mut treads: Vec<(f64, f64, f64)> = Vec::new();
        for k in 0..count {
            let (from, to) = (k as f64 * going, (k + 1) as f64 * going);
            // The uphill edge of a tread is the higher one.
            let gap = ground(from).max(ground(to)) + 0.02 - y;
            y += (gap / RISE_M).round() * RISE_M;
            if !free((from + to) / 2.0) {
                continue;
            }
            match treads.last_mut() {
                // A landing is one slab, but not round a bend.
                Some(last)
                    if (last.2 - y).abs() < 1e-6
                        && (last.1 - from).abs() < 1e-6
                        && crate::geo::dot(line.at(last.0 + 0.01).1, line.at(to - 0.01).1)
                            > 0.999 =>
                {
                    last.1 = to;
                }
                _ => treads.push((from, to, y)),
            }
        }
        if treads.len() < 4 {
            return;
        }
        self.count.stairs += 1;
        let slab = trim(Trim::Concrete, 0);
        let edge = trim(Trim::Plaster, 1);
        for w in line.points.windows(2) {
            self.taken.push(([w[0], w[1]], half + 0.3));
        }
        for (from, to, y) in &treads {
            let (p, d) = line.at((from + to) / 2.0);
            let long = (to - from) / 2.0 + 0.012;
            let low = [-1.0, 1.0]
                .map(|k| around.terrain.height(add(p, mul(right(d), k * half))))
                .into_iter()
                .fold(f64::MAX, f64::min)
                - 0.25;
            self.kit.cuboid(
                (p, d),
                [long, half],
                [low.min(y - 0.2), *y],
                slab,
                Part::Detail,
            );
            // A low wall on both sides, that goes down with the steps.
            for hand in [-1.0, 1.0] {
                let q = add(p, mul(right(d), hand * (half + 0.09)));
                self.kit.cuboid(
                    (q, d),
                    [long, 0.09],
                    [low - 0.1, y + 0.22],
                    edge,
                    Part::Detail,
                );
            }
        }
        // The rail down the middle of the long ones, and on one side of the rest.
        if length < 6.0 {
            return;
        }
        let steel = trim(Trim::Metal, 0);
        let aside = if half > 1.4 { 0.0 } else { half + 0.09 };
        let every = 1.8;
        let posts = (length / every).floor() as usize;
        let mut last: Option<P3> = None;
        for k in 0..=posts {
            let s = (k as f64 * every + 0.2).min(length);
            let tread = treads.iter().find(|t| s >= t.0 && s <= t.1);
            let Some((.., y)) = tread else {
                last = None;
                continue;
            };
            let (p, d) = line.at(s);
            let q = add(p, mul(right(d), aside));
            let top = [q[0], y + 0.95, q[1]];
            self.kit
                .bar([q[0], *y, q[1]], top, 0.022, steel, Part::Detail);
            if let Some(last) = last {
                self.kit.bar(last, top, 0.026, steel, Part::Detail);
            }
            last = Some(top);
        }
    }

    /// A deck over the road and the ways up to it, as long as the map draws them;
    /// where it draws only the deck, a flight along the road at each end.
    fn footbridge(&mut self, line: &Line, around: &Around) {
        const STEP_M: f64 = 2.0;
        const CLEAR_M: f64 = 5.6;
        const THICK_M: f64 = 0.4;
        const HALF_M: f64 = 1.25;
        /// Steeper than this, it is stairs.
        const STEEP: f64 = 0.62;
        let length = line.length();
        let count = (length / STEP_M).ceil().max(2.0) as usize;
        let at = |k: usize| length * k as f64 / count as f64;
        let ground = |p: P2| around.terrain.height(p) + KERB_M;
        let over = |s: f64| around.net.on_carriageway(line.at(s).0, 0.8, false);
        let crossed: Vec<usize> = (0..=count).filter(|k| over(at(*k))).collect();
        let (Some(first), Some(last)) = (crossed.first(), crossed.last()) else {
            return;
        };
        let span = [at(first.saturating_sub(1)), at((last + 1).min(count))];
        let top = crossed
            .iter()
            .map(|k| around.terrain.height(line.at(at(*k)).0))
            .fold(f64::MIN, f64::max)
            + CLEAR_M
            + THICK_M;
        let ends = [ground(line.at(0.0).0), ground(line.at(length).0)];
        // What is left at each end to come down in.
        let room = [span[0], length - span[1]];
        let ramp = [0, 1].map(|i| (top - ends[i]) / room[i].max(0.1) < STEEP);
        let height = |s: f64| {
            if s < span[0] && ramp[0] {
                ends[0] + (top - ends[0]) * s / span[0]
            } else if s > span[1] && ramp[1] {
                ends[1] + (top - ends[1]) * (length - s) / (length - span[1])
            } else {
                top
            }
        };
        self.count.footbridges += 1;
        let mut from = 0.0;
        for k in 0..count {
            let s = [at(k), at(k + 1)];
            let (p, q) = (line.at(s[0]).0, line.at(s[1]).0);
            self.gangway(
                [[p[0], height(s[0]), p[1]], [q[0], height(s[1]), q[1]]],
                [HALF_M, THICK_M],
                from,
            );
            from += dist(p, q);
            self.taken.push(([p, q], HALF_M + 0.5));
        }
        // What it stands on: never in a carriageway.
        let mut next = 0.6;
        while next < length {
            let (p, d) = line.at(next);
            let (low, high) = (around.terrain.height(p) - 0.5, height(next) - THICK_M);
            let clear = !around.net.on_carriageway(p, 0.9, false) && !around.houses.blocked(p, 0.5);
            if clear && high - low > 1.6 {
                let color = trim(Trim::Concrete, 0);
                self.kit
                    .cuboid((p, d), [0.28, 0.45], [low, high], color, Part::Solid);
                self.kit.cuboid(
                    (p, d),
                    [0.3, HALF_M],
                    [high - 0.45, high],
                    color,
                    Part::Shape,
                );
                next += 11.0;
            } else {
                next += 1.0;
            }
        }
        for (i, (s, out)) in [(0.0, -1.0), (length, 1.0)].into_iter().enumerate() {
            if !ramp[i] {
                self.flight(line.at(s).0, mul(line.at(s).1, out), top, around);
            }
        }
    }

    /// Stairs down from the end of a footbridge, along the road, on the side with
    /// more room.
    fn flight(&mut self, p: P2, out: P2, top: f64, around: &Around) {
        const HALF_M: f64 = 1.1;
        const SLOPE: f64 = 0.56;
        let landing = add(p, mul(out, HALF_M));
        let reach = |way: P2| {
            let foot = add(landing, mul(way, 9.0));
            let long = (top - around.terrain.height(foot)) / SLOPE;
            let blocked = (1..=8)
                .filter(|k| {
                    let q = add(landing, mul(way, long * f64::from(*k) / 8.0));
                    around.houses.blocked(q, 1.0) || around.net.on_carriageway(q, 1.0, false)
                })
                .count();
            (blocked, long.max(1.0))
        };
        let ways = [right(out), mul(right(out), -1.0)];
        let (a, b) = (reach(ways[0]), reach(ways[1]));
        let (way, long) = if a.0 <= b.0 {
            (ways[0], a.1)
        } else {
            (ways[1], b.1)
        };
        self.gangway(
            [
                [p[0], top, p[1]],
                [
                    landing[0] + out[0] * HALF_M,
                    top,
                    landing[1] + out[1] * HALF_M,
                ],
            ],
            [HALF_M, 0.35],
            0.0,
        );
        let foot = add(landing, mul(way, long));
        let low = around.terrain.height(foot) + KERB_M;
        let count = 6;
        for k in 0..count {
            let point = |k: usize| {
                let t = k as f64 / f64::from(count as u32);
                let q = lerp(landing, foot, t);
                [q[0], top + (low - top) * t, q[1]]
            };
            self.gangway(
                [point(k), point(k + 1)],
                [HALF_M, 0.35],
                long * k as f64 / 6.0,
            );
        }
        self.taken.push(([landing, foot], HALF_M + 0.4));
        let post = add(landing, mul(out, 0.2));
        let ground = around.terrain.height(post) - 0.5;
        self.kit.cuboid(
            (post, way),
            [0.3, 0.3],
            [ground, top - 0.35],
            trim(Trim::Concrete, 0),
            Part::Solid,
        );
    }

    /// A piece of deck with its mesh on both sides.
    fn gangway(&mut self, [a, b]: [P3; 2], [half, thick]: [f64; 2], from: f64) {
        let d = crate::kit::way(a, b);
        let n = right(d);
        let concrete = trim(Trim::Concrete, 0);
        let at = |p: P3, side: f64, up: f64| [p[0] + n[0] * side, p[1] + up, p[2] + n[1] * side];
        let face = |v: [P3; 4], normal: P3| {
            crate::mesh::quad(v.map(|at| crate::mesh::Vertex {
                at,
                normal,
                uv: [at[0], at[2]],
                color: concrete,
            }))
        };
        for (up, k) in [(0.0, 1.0), (-thick, -1.0)] {
            let v = [
                at(a, -half, up),
                at(b, -half, up),
                at(b, half, up),
                at(a, half, up),
            ];
            for t in face(v, [0.0, k, 0.0]) {
                self.kit.put(Surface::Trim, Part::Solid, t);
            }
        }
        for hand in [-1.0, 1.0] {
            let ends = [at(a, hand * half, -thick), at(b, hand * half, -thick)];
            let out = mul(n, hand);
            let beam = Look {
                surface: Surface::Trim,
                part: Part::Solid,
                color: concrete,
                from,
            };
            self.kit.wall(ends, [thick + 0.12; 2], out, beam);
            // Tall wire mesh, as over any highway.
            let mesh = Look {
                surface: Surface::Bars,
                part: Part::Detail,
                color: dressing::paint(4, Trim::Metal, 2, crate::buildings::Kind::Public),
                from,
            };
            let ends = [at(a, hand * half, 0.1), at(b, hand * half, 0.1)];
            self.kit.wall(ends, [1.9; 2], out, mesh);
        }
    }

    /// A flat roof on posts; over the pumps of a station it has a lit band with
    /// the name.
    fn roof(&mut self, ring: &[P2], tall: Option<f64>, fuel: bool, around: &Around) {
        let shape = poly::simplify(&poly::from_rings(&[ring.to_vec()]), 0.25);
        let Some(shape) = shape.into_iter().next() else {
            return;
        };
        let rim: Vec<P2> = shape[0].iter().map(|p| poly::p2(*p)).collect();
        let size = poly::shape_area(&shape);
        if size < 9.0 || rim.len() < 3 || size > 6000.0 {
            return;
        }
        let n = rim.len();
        let base = rim
            .iter()
            .map(|p| around.terrain.height(*p) + KERB_M)
            .fold(f64::MIN, f64::max);
        let high = tall.unwrap_or(3.4).clamp(2.6, 12.0);
        let (y, band) = if fuel {
            (base + high.clamp(4.8, 6.5) - 0.8, 0.85)
        } else {
            (base + high - 0.14, 0.14)
        };
        self.count.roofs += 1;
        let skin = trim(Trim::Sheet, 1);
        self.kit.sheet(&shape, y, false, skin);
        self.kit.sheet(&shape, y + band, true, skin);
        let longest = (0..n)
            .max_by(|a, b| {
                let long = |k: usize| dist(rim[k], rim[(k + 1) % n]);
                long(*a).total_cmp(&long(*b))
            })
            .unwrap_or(0);
        for k in 0..n {
            let (a, b) = (rim[k], rim[(k + 1) % n]);
            // The rim runs counter-clockwise in (x, z): outside is on its left.
            let out = mul(right(unit(sub(b, a))), -1.0);
            let long = dist(a, b);
            if !fuel {
                let look = Look {
                    surface: Surface::Trim,
                    part: Part::Shape,
                    color: skin,
                    from: 0.0,
                };
                let ends = [[a[0], y, a[1]], [b[0], y, b[1]]];
                self.kit.wall(ends, [band; 2], out, look);
                continue;
            }
            // Read by whoever stands outside: from its right end to the left one.
            let across = 6.8 * band;
            let mut bare = vec![[0.0, long]];
            if long > across + 1.0 {
                let from = (long - across) / 2.0;
                bare = vec![[0.0, from], [from + across, long]];
                let d = unit(sub(b, a));
                let ends = [from + across, from].map(|s| add(a, mul(d, s)));
                self.signs.push(Sign {
                    ends: ends.map(|p| add(p, mul(out, 0.01))),
                    y: [y, y + band],
                    letters: true,
                });
            }
            for [s0, s1] in bare {
                let d = unit(sub(b, a));
                self.signs.push(Sign {
                    ends: [s1, s0].map(|s| add(a, mul(d, s))),
                    y: [y, y + band],
                    letters: false,
                });
            }
        }
        // Posts on a grid along its longest side, in from the rim.
        let (a, b) = (rim[longest], rim[(longest + 1) % n]);
        let along = unit(sub(b, a));
        let deep = mul(right(along), 1.0);
        let reach = |d: P2| {
            let v = rim.iter().map(|p| crate::geo::dot(sub(*p, a), d));
            (
                v.clone().fold(f64::MAX, f64::min),
                v.fold(f64::MIN, f64::max),
            )
        };
        let ((u0, u1), (v0, v1)) = (reach(along), reach(deep));
        let inset = if fuel { 2.2 } else { 0.35 };
        let every = |from: f64, to: f64, step: f64| {
            let (from, to) = (from + inset, to - inset);
            if to - from < 1.0 {
                return vec![(from + to) / 2.0];
            }
            let n = ((to - from) / step).round().max(1.0) as usize;
            (0..=n)
                .map(|k| from + (to - from) * k as f64 / n as f64)
                .collect::<Vec<_>>()
        };
        let rings = [rim.clone()];
        let steel = trim(Trim::Sheet, 1);
        let rows = every(v0, v1, if fuel { 9.0 } else { 6.0 });
        let columns = every(u0, u1, if fuel { 7.0 } else { 6.0 });
        for v in &rows {
            for u in &columns {
                let p = add(a, add(mul(along, *u), mul(deep, *v)));
                if !crate::geo::inside(p, &rings)
                    || around.net.on_carriageway(p, 0.6, false)
                    || around.houses.blocked(p, 0.2)
                {
                    continue;
                }
                let foot = around.terrain.height(p) - 0.3;
                let half = if fuel { 0.17 } else { 0.06 };
                self.kit
                    .cuboid((p, along), [half, half], [foot, y], steel, Part::Solid);
                self.taken.push(([p, p], 0.7));
                if fuel {
                    self.lamps
                        .push([p[0] + deep[0] * 1.6, y - 0.05, p[1] + deep[1] * 1.6]);
                }
            }
        }
        if fuel {
            for v in &rows {
                for w in columns.windows(2) {
                    let p = add(a, add(mul(along, (w[0] + w[1]) / 2.0), mul(deep, *v)));
                    if crate::geo::inside(p, &rings)
                        && !around.net.on_carriageway(p, 1.6, false)
                        && !around.houses.blocked(p, 1.2)
                    {
                        self.pump(p, along, around);
                    }
                }
            }
        }
        // Nothing grows through it.
        let middle = add(
            a,
            add(mul(along, (u0 + u1) / 2.0), mul(deep, (v0 + v1) / 2.0)),
        );
        let half = mul(along, ((u1 - u0) - (v1 - v0)).max(0.0) / 2.0);
        self.taken
            .push(([sub(middle, half), add(middle, half)], (v1 - v0) / 2.0));
    }

    /// Two pumps on their island.
    fn pump(&mut self, p: P2, along: P2, around: &Around) {
        let foot = around.terrain.height(p) + KERB_M;
        let top = foot + 0.17;
        let stone = trim(Trim::Concrete, 0);
        self.kit.cuboid(
            (p, along),
            [2.3, 0.5],
            [foot - 0.4, top],
            stone,
            Part::Solid,
        );
        for side in [-1.0, 1.0] {
            let q = add(p, mul(along, side * 1.1));
            let y = |a: f64, b: f64| [top + a, top + b];
            let body = trim(Trim::Sheet, 1);
            self.kit
                .cuboid((q, along), [0.45, 0.26], y(0.0, 1.75), body, Part::Solid);
            let glass = trim(Trim::Window, 0);
            self.kit
                .cuboid((q, along), [0.34, 0.275], y(0.95, 1.4), glass, Part::Detail);
            let hose = trim(Trim::Metal, 0);
            self.kit
                .cuboid((q, along), [0.52, 0.08], y(0.35, 1.3), hose, Part::Detail);
        }
    }

    /// A plaza over a ramp: a roof, an island with its booth between every two
    /// lanes, and the bars up for whoever has the tag.
    fn toll(&mut self, node: P2, around: &Around) {
        const DEEP_M: f64 = 7.0;
        const ISLAND_M: f64 = 9.0;
        let net = around.net;
        let found = net
            .near(node, 6.0)
            .into_iter()
            .map(|i| (net.edges[i].nearest(node), i))
            .filter(|(_, i)| net.edges[*i].one_way && !net.edges[*i].bridge)
            .min_by(|a, b| a.0.1.total_cmp(&b.0.1));
        let Some(((s, _), i)) = found else { return };
        let (p, d, half) = net.edges[i].at(s);
        let lanes = net.edges[i].lanes.clamp(1, 5);
        self.count.tolls += 1;
        let n = right(d);
        let ground = around.terrain.height(p);
        let (low, high) = (ground + 5.4, ground + 6.5);
        let wide = half + 2.6;
        let white = trim(Trim::Sheet, 1);
        self.kit
            .cuboid((p, d), [DEEP_M, wide], [low, high], white, Part::Shape);
        // A band of colour along both faces, and the state of each lane.
        for way in [-1.0, 1.0] {
            let q = add(p, mul(d, way * (DEEP_M + 0.05)));
            self.kit.cuboid(
                (q, d),
                [0.04, wide],
                [low + 0.32, high - 0.32],
                trim(Trim::Paint, 1),
                Part::Shape,
            );
        }
        let concrete = trim(Trim::Concrete, 0);
        for k in 0..=lanes {
            let across = -half + 2.0 * half * f64::from(k) / f64::from(lanes);
            let outer = k == 0 || k == lanes;
            let across = if outer {
                across + across.signum() * 0.9
            } else {
                across
            };
            let q = add(p, mul(n, across));
            let foot = around.terrain.height(q);
            let thin = 0.42;
            self.kit.cuboid(
                (q, d),
                [ISLAND_M, thin],
                [foot - 0.4, foot + 0.24],
                concrete,
                Part::Solid,
            );
            // The nose that takes the blow.
            let nose = add(q, mul(d, -ISLAND_M + 0.7));
            self.kit.cuboid(
                (nose, d),
                [0.5, thin],
                [foot + 0.2, foot + 1.1],
                trim(Trim::Hoarding, 0),
                Part::Solid,
            );
            for way in [-1.0, 1.0] {
                let post = add(q, mul(d, way * (DEEP_M - 1.2)));
                self.kit
                    .cuboid((post, d), [0.16, 0.16], [foot, low], white, Part::Solid);
            }
            self.taken
                .push(([add(q, mul(d, -ISLAND_M)), add(q, mul(d, ISLAND_M))], 0.8));
            if k == 0 {
                continue;
            }
            // The booth looks at the lane on its left.
            let y = |a: f64, b: f64| [foot + 0.24 + a, foot + 0.24 + b];
            let body = trim(Trim::Plaster, 2);
            self.kit
                .cuboid((q, d), [1.1, 0.4], y(0.0, 1.05), body, Part::Solid);
            let glass = trim(Trim::Window, 0);
            self.kit
                .cuboid((q, d), [1.08, 0.38], y(1.05, 2.1), glass, Part::Solid);
            self.kit
                .cuboid((q, d), [1.2, 0.46], y(2.1, 2.25), white, Part::Detail);
            // The bar stays up.
            let gate = add(q, mul(d, 2.6));
            self.kit
                .cuboid((gate, d), [0.16, 0.16], y(0.0, 0.95), body, Part::Detail);
            let at = |up: f64, out: f64| {
                let g = add(gate, mul(n, -out));
                [g[0], foot + 0.24 + up, g[1]]
            };
            self.kit.bar(
                at(0.85, 0.2),
                at(3.2, 0.5),
                0.04,
                trim(Trim::Hoarding, 0),
                Part::Detail,
            );
            let lane = f64::from(k) - 0.5;
            let middle = -half + 2.0 * half * lane / f64::from(lanes);
            let light = add(add(p, mul(n, middle)), mul(d, -DEEP_M - 0.12));
            let lamp = trim(Trim::Lamp, 2);
            self.kit.cuboid(
                (light, d),
                [0.05, 0.28],
                [low + 0.3, low + 0.75],
                lamp,
                Part::Shape,
            );
            let under = add(p, mul(n, middle));
            self.lamps.push([under[0], low - 0.05, under[1]]);
        }
    }
}
