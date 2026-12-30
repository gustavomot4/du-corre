//! What stands on the airfield: the beds that stop a plane at the ends of the long
//! runway, on their steel, the lights, the boards, the wall around it all and what
//! grows there.

use dc_world::PropKind;

use super::shell::{lit, paint, sides, steel};
use super::survey::{RUNWAY_HALF_M, Runway, Survey, TAXIWAY_HALF_M};
use crate::autodrome::kit::{Floor, Kit, P3, Part, Spot, Tone, look};
use crate::geo::{P2, add, dist, draw, inside, lerp, mul, project, right, sub, unit};

/// Length of the bed at each end and half of its width.
const BED_M: [f64; 2] = [72.0, 64.0];
const BED_HALF_M: f64 = 23.7;
/// Asphalt left between the runway and the bed.
const GAP_M: f64 = 6.0;
/// The slab around the blocks, and the trusses that carry it.
const RIM_M: f64 = 2.2;
const TRUSS_M: f64 = 3.0;
const BAY_M: f64 = 12.0;

const WALL_M: f64 = 2.6;
const LAMPS_M: f64 = 60.0;

pub fn build(kit: &mut Kit, survey: &Survey, floor: &dyn Floor) {
    for (i, runway) in survey.runways.iter().enumerate() {
        if i == 0 {
            for south in [false, true] {
                bed(kit, runway, south, floor);
            }
            gantry(kit, runway, floor);
        }
        lamps(kit, runway);
        slope_lights(kit, runway);
    }
    blue(kit, survey, floor);
    boards(kit, survey);
    sock(kit, survey);
    beacon(kit, survey);
    fence(kit, survey);
    masts(kit, survey, floor);
    trees(kit, survey, floor);
}

/// A runway seen from one end, `s` metres before it.
fn before(runway: &Runway, south: bool, s: f64, lat: f64) -> P2 {
    if south {
        runway.at(runway.long + s, -lat)
    } else {
        runway.at(-s, lat)
    }
}

