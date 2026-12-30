//! Railway stations: the platforms between the tracks, the shelters over them and
//! the big roofs that stand on posts above everything, where the map has a
//! building over the rails.

use std::collections::BTreeMap;

use dc_world::{BlockId, Surface};

use crate::area::Railways;
use crate::buildings::Kind;
use crate::decks::Decks;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, Rect, Region, add, dist, inside, lerp, mul, right, sub, unit};
use crate::ground::{KERB_M, drape};
use crate::landmarks::Landmark;
use crate::mesh::{BlockBuilder, Vertex, Wall};
use crate::osm::Osm;
use crate::poly::{self, Shapes};
use crate::terrain::Terrain;
use crate::tracks::{Tracks, YELLOW, mast};

/// A platform over the foot of the rails, and how near to them it comes, m.
const PLATFORM_M: f64 = 1.15;
const NEAR_M: f64 = 1.62;
/// Half of one that is only a line on the map.
const HALF_M: f64 = 1.9;
const BAND_M: f64 = 0.35;
const SHELTER_M: f64 = 5.0;
/// Room for the train and its wires under a roof.
const ROOM_M: f64 = 6.6;
const EDGE_M: f64 = 1.5;
const BAND_OF_RED_M: f64 = 4.4;
const POSTS_M: f64 = 13.0;
const LAMPS_M: f64 = 6.0;

struct Platform {
    shape: Shapes,
    /// Up on a viaduct.
    up: bool,
}

struct Roof {
    shape: Shapes,
    /// Of its underside.
    y: f64,
    /// How tall its edge is, and whether red sheets go round it.
    edge: f64,
    red: bool,
    posts: Vec<Post>,
    lamps: Vec<[P2; 2]>,
}

struct Post {
    at: P2,
    along: P2,
    half: f64,
    foot: f64,
}

/// Every station of the area.
#[derive(Default)]
pub struct Stations {
    platforms: Vec<Platform>,
    roofs: Vec<Roof>,
    /// The tops of the platforms, by block, with the band along their edges apart.
    tops: BTreeMap<(i32, i32), [Shapes; 2]>,
}

/// The platforms of the map: areas, and lines that are not the edge of one.
fn drawn(osm: &Osm, gap: &Shapes) -> Vec<(Shapes, bool)> {
    let mut out = Vec::new();
    let mut areas = Shapes::new();
    let is = |t: &crate::osm::Tags| t.is("railway", "platform") && t.layer() >= 0;
    for area in osm.areas.iter().filter(|a| is(&a.tags)) {
        let shape = poly::from_rings(&area.rings);
        if poly::area(&poly::intersect(&areas, &shape)) < 0.5 * poly::area(&shape) {
            areas = poly::join(&areas, &shape);
            out.push((shape, area.tags.yes("bridge")));
        }
    }
    let near = poly::offset(&areas, 1.0);
    for way in osm.ways.iter().filter(|w| is(&w.tags)) {
        let line = osm.points(way);
        let closed = way.nodes.first() == way.nodes.last();
        let within = |p: &P2| near.iter().any(|s| inside(*p, &poly::to_rings(s)));
        if closed || line.len() < 2 || line.iter().all(within) {
            continue;
        }
        let mut band = Shapes::new();
        for w in line.windows(2).filter(|w| dist(w[0], w[1]) > 0.1) {
            let n = mul(right(unit(sub(w[1], w[0]))), HALF_M);
            band.push(poly::piece(&[
                add(w[0], n),
                add(w[1], n),
                sub(w[1], n),
                sub(w[0], n),
            ]));
        }
        out.push((
            poly::close(&poly::union(&band), 0.5),
            way.tags.yes("bridge"),
        ));
    }
    out.into_iter()
        .map(|(shape, up)| {
            let shape = poly::subtract(&shape, gap);
            (poly::keep_larger_than(shape, 40.0), up)
        })
        .filter(|(shape, _)| !shape.is_empty())
        .collect()
}

/// The longest side of a shape, as a direction.
fn grain(shape: &Shapes) -> P2 {
    let mut best = (0.0, [1.0, 0.0]);
    for ring in shape.iter().flat_map(poly::to_rings) {
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            if dist(a, b) > best.0 {
                best = (dist(a, b), unit(sub(b, a)));
            }
        }
    }
    best.1
}

/// Points of a grid laid along a shape, inside it.
fn grid(shape: &Shapes, along: P2, step: [f64; 2]) -> Vec<P2> {
    let across = right(along);
    let rings: Vec<_> = shape.iter().map(poly::to_rings).collect();
    let mut span = [[f64::MAX, f64::MIN]; 2];
    for p in rings.iter().flatten().flatten() {
        for (k, axis) in [along, across].iter().enumerate() {
            let v = crate::geo::dot(*p, *axis);
            span[k] = [span[k][0].min(v), span[k][1].max(v)];
        }
    }
    let spots = |k: usize| {
        let long = span[k][1] - span[k][0];
        let n = (long / step[k]).round().max(1.0) as usize;
        (0..n).map(move |i| span[k][0] + long * (i as f64 + 0.5) / n as f64)
    };
    let mut out = Vec::new();
    for u in spots(0) {
        for v in spots(1) {
            let p = add(mul(along, u), mul(across, v));
            if rings.iter().any(|r| inside(p, r)) {
                out.push(p);
            }
        }
    }
    out
}

