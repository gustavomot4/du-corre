//! What is inside the parks: the paths OpenStreetMap knows, paved from gate to
//! gate, the openings they need in the railing, and in the large parks a
//! forest instead of a lawn. A footbridge joins the two halves of one of them.

use std::collections::HashMap;

use dc_world::{BlockId, Surface, Walk};
use rayon::prelude::*;

use crate::buildings::Kind;
use crate::dressing::{self, Trim};
use crate::geo::{
    Buckets, P2, Rect, Region, add, area2, dist, dot, inside, lerp, mul, project, right, sub, unit,
};
use crate::ground::{KERB_M, Partition, is_paved_square};
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::osm::{Osm, Tags, Way};
use crate::poly::{self, Shapes};
use crate::terrain::Terrain;

/// Smaller greens are squares, which the sidewalks already cross.
const PARK_M2: f64 = 5000.0;
/// From here on nobody mows it.
const FOREST_M2: f64 = 20_000.0;
/// Ground between a forest and the sidewalk that belongs to the forest.
const MARGIN_M: f64 = 9.0;
const WIDTH_M: f64 = 2.4;
/// How far a path goes on past its gate to find the sidewalk.
const REACH_M: f64 = 14.0;
/// And how far into it, for whoever walks to change lines.
const ONTO_M: f64 = 0.9;
/// Air on both sides of whoever goes through a gate.
const GATE_AIR_M: f64 = 0.35;

pub struct Path {
    pub line: Vec<P2>,
    pub half: f64,
}

pub struct Woods {
    pub paths: Vec<Path>,
    /// Pieces of the paths, with half of their width.
    pieces: Vec<([P2; 2], f64)>,
    index: Buckets,
    forests: Vec<(Rect, Vec<Vec<P2>>)>,
    /// The forests and the ground around them.
    reach: Shapes,
    pub bridges: Vec<Footbridge>,
    /// Of an area whose roadside is drawn: the stairs are among the pieces.
    pub stairs: bool,
}

/// Rings of each block, to ask what is under a point.
struct Under<'a> {
    parts: &'a [Partition],
    region: Region,
    pavement: HashMap<BlockId, Vec<Vec<P2>>>,
}

impl Under<'_> {
    fn pavement(&mut self, p: P2) -> bool {
        let id = BlockId::containing(p[0] as f32, p[1] as f32);
        let (parts, region) = (self.parts, self.region);
        let rings = self.pavement.entry(id).or_insert_with(|| {
            region
                .blocks()
                .position(|b| b == id)
                .map_or_else(Vec::new, |i| {
                    parts[i].pavement.iter().flat_map(poly::to_rings).collect()
                })
        });
        inside(p, rings)
    }
}

fn is_path(tags: &Tags) -> bool {
    tags.is_any("highway", &["footway", "path", "pedestrian", "steps"])
        && !tags.is("footway", "crossing")
        && !tags.yes("area")
}

fn width(tags: &Tags) -> f64 {
    tags.metres("width").unwrap_or(WIDTH_M).clamp(1.8, 5.0)
}

