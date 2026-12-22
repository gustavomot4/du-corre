//! Buildings: from footprints and tags to walls, roofs and colliders.

use std::collections::BTreeMap;

use dc_world::{BlockId, StreetClass, Surface};
use rayon::prelude::*;

use crate::geo::{
    Buckets, P2, Rect, Region, add, dist, dot, draw, hash, inside, lerp, mul, right, sub, unit,
};
use crate::ground::{KERB_M, Partition, sidewalk_width};
use crate::mesh::{BlockBuilder, Vertex, Wall};
use crate::osm::{Area, Osm};
use crate::poly::{self, Shapes};
use crate::streets::Network;
use crate::terrain::Terrain;

/// `g` channel of facades and roofs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    House = 0,
    Shop = 1,
    Apartments = 2,
    Office = 3,
    Public = 4,
    Industrial = 5,
    /// Bare concrete or paint without windows: columns and beams.
    Painted = 6,
    /// A glass box raised over a square, with pictures inside.
    Gallery = 7,
}

/// Height of the street-level band, where shop fronts go.
const GROUND_FLOOR_M: f64 = 4.0;
/// Shop fronts are this far apart in u, so a shader can count them.
const SHOP_U_M: f64 = 200.0;
/// A front with more ground than this over its sill is a plain wall.
const BURIED_M: f64 = 1.5;
const PARAPET_M: f64 = 0.9;
/// A museum this far above the street has a square below it.
const RAISED_M: f64 = 4.0;
const CEILING_LIGHTS_EVERY_M: f64 = 13.0;
/// Walls keep this far from the kerb.
const CLEAR_M: f64 = 0.7;

/// What the tags say, before geometry.
#[derive(Debug, Clone, Copy)]
pub struct Tagged<'a> {
    pub area: &'a Area,
    /// Metres above the street; `None` when it must be guessed.
    pub top: Option<f64>,
    /// Metres above the street where the walls begin.
    pub base: f64,
    pub part: bool,
}

pub fn tagged(osm: &Osm) -> Vec<Tagged<'_>> {
    osm.areas
        .iter()
        .filter_map(|area| {
            let t = &area.tags;
            let part = t.yes("building:part");
            let value = if part {
                t.get("building:part")
            } else {
                t.get("building")
            }?;
            let nothing = [
                "no",
                "roof",
                "construction",
                "canopy",
                "carport",
                "ruins",
                "steps",
            ];
            if nothing.contains(&value)
                || t.is("location", "underground")
                || (t.layer() < 0 && !t.has("height"))
                || t.is("parking", "underground")
            {
                return None;
            }
            let base = t
                .metres("min_height")
                .or_else(|| t.number("building:min_level").map(|l| l * 3.1))
                .unwrap_or(0.0)
                .clamp(0.0, 150.0);
            let top = t
                .metres("height")
                .or_else(|| t.number("building:levels").map(|l| l * 3.1 + 1.0))
                .map(|h| h.min(180.0));
            if top.is_some_and(|h| h < 1.9 || h - base < 0.8) {
                return None;
            }
            Some(Tagged {
                area,
                top,
                base,
                part,
            })
        })
        .collect()
}

/// A solid with a flat foot and a flat top.
#[derive(Debug, Clone)]
pub struct Body {
    pub seed: u64,
    /// Of painted concrete, in 3, 3 and 2 bits.
    pub paint: u8,
    pub shape: poly::Shape,
    pub rings: Vec<Vec<P2>>,
    pub bounds: Rect,
    pub kind: Kind,
    pub floors: u8,
    /// Hangs in the air: nothing solid below `foot`.
    pub floating: bool,
    /// World heights.
    pub foot: f64,
    pub street: f64,
    pub top: f64,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tally {
    pub cut: usize,
    pub dropped: usize,
    pub guessed: usize,
}

pub struct Buildings {
    pub bodies: Vec<Body>,
    pub tally: Tally,
    index: Buckets,
}

struct Rough<'a> {
    tagged: Tagged<'a>,
    shapes: Shapes,
    bounds: Rect,
    top: f64,
    kind: Kind,
    /// The tags name the kind; otherwise it is a guess.
    sure: bool,
}