/// Blocks of light concrete that give way under the wheels of a plane that did not
/// stop, on a platform of blue steel over the bank.
fn bed(kit: &mut Kit, runway: &Runway, south: bool, floor: &dyn Floor) {
    let long = BED_M[usize::from(south)];
    let end = if south { runway.long } else { 0.0 };
    let inner = runway.at(if south { end - 20.0 } else { 20.0 }, 0.0);
    let top = kit.ground(inner) - 0.05;
    let at = |s: f64, lat: f64, w: f64| {
        let p = before(runway, south, s, lat);
        [p[0], top + w, p[1]]
    };
    let slab = paint(Tone::Silver);
    let teal = look(Part::Concrete, 0, Tone::Ice);
    let (from, to) = (GAP_M, GAP_M + long);
    let half = BED_HALF_M;
    let below = Some(at(to / 2.0, 0.0, -20.0));
    kit.far = true;
    kit.solid = true;
    // The platform around the bed, level with the runway.
    let (near, far, wide) = (-1.0, to + RIM_M, half + RIM_M);
    for (s, lat) in [
        ([near, from], [-wide, wide]),
        ([to, far], [-wide, wide]),
        ([from, to], [-wide, -half]),
        ([from, to], [half, wide]),
    ] {
        let q = [
            at(s[0], lat[0], 0.02),
            at(s[1], lat[0], 0.02),
            at(s[1], lat[1], 0.02),
            at(s[0], lat[1], 0.02),
        ];
        kit.panel(q, below, slab, [0.0, 0.0]);
    }
    // The blocks rise a little towards the end.
    let rise = |s: f64| 0.12 + 0.50 * ((s - from) / 26.0).clamp(0.0, 1.0);
    let rows = (long / 6.0) as usize;
    for k in 0..rows {
        let (a, b) = (
            from + long * k as f64 / rows as f64,
            from + long * (k + 1) as f64 / rows as f64,
        );
        let q = [
            at(a, -half, rise(a)),
            at(b, -half, rise(b)),
            at(b, half, rise(b)),
            at(a, half, rise(a)),
        ];
        kit.panel(q, below, teal, [0.0, a]);
    }
    for (a, b) in [
        ((from, -half), (from, half)),
        ((to, -half), (to, half)),
        ((from, -half), (to, -half)),
        ((from, half), (to, half)),
    ] {
        let q = [
            at(a.0, a.1, 0.0),
            at(b.0, b.1, 0.0),
            at(b.0, b.1, rise(b.0)),
            at(a.0, a.1, rise(a.0)),
        ];
        kit.panel(q, Some(at((from + to) / 2.0, 0.0, 0.1)), teal, [0.0, 0.0]);
    }
    kit.solid = false;
    // Yellow arrowheads across it: nobody rolls here.
    let yellow = paint(Tone::Yellow);
    let mut tip = from + 6.0;
    while tip + 24.0 < to {
        for side in [-1.0, 1.0] {
            let n = 4;
            for k in 0..n {
                let (u, v) = (k as f64 / f64::from(n), f64::from(k + 1) / f64::from(n));
                let place = |t: f64, more: f64| {
                    let s = tip + 21.0 * t + more;
                    at(s, side * 21.0 * t, rise(s) + 0.02)
                };
                let q = [place(u, 0.0), place(v, 0.0), place(v, 1.6), place(u, 1.6)];
                kit.face(&q, &[[0.0; 2]; 4], below, yellow);
            }
        }
        tip += 15.0;
    }
    // The edge of the slab and what holds it up.
    let blue = steel(Tone::Navy);
    let edge = [(near, -wide), (far, -wide), (far, wide), (near, wide)];
    for w in edge.windows(2) {
        let ((a, la), (b, lb)) = (w[0], w[1]);
        let q = [
            at(a, la, -0.9),
            at(b, lb, -0.9),
            at(b, lb, 0.35),
            at(a, la, 0.35),
        ];
        kit.panel(
            q,
            Some(at(to / 2.0, 0.0, 0.0)),
            look(Part::Concrete, 0, Tone::Grey),
            [0.0, 0.0],
        );
        let (p, q) = (at(a, la * 0.94, -0.9), at(b, lb * 0.94, -0.9));
        kit.truss(p, q, [0.0, -TRUSS_M, 0.0], Tone::Navy);
        for low in [0.0, -TRUSS_M] {
            let move_down = |p: P3| [p[0], p[1] + low, p[2]];
            kit.tube(move_down(p), move_down(q), 0.16, 4, blue);
        }
    }
    let under = [
        at(near, -wide, -0.9),
        at(far, -wide, -0.9),
        at(far, wide, -0.9),
        at(near, wide, -0.9),
    ];
    kit.panel(under, Some(at(to / 2.0, 0.0, 9.0)), slab, [0.0, 0.0]);
    let bays = (far / BAY_M).ceil();
    for k in 0..=bays as usize {
        let s = (far - 1.6) * k as f64 / bays;
        kit.truss(
            at(s, -wide * 0.94, -0.9),
            at(s, wide * 0.94, -0.9),
            [0.0, -TRUSS_M, 0.0],
            Tone::Navy,
        );
        for lat in [-0.92, -0.46, 0.0, 0.46, 0.92] {
            let p = at(s, wide * lat, -0.9 - TRUSS_M);
            let ground = kit.ground([p[0], p[2]]) - 0.5;
            // None stands outside the wall.
            let room = [-1.2, 1.2].iter().all(|d| floor.holds([p[0] + d, p[2]]));
            if ground < p[1] + TRUSS_M && room {
                let bottom = [p[0], ground, p[2]];
                let stout = ground < p[1] - 1.5;
                kit.solid = stout;
                kit.tube(
                    bottom,
                    [p[0], p[1] + TRUSS_M, p[2]],
                    if stout { 0.42 } else { 0.2 },
                    8,
                    blue,
                );
                kit.solid = false;
            }
        }
    }
    kit.far = false;
    // A row of red lamps at the end, as at both ends of every runway.
    for k in 0..12 {
        let lat = -wide + 2.0 * wide * (f64::from(k) + 0.5) / 12.0;
        lamp(kit, at(far - 0.6, lat, 0.35), Tone::Red, 0.14);
    }
}

