//! The terminal: the long wing beside the avenue, the hall with its round corner
//! and the cover over the pavement, the concourse of bare concrete and its bridges.

use super::routes::Stand;
use super::shell::{Band, CONCRETE, Side, faces, glass, lid, lit, paint, sides, slab, steel, wall};
use super::survey::Survey;
use crate::autodrome::kit::{Kit, P3, Part, Spot, Tone, look};
use crate::geo::{P2, add, dist, lerp, mul, right, sub, unit};
use crate::poly::{self, Shapes};

/// Depth of the concourse behind the bridges, and heights over the apron.
const CONCOURSE_M: f64 = 18.0;
const CONCOURSE_HIGH_M: f64 = 13.4;
const HALL_HIGH_M: f64 = 12.4;
const WING_HIGH_M: f64 = 9.6;
/// The wing beside the avenue ends here, to the south.
const WING_END_Z: f64 = 7072.0;
/// The cover over the pavement: its underside and its edge.
const PORCH_M: [f64; 2] = [5.4, 6.5];
/// How far it sticks out over the cars.
const EAVES_M: f64 = 5.5;
const RIBS_M: f64 = 4.0;
/// The floor of the bridges and their ceiling.
const DECK_M: f64 = 4.5;
const CEILING_M: f64 = 7.3;
const TUNNEL_HALF_M: f64 = 1.6;
/// The sill of the door of a plane.
const SILL_M: f64 = 3.4;

/// The line of the bridges: its northern end and its way to the south.
fn front(survey: &Survey) -> Option<(P2, P2, f64)> {
    let first = *survey.bridges.first()?.first()?;
    let last = *survey.bridges.last()?.first()?;
    Some((first, unit(sub(last, first)), dist(first, last)))
}

pub struct Parts {
    concourse: Shapes,
    wing: Shapes,
    hall: Shapes,
}

fn parts(survey: &Survey) -> Option<Parts> {
    let (first, along, long) = front(survey)?;
    let whole = poly::from_rings(std::slice::from_ref(&survey.terminal));
    let into = right(along);
    let at = |u: f64, v: f64| add(first, add(mul(along, u), mul(into, v)));
    let strip = vec![poly::piece(&[
        at(-40.0, -8.0),
        at(long + 60.0, -8.0),
        at(long + 60.0, CONCOURSE_M),
        at(-40.0, CONCOURSE_M),
    ])];
    let concourse = poly::intersect(&whole, &strip);
    let rest = poly::subtract(&whole, &strip);
    // West of the yard between the two and north of the hall.
    let west = vec![poly::piece(&[
        [-600.0, 6700.0],
        [-500.5, 6700.0],
        [-500.5, WING_END_Z - 20.0],
        [-511.0, WING_END_Z],
        [-600.0, WING_END_Z],
    ])];
    let wing = poly::keep_larger_than(poly::intersect(&rest, &west), 40.0);
    let hall = poly::keep_larger_than(poly::subtract(&rest, &west), 40.0);
    Some(Parts {
        concourse,
        wing,
        hall,
    })
}

pub fn build(kit: &mut Kit, survey: &Survey, stands: &[Stand]) {
    let Some(parts) = parts(survey) else {
        return;
    };
    let Some((first, along, _)) = front(survey) else {
        return;
    };
    let air = mul(right(along), -1.0);
    // One floor for the whole of it, that of the apron.
    let y = kit.ground(add(first, mul(along, 200.0))) + 0.05;
    kit.far = true;
    kit.solid = true;
    for ring in outlines(&parts.concourse) {
        for side in sides(&ring) {
            concourse(kit, &side, y, air);
        }
    }
    for ring in outlines(&parts.wing) {
        for side in sides(&ring) {
            wing(kit, &side, y);
        }
    }
    for ring in outlines(&parts.hall) {
        for side in sides(&ring) {
            hall(kit, &side, y);
        }
    }
    kit.solid = false;
    let roof = look(Part::Sheet, 0, Tone::Bright);
    lid(
        kit,
        &parts.concourse,
        y + CONCOURSE_HIGH_M - 0.5,
        true,
        roof,
    );
    lid(kit, &parts.hall, y + HALL_HIGH_M - 0.7, true, roof);
    lid(kit, &parts.wing, y + WING_HIGH_M - 0.5, true, CONCRETE);
    kit.far = false;
    on_the_roof(kit, &parts, y);
    porch(kit, survey, y);
    eaves_of_the_wing(kit, &parts.wing, y);
    name(kit, survey, y);
    for (bridge, stand) in survey.bridges.iter().zip(stands) {
        tunnel(kit, bridge, stand, y);
    }
}