fn bounds_of(shapes: &Shapes) -> Rect {
    let mut r = Rect::EMPTY;
    for s in shapes {
        let b = poly::bounds(s);
        r.grow_to(b.min);
        r.grow_to(b.max);
    }
    r
}

struct Setting {
    /// Class of the nearest street, if one is close.
    street: Option<StreetClass>,
    to_avenue: f64,
}

fn setting(net: &Network, avenue: &[usize], p: P2) -> Setting {
    let mut best = (f64::MAX, None);
    for i in net.near(p, 45.0) {
        let e = &net.edges[i];
        let d = e.nearest(p).1;
        if d < best.0 && !e.bridge {
            best = (d, Some(e.class));
        }
    }
    Setting {
        street: best.1,
        to_avenue: avenue
            .iter()
            .map(|i| net.edges[*i].nearest(p).1)
            .fold(f64::MAX, f64::min),
    }
}

/// A colour in 3 bits of red, 3 of green and 2 of blue. Concrete without tags.
fn paint(text: Option<&str>) -> u8 {
    let [r, g, b] = match text {
        Some("red") => [200, 20, 16],
        Some("white") => [235; 3],
        Some("black") => [20; 3],
        Some("beige") => [215, 200, 165],
        Some("blue") => [30, 60, 170],
        Some(hex) if hex.len() == 7 && hex.starts_with('#') => u32::from_str_radix(&hex[1..], 16)
            .map_or([140; 3], |v| {
                let [_, r, g, b] = v.to_be_bytes();
                [r, g, b]
            }),
        _ => [140; 3],
    };
    let level = |v: u8, steps: u32| (u32::from(v) * steps + 127) / 255;
    (level(r, 7) << 5 | level(g, 7) << 2 | level(b, 3)) as u8
}

/// What stands there, its height, and whether the tags say so.
fn classify(t: &Tagged<'_>, area: f64, seed: u64, place: &Setting) -> (Kind, f64, bool) {
    let tags = &t.area.tags;
    let busy = place.street.is_some_and(|c| c <= StreetClass::Tertiary);
    let value = tags
        .get("building")
        .or_else(|| tags.get("building:part"))
        .unwrap_or("yes");
    let known = match value {
        "column" | "beam" | "pillar" | "pylon" => Some(Kind::Painted),
        "house" | "detached" | "semidetached_house" | "terrace" | "bungalow" | "hut" => {
            Some(Kind::House)
        }
        "retail" | "kiosk" | "supermarket" | "shop" => Some(Kind::Shop),
        "apartments" | "hotel" | "dormitory" => Some(Kind::Apartments),
        "office" | "commercial" | "government" => Some(Kind::Office),
        "church" | "cathedral" | "chapel" | "synagogue" | "mosque" | "temple" | "hospital"
        | "school" | "university" | "college" | "kindergarten" | "public" | "civic"
        | "train_station" | "transportation" | "stadium" | "grandstand" | "sports_hall"
        | "sports_centre" | "museum" => Some(Kind::Public),
        "industrial" | "warehouse" | "parking" | "garage" | "garages" | "service"
        | "greenhouse" => Some(Kind::Industrial),
        _ => None,
    };
    let known = known.or_else(|| {
        if tags.has("museum")
            || tags.is_any(
                "amenity",
                &[
                    "place_of_worship",
                    "hospital",
                    "school",
                    "university",
                    "theatre",
                    "library",
                    "courthouse",
                ],
            )
        {
            Some(Kind::Public)
        } else if tags.has("shop")
            || tags.is_any(
                "amenity",
                &[
                    "restaurant",
                    "bar",
                    "cafe",
                    "fast_food",
                    "pub",
                    "bank",
                    "pharmacy",
                ],
            )
        {
            Some(Kind::Shop)
        } else if tags.is("tourism", "hotel") {
            Some(Kind::Apartments)
        } else if tags.has("office") {
            Some(Kind::Office)
        } else {
            None
        }
    });
    let luck = draw(seed, 1);
    let top = t.top.unwrap_or_else(|| {
        // The survey behind most footprints has heights; the rest is guessed
        // from what usually stands on such a lot.
        let floors: f64 = match known {
            Some(Kind::House) => 1.0 + (luck * 2.0).floor(),
            Some(Kind::Shop | Kind::Industrial | Kind::Painted) => 1.0 + (luck * 2.0).floor(),
            Some(Kind::Public | Kind::Gallery) => 3.0 + (luck * 3.0).floor(),
            Some(Kind::Apartments) => 9.0 + (luck * 12.0).floor(),
            Some(Kind::Office) => 8.0 + (luck * 12.0).floor(),
            None if area < 200.0 => 1.0 + (luck * 2.0).floor(),
            None if place.to_avenue < 130.0 => 10.0 + (luck * 12.0).floor(),
            None if busy => 3.0 + (luck * 8.0).floor(),
            None => 2.0 + (luck * 6.0).floor(),
        };
        floors * 3.1 + 1.0 + t.base
    });
    let sure = known.is_some();
    let kind = known.unwrap_or({
        if top < 9.5 {
            match (busy, area < 320.0) {
                (true, _) if luck < 0.75 => Kind::Shop,
                (false, true) if luck < 0.85 => Kind::House,
                (false, false) if luck < 0.5 => Kind::Industrial,
                _ => Kind::Shop,
            }
        } else if place.to_avenue < 140.0 {
            if luck < 0.75 {
                Kind::Office
            } else {
                Kind::Apartments
            }
        } else if top < 17.0 {
            if busy && luck < 0.6 {
                Kind::Shop
            } else {
                Kind::Apartments
            }
        } else if busy && area > 700.0 && luck < 0.5 {
            Kind::Office
        } else {
            Kind::Apartments
        }
    });
    (kind, top, sure)
}