/// A low lamp on the ground.
fn lamp(kit: &mut Kit, p: P3, tone: Tone, r: f64) {
    let s = Spot {
        at: [p[0], p[2]],
        y: p[1],
        ahead: [1.0, 0.0],
    };
    kit.block(&s, [-r, r], [-r, r], [0.0, 2.0 * r], lit(tone));
}

fn lamps(kit: &mut Kit, runway: &Runway) {
    let n = (runway.long / LAMPS_M) as usize;
    for k in 0..=n {
        let s = runway.long * k as f64 / n as f64;
        for lat in [-1.0, 1.0] {
            let p = runway.at(s, lat * (RUNWAY_HALF_M + 1.5));
            let y = kit.ground(p);
            // The last stretch is yellow for who takes off to the south.
            let tone = if s > runway.long - 600.0 {
                Tone::Yellow
            } else {
                Tone::White
            };
            lamp(kit, [p[0], y, p[1]], tone, 0.11);
        }
    }
    for south in [false, true] {
        let zero = runway.displaced[usize::from(south)];
        for k in 0..16 {
            let lat = -21.0 + 2.8 * f64::from(k);
            let p = before(runway, south, -zero, lat);
            let y = kit.ground(p);
            lamp(kit, [p[0], y, p[1]], Tone::Green, 0.09);
        }
    }
}

/// Four boxes on the left of who lands: how high the plane comes.
fn slope_lights(kit: &mut Kit, runway: &Runway) {
    for south in [false, true] {
        let zero = runway.displaced[usize::from(south)];
        for k in 0..4 {
            let p = before(
                runway,
                south,
                -(zero + 310.0),
                -(RUNWAY_HALF_M + 15.0 + 9.0 * f64::from(k)),
            );
            let s = Spot {
                at: p,
                y: kit.ground(p),
                ahead: if south {
                    runway.ahead
                } else {
                    mul(runway.ahead, -1.0)
                },
            };
            kit.block(
                &s,
                [-0.6, 0.6],
                [-0.5, 0.5],
                [0.35, 0.75],
                paint(Tone::Orange),
            );
            let tone = if k < 2 { Tone::White } else { Tone::Red };
            kit.block(&s, [0.6, 0.63], [-0.4, 0.4], [0.42, 0.68], lit(tone));
            kit.block(
                &s,
                [-0.4, 0.4],
                [-0.4, 0.4],
                [-0.1, 0.35],
                steel(Tone::Silver),
            );
        }
    }
}

/// Two striped pillars with a beam and the lamps that show the way to who comes in
/// from the north, and thinner posts before them.
fn gantry(kit: &mut Kit, runway: &Runway, floor: &dyn Floor) {
    let top = kit.ground(runway.at(20.0, 0.0)) + 0.6;
    let stripes = [paint(Tone::Orange), paint(Tone::Bright)];
    let place = |s: f64, lat: f64| before(runway, false, s, lat);
    let ahead = mul(runway.ahead, -1.0);
    // The second one is out on the grass between the avenue and its ramp.
    for (s, half) in [(91.0, 8.0), (128.0, 5.5)] {
        kit.far = true;
        let thick = if half > 6.0 { 0.9 } else { 0.3 };
        for lat in [-half * 0.8, half * 0.8] {
            let p = place(s, lat);
            let ground = kit.ground(p) - 0.4;
            let n = ((top - ground) / 2.2).ceil().max(1.0);
            let spot = Spot {
                at: p,
                y: ground,
                ahead,
            };
            kit.solid = true;
            for k in 0..n as usize {
                let w = [
                    (top - ground) * k as f64 / n,
                    (top - ground) * (k + 1) as f64 / n,
                ];
                kit.block(&spot, [-thick, thick], [-thick, thick], w, stripes[k % 2]);
            }
            kit.solid = false;
        }
        let beam = Spot {
            at: place(s, 0.0),
            y: top,
            ahead,
        };
        kit.block(&beam, [-1.3, 1.3], [-half, half], [0.0, 0.7], stripes[0]);
        kit.far = false;
        for k in -4i32..=4 {
            let v = f64::from(k) * half / 4.4;
            kit.block(
                &beam,
                [1.0, 1.35],
                [v - 0.22, v + 0.22],
                [0.8, 1.2],
                lit(Tone::White),
            );
        }
        for v in [-half, half] {
            kit.tube(
                beam.p(-1.2, v, 0.7),
                beam.p(-1.2, v, 1.8),
                0.04,
                4,
                stripes[1],
            );
        }
        kit.tube(
            beam.p(-1.2, -half, 1.8),
            beam.p(-1.2, half, 1.8),
            0.04,
            4,
            stripes[1],
        );
    }
    // The chequered slab on the bank, for who flies by the eye.
    for side in [-1.0, 1.0] {
        let (n, size) = (6_i32, 2.4);
        for i in 0..n {
            for j in 0..4_i32 {
                let u = 30.0 + size * f64::from(j);
                let v = side * (30.0 + size * f64::from(i));
                let corner = |du: f64, dv: f64| {
                    let p = place(u + du, v + side * dv);
                    [p[0], kit.ground(p) + 0.12, p[1]]
                };
                let q = [
                    corner(0.0, 0.0),
                    corner(size, 0.0),
                    corner(size, size),
                    corner(0.0, size),
                ];
                if !floor.holds([q[1][0], q[1][2]]) || !floor.holds([q[2][0], q[2][2]]) {
                    continue;
                }
                let below = Some([q[0][0], q[0][1] - 30.0, q[0][2]]);
                kit.far = true;
                kit.panel(q, below, stripes[(i + j) as usize % 2], [0.0, 0.0]);
                kit.far = false;
            }
        }
    }
}

