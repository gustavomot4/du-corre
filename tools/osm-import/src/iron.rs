//! Irons the streets after the digging. A street that goes down to pass below a
//! bridge drags the ground of its neighbours along, and two streets side by side
//! at different heights share the nodes between them: the road comes out of it
//! in waves. Only the ground around such places moves here, just enough for the
//! lanes to run straight on. The rest of the city keeps its heights, and so
//! does whatever a bridge needs to pass over a street.

use crate::decks::{Deck, Decks};
use crate::geo::{P2, Rect, add, dist, mul, right};
use crate::streets::{Edge, Network};
use crate::terrain::{CELL_M, Terrain};

/// A bend over two metres that a driver feels.
const KINK_M: f64 = 0.05;
/// The ground this far around a kink may move, first with everything around
/// the bridges held, then with nothing held.
const REACH_M: [f64; 2] = [45.0, 10.0];
/// Between two looks at a street, m.
const STEP_M: f64 = 2.0;
/// The lanes should be straight over twice this length.
const SPAN_M: f64 = 4.0;
/// Below a deck, and this far from it, a street may be held.
const LOW_M: f64 = 8.0;
/// Closer than this to the top of a deck, a street does not pass below it.
const BELOW_M: f64 = 2.5;
/// Clearance that a street may lose under a bridge, m, unless this much is
/// left, and how far around the place a patch is to blame for more.
const LOSS_M: f64 = 0.1;
const CLEAR_M: f64 = 4.6;
const BLAME_M: f64 = 25.0;

/// How much each wish counts against the others.
const STRAIGHT: f64 = 1.0;
const FLAT: f64 = 0.3;
const LEVEL: f64 = 0.04;
const KEEP: f64 = 0.05;
const SMOOTH: f64 = 0.02;

/// `weight Â· (Î£ cÂ·h âˆ’ target)Â²`.
struct Wish {
    nodes: Vec<(usize, f64)>,
    target: f64,
    weight: f64,
}

/// A place on a street, the direction there and half the width.
struct Station {
    at: P2,
    ahead: P2,
    half: f64,
}

/// Every few metres of a street that lie on the ground.
fn stations(e: &Edge) -> Vec<Station> {
    let length = e.length();
    let grounded = |s: f64| {
        let near = |slot: usize, s: f64| e.landing(slot) > 0.0 && s < e.landing(slot);
        !e.bridge || near(0, s) || near(1, length - s)
    };
    let count = (length / STEP_M).ceil().max(1.0) as usize;
    (0..=count)
        .map(|k| length * k as f64 / count as f64)
        .filter(|s| grounded(*s))
        .map(|s| {
            let (at, ahead, half) = e.at(s);
            Station { at, ahead, half }
        })
        .collect()
}

impl Station {
    /// `side` from -1, the left kerb, to 1.
    fn point(&self, side: f64, ahead: f64) -> P2 {
        let across = mul(right(self.ahead), side * self.half);
        add(add(self.at, across), mul(self.ahead, ahead))
    }

    fn bend(&self, terrain: &Terrain, side: f64) -> f64 {
        let h = |ahead: f64| terrain.height(self.point(side, ahead));
        (h(-1.0) - 2.0 * h(0.0) + h(1.0)).abs()
    }
}

/// The nodes around one or more kinks and how far each one moves.
type Patch = Vec<(usize, f64)>;

/// Free nodes that touch belong together: what one does is felt by the others.
fn patches(free: &[usize], moves: &[f64], place: &[usize], nx: usize) -> Vec<Patch> {
    let mut seen = vec![false; free.len()];
    let mut out = Vec::new();
    for first in 0..free.len() {
        if seen[first] {
            continue;
        }
        let mut patch = Patch::new();
        let mut open = vec![first];
        seen[first] = true;
        while let Some(k) = open.pop() {
            patch.push((free[k], moves[k]));
            let node = free[k];
            for next in [
                node.wrapping_sub(1),
                node + 1,
                node.wrapping_sub(nx),
                node + nx,
            ] {
                let at = place.get(next).copied().unwrap_or(usize::MAX);
                if at != usize::MAX && !seen[at] {
                    seen[at] = true;
                    open.push(at);
                }
            }
        }
        out.push(patch);
    }
    out
}

/// Bumps before and after.
pub fn press(net: &Network, terrain: &mut Terrain) -> (usize, usize) {
    let all: Vec<Station> = net.edges.iter().flat_map(stations).collect();
    let before = kinks(&all, terrain).len();
    settle(net, terrain, &all, REACH_M[0], true);
    settle(net, terrain, &all, REACH_M[1], false);
    (before, kinks(&all, terrain).len())
}

/// From each place on the streets up to the decks above it, m.
fn gaps(terrain: &Terrain, decks: &Decks, at: P2) -> impl Iterator<Item = f64> {
    let here = terrain.height(at);
    decks.above(at, 0.0).map(move |top| top - here)
}