impl Stations {
    /// `ask` tells which buildings of the map are a roof over the tracks.
    pub fn build(
        osm: &Osm,
        rails: &Tracks,
        ask: &Railways,
        region: Region,
        terrain: &Terrain,
        decks: &Decks,
    ) -> Self {
        let mut out = Self::default();
        let gap = rails.band(NEAR_M);
        let clear = |p: P2, half: f64| {
            !rails.on_track(p, half - 0.2) && !rails.land.on_carriageway(p, half + 0.3, false)
        };
        let mut covered = Shapes::new();
        for area in osm.areas.iter().filter(|a| ask.halls.contains(&a.id)) {
            let shape = poly::simplify(&poly::from_rings(&area.rings), 0.2);
            let middle = shape
                .iter()
                .map(poly::bounds)
                .fold(Rect::EMPTY, |mut b, r| {
                    b.grow_to(r.min);
                    b.grow_to(r.max);
                    b
                });
            let along = grain(&shape);
            let spots = grid(&poly::offset(&shape, -1.2), along, [POSTS_M; 2]);
            let floor = spots.iter().map(|p| terrain.height(*p) + KERB_M);
            let floor = floor
                .fold(f64::MIN, f64::max)
                .max(terrain.height(middle.middle()));
            let tracks = spots
                .iter()
                .filter_map(|p| rails.top(*p, 9.0, terrain, decks))
                .fold(floor, f64::max);
            let red = ask.red.contains(&area.id);
            let edge = if red { BAND_OF_RED_M } else { EDGE_M };
            let tall = area.tags.metres("height").unwrap_or(9.0) - edge;
            let y = (floor + tall).max(tracks + ROOM_M);
            let posts = spots
                .iter()
                .filter(|p| clear(**p, 0.35) && !decks.covers(**p, 0.6))
                .map(|p| Post {
                    at: *p,
                    along,
                    half: 0.35,
                    foot: terrain.height(*p) - 0.4,
                })
                .collect();
            covered = poly::join(&covered, &shape);
            out.roofs.push(Roof {
                shape,
                y,
                edge,
                red,
                posts,
                lamps: Vec::new(),
            });
        }
        for (shape, up) in drawn(osm, &gap) {
            let along = grain(&shape);
            let open = poly::subtract(&poly::offset(&shape, 0.8), &covered);
            let spots = grid(&poly::offset(&shape, -0.6), along, [LAMPS_M, 40.0]);
            let height = |p: P2| rails.top(p, 14.0, terrain, decks);
            let under = |p: &P2| open.iter().any(|s| inside(*p, &poly::to_rings(s)));
            let y = spots
                .iter()
                .filter_map(|p| height(*p))
                .fold(f64::MIN, f64::max);
            if y == f64::MIN {
                continue;
            }
            let posts = spots
                .iter()
                .step_by(2)
                .filter(|p| under(p))
                .map(|p| Post {
                    at: *p,
                    along,
                    half: 0.16,
                    foot: height(*p).unwrap_or(y),
                })
                .collect();
            let lamps = spots
                .iter()
                .map(|p| [-1.1, 1.1].map(|o| add(*p, mul(along, o))))
                .collect();
            out.roofs.push(Roof {
                shape: poly::keep_larger_than(open, 60.0),
                y: y + SHELTER_M,
                edge: 0.35,
                red: false,
                posts,
                lamps,
            });
            out.platforms.push(Platform { shape, up });
        }
        for id in region.blocks() {
            let cell = poly::rect(&Region::one(id).rect());
            let mut own = [Shapes::new(), Shapes::new()];
            for p in &out.platforms {
                let inner = poly::offset(&p.shape, -BAND_M);
                own[0].extend(poly::intersect(&inner, &cell));
                own[1].extend(poly::intersect(&poly::subtract(&p.shape, &inner), &cell));
            }
            if own.iter().any(|s| !s.is_empty()) {
                out.tops.insert((id.x, id.z), own);
            }
        }
        out
    }

    pub fn count(&self) -> [usize; 2] {
        [self.platforms.len(), self.roofs.len()]
    }

