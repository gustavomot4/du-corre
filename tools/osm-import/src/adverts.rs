//! The big outdoors of São Paulo before the law of 2007: panels on the roofs of
//! low buildings and on the blind walls of tall ones, where a driver sees them. The
//! bars of the Rua Augusta have pictures painted from side to side of those walls.

use rayon::prelude::*;

use dc_world::{StreetClass, Surface};

use crate::buildings::{Before, Body, Buildings, Kind, Side, is_nightlife, looks_at};
use crate::dressing::{self, BACK, BOTTOM, ENDS, FRONT, Shelf, TOP, Trim};
use crate::geo::{P2, add, dist, dot, draw, hash, inside, lerp, mul, sub, unit};
use crate::mesh::BlockBuilder;
use crate::streets::Network;
use crate::terrain::Terrain;
use crate::trades::{Markets, Stock, Zone};

/// Width and height, always four to one, the largest first.
const SIZES: [[f64; 2]; 3] = [[16.0, 4.0], [12.0, 3.0], [8.0, 2.0]];
/// Between two panels: along the avenues and streets of shops, and elsewhere.
const APART_M: [f64; 2] = [80.0, 260.0];
/// Share of the good places that have one.
const TAKEN: [f64; 2] = [0.85, 0.2];
/// From the roof next door to the foot of a panel, and its highest foot.
const OVER_ROOF_M: f64 = 1.5;
const HIGHEST_M: f64 = 26.0;
/// Eyes of a driver, and how far away a panel is worth its place.
const EYES_M: f64 = 1.4;
const SEEN_M: [f64; 2] = [18.0, 80.0];
const STEEL: u8 = 0;

/// The widest wall that is painted, the least height of a picture, how much taller
/// than wide it may be, and the least between two, m.
const PAINTED_M: f64 = 20.0;
const PAINTED_TALL_M: f64 = 8.5;
const PAINTED_RISE: f64 = 2.4;
const PAINTED_APART_M: f64 = 90.0;

/// A panel in its place, with what it shows.
#[derive(Debug, Clone)]
pub struct Advert {
    /// Of `Shops::brands`, or the number of a picture.
    pub brand: u8,
    /// Paint on the wall and not a panel.
    painted: bool,
    /// The lower corners, from left to right as it is read.
    pub ends: [P2; 2],
    pub outward: P2,
    /// Front and back, from the line between the ends.
    out: [f64; 2],
    pub y: [f64; 2],
    /// The roof its posts stand on.
    roof: Option<f64>,
    /// The side of the building it covers, in the order of `Buildings::sides`.
    pub wall: Option<usize>,
}

impl Advert {
    fn middle(&self) -> P2 {
        lerp(self.ends[0], self.ends[1], 0.5)
    }

    pub fn emit(&self, near: bool, block: &mut BlockBuilder) {
        let steel = dressing::paint(0, Trim::Metal, STEEL, Kind::Shop);
        let [a, b] = self.ends;
        let shelf = |a, b, out, y: [f64; 2]| Shelf {
            a,
            b,
            outward: self.outward,
            out,
            y,
            v0: y[0],
        };
        let face = mul(self.outward, self.out[1]);
        if self.painted {
            let ends = [add(a, face), add(b, face)];
            dressing::gable(block, ends, self.y, self.brand);
            return;
        }
        dressing::advert(
            block,
            [add(a, face), add(b, face)],
            self.y,
            self.brand,
            false,
        );
        let box_faces = BACK | ENDS | TOP | BOTTOM;
        shelf(a, b, self.out, self.y).emit(block, Surface::Trim, box_faces, steel);
        let Some(roof) = self.roof.filter(|_| near) else {
            return;
        };
        // Posts behind it, each with a leg that leans on the roof.
        for t in [0.08, 0.36, 0.64, 0.92] {
            let foot = lerp(a, b, t);
            let along = mul(unit(sub(b, a)), 0.06);
            let post = shelf(
                sub(foot, along),
                add(foot, along),
                [self.out[0] - 0.14, self.out[0]],
                [roof, self.y[1] - 0.2],
            );
            post.emit(block, Surface::Trim, FRONT | BACK | ENDS, steel);
        }
        let rail = [self.out[0] - 0.12, self.out[0]];
        let y = [self.y[0] - 0.12, self.y[0]];
        shelf(a, b, rail, y).emit(block, Surface::Trim, FRONT | BACK | BOTTOM, steel);
    }
}

struct Place {
    body: usize,
    panel: Advert,
    zone: Zone,
    busy: bool,
    luck: f64,
    /// Places along one street from where drivers see it.
    seen: usize,
}

/// What the choice of a place depends on.
pub struct Scene<'a> {
    pub net: &'a Network,
    pub terrain: &'a Terrain,
    pub houses: &'a Buildings,
    pub markets: &'a Markets,
}

