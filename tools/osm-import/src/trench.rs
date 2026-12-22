//! Lowers streets that have to pass under a bridge. The elevation model is too
//! coarse to show an avenue in a cutting, so the missing depth is dug: a smooth
//! profile along the street, flat across it, with steep banks beside it.

use std::collections::BTreeSet;

use crate::decks::{Small, bend};
use crate::geo::{P2, Rect, add, dist, project};
use crate::ground::sidewalk_width;
use crate::streets::Network;
use crate::terrain::{CELL_M, Terrain};

/// A street that must not be higher than this where a bridge crosses it.
#[derive(Debug, Clone, Copy)]
pub struct Need {
    pub street: usize,
    pub along: f64,
    pub floor: f64,
}

const STEP_M: f64 = 4.0;
/// How far from a bridge a street may already start to go down.
const RUN_M: f64 = 240.0;
/// Half of the stretch that stays low, along the street.
const LOW_M: f64 = 12.0;
/// Length over which the profile bends.
const SMOOTH_M: f64 = 38.0;
/// Slope of the banks beside the street.
const BANK: f64 = 0.9;
/// Other streets nearby follow it down over this many metres per metre of
/// depth, which keeps them below some 12 %.
const EASE: f64 = 13.0;
const REACH_M: f64 = 90.0;
/// Beyond this the whole path counts, not only its nearest point.
const MERGE_M: f64 = 25.0;
/// Ground this close to a street that goes down is graded with it.
const ASIDE_M: f64 = 16.0;
/// Ground beyond the sidewalk that stays level with it: a triangle of the grid.
const PAVED_M: f64 = 4.0;
/// Streets that reach a landing keep their height this far.
const APPROACH_M: f64 = 30.0;

struct Station {
    at: P2,
    half: f64,
    edge: usize,
    s: f64,
}

/// Stations from `along` onwards in one direction, through the junctions the
/// street goes straight across, until it ends or becomes a bridge. The flag
/// tells an end at a junction, which may go down with the street.
fn walk(net: &Network, street: usize, along: f64, forward: bool) -> (Vec<Station>, bool) {
    let mut out = Vec::new();
    let (mut edge, mut s, mut ahead) = (street, along, forward);
    while (out.len() as f64) * STEP_M < RUN_M {
        let e = &net.edges[edge];
        let (at, _, half) = e.at(s);
        out.push(Station { at, half, edge, s });
        s += if ahead { STEP_M } else { -STEP_M };
        let mut hops = 0;
        while !(0.0..=net.edges[edge].length()).contains(&s) {
            let e = &net.edges[edge];
            let slot = usize::from(ahead);
            let over = if ahead { s - e.length() } else { -s };
            let node = [e.start, e.end][slot];
            hops += 1;
            match e.onward[slot] {
                Some(next) if !net.edges[next].bridge && hops < 20 => {
                    edge = next;
                    ahead = net.edges[next].start == node;
                    s = if ahead {
                        over
                    } else {
                        net.edges[next].length() - over
                    };
                }
                next => return (out, next.is_none()),
            }
        }
    }
    (out, false)
}