impl Woods {
    /// With `real`, only what the map calls a wood is a forest. With `stairs` those of
    /// the streets are paths too, and with `clearings` a wood ends round its holes.
    pub fn find(
        osm: &Osm,
        parts: &[Partition],
        region: Region,
        terrain: &Terrain,
        real: bool,
        [stairs, clearings]: [bool; 2],
    ) -> Self {
        let map = region.rect().grown(-4.0);
        let parks: Vec<(Rect, Vec<Vec<P2>>, f64)> = osm
            .areas
            .iter()
            .filter(|a| a.tags.is("leisure", "park") && !is_paved_square(a))
            .map(|a| {
                // Inner rings run the other way round, or are listed apart.
                let area: f64 = a.rings.iter().map(|r| area2(r).abs() / 2.0).sum();
                (
                    Rect::around(a.rings.iter().flatten()),
                    a.rings.clone(),
                    area,
                )
            })
            .filter(|(bounds, _, area)| *area > PARK_M2 && bounds.overlaps(&map))
            .collect();
        let in_park = |p: P2| parks.iter().any(|(b, r, _)| b.contains(p) && inside(p, r));
        let mut under = Under {
            parts,
            region,
            pavement: HashMap::new(),
        };
        let mut paths = Vec::new();
        let mut bridges = Vec::new();
        for way in osm.ways.iter().filter(|w| is_path(&w.tags)) {
            let line = osm.points(way);
            // Some call every path of a park a sidewalk.
            if way.tags.is("footway", "sidewalk") && !(real && line.iter().all(|p| in_park(*p))) {
                continue;
            }
            let crosses = line
                .windows(2)
                .any(|w| in_park(lerp(w[0], w[1], 0.5)) || in_park(w[0]) || in_park(w[1]));
            if line.len() < 2 || !crosses || !line.iter().all(|p| region.holds(*p, 4.0)) {
                continue;
            }
            if way.tags.has("bridge") || way.tags.layer() > 0 {
                bridges.extend(Footbridge::over(way, &line, &in_park, terrain));
                continue;
            }
            if way.tags.layer() < 0 {
                continue;
            }
            paths.push(Path {
                line: to_the_street(line, &in_park, &mut under),
                half: width(&way.tags) / 2.0,
            });
        }
        let forests: Vec<(Rect, Vec<Vec<P2>>)> = if real {
            let woods = osm.areas.iter().filter(|a| a.tags.is("natural", "wood"));
            woods
                .map(|a| (Rect::around(a.rings.iter().flatten()), a.rings.clone()))
                .collect()
        } else {
            let large = parks.into_iter().filter(|p| p.2 > FOREST_M2);
            large.map(|(b, r, _)| (b, r)).collect()
        };
        let whole: Shapes = forests
            .iter()
            .flat_map(|(_, rings)| {
                if clearings {
                    poly::from_rings(rings)
                } else {
                    rings.iter().map(|r| poly::piece(r)).collect()
                }
            })
            .collect();
        let mut pieces: Vec<([P2; 2], f64)> = paths
            .iter()
            .flat_map(|p| p.line.windows(2).map(|w| ([w[0], w[1]], p.half)))
            .collect();
        if stairs {
            // Those between the lots, which no wall may close.
            for way in osm.ways.iter().filter(|w| w.tags.is("highway", "steps")) {
                let half = width(&way.tags) / 2.0;
                let line = osm.points(way);
                pieces.extend(line.windows(2).map(|w| ([w[0], w[1]], half)));
            }
        }
        let mut index = Buckets::default();
        for (i, (ends, half)) in pieces.iter().enumerate() {
            index.insert(i, &Rect::around(ends).grown(*half));
        }
        Self {
            paths,
            pieces,
            index,
            reach: if whole.is_empty() {
                whole
            } else {
                poly::offset(&poly::union(&whole), MARGIN_M)
            },
            forests,
            bridges,
            stairs,
        }
    }

    /// The bare ground around a forest becomes part of it, up to the sidewalk.
    pub fn widen(&self, parts: &mut [Partition], region: Region) {
        self.each(parts, region, |part, bounds| {
            let edge = poly::intersect(&self.reach, &poly::rect(bounds));
            let taken = poly::intersect(&part.lot, &edge);
            if !taken.is_empty() {
                part.lot = poly::subtract(&part.lot, &taken);
                part.grass = poly::join(&part.grass, &taken);
            }
        });
    }