impl Buildings {
    pub fn build(
        tagged: &[Tagged<'_>],
        net: &Network,
        parts: &[Partition],
        above: &Shapes,
        region: Region,
        terrain: &Terrain,
    ) -> Self {
        let map = region.rect();
        let avenue: Vec<usize> = (0..net.edges.len())
            .filter(|i| net.edges[*i].name == "Avenida Paulista")
            .collect();
        let mut rough: Vec<Rough> = tagged
            .par_iter()
            .filter_map(|t| {
                let bounds = Rect::around(t.area.rings.iter().flatten());
                let middle = lerp(bounds.min, bounds.max, 0.5);
                if !map.contains(middle) {
                    return None;
                }
                let shapes = poly::from_rings(&t.area.rings);
                let area = poly::area(&shapes);
                if area < if t.part { 0.3 } else { 7.0 } {
                    return None;
                }
                let place = setting(net, &avenue, middle);
                let (kind, top, sure) = classify(t, area, t.area.id as u64, &place);
                Some(Rough {
                    tagged: *t,
                    bounds,
                    shapes,
                    top,
                    kind,
                    sure,
                })
            })
            .collect();
        let mut tally = Tally {
            guessed: rough.iter().filter(|r| r.tagged.top.is_none()).count(),
            ..Tally::default()
        };
        replace_outlines_by_parts(&mut rough);
        // The tallest keeps the ground; whatever overlaps it gives way.
        rough.sort_by(|a, b| {
            b.top
                .total_cmp(&a.top)
                .then(a.tagged.area.id.cmp(&b.tagged.area.id))
        });
        let mut index = Buckets::default();
        for (i, r) in rough.iter().enumerate() {
            index.insert(i, &r.bounds);
        }
        // Clear of the carriageway, block by block to keep the operands small.
        let roads: BTreeMap<(i32, i32), Shapes> = region
            .blocks()
            .zip(parts)
            .map(|(id, p)| ((id.x, id.z), &p.road))
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|(id, road)| {
                let cell = Region {
                    x0: id.0,
                    x1: id.0,
                    z0: id.1,
                    z1: id.1,
                }
                .rect()
                .grown(2.0);
                let above = poly::intersect(above, &poly::rect(&cell));
                (id, poly::offset(&poly::join(road, &above), CLEAR_M))
            })
            .collect();
        let resolved: Vec<(Shapes, bool)> = rough
            .par_iter()
            .enumerate()
            .map(|(i, r)| {
                let mut shapes = r.shapes.clone();
                if r.tagged.base < 1.0 {
                    let mut taller = Shapes::new();
                    for j in index.query(&r.bounds) {
                        let o = &rough[j];
                        let shared = |k: usize| {
                            r.bounds.max[k].min(o.bounds.max[k])
                                - r.bounds.min[k].max(o.bounds.min[k])
                        };
                        if j < i && o.tagged.base < 1.0 && shared(0) > 0.3 && shared(1) > 0.3 {
                            taller.extend(o.shapes.iter().cloned());
                        }
                    }
                    if !taller.is_empty() {
                        // Neighbours overlap by centimetres in the survey.
                        shapes = poly::subtract(&shapes, &taller);
                    }
                }
                let before = poly::area(&shapes);
                if r.tagged.base < 4.5 {
                    let near = r.bounds.grown(1.0);
                    let (a, b) = (
                        BlockId::containing(near.min[0] as f32, near.min[1] as f32),
                        BlockId::containing(near.max[0] as f32, near.max[1] as f32),
                    );
                    for z in a.z..=b.z {
                        for x in a.x..=b.x {
                            if let Some(road) = roads.get(&(x, z)) {
                                shapes = poly::subtract(&shapes, road);
                            }
                        }
                    }
                }
                let lost = before - poly::area(&shapes);
                (shapes, lost > 0.5)
            })
            .collect();
        let mut bodies = Vec::new();
        for (r, (shapes, cut)) in rough.iter().zip(resolved) {
            let whole = poly::area(&r.shapes);
            tally.cut += usize::from(cut);
            let smallest = if r.tagged.part { 0.3 } else { 6.0 };
            let left = poly::keep_larger_than(poly::simplify(&shapes, 0.08), smallest);
            // A thin leftover would look like a loose fence.
            if cut && poly::area(&left) < 0.35 * whole {
                tally.dropped += 1;
                continue;
            }
            for shape in left {
                if !r.tagged.part && poly::offset(&vec![shape.clone()], -0.5).is_empty() {
                    continue;
                }
                bodies.push(place_body(r, shape, net, terrain));
            }
        }
        let mut index = Buckets::default();
        for (i, b) in bodies.iter().enumerate() {
            index.insert(i, &b.bounds);
        }
        Self {
            bodies,
            tally,
            index,
        }
    }