/// Irons, and gives up the patches that would cost a bridge its clearance: a
/// deck follows the ground it lands on, so it may come down with it.
fn settle(net: &Network, terrain: &mut Terrain, all: &[Station], reach: f64, hold: bool) {
    let decks = Decks::build(net, terrain);
    let mut below: Vec<(P2, f64)> = Vec::new();
    for s in all {
        let gaps = gaps(terrain, &decks, s.at).filter(|gap| *gap > BELOW_M);
        below.extend(gaps.map(|gap| (s.at, gap)));
    }
    let mut patches = iron(net, terrain, &decks, all, reach, hold);
    while !patches.is_empty() {
        let mut tried = terrain.clone();
        for (k, by) in patches.iter().flatten() {
            tried.heights[*k] += by;
        }
        let decks = Decks::build(net, &tried);
        let lost = |(p, was): &&(P2, f64)| {
            let off = |gap: f64| (gap - was).abs();
            let now = gaps(&tried, &decks, *p).min_by(|a, b| off(*a).total_cmp(&off(*b)));
            now.is_none_or(|now| now < CLEAR_M.min(was - LOSS_M))
        };
        let worse: Vec<P2> = below.iter().filter(lost).map(|(p, _)| *p).collect();
        if worse.is_empty() {
            *terrain = tried;
            return;
        }
        let guilty = |p: P2| {
            worse.iter().any(|q| {
                let shared = |d: &Deck| d.near(*q, 2.0) && d.bounds.contains(p);
                dist(p, *q) < BLAME_M || decks.list.iter().any(shared)
            })
        };
        let count = patches.len();
        let at = |k: usize| terrain.node(k % terrain.nx, k / terrain.nx);
        patches.retain(|patch| !patch.iter().any(|(k, _)| guilty(at(*k))));
        if patches.len() == count {
            // Nothing here explains it: better to leave the ground alone.
            return;
        }
    }
}

fn kinks(all: &[Station], terrain: &Terrain) -> Vec<P2> {
    all.iter()
        .filter(|s| {
            [-0.6, 0.0, 0.6]
                .iter()
                .any(|k| s.bend(terrain, *k) > KINK_M)
        })
        .map(|s| s.at)
        .collect()
}

/// The nodes that carry the whole width of a street there.
fn carried(terrain: &Terrain, s: &Station) -> impl Iterator<Item = usize> {
    let points = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|side| s.point(side, 0.0));
    points
        .map(|p| terrain.weights(p))
        .into_iter()
        .flatten()
        .map(|(k, _)| k)
}

fn iron(
    net: &Network,
    terrain: &Terrain,
    decks: &Decks,
    all: &[Station],
    reach: f64,
    hold: bool,
) -> Vec<Patch> {
    let mut held = vec![false; terrain.heights.len()];
    if hold {
        let below = |s: &&Station| {
            let here = terrain.height(s.at);
            decks.above(s.at, LOW_M).any(|top| top - here > BELOW_M)
        };
        let landings: Vec<Station> = net
            .edges
            .iter()
            .filter(|e| e.bridge)
            .flat_map(stations)
            .collect();
        for s in all.iter().filter(below).chain(&landings) {
            for k in carried(terrain, s) {
                held[k] = true;
            }
        }
    }
    // The place of each node among those that may move.
    let mut place = vec![usize::MAX; terrain.heights.len()];
    let mut free = Vec::new();
    for p in &kinks(all, terrain) {
        let around = Rect { min: *p, max: *p }.grown(reach);
        for (i, j) in terrain.nodes_in(&around) {
            let k = j * terrain.nx + i;
            if !held[k] && place[k] == usize::MAX && dist(terrain.node(i, j), *p) < reach {
                place[k] = free.len();
                free.push(k);
            }
        }
    }
    let mut wishes = Vec::new();
    let mut wish = |points: &[(P2, f64)], target: f64, weight: f64| {
        let nodes: Vec<(usize, f64)> = points
            .iter()
            .flat_map(|(p, c)| terrain.weights(*p).map(|(k, w)| (k, w * c)))
            .collect();
        if nodes.iter().any(|(k, _)| place[*k] != usize::MAX) {
            wishes.push(Wish {
                nodes,
                target,
                weight,
            });
        }
    };
    for s in all {
        let lanes = (2.0 * s.half / 3.0).ceil().max(2.0) as usize;
        for k in 0..=lanes {
            let side = 2.0 * k as f64 / lanes as f64 - 1.0;
            let p = |ahead: f64| s.point(side, ahead);
            let line = [(p(-SPAN_M), 1.0), (p(0.0), -2.0), (p(SPAN_M), 1.0)];
            wish(&line, 0.0, STRAIGHT);
        }
        let p = |side: f64| s.point(side, 0.0);
        wish(&[(p(-1.0), 1.0), (p(0.0), -2.0), (p(1.0), 1.0)], 0.0, FLAT);
        wish(&[(p(-1.0), 1.0), (p(1.0), -1.0)], 0.0, LEVEL);
    }
    for k in &free {
        let p = terrain.node(k % terrain.nx, k / terrain.nx);
        wish(&[(p, 1.0)], terrain.heights[*k], KEEP);
        for d in [[CELL_M, 0.0], [0.0, CELL_M]] {
            let line = [(add(p, mul(d, -1.0)), 1.0), (p, -2.0), (add(p, d), 1.0)];
            wish(&line, 0.0, SMOOTH);
        }
    }
    let moves = solve(&wishes, &place, &terrain.heights, free.len());
    patches(&free, &moves, &place, terrain.nx)
}