/// Blue lamps along the edges of the taxiways.
fn blue(kit: &mut Kit, survey: &Survey, floor: &dyn Floor) {
    let mut placed: Vec<P2> = Vec::new();
    for t in &survey.taxiways {
        let mut left = 12.0;
        for w in t.points.windows(2) {
            let long = dist(w[0], w[1]);
            let side = right(unit(sub(w[1], w[0])));
            while left < long {
                for lat in [-1.0, 1.0] {
                    let at = lerp(w[0], w[1], left / long);
                    let p = add(at, mul(side, lat * (TAXIWAY_HALF_M + 1.3)));
                    if placed.iter().all(|q| dist(*q, p) > 16.0)
                        && floor.holds(p)
                        && !floor.is_driven(p)
                    {
                        placed.push(p);
                        let y = kit.ground(p);
                        lamp(kit, [p[0], y, p[1]], Tone::Navy, 0.08);
                    }
                }
                left += 34.0;
            }
            left -= long;
        }
    }
}

/// Red boards at the places where a plane waits, yellow ones with the letter of the
/// taxiway across from them.
fn boards(kit: &mut Kit, survey: &Survey) {
    for p in &survey.holds {
        let Some((at, way, _)) = survey.taxi(*p) else {
            continue;
        };
        let name = survey
            .taxiways
            .iter()
            .filter(|t| !t.name.is_empty())
            .min_by(|a, b| {
                let near = |t: &super::survey::Taxiway| {
                    let away = |w: &[P2]| project(*p, w[0], w[1]).1;
                    t.points.windows(2).map(away).fold(f64::MAX, f64::min)
                };
                near(a).total_cmp(&near(b))
            })
            .map_or(String::new(), |t| t.name.clone());
        let near = survey.runways.iter();
        let runway = near.min_by(|a, b| a.place(at)[1].abs().total_cmp(&b.place(at)[1].abs()));
        let number = runway.map_or(String::new(), |r| r.names.join("-"));
        for (lat, text, back, ink) in [
            (-1.0, number, Tone::Red, Tone::White),
            (1.0, name, Tone::Yellow, Tone::Black),
        ] {
            let spot = add(at, mul(right(way), lat * (TAXIWAY_HALF_M + 6.0)));
            let wide = crate::autodrome::letters::width(&text) * 0.75 + 0.5;
            for ahead in [way, mul(way, -1.0)] {
                let s = Spot {
                    at: spot,
                    y: kit.ground(spot),
                    ahead,
                };
                let half = wide / 2.0;
                kit.block(&s, [-0.02, 0.14], [-half, half], [0.45, 1.5], lit(back));
                // Whoever reads it looks against `ahead`.
                let reads = mul(right(ahead), -1.0);
                let a = s.p(0.15, 0.0, 0.62);
                let start = [
                    a[0] - reads[0] * (half - 0.25),
                    a[1],
                    a[2] - reads[1] * (half - 0.25),
                ];
                kit.write(&text, start, reads, 0.75, lit(ink));
                for v in [-half * 0.7, half * 0.7] {
                    kit.tube(
                        s.p(0.05, v, -0.1),
                        s.p(0.05, v, 0.5),
                        0.05,
                        4,
                        steel(Tone::Silver),
                    );
                }
            }
        }
    }
}