    /// Whether a point is inside a building that stands on the ground, with a
    /// margin around it.
    pub fn blocked(&self, p: P2, margin: f64) -> bool {
        self.index.near(p, margin).into_iter().any(|i| {
            let b = &self.bodies[i];
            !b.floating
                && (inside(p, &b.rings)
                    || b.rings.iter().any(|r| {
                        (0..r.len())
                            .any(|k| crate::geo::project(p, r[k], r[(k + 1) % r.len()]).1 < margin)
                    }))
        })
    }

    /// A neighbour at least as tall stands right against this wall.
    fn hidden(&self, own: usize, a: P2, b: P2, outward: P2) -> bool {
        let body = &self.bodies[own];
        [0.12, 0.5, 0.88].iter().all(|t| {
            let p = add(lerp(a, b, *t), mul(outward, 0.12));
            self.index.near(p, 0.0).into_iter().any(|i| {
                let o = &self.bodies[i];
                i != own
                    && !o.floating
                    && o.top >= body.top - 0.05
                    && o.bounds.contains(p)
                    && inside(p, &o.rings)
            })
        })
    }

    /// Lights under the raised boxes, over the square below.
    pub fn ceiling_lights(&self) -> Vec<(P2, f64)> {
        let mut out = Vec::new();
        for b in self.bodies.iter().filter(|b| b.kind == Kind::Gallery) {
            let along = b.longest_side();
            let across = right(along);
            let spots = |axis: P2| {
                let reach = b.rings[0].iter().map(|p| dot(*p, axis));
                let low = reach.clone().fold(f64::MAX, f64::min);
                let high = reach.fold(f64::MIN, f64::max);
                let n = ((high - low) / CEILING_LIGHTS_EVERY_M).round().max(1.0);
                (0..n as usize).map(move |k| low + (k as f64 + 0.5) * (high - low) / n)
            };
            for s in spots(along) {
                for t in spots(across) {
                    let p = add(mul(along, s), mul(across, t));
                    if inside(p, &b.rings) {
                        out.push((p, b.foot - 0.06));
                    }
                }
            }
        }
        out
    }

