//! Buildings: from footprints and tags to walls, roofs and colliders.

use std::collections::BTreeMap;

use dc_world::{BlockId, Shops, StreetClass, Surface};
use rayon::prelude::*;

use crate::adverts::Advert;
use crate::anhembi;
use crate::avenue;
use crate::dressing::{self, Shelf, Trim};
use crate::geo::{
    Buckets, P2, Rect, Region, add, cross, dist, dot, draw, hash, inside, lerp, mul, project,
    right, sub, unit,
};
use crate::ground::{KERB_M, Partition, sidewalk_width};
use crate::landmarks::{self, Landmark};
use crate::madalena;
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::osm::{Area, Osm};
use crate::poly::{self, Shapes};
use crate::streets::{Edge, Network};
use crate::style::Style;
use crate::terrain::Terrain;
use crate::trades::{self, Hint, Markets, Sells, Stock, Vacancy, Zone};
use crate::typology::{Built, Lot, Quarters, Typology};
use crate::typology_dress;
use crate::yards::Owner;

/// Low bits of the `g` channel of facades and roofs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// One of `landmarks`, with walls of its own.
    Landmark = 8,
    /// Only for the shader: one of the typologies, eight to each of these, the
    /// first three bits of the seed.
    TypeA = 9,
    TypeB = 10,
    TypeC = 11,
}

/// Height of the street-level band, where shop fronts go.
pub const GROUND_FLOOR_M: f64 = 4.0;
/// Bits of `g` over the kind: the wall faces a street; it is a shop front; one
/// that lives by night. A shop front has in `b` the cell of its name, or the
/// index of its brand when it has that bit (`dc_world::Shops`).
pub const BRAND: u8 = 16;
pub const FRONT: u8 = 32;
pub const SHOP: u8 = 64;
pub const NIGHT_LIFE: u8 = 128;
/// Cosine of the turn that still counts as the same wall.
const SAME_WALL: f64 = 0.93;
/// Shop fronts are this far apart in u, so a shader can count them.
const SHOP_U_M: f64 = 200.0;
/// A front with more ground than this over its sill is a plain wall.
const BURIED_M: f64 = 1.5;
const PARAPET_M: f64 = 0.9;
const LOW_PARAPET_M: f64 = 0.5;
/// Tallest parapet of a shop of one storey, whose sign needs the wall.
const SHOP_PARAPET_M: f64 = 1.3;
/// Over the pavement, what the front of a shop takes with its sign. In a house
/// the windows above start lower.
const FRONT_M: f64 = 3.95;
const HOUSE_FRONT_M: f64 = 3.75;
/// The front room of a house, with windows on either side.
const ROOM_M: f64 = 4.2;
/// Share of the houses by the sidewalk with a shop, at a corner and elsewhere.
const HOUSE_SHOPS: [f64; 2] = [0.35, 0.07];
/// Someone who stands this near a junction is at the corner.
const CORNER_M: f64 = 22.0;
/// How far a mall may be from the walls that look at it.
const MALL_M: f64 = 12.0;
/// A museum this far above the street has a square below it.
const RAISED_M: f64 = 4.0;
const CEILING_LIGHTS_EVERY_M: f64 = 13.0;
/// Walls keep this far from the kerb.
const CLEAR_M: f64 = 0.7;

/// Heights that the survey lacks, by the place in the map, m.
const HEIGHTS: [(i64, f64); 2] = [
    // Centro Empresarial Nações Unidas: Torre Oeste and Torre Leste.
    (202_502_646, 120.0),
    (202_502_647, 120.0),
];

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
                // A monument is none by its tags.
                t.get("building")
                    .or_else(|| Landmark::of(area.id).map(|_| "yes"))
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
            if (nothing.contains(&value) && Landmark::of(area.id).is_none())
                || t.is("location", "underground")
                || (t.layer() < 0 && !t.has("height"))
                || t.is("parking", "underground")
                || landmarks::is_repeated(area.id)
                || anhembi::is_drawn(area.id)
            {
                return None;
            }
            let landmark = Landmark::of(area.id);
            let base = t
                .metres("min_height")
                .filter(|_| landmark.is_none())
                .or_else(|| t.number("building:min_level").map(|l| l * 3.1))
                .unwrap_or(0.0)
                .clamp(0.0, 150.0);
            let top = landmark
                .and_then(Landmark::height)
                .or_else(|| HEIGHTS.iter().find(|h| h.0 == area.id).map(|h| h.1))
                .or_else(|| t.metres("height"))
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

/// The door of a bar that opens at night.
#[derive(Debug, Clone, Copy)]
pub struct NightFront {
    /// On the wall, at the middle of the opening.
    pub middle: P2,
    pub outward: P2,
    pub along: P2,
    pub width: f64,
    pub sill: f64,
    /// Of its neon.
    pub color: u8,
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
    pub landmark: Option<Landmark>,
    /// Which sort of ordinary building, or one of the five ways of its kind.
    pub built: Option<Built>,
    /// Of a building that the map tells in parts.
    pub part: bool,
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
    pub shops: Shops,
    index: Buckets,
    /// By the seed of the body.
    hints: BTreeMap<u64, Hint>,
    /// Of each body, what its open fronts sell, in their order. Empty until
    /// `stock`.
    stock: Vec<Vec<Sells>>,
    /// The foot of every open front, and where they are.
    doors: Vec<[P2; 2]>,
    doors_near: Buckets,
    adverts: Vec<Vec<Advert>>,
    /// `trades::trading` of every street, in the order of `Network::edges`.
    trading: Vec<f64>,
}

