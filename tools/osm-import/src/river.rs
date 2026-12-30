//! The canals of the Rio Pinheiros and of the Tietê: water at its real level,
//! lower than the streets beside it, and the banks that go down to it. Those of
//! the Pinheiros are grass; those of the Tietê are lined with slabs of concrete
//! that stand on a foot of loose stones.
//!
//! The elevation model keeps the surface of wide water flat, so the levels are
//! data: 715 m in the Tietê, 716 m in the Pinheiros up to the pumps of the Usina
//! de Traição and 720 m after them.

use crate::canal::Ask;
use crate::geo::{Buckets, P2, Rect, dist, inside, project};
use crate::osm::Osm;
use crate::poly::{self, Shapes};
use crate::streets::Network;
use crate::terrain::{CELL_M, Terrain};

/// Above the sea, m, on each side of the line across the dam.
const LEVELS_M: [f64; 2] = [716.0, 720.0];
const DAM_Z: f64 = 3738.0;
/// The Tietê, and where the Pinheiros comes down to it over the weir of Retiro.
const TIETE_M: f64 = 715.0;
const WEIR_Z: f64 = -3300.0;
/// Rivers, not ponds.
const LEAST_M2: f64 = 60_000.0;
/// Flat beyond the edge of the water, so that no wave climbs the grid.
const SHELF_M: f64 = 1.5 * CELL_M;
/// How steep a bank is, and how far it may reach.
const BANK: f64 = 0.55;
const REACH_M: f64 = 40.0;
/// The same of a lined bank: the flat foot of loose stones, the slope and where
/// the slabs end, all from the edge of the water. Above them there is grass.
const FOOT_M: f64 = 1.1 * CELL_M;
const LINED_BANK: f64 = 0.85;
const LINING_M: f64 = 13.0;
/// The slabs keep this away from a street, m.
const VERGE_M: f64 = 2.4;
/// What a street keeps beside its carriageway, m.
const SHOULDER_M: f64 = 3.0;

#[derive(Debug, Clone)]
pub struct River {
    rings: Vec<Vec<P2>>,
    bounds: Rect,
    near: Buckets,
    sides: Vec<[P2; 2]>,
    /// How far along its ring each side begins, m.
    along: Vec<f64>,
    /// With slabs of concrete on its banks.
    lined: bool,
}

impl River {
    /// Without what is a canal of its own, by name.
    pub fn find(osm: &Osm, lined: bool, canals: &[Ask]) -> Option<Self> {
        let wide = osm.areas.iter().filter(|a| {
            let t = &a.tags;
            let river = t.is("water", "river") || t.is("waterway", "riverbank");
            let area: f64 = a
                .rings
                .iter()
                .map(|r| crate::geo::area2(r).abs() / 2.0)
                .sum();
            let canal = canals.iter().any(|c| t.is("name", &c.name));
            t.is("natural", "water") && river && !canal && area > LEAST_M2
        });
        let rings: Vec<Vec<P2>> = wide.flat_map(|a| a.rings.clone()).collect();
        if rings.is_empty() {
            return None;
        }
        let mut near = Buckets::default();
        let mut sides = Vec::new();
        let mut along = Vec::new();
        for ring in &rings {
            let mut s = 0.0;
            for i in 0..ring.len() {
                let side = [ring[i], ring[(i + 1) % ring.len()]];
                near.insert(sides.len(), &Rect::around(&side));
                sides.push(side);
                along.push(s);
                s += dist(side[0], side[1]);
            }
        }
        let bounds = Rect::around(rings.iter().flatten());
        Some(Self {
            rings,
            bounds,
            near,
            sides,
            along,
            lined,
        })
    }

    /// Height of the water above `base`, the height of the origin.
    pub fn level(p: P2, base: f64) -> f64 {
        if p[1] < WEIR_Z {
            return TIETE_M - base;
        }
        LEVELS_M[usize::from(p[1] > DAM_Z)] - base
    }

    /// Where a point of the bank is: metres along the edge of the water and away
    /// from it.
    pub fn bank(&self, p: P2) -> P2 {
        let near = self.near.near(p, REACH_M).into_iter();
        near.map(|i| {
            let [a, b] = self.sides[i];
            let (t, away) = project(p, a, b);
            [self.along[i] + t * dist(a, b), away]
        })
        .min_by(|a, b| a[1].total_cmp(&b[1]))
        .unwrap_or_default()
    }

    /// The ground under the slabs, away from the streets of `road`.
    pub fn lining(&self, road: &Shapes) -> Shapes {
        if !self.lined {
            return Shapes::new();
        }
        let water: Shapes = self
            .rings
            .iter()
            .flat_map(|r| poly::from_rings(std::slice::from_ref(r)))
            .collect();
        let water = poly::union(&water);
        let band = poly::subtract(&poly::offset(&water, LINING_M), &water);
        poly::subtract(&band, &poly::offset(road, VERGE_M))
    }

    /// Metres from the water, 0 in it, and none when it is far away.
    pub fn away(&self, p: P2) -> Option<f64> {
        if !self.bounds.grown(REACH_M).contains(p) {
            return None;
        }
        // Even-odd over every ring only says which side; islands are rare.
        if self
            .rings
            .iter()
            .any(|r| inside(p, std::slice::from_ref(r)))
        {
            return Some(0.0);
        }
        let near = self.near.near(p, REACH_M).into_iter();
        near.map(|i| project(p, self.sides[i][0], self.sides[i][1]).1)
            .min_by(f64::total_cmp)
            .filter(|d| *d < REACH_M)
    }

    /// Cuts the canal into the ground. Streets keep theirs.
    pub fn dig(&self, net: &Network, terrain: &mut Terrain, base: f64) {
        let (shelf, slope) = if self.lined {
            (FOOT_M, LINED_BANK)
        } else {
            (SHELF_M, BANK)
        };
        let nodes: Vec<(usize, usize)> = terrain.nodes_in(&self.bounds.grown(REACH_M)).collect();
        for (i, j) in nodes {
            let p = terrain.node(i, j);
            let Some(d) = self.away(p) else { continue };
            let level = Self::level(p, base);
            let k = j * terrain.nx + i;
            // Where the map draws the mouth of a stream below a street, too.
            if net.on_carriageway(p, SHOULDER_M, false) {
                continue;
            }
            if d <= shelf {
                terrain.heights[k] = level;
                continue;
            }
            let bank = level + slope * (d - shelf);
            terrain.heights[k] = terrain.heights[k].min(bank).max(level + 0.05);
        }
    }
}
