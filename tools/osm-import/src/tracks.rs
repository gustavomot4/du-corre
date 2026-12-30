//! Railways: the bed with its sleepers and rails, the wires above, the wall that
//! keeps the street out, and the viaduct of the metro, which is a bridge like any
//! other. The tracks lie where the survey has them. The ground is shaped for them
//! together with the streets.

use std::collections::BTreeMap;

use dc_world::{BlockId, Surface};

use crate::buildings::{Buildings, Kind};
use crate::decks::Decks;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, Rect, Region, add, area2, dist, dot, hash, lerp, mul, right, sub, unit};
use crate::ground::{KERB_M, ribbon};
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::osm::{Osm, Tags, Way};
use crate::poly::{self, Shapes};
use crate::streets::Network;
use crate::terrain::Terrain;
use crate::wires::Cable;

/// What a track takes of the ground, and of a viaduct, m.
const TRACK_M: f64 = 4.4;
/// Beside it, still ballast.
const SHOULDER_M: f64 = 1.0;
/// Tracks nearer than twice this share one bed.
const TOGETHER_M: f64 = 4.5;
/// Tracks from the middle of the track: the gauge is 1.6 m.
const RAIL_AT_M: f64 = 0.835;
const RAIL_WIDE_M: f64 = 0.07;
/// Tops of the sleepers and of the rails over the bed.
const SLEEPER_M: f64 = 0.04;
const RAIL_TOP_M: f64 = 0.2;
const SLEEPER_HALF_M: f64 = 1.35;
/// A straight piece is no longer than this, and strays no more than that, m.
const PIECE_M: f64 = 16.0;
const STRAY_M: f64 = 0.012;
/// The third rail of the metro, beside the track.
const POWER_AT_M: f64 = 1.55;
/// Gantries of the wires for the trains.
const GANTRY_EVERY_M: f64 = 52.0;
const GANTRY_REACH_M: f64 = 26.0;
const GANTRY_M: f64 = 7.4;
const CONTACT_M: f64 = 5.5;
const CARRIER_M: f64 = 6.7;
const WALL_M: f64 = 2.6;
/// Ground between tracks that is larger has a wall of its own.
const YARD_M2: f64 = 6000.0;
const WALL_THICK_M: f64 = 0.16;
const WALL_STEP_M: f64 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Line {
    /// Third rail, no wires.
    Metro,
    Train,
}

struct Track {
    /// In the network of streets and rails.
    edge: usize,
    line: Line,
    /// A yard, a siding or the way across to another track.
    aside: bool,
}

/// A straight piece of a track.
struct Piece {
    a: [f64; 3],
    b: [f64; 3],
    /// Along the track, m.
    along: [f64; 2],
    line: Line,
    up: bool,
}

struct Gantry {
    feet: [P2; 2],
    ground: [f64; 2],
    beam: f64,
}

struct Fence {
    a: P2,
    b: P2,
    inward: P2,
    along: [f64; 2],
}

/// Streets and rails, for whoever shapes the ground.
pub struct Tracks {
    pub land: Network,
    tracks: Vec<Track>,
    /// Ground that is ballast.
    pub bed: Shapes,
}

#[derive(Default)]
struct Things {
    pieces: Vec<Piece>,
    gantries: Vec<Gantry>,
    fences: Vec<Fence>,
    cables: Vec<Cable>,
}

/// Where everything of the railways is, by block.
#[derive(Default)]
pub struct Railway {
    blocks: BTreeMap<(i32, i32), Things>,
    /// Metres of track, on the ground and in the air.
    pub length: [f64; 2],
    pub gantries: usize,
}

fn line_of(tags: &Tags) -> Option<Line> {
    let line = match tags.get("railway")? {
        "subway" => Line::Metro,
        "rail" => Line::Train,
        _ => return None,
    };
    // Through a station building the track goes on; in a tunnel it is gone.
    let buried = tags.yes("tunnel") && !tags.is("tunnel", "building_passage");
    (!buried).then_some(line)
}

/// Buildings that are only a roof here: platforms.rs puts them on posts.
pub fn open_halls(osm: &mut Osm, halls: &[i64]) {
    for area in osm.areas.iter_mut().filter(|a| halls.contains(&a.id)) {
        area.tags.set("building", "roof");
    }
}