/// The wind sock, by each end of the runways.
fn sock(kit: &mut Kit, survey: &Survey) {
    let Some(runway) = survey.runways.first() else {
        return;
    };
    for (s, lat) in [(420.0, -62.0), (runway.long - 330.0, -62.0)] {
        let p = runway.at(s, lat);
        let y = kit.ground(p);
        let top = [p[0], y + 7.0, p[1]];
        kit.tube([p[0], y - 0.2, p[1]], top, 0.09, 6, paint(Tone::Bright));
        // A breeze from the south-east, as on most days.
        let way = unit([-0.7, -0.6]);
        let sock = |t: f64| {
            [
                top[0] + way[0] * 4.2 * t,
                top[1] - 0.2 - 1.1 * t * t,
                top[2] + way[1] * 4.2 * t,
            ]
        };
        for k in 0..5 {
            let (a, b) = (f64::from(k) / 5.0, f64::from(k + 1) / 5.0);
            let tone = if k % 2 == 0 {
                Tone::Orange
            } else {
                Tone::Bright
            };
            kit.tube(sock(a), sock(b), 0.46 - 0.05 * f64::from(k), 8, paint(tone));
        }
    }
}

/// The round station that planes are guided by, between the runways to the south.
fn beacon(kit: &mut Kit, survey: &Survey) {
    let Some(runway) = survey.runways.first() else {
        return;
    };
    let p = runway.at(runway.long * 0.80, -92.0);
    let s = Spot {
        at: p,
        y: kit.ground(p),
        ahead: runway.ahead,
    };
    let white = paint(Tone::Bright);
    let rim = |r: f64, w: f64, k: i32| {
        let (sin, cos) = (std::f64::consts::TAU * f64::from(k) / 20.0).sin_cos();
        s.p(r * cos, r * sin, w)
    };
    kit.far = true;
    for k in 0..20 {
        for (r0, w0, r1, w1) in [
            (3.2, -0.3, 3.2, 3.2),
            (8.0, 3.2, 8.0, 3.45),
            (8.0, 3.45, 0.0, 3.5),
            (1.4, 3.5, 1.1, 5.4),
            (1.1, 5.4, 0.0, 6.6),
        ] {
            let q = [
                rim(r0, w0, k),
                rim(r0, w0, k + 1),
                rim(r1, w1, k + 1),
                rim(r1, w1, k),
            ];
            kit.panel(
                q,
                Some(s.p(0.0, 0.0, (w0 + w1) / 2.0 - 0.6)),
                white,
                [0.0, 0.0],
            );
        }
        let under = [rim(8.0, 3.2, k), rim(8.0, 3.2, k + 1), s.p(0.0, 0.0, 3.2)];
        kit.face(&under, &[[0.0; 2]; 3], Some(s.p(0.0, 0.0, 9.0)), white);
    }
    kit.far = false;
    kit.block(
        &s,
        [3.1, 3.3],
        [-0.5, 0.5],
        [0.0, 2.2],
        paint(Tone::Charcoal),
    );
}