fn outlines(shapes: &Shapes) -> Vec<Vec<P2>> {
    shapes.iter().flat_map(poly::to_rings).collect()
}

/// Something every so often along a wall.
fn every(side: &Side, step: f64) -> impl Iterator<Item = f64> + use<> {
    let n = (side.long / step).round().max(1.0);
    let long = side.long;
    (0..=n as usize).map(move |k| long * k as f64 / n)
}

/// A spot on a wall: `u` ahead is out of it and `v` to the right.
fn spot(side: &Side, u: f64, y: f64) -> Spot {
    Spot {
        at: side.at(u, 0.0),
        y,
        ahead: side.out,
    }
}

fn concourse(kit: &mut Kit, side: &Side, y: f64, air: P2) {
    let foot = kit.ground(side.a).min(kit.ground(side.b)) - 0.4;
    let bare = look(Part::Concrete, 0, Tone::Beige);
    let dark = paint(Tone::Charcoal);
    let bands: Vec<Band> = if faces(side, air, 0.8) {
        vec![
            (0.0, 0.7, bare),
            (0.7, 3.4, dark),
            (3.4, 5.4, bare),
            (5.4, 8.4, glass()),
            (8.4, 9.6, bare),
            (9.6, 11.2, glass()),
            (11.2, CONCOURSE_HIGH_M, bare),
        ]
    } else {
        vec![
            (0.0, 5.4, bare),
            (5.4, 7.6, glass()),
            (7.6, CONCOURSE_HIGH_M, bare),
        ]
    };
    wall(kit, side, y, foot, 0.0, &bands);
    if side.long < 9.0 {
        return;
    }
    kit.solid = false;
    let far = std::mem::replace(&mut kit.far, false);
    for u in every(side, 6.5) {
        // The frame of the building stands out of its walls.
        let s = spot(side, u, y);
        kit.block(
            &s,
            [-0.1, 0.55],
            [-0.35, 0.35],
            [-0.6, CONCOURSE_HIGH_M + 0.3],
            bare,
        );
    }
    let edge = spot(side, side.long / 2.0, y);
    let half = side.long / 2.0 + 0.4;
    for w in [
        [4.3, 4.9],
        [8.6, 9.2],
        [CONCOURSE_HIGH_M - 0.4, CONCOURSE_HIGH_M + 0.3],
    ] {
        kit.block(&edge, [-0.1, 0.75], [-half, half], w, bare);
    }
    if faces(side, air, 0.8) {
        // Doors where the bags come and go.
        let door = look(Part::Shutter, 0, Tone::Silver);
        for (i, u) in every(side, 6.5).enumerate() {
            if i % 3 == 1 {
                let s = spot(side, u + 3.25, y);
                kit.block(&s, [0.0, 0.12], [-2.2, 2.2], [0.0, 3.3], door);
            }
        }
        // By night they work under lamps on the edge of the roof.
        for u in every(side, 19.5) {
            let s = spot(side, u, y);
            let arm = [CONCOURSE_HIGH_M + 0.1, CONCOURSE_HIGH_M + 0.25];
            kit.block(&s, [0.6, 3.2], [-0.08, 0.08], arm, dark);
            let head = [CONCOURSE_HIGH_M - 0.1, CONCOURSE_HIGH_M + 0.3];
            kit.block(&s, [3.0, 3.6], [-0.9, 0.9], head, lit(Tone::White));
            kit.light(side.at(u, 3.8), y + CONCOURSE_HIGH_M - 0.3);
        }
    }
    kit.far = far;
    kit.solid = true;
}

/// Where the street is lower than the apron the building has one more storey: its
/// foot, and how far down its posts go.
fn cellar(kit: &mut Kit, side: &Side, y: f64, pale: [u8; 4]) -> f64 {
    let near = [0.1, 0.5, 0.9].map(|t| kit.ground(side.at(side.long * t, 1.0)));
    let g = near.into_iter().fold(f64::MAX, f64::min) + 0.05;
    let deep = y - g;
    if deep < 1.4 {
        wall(kit, side, y, g - 0.6, 0.0, &[(0.0, 0.05, CONCRETE)]);
        return -deep.max(0.0) - 0.4;
    }
    let bands: Vec<Band> = if deep > 2.8 {
        vec![
            (0.0, 0.4, CONCRETE),
            (0.4, deep - 0.6, glass()),
            (deep - 0.6, deep, pale),
        ]
    } else {
        vec![(0.0, deep, CONCRETE)]
    };
    wall(kit, side, g, g - 0.6, 0.0, &bands);
    -deep - 0.4
}

