//! Who works around the planes: tugs, stairs, buses, trucks and trolleys, and the
//! planes that stay where they are.

use super::routes::{Parked, Stand, Trip, WHEELS_M, free, is_busy};
use super::shell::{glass, lit, paint, steel};
use super::survey::{Survey, TAXIWAY_HALF_M, Use, middle};
use crate::autodrome::kit::{Floor, Kit, Spot, Tone};
use crate::geo::{P2, add, dist, draw, hash, mul, right, sub, unit};
use std::f64::consts::{FRAC_PI_2, PI};

/// Of ten stands where no plane comes and goes, how many have one.
const FULL: f64 = 0.86;

/// The planes that stand at the gates and before the hangars.
pub fn parked(survey: &Survey, stands: &[Stand], trips: &[Trip], floor: &dyn Floor) -> Vec<Parked> {
    let mut out: Vec<Parked> = Vec::new();
    // Nobody stands where the wings of the others pass.
    let passes = |p: P2, room: f64| {
        let ways = trips.iter().flat_map(|t| [&t.arrive, &t.push, &t.leave]);
        ways.flatten().any(|q| dist(*q, p) < room)
    };
    for (i, s) in stands.iter().enumerate() {
        if is_busy(s) || draw(i as u64 + 71, 1) > FULL {
            continue;
        }
        let kind = u8::from(s.bridge.is_none() && draw(i as u64 + 71, 2) < 0.4);
        let at = add(s.nose, mul(s.way, -WHEELS_M));
        if free(&out, at, 33.0) && !passes(at, 36.0) {
            out.push(Parked {
                at,
                way: s.way,
                kind,
            });
        }
    }
    let busy: Vec<P2> = stands
        .iter()
        .filter(|s| is_busy(s))
        .map(|s| add(s.nose, mul(s.way, -WHEELS_M)))
        .collect();
    // The smaller aprons are for small planes, which stand in rows.
    for apron in &survey.aprons {
        let r = crate::geo::Rect::around(apron);
        let step = 21.0;
        let (nx, nz) = (
            ((r.max[0] - r.min[0]) / step) as usize + 1,
            ((r.max[1] - r.min[1]) / step) as usize + 1,
        );
        for k in 0..nx * nz {
            let seed = hash(k as u64 ^ (r.min[0] as i64 as u64) << 16);
            let p = [
                r.min[0] + ((k % nx) as f64 + 0.5) * step,
                r.min[1] + ((k / nx) as f64 + 0.5) * step,
            ];
            let ring = std::slice::from_ref(apron);
            let around = |d: f64| {
                (0..8).all(|i| {
                    let (sin, cos) = (std::f64::consts::TAU * f64::from(i) / 8.0).sin_cos();
                    crate::geo::inside(add(p, [d * cos, d * sin]), ring)
                })
            };
            if !floor.holds(p) || !around(9.5) || draw(seed, 1) < 0.25 {
                continue;
            }
            if survey.taxi(p).is_none_or(|t| t.2 < TAXIWAY_HALF_M + 12.0)
                || !free(&out, p, 20.0)
                || passes(p, 27.0)
                || out.iter().any(|q| q.kind < 2 && dist(q.at, p) < 34.0)
                || busy.iter().any(|q| dist(*q, p) < 40.0)
                || stands
                    .iter()
                    .any(|s| s.bridge.is_some() && dist(s.nose, p) < 50.0)
            {
                continue;
            }
            // Their tails to the nearest hangar.
            let hangars = survey.sheds.iter().filter(|s| s.used == Use::Hangar);
            let near = hangars
                .map(|s| middle(&s.ring))
                .min_by(|a, b| dist(*a, p).total_cmp(&dist(*b, p)));
            let way = near.map_or([0.0, 1.0], |m| unit(sub(p, m)));
            let turned = add(way, mul(right(way), 0.5 * (draw(seed, 2) - 0.5)));
            out.push(Parked {
                at: p,
                way: unit(turned),
                kind: 2,
            });
        }
    }
    out
}

fn wheels(kit: &mut Kit, s: &Spot, u: [f64; 2], half: f64, r: f64) {
    let black = paint(Tone::Black);
    for u in u {
        for v in [-half, half] {
            let w = v - 0.22 * v.signum();
            kit.tube(s.p(u, w, r), s.p(u, v, r), r, 8, black);
            for (at, inner) in [(v, 0.0), (w, 2.0 * v)] {
                let rim: Vec<_> = (0..8)
                    .map(|k| {
                        let (sin, cos) = (std::f64::consts::TAU * f64::from(k) / 8.0).sin_cos();
                        s.p(u + r * cos, at, r + r * sin)
                    })
                    .collect();
                kit.face(&rim, &[[0.0; 2]; 8], Some(s.p(u, inner, r)), black);
            }
        }
    }
}

