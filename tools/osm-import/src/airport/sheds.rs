//! Hangars, offices and roofs around the runways, over the outlines of the map, and
//! the control tower.

use super::shell::{Band, CONCRETE, Side, floor, glass, lid, lit, paint, sides, slab, steel, wall};
use super::survey::{Shed, Survey, Use, middle};
use crate::autodrome::kit::{Kit, Part, Spot, Tone, look};
use crate::geo::{P2, add, dist, dot, draw, mul, sub, unit};
use crate::poly;

/// Storey of an office.
const STOREY_M: f64 = 3.2;
/// The shaft of the tower, its flare and the glass of its cab, over its yard.
const SHAFT_M: f64 = 33.0;
const NECK_M: f64 = 37.5;
const CAB_M: f64 = 41.2;

pub fn build(kit: &mut Kit, survey: &Survey) {
    for shed in &survey.sheds {
        match shed.used {
            Use::Hangar => hangar(kit, survey, shed),
            Use::Roof => cover(kit, shed),
            Use::House => house(kit, shed),
        }
    }
    if let Some(ring) = &survey.tower {
        tower(kit, ring);
    }
}

fn luck(shed: &Shed, n: u64) -> f64 {
    draw(shed.id.unsigned_abs(), n)
}

fn house(kit: &mut Kit, shed: &Shed) {
    let [low, high] = floor(kit, &shed.ring);
    let (y, foot) = ((low + high) / 2.0, low - 0.4);
    let storeys = (shed.high / STOREY_M).round().max(1.0);
    let each = shed.high / storeys;
    let tones = [Tone::Bright, Tone::Beige, Tone::White, Tone::Grey];
    let color = paint(tones[(luck(shed, 1) * 4.0) as usize % 4]);
    let mut bands: Vec<Band> = Vec::new();
    for k in 0..storeys as usize {
        let from = each * k as f64;
        bands.push((from, from + 1.0, color));
        bands.push((from + 1.0, from + each - 0.8, glass()));
        bands.push((from + each - 0.8, from + each, color));
    }
    bands.push((shed.high, shed.high + 0.7, color));
    kit.far = true;
    kit.solid = true;
    for side in sides(&shed.ring) {
        if side.long < 3.0 {
            wall(kit, &side, y, foot, 0.0, &[(0.0, shed.high + 0.7, color)]);
        } else {
            wall(kit, &side, y, foot, 0.0, &bands);
        }
    }
    kit.solid = false;
    let roof = poly::from_rings(std::slice::from_ref(&shed.ring));
    lid(kit, &roof, y + shed.high, true, CONCRETE);
    kit.far = false;
    for side in sides(&shed.ring).iter().filter(|s| s.long > 9.0) {
        // Every window has its own frame of wall.
        let n = (side.long / 4.2).round();
        for k in 0..=n as usize {
            let u = side.long * k as f64 / n;
            let s = Spot {
                at: side.at(u, 0.0),
                y,
                ahead: side.out,
            };
            kit.block(&s, [-0.05, 0.16], [-0.35, 0.35], [-0.3, shed.high], color);
        }
    }
}

fn cover(kit: &mut Kit, shed: &Shed) {
    let [low, high] = floor(kit, &shed.ring);
    let y = (low + high) / 2.0;
    let shape = poly::from_rings(std::slice::from_ref(&shed.ring));
    kit.far = true;
    let roof = look(Part::Sheet, 0, Tone::Silver);
    slab(
        kit,
        &shape,
        [y + shed.high - 0.4, y + shed.high],
        true,
        roof,
    );
    kit.far = false;
    kit.solid = true;
    for side in sides(&shed.ring).iter().filter(|s| s.long > 4.0) {
        let n = (side.long / 7.0).ceil();
        for k in 0..n as usize {
            let p = side.at(side.long * (k as f64 + 0.5) / n, -0.5);
            let foot = kit.ground(p) - 0.2;
            let top = [p[0], y + shed.high - 0.4, p[1]];
            kit.tube([p[0], foot, p[1]], top, 0.14, 6, steel(Tone::Silver));
        }
    }
    kit.solid = false;
}

/// The wall a hangar opens: a long one that looks at the planes.
fn mouth(survey: &Survey, ring: &[P2]) -> Option<Side> {
    let nearest = |p: P2| {
        let aprons = survey.aprons.iter().filter(|a| a.len() > 2);
        let away = |a: &Vec<P2>| {
            if crate::geo::inside(p, std::slice::from_ref(a)) {
                return 0.0;
            }
            (0..a.len())
                .map(|k| crate::geo::project(p, a[k], a[(k + 1) % a.len()]).1)
                .fold(f64::MAX, f64::min)
        };
        aprons.map(away).fold(f64::MAX, f64::min)
    };
    sides(ring)
        .into_iter()
        .filter(|s| s.long > 14.0)
        .map(|s| {
            let ahead = nearest(s.at(s.long / 2.0, 6.0));
            (ahead - 0.3 * s.long.min(60.0), s)
        })
        .filter(|(_, s)| nearest(s.at(s.long / 2.0, 6.0)) < 40.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, s)| s)
}

