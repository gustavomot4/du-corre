//! Before the terminal: the footbridge over the avenue, with its orange sides and the
//! round ramp, and the taxis at the kerb.

use super::shell::{glass, lit, paint, steel};
use super::survey::Survey;
use crate::autodrome::kit::{Kit, P3, Part, Spot, Tone, look};
use crate::geo::{P2, add, dist, lerp, mul, right, sub, unit};

/// Over the asphalt, and how wide and tall it is.
const CLEAR_M: f64 = 5.7;
const HALF_M: f64 = 1.7;
const SIDE_M: f64 = 1.25;
const ROOF_M: f64 = 2.7;
const RAMP_M: f64 = 4.4;
const RAMP_WIDE_M: f64 = 1.9;
/// Between two posts of its roof.
const BAY_M: f64 = 4.0;

pub fn build(kit: &mut Kit, survey: &Survey) {
    if let [a, b, ..] = survey.footbridge[..] {
        // From the terminal over the avenue.
        let (east, west) = if a[0] > b[0] { (a, b) } else { (b, a) };
        footbridge(kit, east, west);
    }
}

fn footbridge(kit: &mut Kit, east: P2, west: P2) {
    let long = dist(east, west);
    let way = unit(sub(west, east));
    let road = (0..=20).map(|k| kit.ground(lerp(east, west, f64::from(k) / 20.0)));
    let deck = road.fold(f64::MIN, f64::max) + CLEAR_M;
    let s = Spot {
        at: east,
        y: deck,
        ahead: way,
    };
    let orange = paint(Tone::Orange);
    let bare = look(Part::Concrete, 0, Tone::Beige);
    let grey = steel(Tone::Silver);
    kit.far = true;
    kit.block(
        &s,
        [0.0, long],
        [-HALF_M, HALF_M],
        [-0.45, 0.0],
        steel(Tone::Charcoal),
    );
    for v in [-HALF_M, HALF_M] {
        kit.block(
            &s,
            [0.0, long],
            [v - 0.05, v + 0.05],
            [-0.55, SIDE_M],
            orange,
        );
    }
    kit.block(
        &s,
        [-0.3, long + 0.3],
        [-HALF_M - 0.35, HALF_M + 0.35],
        [ROOF_M, ROOF_M + 0.12],
        grey,
    );
    kit.far = false;
    let bays = (long / BAY_M).round();
    for k in 0..=bays as usize {
        let u = long * k as f64 / bays;
        for v in [-HALF_M, HALF_M] {
            kit.tube(s.p(u, v, -0.5), s.p(u, v, ROOF_M), 0.06, 6, grey);
            if k < bays as usize {
                // Every panel has a frame, and wire above it.
                let next = long * (k + 1) as f64 / bays;
                let out = v + 0.06 * v.signum();
                kit.tube(s.p(u, out, SIDE_M), s.p(next, out, SIDE_M), 0.05, 4, grey);
                let q = [
                    s.p(u, v, SIDE_M),
                    s.p(next, v, SIDE_M),
                    s.p(next, v, ROOF_M),
                    s.p(u, v, ROOF_M),
                ];
                kit.panel(q, None, look(Part::Fence, 1, Tone::Silver), [u, 0.0]);
            }
        }
        if k % 3 == 1 {
            let p = s.p(u, 0.0, 0.0);
            kit.light([p[0], p[2]], deck + ROOF_M - 0.1);
        }
    }
    // Its legs: at both pavements and between the two carriageways.
    kit.solid = true;
    for u in [1.0, long * 0.5, long - 1.0] {
        let p = s.p(u, 0.0, 0.0);
        let ground = kit.ground([p[0], p[2]]) - 0.4;
        let leg = Spot {
            y: ground,
            at: [p[0], p[2]],
            ahead: way,
        };
        kit.far = true;
        kit.block(
            &leg,
            [-0.4, 0.4],
            [-0.8, 0.8],
            [0.0, deck - 0.45 - ground],
            bare,
        );
        kit.far = false;
    }
    kit.solid = false;
    ramp(kit, &s, long, deck, bare, orange);
    lift(kit, &s, deck);
}

/// It goes round and down to the pavement across the avenue.
fn ramp(kit: &mut Kit, s: &Spot, long: f64, deck: f64, bare: [u8; 4], orange: [u8; 4]) {
    let centre = s.p(long + 0.4, RAMP_M + HALF_M * 0.2, 0.0);
    let m = [centre[0], centre[2]];
    let ground = kit.ground(m);
    let (inner, outer) = (RAMP_M - RAMP_WIDE_M, RAMP_M);
    let turns = 2.25;
    let steps = 60;
    let place = |k: usize, r: f64, w: f64| -> P3 {
        let t = k as f64 / f64::from(steps);
        let turn = -std::f64::consts::FRAC_PI_2 + t * turns * std::f64::consts::TAU;
        let (sin, cos) = turn.sin_cos();
        let q = add(m, add(mul(s.ahead, r * cos), mul(right(s.ahead), r * sin)));
        [q[0], deck + (ground + 0.15 - deck) * t + w, q[1]]
    };
    kit.far = true;
    for k in 0..steps as usize {
        let below = Some(place(k, (inner + outer) / 2.0, -9.0));
        let above = Some(place(k, (inner + outer) / 2.0, 9.0));
        let strip = |w: f64| {
            [
                place(k, inner, w),
                place(k + 1, inner, w),
                place(k + 1, outer, w),
                place(k, outer, w),
            ]
        };
        kit.panel(strip(0.0), below, bare, [0.0, 0.0]);
        kit.panel(strip(-0.25), above, bare, [0.0, 0.0]);
        for (r, towards, color) in [(outer, 0.0, orange), (inner, 9.0, bare)] {
            for (from, face) in [
                (place(k, towards, 0.4), r),
                (place(k, 9.0 - towards, 0.4), r - 0.08),
            ] {
                let q = [
                    place(k, face, -0.25),
                    place(k + 1, face, -0.25),
                    place(k + 1, face, 1.05),
                    place(k, face, 1.05),
                ];
                kit.panel(q, Some(from), color, [0.0, 0.0]);
            }
        }
    }
    kit.solid = true;
    kit.tube(
        [m[0], ground - 0.4, m[1]],
        [m[0], deck + 0.9, m[1]],
        0.55,
        12,
        bare,
    );
    kit.solid = false;
    kit.far = false;
}

/// A glass lift at the terminal.
fn lift(kit: &mut Kit, s: &Spot, deck: f64) {
    let p = s.p(-1.6, 0.0, 0.0);
    let ground = kit.ground([p[0], p[2]]) - 0.2;
    let tower = Spot {
        at: [p[0], p[2]],
        y: ground,
        ahead: s.ahead,
    };
    let top = deck - ground + 3.4;
    kit.far = true;
    kit.solid = true;
    kit.block(&tower, [-1.3, 1.3], [-1.3, 1.3], [0.0, top], glass());
    kit.solid = false;
    for u in [-1.3, 1.3] {
        for v in [-1.3, 1.3] {
            kit.block(
                &tower,
                [u - 0.1, u + 0.1],
                [v - 0.1, v + 0.1],
                [0.0, top],
                paint(Tone::Bright),
            );
        }
    }
    kit.block(
        &tower,
        [-1.5, 1.5],
        [-1.5, 1.5],
        [top, top + 0.3],
        paint(Tone::Bright),
    );
    kit.far = false;
    kit.block(
        &tower,
        [1.31, 1.36],
        [-0.5, 0.5],
        [2.3, 2.7],
        lit(Tone::Ice),
    );
}
