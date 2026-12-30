//! What stands along the runway and around the stands: the great arches of
//! light, the towers of the judges, the boxes, the fence and its gates.

use super::shapes::{Side, Site};
use super::stands::SECTORS;
use crate::autodrome::kit::{Part, Tone, look};
use crate::geo::{P2, add, dist, lerp, mul, right, sub, unit};

/// Where the pairs of arches are, metres along the runway.
const ARCHES: [f64; 8] = [-9.0, 88.5, 170.9, 262.0, 289.0, 431.0, 528.0, 588.0];
/// The towers of the judges and the side of the runway each is on.
const TOWERS: [(f64, Side); 5] = [
    (84.0, -1.0),
    (171.0, 1.0),
    (268.0, -1.0),
    (433.0, 1.0),
    (411.0, -1.0),
];
pub const RUNWAY_HALF_M: f64 = 7.0;
/// Where a rail keeps the public off the runway.
const RAIL_M: f64 = 8.1;

pub fn build(site: &mut Site) {
    for u in ARCHES {
        for side in [-1.0, 1.0] {
            arch(site, u, side);
        }
    }
    for (u, side) in TOWERS {
        judges(site, u, side);
    }
    boxes(site);
    toilets(site);
}

/// Steel, as wide as a person is tall at its foot: up beside the stands and
/// over them, to hold its lamps above the runway.
fn arch(site: &mut Site, u: f64, side: Side) {
    const STEPS: usize = 14;
    const FOOT_M: f64 = 25.5;
    const REACH_M: f64 = 15.0;
    const HIGH_M: f64 = 24.5;
    let white = look(Part::Steel, 0, Tone::White);
    let at = |t: f64| -> P2 {
        let turn = t * 1.72;
        [
            side * (FOOT_M - REACH_M * (1.0 - turn.cos()) / 1.149),
            HIGH_M * turn.sin(),
        ]
    };
    let mut inner = Vec::new();
    let mut outer = Vec::new();
    for k in 0..=STEPS {
        let t = k as f64 / STEPS as f64;
        let (a, b) = (at((t - 0.02).max(0.0)), at(t + 0.02));
        let n = right(unit(sub(b, a)));
        let half = 0.62 - 0.38 * t;
        inner.push(add(at(t), mul(n, half)));
        outer.push(add(at(t), mul(n, -half)));
    }
    let half = 0.42;
    site.kit.far = true;
    site.rib([u - half, u + half], &inner, &outer, white);
    let tip = at(1.0);
    let dark = look(Part::Steel, 0, Tone::Charcoal);
    let lamp = look(Part::Paint, 1, Tone::Bright);
    // From afar, one bright box.
    let v = tip[0] - side;
    site.kit.near = false;
    site.block(
        [u - 2.6, u + 2.6],
        [v - 0.9, v + 0.9],
        [tip[1] - 0.9, tip[1] - 0.2],
        lamp,
    );
    site.kit.near = true;
    site.kit.far = false;
    for (row, w) in [(0.0, tip[1] + 0.1), (1.3, tip[1] - 0.9)] {
        let v = tip[0] - side * (0.4 + row);
        site.tube([u - 2.6, v, w], [u + 2.6, v, w], 0.08, 4, white);
        for k in -2..=2 {
            let m = u + f64::from(k) * 1.15;
            let v = [v - 0.32, v + 0.32];
            site.block([m - 0.36, m + 0.36], v, [w - 0.42, w - 0.05], dark);
            site.block([m - 0.3, m + 0.3], v, [w - 0.5, w - 0.42], lamp);
        }
    }
    let base = look(Part::Concrete, 0, Tone::Grey);
    let v = side * FOOT_M;
    site.block([u - 1.0, u + 1.0], [v - 1.0, v + 1.0], [0.0, 0.5], base);
    site.stop([u - 0.8, v], [u + 0.8, v], 3.0);
    site.stop([u, v - 0.8], [u, v + 0.8], 3.0);
}

