//! Drives over the finished files the way the game will: colliders, borders,
//! street graph. Knows nothing about how they were made.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use dc_world::{
    BLOCK_SIZE_M, Block, BlockId, City, Company, LifeMap, Manifest, PlaceMap, Prop, PropKind,
    Street, StreetGraph, Surface, WalkMap,
};
use dc_world::{Phase, Signal};
use rayon::prelude::*;

use crate::error::{ImportError, Result};
use crate::geo::{P2, Rect, dist, dot, draw, lerp, sub, unit};
use crate::ground::KERB_M;

const CELL_M: f64 = 4.0;
/// Drives to check in the first area: the street, from where, towards where and
/// for how long at least.
const PAULISTA: [(&str, P2, P2, f64); 5] = [
    ("Avenida Paulista", [-560.0, -470.0], [0.72, 0.69], 2300.0),
    ("Avenida Paulista", [1150.0, 1070.0], [-0.72, -0.69], 2300.0),
    ("Rua Augusta", [-300.0, -330.0], [0.6, -0.8], 700.0),
    ("Rua Augusta", [-900.0, 200.0], [0.6, -0.8], 700.0),
    ("Rua Haddock Lobo", [-700.0, -230.0], [-0.7, 0.7], 300.0),
];
/// The map ends behind its hoardings, this wide with their cones.
const EDGE_M: f64 = 3.5;

/// One solid triangle in the world frame.
type Triangle = ([[f64; 3]; 3], Surface);

/// Vertical and horizontal probes into the colliders.
pub struct Probe {
    floors: HashMap<(i32, i32), Vec<Triangle>>,
    walls: HashMap<(i32, i32), Vec<[[f64; 3]; 3]>>,
    /// Upright faces of the pavement.
    kerbs: HashMap<(i32, i32), Vec<[[f64; 3]; 3]>>,
    ids: BTreeSet<BlockId>,
}

fn is_floor(s: Surface) -> bool {
    !matches!(s, Surface::Facade | Surface::Concrete | Surface::Roof)
}

/// Three corners on the map.
pub type Solid = [[f64; 3]; 3];

/// The triangles that the line from `a` to `b`, a cell long at most, goes through.
fn hits(
    triangles: &HashMap<(i32, i32), Vec<Solid>>,
    a: [f64; 3],
    b: [f64; 3],
) -> impl Iterator<Item = Solid> {
    let cell = |p: [f64; 3]| {
        (
            (p[0] / CELL_M).floor() as i32,
            (p[2] / CELL_M).floor() as i32,
        )
    };
    let mut cells = vec![cell(a), cell(b)];
    cells.dedup();
    let less = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let x = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let i = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let d = less(b, a);
    cells
        .into_iter()
        .filter_map(|c| triangles.get(&c))
        .flatten()
        .copied()
        .filter(move |t| {
            // Moller-Trumbore.
            let (e1, e2) = (less(t[1], t[0]), less(t[2], t[0]));
            let h = x(d, e2);
            let det = i(e1, h);
            if det.abs() < 1e-12 {
                return false;
            }
            let s = less(a, t[0]);
            let u = i(s, h) / det;
            let q = x(s, e1);
            let v = i(d, q) / det;
            let k = i(e2, q) / det;
            u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&k)
        })
}

