//! What stands on the wide sidewalks and is too heavy for a car to move:
//! newsstands and the stairs down to the metro. They come before the trees and
//! the lamps, which make room for them.

use std::collections::BTreeMap;

use dc_world::StreetClass;

use crate::buildings::{Body, Buildings, Kind};
use crate::decks::Decks;
use crate::geo::{P2, Projection, Rect, add, dist, draw, inside, lerp, mul, right};
use crate::ground::{KERB_M, Partition};
use crate::landmarks::Landmark;
use crate::markings::Plan;
use crate::osm::{Osm, Tags};
use crate::paving::CycleLanes;
use crate::poly;
use crate::props::{in_crossing, stations};
use crate::se_square;
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// Where people buy papers, metres of street between two and the share of the
/// places that have one.
const STANDS: [(&str, f64, f64); 9] = [
    ("Avenida Paulista", 130.0, 0.62),
    ("Rua Augusta", 170.0, 0.4),
    ("Rua da Consolação", 190.0, 0.4),
    ("Avenida Brigadeiro Luís Antônio", 220.0, 0.35),
    ("Avenida Ipiranga", 150.0, 0.5),
    ("Avenida São João", 170.0, 0.45),
    ("Avenida da Liberdade", 160.0, 0.5),
    ("Praça da Sé", 90.0, 0.7),
    ("Praça da República", 90.0, 0.7),
];
/// The big one, the usual one and two that stand on ordinary sidewalks.
const STANDS_M: [Size; 4] = [
    Size::usual([5.0, 2.3]),
    Size::usual([3.6, 2.0]),
    Size {
        box_m: [3.6, 1.45],
        setback: 0.7,
        passage: PASSAGE_M,
    },
    Size {
        box_m: [3.2, 1.2],
        setback: 0.4,
        passage: 1.3,
    },
];
/// Share of the wide places that get the big one.
const BIG: f64 = 0.55;
/// A station the raw data has neither as a place nor by its entrances.
const UNMAPPED: [(&str, f64, f64); 1] = [("Brigadeiro", -23.5687, -46.6479)];
/// An entrance farther than this from every station belongs to none of them.
const STATION_M: f64 = 260.0;
const ENTRANCES: usize = 4;
const ENTRANCES_APART_M: f64 = 34.0;
/// How far from where it really is an entrance may end up.
const ENTRANCE_M: f64 = 60.0;
const METRO: Size = Size::usual([8.4, 3.0]);
/// The board alone, where the stairs do not fit.
const TOTEM: Size = Size {
    box_m: [0.34, 0.26],
    setback: 0.5,
    passage: 1.3,
};
/// From the kerb to the near side, and free pavement on the far one.
const SETBACK_M: f64 = 0.9;
const PASSAGE_M: f64 = 1.7;

/// Room something takes from a pavement, m.
#[derive(Clone, Copy)]
struct Size {
    /// Along the street and away from it.
    box_m: [f64; 2],
    /// From the kerb to its near side.
    setback: f64,
    /// Left for the walkers on its far side.
    passage: f64,
}

impl Size {
    const fn usual(box_m: [f64; 2]) -> Self {
        Self {
            box_m,
            setback: SETBACK_M,
            passage: PASSAGE_M,
        }
    }
}

/// A way down to the metro. Whoever writes names on the boards starts from here.
#[derive(Debug)]
pub struct Entrance {
    pub station: String,
    pub at: P2,
    /// Not only the board.
    pub stairs: bool,
}

/// What was put on the pavements.
#[derive(Default)]
pub struct Kiosks {
    pub bodies: Vec<Body>,
    pub metro: Vec<Entrance>,
    /// Newsstands of each street of the list.
    pub stands: BTreeMap<&'static str, usize>,
}

struct Ground<'a> {
    net: &'a Network,
    parts: &'a [Partition],
    region: crate::geo::Region,
    houses: &'a Buildings,
    lanes: &'a CycleLanes,
    decks: &'a Decks,
    plan: &'a Plan,
    terrain: &'a Terrain,
}

fn holds(rect: &Rect, p: P2) -> bool {
    (0..2).all(|k| p[k] >= rect.min[k] && p[k] <= rect.max[k])
}