    /// Paves the paths and turns the lawn between them into forest floor.
    pub fn lay(&self, parts: &mut [Partition], region: Region) {
        let band: Shapes = self
            .pieces
            .iter()
            .flat_map(|([a, b], half)| {
                let n = mul(right(unit(sub(*b, *a))), *half);
                [
                    poly::piece(&[add(*a, n), add(*b, n), sub(*b, n), sub(*a, n)]),
                    crate::ground::disc(*a, *half),
                    crate::ground::disc(*b, *half),
                ]
            })
            .collect();
        let band = if band.is_empty() {
            return;
        } else {
            poly::simplify(&poly::union(&band), 0.04)
        };
        self.each(parts, region, |part, bounds| {
            let cell = poly::rect(bounds);
            part.path = poly::intersect(&poly::intersect(&band, &cell), &part.grass);
            if !part.path.is_empty() {
                part.grass = poly::subtract(&part.grass, &part.path);
            }
            let edge = poly::intersect(&self.reach, &cell);
            part.wood = poly::intersect(&part.grass, &edge);
            if !part.wood.is_empty() {
                part.grass = poly::subtract(&part.grass, &part.wood);
            }
        });
    }

    fn each(
        &self,
        parts: &mut [Partition],
        region: Region,
        change: impl Fn(&mut Partition, &Rect) + Sync,
    ) {
        let blocks: Vec<BlockId> = region.blocks().collect();
        let far = |r: &Rect| {
            let touches = |b: &Rect| b.grown(MARGIN_M).overlaps(r);
            !self.forests.iter().any(|(b, _)| touches(b)) && self.index.query(r).is_empty()
        };
        parts.par_iter_mut().zip(&blocks).for_each(|(part, id)| {
            let bounds = Region::one(*id).rect();
            if !far(&bounds) {
                change(part, &bounds);
            }
        });
    }

    /// From the middle of the nearest path to `p`, beyond its edge.
    pub fn off_path(&self, p: P2, reach: f64) -> Option<f64> {
        self.index
            .near(p, reach)
            .into_iter()
            .map(|i| {
                let ([a, b], half) = self.pieces[i];
                project(p, a, b).1 - half
            })
            .filter(|d| *d < reach)
            .min_by(f64::total_cmp)
    }

    /// Where paths go through a straight stretch of railing: metres along it.
    pub fn gates(&self, a: P2, b: P2) -> Vec<[f64; 2]> {
        let length = dist(a, b);
        let along = unit(sub(b, a));
        let mut out: Vec<[f64; 2]> = Vec::new();
        for i in self.index.query(&Rect::around(&[a, b])) {
            let ([p, q], half) = self.pieces[i];
            let n = right(along);
            let (hp, hq) = (dot(sub(p, a), n), dot(sub(q, a), n));
            if (hp > 0.0) == (hq > 0.0) {
                continue;
            }
            let at = lerp(p, q, hp / (hp - hq));
            let s = dot(sub(at, a), along);
            // A path that comes in at an angle needs a wider gate.
            let slant = dot(unit(sub(q, p)), n).abs().max(0.45);
            let half = half / slant + GATE_AIR_M;
            if s > -half && s < length + half {
                out.push([(s - half).max(0.0), (s + half).min(length)]);
            }
        }
        out.sort_by(|x, y| x[0].total_cmp(&y[0]));
        let mut merged: Vec<[f64; 2]> = Vec::new();
        for gate in out {
            match merged.last_mut() {
                Some(last) if gate[0] < last[1] + 0.8 => last[1] = last[1].max(gate[1]),
                _ => merged.push(gate),
            }
        }
        merged
    }

    /// Whether a point is in a forest or in the ground it took around it.
    pub fn holds(&self, p: P2) -> bool {
        let near = |(b, _): &(Rect, Vec<Vec<P2>>)| b.grown(MARGIN_M).contains(p);
        self.forests.iter().any(near)
            && self
                .reach
                .iter()
                .any(|shape| inside(p, &poly::to_rings(shape)))
    }

    /// Whether the stairs or the ends of a footbridge stand there.
    pub fn blocked(&self, p: P2, margin: f64) -> bool {
        self.bridges.iter().any(|b| b.stands_on(p, margin))
    }

    /// Whether a footbridge passes above.
    pub fn covers(&self, p: P2, margin: f64) -> bool {
        self.bridges.iter().any(|b| b.covers(p, margin))
    }

    pub fn emit(&self, id: BlockId, block: &mut BlockBuilder) {
        for b in self.bridges.iter().filter(|b| b.block() == id) {
            b.emit(block);
        }
    }
}