fn wing(kit: &mut Kit, side: &Side, y: f64) {
    let cream = paint(Tone::White);
    let low = cellar(kit, side, y, cream);
    let street = faces(side, [-1.0, 0.0], 0.8);
    let bands: Vec<Band> = if street {
        vec![
            (0.0, 0.5, CONCRETE),
            (0.5, 3.7, glass()),
            (3.7, WING_HIGH_M, cream),
        ]
    } else {
        vec![
            (0.0, 1.0, cream),
            (1.0, 2.6, glass()),
            (2.6, 5.2, cream),
            (5.2, 6.8, glass()),
            (6.8, WING_HIGH_M, cream),
        ]
    };
    wall(kit, side, y, y, 0.0, &bands);
    kit.solid = false;
    if side.long > 12.0 {
        for u in every(side, 5.2) {
            let s = spot(side, u, y);
            if street {
                // Thin blades down the blank wall.
                kit.block(
                    &s,
                    [0.0, 0.35],
                    [-0.09, 0.09],
                    [4.4, WING_HIGH_M + 0.25],
                    cream,
                );
                kit.block(&s, [0.0, 0.3], [-0.22, 0.22], [low, 4.2], cream);
            } else {
                kit.block(&s, [0.0, 0.25], [-0.15, 0.15], [low, WING_HIGH_M], cream);
            }
        }
        let s = spot(side, side.long / 2.0, y);
        let half = side.long / 2.0;
        kit.block(
            &s,
            [0.0, 0.4],
            [-half, half],
            [WING_HIGH_M - 0.3, WING_HIGH_M + 0.35],
            cream,
        );
    }
    kit.solid = true;
}

fn hall(kit: &mut Kit, side: &Side, y: f64) {
    let pale = paint(Tone::White);
    let low = cellar(kit, side, y, pale);
    let bands: [Band; 5] = [
        (0.0, 0.4, CONCRETE),
        (0.4, 4.9, glass()),
        (4.9, 7.7, pale),
        (7.7, 9.3, glass()),
        (9.3, HALL_HIGH_M, pale),
    ];
    wall(kit, side, y, y, 0.0, &bands);
    kit.solid = false;
    let s = spot(side, side.long / 2.0, y);
    let half = side.long / 2.0 + 0.1;
    // The ribbons run round the corner between two thin edges.
    for w in [
        [7.5, 7.75],
        [9.25, 9.5],
        [HALL_HIGH_M - 0.15, HALL_HIGH_M + 0.3],
    ] {
        kit.block(&s, [-0.05, 0.3], [-half, half], w, pale);
    }
    if side.long > 5.0 {
        for u in every(side, 6.0) {
            let s = spot(side, u, y);
            kit.block(
                &s,
                [-0.2, 0.2],
                [-0.2, 0.2],
                [low, 5.0],
                steel(Tone::Silver),
            );
        }
    }
    kit.solid = true;
}

/// Skylights and the machines that cool it.
fn on_the_roof(kit: &mut Kit, parts: &Parts, y: f64) {
    for (shapes, high) in [
        (&parts.concourse, CONCOURSE_HIGH_M - 0.5),
        (&parts.hall, HALL_HIGH_M - 0.7),
        (&parts.wing, WING_HIGH_M - 0.5),
    ] {
        for (n, shape) in poly::offset(shapes, -4.0).iter().enumerate() {
            let rings = poly::to_rings(shape);
            let r = poly::bounds(shape);
            let step = 13.0;
            let (nx, nz) = (
                ((r.max[0] - r.min[0]) / step) as usize + 1,
                ((r.max[1] - r.min[1]) / step) as usize + 1,
            );
            for k in 0..nx * nz {
                let p = [
                    r.min[0] + ((k % nx) as f64 + 0.5) * step,
                    r.min[1] + ((k / nx) as f64 + 0.5) * step,
                ];
                let luck = crate::geo::draw((n * 7919 + k) as u64, 3);
                if !crate::geo::inside(p, &rings) || luck < 0.25 {
                    continue;
                }
                let s = Spot {
                    at: p,
                    y: y + high,
                    ahead: [0.54, 0.84],
                };
                if luck < 0.6 {
                    kit.block(&s, [-3.0, 3.0], [-0.8, 0.8], [0.0, 0.5], lit(Tone::Ice));
                } else {
                    let grey = steel(Tone::Silver);
                    kit.block(&s, [-1.4, 1.4], [-1.0, 1.0], [0.25, 1.7], grey);
                    kit.block(
                        &s,
                        [-0.8, 0.8],
                        [-0.7, 0.7],
                        [1.7, 1.95],
                        paint(Tone::Charcoal),
                    );
                }
            }
        }
    }
}