impl Ground<'_> {
    fn on_pavement(&self, p: P2) -> bool {
        self.region
            .blocks()
            .zip(self.parts)
            .find(|(id, _)| {
                let (x, z) = id.origin();
                let side = f64::from(dc_world::BLOCK_SIZE_M);
                let (x, z) = (f64::from(x), f64::from(z));
                p[0] >= x && p[0] < x + side && p[1] >= z && p[1] < z + side
            })
            .is_some_and(|(_, part)| {
                part.pavement.iter().any(|shape| {
                    holds(&poly::bounds(shape), p) && inside(p, &poly::to_rings(shape))
                })
            })
    }

    /// A box by the kerb at `s`, if the pavement has room for it and for whoever
    /// walks past.
    fn fit(&self, i: usize, s: f64, side: f64, size: Size) -> Option<[P2; 4]> {
        let Size {
            box_m: [long, deep],
            setback,
            passage,
        } = size;
        let e = &self.net.edges[i];
        let (p, d, half) = e.at(s);
        let out = mul(right(d), side);
        let at = |along: f64, away: f64| add(p, add(mul(d, along), mul(out, half + away)));
        let (a, b) = (long / 2.0, setback + deep);
        if s < e.trim[0] + a + 4.0
            || s > e.length() - e.trim[1] - a - 4.0
            || in_crossing(self.plan, i, s, a + 2.0)
        {
            return None;
        }
        let clear = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|k| {
            [setback - 0.3, setback + deep / 2.0, b, b + passage]
                .iter()
                .all(|away| {
                    let q = at(k * a, *away);
                    self.on_pavement(q)
                        && !se_square::is_esplanade(q)
                        && !self.houses.blocked(q, 0.5)
                        && !self.decks.covers(q, 1.0)
                        && self.lanes.distance(q) > 2.0
                })
        });
        clear.then(|| [at(-a, setback), at(a, setback), at(a, b), at(-a, b)])
    }

    fn body(&self, corners: &[P2; 4], landmark: Landmark, seed: u64) -> Body {
        let shape = poly::piece(corners);
        let heights = corners.map(|p| self.terrain.height(p) + KERB_M);
        let street = heights.into_iter().fold(f64::MIN, f64::max);
        let foot = heights.into_iter().fold(f64::MAX, f64::min) - 0.4;
        Body {
            seed,
            paint: 0,
            rings: poly::to_rings(&shape),
            bounds: poly::bounds(&shape),
            shape,
            kind: Kind::Landmark,
            landmark: Some(landmark),
            built: None,
            part: false,
            floors: 1,
            floating: false,
            foot,
            street,
            top: street + landmark.height().unwrap_or(2.5),
        }
    }
}

pub struct Scene<'a> {
    pub net: &'a Network,
    pub osm: &'a Osm,
    pub plan: &'a Plan,
    pub parts: &'a [Partition],
    pub region: crate::geo::Region,
    pub houses: &'a Buildings,
    pub decks: &'a Decks,
    pub lanes: &'a CycleLanes,
    pub terrain: &'a Terrain,
    pub projection: Projection,
}

/// The first spelling of a name that has several, without the word before it.
fn plain_name(name: &str) -> String {
    let first = name.split(';').next().unwrap_or(name).trim();
    first.strip_prefix("Estação ").unwrap_or(first).to_owned()
}

/// The entrances of the metro by station, those of a station in the order of
/// the map.
fn entrances(osm: &Osm, projection: Projection) -> BTreeMap<String, Vec<P2>> {
    let station = |tags: &Tags| {
        tags.is("railway", "station")
            .then(|| tags.get("name").map(plain_name))
            .flatten()
    };
    let points = osm
        .nodes
        .iter()
        .filter_map(|n| Some((station(&n.tags)?, n.at)));
    let areas = osm.areas.iter().filter_map(|a| {
        let around = Rect::around(a.rings.iter().flatten());
        Some((station(&a.tags)?, lerp(around.min, around.max, 0.5)))
    });
    let known: Vec<(String, P2)> = points.chain(areas).collect();
    let mut out: BTreeMap<String, Vec<P2>> = BTreeMap::new();
    for n in &osm.nodes {
        if !n.tags.is("railway", "subway_entrance") {
            continue;
        }
        let nearest = known
            .iter()
            .map(|(name, at)| (dist(*at, n.at), name))
            .filter(|(d, _)| *d < STATION_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, name)) = nearest {
            out.entry(name.clone()).or_default().push(n.at);
        }
    }
    for (name, lat, lon) in UNMAPPED {
        let at = projection.to_world(lat, lon);
        // Two on each side of the street, as the others along the avenue.
        out.entry(name.to_owned()).or_insert_with(|| vec![at; 4]);
    }
    out
}