/// Paths stop at the gate; this takes both ends on to the sidewalk.
fn to_the_street(line: Vec<P2>, in_park: &impl Fn(P2) -> bool, under: &mut Under) -> Vec<P2> {
    let mut line = line;
    for _ in 0..2 {
        line.reverse();
        let Some(end) = line.last().copied() else {
            continue;
        };
        let back = line
            .iter()
            .rev()
            .find(|p| dist(**p, end) > 1.5)
            .copied()
            .unwrap_or(line[0]);
        let d = unit(sub(end, back));
        let on = |s: f64| add(end, mul(d, s));
        // Ends in the middle of the park meet other paths.
        if in_park(on(2.5)) {
            continue;
        }
        let steps = (REACH_M / 0.25) as usize;
        let edge = (0..steps)
            .map(|k| k as f64 * 0.25)
            .find(|s| under.pavement(on(*s)));
        if let Some(s) = edge.filter(|s| under.pavement(on(s + ONTO_M))) {
            line.push(on(s + ONTO_M));
        }
    }
    line
}

/// Free height for buses below the deck.
const CLEAR_M: f64 = 4.9;
const DECK_M: f64 = 0.45;
const RAIL_M: f64 = 1.1;
const RISE_M: f64 = 0.17;
const GOING_M: f64 = 0.29;

/// A deck over the street between two flights of steps.
#[derive(Debug, Clone)]
pub struct Footbridge {
    middle: P2,
    along: P2,
    half: f64,
    /// Half the length of the deck.
    deck: f64,
    /// Height of the deck.
    top: f64,
    /// For each end, how many steps and the ground they come from.
    steps: [(usize, f64); 2],
}

impl Footbridge {
    fn over(
        way: &Way,
        line: &[P2],
        in_park: &impl Fn(P2) -> bool,
        terrain: &Terrain,
    ) -> Option<Self> {
        let (a, b) = (line[0], *line.last()?);
        let length = dist(a, b);
        let at = |s: f64| lerp(a, b, s / length);
        let n = (length * 4.0) as usize;
        let mut outside = (0..=n).map(|k| k as f64 / 4.0).filter(|s| !in_park(at(*s)));
        let first = outside.next()?;
        let last = outside.next_back()?;
        let (from, to) = (first - 0.9, last + 0.9);
        let ground = |s: f64| terrain.height(at(s)) + KERB_M;
        let highest = (0..=n)
            .map(|k| k as f64 / 4.0)
            .filter(|s| *s > first && *s < last)
            .map(ground)
            .fold(f64::MIN, f64::max);
        let top = highest + CLEAR_M + DECK_M;
        let flight = |s: f64, way: f64| {
            let mut steps = 1usize;
            let mut foot = ground(s);
            for _ in 0..12 {
                foot = ground(s + way * steps as f64 * GOING_M);
                steps = ((top - foot) / RISE_M).ceil().max(1.0) as usize;
            }
            (steps, foot)
        };
        Some(Self {
            middle: at((from + to) / 2.0),
            along: unit(sub(b, a)),
            half: width(&way.tags) / 2.0,
            deck: (to - from) / 2.0,
            top,
            steps: [flight(from, -1.0), flight(to, 1.0)],
        })
    }

    fn block(&self) -> BlockId {
        BlockId::containing(self.middle[0] as f32, self.middle[1] as f32)
    }

    fn at(&self, s: f64, t: f64) -> P2 {
        add(
            self.middle,
            add(mul(self.along, s), mul(right(self.along), t)),
        )
    }

    fn place(&self, p: P2) -> (f64, f64) {
        let v = sub(p, self.middle);
        (dot(v, self.along), dot(v, right(self.along)))
    }

    /// How far the steps of each end reach from the middle.
    fn feet(&self) -> [f64; 2] {
        self.steps.map(|(n, _)| self.deck + n as f64 * GOING_M)
    }

