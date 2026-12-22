//! What stands on the wide sidewalks and is too heavy for a car to move:
//! newsstands and the stairs down to the metro. They come before the trees and
//! the lamps, which make room for them.

use dc_world::StreetClass;

use crate::buildings::{Body, Buildings, Kind};
use crate::decks::Decks;
use crate::geo::{P2, Projection, add, dist, draw, inside, lerp, mul, right};
use crate::ground::{KERB_M, Partition};
use crate::landmarks::Landmark;
use crate::markings::Plan;
use crate::paving::CycleLanes;
use crate::poly;
use crate::props::{in_crossing, stations};
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// Where people buy papers, metres of street between two and the share of the
/// places that have one.
const STANDS: [(&str, f64, f64); 2] = [
    ("Avenida Paulista", 130.0, 0.62),
    ("Rua Augusta", 170.0, 0.4),
];
const STAND_M: [f64; 2] = [5.0, 2.3];
/// Stations along the avenue, which the map only has as areas below the ground:
/// Consolação, Trianon-Masp and Brigadeiro.
const METRO: [[f64; 2]; 3] = [
    [-23.5573, -46.6605],
    [-23.5636, -46.6537],
    [-23.5687, -46.6479],
];
const METRO_STREET: &str = "Avenida Paulista";
const METRO_M: [f64; 2] = [8.4, 3.0];
/// From the kerb to the near side, and free pavement on the far one.
const SETBACK_M: f64 = 0.9;
const PASSAGE_M: f64 = 1.7;

struct Ground<'a> {
    parts: &'a [Partition],
    region: crate::geo::Region,
    houses: &'a Buildings,
    lanes: &'a CycleLanes,
    decks: &'a Decks,
    plan: &'a Plan,
    terrain: &'a Terrain,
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
                part.pavement
                    .iter()
                    .any(|shape| inside(p, &poly::to_rings(shape)))
            })
    }

    /// A box beside the kerb at `s`, if the pavement has room for it and for
    /// whoever walks past.
    fn fit(&self, i: usize, e: &Edge, s: f64, side: f64, size: [f64; 2]) -> Option<[P2; 4]> {
        let (p, d, half) = e.at(s);
        let out = mul(right(d), side);
        let at = |along: f64, away: f64| add(p, add(mul(d, along), mul(out, half + away)));
        let (a, b) = (size[0] / 2.0, SETBACK_M + size[1]);
        if s < e.trim[0] + a + 4.0
            || s > e.length() - e.trim[1] - a - 4.0
            || in_crossing(self.plan, i, s, a + 2.0)
        {
            return None;
        }
        let clear = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|k| {
            [SETBACK_M - 0.4, SETBACK_M + size[1] / 2.0, b, b + PASSAGE_M]
                .iter()
                .all(|away| {
                    let q = at(k * a, *away);
                    self.on_pavement(q)
                        && !self.houses.blocked(q, 0.5)
                        && !self.decks.covers(q, 1.0)
                        && self.lanes.distance(q) > 2.0
                })
        });
        clear.then(|| [at(-a, SETBACK_M), at(a, SETBACK_M), at(a, b), at(-a, b)])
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
    pub plan: &'a Plan,
    pub parts: &'a [Partition],
    pub region: crate::geo::Region,
    pub houses: &'a Buildings,
    pub decks: &'a Decks,
    pub lanes: &'a CycleLanes,
    pub terrain: &'a Terrain,
    pub projection: Projection,
}

pub fn place(scene: &Scene) -> Vec<Body> {
    let ground = Ground {
        parts: scene.parts,
        region: scene.region,
        houses: scene.houses,
        lanes: scene.lanes,
        decks: scene.decks,
        plan: scene.plan,
        terrain: scene.terrain,
    };
    let map = scene.region.rect().grown(-12.0);
    let mut out: Vec<Body> = Vec::new();
    let near = |out: &[Body], p: P2, reach: f64| {
        out.iter()
            .any(|b| dist(lerp(b.bounds.min, b.bounds.max, 0.5), p) < reach)
    };
    let old = |b: &&Body| b.landmark.is_some_and(Landmark::is_mansion);
    let mansions: Vec<Body> = scene.houses.bodies.iter().filter(old).cloned().collect();
    let edges = || {
        scene
            .net
            .edges
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.bridge && !e.link && e.class != StreetClass::Service)
    };
    for [lat, lon] in METRO {
        let station = scene.projection.to_world(lat, lon);
        // The closest places on both sides, away from one another.
        let mut spots: Vec<(f64, usize, f64, f64)> = Vec::new();
        for (i, e) in edges().filter(|(_, e)| e.name == METRO_STREET) {
            let mut s = 0.0;
            while s < e.length() {
                let away = dist(e.at(s).0, station);
                if away < 170.0 {
                    spots.extend([1.0, -1.0].map(|side| (away, i, s, side)));
                }
                s += 3.0;
            }
        }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut found = 0;
        for (_, i, s, side) in spots {
            let Some(corners) = ground.fit(i, &scene.net.edges[i], s, side, METRO_M) else {
                continue;
            };
            let middle = lerp(corners[0], corners[2], 0.5);
            if found < 4 && map.contains(middle) && !near(&out, middle, 34.0) {
                out.push(ground.body(&corners, Landmark::MetroStairs, found));
                found += 1;
            }
        }
    }
    for (street, every, share) in STANDS {
        for (i, e) in edges().filter(|(_, e)| e.name == street) {
            for (n, side) in [1.0, -1.0].into_iter().enumerate() {
                for (k, s) in stations(e, every, 6.0).into_iter().enumerate() {
                    let seed = (e.way as u64) ^ ((i as u64) << 34) ^ ((k * 2 + n) as u64) << 50;
                    if draw(seed, 81) > share {
                        continue;
                    }
                    let first = (draw(seed, 82) - 0.5) * 30.0;
                    let spot = [0.0, 7.0, -7.0, 14.0, -14.0, 21.0, -21.0]
                        .iter()
                        .find_map(|shift| ground.fit(i, e, s + first + shift, side, STAND_M));
                    let Some(corners) = spot else { continue };
                    let middle = lerp(corners[0], corners[2], 0.5);
                    // Nothing hides the mansions from the street.
                    let view = near(&mansions, middle, 48.0);
                    if map.contains(middle) && !view && !near(&out, middle, 22.0) {
                        out.push(ground.body(&corners, Landmark::Newsstand, seed));
                    }
                }
            }
        }
    }
    out
}