/// The cover over the pavement of who arrives: a white slab on columns that goes on,
/// thinner, over the cars, with ribs below.
fn porch(kit: &mut Kit, survey: &Survey, y: f64) {
    if survey.porch.len() < 4 {
        return;
    }
    let white = paint(Tone::Bright);
    let shape = poly::from_rings(std::slice::from_ref(&survey.porch));
    kit.far = true;
    slab(kit, &shape, [y + PORCH_M[0], y + PORCH_M[1]], true, white);
    kit.far = false;
    let terminal = std::slice::from_ref(&survey.terminal);
    // Its outer edge, away from the building.
    let outer: Vec<Side> = sides(&survey.porch)
        .into_iter()
        .filter(|s| {
            let m = s.at(s.long / 2.0, 0.3);
            !crate::geo::inside(m, terminal) && survey.terminal.iter().all(|p| dist(*p, m) > 3.0)
        })
        .collect();
    let mut left = 1.0;
    let mut post = 0;
    for side in &outer {
        while left < side.long {
            let s = spot(side, left, y);
            // A rib: deep at the slab and thin at its tip.
            let [low, high] = PORCH_M;
            let tip = EAVES_M;
            for v in [-0.11, 0.11] {
                let q = [
                    s.p(-3.0, v, low),
                    s.p(tip, v, high - 0.35),
                    s.p(tip, v, high),
                    s.p(-3.0, v, high),
                ];
                let from = s.p(0.0, -v, high);
                kit.face(
                    &q,
                    &[[0.0, 0.0], [8.0, 0.0], [8.0, 1.0], [0.0, 1.0]],
                    Some(from),
                    white,
                );
            }
            let under = [
                s.p(-3.0, -0.11, low),
                s.p(-3.0, 0.11, low),
                s.p(tip, 0.11, high - 0.35),
                s.p(tip, -0.11, high - 0.35),
            ];
            kit.panel(under, Some(s.p(0.0, 0.0, 40.0)), white, [0.0, 0.0]);
            if post % 2 == 0 {
                let ground = kit.ground(side.at(left, -1.2));
                let foot = side.p(left, -1.2, ground - 0.2);
                let top = side.p(left, -1.2, y + low);
                kit.solid = true;
                kit.tube(foot, top, 0.28, 10, white);
                kit.solid = false;
                let lamp = side.at(left, 0.8);
                kit.light(lamp, y + low - 0.25);
            }
            post += 1;
            left += RIBS_M;
        }
        left -= side.long;
        // The thin sheet the ribs carry.
        let sheet = [
            side.p(-0.2, -0.1, y + PORCH_M[1] - 0.02),
            side.p(side.long + 0.2, -0.1, y + PORCH_M[1] - 0.02),
            side.p(side.long + 0.2, EAVES_M, y + PORCH_M[1] - 0.02),
            side.p(-0.2, EAVES_M, y + PORCH_M[1] - 0.02),
        ];
        for from in [-9.0, 9.0] {
            let inner = side.p(1.0, 1.0, y + PORCH_M[1] + from);
            kit.panel(
                sheet,
                Some(inner),
                look(Part::Cloth, 1, Tone::White),
                [0.0, 0.0],
            );
        }
        let tip = [
            side.p(-0.2, EAVES_M, y + PORCH_M[1] - 0.35),
            side.p(side.long + 0.2, EAVES_M, y + PORCH_M[1] - 0.35),
            side.p(side.long + 0.2, EAVES_M, y + PORCH_M[1] + 0.05),
            side.p(-0.2, EAVES_M, y + PORCH_M[1] + 0.05),
        ];
        kit.panel(tip, Some(side.p(0.0, 0.0, y)), white, [0.0, 0.0]);
    }
}

