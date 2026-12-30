//! The ground of the autodrome: the measured heights of the track and what the
//! elevation model says between them, on the grid of the map.

use dc_world::BlockId;

use super::survey::{Line, Survey};
use crate::field::Field;
use crate::geo::{P2, Rect, cross, inside, sub};
use crate::terrain::{CELL_M, Terrain};

/// The track keeps its shape this far beyond its edge.
const SHOULDER_M: f64 = 3.0;
/// Beyond it the paved run-off is nearly level, as far as the first barrier.
const RUN_OFF_M: f64 = 36.0;
const RUN_OFF_SLOPE: f64 = 0.04;
/// The radar saw roofs, tents and crowns: it is only heard this far from them.
const DEAF_M: f64 = 14.0;
const LAKE_BANK_M: f64 = 1.2;

/// Rings of what hides the ground from the radar, and of the flat places.
struct Known {
    site: Vec<Vec<P2>>,
    covers: Vec<(Rect, Vec<Vec<P2>>)>,
    lakes: Vec<Vec<Vec<P2>>>,
    soft: Vec<(Rect, Vec<Vec<P2>>)>,
    barriers: Vec<[P2; 2]>,
}

impl Known {
    fn new(survey: &Survey) -> Self {
        let rings = |kinds: &[&str]| -> Vec<Vec<P2>> {
            kinds
                .iter()
                .flat_map(|k| survey.of(k))
                .map(|d| d.points.clone())
                .collect()
        };
        Self {
            site: rings(&["site"]),
            covers: rings(&["house", "hall", "tent", "arena", "wood"])
                .into_iter()
                .map(|r| (Rect::around(&r).grown(DEAF_M), vec![r]))
                .collect(),
            lakes: rings(&["lake"]).into_iter().map(|r| vec![r]).collect(),
            soft: rings(&["grass", "marsh", "wood", "scrub"])
                .into_iter()
                .map(|r| (Rect::around(&r), vec![r]))
                .collect(),
            barriers: rings(&["wall", "fence"])
                .iter()
                .flat_map(|r| r.windows(2).map(|w| [w[0], w[1]]))
                .collect(),
        }
    }

    fn covered(&self, p: P2) -> bool {
        self.covers.iter().any(|(near, _)| near.contains(p))
    }

    /// The height of paved ground that a car leaving the track rolls over, between
    /// what the radar says and nearly level.
    fn run_off(&self, track: &Line, p: P2, natural: f64) -> Option<f64> {
        let b = track.beside(p)?;
        let edge = b.lat.signum() * (track.at(b.s).half + SHOULDER_M);
        let beyond = b.lat.abs() - edge.abs();
        let from = track.point(b.s, edge);
        if !(0.0..RUN_OFF_M).contains(&beyond)
            || self
                .soft
                .iter()
                .any(|(r, ring)| r.contains(p) && inside(p, ring))
            || self.barriers.iter().any(|w| crosses([from, p], *w))
        {
            return None;
        }
        let level = on_track(track, b.s, edge);
        let room = RUN_OFF_SLOPE * beyond;
        Some(natural.clamp(level - room, level + room))
    }
}

fn crosses([a, b]: [P2; 2], [c, d]: [P2; 2]) -> bool {
    let side = |o: P2, p: P2, q: P2| cross(sub(p, o), sub(q, o)) > 0.0;
    side(a, b, c) != side(a, b, d) && side(c, d, a) != side(c, d, b)
}

/// The height of the track, flat across but for its bank.
pub fn on_track(track: &Line, s: f64, lat: f64) -> f64 {
    let p = track.at(s);
    p.y - p.bank * lat
}