/// The panels of each body.
pub fn place(scene: &Scene, stock: &mut Stock) -> Vec<Vec<Advert>> {
    let bodies = &scene.houses.bodies;
    let mut places: Vec<Place> = (0..bodies.len())
        .into_par_iter()
        .flat_map_iter(|i| scene.places(i))
        .collect();
    // Streets full of shops choose first, then the panels seen for longer.
    let last = |p: &Place| p.luck / p.seen as f64;
    places.sort_by(|a, b| {
        b.busy
            .cmp(&a.busy)
            .then(last(a).total_cmp(&last(b)))
            .then(a.body.cmp(&b.body))
    });
    let mut out: Vec<Vec<Advert>> = vec![Vec::new(); bodies.len()];
    let mut spots: Vec<P2> = Vec::new();
    for (i, mut picture) in scene.pictures() {
        let at = picture.middle();
        if out[i].is_empty() && spots.iter().all(|p| dist(*p, at) > PAINTED_APART_M) {
            picture.brand = (spots.len() % usize::from(dressing::GABLES)) as u8;
            spots.push(at);
            out[i].push(picture);
        }
    }
    for mut place in places {
        let rare = usize::from(!place.busy);
        let at = place.panel.middle();
        let near = spots.iter().any(|p| dist(*p, at) < APART_M[rare]);
        // One building, one panel.
        if near || place.luck > TAKEN[rare] || !out[place.body].is_empty() {
            continue;
        }
        let seed = hash(bodies[place.body].seed ^ 0xAD);
        if let Some(brand) = stock.advertise(at, place.zone, seed) {
            place.panel.brand = brand;
            spots.push(at);
            out[place.body].push(place.panel);
        }
    }
    out
}