fn hangar(kit: &mut Kit, survey: &Survey, shed: &Shed) {
    let [low, high] = floor(kit, &shed.ring);
    let (y, foot) = ((low * 0.3 + high * 0.7), low - 0.4);
    let tones = [
        Tone::Bright,
        Tone::Silver,
        Tone::White,
        Tone::Ice,
        Tone::Beige,
    ];
    let stripes = [
        Tone::Navy,
        Tone::Green,
        Tone::Red,
        Tone::Teal,
        Tone::Charcoal,
    ];
    let body = look(Part::Sheet, 0, tones[(luck(shed, 1) * 5.0) as usize % 5]);
    let stripe = look(Part::Sheet, 0, stripes[(luck(shed, 2) * 5.0) as usize % 5]);
    let top = shed.high;
    let bands: [Band; 5] = [
        (0.0, 1.1, CONCRETE),
        (1.1, top * 0.62, body),
        (top * 0.62, top * 0.74, look(Part::Glazing, 0, Tone::Black)),
        (top * 0.74, top * 0.90, body),
        (top * 0.90, top + 0.6, stripe),
    ];
    kit.far = true;
    kit.solid = true;
    for side in sides(&shed.ring) {
        wall(kit, &side, y, foot, 0.0, &bands);
    }
    kit.solid = false;
    roof(kit, shed, y);
    let Some(front) = mouth(survey, &shed.ring) else {
        kit.far = false;
        return;
    };
    // The doors slide past each other on two rails under a deep beam.
    let wide = (front.long - 3.0).min(74.0);
    let tall = (top * 0.80).min(top - 1.2);
    let s = Spot {
        at: front.at(front.long / 2.0, 0.0),
        y: kit.ground(front.at(front.long / 2.0, 0.5)),
        ahead: front.out,
    };
    let leaves = (wide / 7.5).round().max(2.0);
    let each = wide / leaves;
    let door = look(Part::Sheet, 0, Tone::Silver);
    for k in 0..leaves as usize {
        let from = -wide / 2.0 + each * k as f64;
        let out = if k % 2 == 0 { 0.18 } else { 0.42 };
        kit.block(&s, [0.02, out], [from, from + each], [0.05, tall], door);
        kit.far = false;
        let window = [from + each * 0.2, from + each * 0.8];
        kit.block(&s, [out, out + 0.03], window, [2.0, 3.4], glass());
        kit.block(
            &s,
            [out, out + 0.06],
            [from + each - 0.12, from + each],
            [0.05, tall],
            body,
        );
        kit.far = true;
    }
    let half = wide / 2.0 + 0.8;
    kit.block(&s, [0.0, 0.8], [-half, half], [tall, tall + 0.7], stripe);
    kit.far = false;
    let number = format!("HANGAR {}", 1 + (luck(shed, 5) * 18.0) as usize);
    let size = 0.62;
    let long = crate::autodrome::letters::width(&number) * size;
    let way = unit(sub(front.b, front.a));
    let from = add(s.at, add(mul(way, -long / 2.0), mul(front.out, 0.86)));
    let foot = [from[0], s.y + tall + 0.04, from[1]];
    kit.write(&number, foot, way, size, paint(Tone::Bright));
    for u in [0.2, 0.8] {
        let p = front.at(front.long * u, 1.6);
        kit.light(p, s.y + tall + 0.2);
    }
}

/// Two slopes over a long box, a flat roof over anything else.
fn roof(kit: &mut Kit, shed: &Shed, y: f64) {
    let shape = poly::from_rings(std::slice::from_ref(&shed.ring));
    let sheet = look(Part::Sheet, 0, Tone::Silver);
    let walls = sides(&shed.ring);
    let Some(main) = walls.iter().max_by(|a, b| a.long.total_cmp(&b.long)) else {
        return;
    };
    let way = unit(sub(main.b, main.a));
    let m = middle(&shed.ring);
    let side = main.out;
    let reach = |d: P2| {
        let all = shed.ring.iter().map(|p| dot(sub(*p, m), d));
        all.fold([f64::MAX, f64::MIN], |r, v| [r[0].min(v), r[1].max(v)])
    };
    let (u, v) = (reach(way), reach(side));
    let full = (u[1] - u[0]) * (v[1] - v[0]);
    if poly::area(&shape) < 0.93 * full {
        lid(kit, &shape, y + shed.high, true, sheet);
        return;
    }
    let high = y + shed.high + 0.1;
    let rise = ((v[1] - v[0]) * 0.09).min(3.4);
    let at = |a: f64, b: f64, w: f64| {
        let p = add(m, add(mul(way, a), mul(side, b)));
        [p[0], high + w, p[1]]
    };
    let ridge = (v[0] + v[1]) / 2.0;
    let below = Some(at(0.0, ridge, -30.0));
    // Round, in six flat strips.
    let n = 6;
    let place = |k: usize| {
        let t = k as f64 / f64::from(n);
        let w = rise * (1.0 - (2.0 * t - 1.0).powi(2));
        (v[0] + (v[1] - v[0]) * t, w)
    };
    for k in 0..n as usize {
        let ((b0, w0), (b1, w1)) = (place(k), place(k + 1));
        let q = [
            at(u[0] - 0.4, b0, w0),
            at(u[1] + 0.4, b0, w0),
            at(u[1] + 0.4, b1, w1),
            at(u[0] - 0.4, b1, w1),
        ];
        kit.panel(q, below, sheet, [0.0, 0.0]);
    }
    for end in u {
        let mut points = vec![at(end, v[0], -0.2)];
        points.extend((0..=n as usize).map(|k| {
            let (b, w) = place(k);
            at(end, b, w)
        }));
        points.push(at(end, v[1], -0.2));
        let uv: Vec<P2> = points
            .iter()
            .map(|p| [dist(m, [p[0], p[2]]), p[1] - high])
            .collect();
        kit.face(&points, &uv, Some(at(0.0, ridge, 0.0)), sheet);
    }
}