/// Three white storeys where the juries sit.
fn judges(site: &mut Site, u: f64, side: Side) {
    let white = look(Part::Paint, 0, Tone::White);
    let glass = look(Part::Glazing, 0, Tone::Black);
    let v = [side * 9.0, side * 12.6];
    let v = [v[0].min(v[1]), v[0].max(v[1])];
    let u = [u - 1.8, u + 1.8];
    // From afar, one white box.
    site.kit.far = true;
    site.kit.near = false;
    site.block(u, v, [0.0, 9.25], white);
    site.kit.near = true;
    site.kit.far = false;
    for floor in 0..3 {
        let w = f64::from(floor) * 3.0;
        site.block(u, v, [w, w + 1.15], white);
        let inner = [[u[0] + 0.12, u[1] - 0.12], [v[0] + 0.12, v[1] - 0.12]];
        site.block(inner[0], inner[1], [w + 1.15, w + 2.45], glass);
        site.block(u, v, [w + 2.45, w + 3.0], white);
        for a in u {
            for b in v {
                let (a, b) = (
                    a.clamp(u[0] + 0.15, u[1] - 0.15),
                    b.clamp(v[0] + 0.15, v[1] - 0.15),
                );
                site.block(
                    [a - 0.15, a + 0.15],
                    [b - 0.15, b + 0.15],
                    [w + 1.15, w + 2.45],
                    white,
                );
            }
        }
    }
    site.block(
        [u[0] - 0.15, u[1] + 0.15],
        [v[0] - 0.15, v[1] + 0.15],
        [9.0, 9.25],
        white,
    );
    for v in v {
        site.stop([u[0], v], [u[1], v], 4.0);
    }
    for u in u {
        site.stop([u, v[0]], [u, v[1]], 4.0);
    }
}

/// The places on the level of the runway, before the stands: a rail with a blue
/// edge and thin rails between one box and the next.
fn boxes(site: &mut Site) {
    let floor = look(Part::Concrete, 0, Tone::Grey);
    let blue = look(Part::Paint, 0, Tone::Navy);
    let rail = look(Part::Steel, 0, Tone::Silver);
    let mut lines: Vec<(P2, Side, f64)> = Vec::new();
    for u in SECTORS {
        lines.push((u, 1.0, 14.0));
        lines.push((u, -1.0, 13.9));
    }
    lines.push(([298.0, 422.0], 1.0, 13.0));
    for (u, side, back) in lines {
        let v = |a: f64, b: f64| {
            let (a, b) = (side * a, side * b);
            [a.min(b), a.max(b)]
        };
        site.kit.far = true;
        site.block(u, v(RAIL_M + 0.1, back), [-0.4, 0.45], floor);
        site.block(u, v(RAIL_M, RAIL_M + 0.1), [0.0, 1.25], blue);
        let white = look(Part::Paint, 0, Tone::White);
        site.block(u, v(RAIL_M - 0.02, RAIL_M + 0.12), [1.25, 1.33], white);
        site.kit.far = false;
        let count = ((u[1] - u[0]) / 4.0).round();
        for k in 0..=count as usize {
            let at = u[0] + (u[1] - u[0]) * k as f64 / count;
            for w in [0.95, 1.45] {
                let [a, b] = [side * (RAIL_M + 0.1), side * (back - 0.3)];
                site.tube([at, a, w], [at, b, w], 0.03, 4, rail);
            }
            let post = side * (RAIL_M + 0.1 + (back - RAIL_M) / 2.0);
            site.tube([at, post, 0.45], [at, post, 1.45], 0.03, 4, rail);
        }
        site.stop([u[0], side * RAIL_M], [u[1], side * RAIL_M], 1.4);
        for end in u {
            site.stop([end, side * RAIL_M], [end, side * back], 1.4);
        }
    }
}