/// Low, wide and heavy: it pushes planes.
fn tug(kit: &mut Kit, s: &Spot) {
    let yellow = paint(Tone::Yellow);
    kit.block(s, [-2.6, 2.6], [-1.3, 1.3], [0.35, 1.2], yellow);
    kit.block(s, [-2.4, -0.9], [-1.0, 1.0], [1.2, 2.0], glass());
    kit.block(s, [-2.5, -0.8], [-1.1, 1.1], [2.0, 2.1], yellow);
    kit.block(s, [-1.7, -1.5], [-0.2, 0.2], [2.1, 2.3], lit(Tone::Orange));
    wheels(kit, s, [-1.7, 1.7], 1.32, 0.5);
}

/// Three trolleys behind a small tractor.
fn bags(kit: &mut Kit, s: &Spot, seed: u64) {
    let white = paint(Tone::Bright);
    kit.block(s, [-1.3, 1.3], [-0.75, 0.75], [0.3, 0.95], white);
    kit.block(s, [-0.9, 0.2], [-0.7, 0.7], [1.65, 1.75], white);
    for v in [-0.65, 0.65] {
        for u in [-0.85, 0.15] {
            kit.tube(
                s.p(u, v, 0.95),
                s.p(u, v, 1.65),
                0.03,
                4,
                steel(Tone::Charcoal),
            );
        }
    }
    wheels(kit, s, [-0.85, 0.85], 0.78, 0.3);
    let tones = [
        Tone::Navy,
        Tone::Red,
        Tone::Charcoal,
        Tone::Teal,
        Tone::Beige,
    ];
    for k in 0..3 {
        let from = -3.6 - 3.3 * f64::from(k);
        let cart = Spot {
            at: add(s.at, mul(s.ahead, from)),
            ..*s
        };
        kit.block(
            &cart,
            [-1.3, 1.3],
            [-0.75, 0.75],
            [0.4, 0.55],
            steel(Tone::Silver),
        );
        kit.block(&cart, [-1.3, 1.3], [-0.78, 0.78], [1.75, 1.82], white);
        kit.block(&cart, [-1.3, -1.25], [-0.75, 0.75], [0.55, 1.75], white);
        for (n, u) in [-0.85, -0.1, 0.65].iter().enumerate() {
            let tone = tones[(draw(seed + k as u64, n as u64 + 3) * 5.0) as usize % 5];
            let high = 0.9 + 0.7 * draw(seed + k as u64, n as u64 + 9);
            kit.block(
                &cart,
                [u - 0.33, u + 0.33],
                [-0.6, 0.6],
                [0.55, high],
                paint(tone),
            );
        }
        wheels(kit, &cart, [-0.9, 0.9], 0.78, 0.22);
        kit.tube(
            cart.p(1.3, 0.0, 0.42),
            cart.p(2.1, 0.0, 0.42),
            0.04,
            4,
            steel(Tone::Charcoal),
        );
    }
}

/// A lorry whose box goes up to the door of the kitchen.
fn lorry(kit: &mut Kit, s: &Spot, tone: Tone) {
    let body = paint(tone);
    kit.block(s, [1.6, 3.6], [-1.15, 1.15], [0.5, 1.5], body);
    kit.block(s, [1.7, 3.5], [-1.1, 1.1], [1.5, 2.3], glass());
    kit.block(s, [1.6, 3.55], [-1.15, 1.15], [2.3, 2.45], body);
    kit.block(s, [-3.6, 1.4], [-1.2, 1.2], [1.0, 3.3], paint(Tone::Bright));
    kit.block(s, [-3.6, 1.4], [-1.215, 1.215], [1.5, 1.9], body);
    kit.block(
        s,
        [-3.6, 3.4],
        [-0.5, 0.5],
        [0.55, 0.95],
        paint(Tone::Charcoal),
    );
    wheels(kit, s, [-2.4, 2.5], 1.16, 0.48);
}