    pub fn emit(
        &self,
        id: BlockId,
        rails: &Tracks,
        terrain: &Terrain,
        decks: &Decks,
        detail: bool,
        block: &mut BlockBuilder,
    ) {
        let cell = Region::one(id).rect();
        for roof in &self.roofs {
            roof.emit(&cell, detail, block);
        }
        let Some(tops) = self.tops.get(&(id.x, id.z)).filter(|_| detail) else {
            return;
        };
        let floor = |p: P2| {
            rails
                .top(p, 20.0, terrain, decks)
                .unwrap_or_else(|| terrain.height(p) + KERB_M)
        };
        for (shapes, color) in [
            (&tops[0], paint(0, Trim::Concrete, 0, Kind::Industrial)),
            (&tops[1], YELLOW),
        ] {
            drape(shapes, &cell, 16.0, |t| {
                let corner = |k: usize| Vertex {
                    at: [t[k][0], floor(t[k]) + PLATFORM_M, t[k][1]],
                    normal: [0.0, 1.0, 0.0],
                    uv: t[k],
                    color,
                };
                block.both(
                    Surface::Trim,
                    Surface::Concrete,
                    [corner(0), corner(1), corner(2)],
                );
            });
        }
        for p in &self.platforms {
            let deep = if p.up { 0.9 } else { PLATFORM_M + 0.3 };
            sides(&p.shape, &cell, 12.0, |a, b, out, u| {
                let top = [a, b].map(|p| floor(p) + PLATFORM_M);
                let wall = Wall {
                    a,
                    b,
                    bottom: top.map(|y| y - deep),
                    top,
                    normal: out,
                    u,
                    v0: top.map(|y| y - deep),
                    color: paint(0, Trim::Concrete, 0, Kind::Industrial),
                };
                for t in wall.triangles() {
                    block.both(Surface::Trim, Surface::Concrete, t);
                }
            });
        }
    }
}

/// The outline of a shape in straight pieces, those of one block: from, to, the
/// way out and metres along.
fn sides(shape: &Shapes, cell: &Rect, step: f64, mut emit: impl FnMut(P2, P2, P2, [f64; 2])) {
    for ring in shape.iter().flat_map(poly::to_rings) {
        let mut along = 0.0;
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let long = dist(a, b);
            let n = (long / step).ceil().max(1.0) as usize;
            for i in 0..n {
                let t = [i, i + 1].map(|i| i as f64 / n as f64);
                let (p, q) = (lerp(a, b, t[0]), lerp(a, b, t[1]));
                if cell.contains(lerp(p, q, 0.5)) && long > 0.01 {
                    // The inside is on the left of a ring in (x, z) axes.
                    let out = mul(right(unit(sub(b, a))), -1.0);
                    emit(p, q, out, t.map(|t| along + t * long));
                }
            }
            along += long;
        }
    }
}

impl Roof {
    fn emit(&self, cell: &Rect, detail: bool, block: &mut BlockBuilder) {
        if !self.shape.iter().any(|s| poly::bounds(s).overlaps(cell)) {
            return;
        }
        let concrete = paint(0, Trim::Concrete, 0, Kind::Industrial);
        let sheet = paint(90, Trim::Sheet, 0, Kind::Industrial);
        let band = if self.red {
            // As those of the footbridge beside it: `arena_looks.gdshaderinc`.
            const RED_SHEET: u8 = 130;
            let seed = Landmark::Footbridge as u8;
            paint(seed, Trim::Ashlar, RED_SHEET, Kind::Landmark)
        } else {
            concrete
        };
        let mine = poly::intersect(&self.shape, &poly::rect(cell));
        for shape in &mine {
            poly::triangulate(shape, |t| {
                let t = t.map(poly::p2);
                for (y, up, color) in [
                    (self.y + self.edge * 0.8, 1.0, sheet),
                    (self.y, -1.0, concrete),
                ] {
                    if !detail && up < 0.0 {
                        continue;
                    }
                    let corner = |k: usize| Vertex {
                        at: [t[k][0], y, t[k][1]],
                        normal: [0.0, up, 0.0],
                        uv: t[k],
                        color,
                    };
                    block.draw(Surface::Trim, [corner(0), corner(1), corner(2)]);
                }
            });
        }
        sides(&self.shape, cell, 60.0, |a, b, out, u| {
            let wall = Wall {
                a,
                b,
                bottom: [self.y; 2],
                top: [self.y + self.edge; 2],
                normal: out,
                u,
                v0: [self.y; 2],
                color: band,
            };
            for t in wall.triangles() {
                block.draw(Surface::Trim, t);
            }
        });
        if !detail {
            return;
        }
        for post in self.posts.iter().filter(|p| cell.contains(p.at)) {
            mast(
                block,
                post.at,
                post.along,
                [post.foot, self.y],
                post.half,
                concrete,
            );
        }
        for lamp in self.lamps.iter().filter(|l| cell.contains(l[0])) {
            let n = mul(right(unit(sub(lamp[1], lamp[0]))), 0.08);
            let y = self.y - 0.06;
            let corner = |p: P2| Vertex {
                at: [p[0], y, p[1]],
                normal: [0.0, -1.0, 0.0],
                uv: [0.0, 0.0],
                color: paint(0, Trim::Lamp, 0, Kind::Industrial),
            };
            for t in crate::mesh::quad([
                corner(add(lamp[0], n)),
                corner(add(lamp[1], n)),
                corner(sub(lamp[1], n)),
                corner(sub(lamp[0], n)),
            ]) {
                block.draw(Surface::Trim, t);
            }
        }
    }
}