impl Tracks {
    /// `wanted` is false where an area has no railway worth building.
    pub fn new(osm: &Osm, streets: &Network, wanted: bool) -> Self {
        let mut lines: BTreeMap<i64, Line> = BTreeMap::new();
        let mut aside: BTreeMap<i64, bool> = BTreeMap::new();
        let mut ways = Vec::new();
        for way in osm.ways.iter().filter(|_| wanted) {
            let Some(line) = line_of(&way.tags) else {
                continue;
            };
            lines.insert(way.id, line);
            let to_a_yard = way.tags.has("service") || way.tags.is("usage", "branch");
            aside.insert(way.id, to_a_yard);
            // To the network it is a street of its own kind.
            let mut tags = vec![
                ("highway", "primary".to_owned()),
                ("width", TRACK_M.to_string()),
                ("lanes", "1".to_owned()),
                (
                    "name",
                    if line == Line::Metro {
                        "metro"
                    } else {
                        "train"
                    }
                    .to_owned(),
                ),
            ];
            // A yard has no bridges; a siding beside the main line goes over with it.
            let siding = way.tags.is("service", "siding") && way.tags.layer() > 0;
            if way.tags.yes("bridge") && (siding || !way.tags.has("service")) {
                tags.push(("bridge", "yes".to_owned()));
                tags.push(("layer", way.tags.layer().max(1).to_string()));
            }
            ways.push(Way {
                tags: Tags::of(&tags),
                ..way.clone()
            });
        }
        let first = streets.edges.len();
        let rails = Network::build(&osm.with_ways(ways), &[], &crate::geo::Buckets::default());
        let tracks = rails
            .edges
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                Some(Track {
                    edge: first + i,
                    line: *lines.get(&e.way)?,
                    aside: *aside.get(&e.way)?,
                })
            })
            .collect();
        let land = streets.with_rails(rails);
        let mut bed = Shapes::new();
        for e in land.edges[first..].iter() {
            let (from, to) = if e.bridge {
                (0.0, 0.0)
            } else {
                (0.0, e.length())
            };
            if to > from {
                ribbon(e, from, to, SHOULDER_M, &mut bed);
            }
            for slot in (0..2).filter(|slot| e.landing(*slot) > 0.0) {
                let l = e.landing(slot);
                let (a, b) = if slot == 0 {
                    (0.0, l)
                } else {
                    (e.length() - l, e.length())
                };
                ribbon(e, a, b, SHOULDER_M, &mut bed);
            }
        }
        let bed = poly::close(&poly::union(&bed), TOGETHER_M);
        Self {
            land,
            tracks,
            bed: poly::simplify(&bed, 0.05),
        }
    }

    /// Lays everything on the finished ground.
    pub fn lay(
        &self,
        region: Region,
        terrain: &Terrain,
        decks: &Decks,
        houses: &Buildings,
    ) -> Railway {
        let mut out = Railway::default();
        for track in &self.tracks {
            self.track(track, region, terrain, decks, &mut out);
        }
        self.gantries(region, terrain, decks, houses, &mut out);
        self.fences(region, decks, houses, &mut out);
        out
    }

    /// The tracks of a line that lead somewhere.
    pub fn main(&self, line: Line) -> impl Iterator<Item = usize> {
        let mine = self.tracks.iter().filter(move |t| t.line == line);
        mine.filter(|t| !t.aside).map(|t| t.edge)
    }

    /// The top of the rails at a distance along a track.
    pub fn point(&self, e: usize, s: f64, terrain: &Terrain, decks: &Decks) -> [f64; 3] {
        let p = self.land.edges[e].at(s).0;
        [p[0], self.height(e, s, terrain, decks).0 + RAIL_TOP_M, p[1]]
    }

    /// Height of the bed at a distance along a track, and whether it is up on a
    /// viaduct.
    fn height(&self, e: usize, s: f64, terrain: &Terrain, decks: &Decks) -> (f64, bool) {
        let edge = &self.land.edges[e];
        let up = edge.bridge && s > edge.landing(0) && s < edge.length() - edge.landing(1);
        if up {
            (decks.height(&self.land, terrain, e, s) + KERB_M, true)
        } else {
            (terrain.height(edge.at(s).0) + KERB_M, false)
        }
    }

    fn track(
        &self,
        track: &Track,
        region: Region,
        terrain: &Terrain,
        decks: &Decks,
        out: &mut Railway,
    ) {
        let e = &self.land.edges[track.edge];
        let n = (e.length() / 2.0).ceil().max(1.0) as usize;
        let spots: Vec<([f64; 3], f64, bool)> = (0..=n)
            .map(|k| {
                let s = e.length() * k as f64 / n as f64;
                let p = e.at(s).0;
                let (h, up) = self.height(track.edge, s, terrain, decks);
                ([p[0], h, p[1]], s, up)
            })
            .collect();
        let strays = |from: usize, to: usize| {
            let (a, b) = (spots[from].0, spots[to].0);
            (from + 1..to).any(|k| {
                let t = (spots[k].1 - spots[from].1) / (spots[to].1 - spots[from].1);
                let off: f64 = (0..3)
                    .map(|i| (a[i] + (b[i] - a[i]) * t - spots[k].0[i]).powi(2))
                    .sum();
                off.sqrt() > STRAY_M
            })
        };
        let mut from = 0;
        while from < n {
            let mut to = from + 1;
            while to < n
                && spots[to + 1].2 == spots[from + 1].2
                && spots[to + 1].1 - spots[from].1 <= PIECE_M
                && !strays(from, to + 1)
            {
                to += 1;
            }
            let (a, b) = (spots[from], spots[to]);
            from = to;
            let middle = [(a.0[0] + b.0[0]) / 2.0, (a.0[2] + b.0[2]) / 2.0];
            let id = BlockId::containing(middle[0] as f32, middle[1] as f32);
            if !region.has(id) {
                continue;
            }
            let up = a.2 || b.2;
            out.length[usize::from(up)] += b.1 - a.1;
            out.blocks
                .entry((id.x, id.z))
                .or_default()
                .pieces
                .push(Piece {
                    a: a.0,
                    b: b.0,
                    along: [a.1, b.1],
                    line: track.line,
                    up,
                });
        }
    }

    /// Portals over all the tracks that run side by side, and the wires between.
    fn gantries(
        &self,
        region: Region,
        terrain: &Terrain,
        decks: &Decks,
        houses: &Buildings,
        out: &mut Railway,
    ) {
        // Along the longest tracks first; a portal serves whatever is near.
        let mut order: Vec<&Track> = self
            .tracks
            .iter()
            .filter(|t| t.line == Line::Train)
            .collect();
        order.sort_by(|a, b| {
            let long = |t: &Track| self.land.edges[t.edge].length();
            long(b).total_cmp(&long(a)).then(a.edge.cmp(&b.edge))
        });
        let mut done: Vec<P2> = Vec::new();
        for track in &order {
            let e = &self.land.edges[track.edge];
            let n = (e.length() / GANTRY_EVERY_M).round().max(1.0) as usize;
            for k in 0..n {
                let s = e.length() * (k as f64 + 0.5) / n as f64;
                let (p, d, _) = e.at(s);
                let id = BlockId::containing(p[0] as f32, p[1] as f32);
                if !region.has(id) || done.iter().any(|q| dist(*q, p) < GANTRY_EVERY_M * 0.6) {
                    continue;
                }
                let across = right(d);
                let mut ends = [0.0f64, 0.0f64];
                for other in &order {
                    let o = &self.land.edges[other.edge];
                    let (at, off) = o.nearest(p);
                    if off > GANTRY_REACH_M || dot(o.at(at).1, d).abs() < 0.9 {
                        continue;
                    }
                    let aside = dot(sub(o.at(at).0, p), across);
                    ends = [ends[0].min(aside), ends[1].max(aside)];
                }
                let feet = [ends[0] - 2.9, ends[1] + 2.9].map(|o| add(p, mul(across, o)));
                let covered = (0..=8).any(|k| {
                    let q = lerp(feet[0], feet[1], f64::from(k) / 8.0);
                    decks.covers(q, 1.5) || houses.blocked(q, 0.5)
                });
                let off_bed = feet.iter().any(|f| self.on_street(*f, 0.6));
                if covered || off_bed || feet.iter().any(|f| self.on_track(*f, 0.2)) {
                    continue;
                }
                done.push(p);
                let ground = feet.map(|f| terrain.height(f) + KERB_M);
                out.gantries += 1;
                out.blocks
                    .entry((id.x, id.z))
                    .or_default()
                    .gantries
                    .push(Gantry {
                        feet,
                        ground,
                        beam: terrain.height(p) + KERB_M + GANTRY_M,
                    });
            }
        }
        for track in order {
            self.wires(track, region, terrain, decks, out);
        }
    }

    /// The contact wire and the one that carries it, in spans.
    fn wires(
        &self,
        track: &Track,
        region: Region,
        terrain: &Terrain,
        decks: &Decks,
        out: &mut Railway,
    ) {
        let e = &self.land.edges[track.edge];
        if e.length() < 12.0 {
            return;
        }
        let n = (e.length() / GANTRY_EVERY_M).round().max(1.0) as usize;
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| {
                let s = e.length() * k as f64 / n as f64;
                let p = e.at(s).0;
                (p, self.height(track.edge, s, terrain, decks).0)
            });
            let middle = lerp(a.0, b.0, 0.5);
            let id = BlockId::containing(middle[0] as f32, middle[1] as f32);
            if !region.has(id) {
                continue;
            }
            let own = out.blocks.entry((id.x, id.z)).or_default();
            for (up, sag, radius) in [(CONTACT_M, 0.0, 0.007), (CARRIER_M, 0.75, 0.009)] {
                own.cables.push(Cable {
                    a: [a.0[0], a.1 + up, a.0[1]],
                    b: [b.0[0], b.1 + up, b.0[1]],
                    radius,
                    sag,
                });
            }
        }
    }

    /// The ground of the tracks, so far from the middle of each.
    pub fn band(&self, half: f64) -> Shapes {
        let mut out = Shapes::new();
        for t in &self.tracks {
            let e = &self.land.edges[t.edge];
            ribbon(e, 0.0, e.length(), half - TRACK_M / 2.0, &mut out);
        }
        poly::union(&out)
    }

    /// Height of the bed of the nearest track.
    pub fn top(&self, p: P2, within: f64, terrain: &Terrain, decks: &Decks) -> Option<f64> {
        let near = self
            .land
            .near(p, within)
            .into_iter()
            .filter(|i| self.land.edges[*i].rail);
        let (i, s, _) = near
            .map(|i| {
                let (s, d) = self.land.edges[i].nearest(p);
                (i, s, d)
            })
            .filter(|(_, _, d)| *d < within)
            .min_by(|a, b| a.2.total_cmp(&b.2))?;
        Some(self.height(i, s, terrain, decks).0)
    }

    fn on_street(&self, p: P2, margin: f64) -> bool {
        self.land.near(p, margin).into_iter().any(|i| {
            let e = &self.land.edges[i];
            let (s, d) = e.nearest(p);
            !e.rail && !e.bridge && d < e.at(s).2 + margin
        })
    }

    pub fn on_track(&self, p: P2, margin: f64) -> bool {
        self.tracks.iter().any(|t| {
            let e = &self.land.edges[t.edge];
            Rect::around(&e.points).grown(TRACK_M + margin).contains(p)
                && e.nearest(p).1 < TRACK_M / 2.0 + margin
        })
    }

    /// A wall along the edge of the bed.
    fn fences(&self, region: Region, decks: &Decks, houses: &Buildings, out: &mut Railway) {
        // What tracks close in without a street in it needs no wall.
        let rings = |shape: &poly::Shape| {
            let rings = poly::to_rings(shape).into_iter().enumerate();
            let kept = rings.filter(|(k, r)| {
                r.len() > 2 && area2(r).abs() / 2.0 > if *k == 0 { 60.0 } else { YARD_M2 }
            });
            kept.map(|(_, r)| r).collect::<Vec<_>>()
        };
        for ring in poly::offset(&self.bed, -0.25).iter().flat_map(rings) {
            let mut along = 0.0;
            for k in 0..ring.len() {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                let length = dist(a, b);
                let n = (length / WALL_STEP_M).ceil().max(1.0) as usize;
                let inward = right(unit(sub(b, a)));
                for i in 0..n {
                    let t = [i, i + 1].map(|i| i as f64 / n as f64);
                    let (p, q) = (lerp(a, b, t[0]), lerp(a, b, t[1]));
                    let middle = lerp(p, q, 0.5);
                    let id = BlockId::containing(middle[0] as f32, middle[1] as f32);
                    let low = decks.above(middle, 0.5).next().is_some();
                    if !region.has(id)
                        || low
                        || houses.blocked(middle, 0.3)
                        || self.on_track(middle, -0.2)
                    {
                        continue;
                    }
                    out.blocks
                        .entry((id.x, id.z))
                        .or_default()
                        .fences
                        .push(Fence {
                            a: p,
                            b: q,
                            inward,
                            along: t.map(|t| along + t * length),
                        });
                }
                along += length;
            }
        }
    }
}