/// Small houses with round ends, green and white, behind the stands.
fn toilets(site: &mut Site) {
    const PLACES: [P2; 9] = [
        [18.0, -37.4],
        [104.6, -39.2],
        [147.2, -38.8],
        [194.6, -39.9],
        [236.8, -38.8],
        [61.3, 31.6],
        [149.0, 34.0],
        [195.5, 33.8],
        [237.7, 34.2],
    ];
    let wall = look(Part::Paint, 0, Tone::Ice);
    let roof = look(Part::Concrete, 0, Tone::Grey);
    for [u, v] in PLACES {
        let ring: Vec<P2> = (0..16)
            .map(|k| {
                let turn = f64::from(k) / 16.0 * std::f64::consts::TAU;
                let end = if turn.cos() > 0.0 { 3.4 } else { -3.4 };
                [u + end + 2.45 * turn.cos(), v + 2.45 * turn.sin()]
            })
            .collect();
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let q = [
                [a[0], a[1], 0.0],
                [b[0], b[1], 0.0],
                [b[0], b[1], 3.3],
                [a[0], a[1], 3.3],
            ];
            site.panel(q, [u, v, 1.0], wall, [0.0, 0.0]);
            let q = [
                [a[0], a[1], 3.3],
                [b[0], b[1], 3.3],
                [u, v, 3.31],
                [u, v, 3.31],
            ];
            site.panel(q, [u, v, 0.0], roof, [0.0, 0.0]);
        }
        let shut = look(Part::Shutter, 0, Tone::Teal);
        for end in [-2.0, 2.0] {
            site.block(
                [u + end - 0.5, u + end + 0.5],
                [v - 2.5, v + 2.5],
                [0.0, 2.2],
                shut,
            );
        }
        for (a, b) in [([u - 5.0, v], [u + 5.0, v]), ([u, v - 2.4], [u, v + 2.4])] {
            site.stop(a, b, 3.0);
        }
    }
}

/// A gate in the fence: metres along it, the letter of the sector and a number.
pub struct Gate {
    pub at: f64,
    pub label: &'static str,
    /// Open, for who comes in by car.
    pub wide: bool,
}

/// The green fence along `line`, given in the measures of the runway, with
/// upright bars that bend outwards at the top, and the gates below their vaults
/// of green cloth. The place inside is to the right.
pub fn fence(site: &mut Site, line: &[P2], gates: &[Gate]) {
    const HIGH_M: f64 = 2.6;
    let bars = look(Part::Bars, 0, Tone::Teal);
    let post = look(Part::Steel, 0, Tone::Teal);
    let foot = look(Part::Concrete, 0, Tone::Grey);
    let mut from = 0.0;
    for w in line.windows(2) {
        let long = dist(w[0], w[1]);
        let count = (long / 3.0).round().max(1.0);
        for k in 0..count as usize {
            let (s, e) = (k as f64 / count, (k + 1) as f64 / count);
            let (a, b) = (lerp(w[0], w[1], s), lerp(w[0], w[1], e));
            let middle = from + long * (s + e) / 2.0;
            let open = gates
                .iter()
                .any(|g| (g.at - middle).abs() < if g.wide { 5.2 } else { 1.6 });
            site.tube(
                [a[0], a[1], 0.0],
                [a[0], a[1], HIGH_M + 0.1],
                0.045,
                4,
                post,
            );
            if open {
                continue;
            }
            let q = [
                [a[0], a[1], 0.12],
                [b[0], b[1], 0.12],
                [b[0], b[1], HIGH_M],
                [a[0], a[1], HIGH_M],
            ];
            let q = q.map(|p| site.p(p));
            let m = dist(a, b);
            let uv = [[0.0, 0.0], [m, 0.0], [m, HIGH_M], [0.0, HIGH_M]];
            site.kit.face(&q, &uv, None, bars);

            site.stop(a, b, 2.4);
        }
        // The low kerb it stands on.
        let way = unit(sub(w[1], w[0]));
        let side = mul(right(way), 0.12);
        let corners = [
            sub(w[0], side),
            sub(w[1], side),
            add(w[1], side),
            add(w[0], side),
        ];
        let top = corners.map(|p| [p[0], p[1], 0.12]);
        let heart = lerp(w[0], w[1], 0.5);
        site.panel(top, [heart[0], heart[1], -5.0], foot, [0.0, 0.5]);
        for (a, b) in [(0, 1), (2, 3)] {
            let (a, b) = (corners[a], corners[b]);
            let q = [
                [a[0], a[1], -0.4],
                [b[0], b[1], -0.4],
                [b[0], b[1], 0.12],
                [a[0], a[1], 0.12],
            ];
            site.panel(q, [heart[0], heart[1], -0.1], foot, [0.0, 0.0]);
        }
        for g in gates {
            if (from..from + long).contains(&g.at) {
                gate(site, lerp(w[0], w[1], (g.at - from) / long), way, g);
            }
        }
        from += long;
    }
}