    fn stands_on(&self, p: P2, margin: f64) -> bool {
        let (s, t) = self.place(p);
        let foot = self.feet()[usize::from(s > 0.0)];
        t.abs() < self.half + margin
            && s.abs() > self.deck - 0.5 - margin
            && s.abs() < foot + margin
    }

    fn covers(&self, p: P2, margin: f64) -> bool {
        let (s, t) = self.place(p);
        t.abs() < self.half + margin && s.abs() < self.deck + margin
    }

    /// The way over it, from the foot of one flight to the other's.
    pub fn walk(&self) -> Vec<[f32; 3]> {
        let [a, b] = self.feet();
        let point = |s: f64, y: f64| {
            let p = self.at(s, 0.0);
            [p[0] as f32, y as f32, p[1] as f32]
        };
        let mut out = vec![
            point(-a - 0.8, self.steps[0].1),
            point(-a, self.steps[0].1),
            point(-self.deck, self.top),
        ];
        let n = (2.0 * self.deck / 5.0).ceil() as usize;
        out.extend(
            (1..n).map(|k| point(-self.deck + 2.0 * self.deck * k as f64 / n as f64, self.top)),
        );
        out.extend([
            point(self.deck, self.top),
            point(b, self.steps[1].1),
            point(b + 0.8, self.steps[1].1),
        ]);
        out
    }

    fn emit(&self, block: &mut BlockBuilder) {
        let paint = |trim, detail| dressing::paint(5, trim, detail, Kind::Public);
        let (stone, floor) = (paint(Trim::Concrete, 0), paint(Trim::Stone, 0));
        let green = paint(Trim::Metal, 1);
        let up = [0.0, 1.0, 0.0];
        let flat = |s: [f64; 2], y: f64, n: [f64; 3], color| {
            let corner = |s: f64, t: f64| {
                let p = self.at(s, t);
                Vertex {
                    at: [p[0], y, p[1]],
                    normal: n,
                    uv: [t, s],
                    color,
                }
            };
            let h = self.half;
            quad([
                corner(s[0], -h),
                corner(s[1], -h),
                corner(s[1], h),
                corner(s[0], h),
            ])
        };
        let deck = [-self.deck, self.deck];
        for t in flat(deck, self.top, up, floor) {
            block.draw(Surface::Trim, t);
            block.collide(Surface::Sidewalk, t);
        }
        for t in flat(deck, self.top - DECK_M, [0.0, -1.0, 0.0], stone) {
            block.draw(Surface::Trim, t);
            block.collide(Surface::Concrete, t);
        }
        // Along one side between two places, straight or going down.
        let side = |t: f64, s: [f64; 2], bottom: [f64; 2], top: [f64; 2], color| {
            let k = t.signum();
            Wall {
                a: self.at(s[0], t),
                b: self.at(s[1], t),
                bottom,
                top,
                normal: mul(right(self.along), k),
                u: s,
                v0: if color == green {
                    bottom
                } else {
                    [self.top - 6.0; 2]
                },
                color,
            }
        };
        for t in [-self.half, self.half] {
            let low = self.top - DECK_M;
            let beam = side(t, deck, [low; 2], [self.top + 0.12; 2], stone);
            beam.triangles()
                .into_iter()
                .for_each(|t| block.draw(Surface::Trim, t));
            let rail = side(t, deck, [self.top; 2], [self.top + RAIL_M; 2], green);
            rail.triangles()
                .into_iter()
                .for_each(|t| block.draw(Surface::Bars, t));
        }
        for (k, (n, foot)) in [-1.0, 1.0].into_iter().zip(self.steps) {
            let out = mul(self.along, k);
            let rise = (self.top - foot) / n as f64;
            let run = n as f64 * GOING_M;
            // The wall the deck rests on.
            let from = k * self.deck;
            let across = |s: f64, y: [f64; 2], way: f64, color| Wall {
                a: self.at(s, -self.half),
                b: self.at(s, self.half),
                bottom: [y[0]; 2],
                top: [y[1]; 2],
                normal: mul(out, way),
                u: [0.0, 2.0 * self.half],
                v0: [self.top - 6.0; 2],
                color,
            };
            let below = across(from, [foot - 1.2, self.top - DECK_M], -1.0, stone);
            for t in below.triangles() {
                block.draw(Surface::Trim, t);
                block.collide(Surface::Concrete, t);
            }
            for i in 0..n {
                let s = from + k * i as f64 * GOING_M;
                let y = self.top - i as f64 * rise;
                let riser = across(s, [y - rise, y], 1.0, stone);
                riser
                    .triangles()
                    .into_iter()
                    .for_each(|t| block.draw(Surface::Trim, t));
                let next = s + k * GOING_M;
                for t in flat([s, next], y - rise, up, floor) {
                    block.draw(Surface::Trim, t);
                }
                for t in [-self.half, self.half] {
                    let wall = side(t, [s, next], [foot - 0.6; 2], [y - rise; 2], stone);
                    wall.triangles()
                        .into_iter()
                        .for_each(|t| block.draw(Surface::Trim, t));
                }
            }
            // What carries whoever walks is a ramp under the noses.
            let ends = [from, from + k * run];
            let heights = [self.top, foot];
            let corner = |e: usize, t: f64| {
                let p = self.at(ends[e], t);
                Vertex {
                    at: [p[0], heights[e], p[1]],
                    normal: up,
                    uv: [0.0; 2],
                    color: [0; 4],
                }
            };
            let h = self.half;
            for t in quad([corner(0, -h), corner(1, -h), corner(1, h), corner(0, h)]) {
                block.collide(Surface::Sidewalk, t);
            }
            for t in [-h, h] {
                let solid = side(t, ends, [foot - 0.6; 2], heights, stone);
                for t in solid.triangles() {
                    block.collide(Surface::Concrete, t);
                }
                let rail = side(t, ends, heights, heights.map(|y| y + RAIL_M), green);
                rail.triangles()
                    .into_iter()
                    .for_each(|t| block.draw(Surface::Bars, t));
            }
        }
    }
}

