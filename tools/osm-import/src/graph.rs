//! The street graph and the places where a car can start.

use std::collections::BTreeMap;

use dc_world::{Right, RightOfWay, Spawn, Street, StreetGraph};

use crate::area::wish;
use crate::avenue;
use crate::decks::Decks;
use crate::error::{ImportError, Result};
use crate::geo::{P2, Rect, Region, add, dist, dot, lerp, mul, right, unit, yaw_of};
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// Points of the edge inside the map, as runs of (point, distance).
fn clip(e: &Edge, region: Region) -> Vec<Vec<(P2, f64)>> {
    let boxes: Vec<Rect> = std::iter::once(region.rect())
        .chain(region.gaps.iter().map(|g| g.rect()))
        .collect();
    let mut runs: Vec<Vec<(P2, f64)>> = Vec::new();
    let mut open = false;
    for k in 0..e.points.len() - 1 {
        let (a, b) = (e.points[k], e.points[k + 1]);
        // Where it crosses the outline; between two of those it is all in or out.
        let mut cuts = vec![0.0, 1.0];
        for r in &boxes {
            for axis in 0..2 {
                let d = b[axis] - a[axis];
                if d != 0.0 {
                    let at = [r.min[axis], r.max[axis]].map(|side| (side - a[axis]) / d);
                    cuts.extend(at.into_iter().filter(|t| *t > 0.0 && *t < 1.0));
                }
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        let at = |t: f64| {
            (
                lerp(a, b, t),
                e.along[k] + t * (e.along[k + 1] - e.along[k]),
            )
        };
        let stretches = cuts.windows(2).map(|w| (w[0], w[1]));
        let mut inside: Vec<(f64, f64)> = Vec::new();
        for (from, to) in stretches {
            if !region.holds(lerp(a, b, (from + to) / 2.0), 0.0) {
                continue;
            }
            match inside.last_mut() {
                Some(last) if last.1 == from => last.1 = to,
                _ => inside.push((from, to)),
            }
        }
        if inside.is_empty() {
            open = false;
        }
        for (from, to) in inside {
            if !open || from > 0.0 {
                runs.push(vec![at(from)]);
            }
            if let Some(run) = runs.last_mut() {
                run.push(at(to));
            }
            open = to >= 1.0;
        }
    }
    runs
}

/// Who goes first at both ends of each edge, where there are no lights: read
/// from the very streets the drivers get, so that they obey what is painted.
pub type Rights = Vec<[Right; 2]>;

/// Traffic keeps to the lanes: the middle of those is left of the middle of the
/// road. Not at a junction with a street that has no shoulder.
fn beside_the_shoulder(net: &Network, e: &Edge, s: f64) -> P2 {
    const TAPER_M: f64 = 30.0;
    if e.shoulder <= 0.0 {
        return [0.0; 2];
    }
    let goes_on = |slot: usize| {
        let next = e.onward[slot].map(|j| &net.edges[j]);
        next.is_some_and(|o| o.shoulder > 0.0)
    };
    let left = |slot: usize, away: f64| {
        if goes_on(slot) {
            1.0
        } else {
            (away / TAPER_M).clamp(0.0, 1.0)
        }
    };
    let share = left(0, s).min(left(1, e.length() - s));
    mul(right(e.at(s).1), -0.5 * share * e.shoulder_at(s))
}

/// The graph the game reads and what it says about the edges of the network.
pub fn streets(
    net: &Network,
    region: Region,
    terrain: &Terrain,
    decks: &Decks,
) -> (StreetGraph, Rights) {
    let mut numbers: BTreeMap<usize, u32> = BTreeMap::new();
    let mut next = 0u32;
    let mut fresh = || {
        next += 1;
        next - 1
    };
    let mut out = Vec::new();
    let mut edges = Vec::new();
    for (i, e) in net.edges.iter().enumerate() {
        for run in clip(e, region) {
            let (Some(first), Some(last)) = (run.first(), run.last()) else {
                continue;
            };
            // What is left past the line of the next area is joined there to the
            // rest of its street, however short.
            let whole = first.1 <= 0.0 && last.1 >= e.length();
            if last.1 - first.1 < if whole { 0.5 } else { 0.05 } {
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
            edges.push(i);
            out.push(Street {
                name: e.name.clone(),
                class: e.class,
                width_m: (e.width() - e.shoulder) as f32,
                one_way: e.one_way,
                bus_lane: avenue::has_bus_lane(e),
                start_node,
                end_node,
                points: run
                    .iter()
                    .map(|(p, s)| {
                        let p = add(*p, beside_the_shoulder(net, e, *s));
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
    let graph = StreetGraph { streets: out };
    let right = RightOfWay::new(&graph);
    let mut rights = vec![[Right::First; 2]; net.edges.len()];
    for (street, i) in edges.into_iter().enumerate() {
        // An end cut by the edge of the map meets nobody and says nothing.
        for (slot, own) in rights[i].iter_mut().enumerate() {
            *own = right.at(street, slot == 1).max(*own);
        }
    }
    (graph, rights)
}

/// Where to put a car on a street: nearest to `near`, heading like `toward`.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wish {
    pub name: String,
    pub street: String,
    pub near: P2,
    pub toward: P2,
}

/// The starting points of Paulista.
pub fn first_spawns() -> Vec<Wish> {
    vec![
        // Two blocks in from Consolação, towards Paraíso.
        wish(
            "Av. Paulista",
            "Avenida Paulista",
            [-560.0, -470.0],
            [0.72, 0.69],
        ),
        // Just past the avenue, downhill to the centre.
        wish("Rua Augusta", "Rua Augusta", [-300.0, -330.0], [0.6, -0.8]),
        wish(
            "Rua Haddock Lobo",
            "Rua Haddock Lobo",
            [-700.0, -230.0],
            [-0.7, 0.7],
        ),
    ]
}

pub fn spawns(wishes: &[Wish], net: &Network, terrain: &Terrain) -> Result<Vec<Spawn>> {
    wishes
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
            let (_, p, heading) = best.ok_or(ImportError::MissingStreet(w.street.clone()))?;
            Ok(Spawn {
                name: w.name.clone(),
                position: [p[0] as f32, terrain.height(p) as f32, p[1] as f32],
                yaw: yaw_of(heading),
            })
        })
        .collect()
}