struct Builder<'a> {
    scene: &'a Scene<'a>,
    ground: Ground<'a>,
    mansions: Vec<Body>,
    out: Kiosks,
}

fn close(bodies: &[Body], p: P2, reach: f64) -> bool {
    bodies
        .iter()
        .any(|b| dist(lerp(b.bounds.min, b.bounds.max, 0.5), p) < reach)
}

impl<'a> Builder<'a> {
    fn edges(&self) -> impl Iterator<Item = (usize, &'a Edge)> + use<'a> {
        self.scene
            .net
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.bridge && !e.link && e.class != StreetClass::Service)
    }

    /// Everywhere along the streets around `p`, the closest first.
    fn around(&self, p: P2) -> Vec<(usize, f64, f64)> {
        let mut spots: Vec<(f64, usize, f64, f64)> = Vec::new();
        for (i, e) in self.edges() {
            if e.nearest(p).1 > ENTRANCE_M {
                continue;
            }
            let mut s = 0.0;
            while s < e.length() {
                let (q, d, half) = e.at(s);
                for side in [1.0, -1.0] {
                    let q = add(q, mul(right(d), side * (half + SETBACK_M)));
                    let away = dist(q, p);
                    if away < ENTRANCE_M {
                        spots.push((away, i, s, side));
                    }
                }
                s += 3.0;
            }
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        spots.into_iter().map(|(_, i, s, k)| (i, s, k)).collect()
    }

    fn metro(&mut self) {
        for (name, places) in entrances(self.scene.osm, self.scene.projection) {
            let mut found = 0;
            for place in places {
                if found == ENTRANCES || !self.scene.region.holds(place, 0.0) {
                    continue;
                }
                if let Some((corners, landmark)) = self.entrance(place) {
                    let body = self.ground.body(&corners, landmark, found as u64);
                    self.out.bodies.push(body);
                    self.out.metro.push(Entrance {
                        station: name.clone(),
                        at: lerp(corners[0], corners[2], 0.5),
                        stairs: landmark == Landmark::MetroStairs,
                    });
                    found += 1;
                }
            }
        }
    }

    fn entrance(&self, place: P2) -> Option<([P2; 4], Landmark)> {
        let spots = self.around(place);
        let choices = [
            (Landmark::MetroStairs, METRO),
            (Landmark::MetroTotem, TOTEM),
        ];
        choices.into_iter().find_map(|(landmark, size)| {
            spots.iter().find_map(|(i, s, side)| {
                let corners = self.ground.fit(*i, *s, *side, size)?;
                let middle = lerp(corners[0], corners[2], 0.5);
                let free = self.scene.region.holds(middle, 12.0)
                    && !close(&self.out.bodies, middle, ENTRANCES_APART_M);
                free.then_some((corners, landmark))
            })
        })
    }

    fn stands(&mut self) {
        for (street, every, share) in STANDS {
            let mut count = 0;
            for (i, e) in self.edges().filter(|(_, e)| e.name == street) {
                for (n, side) in [1.0, -1.0].into_iter().enumerate() {
                    for (k, s) in stations(e, every, 6.0).into_iter().enumerate() {
                        let seed = (e.way as u64) ^ ((i as u64) << 34) ^ ((k * 2 + n) as u64) << 50;
                        if draw(seed, 81) > share {
                            continue;
                        }
                        if let Some(corners) = self.stand(i, s, side, seed) {
                            let body = self.ground.body(&corners, Landmark::Newsstand, seed);
                            self.out.bodies.push(body);
                            count += 1;
                        }
                    }
                }
            }
            self.out.stands.insert(street, count);
        }
    }

    fn stand(&self, i: usize, s: f64, side: f64, seed: u64) -> Option<[P2; 4]> {
        let first = (draw(seed, 82) - 0.5) * 30.0;
        let sizes = &STANDS_M[usize::from(draw(seed, 85) > BIG)..];
        sizes.iter().find_map(|size| {
            [0.0, 7.0, -7.0, 14.0, -14.0, 21.0, -21.0]
                .iter()
                .find_map(|shift| {
                    let corners = self.ground.fit(i, s + first + shift, side, *size)?;
                    let middle = lerp(corners[0], corners[2], 0.5);
                    // Nothing hides the mansions from the street.
                    let free = self.scene.region.holds(middle, 12.0)
                        && !close(&self.mansions, middle, 48.0)
                        && !close(&self.out.bodies, middle, 22.0);
                    free.then_some(corners)
                })
        })
    }
}

pub fn place(scene: &Scene) -> Kiosks {
    let old = |b: &&Body| b.landmark.is_some_and(Landmark::is_mansion);
    let mut builder = Builder {
        scene,
        ground: Ground {
            net: scene.net,
            parts: scene.parts,
            region: scene.region,
            houses: scene.houses,
            lanes: scene.lanes,
            decks: scene.decks,
            plan: scene.plan,
            terrain: scene.terrain,
        },
        mansions: scene.houses.bodies.iter().filter(old).cloned().collect(),
        out: Kiosks::default(),
    };
    builder.metro();
    builder.stands();
    builder.out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::build::ORIGIN;

    /// Only where the raw data was downloaded: it is not in the repository.
    #[test]
    fn every_street_with_newsstands_is_in_the_city() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../generated/world/raw");
        let folder = std::env::var("DC_RAW").unwrap_or_else(|_| folder.to_owned());
        let files: Vec<String> = ["paulista.osm", "centro.osm"]
            .iter()
            .filter_map(|name| std::fs::read_to_string(format!("{folder}/{name}")).ok())
            .collect();
        if files.len() < 2 {
            return;
        }
        let projection = Projection::new(ORIGIN.0, ORIGIN.1);
        let osm = Osm::join(&files, projection).unwrap();
        for (street, ..) in STANDS {
            let there = osm.ways.iter().any(|w| {
                w.tags.is("name", street)
                    && w.tags.has("highway")
                    && !w
                        .tags
                        .is_any("highway", &["footway", "pedestrian", "steps"])
            });
            assert!(there, "{street}");
        }
    }

