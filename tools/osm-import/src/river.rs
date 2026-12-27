//! The canal of the Rio Pinheiros: water at its real level, lower than the
//! streets beside it, and the banks of grass that go down to it.
//!
//! The elevation model keeps the surface of wide water flat, so the levels are
//! data: 716 m before the pumps of the Usina de Traição and 720 m after them.

use crate::geo::{Buckets, P2, Rect, inside, project};
use crate::osm::Osm;
use crate::streets::Network;
use crate::terrain::{CELL_M, Terrain};

/// Above the sea, m, on each side of the line across the dam.
const LEVELS_M: [f64; 2] = [716.0, 720.0];
const DAM_Z: f64 = 3738.0;
/// Rivers, not ponds.
const LEAST_M2: f64 = 60_000.0;
/// Flat beyond the edge of the water, so that no wave climbs the grid.
const SHELF_M: f64 = 1.5 * CELL_M;
/// How steep a bank is, and how far it may reach.
const BANK: f64 = 0.55;
const REACH_M: f64 = 40.0;
/// What a street keeps beside its carriageway, m.
const SHOULDER_M: f64 = 3.0;

pub struct River {
    rings: Vec<Vec<P2>>,
    bounds: Rect,
    near: Buckets,
    sides: Vec<[P2; 2]>,
}

impl River {
    pub fn find(osm: &Osm) -> Option<Self> {
        let wide = osm.areas.iter().filter(|a| {
            let t = &a.tags;
            let river = t.is("water", "river") || t.is("waterway", "riverbank");
            let area: f64 = a
                .rings
                .iter()
                .map(|r| crate::geo::area2(r).abs() / 2.0)
                .sum();
            t.is("natural", "water") && river && area > LEAST_M2
        });
        let rings: Vec<Vec<P2>> = wide.flat_map(|a| a.rings.clone()).collect();
        if rings.is_empty() {
            return None;
        }
        let mut near = Buckets::default();
        let mut sides = Vec::new();
        for ring in &rings {
            for i in 0..ring.len() {
                let side = [ring[i], ring[(i + 1) % ring.len()]];
                near.insert(sides.len(), &Rect::around(&side));
                sides.push(side);
            }
        }
        let bounds = Rect::around(rings.iter().flatten());
        Some(Self {
            rings,
            bounds,
            near,
            sides,
        })
    }

    /// Height of the water above `base`, the height of the origin.
    pub fn level(p: P2, base: f64) -> f64 {
        LEVELS_M[usize::from(p[1] > DAM_Z)] - base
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
        let nodes: Vec<(usize, usize)> = terrain.nodes_in(&self.bounds.grown(REACH_M)).collect();
        for (i, j) in nodes {
            let p = terrain.node(i, j);
            let Some(d) = self.away(p) else { continue };
            let level = Self::level(p, base);
            let k = j * terrain.nx + i;
            if d <= SHELF_M {
                terrain.heights[k] = level;
                continue;
            }
            if net.on_carriageway(p, SHOULDER_M, false) {
                continue;
            }
            let bank = level + BANK * (d - SHELF_M);
            terrain.heights[k] = terrain.heights[k].min(bank).max(level + 0.05);
        }
    }
}
