//! The wall of the autodrome towards the streets, and the gates in it and in
//! the fences inside. Two stay open, one after the other: that is the way for a
//! car of the city to get on the track.

use super::barriers::lift;
use super::kit::{Kit, Part, Tone, between, look, walked};
use super::survey::Survey;
use crate::geo::{P2, add, dist, inside, lerp, mul, project, right, sub, unit};

/// Half of an opening.
pub const HALF_M: f64 = 4.4;
const LEAF_M: f64 = 2.5;
const WALL_M: f64 = 2.8;
/// Where another wall runs along the edge there is no need for this one.
const SAME_M: f64 = 5.0;
/// By the square, at the houses of the gate and into the track.
const OPEN: [P2; 3] = [[-4634.0, 15480.0], [-4624.5, 15479.6], [-4299.2, 15005.7]];

/// The middles of all gates. Leaves that are a few steps apart are one gate.
pub fn places(survey: &Survey) -> Vec<P2> {
    let mut out: Vec<P2> = OPEN.to_vec();
    for d in survey.of("gate") {
        let p = d.points[0];
        if out.iter().all(|q| dist(p, *q) > 2.0 * HALF_M) {
            out.push(p);
        }
    }
    out
}

/// Points of a wall, closer together by the gates so that the gaps are right.
pub fn steps(points: &[P2], gates: &[P2]) -> Vec<P2> {
    let coarse = walked(points, 4.0);
    let mut out = Vec::new();
    for w in coarse.windows(2) {
        let near = gates
            .iter()
            .any(|g| project(*g, w[0], w[1]).1 < 2.0 * HALF_M);
        let fine = walked(w, if near { 0.5 } else { 4.0 });
        out.extend(&fine[..fine.len() - 1]);
    }
    out.extend(coarse.last());
    out
}

pub fn at_gate(gates: &[P2], p: P2) -> bool {
    gates.iter().any(|g| dist(*g, p) < HALF_M)
}

/// The nearest piece of wall or edge: where on it, and which way it runs.
fn nearest(survey: &Survey, p: P2) -> Option<(f64, P2, P2)> {
    let mut best: Option<(f64, P2, P2)> = None;
    for d in &survey.drawn {
        if !matches!(d.kind, "wall" | "fence" | "site") {
            continue;
        }
        let n = d.points.len();
        let count = if d.kind == "site" { n } else { n - 1 };
        for k in 0..count {
            let (a, b) = (d.points[k], d.points[(k + 1) % n]);
            if dist(a, b) < 0.5 {
                continue;
            }
            let (t, off) = project(p, a, b);
            if best.is_none_or(|w| off < w.0) {
                best = Some((off, lerp(a, b, t), unit(sub(b, a))));
            }
        }
    }
    best
}

pub fn build(kit: &mut Kit, survey: &Survey) {
    let gates = places(survey);
    edge(kit, survey, &gates);
    let steel = look(Part::Sheet, 0, Tone::Navy);
    let post = look(Part::Concrete, 0, Tone::White);
    for g in &gates {
        let Some((off, at, way)) = nearest(survey, *g) else {
            continue;
        };
        if off > 6.0 {
            continue;
        }
        let open = OPEN.iter().any(|q| dist(*q, *g) < 0.1);
        let inward = inward(survey, at, way);
        if dist(*g, OPEN[0]) < 0.1 {
            apron(kit, at, way, mul(inward, -1.0));
        }
        for side in [-1.0, 1.0] {
            let hinge = add(at, mul(way, side * HALF_M));
            let y = kit.ground(hinge);
            kit.tube(
                lift(hinge, y - 0.3),
                lift(hinge, y + WALL_M + 0.2),
                0.18,
                6,
                post,
            );
            let end = if open {
                add(hinge, mul(inward, HALF_M - 0.3))
            } else {
                add(at, mul(way, side * 0.05))
            };
            let foot = y.max(kit.ground(end)) + 0.12;
            let q = [
                lift(hinge, foot),
                lift(end, foot),
                lift(end, foot + LEAF_M),
                lift(hinge, foot + LEAF_M),
            ];
            let turn = mul(right(unit(sub(end, hinge))), 5.0);
            for from in [1.0, -1.0] {
                let eye = add(hinge, mul(turn, -from));
                kit.panel(q, Some(lift(eye, foot + 1.0)), steel, [0.0, 0.0]);
            }
            kit.stop(q);
        }
    }
}

/// Square to a wall, to the side of the place that is not the street.
fn inward(survey: &Survey, at: P2, way: P2) -> P2 {
    let side = right(way);
    let probe = add(at, mul(side, 2.0));
    let mut sites = survey.of("site");
    if sites.any(|site| inside(probe, std::slice::from_ref(&site.points))) {
        side
    } else {
        mul(side, -1.0)
    }
}

/// Paving over the pavement before the gate of the square and a wedge against
/// the kerb, for the cars.
fn apron(kit: &mut Kit, at: P2, way: P2, out: P2) {
    /// From the gate to the kerb, which runs a little askew of the wall.
    const KERB_M: f64 = 3.03;
    const SKEW: f64 = 0.135;
    const WEDGE_M: f64 = 1.1;
    const KERB_TALL_M: f64 = 0.15;
    const OVER_M: f64 = 0.015;
    let concrete = look(Part::Concrete, 0, Tone::Grey);
    let row = |share: f64, beyond: f64, tall: f64| {
        [-1.0, 1.0].map(|side| {
            let along = side * (HALF_M - 0.3);
            let reach = share * (KERB_M + SKEW * along) + beyond;
            let p = add(add(at, mul(way, along)), mul(out, reach));
            lift(p, kit.terrain.height(p) + tall + OVER_M)
        })
    };
    let rows = [
        row(0.0, 0.0, KERB_TALL_M),
        row(1.0, 0.02, KERB_TALL_M),
        row(1.0, WEDGE_M, 0.0),
    ];
    let solid = std::mem::replace(&mut kit.solid, true);
    for w in rows.windows(2) {
        let q = [w[0][0], w[0][1], w[1][1], w[1][0]];
        let below = between(q[0], q[2], 0.5);
        let from = [below[0], below[1] - 5.0, below[2]];
        kit.panel(q, Some(from), concrete, [0.0, 0.0]);
    }
    kit.solid = solid;
}

/// Along the edge of the place, where nothing else closes it.
fn edge(kit: &mut Kit, survey: &Survey, gates: &[P2]) {
    let Some(site) = survey.of("site").next() else {
        return;
    };
    let mut ring = site.points.clone();
    ring.extend(site.points.first());
    let closed = |p: P2| {
        survey.drawn.iter().any(|d| {
            let room = match d.kind {
                "wall" | "fence" => SAME_M,
                "house" | "hall" => 0.6,
                _ => return false,
            };
            d.points.windows(2).any(|w| project(p, w[0], w[1]).1 < room)
        })
    };
    let mut run: Vec<P2> = Vec::new();
    let points = steps(&ring, gates);
    for w in points.windows(2) {
        let middle = lerp(w[0], w[1], 0.5);
        if closed(middle) || at_gate(gates, middle) {
            finish(kit, &mut run);
            continue;
        }
        if run.is_empty() {
            run.push(w[0]);
        }
        run.push(w[1]);
    }
    finish(kit, &mut run);
}

fn finish(kit: &mut Kit, run: &mut Vec<P2>) {
    if run.len() > 1 {
        kit.concrete_wall(run, 0.1, WALL_M, Tone::Beige);
    }
    run.clear();
}