/// Depth to dig at each station for a smooth profile that passes below the
/// floors. Ends that are not loose stay where they are.
fn depths(heights: &[f64], floors: &[(usize, f64)], loose: [bool; 2]) -> Vec<f64> {
    let n = heights.len();
    let reach = (LOW_M / STEP_M) as usize;
    let mut ceiling = vec![f64::MAX; n];
    for (k, floor) in floors {
        for c in &mut ceiling[k.saturating_sub(reach)..(k + reach + 1).min(n)] {
            *c = c.min(*floor);
        }
    }
    let mut active: Vec<bool> = ceiling.iter().zip(heights).map(|(c, h)| c < h).collect();
    let mut profile = heights.to_vec();
    for _ in 0..12 {
        let mut system = Small::new(n);
        for i in 0..n {
            if i > 0 && i + 1 < n {
                let (parts, _, w) = bend([i - 1, i, i + 1], [STEP_M; 2]);
                system.term(&parts, 0.0, w);
            }
            let end = (i < 2 && !loose[0]) || (i + 2 >= n && !loose[1]);
            let pull = if end {
                1e4
            } else {
                2e3 * STEP_M / SMOOTH_M.powi(4)
            };
            system.term(&[(i, 1.0)], heights[i], pull);
            if active[i] {
                system.term(&[(i, 1.0)], ceiling[i], 1e4);
            }
        }
        profile = system.solve();
        let mut changed = false;
        for i in 0..n {
            if !active[i] && profile[i] > ceiling[i] + 0.01 {
                active[i] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    heights.iter().zip(&profile).map(|(h, p)| h - p).collect()
}

/// Whether the ground triangles around a node touch what `on` describes.
pub fn supports(node: P2, on: &impl Fn(P2) -> bool) -> bool {
    (-3..=3).any(|i| {
        (-3..=3).any(|j| {
            // The hexagon of triangles around a node, cut by the diagonals.
            let (x, z): (i32, i32) = (i, j);
            (x - z).abs() < CELL_M as i32 && on(add(node, [f64::from(x), f64::from(z)]))
        })
    })
}

/// Digs every need and returns how many metres of street went down.
pub fn dig(net: &Network, terrain: &mut Terrain, needs: &[Need]) -> usize {
    // Landings, and the streets that arrive at them, stay: a deck leaves with
    // the slope of the ground it starts from.
    let mut held: Vec<(usize, f64, f64)> = Vec::new();
    for (i, e) in net.edges.iter().enumerate().filter(|(_, e)| e.bridge) {
        for (slot, node) in [e.start, e.end].into_iter().enumerate() {
            let l = e.landing(slot);
            if l == 0.0 {
                continue;
            }
            held.push(if slot == 0 {
                (i, 0.0, l)
            } else {
                (i, e.length() - l, e.length())
            });
            for (j, starts) in net.nodes[node]
                .ends
                .iter()
                .filter(|(j, _)| !net.edges[*j].bridge)
            {
                let length = net.edges[*j].length();
                let reach = APPROACH_M.min(length);
                held.push(if *starts {
                    (*j, 0.0, reach)
                } else {
                    (*j, length - reach, length)
                });
            }
        }
    }
    let mut dug = 0;
    let mut done = vec![false; needs.len()];
    for first in 0..needs.len() {
        if done[first] {
            continue;
        }
        let Need { street, along, .. } = needs[first];
        let (mut path, loose_start) = walk(net, street, along, false);
        path.reverse();
        path.pop();
        let (ahead, loose_end) = walk(net, street, along, true);
        path.extend(ahead);
        let mut floors = Vec::new();
        for (k, need) in needs.iter().enumerate() {
            let near = path
                .iter()
                .enumerate()
                .filter(|(_, p)| p.edge == need.street && (p.s - need.along).abs() <= STEP_M)
                .min_by(|a, b| {
                    (a.1.s - need.along)
                        .abs()
                        .total_cmp(&(b.1.s - need.along).abs())
                });
            if let Some((at, _)) = near {
                floors.push((at, need.floor));
                // Too close to where the digging fades out, it gets its own.
                let margin = |loose: bool| if loose { 0 } else { 25 };
                done[k] |= k == first
                    || (at >= margin(loose_start) && at + margin(loose_end) < path.len());
            }
        }
        let heights: Vec<f64> = path.iter().map(|p| terrain.height(p.at)).collect();
        let depth = depths(&heights, &floors, [loose_start, loose_end]);
        dug += depth.iter().filter(|d| **d > 0.1).count() * STEP_M as usize;
        carve(net, terrain, &path, &depth, &held);
    }
    dug
}

fn carve(
    net: &Network,
    terrain: &mut Terrain,
    path: &[Station],
    depth: &[f64],
    held: &[(usize, f64, f64)],
) {
    let own: BTreeSet<usize> = path.iter().map(|p| p.edge).collect();
    let nearest = |p: P2| {
        let mut best = (0.0, f64::MAX, 0.0);
        for (k, w) in path.windows(2).enumerate() {
            if dist(p, w[0].at) > REACH_M + 25.0 {
                continue;
            }
            let (t, d) = project(p, w[0].at, w[1].at);
            if d < best.1 {
                best = (
                    depth[k] + t * (depth[k + 1] - depth[k]),
                    d,
                    w[0].half.max(w[1].half),
                );
            }
        }
        best
    };
    // Half a cosine: no kink where it starts or ends.
    let fade = |beyond: f64, deep: f64| {
        let x = (beyond / (EASE * deep.abs()).max(1e-6)).min(1.0);
        0.5 + 0.5 * (x * std::f64::consts::PI).cos()
    };
    let clear = |d: f64, half: f64| (d - half - 3.0).max(0.0);
    // How far a street beside the path goes down with it. The nearest station
    // decides at the path itself, but jumps from one arm of a bend to the
    // other: further away it is the strongest pull of them all.
    let pull = |p: P2| {
        let (deep, d, half) = nearest(p);
        let beyond = clear(d, half);
        let own = deep * fade(beyond, deep);
        let (mut up, mut down) = (0.0f64, 0.0f64);
        for (s, deep) in path.iter().zip(depth) {
            let part = deep * fade(clear(dist(p, s.at), s.half), *deep);
            (up, down) = (up.min(part), down.max(part));
        }
        let far = (beyond / MERGE_M).min(1.0);
        own + (up + down - own) * far * far * (3.0 - 2.0 * far)
    };
    let nearest_walk = |p: P2| {
        path.iter()
            .min_by(|a, b| dist(p, a.at).total_cmp(&dist(p, b.at)))
            .map_or(0.0, |s| sidewalk_width(&net.edges[s.edge]))
    };
    let on_path = |p: P2| {
        let (_, d, half) = nearest(p);
        d < half + 0.3
    };
    let bounds = Rect::around(path.iter().map(|p| &p.at)).grown(REACH_M);
    let around = bounds.grown(REACH_M + 40.0);
    let held: Vec<(&(usize, f64, f64), P2)> = held
        .iter()
        .map(|h| (h, net.edges[h.0].at(h.1).0))
        .filter(|(h, from)| !own.contains(&h.0) && around.contains(*from))
        .collect();
    // Distance to the ground that has to stay, among the streets that pass.
    let to_held = |p: P2, counts: &dyn Fn(usize) -> bool| {
        let mut best = f64::MAX;
        for ((i, from, to), at) in held.iter().filter(|(h, _)| counts(h.0)) {
            let e = &net.edges[*i];
            if dist(p, *at) > REACH_M + 40.0 {
                continue;
            }
            let (s, d) = e.nearest(p);
            let aside = (d - e.at(s).2 - sidewalk_width(e).min(2.0)).max(0.0);
            best = best.min(aside.hypot((from - s).max(s - to).max(0.0)));
        }
        best
    };
    // How far these streets go down at a point. One beside a landing is free
    // to; one that leads to it is not.
    let sunk = |p: P2, streets: &[usize]| {
        let ends = |i: usize| [net.edges[i].start, net.edges[i].end];
        let leads = |h: usize| {
            streets
                .iter()
                .any(|k| *k == h || ends(*k).iter().any(|n| ends(h).contains(n)))
        };
        let down = pull(p);
        down * (1.0 - fade(to_held(p, &leads), down))
    };
    let deepest = depth.iter().fold(0.0f64, |m, d| m.max(d.abs()));
    let mut changes = Vec::new();
    for (i, j) in terrain.nodes_in(&bounds) {
        let p = terrain.node(i, j);
        let (deep, d, half) = nearest(p);
        if d > REACH_M {
            continue;
        }
        let beyond = clear(d, half);
        // Nothing the path does is felt here.
        if beyond > deepest * EASE + 2.0 * ASIDE_M {
            continue;
        }
        let down = if d < half + 6.0 && supports(p, &on_path) {
            deep
        } else if supports(p, &|q| to_held(q, &|_| true) <= 0.0) {
            0.0
        } else {
            let mut under = net.near(p, 6.0);
            under.retain(|k| {
                let k = *k;
                let e = &net.edges[k];
                let on = |q: P2| {
                    let (s, d) = e.nearest(q);
                    d < e.at(s).2 + 0.3
                };
                !e.bridge && !own.contains(&k) && {
                    let (s, d) = e.nearest(p);
                    d < e.at(s).2 + 6.0 && supports(p, &on)
                }
            });
            if !under.is_empty() {
                sunk(p, &under)
            } else {
                // The pavement goes down with its street, then a bank rises.
                let kept = nearest_walk(p) + PAVED_M;
                let mut down = deep - (d - half - kept).max(0.0) * BANK;
                for k in net.near(p, ASIDE_M) {
                    let e = &net.edges[k];
                    if e.bridge || own.contains(&k) {
                        continue;
                    }
                    let (s, d) = e.nearest(p);
                    let (q, _, half) = e.at(s);
                    let off = (d - half - sidewalk_width(e) - PAVED_M).max(0.0);
                    down = down.max(sunk(q, &[k]) - off * BANK);
                }
                down.min(to_held(p, &|_| true) * BANK).max(0.0)
            }
        };
        if down != 0.0 {
            changes.push((j * terrain.nx + i, down));
        }
    }
    for (k, down) in changes {
        terrain.heights[k] -= down;
    }
}
