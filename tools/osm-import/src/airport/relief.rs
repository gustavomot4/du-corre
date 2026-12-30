//! The table land the runways lie on. The elevation model saw it well, since
//! nothing stands there; it is only rid of its noise: a long even fall along the
//! runways, and banks down to the streets around.

use rayon::prelude::*;

use super::survey::{RUNWAY_HALF_M, Runway, Survey};
use crate::geo::{P2, Rect, inside, mul, sub};
use crate::poly::{self, Shapes};
use crate::terrain::{CELL_M, Terrain};

/// The pavement is even this far beyond its edge, and the bank ends there.
const SHOULDER_M: f64 = 6.0;
const BANK_M: f64 = 42.0;
/// The streets around keep their heights: from the wall in, it takes this long.
const WALL_M: f64 = 22.0;
/// Cells of each side of the mean that takes the noise away, and how often.
const BLUR: usize = 8;
const ROUNDS: usize = 3;
/// Between two heights of the profile of a runway.
const STEP_M: f64 = 20.0;
const ENDS_M: f64 = 240.0;

/// The heights along the middle of a runway.
struct Profile {
    heights: Vec<f64>,
}

impl Profile {
    fn new(runway: &Runway, height: impl Fn(P2) -> f64) -> Self {
        let n = (runway.long / STEP_M) as usize + 1;
        // The elevation model runs the bank at each end into the runway, which goes on
        // there as it was.
        let raw = |s: f64| height(runway.at(s, 0.0));
        let slope = |s: f64, on: f64| (raw(s + on) - raw(s)) / on;
        let (north, south) = (slope(ENDS_M, 400.0), slope(runway.long - ENDS_M, -400.0));
        let mut heights: Vec<f64> = (0..n)
            .map(|k| {
                let s = k as f64 * STEP_M;
                let safe = s.clamp(ENDS_M, runway.long - ENDS_M);
                raw(safe) + (s - safe) * if s < ENDS_M { north } else { south }
            })
            .collect();
        for _ in 0..60 {
            let old = heights.clone();
            for k in 1..n - 1 {
                heights[k] = 0.25 * old[k - 1] + 0.5 * old[k] + 0.25 * old[k + 1];
            }
            heights[0] = 2.0 * heights[1] - heights[2];
            heights[n - 1] = 2.0 * heights[n - 2] - heights[n - 3];
        }
        Self { heights }
    }

    fn at(&self, s: f64) -> f64 {
        let u = (s / STEP_M).clamp(0.0, (self.heights.len() - 1) as f64);
        let k = (u as usize).min(self.heights.len() - 2);
        let t = u - k as f64;
        self.heights[k] * (1.0 - t) + self.heights[k + 1] * t
    }
}