/// How far each free node has to move, by conjugate gradients.
fn solve(wishes: &[Wish], place: &[usize], heights: &[f64], n: usize) -> Vec<f64> {
    let free = |w: &Wish| -> Vec<(usize, f64)> {
        w.nodes
            .iter()
            .filter(|(k, _)| place[*k] != usize::MAX)
            .map(|(k, c)| (place[*k], *c))
            .collect()
    };
    let rows: Vec<(Vec<(usize, f64)>, f64)> = wishes.iter().map(|w| (free(w), w.weight)).collect();
    let (mut r, mut diagonal) = (vec![0.0; n], vec![0.0; n]);
    for (w, (row, weight)) in wishes.iter().zip(&rows) {
        let now: f64 = w.nodes.iter().map(|(k, c)| heights[*k] * c).sum();
        for (k, c) in row {
            r[*k] += weight * c * (w.target - now);
            diagonal[*k] += weight * c * c;
        }
    }
    let times = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let ease = |r: &[f64]| -> Vec<f64> { r.iter().zip(&diagonal).map(|(r, d)| r / d).collect() };
    let mut x = vec![0.0; n];
    let mut z = ease(&r);
    let mut p = z.clone();
    let mut rz = times(&r, &z);
    let goal = rz * 1e-10;
    for _ in 0..2000 {
        if rz <= goal {
            break;
        }
        let mut ap = vec![0.0; n];
        for (row, weight) in &rows {
            let s: f64 = row.iter().map(|(k, c)| p[*k] * c).sum();
            for (k, c) in row {
                ap[*k] += weight * c * s;
            }
        }
        let step = rz / times(&p, &ap);
        for k in 0..n {
            x[k] += step * p[k];
            r[k] -= step * ap[k];
        }
        z = ease(&r);
        let next = times(&r, &z);
        let keep = next / rz;
        for (p, z) in p.iter_mut().zip(&z) {
            *p = z + keep * *p;
        }
        rz = next;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::sketch;

    const MAP: Rect = Rect {
        min: [-200.0, -200.0],
        max: [200.0, 200.0],
    };

    #[test]
    fn a_wave_in_the_road_goes_and_the_rest_stays() {
        let net = sketch(&[("highway=tertiary", &[[-190.0, 3.0], [190.0, 3.0]])]);
        let slope = |p: P2| 0.05 * p[0];
        let mut terrain = Terrain::sample(&MAP, |p| {
            let pit = if dist(p, [0.0, 0.0]) < 6.0 { 1.0 } else { 0.0 };
            slope(p) - pit
        });
        let (before, after) = press(&net, &mut terrain);
        assert!(before > 0);
        assert_eq!(after, 0);
        for k in -190i32..190 {
            let p = [f64::from(k), 3.0];
            let off = (terrain.height(p) - slope(p)).abs();
            assert!(
                off < if k.abs() < 60 { 0.4 } else { 1e-9 },
                "{off} at {p:?}"
            );
        }
    }

    #[test]
    fn a_street_below_a_bridge_keeps_its_clearance() {
        let net = sketch(&[
            ("highway=tertiary", &[[-190.0, 0.0], [190.0, 0.0]]),
            ("highway=tertiary", &[[0.0, -190.0], [0.0, -40.0]]),
            (
                "highway=tertiary bridge=yes layer=1",
                &[[0.0, -40.0], [0.0, 40.0]],
            ),
            ("highway=tertiary", &[[0.0, 40.0], [0.0, 190.0]]),
        ]);
        // The avenue runs in a cutting, and the ground is broken where one
        // end of the bridge lands.
        let mut terrain = Terrain::sample(&MAP, |p| {
            let cutting = ((p[1].abs() - 12.0) / 16.0).clamp(0.0, 1.0) * 6.0;
            let broken = if dist(p, [0.0, 52.0]) < 9.0 { 1.0 } else { 0.0 };
            cutting + broken
        });
        let clearance = |t: &Terrain| {
            let decks = Decks::build(&net, t);
            let top = decks.above([0.0, 0.0], 0.0).next();
            top.map(|top| top - t.height([0.0, 0.0]))
        };
        let had = clearance(&terrain);
        let (before, after) = press(&net, &mut terrain);
        assert!(after < before, "{before} {after}");
        let has = clearance(&terrain);
        assert!(
            had > Some(CLEAR_M) && has >= Some(CLEAR_M),
            "{had:?} {has:?}"
        );
    }
}