/// White, eight-sided, with a cab that opens like a flower. Its height is estimated
/// from photographs.
fn tower(kit: &mut Kit, ring: &[P2]) {
    let m = middle(ring);
    let s = Spot {
        at: m,
        y: kit.ground(m),
        ahead: [0.0, -1.0],
    };
    let rim = |r: f64, w: f64, k: usize| {
        let turn = std::f64::consts::TAU * (k as f64 + 0.5) / 8.0;
        s.p(r * turn.cos(), r * turn.sin(), w)
    };
    let white = paint(Tone::Bright);
    let grey = paint(Tone::Silver);
    // From radius to radius and from height to height.
    let rings: [(f64, f64, f64, f64, [u8; 4]); 8] = [
        (4.3, 4.3, 0.0, SHAFT_M, white),
        (4.3, 6.9, SHAFT_M, NECK_M, white),
        (6.9, 6.9, NECK_M, NECK_M + 1.2, grey),
        (5.9, 5.9, NECK_M + 1.2, CAB_M - 2.4, white),
        (5.9, 6.9, CAB_M - 2.4, CAB_M + 0.9, glass()),
        (7.6, 7.6, CAB_M + 0.9, CAB_M + 1.5, white),
        (7.6, 4.0, CAB_M + 1.5, CAB_M + 2.3, white),
        (4.0, 0.0, CAB_M + 2.3, CAB_M + 2.5, white),
    ];
    kit.far = true;
    for (r0, r1, w0, w1, color) in rings {
        for k in 0..8 {
            let q = [
                rim(r0, w0, k),
                rim(r0, w0, k + 1),
                rim(r1, w1, k + 1),
                rim(r1, w1, k),
            ];
            kit.panel(
                q,
                Some(s.p(0.0, 0.0, (w0 + w1) / 2.0 - 0.5)),
                color,
                [0.0, 0.0],
            );
        }
    }
    for k in 0..8 {
        for (r, w, up) in [(6.9, NECK_M + 1.2, true), (7.6, CAB_M + 0.9, false)] {
            let inner = s.p(0.0, 0.0, if up { w - 5.0 } else { w + 5.0 });
            let t = [rim(r, w, k), rim(r, w, k + 1), s.p(0.0, 0.0, w)];
            kit.face(&t, &[[0.0; 2], [1.0, 0.0], [0.5, 1.0]], Some(inner), white);
        }
    }
    kit.far = false;
    // Windows of the stairs, a rail round the gallery and what stands on the roof.
    for k in 0..9 {
        let w = 3.0 + 3.4 * f64::from(k);
        kit.block(&s, [3.94, 4.02], [-0.35, 0.35], [w, w + 1.3], glass());
        kit.block(&s, [-4.02, -3.94], [-0.35, 0.35], [w, w + 1.3], glass());
    }
    for k in 0..8 {
        for w in [0.55, 1.05] {
            let y = NECK_M + 1.2 + w;
            kit.tube(rim(6.8, y, k), rim(6.8, y, k + 1), 0.03, 4, grey);
        }
    }
    kit.tube(
        s.p(0.0, 0.0, CAB_M + 2.4),
        s.p(0.0, 0.0, CAB_M + 7.0),
        0.09,
        6,
        steel(Tone::Silver),
    );
    for (u, v) in [(2.0, 1.0), (-1.5, 2.0), (0.5, -2.2)] {
        kit.tube(
            s.p(u, v, CAB_M + 2.3),
            s.p(u, v, CAB_M + 5.2),
            0.04,
            4,
            steel(Tone::Silver),
        );
    }
    kit.far = true;
    kit.block(
        &s,
        [-0.2, 0.2],
        [-0.2, 0.2],
        [CAB_M + 7.0, CAB_M + 7.4],
        lit(Tone::Red),
    );
    kit.far = false;
}