/// The walls of a body with the shops along them.
pub struct Storefronts {
    pub sides: Vec<Side>,
    pub fronts: Vec<Vec<Front>>,
    /// Of the walls above the roof.
    pub parapet: f64,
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

/// The class of a street for who opens a shop there: people walk in from
/// everywhere to the ones known for what they sell.
fn walked(net: &Network, trading: &[f64], i: usize) -> StreetClass {
    let class = net.edges[i].class;
    if trading[i] > 0.0 {
        class.min(StreetClass::Tertiary)
    } else {
        class
    }
}

fn setting(net: &Network, avenue: &[usize], trading: &[f64], p: P2) -> Setting {
    let mut best = (f64::MAX, None);
    for i in net.near(p, 45.0) {
        let e = &net.edges[i];
        let d = e.nearest(p).1;
        if d < best.0 && !e.bridge {
            best = (d, Some(walked(net, trading, i)));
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

/// The grey that comes out neutral of `paint`, which has few steps of blue.
pub const CONCRETE: u8 = 0b1011_0110;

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
        _ => return CONCRETE,
    };
    let level = |v: u8, steps: u32| (u32::from(v) * steps + 127) / 255;
    (level(r, 7) << 5 | level(g, 7) << 2 | level(b, 3)) as u8
}

/// What stands there, its height, and whether the tags say so.
/// What everything random about a building comes from. One the map says is of
/// glass gets a number that `Style::family` reads as a wall of glass.
fn seed_of(area: &Area, kind: Kind) -> u64 {
    let id = area.id as u64;
    if kind != Kind::Office || !area.tags.is("building:material", "glass") {
        return id;
    }
    let glass = |k: &u64| matches!(hash(id ^ k << 48) as u8 % 5, 0 | 2);
    (0..64).find(glass).map_or(id, |k| id ^ k << 48)
}

fn classify(t: &Tagged<'_>, area: f64, seed: u64, place: &Setting) -> (Kind, f64, bool) {
    let tags = &t.area.tags;
    if let (Some(_), Some(top)) = (Landmark::of(t.area.id), t.top) {
        return (Kind::Landmark, top, true);
    }
    let busy = place.street.is_some_and(|c| c <= StreetClass::Tertiary);
    let value = tags
        .get("building")
        .or_else(|| tags.get("building:part"))
        .unwrap_or("yes");
    let known = match value {
        // A water or fuel tank has no window.
        _ if tags.is_any("man_made", &["storage_tank", "silo"]) => Some(Kind::Painted),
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
            // The last three are never what a tag says.
            Some(
                Kind::Public
                | Kind::Gallery
                | Kind::Landmark
                | Kind::TypeA
                | Kind::TypeB
                | Kind::TypeC,
            ) => 3.0 + (luck * 3.0).floor(),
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
        shops: &Shops,
    ) -> Self {
        let avenue: Vec<usize> = (0..net.edges.len())
            .filter(|i| net.edges[*i].name == "Avenida Paulista")
            .collect();
        let trading: Vec<f64> = net
            .edges
            .iter()
            .map(|e| trades::trading(shops, &e.name))
            .collect();
        let mut rough: Vec<Rough> = tagged
            .par_iter()
            .filter_map(|t| {
                let bounds = Rect::around(t.area.rings.iter().flatten());
                let middle = lerp(bounds.min, bounds.max, 0.5);
                if !region.holds(middle, 0.0) {
                    return None;
                }
                let shapes = poly::from_rings(&t.area.rings);
                let area = poly::area(&shapes);
                if area < if t.part { 0.3 } else { 7.0 } {
                    return None;
                }
                let place = setting(net, &avenue, &trading, middle);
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
        let outlines: Vec<_> = rough
            .iter()
            .map(|r| (r.tagged.area.id, r.shapes.clone()))
            .collect();
        let mut double = doubles(&outlines).into_iter();
        rough.retain(|_| !double.next().unwrap_or(false));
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
                let cell = Region::one(BlockId { x: id.0, z: id.1 }).rect().grown(2.0);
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
        let annexes: Vec<Body> = bodies
            .iter()
            .flat_map(|b| landmarks::annexes(b, net))
            .collect();
        bodies.extend(annexes);
        let mut index = Buckets::default();
        for (i, b) in bodies.iter().enumerate() {
            index.insert(i, &b.bounds);
        }
        let hints = tagged.iter().filter_map(|t| {
            let hint = Hint::of(&t.area.tags)?;
            Some((t.area.id as u64, hint))
        });
        Self {
            bodies,
            tally,
            shops: shops.clone(),
            index,
            hints: hints.collect(),
            stock: Vec::new(),
            doors: Vec::new(),
            doors_near: Buckets::default(),
            adverts: Vec::new(),
            trading,
        }
    }

    /// Gives every ordinary building one of the typologies of its neighbourhood.
    /// `real` takes a point to the real city, where the quarters are.
    pub fn settle(&mut self, quarters: &Quarters, net: &Network, real: impl Fn(P2) -> P2) {
        /// Neighbours nearer than this should not be alike.
        const BESIDE_M: f64 = 14.0;
        let lots: Vec<Option<Lot>> = (0..self.bodies.len())
            .into_par_iter()
            .map(|i| self.lot(i, net))
            .collect();
        for (i, lot) in lots.iter().enumerate() {
            let Some(lot) = lot else { continue };
            let bounds = self.bodies[i].bounds;
            let around = self.index.query(&bounds.grown(BESIDE_M));
            let beside = |t: Typology| {
                let alike = |j: &&usize| self.bodies[**j].built.is_some_and(|b| b.typology == t);
                around.iter().filter(alike).count()
            };
            self.bodies[i].built = quarters.build(real(bounds.middle()), lot, beside);
        }
    }

    /// How many there are of each, and of the plain ones among those that could
    /// have been of some.
    pub fn typologies(&self) -> BTreeMap<&'static str, usize> {
        let mut out = BTreeMap::new();
        for b in self.bodies.iter().filter(|b| b.landmark.is_none()) {
            let id = b.built.map_or("plain", |built| built.typology.id());
            *out.entry(id).or_default() += 1;
        }
        out
    }

    /// What a building offers to a typology. Landmarks, the parts of a building
    /// and what hangs in the air stay as they are.
    fn lot(&self, i: usize, net: &Network) -> Option<Lot> {
        let b = &self.bodies[i];
        if b.landmark.is_some() || b.part || b.floating {
            return None;
        }
        let sides = self.sides(i, net);
        let front = sides.iter().filter(|s| s.front);
        let widest = front.max_by(|a, b| dist(a.p, a.q).total_cmp(&dist(b.p, b.q)));
        let facing = widest.map(|s| s.outward);
        let boxed = b.frame().zip(facing).map(|(c, facing)| {
            let long = sub(c[1], c[0]);
            let turned = dot(unit(long), facing).abs() > 0.7;
            if turned {
                dist(c[1], c[2])
            } else {
                dist(c[0], c[1])
            }
        });
        Some(Lot {
            seed: b.seed,
            kind: b.kind,
            floors: b.floors,
            boxed,
            facing: facing.unwrap_or_default(),
        })
    }

    /// Rents out every open front, in the order of the bodies: what is around
    /// decides what comes next. Everything that draws a shop reads it from here.
    pub fn stock(
        &mut self,
        net: &Network,
        terrain: &Terrain,
        markets: &Markets,
        stock: &mut Stock,
    ) {
        let found: Vec<Storefronts> = (0..self.bodies.len())
            .into_par_iter()
            .map(|i| self.fronts_of(i, net, terrain))
            .collect();
        let mut taken: Vec<Vec<Sells>> = Vec::with_capacity(found.len());
        for (body, Storefronts { sides, fronts, .. }) in self.bodies.iter().zip(&found) {
            let open = || {
                let pairs = sides.iter().zip(fronts);
                pairs.flat_map(|(s, f)| f.iter().filter(|f| f.open).map(move |f| (s, f)))
            };
            let width = |(s, f): (&Side, &Front)| f.width(s);
            let widest = open().map(width).fold(0.0, f64::max);
            let mut hint = self.hints.get(&body.seed).copied();
            let mut mine = Vec::new();
            for (k, (side, front)) in open().enumerate() {
                let zone = side
                    .shop
                    .filter(|_| body.landmark.is_none())
                    .map_or(markets.shopping(), |before| before.zone(markets));
                let [a, b] = front.foot(side);
                let at = lerp(a, b, 0.5);
                let width = dist(a, b);
                let known = width > widest - 0.01 && !front.night;
                mine.push(stock.rent(&Vacancy {
                    at,
                    width,
                    seed: hash(body.seed ^ (k as u64 + 1) << 40),
                    night: front.night,
                    corner: net.at_corner(at, CORNER_M),
                    home: body.kind == Kind::House,
                    zone,
                    hint: if known { hint.take() } else { None },
                }));
                let door = [a, b];
                self.doors_near
                    .insert(self.doors.len(), &Rect::around(&door));
                self.doors.push(door);
            }
            taken.push(mine);
        }
        self.stock = taken;
    }

    /// Panels on roofs and blind walls. The walls behind them lose their windows.
    pub fn advertise(&mut self, adverts: Vec<Vec<Advert>>) {
        self.adverts = adverts;
    }

    fn adverts_of(&self, i: usize) -> &[Advert] {
        self.adverts.get(i).map_or(&[], Vec::as_slice)
    }

    /// How far the door of a shop is, right ahead of someone on the sidewalk.
    pub fn door_ahead(&self, p: P2, way: P2) -> Option<f64> {
        const REACH_M: f64 = 9.5;
        /// Room beside the door.
        const BESIDE_M: f64 = 1.2;
        self.doors_near
            .near(p, REACH_M)
            .into_iter()
            .filter_map(|i| {
                let [a, b] = self.doors[i];
                let along = unit(sub(b, a));
                let across = right(along);
                let (s, ahead) = (dot(sub(p, a), along), dot(sub(a, p), across));
                // A front may stand at an angle to the street.
                let (faces, away) = (dot(across, way), ahead.abs());
                let faces = faces.abs() > 0.6 && ahead * faces > 0.0;
                let before = s > -BESIDE_M && s < dist(a, b) + BESIDE_M;
                (faces && before && away < REACH_M).then_some(away)
            })
            .min_by(f64::total_cmp)
    }

    /// Top of the tallest roof over a point, but for one building.
    pub fn roof_at(&self, p: P2, but: usize) -> f64 {
        self.index
            .near(p, 0.0)
            .into_iter()
            .filter(|i| *i != but)
            .map(|i| &self.bodies[i])
            .filter(|b| b.bounds.contains(p) && inside(p, &b.rings))
            .map(|b| b.top)
            .fold(f64::MIN, f64::max)
    }

    /// The building closest to a point, looking one way.
    pub fn ahead(&self, p: P2, way: P2, reach: f64) -> Option<Owner> {
        let mut best: Option<(f64, usize, P2)> = None;
        for i in self.index.near(p, reach) {
            let b = &self.bodies[i];
            if b.floating || b.kind == Kind::Painted {
                continue;
            }
            for (a, c) in b.walls() {
                let (t, d) = project(p, a, c);
                let to = sub(lerp(a, c, t), p);
                if d < best.map_or(reach, |x| x.0) && dot(to, way) > 0.2 * d {
                    best = Some((d, i, to));
                }
            }
        }
        best.map(|(away, body, to)| Owner {
            body,
            away,
            ahead: dot(unit(to), way) > 0.86,
        })
    }

    /// The first wall in a direction, and the height of its top.
    pub fn wall_towards(&self, p: P2, way: P2, reach: f64) -> Option<(P2, f64)> {
        let end = add(p, mul(way, reach));
        let mut best: Option<(f64, f64)> = None;
        for i in self.index.near(lerp(p, end, 0.5), reach / 2.0) {
            let b = &self.bodies[i];
            if b.floating {
                continue;
            }
            for (a, c) in b.walls() {
                let (along, toward) = (sub(c, a), sub(a, p));
                let turn = cross(way, along);
                if turn.abs() < 1e-9 {
                    continue;
                }
                let (s, t) = (cross(toward, along) / turn, cross(toward, way) / turn);
                if s > 0.0 && s < best.map_or(reach, |x| x.0) && (0.0..=1.0).contains(&t) {
                    best = Some((s, b.top));
                }
            }
        }
        best.map(|(s, top)| (add(p, mul(way, s)), top))
    }

    /// Whether a point is inside a building that stands on the ground, with a
    /// margin around it.
    /// Adds what does not come from the map.
    pub fn add(&mut self, bodies: Vec<Body>) {
        for body in bodies {
            self.index.insert(self.bodies.len(), &body.bounds);
            self.bodies.push(body);
        }
    }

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

    /// What the bars shed on the sidewalk: place, height and colour.
    pub fn neon_lights(&self, net: &Network, terrain: &Terrain) -> Vec<(P2, f64, u8)> {
        const OUT_M: f64 = 0.8;
        const UP_M: f64 = 2.8;
        self.night_fronts(net, terrain)
            .into_iter()
            .map(|f| {
                let p = add(f.middle, mul(f.outward, OUT_M));
                (p, f.sill + UP_M, f.color)
            })
            .collect()
    }

    /// The bars, as seen from the street.
    pub fn night_fronts(&self, net: &Network, terrain: &Terrain) -> Vec<NightFront> {
        let mut out = Vec::new();
        for (i, b) in self.bodies.iter().enumerate() {
            let found = self.fronts_of(i, net, terrain);
            let mut shops = 0;
            for (side, fronts) in found.sides.iter().zip(&found.fronts) {
                for front in fronts.iter().filter(|f| f.open) {
                    // Counted as in `faces`, and as the shader does.
                    shops += 1;
                    if front.night {
                        let middle = (front.share[0] + front.share[1]) / 2.0;
                        out.push(NightFront {
                            middle: lerp(side.p, side.q, middle),
                            outward: side.outward,
                            along: unit(sub(side.q, side.p)),
                            width: front.width(side),
                            sill: front.sill,
                            color: crate::style::neon(shops, b.style().seed),
                        });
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

    /// Whether something stands so close in front of a wall that nobody would
    /// open a window there.
    fn faces_neighbour(&self, own: usize, p: P2, q: P2, outward: P2) -> bool {
        let ahead = add(lerp(p, q, 0.5), mul(outward, 1.3));
        self.index.near(ahead, 0.0).into_iter().any(|i| {
            let o = &self.bodies[i];
            // A lower one leaves the windows above it.
            let covers = o.top - o.street > 0.7 * (self.bodies[own].top - self.bodies[own].street);
            i != own && !o.floating && covers && inside(ahead, &o.rings)
        })
    }

    /// The walls of a body that can be seen, in order around it. Walls that go
    /// on in nearly the same direction share their bays, which are as wide as it
    /// takes to end at the corners.
    pub fn sides(&self, i: usize, net: &Network) -> Vec<Side> {
        let b = &self.bodies[i];
        let mut out = Vec::new();
        for ring in &b.rings {
            let n = ring.len();
            let edge = |k: usize| (ring[k % n], ring[(k + 1) % n]);
            let heading = |k: usize| unit(sub(edge(k).1, edge(k).0));
            let corner = |k: usize| dot(heading(k + n - 1), heading(k)) < SAME_WALL;
            let start = (0..n).find(|k| corner(*k)).unwrap_or(0);
            let mut around = 0.0;
            let mut k = 0;
            while k < n {
                let mut end = k + 1;
                while end < n && !corner(start + end) {
                    end += 1;
                }
                let run = (k..end).map(|j| edge(start + j));
                let length: f64 = run.clone().map(|(p, q)| dist(p, q)).sum();
                let bay = b.bay_for(length);
                let mut along = 0.0;
                for (p, q) in run {
                    let length = dist(p, q);
                    let span = [along, along + length];
                    along += length;
                    let outward = mul(right(unit(sub(q, p))), -1.0);
                    if length < 0.02 || self.hidden(i, p, q, outward) {
                        continue;
                    }
                    let middle = lerp(p, q, 0.5);
                    let paints = |luck| {
                        b.landmark.is_none() && madalena::is_painted(net, luck, middle, outward)
                    };
                    let art = !b.floating && paints(Some(b.seed));
                    // Elsewhere the shops stay open below the painting.
                    let shop = b
                        .shop_front(net, &self.trading, middle, outward, length)
                        .filter(|_| !art || !paints(None));
                    let front = !b.floating
                        && (!art || shop.is_some())
                        && b.faces_street(net, middle, outward);
                    let papered = |a: &Advert| a.wall == Some(out.len());
                    let blind = b.landmark.is_none()
                        && (b.floating
                            || art
                            || self.adverts_of(i).iter().any(papered)
                            || !front && b.floors <= 3 && b.kind == Kind::Shop
                            || self.faces_neighbour(i, p, q, outward));
                    let bay = bay.filter(|_| !blind);
                    out.push(Side {
                        p,
                        q,
                        outward,
                        u: match bay {
                            Some(bay) => span.map(|s| s / bay),
                            None => span.map(|s| around + s),
                        },
                        bay,
                        front,
                        shop,
                        night: if front {
                            night_share(net, lerp(p, q, 0.5), outward)
                        } else {
                            0.0
                        },
                    });
                }
                around += length;
                k = end;
            }
        }
        out
    }

    /// The only place where shops are counted: near, far and by night, a front
    /// is the same one with the same name.
    pub fn fronts_of(&self, i: usize, net: &Network, terrain: &Terrain) -> Storefronts {
        let b = &self.bodies[i];
        let sides = self.sides(i, net);
        let mut fronts: Vec<Vec<Front>> = sides.iter().map(|s| b.fronts(s, terrain)).collect();
        let sills = fronts.iter().flatten().filter(|f| f.open).map(|f| f.sill);
        let parapet = b.parapet(sills.fold(f64::MIN, f64::max));
        let top = b.top + parapet;
        let mut stock = self.stock.get(i).into_iter().flatten();
        for front in fronts.iter_mut().flatten() {
            front.lintel = front.lintel.min(top);
            front.open &= front.lintel >= front.sill + 2.2;
            if front.open {
                front.sells = stock.next().copied().unwrap_or_default();
            }
        }
        Storefronts {
            sides,
            fronts,
            parapet,
        }
    }

    pub fn emit(&self, i: usize, net: &Network, terrain: &Terrain, block: &mut BlockBuilder) {
        let b = &self.bodies[i];
        if let Some(landmark) = b.landmark {
            self.emit_landmark(i, landmark, net, terrain, true, block);
            return;
        }
        let hip = b.hip();
        let eaves = b.top;
        let Storefronts {
            sides,
            fronts,
            parapet,
        } = self.fronts_of(i, net, terrain);
        b.faces(&sides, &fronts, eaves + parapet, &mut |t| {
            block.draw(Surface::Facade, t)
        });
        let place = dressing::Place {
            houses: self,
            body: b,
            sides: &sides,
            fronts: &fronts,
            net,
            parapet,
            free_roof: self.adverts_of(i).is_empty(),
        };
        dressing::dress(&place, block);
        for advert in self.adverts_of(i) {
            advert.emit(true, block);
        }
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
            hip.emit(eaves, b, block);
        } else {
            b.slab(b.top, 1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
        }
        if b.kind == Kind::Gallery {
            landmarks::dress_museum(b, net, &self.shops, block);
        }
        if b.floating {
            b.slab(b.foot, -1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
        }
    }

    fn emit_landmark(
        &self,
        i: usize,
        landmark: Landmark,
        net: &Network,
        terrain: &Terrain,
        near: bool,
        block: &mut BlockBuilder,
    ) {
        let b = &self.bodies[i];
        if landmarks::stand(landmark, b, terrain, (&self.shops, near), block) {
            return;
        }
        let top = b.top + landmark.parapet();
        let Storefronts { sides, fronts, .. } = self.fronts_of(i, net, terrain);
        // A kiosk is all trim, and solid like the walls of the yards.
        let solid = if landmark.is_kiosk() {
            Surface::Concrete
        } else {
            Surface::Facade
        };
        if landmark.is_walled() {
            b.faces(&sides, &fronts, top, &mut |t| {
                block.draw(Surface::Facade, t)
            });
        }
        if landmark.is_walled() || landmark.is_lidded() {
            b.slab(b.top, 1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
        }
        if near {
            for (side, fronts) in sides.iter().zip(&fronts) {
                dressing::trade_marks(self, b, side, fronts, net, block);
            }
        }
        for side in &sides {
            if near {
                for t in b.wall(side, [0.0, 1.0], [b.foot, top]).triangles() {
                    block.collide(solid, t);
                }
            }
            if landmark.parapet() > 0.0 {
                let mut inner = b.wall(side, [0.0, 1.0], [b.top, top]);
                inner.normal = mul(side.outward, -1.0);
                for t in inner.triangles() {
                    block.draw(Surface::Roof, t);
                }
            }
        }
        landmarks::dress(
            landmark,
            b,
            &sides,
            (net, terrain),
            (&self.shops, near),
            block,
        );
        if near && landmark == Landmark::GlassTower {
            dressing::rooftop(b, b.style(), block);
        }
    }

    /// A box-like stand-in for blocks seen from afar. Shops keep the exact
    /// walls of the full block, so their lit signs are the same ones.
    pub fn emit_far(&self, i: usize, net: &Network, terrain: &Terrain, block: &mut BlockBuilder) {
        let b = &self.bodies[i];
        let area = poly::shape_area(&b.shape);
        if let Some(landmark) = b.landmark {
            if landmark.is_kiosk() {
                return;
            }
            self.emit_landmark(i, landmark, net, terrain, false, block);
            return;
        }
        let adverts = self.adverts_of(i);
        for advert in adverts {
            advert.emit(false, block);
        }
        let small = b.top - b.street < 6.5 && area < 220.0 || area < 25.0;
        // A panel needs the roof it stands on.
        if small && adverts.is_empty() {
            return;
        }
        let found = self.fronts_of(i, net, terrain);
        if !adverts.is_empty() || found.sides.iter().any(|s| s.shop.is_some()) {
            let top = b.top + found.parapet;
            b.faces(&found.sides, &found.fronts, top, &mut |t| {
                block.draw(Surface::Facade, t)
            });
            b.slab(b.top, 1.0, b.flat_data(), &mut |t| {
                block.draw(Surface::Roof, t)
            });
            if adverts.is_empty() {
                typology_dress::skyline(b, block);
            }
            return;
        }
        let tolerance = if b.top - b.street > 25.0 { 1.0 } else { 1.8 };
        let ring = poly::simplify_ring(&b.shape[0], tolerance);
        let ring: Vec<P2> = ring.iter().map(|p| poly::p2(*p)).collect();
        if ring.len() < 3 {
            return;
        }
        for k in 0..ring.len() {
            let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
            let outward = mul(right(unit(sub(q, p))), -1.0);
            let length = dist(p, q);
            if !self.hidden(i, p, q, outward) {
                let bay = b
                    .bay_for(length)
                    .filter(|_| !b.floating && !self.faces_neighbour(i, p, q, outward));
                let side = Side {
                    p,
                    q,
                    outward,
                    u: [0.0, length / bay.unwrap_or(1.0)],
                    bay,
                    front: b.faces_street(net, lerp(p, q, 0.5), outward),
                    shop: None,
                    night: 0.0,
                };
                for t in b.wall(&side, [0.0, 1.0], [b.foot, b.top]).triangles() {
                    block.draw(Surface::Facade, t);
                }
            }
        }
        let far = Body {
            shape: poly::piece(&ring),
            ..b.clone()
        };
        far.slab(b.top, 1.0, b.flat_data(), &mut |t| {
            block.draw(Surface::Roof, t)
        });
        typology_dress::skyline(b, block);
    }
}

/// Streets that fill up when it gets dark, and the share of their shops that
/// open then. Only on the way down to the centre: past the avenue they close at
/// seven, as everybody else.
const NIGHT_STREETS: [(&str, f64); 3] = [
    (AUGUSTA, 0.75),
    ("Rua Frei Caneca", 0.3),
    ("Rua Bela Cintra", 0.15),
];
pub const AUGUSTA: &str = "Rua Augusta";

/// Whether people drink on this sidewalk till dawn.
pub fn is_nightlife(net: &Network, e: &Edge) -> bool {
    madalena::is_nightlife(e) || e.name == AUGUSTA && !avenue::beyond(net, e.at(e.length() / 2.0).0)
}

fn night_share(net: &Network, middle: P2, outward: P2) -> f64 {
    let ahead = add(middle, mul(outward, 2.0));
    let nearest = net
        .near(ahead, 18.0)
        .into_iter()
        .map(|i| &net.edges[i])
        .min_by(|a, b| a.nearest(ahead).1.total_cmp(&b.nearest(ahead).1));
    nearest.map_or(0.0, |e| {
        let vila = madalena::NIGHT_STREETS.iter();
        if let Some((_, share)) = vila.into_iter().find(|(name, _)| *name == e.name) {
            return *share;
        }
        let street = NIGHT_STREETS.iter().find(|(name, _)| *name == e.name);
        street
            .filter(|_| !avenue::beyond(net, ahead))
            .map_or(0.0, |(_, share)| *share)
    })
}

/// What a wall looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Before {
    /// Of `Network::edges`.
    Edge(usize),
    /// Of `Network::malls`.
    Mall(usize),
}

impl Before {
    pub fn zone(self, markets: &Markets) -> Zone {
        match self {
            Self::Edge(i) => markets.edges[i],
            Self::Mall(i) => markets.malls[i],
        }
    }
}

/// The nearest street that a wall looks at, no further than `reach` from its
/// sidewalk, or the mall. `middle` is on the wall.
pub fn looks_at(net: &Network, middle: P2, outward: P2, reach: f64) -> Option<Before> {
    let ahead = add(middle, mul(outward, 2.0));
    let towards = |p: P2| dot(unit(sub(p, middle)), outward) > 0.6;
    let streets = net.near(ahead, reach + 10.0).into_iter().filter_map(|i| {
        let e = &net.edges[i];
        let (s, d) = e.nearest(ahead);
        let (p, _, half) = e.at(s);
        let away = d - half - sidewalk_width(e);
        // The way into a garage is not what a shop opens to.
        let back = if e.class == StreetClass::Service {
            6.0
        } else {
            0.0
        };
        (!e.bridge && away < reach && towards(p)).then_some((Before::Edge(i), away + back))
    });
    let mall = net
        .mall_near(ahead, MALL_M)
        .filter(|(_, p, _)| towards(*p))
        .map(|(i, _, d)| (Before::Mall(i), d));
    streets
        .chain(mall)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|b| b.0)
}

/// One visible wall of a building.
pub struct Side {
    pub p: P2,
    pub q: P2,
    pub outward: P2,
    /// Bays from the corner where the wall begins. Without windows, metres along
    /// the outline.
    pub u: [f64; 2],
    /// Width of a bay of windows; `None` on a blind wall.
    pub bay: Option<f64>,
    /// Looks at a street.
    pub front: bool,
    /// Has shops at street level, and what they open to.
    pub shop: Option<Before>,
    /// Share of those that live by night.
    night: f64,
}

/// One shop: its share of the side, the height of its pavement and of the wall
/// above it.
pub struct Front {
    pub share: [f64; 2],
    pub sill: f64,
    pub lintel: f64,
    /// Otherwise the ground covers it.
    pub open: bool,
    /// A bar, or whatever else opens when the others close.
    pub night: bool,
    pub sells: Sells,
}

impl Front {
    /// Its two ends on the wall.
    pub fn foot(&self, side: &Side) -> [P2; 2] {
        self.share.map(|t| lerp(side.p, side.q, t))
    }

    pub fn width(&self, side: &Side) -> f64 {
        dist(side.p, side.q) * (self.share[1] - self.share[0])
    }
}

/// The outlines found in pictures from above have numbers from here on, far past
/// those of OpenStreetMap.
const FROM_ABOVE: i64 = 1_000_000_000_000;

/// Which of these outlines, each with its number, are of a building that is there
/// already. The map of a neighbouring area may bring outlines from pictures where
/// this one has the building itself.
fn doubles(outlines: &[(i64, Shapes)]) -> Vec<bool> {
    /// Of the outline, the share that lies on the building.
    const SAME: f64 = 0.2;
    let mut mapped = Buckets::default();
    for (i, (id, shapes)) in outlines.iter().enumerate() {
        if *id < FROM_ABOVE {
            mapped.insert(i, &bounds_of(shapes));
        }
    }
    outlines
        .par_iter()
        .map(|(id, shapes)| {
            if *id < FROM_ABOVE {
                return false;
            }
            let known: Shapes = mapped
                .query(&bounds_of(shapes))
                .into_iter()
                .flat_map(|j| outlines[j].1.iter().cloned())
                .collect();
            let on_it = poly::intersect(shapes, &poly::union(&known));
            poly::area(&on_it) > SAME * poly::area(shapes)
        })
        .collect()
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
                let mall = net.mall_near(p, 14.0).map_or(f64::MAX, |m| m.2);
                let d = net
                    .near(p, 14.0)
                    .into_iter()
                    .filter(|i| !net.edges[*i].bridge)
                    .map(|i| net.edges[i].nearest(p).1)
                    .fold(mall, f64::min);
                if d < nearest.0 {
                    nearest = (d, h);
                }
            }
        }
    }
    let street = nearest.1 + KERB_M;
    let floating = r.tagged.base >= 1.0;
    // Whole floors, so that no window is cut by the roof.
    let height = r.top - r.tagged.base;
    let storey = if r.kind == Kind::House { 2.9 } else { 3.1 };
    let whole = !floating
        && !matches!(
            r.kind,
            Kind::Painted | Kind::Gallery | Kind::Industrial | Kind::Landmark
        );
    let (floors, height) = if !whole {
        ((height / 3.1).round().max(1.0), height)
    } else if height >= 11.9 && r.kind != Kind::House {
        let above = ((height - GROUND_FLOOR_M) / storey).round().max(3.0);
        (above + 1.0, GROUND_FLOOR_M + above * storey)
    } else {
        let floors = (height / storey).round().max(1.0);
        let floors = if r.kind == Kind::House {
            floors
        } else {
            floors.min(3.0)
        };
        (floors, floors * storey)
    };
    let floors = floors.min(255.0) as u8;
    // Dug into a hillside, a house still shows a floor on the high side.
    let top = (street + r.tagged.base + height).max(high + KERB_M + 2.4);
    Body {
        seed: seed_of(r.tagged.area, r.kind),
        paint: paint(r.tagged.area.tags.get("building:colour")),
        shape,
        rings,
        bounds,
        kind: r.kind,
        landmark: Landmark::of(r.tagged.area.id),
        built: None,
        part: r.tagged.part,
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

/// Sloped faces over a nearly rectangular house, with eaves all around.
struct Hip {
    /// The first side is a long one.
    corners: [P2; 4],
    rise: f64,
    /// Two slopes between gables instead of four.
    gabled: bool,
}

/// How far the eaves stand out.
const EAVES_M: f64 = 0.42;
const FASCIA_M: f64 = 0.14;

impl Hip {
    /// The boards that climb the two slopes of a gable.
    fn barge(
        &self,
        [a, b]: &[P2; 2],
        outward: P2,
        [low, peak]: [f64; 2],
        color: [u8; 4],
        block: &mut BlockBuilder,
    ) {
        const TALL_M: f64 = 0.2;
        let ridge = lerp(*a, *b, 0.5);
        for ends in [[(*a, low), (ridge, peak)], [(ridge, peak), (*b, low)]] {
            let corner = |k: usize, down: f64| Vertex {
                at: [ends[k].0[0], ends[k].1 - down, ends[k].0[1]],
                normal: [outward[0], 0.0, outward[1]],
                uv: [dist(*a, ends[k].0), ends[k].1 - down - low],
                color,
            };
            let board = [
                corner(0, TALL_M),
                corner(1, TALL_M),
                corner(1, 0.0),
                corner(0, 0.0),
            ];
            for t in quad(board) {
                block.draw(Surface::Trim, t);
            }
        }
    }

    fn emit(&self, top: f64, body: &Body, block: &mut BlockBuilder) {
        let c = &self.corners;
        let (long, short) = (sub(c[1], c[0]), sub(c[2], c[1]));
        let (d, w) = (unit(long), unit(short));
        let half = crate::geo::len(short) / 2.0;
        let pitch = self.rise / half;
        // The rim hangs a little lower than the top of the walls.
        let rim_y = top - pitch * EAVES_M;
        let grow = |p: P2, i: f64, j: f64| add(p, add(mul(d, i * EAVES_M), mul(w, j * EAVES_M)));
        let rim = [
            grow(c[0], -1.0, -1.0),
            grow(c[1], 1.0, -1.0),
            grow(c[2], 1.0, 1.0),
            grow(c[3], -1.0, 1.0),
        ];
        let (m0, m1) = (lerp(rim[3], rim[0], 0.5), lerp(rim[1], rim[2], 0.5));
        let run = dist(m0, m1);
        let inset = if self.gabled {
            0.0
        } else {
            ((half + EAVES_M) / run).min(0.49)
        };
        let ridge = [lerp(m0, m1, inset), lerp(m0, m1, 1.0 - inset)];
        let peak = top + self.rise;
        let mut color = body.flat_data();
        color[3] = 1;
        let mut face = |points: &[(P2, f64)]| {
            let (a, b) = (points[0].0, points[1].0);
            let eave = unit(sub(b, a));
            let outward = mul(right(eave), -1.0);
            let run = dot(sub(points[2].0, a), outward).abs();
            let climb = peak - rim_y;
            let l = run.hypot(climb).max(1e-6);
            let normal = [outward[0] * climb / l, run / l, outward[1] * climb / l];
            let v: Vec<Vertex> = points
                .iter()
                .map(|(p, y)| Vertex {
                    at: [p[0], *y, p[1]],
                    normal,
                    // Along the eaves and up the slope, for the rows of tiles.
                    uv: [
                        dot(sub(*p, a), eave),
                        (dot(sub(a, *p), outward)).hypot(y - rim_y),
                    ],
                    color,
                })
                .collect();
            for k in 1..v.len() - 1 {
                block.draw(Surface::Roof, [v[0], v[k], v[k + 1]]);
            }
        };
        let [r0, r1] = ridge;
        face(&[(rim[0], rim_y), (rim[1], rim_y), (r1, peak), (r0, peak)]);
        face(&[(rim[2], rim_y), (rim[3], rim_y), (r0, peak), (r1, peak)]);
        if !self.gabled {
            face(&[(rim[1], rim_y), (rim[2], rim_y), (r1, peak)]);
            face(&[(rim[3], rim_y), (rim[0], rim_y), (r0, peak)]);
        }
        let style = body.style();
        let white = dressing::paint(style.seed, Trim::Moulding, 0, style.kind);
        for k in 0..4 {
            let (a, b) = (rim[k], rim[(k + 1) % 4]);
            let outward = mul(right(unit(sub(b, a))), -1.0);
            let shelf = Shelf {
                a,
                b,
                outward,
                out: [-EAVES_M, 0.0],
                y: [rim_y - FASCIA_M, rim_y],
                v0: body.street,
            };
            if self.gabled && k % 2 == 1 {
                self.barge(&[a, b], outward, [rim_y, peak], white, block);
                continue;
            }
            shelf.emit(
                block,
                Surface::Trim,
                dressing::FRONT | dressing::BOTTOM,
                white,
            );
        }
        if self.gabled {
            let color = dressing::paint(style.seed, Trim::Wall, 0, style.kind);
            for (a, b, k) in [(c[1], c[2], 1.0), (c[3], c[0], -1.0)] {
                let normal = [d[0] * k, 0.0, d[1] * k];
                let corner = |p: P2, y: f64, u: f64| Vertex {
                    at: [p[0], y, p[1]],
                    normal,
                    uv: [u, y - body.street],
                    color,
                };
                block.draw(
                    Surface::Trim,
                    [
                        corner(a, top, 0.0),
                        corner(b, top, 2.0 * half),
                        corner(lerp(a, b, 0.5), peak, half),
                    ],
                );
            }
        }
    }
}

impl Body {
    /// What the shader needs to know, in the vertex colour.
    pub fn data(&self, bay: Option<f64>, front: bool) -> [u8; 4] {
        let Style { seed, kind, .. } = self.style();
        let eighths = |m: f64| (m * 8.0).round().clamp(0.0, 255.0) as u8;
        let width =
            |bay: Option<f64>| bay.map_or(0, |b| (b * 32.0).round().clamp(1.0, 255.0) as u8);
        if let Some(landmark) = self.landmark {
            // Which one, and its height in half metres.
            let tall = self.top + landmark.parapet() - self.street;
            return [
                landmark as u8,
                self.kind as u8 | if front { FRONT } else { 0 },
                (tall * 2.0).round().clamp(0.0, 255.0) as u8,
                width(bay),
            ];
        }
        match self.kind {
            Kind::Painted => [self.paint, self.kind as u8, self.floors, 0],
            // Where the box begins and how tall it is; its slabs get a heading.
            Kind::Gallery => [
                seed,
                self.kind as u8,
                eighths(self.foot - self.street),
                eighths(self.top - self.foot),
            ],
            _ => [
                seed,
                kind as u8 | if front { FRONT } else { 0 },
                self.floors,
                width(bay),
            ],
        }
    }

    pub fn longest_side(&self) -> P2 {
        let ring = &self.rings[0];
        let sides = (0..ring.len()).map(|k| sub(ring[(k + 1) % ring.len()], ring[k]));
        let longest = sides.max_by(|a, b| dot(*a, *a).total_cmp(&dot(*b, *b)));
        unit(longest.unwrap_or([1.0, 0.0]))
    }

    /// As `data`, for the faces that lie flat.
    pub fn flat_data(&self) -> [u8; 4] {
        let mut out = self.data(None, false);
        if self.kind != Kind::Painted {
            let [x, z] = self.longest_side();
            let turn = z.atan2(x).rem_euclid(std::f64::consts::PI) / std::f64::consts::PI;
            out[2] = (turn * 255.0).round() as u8;
            out[3] = 0;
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
            color: self.data(side.bay, side.front),
        }
    }

    /// Of the walls above the roof, given the highest pavement before its shops.
    fn parapet(&self, sill: f64) -> f64 {
        if let Some(landmark) = self.landmark {
            landmark.parapet()
        } else if self.floating || self.pitched() || self.kind == Kind::Painted {
            0.0
        } else if let Some(tall) = self.built.and_then(Built::parapet) {
            tall
        } else if self.floors > 3 {
            PARAPET_M
        } else {
            (sill + FRONT_M - self.top).clamp(LOW_PARAPET_M, SHOP_PARAPET_M)
        }
    }

    /// Where a side is cut into fronts, as shares of its length, and whether
    /// each piece is a shop.
    fn split(&self, side: &Side) -> Vec<([f64; 2], bool)> {
        let length = dist(side.p, side.q);
        if self.kind != Kind::House {
            let wide = 4.2 + 3.3 * draw(self.seed, 5);
            let n = (length / wide).round().max(1.0);
            let share = |k: usize| [k as f64 / n, (k as f64 + 1.0) / n];
            return (0..n as usize).map(|k| (share(k), true)).collect();
        }
        // One room in the middle, which takes whole windows with it: around one
        // of them, or in the place of two.
        let [u0, u1] = side.u;
        let bay = side.bay.unwrap_or(1.0);
        let columns = [u0.ceil(), u1.floor()];
        let middle = (u0 + u1) / 2.0;
        let two = columns[1] - columns[0] >= 2.0 && draw(self.seed, 7) < 0.4;
        let [mut a, mut b] = if side.bay.is_none() {
            [-0.5, 0.5].map(|k| middle + k * ROOM_M.min(length))
        } else if two {
            let first = (middle - 1.0).round().clamp(columns[0], columns[1] - 2.0);
            [first, first + 2.0]
        } else {
            let column = middle.floor().min(columns[1] - 1.0).max(columns[0]) + 0.5;
            [-0.5, 0.5].map(|k| (column + k * ROOM_M / bay).clamp(u0, u1))
        };
        // No slivers of wall at the ends.
        if (a - u0) * bay < 0.5 {
            a = u0;
        }
        if (u1 - b) * bay < 0.5 {
            b = u1;
        }
        let share = |u: f64| (u - u0) / (u1 - u0);
        let pieces = [([0.0, share(a)], false), ([share(a), share(b)], true)];
        let rest = [([share(b), 1.0], false)];
        let whole = |(share, _): &([f64; 2], bool)| share[1] - share[0] > 1e-6;
        pieces.into_iter().chain(rest).filter(whole).collect()
    }

    /// The shops along a side. Each front starts at the pavement before it,
    /// whatever the slope of the street, and none where the ground covers it.
    /// `Buildings::fronts_of` cuts them at the top of the wall.
    fn fronts(&self, side: &Side, terrain: &Terrain) -> Vec<Front> {
        if side.shop.is_none() {
            return Vec::new();
        }
        let floor = |t: f64| {
            let p = add(lerp(side.p, side.q, t), mul(side.outward, 0.1));
            terrain.height(p) + KERB_M
        };
        let tall = if self.kind == Kind::House {
            HOUSE_FRONT_M
        } else {
            GROUND_FLOOR_M
        };
        self.split(side)
            .into_iter()
            .enumerate()
            .map(|(k, (share, shop))| {
                let sill = floor((share[0] + share[1]) / 2.0);
                let buried = share.iter().any(|t| floor(*t) > sill + BURIED_M);
                Front {
                    share,
                    sill,
                    lintel: sill + tall,
                    open: shop && !buried,
                    night: draw(self.seed, 300 + k as u64) < side.night,
                    sells: Sells::default(),
                }
            })
            .collect()
    }

    /// Draws the sides up to `top`, each shop front as a quad of its own.
    fn faces(
        &self,
        sides: &[Side],
        fronts: &[Vec<Front>],
        top: f64,
        draw: &mut dyn FnMut([Vertex; 3]),
    ) {
        let mut put = |wall: Wall| wall.triangles().into_iter().for_each(&mut *draw);
        let mut shops = 0u32;
        for (side, fronts) in sides.iter().zip(fronts) {
            if fronts.is_empty() {
                put(self.wall(side, [0.0, 1.0], [self.foot, top]));
            }
            for front in fronts {
                if !front.open {
                    put(self.wall(side, front.share, [self.foot, top]));
                    continue;
                }
                let width = front.width(side);
                let start = SHOP_U_M * f64::from(shops);
                shops += 1;
                let mut color = self.data(None, true);
                color[1] |= if front.night { SHOP | NIGHT_LIFE } else { SHOP };
                if matches!(front.sells, Sells::Brand(_)) {
                    color[1] |= BRAND;
                }
                color[2] = front.sells.byte();
                color[3] = (width * 16.0).round().clamp(1.0, 255.0) as u8;
                put(Wall {
                    u: [start, start + width],
                    v0: [front.sill; 2],
                    color,
                    ..self.wall(side, front.share, [self.foot, front.lintel])
                });
                if front.lintel < top {
                    put(self.wall(side, front.share, [front.lintel, top]));
                }
            }
        }
    }

    fn walls(&self) -> impl Iterator<Item = (P2, P2)> + '_ {
        self.rings
            .iter()
            .flat_map(|r| (0..r.len()).map(|k| (r[k], r[(k + 1) % r.len()])))
    }

    pub fn style(&self) -> Style {
        if let Some(built) = self.built {
            return Style {
                kind: built.typology.code(),
                seed: built.seed(),
                built: self.built,
            };
        }
        Style {
            kind: self.kind,
            seed: self.landmark.map_or(hash(self.seed) as u8, |l| l as u8),
            built: None,
        }
    }

    /// Height of the first floor with windows above the street.
    pub fn first_floor(&self) -> f64 {
        if self.floors > 3 && self.kind != Kind::House {
            GROUND_FLOOR_M
        } else {
            0.0
        }
    }

    /// Bays that fill a wall of this length, if it has room for a window.
    pub fn bay_for(&self, length: f64) -> Option<f64> {
        let glazed = !matches!(self.kind, Kind::Painted | Kind::Gallery);
        let aim = self.landmark.map_or(self.style().bay(), Landmark::bay);
        let n = (length / aim).round().max(1.0);
        Some(length / n).filter(|bay| glazed && length >= 1.6 && *bay < 7.9)
    }

    pub fn pitched(&self) -> bool {
        self.hip().is_some()
    }

    /// The tiled roof of a house whose plan is close to a rectangle.
    fn hip(&self) -> Option<Hip> {
        let style = self.style();
        let (tiled, gabled) = match self.built {
            Some(built) => (built.tiles().is_some(), built.tiles() == Some(true)),
            None => (
                self.kind == Kind::House && style.family() != 4,
                style.family() == 2,
            ),
        };
        if !tiled || self.floating || self.floors > 3 {
            return None;
        }
        let mut corners = self.frame()?;
        let mut short = dist(corners[1], corners[2]);
        let inwards = self.built.filter(|b| b.ridge_inwards());
        if let Some(built) = inwards {
            // The gable looks at the street.
            if dot(unit(sub(corners[1], corners[0])), built.facing).abs() < 0.7 {
                corners.rotate_left(1);
                short = dist(corners[1], corners[2]);
            }
        }
        if !(3.0..16.0).contains(&short) {
            return None;
        }
        Some(Hip {
            corners,
            rise: short * if inwards.is_some() { 0.33 } else { 0.24 },
            gabled,
        })
    }

    /// The box round a plan that nearly fills it, from one end of a long side.
    pub fn frame(&self) -> Option<[P2; 4]> {
        if self.rings.len() != 1 {
            return None;
        }
        let along = self.longest_side();
        let axes = [along, right(along)];
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &self.rings[0] {
            for k in 0..2 {
                low[k] = low[k].min(dot(*p, axes[k]));
                high[k] = high[k].max(dot(*p, axes[k]));
            }
        }
        let size = [high[0] - low[0], high[1] - low[1]];
        let fill = poly::shape_area(&self.shape) / (size[0] * size[1]).max(0.01);
        if fill < 0.86 {
            return None;
        }
        let at = |s: f64, t: f64| add(mul(axes[0], s), mul(axes[1], t));
        let ring = [
            at(low[0], low[1]),
            at(high[0], low[1]),
            at(high[0], high[1]),
            at(low[0], high[1]),
        ];
        // Start on a long side.
        let turned = size[0] < size[1];
        Some(std::array::from_fn(|k| ring[(k + usize::from(turned)) % 4]))
    }

    /// Two slopes of tiles between gables, over four corners whose first side
    /// goes along the ridge.
    pub fn gable_over(&self, corners: [P2; 4], pitch: f64, block: &mut BlockBuilder) {
        let hip = Hip {
            corners,
            rise: dist(corners[1], corners[2]) * pitch,
            gabled: true,
        };
        hip.emit(self.top, self, block);
    }

    pub fn slab(&self, y: f64, up: f64, color: [u8; 4], emit: &mut dyn FnMut([Vertex; 3])) {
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

    /// Whether a wall can be seen from the street before it.
    fn faces_street(&self, net: &Network, middle: P2, outward: P2) -> bool {
        const REACH_M: f64 = 20.0;
        let ahead = add(middle, mul(outward, 2.0));
        let mall = net.mall_near(ahead, MALL_M);
        if mall.is_some_and(|(_, p, _)| dot(unit(sub(p, middle)), outward) > 0.6) {
            return true;
        }
        net.near(ahead, REACH_M + 10.0).into_iter().any(|i| {
            let e = &net.edges[i];
            let (s, d) = e.nearest(ahead);
            let (p, _, half) = e.at(s);
            !e.bridge
                && d < half + sidewalk_width(e) + REACH_M
                && dot(unit(sub(p, middle)), outward) > 0.6
        })
    }

    /// What the shops along a wall open to, if it has any.
    fn shop_front(
        &self,
        net: &Network,
        trading: &[f64],
        middle: P2,
        outward: P2,
        length: f64,
    ) -> Option<Before> {
        // Where everything is for sale, sheds and garages have shops too.
        const SURE: f64 = 0.9;
        const SET_BACK_M: f64 = 9.0;
        let shops = matches!(
            self.kind,
            Kind::Shop | Kind::Apartments | Kind::Office | Kind::House | Kind::Industrial
        ) || self.landmark.is_some_and(Landmark::has_shops);
        let house = self.kind == Kind::House;
        if self.floating || !shops || length < if house { 3.5 } else { 2.5 } {
            return None;
        }
        // Tall enough for the sign below the windows, and by the sidewalk.
        if house && self.floors < 2 {
            return None;
        }
        let sells = |before: &Before| match before {
            Before::Edge(i) => trading[*i],
            Before::Mall(_) => 0.0,
        };
        let before = looks_at(net, middle, outward, if house { 0.6 } else { 4.0 })
            .or_else(|| looks_at(net, middle, outward, SET_BACK_M).filter(|b| sells(b) > SURE))?;
        let sells = sells(&before);
        let class = match before {
            Before::Edge(i) => walked(net, trading, i),
            // People pass all day.
            Before::Mall(_) => StreetClass::Tertiary,
        };
        let open = match self.kind {
            Kind::Shop | Kind::Landmark => true,
            Kind::Industrial => sells > SURE,
            Kind::Office => class <= StreetClass::Tertiary,
            Kind::House => {
                let share = HOUSE_SHOPS[usize::from(!net.at_corner(middle, CORNER_M))];
                let lived_in = matches!(class, StreetClass::Tertiary | StreetClass::Residential);
                let augusta = matches!(before, Before::Edge(i) if net.edges[i].name == AUGUSTA);
                (lived_in || augusta) && draw(self.seed, 6) < share.max(sells * 0.8)
            }
            _ => class <= StreetClass::Tertiary && draw(self.seed, 2) < sells.max(0.55),
        };
        open.then_some(before)
    }
}

#[cfg(test)]
mod tests {
    use super::{FROM_ABOVE, doubles};
    use crate::poly;

    #[test]
    fn an_outline_from_a_picture_gives_way_to_the_building_of_the_map() {
        let house = |x: f64| {
            let corners = [[x, 0.0], [x + 10.0, 0.0], [x + 10.0, 10.0], [x, 10.0]];
            vec![poly::piece(&corners)]
        };
        let outlines = [
            (7, house(0.0)),
            (FROM_ABOVE + 1, house(3.0)),
            // Only touches it, and two of the same sort may meet.
            (FROM_ABOVE + 2, house(9.5)),
            (FROM_ABOVE + 3, house(40.0)),
            (8, house(1.0)),
        ];
        assert_eq!(doubles(&outlines), [false, true, false, false, false]);
    }
}