/// Stairs on wheels, for who boards from the apron.
fn stairs(kit: &mut Kit, s: &Spot) {
    let white = paint(Tone::Bright);
    let steps = 14;
    for k in 0..steps {
        let t = f64::from(k) / f64::from(steps);
        let (u, w) = (-3.0 + 5.4 * t, 0.6 + 2.8 * t);
        kit.block(
            s,
            [u, u + 0.4],
            [-0.75, 0.75],
            [w, w + 0.06],
            steel(Tone::Silver),
        );
    }
    kit.block(
        s,
        [2.3, 3.6],
        [-0.85, 0.85],
        [3.3, 3.42],
        steel(Tone::Silver),
    );
    for v in [-0.8, 0.8] {
        kit.tube(s.p(-3.0, v, 0.55), s.p(2.4, v, 3.35), 0.07, 4, white);
        kit.tube(s.p(-3.0, v, 1.6), s.p(2.4, v, 4.4), 0.04, 4, white);
        kit.tube(s.p(2.4, v, 4.4), s.p(3.6, v, 4.4), 0.04, 4, white);
        for (u, w) in [(-3.0, 0.55), (-0.3, 1.95), (2.4, 3.35), (3.6, 3.35)] {
            kit.tube(s.p(u, v, w), s.p(u, v, w + 1.05), 0.04, 4, white);
        }
        kit.tube(
            s.p(2.0, v, 0.4),
            s.p(2.6, v, 3.35),
            0.08,
            4,
            steel(Tone::Charcoal),
        );
    }
    kit.block(
        s,
        [-3.2, 2.8],
        [-0.7, 0.7],
        [0.35, 0.6],
        paint(Tone::Yellow),
    );
    wheels(kit, s, [-2.3, 2.0], 0.8, 0.35);
}

/// The wide low bus of the apron.
fn bus(kit: &mut Kit, s: &Spot) {
    let white = paint(Tone::Bright);
    kit.block(s, [-6.5, 6.5], [-1.45, 1.45], [0.3, 1.1], white);
    kit.block(s, [-6.45, 6.45], [-1.42, 1.42], [1.1, 2.4], glass());
    kit.block(s, [-6.5, 6.5], [-1.45, 1.45], [2.4, 2.95], white);
    kit.block(
        s,
        [-6.51, 6.51],
        [-1.46, 1.46],
        [0.55, 0.75],
        paint(Tone::Orange),
    );
    for u in [-4.6, -1.6, 1.6, 4.6] {
        kit.block(s, [u - 0.06, u + 0.06], [-1.46, 1.46], [1.1, 2.4], white);
    }
    wheels(kit, s, [-3.9, 4.1], 1.4, 0.48);
}

pub fn build(kit: &mut Kit, stands: &[Stand], parked: &[Parked]) {
    for (i, stand) in stands.iter().enumerate() {
        let seed = 9_000 + i as u64 * 17;
        let nose = Spot {
            at: stand.nose,
            y: kit.ground(stand.nose),
            ahead: stand.way,
        };
        // Metres from the nose, ahead and to the right of the plane.
        let place = |kit: &Kit, u: f64, v: f64, turn: f64| {
            let p = nose.p(u, v, 0.0);
            let at = [p[0], p[2]];
            let (sin, cos) = turn.sin_cos();
            let ahead = add(mul(stand.way, cos), mul(right(stand.way), sin));
            Spot {
                at,
                y: kit.ground(at),
                ahead,
            }
        };
        let there = parked
            .iter()
            .any(|p| p.kind < 2 && dist(p.at, add(stand.nose, mul(stand.way, -WHEELS_M))) < 2.0);
        let s = place(kit, 6.5, 0.6, PI);
        tug(kit, &s);
        // They wait beside the stand, clear of the wings of who comes in.
        let s = place(kit, -1.0, 13.0, 3.0 + 0.3 * draw(seed, 1));
        bags(kit, &s, seed);
        if there {
            let s = place(kit, -13.0, 4.7, 1.5);
            lorry(kit, &s, [Tone::Navy, Tone::Red, Tone::Teal][i % 3]);
            if stand.bridge.is_none() {
                let s = place(kit, -5.0, -6.0, FRAC_PI_2);
                stairs(kit, &s);
            }
        }
        if stand.bridge.is_none() && draw(seed, 5) < 0.3 {
            let s = place(kit, 2.0, -12.0, 0.1);
            bus(kit, &s);
        }
        for (u, v) in [(1.8, 0.0), (-9.0, 18.4), (-9.0, -18.4)] {
            let c = place(kit, u, v, 0.0);
            kit.block(
                &c,
                [-0.2, 0.2],
                [-0.2, 0.2],
                [0.0, 0.05],
                paint(Tone::Orange),
            );
            kit.tube(
                c.p(0.0, 0.0, 0.05),
                c.p(0.0, 0.0, 0.7),
                0.09,
                6,
                paint(Tone::Orange),
            );
        }
    }
}