fn ramp(from: f64, to: f64, v: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Bends `terrain` inside the airport and leaves the rest alone.
pub fn shape(survey: &Survey, paved: &Shapes, terrain: &mut Terrain) {
    let nodes: Vec<(usize, usize)> = terrain.nodes_in(&Rect::around(&survey.site)).collect();
    let (Some(first), Some(last)) = (nodes.first(), nodes.last()) else {
        return;
    };
    let (nx, nz) = (last.0 - first.0 + 1, last.1 - first.1 + 1);
    let node = |k: usize| terrain.node(first.0 + k % nx, first.1 + k / nx);
    let at = |k: usize| (first.1 + k / nx) * terrain.nx + first.0 + k % nx;
    let natural: Vec<f64> = (0..nx * nz).map(|k| terrain.heights[at(k)]).collect();
    let rings: Vec<(Rect, Vec<Vec<P2>>)> = paved
        .iter()
        .map(|s| (poly::bounds(s), poly::to_rings(s)))
        .collect();
    let site = [survey.site.clone()];
    let (on, here): (Vec<bool>, Vec<bool>) = (0..nx * nz)
        .into_par_iter()
        .map(|k| {
            let p = node(k);
            let on = rings.iter().any(|(r, s)| r.contains(p) && inside(p, s));
            (on, inside(p, &site))
        })
        .unzip();

    let even = blurred(&natural, &on, nx, nz);
    let lines: Vec<(&Runway, Profile)> = survey
        .runways
        .iter()
        .map(|r| {
            let height = |p: P2| {
                let q = mul(sub(p, node(0)), 1.0 / CELL_M);
                let (i, j) = (q[0].round() as usize, q[1].round() as usize);
                even[j.min(nz - 1) * nx + i.min(nx - 1)]
            };
            (r, Profile::new(r, height))
        })
        .collect();
    let to_paved = far_from(&on, nx, nz);
    let to_wall = far_from(&here.iter().map(|h| !h).collect::<Vec<_>>(), nx, nz);
    let bent: Vec<f64> = (0..nx * nz)
        .into_par_iter()
        .map(|k| {
            if !here[k] {
                return natural[k];
            }
            let p = node(k);
            let mut wanted = even[k];
            for (runway, profile) in &lines {
                let [s, lat] = runway.place(p);
                let beyond = (-s).max(s - runway.long).max(0.0);
                let near = ramp(90.0, RUNWAY_HALF_M + 10.0, lat.abs()) * ramp(90.0, 20.0, beyond);
                // Rain runs off to both sides.
                let level = profile.at(s) - 0.010 * (lat.abs() - RUNWAY_HALF_M).max(-RUNWAY_HALF_M);
                wanted += (level - wanted) * near;
            }
            let share = ramp(BANK_M, SHOULDER_M, to_paved[k]) * ramp(0.0, WALL_M, to_wall[k]);
            natural[k] + (wanted - natural[k]) * share
        })
        .collect();
    let places: Vec<usize> = (0..nx * nz).map(at).collect();
    for (k, h) in places.into_iter().zip(bent) {
        terrain.heights[k] = h;
    }
}

/// The mean of what is `on` around each node, as far as there is any.
fn blurred(values: &[f64], on: &[bool], nx: usize, nz: usize) -> Vec<f64> {
    let mut sum: Vec<f64> = values
        .iter()
        .zip(on)
        .map(|(v, on)| if *on { *v } else { 0.0 })
        .collect();
    let mut share: Vec<f64> = on.iter().map(|on| f64::from(u8::from(*on))).collect();
    for _ in 0..ROUNDS {
        for grid in [&mut sum, &mut share] {
            pass(grid, nx, nz, 1, nx);
            pass(grid, nz, nx, nx, 1);
        }
    }
    (0..nx * nz)
        .map(|k| {
            if share[k] > 1e-6 {
                sum[k] / share[k]
            } else {
                values[k]
            }
        })
        .collect()
}

/// A mean along lines of `n` nodes, `step` apart, for `lines` lines, `next` apart.
fn pass(grid: &mut [f64], n: usize, lines: usize, step: usize, next: usize) {
    let mut line = vec![0.0; n];
    for l in 0..lines {
        let mut running = 0.0;
        for (i, v) in line.iter_mut().enumerate() {
            *v = grid[l * next + i * step];
            if i < BLUR {
                running += *v;
            }
        }
        for i in 0..n {
            if i + BLUR < n {
                running += line[i + BLUR];
            }
            if i > BLUR {
                running -= line[i - BLUR - 1];
            }
            grid[l * next + i * step] = running / (2 * BLUR + 1) as f64;
        }
    }
}

/// Metres from each node to the nearest one that is `on`.
fn far_from(on: &[bool], nx: usize, nz: usize) -> Vec<f64> {
    let far = 1e6;
    let mut out: Vec<f64> = on.iter().map(|on| if *on { 0.0 } else { far }).collect();
    let near: [(isize, isize, f64); 4] = [
        (-1, 0, 1.0),
        (0, -1, 1.0),
        (-1, -1, std::f64::consts::SQRT_2),
        (1, -1, std::f64::consts::SQRT_2),
    ];
    let mut visit = |k: usize, way: isize| {
        let (i, j) = ((k % nx) as isize, (k / nx) as isize);
        for (di, dj, d) in near {
            let (i, j) = (i + way * di, j + way * dj);
            if i >= 0 && j >= 0 && i < nx as isize && j < nz as isize {
                let there = out[j as usize * nx + i as usize] + d * CELL_M;
                out[k] = out[k].min(there);
            }
        }
    };
    (0..nx * nz).for_each(|k| visit(k, 1));
    (0..nx * nz).rev().for_each(|k| visit(k, -1));
    out
}