impl Railway {
    pub fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let Some(things) = self.blocks.get(&(id.x, id.z)) else {
            return;
        };
        for piece in &things.pieces {
            piece.emit(block);
        }
        for gantry in &things.gantries {
            gantry.emit(block);
        }
        for fence in &things.fences {
            fence.emit(terrain, block);
        }
        for cable in &things.cables {
            cable.emit(block);
        }
    }

    /// Only the walls, which hide the rest from afar.
    pub fn emit_far(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let Some(things) = self.blocks.get(&(id.x, id.z)) else {
            return;
        };
        for fence in things.fences.iter() {
            fence.far(terrain, block);
        }
    }
}

const STEEL: u8 = 40;
/// The cover of the third rail, and the edge of a platform.
pub const YELLOW: [u8; 4] = [STEEL, Trim::Steelwork as u8, 1, Kind::Industrial as u8];

impl Piece {
    fn emit(&self, block: &mut BlockBuilder) {
        let d = unit([self.b[0] - self.a[0], self.b[2] - self.a[2]]);
        let across = right(d);
        let bed = paint(
            0,
            Trim::Track,
            u8::from(self.up) + 2 * u8::from(self.line == Line::Metro),
            Kind::Industrial,
        );
        let steel = paint(STEEL, Trim::Steelwork, 0, Kind::Industrial);
        // `o` to the side, `y` over the bed.
        let corner = |end: usize, o: f64, y: f64, normal: [f64; 3], color: [u8; 4]| {
            let p = [self.a, self.b][end];
            Vertex {
                at: [p[0] + across[0] * o, p[1] + y, p[2] + across[1] * o],
                normal,
                uv: [o, self.along[end]],
                color,
            }
        };
        let mut face = |from: [f64; 2], to: [f64; 2], normal: [f64; 3], color: [u8; 4]| {
            for t in quad([
                corner(0, from[0], from[1], normal, color),
                corner(1, from[0], from[1], normal, color),
                corner(1, to[0], to[1], normal, color),
                corner(0, to[0], to[1], normal, color),
            ]) {
                block.draw(Surface::Trim, t);
            }
        };
        const UP: [f64; 3] = [0.0, 1.0, 0.0];
        face(
            [-SLEEPER_HALF_M, SLEEPER_M],
            [SLEEPER_HALF_M, SLEEPER_M],
            UP,
            bed,
        );
        let mut bar = |at: f64, wide: f64, top: f64, color: [u8; 4]| {
            let (l, r) = (at - wide / 2.0, at + wide / 2.0);
            face([l, top], [r, top], UP, color);
            for (o, k) in [(l, -1.0), (r, 1.0)] {
                let normal = [across[0] * k, 0.0, across[1] * k];
                face([o, SLEEPER_M], [o, top], normal, color);
            }
        };
        for side in [-1.0, 1.0] {
            bar(side * RAIL_AT_M, RAIL_WIDE_M, RAIL_TOP_M, steel);
        }
        if self.line == Line::Metro {
            bar(POWER_AT_M, 0.16, 0.34, YELLOW);
        }
    }
}