    /// Bodies by the block that holds the middle of their footprint.
    pub fn by_block(&self) -> BTreeMap<(i32, i32), Vec<usize>> {
        let mut out: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
        for (i, b) in self.bodies.iter().enumerate() {
            let c = lerp(b.bounds.min, b.bounds.max, 0.5);
            let id = BlockId::containing(c[0] as f32, c[1] as f32);
            out.entry((id.x, id.z)).or_default().push(i);
        }
        out
    }

    /// The walls of a body that can be seen, in order around it.
    fn sides(&self, i: usize, net: &Network) -> Vec<Side> {
        let b = &self.bodies[i];
        let mut out = Vec::new();
        for ring in &b.rings {
            let mut u = 0.0;
            for k in 0..ring.len() {
                let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
                let length = dist(p, q);
                let outward = mul(right(unit(sub(q, p))), -1.0);
                let span = [u, u + length];
                u += length;
                if length < 0.02 || self.hidden(i, p, q, outward) {
                    continue;
                }
                let shop = !b.floating && b.shop_front(net, lerp(p, q, 0.5), outward, length);
                out.push(Side {
                    p,
                    q,
                    outward,
                    u: span,
                    shop,
                });
            }
        }
        out
    }

    pub fn emit(&self, i: usize, net: &Network, terrain: &Terrain, block: &mut BlockBuilder) {
        let b = &self.bodies[i];
        let hip = b.hip();
        let eaves = b.top - hip.as_ref().map_or(0.0, |h| h.rise);
        let parapet = if b.floors > 3 && !b.floating {
            PARAPET_M
        } else {
            0.0
        };
        let sides = self.sides(i, net);
        b.faces(&sides, terrain, eaves + parapet, &mut |t| {
            block.draw(Surface::Facade, t)
        });
        for side in &sides {
            for t in b
                .wall(side, [0.0, 1.0], [b.foot, eaves + parapet])
                .triangles()
            {
                block.collide(Surface::Facade, t);
            }
            if parapet > 0.0 {
                let mut inner = b.wall(side, [0.0, 1.0], [eaves, eaves + parapet]);
                inner.normal = mul(side.outward, -1.0);
                for t in inner.triangles() {
                    block.draw(Surface::Roof, t);
                }
            }
        }
        if let Some(hip) = hip {
            hip.emit(eaves, b.data(0), block);
        } else {
            b.slab(b.top, 1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
        }
        if b.floating {
            b.slab(b.foot, -1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
        }
    }

    /// A box-like stand-in for blocks seen from afar. Shops keep the exact
    /// walls of the full block, so their lit signs are the same ones.
    pub fn emit_far(&self, i: usize, net: &Network, terrain: &Terrain, block: &mut BlockBuilder) {
        let b = &self.bodies[i];
        let area = poly::shape_area(&b.shape);
        if b.top - b.street < 6.5 && area < 220.0 || area < 25.0 {
            return;
        }
        let sides = self.sides(i, net);
        if sides.iter().any(|s| s.shop) {
            b.faces(&sides, terrain, b.top, &mut |t| {
                block.draw(Surface::Facade, t)
            });
            b.slab(b.top, 1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
            return;
        }
        let tolerance = if b.top - b.street > 25.0 { 1.0 } else { 1.8 };
        let ring = poly::simplify_ring(&b.shape[0], tolerance);
        let ring: Vec<P2> = ring.iter().map(|p| poly::p2(*p)).collect();
        if ring.len() < 3 {
            return;
        }
        let mut u = 0.0;
        for k in 0..ring.len() {
            let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
            let outward = mul(right(unit(sub(q, p))), -1.0);
            let next = u + dist(p, q);
            if !self.hidden(i, p, q, outward) {
                let side = Side {
                    p,
                    q,
                    outward,
                    u: [u, next],
                    shop: false,
                };
                for t in b.wall(&side, [0.0, 1.0], [b.foot, b.top]).triangles() {
                    block.draw(Surface::Facade, t);
                }
            }
            u = next;
        }
        let far = Body {
            shape: poly::piece(&ring),
            ..b.clone()
        };
        far.slab(b.top, 1.0, b.flat_data(), &mut |t| {
            block.draw(Surface::Roof, t)
        });
    }
}

/// One visible wall of a building.
struct Side {
    p: P2,
    q: P2,
    outward: P2,
    /// Metres along the outline.
    u: [f64; 2],
    /// Has shops at street level.
    shop: bool,
}

/// Parts describe the volume better than the outline around them. The outline
/// goes when they cover most of it; otherwise it keeps what they leave.
fn replace_outlines_by_parts(rough: &mut Vec<Rough>) {
    let mut index = Buckets::default();
    for (i, r) in rough.iter().enumerate().filter(|(_, r)| r.tagged.part) {
        index.insert(i, &r.bounds);
    }
    let mut left: Vec<Option<Shapes>> = vec![None; rough.len()];
    let mut heirs: Vec<(usize, Kind)> = Vec::new();
    for (i, r) in rough.iter().enumerate().filter(|(_, r)| !r.tagged.part) {
        let mut parts = Shapes::new();
        for j in index.query(&r.bounds) {
            let p = &rough[j];
            let shared = poly::area(&poly::intersect(&p.shapes, &r.shapes));
            if shared > 0.5 * poly::area(&p.shapes) {
                parts.extend(p.shapes.iter().cloned());
                if r.sure && !p.sure {
                    heirs.push((j, r.kind));
                }
            }
        }
        if !parts.is_empty() {
            let rest = poly::subtract(&r.shapes, &parts);
            let covered = 1.0 - poly::area(&rest) / poly::area(&r.shapes);
            left[i] = Some(if covered > 0.6 { Shapes::new() } else { rest });
        }
    }
    for (r, left) in rough.iter_mut().zip(left) {
        if let Some(left) = left {
            r.bounds = bounds_of(&left);
            r.shapes = left;
        }
    }
    // Part of a hospital is a hospital, and a raised part of a museum is where
    // the pictures hang.
    for (j, kind) in heirs {
        let raised = rough[j].tagged.base >= RAISED_M;
        rough[j].kind = match kind {
            Kind::Public if raised => Kind::Gallery,
            other => other,
        };
    }
    rough.retain(|r| !r.shapes.is_empty());
}

fn place_body(r: &Rough, shape: poly::Shape, net: &Network, terrain: &Terrain) -> Body {
    let rings = poly::to_rings(&shape);
    let bounds = poly::bounds(&shape);
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    let mut nearest = (f64::MAX, terrain.height(rings[0][0]));
    for ring in &rings {
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let steps = (dist(a, b) / 8.0).ceil().max(1.0);
            for s in 0..steps as usize {
                let p = lerp(a, b, s as f64 / steps);
                let h = terrain.height(p);
                low = low.min(h);
                high = high.max(h);
                let d = net
                    .near(p, 14.0)
                    .into_iter()
                    .filter(|i| !net.edges[*i].bridge)
                    .map(|i| net.edges[i].nearest(p).1)
                    .fold(f64::MAX, f64::min);
                if d < nearest.0 {
                    nearest = (d, h);
                }
            }
        }
    }
    let street = nearest.1 + KERB_M;
    let floating = r.tagged.base >= 1.0;
    // Dug into a hillside, a house still shows a floor on the high side.
    let top = (street + r.top).max(high + KERB_M + 2.4);
    let floors = ((r.top - r.tagged.base) / 3.1).round().clamp(1.0, 255.0) as u8;
    Body {
        seed: r.tagged.area.id as u64,
        paint: paint(r.tagged.area.tags.get("building:colour")),
        shape,
        rings,
        bounds,
        kind: r.kind,
        floors,
        floating,
        foot: if floating {
            street + r.tagged.base
        } else {
            low - 0.5
        },
        street,
        top,
    }
}

/// Four sloped faces over a nearly rectangular house.
struct Hip {
    corners: [P2; 4],
    ridge: [P2; 2],
    rise: f64,
}

impl Hip {
    fn emit(&self, eaves: f64, color: [u8; 4], block: &mut BlockBuilder) {
        let c = &self.corners;
        let [r0, r1] = self.ridge;
        let top = eaves + self.rise;
        let mut face = |rim: &[(P2, f64)]| {
            let (a, b) = (rim[0].0, rim[1].0);
            let outward = mul(right(unit(sub(b, a))), -1.0);
            let run = dot(sub(rim[2].0, a), outward).abs();
            let l = (run * run + self.rise * self.rise).sqrt();
            let normal = [
                outward[0] * self.rise / l,
                run / l,
                outward[1] * self.rise / l,
            ];
            let v: Vec<Vertex> = rim
                .iter()
                .map(|(p, y)| Vertex {
                    at: [p[0], *y, p[1]],
                    normal,
                    uv: *p,
                    color,
                })
                .collect();
            for k in 1..v.len() - 1 {
                block.draw(Surface::Roof, [v[0], v[k], v[k + 1]]);
            }
        };
        face(&[(c[0], eaves), (c[1], eaves), (r1, top), (r0, top)]);
        face(&[(c[1], eaves), (c[2], eaves), (r1, top)]);
        face(&[(c[2], eaves), (c[3], eaves), (r0, top), (r1, top)]);
        face(&[(c[3], eaves), (c[0], eaves), (r0, top)]);
    }
}

impl Body {
    /// What the shader needs to know, in the vertex colour.
    fn data(&self, shop: u8) -> [u8; 4] {
        let seed = hash(self.seed) as u8;
        let eighths = |m: f64| (m * 8.0).round().clamp(0.0, 255.0) as u8;
        match self.kind {
            Kind::Painted => [self.paint, self.kind as u8, self.floors, 0],
            // Where the box begins and how tall it is; its slabs get a heading.
            Kind::Gallery => [
                seed,
                self.kind as u8,
                eighths(self.foot - self.street),
                eighths(self.top - self.foot),
            ],
            _ => [seed, self.kind as u8, self.floors, shop],
        }
    }

    fn longest_side(&self) -> P2 {
        let ring = &self.rings[0];
        let sides = (0..ring.len()).map(|k| sub(ring[(k + 1) % ring.len()], ring[k]));
        let longest = sides.max_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)));
        unit(longest.unwrap_or([1.0, 0.0]))
    }

    /// As `data`, for the faces that lie flat.
    fn flat_data(&self) -> [u8; 4] {
        let mut out = self.data(0);
        if self.kind == Kind::Gallery {
            let [x, z] = self.longest_side();
            let turn = z.atan2(x).rem_euclid(std::f64::consts::PI) / std::f64::consts::PI;
            out[2] = (turn * 255.0).round() as u8;
        }
        out
    }

    /// Part of a side, between two shares of its length and two heights.
    fn wall(&self, side: &Side, share: [f64; 2], [bottom, top]: [f64; 2]) -> Wall {
        Wall {
            a: lerp(side.p, side.q, share[0]),
            b: lerp(side.p, side.q, share[1]),
            bottom: [bottom; 2],
            top: [top; 2],
            normal: side.outward,
            u: share.map(|t| side.u[0] + t * (side.u[1] - side.u[0])),
            v0: [self.street; 2],
            color: self.data(0),
        }
    }

    /// Draws the sides up to `top`. Each shop front is a quad of its own that
    /// starts at the pavement before it, whatever the slope of the street.
    fn faces(
        &self,
        sides: &[Side],
        terrain: &Terrain,
        top: f64,
        draw: &mut dyn FnMut([Vertex; 3]),
    ) {
        let mut put = |wall: Wall| wall.triangles().into_iter().for_each(&mut *draw);
        let wide = 4.2 + 3.3 * crate::geo::draw(self.seed, 5);
        let mut shops = 0u32;
        for side in sides {
            if !side.shop {
                put(self.wall(side, [0.0, 1.0], [self.foot, top]));
                continue;
            }
            let length = side.u[1] - side.u[0];
            let n = (length / wide).round().max(1.0);
            for k in 0..n as usize {
                let share = [k as f64 / n, (k as f64 + 1.0) / n];
                let floor = |t: f64| {
                    let p = add(lerp(side.p, side.q, t), mul(side.outward, 0.1));
                    terrain.height(p) + KERB_M
                };
                let sill = floor((share[0] + share[1]) / 2.0);
                let lintel = (sill + GROUND_FLOOR_M).min(top);
                let buried = share.iter().any(|t| floor(*t) > sill + BURIED_M);
                if buried || lintel < sill + 2.2 {
                    put(self.wall(side, share, [self.foot, top]));
                    continue;
                }
                let width = length / n;
                let start = SHOP_U_M * f64::from(shops);
                shops += 1;
                put(Wall {
                    u: [start, start + width],
                    v0: [sill; 2],
                    color: self.data((width * 16.0).round().clamp(1.0, 255.0) as u8),
                    ..self.wall(side, share, [self.foot, lintel])
                });
                if lintel < top {
                    put(self.wall(side, share, [lintel, top]));
                }
            }
        }
    }

    fn hip(&self) -> Option<Hip> {
        if self.kind != Kind::House || self.floating || self.floors > 3 || self.rings.len() != 1 {
            return None;
        }
        let ring: [P2; 4] = self.rings[0].as_slice().try_into().ok()?;
        for k in 0..4 {
            let (a, b, c) = (ring[k], ring[(k + 1) % 4], ring[(k + 2) % 4]);
            if dot(unit(sub(b, a)), unit(sub(c, b))).abs() > 0.17 {
                return None;
            }
        }
        // Start on a long side.
        let turned = dist(ring[0], ring[1]) < dist(ring[1], ring[2]);
        let c: [P2; 4] = std::array::from_fn(|k| ring[(k + usize::from(turned)) % 4]);
        let (long, short) = (dist(c[0], c[1]), dist(c[1], c[2]));
        if !(3.0..16.0).contains(&short) {
            return None;
        }
        let rise = (short * 0.22).min((self.top - self.street) * 0.35);
        let inset = (short / 2.0 / long).min(0.49);
        let (m0, m1) = (lerp(c[3], c[0], 0.5), lerp(c[1], c[2], 0.5));
        Some(Hip {
            corners: c,
            ridge: [lerp(m0, m1, inset), lerp(m1, m0, inset)],
            rise,
        })
    }

    fn slab(&self, y: f64, up: f64, color: [u8; 4], emit: &mut dyn FnMut([Vertex; 3])) {
        poly::triangulate(&self.shape, |t| {
            emit(t.map(|p| {
                let p = poly::p2(p);
                Vertex {
                    at: [p[0], y, p[1]],
                    normal: [0.0, up, 0.0],
                    uv: p,
                    color,
                }
            }));
        });
    }

    fn shop_front(&self, net: &Network, middle: P2, outward: P2, length: f64) -> bool {
        if length < 2.5 || !matches!(self.kind, Kind::Shop | Kind::Apartments | Kind::Office) {
            return false;
        }
        let ahead = add(middle, mul(outward, 2.0));
        net.near(ahead, 14.0).into_iter().any(|i| {
            let e = &net.edges[i];
            let (s, d) = e.nearest(ahead);
            let (p, _, half) = e.at(s);
            let busy = match self.kind {
                Kind::Shop => true,
                Kind::Office => e.class <= StreetClass::Tertiary,
                _ => e.class <= StreetClass::Tertiary && draw(self.seed, 2) < 0.55,
            };
            busy && !e.bridge
                && d < half + sidewalk_width(e) + 4.0
                && dot(unit(sub(p, middle)), outward) > 0.6
        })
    }
}