    #[test]
    fn a_station_has_one_plain_name() {
        assert_eq!(
            plain_name("Estação AACD-Servidor;AACD – Servidor"),
            "AACD-Servidor"
        );
        assert_eq!(plain_name("Paraíso"), "Paraíso");
    }

    #[test]
    fn an_entrance_goes_to_the_nearest_station() {
        let projection = Projection::new(ORIGIN.0, ORIGIN.1);
        let node = |id: i64, x: f64, tags: &str| {
            let (lat, lon) = projection.to_geographic([x, 0.0]);
            format!(r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}">{tags}</node>"#)
        };
        let station =
            |name: &str| format!(r#"<tag k="railway" v="station"/><tag k="name" v="{name}"/>"#);
        let door = r#"<tag k="railway" v="subway_entrance"/>"#;
        let xml = [
            node(1, 0.0, &station("Antes")),
            node(2, 300.0, &station("Depois")),
            node(3, 200.0, door),
            node(4, 900.0, door),
            r#"<way id="1"><nd ref="1"/><nd ref="2"/></way>"#.to_owned(),
        ];
        let osm = Osm::parse(&format!("<osm>{}</osm>", xml.concat()), projection).unwrap();
        let found = entrances(&osm, projection);
        assert_eq!(found["Depois"].len(), 1);
        assert!(!found.contains_key("Antes"));
        // The one the data does not have keeps its stairs.
        assert_eq!(found["Brigadeiro"].len(), 4);
    }
}