/// An upright bar with four sides.
pub fn mast(block: &mut BlockBuilder, at: P2, d: P2, y: [f64; 2], half: f64, color: [u8; 4]) {
    let n = right(d);
    let corner = |a: f64, b: f64| add(at, add(mul(d, a * half), mul(n, b * half)));
    let ring = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ];
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        let out = unit(sub(lerp(a, b, 0.5), at));
        let wall = Wall {
            a,
            b,
            bottom: [y[0]; 2],
            top: [y[1]; 2],
            normal: out,
            u: [0.0, 2.0 * half],
            v0: [y[0]; 2],
            color,
        };
        for t in wall.triangles() {
            block.both(Surface::Trim, Surface::Concrete, t);
        }
    }
}

impl Gantry {
    fn emit(&self, block: &mut BlockBuilder) {
        let across = unit(sub(self.feet[1], self.feet[0]));
        let steel = paint(STEEL, Trim::Steelwork, 2, Kind::Industrial);
        for (foot, ground) in self.feet.iter().zip(self.ground) {
            mast(
                block,
                *foot,
                across,
                [ground - 0.4, self.beam + 0.7],
                0.15,
                steel,
            );
        }
        // Two chords and what is between them, from both sides.
        let n = right(across);
        for (y, high) in [(self.beam, 0.1), (self.beam + 0.6, 0.1)] {
            for side in [-1.0, 1.0] {
                let out = mul(n, side * 0.12);
                let wall = Wall {
                    a: add(self.feet[0], out),
                    b: add(self.feet[1], out),
                    bottom: [y; 2],
                    top: [y + high; 2],
                    normal: mul(n, side),
                    u: [0.0, dist(self.feet[0], self.feet[1])],
                    v0: [y; 2],
                    color: steel,
                };
                for t in wall.triangles() {
                    block.draw(Surface::Trim, t);
                }
            }
        }
        let length = dist(self.feet[0], self.feet[1]);
        let count = (length / 1.4).ceil().max(2.0) as usize;
        for k in 0..count {
            let [p, q] =
                [k, k + 1].map(|k| lerp(self.feet[0], self.feet[1], k as f64 / count as f64));
            let (low, high) = (self.beam + 0.1, self.beam + 0.6);
            let y = if k % 2 == 0 { [low, high] } else { [high, low] };
            for side in [-1.0, 1.0] {
                let wall = Wall {
                    a: p,
                    b: q,
                    bottom: y.map(|y| y - 0.05),
                    top: y.map(|y| y + 0.05),
                    normal: mul(n, side),
                    u: [0.0, 1.4],
                    v0: y,
                    color: steel,
                };
                for t in wall.triangles() {
                    block.draw(Surface::Trim, t);
                }
            }
        }
    }
}