/// A white wall with wire over it, except where a building is the wall.
fn fence(kit: &mut Kit, survey: &Survey) {
    let blocked: Vec<Vec<P2>> = survey
        .sheds
        .iter()
        .map(|s| s.ring.clone())
        .chain([survey.terminal.clone(), survey.porch.clone()])
        .filter(|r| r.len() > 2)
        .collect();
    let built = |p: P2| {
        blocked.iter().any(|r| {
            crate::geo::Rect::around(r).grown(3.0).contains(p)
                && (inside(p, std::slice::from_ref(r))
                    || (0..r.len()).any(|k| project(p, r[k], r[(k + 1) % r.len()]).1 < 1.6))
        })
    };
    let white = look(Part::Concrete, 0, Tone::White);
    let wire = look(Part::Fence, 1, Tone::Silver);
    for side in sides(&survey.site) {
        let n = (side.long / 8.0).ceil();
        for k in 0..n as usize {
            let u = [side.long * k as f64 / n, side.long * (k + 1) as f64 / n];
            let middle = side.at((u[0] + u[1]) / 2.0, -0.25);
            if built(middle) || built(side.at(u[0], -0.25)) && built(side.at(u[1], -0.25)) {
                continue;
            }
            let ends = u.map(|u| side.at(u, -0.2));
            let y = ends.map(|p| kit.ground(p));
            let thick = 0.09;
            let p = |k: usize, out: f64, w: f64| {
                let q = add(ends[k], mul(side.out, out));
                [q[0], y[k] + w, q[1]]
            };
            let long = side.long * k as f64 / n;
            kit.far = true;
            kit.solid = true;
            for out in [-thick, thick] {
                let q = [
                    p(0, out, -0.5),
                    p(1, out, -0.5),
                    p(1, out, WALL_M),
                    p(0, out, WALL_M),
                ];
                kit.panel(q, Some(p(0, -out * 9.0, 1.0)), white, [long, -0.5]);
            }
            kit.solid = false;
            kit.far = false;
            let cap = [
                p(0, -thick, WALL_M),
                p(1, -thick, WALL_M),
                p(1, thick, WALL_M),
                p(0, thick, WALL_M),
            ];
            kit.panel(cap, Some(p(0, 0.0, 0.0)), white, [0.0, 0.0]);
            // The arms lean out, with coils of wire between them.
            let q = [
                p(0, 0.0, WALL_M),
                p(1, 0.0, WALL_M),
                p(1, 0.42, WALL_M + 0.62),
                p(0, 0.42, WALL_M + 0.62),
            ];
            kit.panel(q, None, wire, [long, 0.0]);
            kit.tube(
                p(0, 0.0, WALL_M - 0.1),
                p(0, 0.42, WALL_M + 0.65),
                0.025,
                4,
                steel(Tone::Silver),
            );
        }
    }
}

/// Tall lamps around the aprons.
fn masts(kit: &mut Kit, survey: &Survey, floor: &dyn Floor) {
    let mut placed: Vec<P2> = Vec::new();
    for apron in &survey.aprons {
        for side in sides(apron) {
            let n = (side.long / 46.0).floor().max(1.0);
            for k in 0..n as usize {
                let p = side.at(side.long * (k as f64 + 0.5) / n, 4.0);
                let busy = survey.taxi(p).is_some_and(|t| t.2 < TAXIWAY_HALF_M + 4.0);
                if busy
                    || floor.is_driven(p)
                    || !floor.holds(p)
                    || !kit.is_free(p, 1.2)
                    || placed.iter().any(|q| dist(*q, p) < 38.0)
                {
                    continue;
                }
                placed.push(p);
                let y = kit.ground(p);
                kit.prop(PropKind::Mast, p, y, 0.0, 1.0);
            }
        }
    }
}

fn trees(kit: &mut Kit, survey: &Survey, floor: &dyn Floor) {
    for (n, p) in survey.trees.iter().enumerate() {
        let near_runway = survey.runways.iter().any(|r| {
            let [s, lat] = r.place(*p);
            lat.abs() < 60.0 && s > -20.0 && s < r.long + 20.0
        });
        if near_runway || floor.is_driven(*p) || !kit.is_free(*p, 0.8) {
            continue;
        }
        let seed = n as u64 + 40_000;
        let y = kit.ground(*p);
        let turn = (draw(seed, 3) * std::f64::consts::TAU) as f32;
        kit.prop(
            PropKind::Tree,
            *p,
            y,
            turn,
            (0.75 + 0.5 * draw(seed, 4)) as f32,
        );
    }
}