/// Beside the avenue a plain white slab covers the pavement.
fn eaves_of_the_wing(kit: &mut Kit, wing: &Shapes, y: f64) {
    let white = paint(Tone::Bright);
    for ring in outlines(wing) {
        for side in sides(&ring) {
            if side.long < 30.0 || !faces(&side, [-1.0, 0.0], 0.8) {
                continue;
            }
            let s = spot(&side, side.long / 2.0, y);
            let half = side.long / 2.0 - 1.0;
            kit.far = true;
            kit.block(&s, [0.0, 5.6], [-half, half], [4.15, 4.5], white);
            kit.far = false;
            for u in every(&side, 5.2) {
                let s = spot(&side, u, y);
                kit.block(&s, [0.3, 5.4], [-0.1, 0.1], [3.85, 4.2], white);
                kit.light(side.at(u, 3.4), y + 3.8);
            }
        }
    }
}

/// The name of the airport, in black letters on the pale walls.
fn name(kit: &mut Kit, survey: &Survey, y: f64) {
    let black = paint(Tone::Black);
    // On a block at the corner that who comes up the avenue sees first, and over the
    // entrance of the hall.
    let mut walls: Vec<Side> = sides(&survey.terminal);
    walls.retain(|s| s.long > 14.0);
    let text = "AEROPORTO DE CONGONHAS";
    let wide = crate::autodrome::letters::width(text);
    let long_wall = walls
        .iter()
        .filter(|s| faces(s, [-1.0, 0.0], 0.8))
        .max_by(|a, b| a.long.total_cmp(&b.long))
        .copied();
    if let Some(side) = long_wall {
        let tall = 1.7;
        for middle in [0.18, 0.80] {
            let u = side.long * middle - wide * tall / 2.0;
            let a = side.p(u, 0.46, y + 6.0);
            // Read from left to right by who looks at the wall.
            kit.far = true;
            kit.write(text, a, unit(sub(side.b, side.a)), tall, black);
            kit.far = false;
        }
    }
    let entrance = sides(&survey.terminal)
        .into_iter()
        .filter(|s| faces(s, unit([-0.55, 0.83]), 0.9) && s.long > 16.0)
        .max_by(|a, b| a.long.total_cmp(&b.long));
    if let Some(side) = entrance {
        let tall = (side.long * 0.86 / wide).min(1.5);
        let u = side.long / 2.0 - wide * tall / 2.0;
        kit.write(
            text,
            side.p(u, 0.12, y + 10.0),
            unit(sub(side.b, side.a)),
            tall,
            black,
        );
    }
}

/// A box between two points in the air, `half` to each side, with windows.
fn passage(kit: &mut Kit, a: P3, b: P3, half: f64, tall: f64, wall_of: [u8; 4], glazed: bool) {
    let way = unit(sub([b[0], b[2]], [a[0], a[2]]));
    let side = right(way);
    let at = |p: P3, v: f64, w: f64| [p[0] + side[0] * v, p[1] + w, p[2] + side[1] * v];
    let inner = [
        (a[0] + b[0]) / 2.0,
        (a[1] + b[1]) / 2.0 + tall / 2.0,
        (a[2] + b[2]) / 2.0,
    ];
    let bands: &[(f64, f64, bool)] = if glazed {
        &[(0.0, 0.32, false), (0.32, 0.80, true), (0.80, 1.0, false)]
    } else {
        &[(0.0, 1.0, false)]
    };
    for v in [-half, half] {
        for (from, to, window) in bands {
            let color = if *window { glass() } else { wall_of };
            let q = [
                at(a, v, from * tall),
                at(b, v, from * tall),
                at(b, v, to * tall),
                at(a, v, to * tall),
            ];
            kit.panel(q, Some(inner), color, [0.0, from * tall]);
        }
    }
    for w in [0.0, tall] {
        let q = [
            at(a, -half, w),
            at(b, -half, w),
            at(b, half, w),
            at(a, half, w),
        ];
        kit.panel(q, Some(inner), wall_of, [0.0, 0.0]);
    }
    for p in [a, b] {
        let q = [
            at(p, -half, 0.0),
            at(p, half, 0.0),
            at(p, half, tall),
            at(p, -half, tall),
        ];
        kit.panel(q, Some(inner), wall_of, [0.0, 0.0]);
    }
}