impl Scene<'_> {
    fn zone(&self, before: Before) -> (Zone, bool) {
        let zone = before.zone(self.markets);
        let busy = match before {
            Before::Edge(i) => zone.themed || self.net.edges[i].class <= StreetClass::Tertiary,
            Before::Mall(_) => true,
        };
        (zone, busy)
    }

    fn places(&self, i: usize) -> Vec<Place> {
        let body = &self.houses.bodies[i];
        let sold = matches!(
            body.kind,
            Kind::Shop | Kind::Apartments | Kind::Office | Kind::Industrial
        );
        if !sold || body.floating || body.landmark.is_some() || body.pitched() {
            return Vec::new();
        }
        let found = self.houses.sides(i, self.net);
        let mut out = Vec::new();
        for (k, side) in found.iter().enumerate() {
            let place = if side.front && body.floors <= 4 {
                self.on_roof(i, body, side)
            } else if !side.front && body.floors > 3 {
                self.on_wall(i, body, k, side)
            } else {
                None
            };
            let Some((panel, before, seen)) = place else {
                continue;
            };
            let (zone, busy) = self.zone(before);
            let luck = draw(body.seed, 800 + k as u64);
            out.push(Place {
                body: i,
                panel,
                zone,
                busy,
                luck,
                seen,
            });
        }
        out
    }

    /// Walls to paint along the bars of the Augusta, those seen for longer first.
    fn pictures(&self) -> Vec<(usize, Advert)> {
        let mut found: Vec<(usize, usize, Advert)> = (0..self.houses.bodies.len())
            .into_par_iter()
            .flat_map_iter(|i| {
                let body = &self.houses.bodies[i];
                let good = body.floors > 3 && !body.floating && body.landmark.is_none();
                let near = |e: &usize| is_nightlife(self.net, &self.net.edges[*e]);
                let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
                if !good || body.pitched() || !self.net.near(middle, SEEN_M[1]).iter().any(near) {
                    return Vec::new();
                }
                let sides = self.houses.sides(i, self.net);
                let walls = sides.iter().enumerate().filter(|(_, side)| !side.front);
                walls
                    .filter_map(|(k, side)| self.to_paint(i, body, k, side))
                    .map(|(picture, seen)| (seen, i, picture))
                    .collect()
            })
            .collect();
        found.sort_by_key(|(seen, i, _)| (std::cmp::Reverse(*seen), *i));
        found.into_iter().map(|(_, i, p)| (i, p)).collect()
    }

    fn to_paint(&self, own: usize, body: &Body, k: usize, side: &Side) -> Option<(Advert, usize)> {
        let wide = (dist(side.p, side.q) - 0.5).min(PAINTED_M);
        if wide < 8.0 {
            return None;
        }
        let along = mul(unit(sub(side.p, side.q)), wide / 2.0);
        let middle = lerp(side.p, side.q, 0.5);
        let ends = [sub(middle, along), add(middle, along)];
        let mut roof = body.street + 3.0;
        for s in 0..=8 {
            let p = lerp(ends[0], ends[1], f64::from(s) / 8.0);
            for out in [0.4, 1.5, 4.0] {
                let q = add(p, mul(side.outward, out));
                roof = roof.max(self.houses.roof_at(q, own));
            }
        }
        let high = body.top - 0.8;
        let low = (roof + 0.6)
            .max(high - wide * PAINTED_RISE)
            .max(high - 60.0);
        if high - low < PAINTED_TALL_M {
            return None;
        }
        let picture = Advert {
            brand: 0,
            painted: true,
            ends,
            outward: side.outward,
            out: [0.0, 0.03],
            y: [low, high],
            roof: None,
            wall: Some(k),
        };
        let (before, seen) = self.seen_from(own, &picture)?;
        let bars = matches!(before, Before::Edge(i) if is_nightlife(self.net, &self.net.edges[i]));
        bars.then_some((picture, seen))
    }

    /// Right behind the parapet, looking over the street.
    fn on_roof(&self, own: usize, body: &Body, side: &Side) -> Option<(Advert, Before, usize)> {
        let length = dist(side.p, side.q);
        let small = usize::from(draw(body.seed, 810) < 0.4);
        // The largest is only for walls.
        let sizes = SIZES[1 + small..].iter();
        let [wide, tall] = *sizes.clone().find(|s| s[0] + 0.4 < length)?;
        let middle = lerp(side.p, side.q, 0.5);
        let before = looks_at(self.net, middle, side.outward, 6.0)?;
        let along = unit(sub(side.p, side.q));
        let end = |k: f64| {
            add(
                middle,
                add(mul(along, k * wide / 2.0), mul(side.outward, -0.45)),
            )
        };
        let ends = [end(-1.0), end(1.0)];
        let deep = mul(side.outward, -1.2);
        let stands = |p: &P2| inside(*p, &body.rings) && inside(add(*p, deep), &body.rings);
        if !ends.iter().all(stands) {
            return None;
        }
        let low = body.top + 1.9;
        let panel = Advert {
            brand: 0,
            painted: false,
            ends,
            outward: side.outward,
            out: [-0.16, 0.0],
            y: [low, low + tall],
            roof: Some(body.top),
            wall: None,
        };
        let (_, seen) = self.seen_from(own, &panel)?;
        Some((panel, before, seen))
    }

    /// On the side of a tall building, over the roofs next to it.
    fn on_wall(
        &self,
        own: usize,
        body: &Body,
        k: usize,
        side: &Side,
    ) -> Option<(Advert, Before, usize)> {
        let length = dist(side.p, side.q);
        let along = unit(sub(side.p, side.q));
        for [wide, tall] in SIZES {
            if wide + 1.0 > length {
                continue;
            }
            let spare = (length - wide) / 2.0 - 0.4;
            for shift in [0.0, -spare, spare] {
                let middle = add(lerp(side.p, side.q, 0.5), mul(along, shift));
                let end = |k: f64| add(middle, mul(along, k * wide / 2.0));
                let ends = [end(-1.0), end(1.0)];
                // The roofs right below it.
                let mut roof = body.street + 4.0;
                for s in 0..=6 {
                    let p = lerp(ends[0], ends[1], f64::from(s) / 6.0);
                    for out in [0.4, 1.5, 4.0] {
                        let q = add(p, mul(side.outward, out));
                        roof = roof.max(self.houses.roof_at(q, own));
                    }
                }
                let low = roof + OVER_ROOF_M + 0.5;
                if low > body.street + HIGHEST_M || low + tall > body.top - 0.6 {
                    continue;
                }
                let panel = Advert {
                    brand: 0,
                    painted: false,
                    ends,
                    outward: side.outward,
                    out: [0.08, 0.3],
                    y: [low, low + tall],
                    roof: None,
                    wall: Some(k),
                };
                if let Some((before, seen)) = self.seen_from(own, &panel) {
                    return Some((panel, before, seen));
                }
            }
        }
        None
    }

    /// The street from where drivers see a panel best, over the roofs in between,
    /// and from how many places along it.
    fn seen_from(&self, own: usize, panel: &Advert) -> Option<(Before, usize)> {
        const EVERY_M: f64 = 12.0;
        const ENOUGH: usize = 3;
        let at = panel.middle();
        let high = (panel.y[0] + panel.y[1]) / 2.0;
        let mut best = None;
        for i in self.net.near(at, SEEN_M[1]) {
            let e = &self.net.edges[i];
            if e.bridge || e.class == StreetClass::Service {
                continue;
            }
            let steps = (e.length() / EVERY_M) as usize;
            let mut seen = 0;
            for s in 0..=steps {
                let eye = e.at(s as f64 * EVERY_M).0;
                let way = sub(eye, at);
                let away = dist(eye, at);
                let square = dot(unit(way), panel.outward);
                if !(SEEN_M[0]..SEEN_M[1]).contains(&away) || square < 0.35 {
                    continue;
                }
                let foot = self.terrain.height(eye) + EYES_M;
                let clear = (1..(away / 3.0) as usize).all(|n| {
                    let t = n as f64 * 3.0 / away;
                    let line = foot + (high - foot) * t;
                    self.houses.roof_at(lerp(eye, at, t), own) < line
                });
                seen += usize::from(clear);
            }
            if seen >= ENOUGH && best.is_none_or(|(_, most)| seen > most) {
                best = Some((Before::Edge(i), seen));
            }
        }
        best
    }
}
