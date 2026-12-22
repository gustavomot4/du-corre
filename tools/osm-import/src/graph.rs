//! The street graph and the places where a car can start.

use std::collections::BTreeMap;

use dc_world::{Spawn, Street, StreetGraph};

use crate::decks::Decks;
use crate::error::{ImportError, Result};
use crate::geo::{P2, Rect, add, dist, dot, lerp, mul, right, unit, yaw_of};
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// Points of the edge inside the rectangle, as runs of (point, distance).
fn clip(e: &Edge, r: &Rect) -> Vec<Vec<(P2, f64)>> {
    let mut runs: Vec<Vec<(P2, f64)>> = Vec::new();
    let mut open = false;
    for k in 0..e.points.len() - 1 {
        let (a, b) = (e.points[k], e.points[k + 1]);
        // Liang-Barsky.
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for axis in 0..2 {
            let d = b[axis] - a[axis];
            for (p, q) in [(-d, a[axis] - r.min[axis]), (d, r.max[axis] - a[axis])] {
                if p == 0.0 {
                    if q < 0.0 {
                        t1 = -1.0;
                    }
                } else if p < 0.0 {
                    t0 = t0.max(q / p);
                } else {
                    t1 = t1.min(q / p);
                }
            }
        }
        if t0 >= t1 {
            open = false;
            continue;
        }
        let at = |t: f64| {
            (
                lerp(a, b, t),
                e.along[k] + t * (e.along[k + 1] - e.along[k]),
            )
        };
        if !open || t0 > 0.0 {
            runs.push(vec![at(t0)]);
        }
        if let Some(run) = runs.last_mut() {
            run.push(at(t1));
        }
        open = t1 >= 1.0;
    }
    runs
}

pub fn streets(net: &Network, map: &Rect, terrain: &Terrain, decks: &Decks) -> StreetGraph {
    let mut numbers: BTreeMap<usize, u32> = BTreeMap::new();
    let mut next = 0u32;
    let mut fresh = || {
        next += 1;
        next - 1
    };
    let mut out = Vec::new();
    for (i, e) in net.edges.iter().enumerate() {
        for run in clip(e, map) {
            let (Some(first), Some(last)) = (run.first(), run.last()) else {
                continue;
            };
            if last.1 - first.1 < 0.5 {
                continue;
            }
            // A street cut by the edge of the map ends in a node of its own.
            let start_node = if first.1 <= 0.0 {
                *numbers.entry(e.start).or_insert_with(&mut fresh)
            } else {
                fresh()
            };
            let end_node = if last.1 >= e.length() {
                *numbers.entry(e.end).or_insert_with(&mut fresh)
            } else {
                fresh()
            };
            out.push(Street {
                name: e.name.clone(),
                class: e.class,
                width_m: e.width() as f32,
                one_way: e.one_way,
                start_node,
                end_node,
                points: run
                    .iter()
                    .map(|(p, s)| {
                        [
                            p[0] as f32,
                            decks.height(net, terrain, i, *s) as f32,
                            p[1] as f32,
                        ]
                    })
                    .collect(),
            });
        }
    }
    StreetGraph { streets: out }
}

/// Where to put a car on a street: nearest to `near`, heading like `toward`.
struct Wish {
    label: &'static str,
    street: &'static str,
    near: P2,
    toward: P2,
}

const WISHES: [Wish; 3] = [
    // Two blocks in from Consolação, towards Paraíso.
    Wish {
        label: "Av. Paulista",
        street: "Avenida Paulista",
        near: [-560.0, -470.0],
        toward: [0.72, 0.69],
    },
    // Just past the avenue, downhill to the centre.
    Wish {
        label: "Rua Augusta",
        street: "Rua Augusta",
        near: [-300.0, -330.0],
        toward: [0.6, -0.8],
    },
    Wish {
        label: "Rua Haddock Lobo",
        street: "Rua Haddock Lobo",
        near: [-700.0, -230.0],
        toward: [-0.7, 0.7],
    },
];

pub fn spawns(net: &Network, terrain: &Terrain) -> Result<Vec<Spawn>> {
    WISHES
        .iter()
        .map(|w| {
            let mut best: Option<(f64, P2, P2)> = None;
            for e in net.edges.iter().filter(|e| e.name == w.street && !e.bridge) {
                // Clear of both junctions, or in the middle of a short stretch.
                let (from, to) = (e.trim[0] + 8.0, e.length() - e.trim[1] - 8.0);
                if from >= to {
                    continue;
                }
                let s = e.nearest(w.near).0.clamp(from, to);
                let (p, d, half) = e.at(s);
                let along = dot(d, unit(w.toward));
                if along < 0.0 && e.one_way {
                    continue;
                }
                let heading = if along < 0.0 { mul(d, -1.0) } else { d };
                // Keep right on a two-way street, else in a lane near the middle.
                let lane = if e.one_way {
                    if e.lanes % 2 == 0 {
                        half / f64::from(e.lanes)
                    } else {
                        0.0
                    }
                } else {
                    half / 2.0
                };
                let at = add(p, mul(right(heading), lane));
                let score = dist(p, w.near);
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, at, heading));
                }
            }
            let (_, p, heading) = best.ok_or(ImportError::MissingStreet(w.street))?;
            Ok(Spawn {
                name: w.label.to_owned(),
                position: [p[0] as f32, terrain.height(p) as f32, p[1] as f32],
                yaw: yaw_of(heading),
            })
        })
        .collect()
}