/// Bends `terrain` inside the autodrome and leaves the rest alone.
pub fn shape(survey: &Survey, terrain: &mut Terrain) {
    let known = Known::new(survey);
    let Some(ring) = known.site.first() else {
        return;
    };
    let area = Rect::around(ring).grown(3.0 * CELL_M);
    let nodes: Vec<(usize, usize)> = terrain.nodes_in(&area).collect();
    let (Some(first), Some(last)) = (nodes.first(), nodes.last()) else {
        return;
    };
    let (nx, nz) = (last.0 - first.0 + 1, last.1 - first.1 + 1);
    let at = |i: usize, j: usize| (first.1 + j) * terrain.nx + first.0 + i;
    let natural: Vec<f64> = (0..nx * nz)
        .map(|k| terrain.heights[at(k % nx, k / nx)])
        .collect();
    let level: Vec<f64> = known
        .lakes
        .iter()
        .map(|r| {
            let mut around: Vec<f64> = r[0].iter().map(|p| terrain.height(*p)).collect();
            around.sort_by(f64::total_cmp);
            around.get(around.len() / 5).copied().unwrap_or(0.0) - LAKE_BANK_M
        })
        .collect();
    let run_off: Vec<Option<f64>> = (0..nx * nz)
        .map(|k| {
            let p = terrain.node(first.0 + k % nx, first.1 + k / nx);
            inside(p, &known.site)
                .then(|| known.run_off(&survey.track, p, natural[k]))
                .flatten()
        })
        .collect();
    // The bank behind a barrier starts there, and not on the run-off.
    let stiff = |i: usize, j: usize| {
        let around = |i: usize, j: usize| i < nx && j < nz && run_off[j * nx + i].is_some();
        let near = (i.saturating_sub(1)..=i + 1)
            .any(|i| (j.saturating_sub(1)..=j + 1).any(|j| around(i, j)));
        (if near { 10.0f64 } else { 16.0 }).powi(4)
    };
    let solve = |pit: Option<&[f64]>| -> Vec<f64> {
        let mut field = Field::new(nx, nz);
        field.bend([CELL_M; 2], stiff);
        for (k, &now) in natural.iter().enumerate() {
            let (i, j) = (k % nx, k / nx);
            let p = terrain.node(first.0 + i, first.1 + j);
            let mut pin = |height: f64, weight: f64| field.pull(i, j, height, weight);
            if !inside(p, &known.site) {
                pin(now, 3e4);
                continue;
            }
            if let Some(b) = survey.track.beside(p)
                && b.lat.abs() < survey.track.at(b.s).half + SHOULDER_M
            {
                pin(on_track(&survey.track, b.s, b.lat), 3e5);
                continue;
            }
            if let Some(lake) = known.lakes.iter().position(|r| inside(p, r)) {
                pin(level[lake], 3e4);
                continue;
            }
            if let Some(pit) = pit
                && let Some(b) = survey.pit.beside(p)
                && let Some(reach) = pit_reach(survey, b.s)
                && b.lat < survey.pit.at(b.s).half + 1.5
                && b.lat > -reach
            {
                let k = (b.s / 3.0) as usize;
                let t = b.s / 3.0 - k as f64;
                let get = |k: usize| pit[k.min(pit.len() - 1)];
                pin(get(k) + (get(k + 1) - get(k)) * t, 3e4);
                continue;
            }
            if let Some(height) = run_off[k] {
                pin(height, 400.0);
                continue;
            }
            pin(natural[k], if known.covered(p) { 0.004 } else { 0.12 });
        }
        field.solve(&natural, 1e-6, 6000).0
    };
    let mut first_try = terrain.clone();
    for (k, h) in solve(None).into_iter().enumerate() {
        first_try.heights[at(k % nx, k / nx)] = h;
    }
    let mut pit: Vec<f64> = survey
        .pit
        .stations
        .iter()
        .map(|p| first_try.height(p.at))
        .collect();
    smooth(&mut pit, 40);
    for (k, h) in solve(Some(&pit)).into_iter().enumerate() {
        let q = at(k % nx, k / nx);
        terrain.heights[q] = h;
    }
}

/// How far to its left the lane of the pits is level: by the garages, the whole
/// building.
fn pit_reach(survey: &Survey, s: f64) -> Option<f64> {
    let p = survey.pit.at(s);
    let track = survey.track.beside(p.at)?;
    let by_garages = track.s > super::pits::FIRST_M || track.s < super::pits::LAST_M;
    Some(if by_garages && track.lat > -19.0 {
        62.0
    } else {
        p.half + 1.5
    })
}

/// Moving averages that keep the ends.
fn smooth(values: &mut [f64], rounds: usize) {
    for _ in 0..rounds {
        let old = values.to_vec();
        for k in 1..old.len().saturating_sub(1) {
            values[k] = 0.25 * old[k - 1] + 0.5 * old[k] + 0.25 * old[k + 1];
        }
    }
}

/// Every block the autodrome touches.
pub fn blocks(survey: &Survey) -> Vec<BlockId> {
    let mut out: Vec<BlockId> = survey
        .of("site")
        .flat_map(|d| {
            let r = Rect::around(&d.points);
            let id = |p: P2| BlockId::containing(p[0] as f32, p[1] as f32);
            let (a, b) = (id(r.min), id(r.max));
            (a.z..=b.z).flat_map(move |z| (a.x..=b.x).map(move |x| BlockId { x, z }))
        })
        .collect();
    out.dedup();
    out
}