/// One bridge: a fixed gallery of concrete out of the building, the drum it turns
/// around and the tube that reaches the door of the plane.
fn tunnel(kit: &mut Kit, outline: &[P2], stand: &Stand, y: f64) {
    let (Some(foot), Some(door)) = (outline.first(), outline.last()) else {
        return;
    };
    let n = outline.len();
    if n < 7 {
        return;
    }
    let end = lerp(outline[1], outline[2], 0.5);
    let drum = outline[n - 2];
    let way = unit(sub(end, *foot));
    let bare = look(Part::Concrete, 0, Tone::Beige);
    let white = paint(Tone::Bright);
    let up = |p: P2, w: f64| [p[0], y + w, p[1]];
    kit.far = true;
    let tall = CEILING_M - DECK_M;
    passage(
        kit,
        up(*foot, DECK_M),
        up(end, DECK_M),
        TUNNEL_HALF_M,
        tall,
        bare,
        true,
    );
    let low = [drum[0], y + DECK_M - 0.1, drum[1]];
    let tip = add(*door, mul(unit(sub(*door, drum)), -1.7));
    passage(
        kit,
        low,
        up(tip, SILL_M + 0.05),
        1.35,
        2.55,
        look(Part::Sheet, 0, Tone::Bright),
        false,
    );
    kit.far = false;
    // Two walls carry the gallery, and one column the tube.
    let across = right(way);
    for t in [0.35, 0.86] {
        let at = lerp(*foot, end, t);
        let s = Spot {
            at,
            y: kit.ground(at),
            ahead: way,
        };
        kit.solid = true;
        kit.block(&s, [-0.3, 0.3], [-1.3, 1.3], [-0.3, y + DECK_M - s.y], bare);
        kit.solid = false;
    }
    let s = Spot {
        at: drum,
        y,
        ahead: way,
    };
    let ring = |r: f64, w: f64, k: usize| {
        let (sin, cos) = (std::f64::consts::TAU * k as f64 / 10.0).sin_cos();
        s.p(r * cos, r * sin, w)
    };
    for k in 0..10 {
        let q = [
            ring(2.0, DECK_M - 0.2, k),
            ring(2.0, DECK_M - 0.2, k + 1),
            ring(2.0, CEILING_M + 0.15, k + 1),
            ring(2.0, CEILING_M + 0.15, k),
        ];
        let inner = s.p(0.0, 0.0, DECK_M + 1.0);
        kit.panel(q, Some(inner), white, [0.0, 0.0]);
        let lid = [
            ring(2.0, CEILING_M + 0.15, k),
            ring(2.0, CEILING_M + 0.15, k + 1),
            s.p(0.0, 0.0, CEILING_M + 0.5),
        ];
        kit.face(
            &lid,
            &[[0.0; 2], [1.0, 0.0], [0.5, 1.0]],
            Some(inner),
            white,
        );
    }
    kit.solid = true;
    kit.tube(s.p(0.0, 0.0, -0.4), s.p(0.0, 0.0, DECK_M), 0.45, 10, white);
    let leg = lerp(drum, tip, 0.72);
    for v in [-1.2, 1.2] {
        let p = add(leg, mul(right(unit(sub(tip, drum))), v));
        let ground = kit.ground(p);
        kit.tube(
            [p[0], ground, p[1]],
            [p[0], y + SILL_M + 0.2, p[1]],
            0.16,
            6,
            steel(Tone::Silver),
        );
        kit.tube(
            [p[0] - 0.3, ground + 0.45, p[1]],
            [p[0] + 0.3, ground + 0.45, p[1]],
            0.45,
            8,
            paint(Tone::Black),
        );
    }
    kit.solid = false;
    // The cab, with the soft hood around the door.
    let cab = Spot {
        at: tip,
        y,
        ahead: right(stand.way),
    };
    kit.block(
        &cab,
        [-1.8, 1.5],
        [-1.7, 1.7],
        [SILL_M - 0.15, SILL_M + 2.75],
        white,
    );
    kit.block(
        &cab,
        [1.5, 1.95],
        [-1.5, 1.5],
        [SILL_M, SILL_M + 2.6],
        paint(Tone::Charcoal),
    );
    // Its number, on both faces of a board over the end of the gallery.
    let board = Spot {
        at: end,
        y,
        ahead: way,
    };
    kit.block(
        &board,
        [-0.12, 0.12],
        [-1.1, 1.1],
        [CEILING_M + 0.2, CEILING_M + 2.2],
        lit(Tone::Yellow),
    );
    let wide = crate::autodrome::letters::width(&stand.name) * 1.4;
    for (face, reads) in [(0.14, mul(across, -1.0)), (-0.14, across)] {
        let from = board.p(face, 0.0, CEILING_M + 0.5);
        let a = [
            from[0] - reads[0] * wide / 2.0,
            from[1],
            from[2] - reads[1] * wide / 2.0,
        ];
        kit.write(&stand.name, a, reads, 1.4, paint(Tone::Black));
    }
}