impl Probe {
    /// On the map, with a margin all around.
    fn within(&self, p: P2, margin: f64) -> bool {
        [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .iter()
            .all(|(x, z)| {
                let (x, z) = (p[0] + x * margin, p[1] + z * margin);
                self.ids.contains(&BlockId::containing(x as f32, z as f32))
            })
    }

    pub fn new(blocks: &[Block]) -> Self {
        let mut out = Self {
            floors: HashMap::new(),
            walls: HashMap::new(),
            kerbs: HashMap::new(),
            ids: blocks.iter().map(|b| b.id).collect(),
        };
        for block in blocks {
            let (ox, oz) = block.id.origin();
            for c in &block.colliders {
                for t in c.indices.as_chunks::<3>().0 {
                    let v = t.map(|i| {
                        let p = c.positions[i as usize];
                        [f64::from(p[0] + ox), f64::from(p[1]), f64::from(p[2] + oz)]
                    });
                    let cell = |k: usize| {
                        let lo = v[0][k].min(v[1][k]).min(v[2][k]);
                        let hi = v[0][k].max(v[1][k]).max(v[2][k]);
                        (lo / CELL_M).floor() as i32..=(hi / CELL_M).floor() as i32
                    };
                    let plan = |k: usize| [v[k][0], v[k][2]];
                    let side = |k: usize| sub(plan(k), plan(0));
                    let upright = crate::geo::cross(side(1), side(2)).abs() < 1e-6;
                    for z in cell(2) {
                        for x in cell(0) {
                            if upright && c.surface == Surface::Sidewalk {
                                out.kerbs.entry((x, z)).or_default().push(v);
                            }
                            if is_floor(c.surface) {
                                out.floors.entry((x, z)).or_default().push((v, c.surface));
                            } else {
                                out.walls.entry((x, z)).or_default().push(v);
                            }
                        }
                    }
                }
            }
        }
        out
    }

    /// Heights of every floor above and below a point of the plan.
    pub fn floors(&self, p: P2) -> Vec<(f64, Surface)> {
        let cell = (
            (p[0] / CELL_M).floor() as i32,
            (p[1] / CELL_M).floor() as i32,
        );
        let mut out: Vec<(f64, Surface)> = Vec::new();
        for (t, surface) in self.floors.get(&cell).into_iter().flatten() {
            let q = |k: usize| [t[k][0], t[k][2]];
            let (a, b, c) = (q(0), q(1), q(2));
            let area = crate::geo::cross(sub(b, a), sub(c, a));
            if area.abs() < 1e-9 {
                continue;
            }
            let wb = crate::geo::cross(sub(p, a), sub(c, a)) / area;
            let wc = crate::geo::cross(sub(b, a), sub(p, a)) / area;
            let wa = 1.0 - wb - wc;
            const SLACK: f64 = -1e-7;
            if wa >= SLACK && wb >= SLACK && wc >= SLACK {
                out.push((wa * t[0][1] + wb * t[1][1] + wc * t[2][1], *surface));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// The floor nearest to an expected height.
    pub fn floor(&self, p: P2, expected: f64) -> Option<(f64, Surface)> {
        self.floors(p)
            .into_iter()
            .min_by(|a, b| (a.0 - expected).abs().total_cmp(&(b.0 - expected).abs()))
    }

    /// Whether something solid stands between two points, 0.3 to 1.5 m up.
    pub fn wall_between(&self, a: P2, b: P2, y: f64) -> bool {
        [0.3, 0.9, 1.5]
            .iter()
            .any(|up| self.wall_at(a, b, y + up).next().is_some())
    }

    fn wall_at(&self, a: P2, b: P2, y: f64) -> impl Iterator<Item = Solid> {
        hits(&self.walls, [a[0], y, a[1]], [b[0], y, b[1]])
    }

    /// Everything a car would hit between two points of the road.
    pub fn solids(&self, ends: [(P2, f64); 2]) -> Vec<Solid> {
        let [(a, _), (b, y)] = ends;
        let steps = (1..=6).map(|k| y + 0.3 * f64::from(k) - 0.15);
        let mut out: Vec<Solid> = steps.flat_map(|y| self.wall_at(a, b, y)).collect();
        out.extend(
            [0.3, 0.9, 1.5]
                .iter()
                .flat_map(|up| self.wall_at(a, b, y + up)),
        );
        out.extend(self.kerbs_at(ends[0], ends[1]));
        out
    }

    /// Whether something solid is a hand away.
    pub fn against_wall(&self, p: P2, y: f64) -> bool {
        ring(p, 0.2).any(|q| self.wall_between(p, q, y))
    }

    /// Whether whoever stays there has firm ground under the feet, and whether a
    /// wall within reach.
    pub fn footing(&self, p: P2, y: f64) -> (bool, bool) {
        let firm = self.floor(p, y).is_some_and(|f| {
            (f.0 - y).abs() < 0.06 && !matches!(f.1, Surface::Asphalt | Surface::Cobble)
        });
        let reach = [[0.2, 0.0], [-0.2, 0.0], [0.0, 0.2], [0.0, -0.2]];
        let walled = reach
            .iter()
            .any(|d| self.wall_between(p, crate::geo::add(p, *d), y + 0.2));
        (firm, walled)
    }

    pub fn on_road(&self, p: P2, y: f64) -> bool {
        self.floor(p, y).is_some_and(|f| {
            (f.0 - y).abs() < 1.5 && matches!(f.1, Surface::Asphalt | Surface::Cobble)
        })
    }

    /// Whether a tree here would lean over the kerb.
    pub fn by_the_road(&self, p: P2, y: f64) -> bool {
        ring(p, 1.15).any(|q| self.on_road(q, y))
    }

    /// Whether a kerb lies across the way between two points of the road.
    pub fn kerb_between(&self, a: (P2, f64), b: (P2, f64)) -> bool {
        self.kerbs_at(a, b).next().is_some()
    }

    fn kerbs_at(&self, a: (P2, f64), b: (P2, f64)) -> impl Iterator<Item = Solid> {
        let over = |(p, y): (P2, f64)| [p[0], y + KERB_M * 0.5, p[1]];
        hits(&self.kerbs, over(a), over(b))
    }
}

fn ring(p: P2, r: f64) -> impl Iterator<Item = P2> {
    (0..12).map(move |k| {
        let (s, c) = (f64::from(k) * std::f64::consts::TAU / 12.0).sin_cos();
        [p[0] + r * c, p[1] + r * s]
    })
}

/// Highest floor under a point, for placing a preview camera.
pub fn ground_at(blocks: &[Block], p: [f32; 2]) -> Option<(f32, Surface)> {
    let id = BlockId::containing(p[0], p[1]);
    let block = blocks.iter().find(|b| b.id == id)?;
    let floors = Probe::new(std::slice::from_ref(block)).floors(p.map(f64::from));
    floors.last().map(|(h, s)| (*h as f32, *s))
}

/// Streets of one name in driving order from the one nearest to `from`.
pub fn chain(graph: &StreetGraph, name: &str, from: P2, toward: P2) -> Vec<Vec<[f32; 3]>> {
    let flat = |p: &[f32; 3]| [f64::from(p[0]), f64::from(p[2])];
    let run = |s: &Street| unit(sub(flat(&s.points[s.points.len() - 1]), flat(&s.points[0])));
    // Every way to drive every stretch.
    let mut legs: Vec<(u32, u32, Vec<[f32; 3]>, P2)> = Vec::new();
    for s in graph.streets.iter().filter(|s| s.name == name) {
        legs.push((s.start_node, s.end_node, s.points.clone(), run(s)));
        if !s.one_way {
            let mut back = s.points.clone();
            back.reverse();
            legs.push((
                s.end_node,
                s.start_node,
                back,
                crate::geo::mul(run(s), -1.0),
            ));
        }
    }
    let gap = |points: &[[f32; 3]]| {
        points
            .windows(2)
            .map(|w| crate::geo::project(from, flat(&w[0]), flat(&w[1])).1)
            .fold(f64::MAX, f64::min)
    };
    let first = legs
        .iter()
        .enumerate()
        .filter(|(_, l)| dot(l.3, toward) > 0.0)
        .min_by(|a, b| gap(&a.1.2).total_cmp(&gap(&b.1.2)))
        .map(|(i, _)| i);
    let Some(mut at) = first else {
        return Vec::new();
    };
    let mut used = vec![false; legs.len()];
    let mut out = Vec::new();
    loop {
        used[at] = true;
        out.push(legs[at].2.clone());
        let (node, points) = (legs[at].1, &legs[at].2);
        let n = points.len();
        let heading = unit(sub(flat(&points[n - 1]), flat(&points[n - 2])));
        let next = legs
            .iter()
            .enumerate()
            .filter(|(i, l)| !used[*i] && l.0 == node)
            .map(|(i, l)| (i, dot(heading, unit(sub(flat(&l.2[1]), flat(&l.2[0]))))))
            .filter(|(_, straight)| *straight > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match next {
            Some((i, _)) => at = i,
            None => return out,
        }
    }
}

#[derive(Debug, Default)]
struct Ride {
    metres: usize,
    missing: usize,
    walls: usize,
    kerbs: usize,
    off_road: usize,
    step: f64,
    step_at: P2,
    bend: f64,
    bend_at: P2,
    /// How many second differences are above the target.
    rough: usize,
    /// Where ground was missing, a wall stood, the carriageway was missed and a
    /// kerb lay across.
    trouble: [P2; 4],
    /// Least height between the street and a deck above it, road to road.
    headroom: f64,
    headroom_at: P2,
    steepest: f64,
    first: f64,
    last: f64,
    low: f64,
    high: f64,
}

/// A point every metre along the legs, `side` metres to the right.
/// A point for each metre of the way, beside its line by `side`.
pub fn samples(probe: &Probe, legs: &[Vec<[f32; 3]>], side: f64) -> Vec<(P2, f64)> {
    let mut line: Vec<[f32; 3]> = Vec::new();
    for p in legs.iter().flatten() {
        if line.last() != Some(p) {
            line.push(*p);
        }
    }
    let mut points: Vec<(P2, f64)> = Vec::new();
    let mut carry = 0.0;
    for w in line.windows(2) {
        let flat = |p: &[f32; 3]| [f64::from(p[0]), f64::from(p[2])];
        let (a, b) = (flat(&w[0]), flat(&w[1]));
        let length = dist(a, b);
        let across = crate::geo::mul(crate::geo::right(unit(sub(b, a))), side);
        let mut s = carry;
        while s < length {
            let t = s / length;
            let y = f64::from(w[0][1]) + t * f64::from(w[1][1] - w[0][1]);
            points.push((crate::geo::add(lerp(a, b, t), across), y));
            s += 1.0;
        }
        carry = s - length;
    }
    // The last metres before the end of the map are behind a hoarding.
    points.retain(|(p, _)| probe.within(*p, EDGE_M));
    points
}

fn ride(probe: &Probe, legs: &[Vec<[f32; 3]>], side: f64) -> Ride {
    let points = samples(probe, legs, side);
    let mut r = Ride {
        metres: points.len(),
        low: f64::MAX,
        high: f64::MIN,
        headroom: f64::MAX,
        ..Ride::default()
    };
    let mut before: Vec<f64> = Vec::new();
    for (i, (p, y)) in points.iter().enumerate() {
        let Some((h, surface)) = probe.floor(*p, *y) else {
            r.missing += 1;
            r.trouble[0] = *p;
            before.clear();
            continue;
        };
        let above = probe
            .floors(*p)
            .into_iter()
            .map(|f| f.0 - h)
            .find(|up| *up > 0.3);
        if above.is_some_and(|up| up < r.headroom) {
            (r.headroom, r.headroom_at) = (above.unwrap_or(f64::MAX), *p);
        }
        if !matches!(surface, Surface::Asphalt | Surface::Cobble) {
            r.off_road += 1;
            r.trouble[2] = *p;
        }
        if i > 0 && probe.wall_between(points[i - 1].0, *p, h) {
            r.walls += 1;
            r.trouble[1] = *p;
        }
        let kerb = |last: &f64| probe.kerb_between((points[i - 1].0, *last), (*p, h));
        if before.last().is_some_and(kerb) {
            r.kerbs += 1;
            r.trouble[3] = *p;
        }
        if before.is_empty() && r.low == f64::MAX {
            r.first = h;
        }
        r.last = h;
        (r.low, r.high) = (r.low.min(h), r.high.max(h));
        if let Some(last) = before.last() {
            let d = (h - last).abs();
            if d > r.step {
                (r.step, r.step_at) = (d, *p);
            }
            if before.len() >= 2 {
                let bend = (h - 2.0 * last + before[before.len() - 2]).abs();
                if bend > r.bend {
                    (r.bend, r.bend_at) = (bend, *p);
                }
                r.rough += usize::from(bend > 0.03);
            }
        }
        before.push(h);
        if before.len() > 20 {
            let grade = (h - before[before.len() - 21]) / 20.0;
            if grade.abs() > r.steepest.abs() {
                r.steepest = grade;
            }
        }
    }
    r
}

struct Report {
    failed: usize,
}

impl Report {
    fn check(&mut self, ok: bool, what: &str) {
        println!("{} {what}", if ok { "OK  " } else { "FAIL" });
        self.failed += usize::from(!ok);
    }
}

/// Compares both sides of every border: points, mismatches, largest step.
pub fn borders(blocks: &[Block], probes: &HashMap<BlockId, Probe>) -> (usize, usize, f64) {
    const NUDGE: f64 = 0.004;
    const ASIDE: f64 = 0.03;
    let size = f64::from(BLOCK_SIZE_M);
    let results: Vec<(usize, usize, f64)> = blocks
        .par_iter()
        .map(|b| {
            let mut out = (0, 0, 0.0f64);
            let (ox, oz) = b.id.origin();
            let (ox, oz) = (f64::from(ox), f64::from(oz));
            for (dx, dz) in [(1, 0), (0, 1)] {
                let Some(other) = probes.get(&BlockId {
                    x: b.id.x + dx,
                    z: b.id.z + dz,
                }) else {
                    continue;
                };
                let own = &probes[&b.id];
                for k in 0..1024 {
                    let s = (f64::from(k) + 0.37) * size / 1024.0;
                    let (p, q) = if dx == 1 {
                        ([ox + size - NUDGE, oz + s], [ox + size + NUDGE, oz + s])
                    } else {
                        ([ox + s, oz + size - NUDGE], [ox + s, oz + size + NUDGE])
                    };
                    out.0 += 1;
                    let step = |by: f64| {
                        let q = [q[0] + by * f64::from(dz), q[1] + by * f64::from(dx)];
                        let p = [p[0] + by * f64::from(dz), p[1] + by * f64::from(dx)];
                        let (a, c) = (own.floors(p), other.floors(q));
                        let (Some(a), Some(c)) = (a.first(), c.first()) else {
                            return f64::MAX;
                        };
                        if a.1 == c.1 { (a.0 - c.0).abs() } else { 0.0 }
                    };
                    // Right on the edge of a tube the two sides may well see
                    // different floors: then a finger's width further both agree.
                    let mut most = step(0.0);
                    if most > 0.01 {
                        most = most.min(step(ASIDE)).min(step(-ASIDE));
                    }
                    // On the bank of a cutting the ground falls by more than that
                    // between the two points: what counts is where each side ends.
                    if most > 0.01 && most < f64::MAX {
                        let edge = |probe: &Probe, p: P2, back: f64| {
                            let from = [p[0] + back * f64::from(dx), p[1] + back * f64::from(dz)];
                            let at = |p| probe.floors(p).first().map_or(f64::NAN, |f| f.0);
                            1.5 * at(p) - 0.5 * at(from)
                        };
                        let ends = edge(own, p, -2.0 * NUDGE) - edge(other, q, 2.0 * NUDGE);
                        most = most.min(ends.abs());
                    }
                    if most == f64::MAX {
                        out.1 += 1;
                        continue;
                    }
                    out.2 = out.2.max(most);
                    out.1 += usize::from(most > 0.01);
                }
            }
            out
        })
        .collect();
    results
        .into_iter()
        .fold((0, 0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2.max(b.2)))
}

/// Props stand on something that is not a carriageway, and face what they serve.
fn props(blocks: &[Block], probe: &Probe, report: &mut Report) {
    #[derive(Default)]
    struct Count {
        all: usize,
        on_road: usize,
        floating: usize,
        near_kerb: usize,
        turned: usize,
        in_wall: usize,
    }
    let road = |p: P2, y: f64| probe.on_road(p, y);
    let mut counts: BTreeMap<u8, Count> = BTreeMap::new();
    for b in blocks {
        let (ox, oz) = b.id.origin();
        for prop in &b.props {
            let c = counts.entry(prop.kind as u8).or_default();
            let y = f64::from(prop.position[1]);
            let p = [
                f64::from(prop.position[0] + ox),
                f64::from(prop.position[2] + oz),
            ];
            c.all += 1;
            // Cones close the streets where the map ends.
            let closes = prop.kind == PropKind::Cone && !probe.within(p, 2.0 * EDGE_M);
            // The one thing that stands with a leg on each side of the street.
            if prop.kind == PropKind::Gate {
                let across = crate::geo::right(crate::props::facing(prop.yaw));
                let leg = f64::from(dc_world::GATE_HALF_M * prop.scale);
                for side in [leg, -leg] {
                    let foot = crate::geo::add(p, crate::geo::mul(across, side));
                    c.on_road += usize::from(road(foot, y));
                    c.floating +=
                        usize::from(probe.floor(foot, y).is_none_or(|f| (f.0 - y).abs() > 0.3));
                }
                continue;
            }
            if !closes && road(p, y) {
                c.on_road += 1;
                println!(
                    "     {:?} on a carriageway at ({:.1}, {:.1}): {y:.2} over {:?}",
                    prop.kind,
                    p[0],
                    p[1],
                    probe.floors(p)
                );
            }
            let floating = match prop.kind {
                // Hangs well above whoever walks below.
                // Over the door of its bar, at the height of the sign.
                PropKind::Neon => {
                    let mut floors = probe.floors(p).into_iter();
                    !floors.any(|f| f.0 > y - 3.6 && f.0 < y - 1.9)
                }
                PropKind::Downlight => probe.floors(p).iter().any(|f| f.0 > y - 3.0 && f.0 < y),
                _ => probe.floor(p, y).is_none_or(|f| (f.0 - y).abs() > 0.03),
            };
            c.floating += usize::from(floating);
            if floating {
                println!(
                    "     {:?} off the ground at ({:.1}, {:.1}): {y:.2} over {:?}",
                    prop.kind,
                    p[0],
                    p[1],
                    probe.floors(p)
                );
            }
            let ahead = crate::geo::add(p, crate::geo::mul(crate::props::facing(prop.yaw), 1.5));
            match prop.kind {
                PropKind::Tree | PropKind::Grove => {
                    c.near_kerb += usize::from(probe.by_the_road(p, y))
                }
                PropKind::StreetLight
                | PropKind::Lantern
                | PropKind::AvenueLight
                | PropKind::Pole => {
                    // On a border the road may be in the next area.
                    c.turned += usize::from(!road(ahead, y) && probe.within(ahead, 0.0))
                }
                _ => {}
            }
            if probe.against_wall(p, y) {
                c.in_wall += 1;
                println!(
                    "     {:?} against a wall at ({:.1}, {:.1})",
                    prop.kind, p[0], p[1]
                );
            }
        }
    }
    for (kind, c) in counts {
        report.check(
            c.on_road + c.floating + c.near_kerb + c.turned + c.in_wall == 0,
            &format!(
                "{} {:?}: {} on a carriageway, {} off the ground, {} too close to the kerb, {} not facing the road, {} in a wall",
                c.all, PropKind::ALL[usize::from(kind)], c.on_road, c.floating, c.near_kerb, c.turned, c.in_wall
            ),
        );
    }
}

fn on_foot(map: &WalkMap, probe: &Probe, report: &mut Report) {
    let mut steps = 0;
    let (mut off, mut walls) = (0, 0);
    for line in &map.walks {
        for w in line.points.windows(2) {
            let [a, b] = [w[0], w[1]].map(|p| [f64::from(p[0]), f64::from(p[2])]);
            let y = f64::from(w[0][1]);
            steps += 1;
            if probe.wall_between(a, b, y + 0.5) {
                walls += 1;
                if walls <= 40 {
                    println!("     on foot through a wall at ({:.0}, {:.0})", a[0], a[1]);
                }
            }
            off += usize::from(
                probe
                    .floor(a, y)
                    .is_none_or(|f| f.1 != Surface::Sidewalk || (f.0 - y).abs() > 0.05),
            );
        }
    }
    report.check(
        off * 1000 < steps && walls * 1000 < steps,
        &format!(
            "{} walks, {steps} steps: {off} off the pavement, {walls} through a wall",
            map.walks.len()
        ),
    );
    let wet = |p: &[f32; 3]| {
        let at = [f64::from(p[0]), f64::from(p[2])];
        probe
            .floor(at, f64::from(p[1]))
            .is_none_or(|f| f.1 == Surface::Asphalt || (f.0 - f64::from(p[1])).abs() > 0.3)
    };
    let bad = map.crossings.iter().filter(|c| c.ends.iter().any(wet));
    let bad = bad.count();
    report.check(
        bad * 50 < map.crossings.len(),
        &format!("{} crossings: {bad} end on the road", map.crossings.len()),
    );
}

/// The big map has something to say, and only about places the player can see.
fn marked(map: &PlaceMap, ids: &[BlockId], report: &mut Report) {
    let inside = |at: [f32; 2]| ids.contains(&BlockId::containing(at[0], at[1]));
    let (all, wrong): (Vec<_>, Vec<_>) = map
        .places
        .iter()
        .partition(|p| !p.name.trim().is_empty() && inside(p.at));
    for place in &wrong {
        println!("     {:?} {:?} at {:?}", place.kind, place.name, place.at);
    }
    let open = map.outlines.iter().filter(|o| o.corners.len() % 3 != 0);
    let open = open.count();
    report.check(
        !all.is_empty() && wrong.is_empty() && open == 0,
        &format!(
            "{} places on the big map: {} outside or nameless, {open} outlines with a broken triangle",
            map.places.len(),
            wrong.len()
        ),
    );
}

/// Those who stay stand on solid ground, and nobody inside a wall or on a road.
fn staying(map: &LifeMap, probe: &Probe, report: &mut Report) {
    let (mut all, mut wrong) = (0, 0);
    let mut by_company: BTreeMap<u8, usize> = BTreeMap::new();
    for g in &map.gatherings {
        *by_company.entry(g.company as u8).or_default() += 1;
        // The first of a queue is the door itself.
        let door = usize::from(g.company == Company::Queue);
        for spot in g.spots.iter().skip(door) {
            let p = [f64::from(spot.at[0]), f64::from(spot.at[2])];
            let y = f64::from(spot.at[1]);
            let (firm, walled) = probe.footing(p, y);
            all += 1;
            if !firm || walled {
                wrong += 1;
                let floor = probe.floor(p, y);
                println!(
                    "     {:?} at ({:.1}, {:.1}): floor {floor:?} for {y:.2}, wall {walled}",
                    g.company, p[0], p[1]
                );
            }
        }
    }
    report.check(
        wrong == 0,
        &format!("{all} people stay, {by_company:?} by company: {wrong} badly placed"),
    );
    for ride in &map.rides {
        let off = ride.points.iter().filter(|p| {
            let at = [f64::from(p[0]), f64::from(p[2])];
            let floor = probe.floor(at, f64::from(p[1]));
            floor.is_none_or(|f| (f.0 - f64::from(p[1])).abs() > 0.12)
        });
        let off = off.count();
        report.check(
            off * 100 < ride.points.len(),
            &format!(
                "bicycle lane of {} points and {} lights: {off} points off the ground",
                ride.points.len(),
                ride.halts.len()
            ),
        );
    }
    println!(
        "     {} sources of sound, {} cars to be seen",
        map.sources.len(),
        map.shown.len()
    );
}

/// Streets that cross must not be green together.
fn lights(blocks: &[Block], report: &mut Report) {
    let all: Vec<(P2, P2, Phase)> = blocks
        .iter()
        .flat_map(|b| {
            let (x, z) = b.id.origin();
            b.props
                .iter()
                .filter(|p| p.kind.is_signal())
                .filter_map(move |p| {
                    let at = [f64::from(p.position[0] + x), f64::from(p.position[2] + z)];
                    Some((at, crate::props::facing(p.yaw), p.phase?))
                })
        })
        .collect();
    // The plans differ from cycle to cycle, so a few of them are played through.
    let open = |a: &Phase, b: &Phase| {
        (0..600).any(|t| {
            [a, b]
                .iter()
                .all(|p| p.signal(f64::from(t), false) != Signal::Stop)
        })
    };
    let (mut pairs, mut clash) = (0, 0);
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            if crate::geo::dist(a.0, b.0) < 25.0 && crate::geo::dot(a.1, b.1).abs() < 0.5 {
                pairs += 1;
                if open(&a.2, &b.2) {
                    clash += 1;
                    let apart = crate::geo::dot(a.1, b.1).abs().acos().to_degrees();
                    println!(
                        "     green together at ({:.0}, {:.0}), {apart:.0} degrees apart, one plan: {}",
                        a.0[0],
                        a.0[1],
                        a.2.timing == b.2.timing
                    );
                }
            }
        }
    }
    let plans: BTreeSet<_> = all
        .iter()
        .map(|(.., p)| (p.timing.cycle_s, p.timing.lead_s, p.timing.seed))
        .collect();
    report.check(
        plans.len() * 6 > all.len(),
        &format!("{} plans among {} traffic lights", plans.len(), all.len()),
    );
    report.check(
        // Streets that meet at 60 degrees may count as one way: two of them at most
        // where there are few pairs.
        clash <= (pairs / 20).max(2),
        &format!(
            "{} traffic lights: of {pairs} pairs across each other, {clash} are green together",
            all.len()
        ),
    );
}

/// Drives and walks over the borders between the areas, as the game will with
/// all of them open.
pub fn between(folders: &[PathBuf], shut: &[Rect]) -> Result<()> {
    const NEAR_M: f64 = 40.0;
    let Some(first) = folders.first().filter(|_| folders.len() > 1) else {
        return Ok(());
    };
    println!("== borders");
    let mut whose: HashMap<BlockId, usize> = HashMap::new();
    for (n, folder) in folders.iter().enumerate() {
        whose.extend(crate::manifest(folder)?.block_ids().map(|id| (id, n)));
    }
    let around = |id: BlockId| {
        (-1..=1).flat_map(move |x| {
            (-1..=1).map(move |z| BlockId {
                x: id.x + x,
                z: id.z + z,
            })
        })
    };
    let mut blocks = Vec::new();
    for (n, folder) in folders.iter().enumerate() {
        let by_a_border = |id: &BlockId| {
            whose[id] == n && around(*id).any(|b| whose.get(&b).is_some_and(|m| *m != n))
        };
        let mut ids: Vec<BlockId> = whose.keys().copied().filter(by_a_border).collect();
        ids.sort_unstable();
        blocks.extend(crate::load(folder, "blocks", &ids)?);
    }
    let mut report = Report { failed: 0 };
    let probes: HashMap<BlockId, Probe> = blocks
        .par_iter()
        .map(|b| (b.id, Probe::new(std::slice::from_ref(b))))
        .collect();
    let (tested, bad, gap) = borders(&blocks, &probes);
    report.check(
        bad == 0,
        &format!(
            "{tested} points on the borders: {bad} mismatched, largest step {:.1} mm",
            gap * 1000.0
        ),
    );
    let probe = Probe::new(&blocks);
    let near = |p: P2| {
        let owner = |x: f64, z: f64| {
            let id = BlockId::containing((p[0] + x) as f32, (p[1] + z) as f32);
            whose.get(&id)
        };
        let here = owner(0.0, 0.0);
        let m = NEAR_M;
        [(m, 0.0), (-m, 0.0), (0.0, m), (0.0, -m)]
            .iter()
            .any(|(x, z)| owner(*x, *z).is_some_and(|o| Some(o) != here))
    };
    let city = City::open(first).map_err(ImportError::City)?;
    let graph = city.streets().map_err(ImportError::City)?;
    let (mut crossed, mut trouble) = (0, 0);
    for street in &graph.streets {
        let points = samples(&probe, std::slice::from_ref(&street.points), 0.0);
        let owners = street
            .points
            .iter()
            .filter_map(|p| whose.get(&BlockId::containing(p[0], p[2])));
        crossed += usize::from(owners.collect::<BTreeSet<_>>().len() > 1);
        for w in points.windows(2) {
            let [(a, ya), (b, yb)] = [w[0], w[1]];
            if !near(a) || shut.iter().any(|r| r.contains(a)) {
                continue;
            }
            let (Some(from), Some(to)) = (probe.floor(a, ya), probe.floor(b, yb)) else {
                trouble += 1;
                println!(
                    "     no ground at ({:.0}, {:.0}) {}",
                    a[0], a[1], street.name
                );
                continue;
            };
            let shut = probe.wall_between(a, b, to.0)
                || probe.kerb_between((a, from.0), (b, to.0))
                || (from.0 - ya).abs().max((to.0 - yb).abs()) > 0.25;
            if shut {
                trouble += 1;
                println!("     shut at ({:.0}, {:.0}) {}", a[0], a[1], street.name);
            }
        }
    }
    report.check(
        crossed > 0 && trouble == 0,
        &format!("{crossed} streets go on over the borders, {trouble} m of them do not"),
    );
    // Whoever is cut at a border and finds nobody on the other side.
    let mut ends: BTreeMap<u32, (usize, [f32; 3], &str)> = BTreeMap::new();
    for s in &graph.streets {
        for (node, p) in [
            (s.start_node, s.points.first()),
            (s.end_node, s.points.last()),
        ] {
            let end = ends.entry(node).or_insert((0, [0.0; 3], &s.name));
            *end = (end.0 + 1, p.copied().unwrap_or_default(), &s.name);
        }
    }
    let size = f64::from(BLOCK_SIZE_M);
    let lost: Vec<_> = ends
        .values()
        .filter(|(count, p, _)| {
            let p = [f64::from(p[0]), f64::from(p[2])];
            let on_line = p
                .iter()
                .any(|v| (v - (v / size).round() * size).abs() < 0.01);
            let open = !shut.iter().any(|r| r.contains(p));
            *count == 1 && on_line && open && near(p) && {
                let owner = |x: f64, z: f64| {
                    let id = BlockId::containing((p[0] + x) as f32, (p[1] + z) as f32);
                    whose.get(&id)
                };
                let sides = [
                    owner(1.0, 0.0),
                    owner(-1.0, 0.0),
                    owner(0.0, 1.0),
                    owner(0.0, -1.0),
                ];
                sides[0] != sides[1] && sides[0].is_some() && sides[1].is_some()
                    || sides[2] != sides[3] && sides[2].is_some() && sides[3].is_some()
            }
        })
        .collect();
    for (_, p, name) in &lost {
        println!(
            "     ends on the border at ({:.1}, {:.1}): {name}",
            p[0], p[2]
        );
    }
    report.check(
        lost.is_empty(),
        &format!("{} streets end on a border", lost.len()),
    );
    let walks = city.walks().map_err(ImportError::City)?;
    let over = walks.walks.iter().filter(|w| {
        let owners = w
            .points
            .iter()
            .filter_map(|p| whose.get(&BlockId::containing(p[0], p[2])));
        owners.collect::<BTreeSet<_>>().len() > 1
    });
    println!("     {} walks go on over the borders", over.count());
    match report.failed {
        0 => Ok(()),
        n => Err(ImportError::Failed(n)),
    }
}

pub fn run(out: &Path) -> Result<()> {
    let manifest: Manifest = crate::manifest(out)?;
    let ids: Vec<BlockId> = manifest.block_ids().collect();
    let blocks = crate::load(out, "blocks", &ids)?;
    let far = crate::load(out, "far", &ids)?;
    let path = out.join("streets.bin");
    let bytes = std::fs::read(&path).map_err(ImportError::io(&path))?;
    let graph =
        StreetGraph::decode(&bytes).map_err(|source| ImportError::Decode { path, source })?;
    let mut report = Report { failed: 0 };
    println!(
        "{} full and {} far blocks, {} street stretches decoded; y = 0 at {} m",
        blocks.len(),
        far.len(),
        graph.streets.len(),
        manifest.base_altitude_m
    );
    let worst = |b: &[Block]| {
        b.iter()
            .map(|b| b.meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>())
            .max()
            .unwrap_or(0)
    };
    report.check(
        worst(&blocks) < 150_000,
        &format!("worst full block has {} triangles", worst(&blocks)),
    );
    report.check(
        worst(&far) < 6_000,
        &format!("worst far block has {} triangles", worst(&far)),
    );
    let lit = |p: &&Prop| p.kind.is_light();
    let same = far
        .iter()
        .zip(&blocks)
        .all(|(f, b)| f.colliders.is_empty() && f.props.iter().eq(b.props.iter().filter(lit)));
    report.check(
        same,
        "far blocks have no colliders and exactly the lights of the full ones",
    );

    let probe = Probe::new(&blocks);
    let altitude = |p: P2| {
        probe
            .floors(p)
            .first()
            .map(|f| f.0 + f64::from(manifest.base_altitude_m))
    };

    props(&blocks, &probe, &mut report);
    let path = out.join("walks.bin");
    let bytes = std::fs::read(&path).map_err(ImportError::io(&path))?;
    let walks = WalkMap::decode(&bytes).map_err(|source| ImportError::Decode { path, source })?;
    on_foot(&walks, &probe, &mut report);
    let path = out.join("life.bin");
    let bytes = std::fs::read(&path).map_err(ImportError::io(&path))?;
    let life = LifeMap::decode(&bytes).map_err(|source| ImportError::Decode { path, source })?;
    staying(&life, &probe, &mut report);
    let path = out.join("places.toml");
    let text = std::fs::read_to_string(&path).map_err(ImportError::io(&path))?;
    marked(
        &PlaceMap::from_toml(&text).map_err(ImportError::Places)?,
        &ids,
        &mut report,
    );
    lights(&blocks, &mut report);

    let map = |p: P2| ids.contains(&BlockId::containing(p[0] as f32, p[1] as f32));
    let size = f64::from(BLOCK_SIZE_M);
    let (mut asked, mut holes, mut doubled) = (0, 0, 0);
    let mut hole_at = Vec::new();
    for (n, id) in ids.iter().enumerate() {
        let (ox, oz) = id.origin();
        for k in 0..400 {
            let seed = (n as u64) << 20 | k;
            let p = [
                f64::from(ox) + draw(seed, 1) * size,
                f64::from(oz) + draw(seed, 2) * size,
            ];
            let f = probe.floors(p);
            asked += 1;
            if f.is_empty() {
                holes += 1;
                hole_at.push(p);
            }
            // Two floors at the same level would fight; a deck above is fine.
            doubled += usize::from(
                f.windows(2)
                    .any(|w| w[1].0 - w[0].0 < 2.0 && w[1].0 - w[0].0 > 1e-4),
            );
        }
    }
    report.check(
        holes == 0,
        &format!("{asked} random points: {holes} without ground"),
    );
    // One of each block, and how many are there.
    let mut holed: Vec<(BlockId, P2, usize)> = Vec::new();
    for p in hole_at {
        let id = BlockId::containing(p[0] as f32, p[1] as f32);
        match holed.iter_mut().find(|h| h.0 == id) {
            Some(h) => h.2 += 1,
            None => holed.push((id, p, 1)),
        }
    }
    for (_, p, count) in holed.iter().take(6) {
        println!(
            "     no ground at ({:.0}, {:.0}), {count} points",
            p[0], p[1]
        );
    }
    println!("     {doubled} of them have two floors less than 2 m apart (bridge landings)");

    let probes: HashMap<BlockId, Probe> = blocks
        .par_iter()
        .map(|b| (b.id, Probe::new(std::slice::from_ref(b))))
        .collect();
    let (tested, bad, gap) = borders(&blocks, &probes);
    report.check(
        bad == 0,
        &format!(
            "{tested} border points: {bad} mismatched, largest step {:.1} mm",
            gap * 1000.0
        ),
    );

    let routes: &[(&str, P2, P2, f64)] = if manifest.name == "Paulista" {
        &PAULISTA
    } else {
        &[]
    };
    for (name, from, toward, least) in routes.iter().copied() {
        let legs = chain(&graph, name, from, toward);
        let r = ride(&probe, &legs, 0.0);
        let lanes = [ride(&probe, &legs, -2.5), ride(&probe, &legs, 2.5)];
        let place = |p: P2| format!("({:.0}, {:.0})", p[0], p[1]);
        println!(
            "{name} heading ({:.1}, {:.1}): {} stretches, {} m, altitude {:.0} to {:.0} m (range {:.0}..{:.0}), steepest {:.1} % over 20 m",
            toward[0],
            toward[1],
            legs.len(),
            r.metres,
            r.first + f64::from(manifest.base_altitude_m),
            r.last + f64::from(manifest.base_altitude_m),
            r.low + f64::from(manifest.base_altitude_m),
            r.high + f64::from(manifest.base_altitude_m),
            r.steepest * 100.0
        );
        report.check(
            r.metres as f64 >= least,
            &format!("chain of at least {least} m"),
        );
        for (which, r) in [
            ("centre", &r),
            ("left lane", &lanes[0]),
            ("right lane", &lanes[1]),
        ] {
            report.check(
                r.missing == 0 && r.walls + r.kerbs == 0 && r.step < 0.20 && r.off_road == 0,
                &format!(
                    "{which}: {} without ground, {} walls, {} kerbs, {} off the carriageway; largest step {:.3} m at {}; largest bend {:.3} at {}, {} m above 0.03",
                    r.missing, r.walls, r.kerbs, r.off_road, r.step, place(r.step_at), r.bend, place(r.bend_at), r.rough
                ),
            );
        }
    }

    // Every carriageway of the graph, not only the famous ones.
    let all: Vec<(usize, Ride)> = graph
        .streets
        .par_iter()
        .enumerate()
        .map(|(i, s)| (i, ride(&probe, std::slice::from_ref(&s.points), 0.0)))
        .collect();
    let sum = |f: &dyn Fn(&Ride) -> usize| all.iter().map(|(_, r)| f(r)).sum::<usize>();
    let metres = sum(&|r| r.metres);
    println!("whole network: {metres} m sampled");
    let (missing, walls, off) = (sum(&|r| r.missing), sum(&|r| r.walls), sum(&|r| r.off_road));
    report.check(missing == 0, &format!("{missing} m without ground"));
    report.check(walls == 0, &format!("{walls} m with a wall across"));
    report.check(
        off * 1000 < metres,
        &format!("{off} m of centreline off the carriageway"),
    );
    let kerbs = sum(&|r| r.kerbs);
    report.check(kerbs == 0, &format!("{kerbs} kerbs across the centreline"));
    for (what, count) in [("no ground", 0), ("wall", 1), ("off", 2), ("kerb", 3)] {
        let of = |r: &Ride| [r.missing, r.walls, r.off_road, r.kerbs][count];
        let mut list: Vec<_> = all.iter().filter(|(_, r)| of(r) > 0).collect();
        list.sort_by_key(|(_, r)| std::cmp::Reverse(of(r)));
        for (i, r) in list.into_iter().take(6) {
            let p = r.trouble[count];
            println!(
                "     {what}: {} m near ({:.0}, {:.0}) {}",
                of(r),
                p[0],
                p[1],
                graph.streets[*i].name
            );
        }
    }
    let mut low: Vec<_> = all.iter().filter(|(_, r)| r.headroom < 4.5).collect();
    low.sort_by(|a, b| a.1.headroom.total_cmp(&b.1.headroom));
    println!(
        "     {} stretches pass less than 4.5 m below a deck (road to road); the lowest:",
        low.len()
    );
    for (i, r) in low.iter().take(12) {
        let (p, name) = (r.headroom_at, &graph.streets[*i].name);
        println!(
            "     {:.1} m at ({:.0}, {:.0}) {name}",
            r.headroom, p[0], p[1]
        );
    }
    let mut worst: Vec<&(usize, Ride)> = all.iter().collect();
    worst.sort_by(|a, b| b.1.bend.total_cmp(&a.1.bend));
    println!(
        "     {} m bend more than 0.03; the worst:",
        sum(&|r| r.rough)
    );
    for (i, r) in worst.iter().take(6) {
        println!(
            "     {:.3} at ({:.0}, {:.0}) {}",
            r.bend, r.bend_at[0], r.bend_at[1], graph.streets[*i].name
        );
    }
    worst.sort_by(|a, b| b.1.steepest.abs().total_cmp(&a.1.steepest.abs()));
    let steep = |limit: f64| all.iter().filter(|(_, r)| r.steepest.abs() > limit).count();
    println!(
        "     stretches steeper than 15 %: {}, than 20 %: {}; the worst:",
        steep(0.15),
        steep(0.20)
    );
    for (i, r) in worst.iter().take(6) {
        let p = graph.streets[*i].points[0];
        println!(
            "     {:.1} % from ({:.0}, {:.0}) {}",
            r.steepest * 100.0,
            p[0],
            p[2],
            graph.streets[*i].name
        );
    }

    println!("altitudes:");
    for (what, p) in [
        ("Paulista, MASP", [0.0, 60.0]),
        ("Paulista x Consolacao", [-700.0, -620.0]),
        ("Paulista x Brigadeiro", [700.0, 690.0]),
        ("Paraiso", [1190.0, 1095.0]),
        ("Trianon to Nove de Julho, north portal", [260.0, -110.0]),
        ("Augusta x Dona Antonia de Queiros", [250.0, -760.0]),
        ("Jardins, Oscar Freire x Augusta", [-840.0, 40.0]),
    ] {
        if map(p) {
            println!("     {what} {:.1}", altitude(p).unwrap_or(f64::NAN));
        }
    }
    let mut spawns = BTreeMap::new();
    for s in &manifest.spawns {
        let p = [f64::from(s.position[0]), f64::from(s.position[2])];
        let floor = probe.floor(p, f64::from(s.position[1]));
        let ok = floor.is_some_and(|(h, on)| {
            (h - f64::from(s.position[1])).abs() < 0.01
                && matches!(on, Surface::Asphalt | Surface::Cobble)
        });
        spawns.insert(s.name.clone(), ok);
        report.check(
            ok,
            &format!(
                "spawn {} on the road, yaw {:.0} degrees",
                s.name,
                s.yaw.to_degrees()
            ),
        );
    }
    match report.failed {
        0 => Ok(()),
        n => Err(ImportError::Failed(n)),
    }
}