impl Fence {
    fn color(&self) -> [u8; 4] {
        // One painter for each stretch of the wall.
        let luck = hash((self.along[0] / 24.0).floor() as u64);
        let (trim, detail) = match luck % 5 {
            0 | 1 => (Trim::Mural, (luck >> 9) as u8 % 8),
            2 => (Trim::Blocks, 0),
            _ => (Trim::Plaster, (luck >> 9) as u8),
        };
        paint((luck >> 17) as u8, trim, detail, Kind::Industrial)
    }

    fn face(&self, terrain: &Terrain, out: f64, facing: f64, high: f64) -> Wall {
        let ground = [self.a, self.b].map(|p| terrain.height(p) + KERB_M);
        Wall {
            a: add(self.a, mul(self.inward, out)),
            b: add(self.b, mul(self.inward, out)),
            bottom: ground.map(|g| g - 0.5),
            top: ground.map(|g| g + high),
            normal: mul(self.inward, facing),
            u: self.along,
            v0: ground,
            color: self.color(),
        }
    }

    fn emit(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        for (out, facing) in [(0.0, -1.0), (WALL_THICK_M, 1.0)] {
            let wall = self.face(terrain, out, facing, WALL_M);
            for t in wall.triangles() {
                block.draw(Surface::Trim, t);
                block.collide(Surface::Concrete, t);
            }
        }
        let y = [self.a, self.b].map(|p| terrain.height(p) + KERB_M + WALL_M);
        let top = |end: usize, o: f64| {
            let p = add([self.a, self.b][end], mul(self.inward, o));
            Vertex {
                at: [p[0], y[end], p[1]],
                normal: [0.0, 1.0, 0.0],
                uv: [self.along[end], WALL_M],
                color: paint(0, Trim::Concrete, 0, Kind::Industrial),
            }
        };
        for t in quad([
            top(0, 0.0),
            top(1, 0.0),
            top(1, WALL_THICK_M),
            top(0, WALL_THICK_M),
        ]) {
            block.draw(Surface::Trim, t);
        }
    }

    fn far(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        for t in self.face(terrain, 0.0, -1.0, WALL_M).triangles() {
            block.draw(Surface::Trim, t);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn railway(pairs: &[(&str, &str)]) -> Tags {
        let own: Vec<_> = pairs.iter().map(|(k, v)| (*k, (*v).to_owned())).collect();
        Tags::of(&own)
    }

    #[test]
    fn a_track_in_a_tunnel_is_not_built_and_one_through_a_station_is() {
        assert_eq!(line_of(&railway(&[("railway", "rail")])), Some(Line::Train));
        let buried = railway(&[("railway", "subway"), ("tunnel", "yes")]);
        assert_eq!(line_of(&buried), None);
        let through = railway(&[("railway", "subway"), ("tunnel", "building_passage")]);
        assert_eq!(line_of(&through), Some(Line::Metro));
        assert_eq!(line_of(&railway(&[("railway", "platform")])), None);
    }
}