/// The lines people follow on the paths, cut wherever `ok` says no.
pub fn strolls(woods: &Woods, ok: &(impl Fn(P2) -> bool + Sync)) -> Vec<Vec<P2>> {
    const STEP_M: f64 = 1.0;
    const SHORTEST_M: f64 = 5.0;
    let aside = |half: f64| {
        if half > 1.3 {
            vec![-0.45 * half, 0.45 * half]
        } else {
            vec![0.0]
        }
    };
    let lines: Vec<Vec<P2>> = woods
        .paths
        .iter()
        .flat_map(|p| {
            aside(p.half).into_iter().map(|off| {
                let n = p.line.len();
                (0..n)
                    .map(|i| {
                        let (a, b) = (p.line[i.saturating_sub(1)], p.line[(i + 1).min(n - 1)]);
                        add(p.line[i], mul(right(unit(sub(b, a))), off))
                    })
                    .collect()
            })
        })
        .collect();
    lines
        .par_iter()
        .flat_map_iter(|line| {
            let mut runs: Vec<Vec<P2>> = vec![Vec::new()];
            for w in line.windows(2) {
                let n = (dist(w[0], w[1]) / STEP_M).ceil().max(1.0) as usize;
                for k in 0..=n {
                    let p = lerp(w[0], w[1], k as f64 / n as f64);
                    if !ok(p) {
                        runs.push(Vec::new());
                    } else if let Some(run) = runs.last_mut()
                        && run.last().is_none_or(|q| dist(*q, p) > 0.01)
                    {
                        run.push(p);
                    }
                }
            }
            runs.retain(|r| r.windows(2).map(|w| dist(w[0], w[1])).sum::<f64>() > SHORTEST_M);
            runs
        })
        .collect()
}

/// People take these calmly, so they count as a narrow sidewalk.
pub const STROLL_KERB_M: f32 = 2.6;

pub fn over(woods: &Woods) -> impl Iterator<Item = Walk> + '_ {
    woods.bridges.iter().map(|b| Walk {
        points: b.walk(),
        kerb_m: STROLL_KERB_M,
    })
}