fn gate(site: &mut Site, at: P2, way: P2, g: &Gate) {
    let cloth = look(Part::Cloth, 2, Tone::Green);
    let post = look(Part::Steel, 0, Tone::Silver);
    let half = if g.wide { 5.2 } else { 1.7 };
    let deep = 4.6;
    let out = mul(right(way), -1.0);
    let place = |along: f64, away: f64| add(at, add(mul(way, along), mul(out, away)));
    if !g.wide {
        const PARTS: usize = 8;
        let arc = |k: usize| {
            let turn = std::f64::consts::PI * k as f64 / PARTS as f64;
            [-half * 1.25 * turn.cos(), 2.7 + 1.25 * turn.sin()]
        };
        for k in 0..PARTS {
            let (a, b) = (arc(k), arc(k + 1));
            let corner = |p: P2, away: f64| {
                let q = place(p[0], away);
                [q[0], q[1], p[1]]
            };
            let heart = place(0.0, 0.0);
            site.panel(
                [
                    corner(a, -1.0),
                    corner(a, deep),
                    corner(b, deep),
                    corner(b, -1.0),
                ],
                [heart[0], heart[1], 2.5],
                cloth,
                [0.0, 0.0],
            );
        }
        for along in [-half * 1.25, half * 1.25] {
            for away in [-0.9, deep - 0.1] {
                let q = place(along, away);
                site.tube([q[0], q[1], 0.0], [q[0], q[1], 2.7], 0.05, 5, post);
            }
        }
    }
    // The board with the letter of the sector.
    let q = place(half + 1.2, 0.15);
    site.tube([q[0], q[1], 0.0], [q[0], q[1], 4.0], 0.05, 5, post);
    let face = place(half + 0.45, 0.22);
    let foot = site.p([face[0], face[1], 2.9]);
    let far = {
        let e = place(half + 1.95, 0.22);
        site.p([e[0], e[1], 2.9])
    };
    let up = |p: [f64; 3], h: f64| [p[0], p[1] + h, p[2]];
    let behind = {
        let e = place(half + 1.2, -4.0);
        site.p([e[0], e[1], 3.4])
    };
    let white = look(Part::Paint, 1, Tone::White);
    site.kit.panel(
        [foot, far, up(far, 1.1), up(foot, 1.1)],
        Some(behind),
        white,
        [0.0, 0.0],
    );
    // Read from outside, from left to right.
    let (a, b) = (far, foot);
    let read = unit([b[0] - a[0], b[2] - a[2]]);
    let front = right(read);
    let start = [
        a[0] + read[0] * 0.14 + front[0] * 0.02,
        a[1] + 0.3,
        a[2] + read[1] * 0.14 + front[1] * 0.02,
    ];
    let red = look(Part::Paint, 1, Tone::Red);
    site.kit.write(g.label, start, read, 0.5, red);
}
