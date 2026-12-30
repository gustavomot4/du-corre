//! What else is there: the bridge over the track, gantries, boards, the posts of
//! the marshals, sheds, tents, lamps and trees.

use dc_world::PropKind;

use super::ground::ROAD_HALF_M;
use super::kit::{Kit, Part, Spot, Tone, look};
use super::survey::{Drawn, Survey};
use crate::geo::{P2, Rect, add, dist, draw, hash, inside, lerp, mul, right, sub, unit, yaw_of};

/// Of `Shops::brands`: the ones that would pay for a race.
const BRANDS: u8 = 20;

pub fn build(kit: &mut Kit, survey: &Survey) {
    lights_of_the_start(kit, survey);
    footbridge(kit, survey);
    gantry(kit, survey, 3822.0, "INTERLAGOS");
    gantry(kit, survey, 1180.0, "SÃO PAULO");
    boards(kit, survey);
    corners(kit, survey);
    hoardings(kit, survey);
    for d in &survey.drawn {
        let seed = hash((d.points[0][0] * 10.0) as i64 as u64 ^ 77);
        match d.kind {
            "marshal" => marshal(kit, survey, d),
            "house" if !special(survey, d) => shed(kit, d, seed, 3.6),
            "hall" => shed(kit, d, seed, 7.0),
            "tent" => tent(kit, d),
            "container" => containers(kit, d),
            "arena" => super::arena::build(kit, d),
            _ => {}
        }
    }
    lamps(kit, survey);
    trees(kit, survey);
}

/// Buildings that are made one by one.
fn special(survey: &Survey, d: &Drawn) -> bool {
    let middle = Rect::around(&d.points).middle();
    survey.track.beside(middle).is_some_and(|b| {
        let straight = b.s > 4200.0 || b.s < 390.0;
        straight && b.lat > -82.0 && b.lat < 60.0
    })
}

fn beam(kit: &mut Kit, a: &Spot, b: &Spot, up: f64, tall: f64, deep: f64, tone: Tone) {
    let y = a.y.max(b.y) + up;
    let (p, q) = (a.p(0.0, 0.0, 0.0), b.p(0.0, 0.0, 0.0));
    let ahead = a.ahead;
    for side in [-deep / 2.0, deep / 2.0] {
        let at = |c: [f64; 3]| [c[0] + ahead[0] * side, y, c[2] + ahead[1] * side];
        kit.truss(at(p), at(q), [0.0, tall, 0.0], tone);
    }
    let steel = look(Part::Steel, 0, tone);
    for (s, at) in [(a, p), (b, q)] {
        for side in [-deep / 2.0, deep / 2.0] {
            let c = |w: f64| [at[0] + ahead[0] * side, w, at[2] + ahead[1] * side];
            kit.tube(c(s.y - 0.4), c(y + tall), 0.13, 6, steel);
        }
        let foot = Spot { ..*s };
        kit.block(
            &foot,
            [-0.8, 0.8],
            [-0.35, 0.35],
            [-0.3, 0.7],
            look(Part::Concrete, 0, Tone::White),
        );
    }
}

/// Five pairs of red lamps over the road, thirty metres past the line.
fn lights_of_the_start(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let s = survey.paint.start + 30.0;
    let half = track.at(s).half;
    let (a, b) = (
        kit.spot(track, s, half + 3.3),
        kit.spot(track, s, -(half + 2.1)),
    );
    kit.far = true;
    beam(kit, &a, &b, 6.6, 1.1, 0.9, Tone::White);
    kit.far = false;
    let y = a.y.max(b.y) + 6.6;
    let middle = Spot {
        y,
        ..kit.spot(track, s, 0.4)
    };
    for k in 0..5 {
        let v = (f64::from(k) - 2.0) * 1.35;
        kit.block(
            &middle,
            [-0.62, -0.38],
            [v - 0.38, v + 0.38],
            [-1.5, 0.9],
            look(Part::Paint, 0, Tone::Black),
        );
        for (row, tone) in [(-1.15, Tone::Red), (-0.45, Tone::Red), (0.35, Tone::Green)] {
            let on = 0;
            let (u, r) = (-0.63, 0.24);
            let ring: Vec<_> = (0..10)
                .map(|n| {
                    let turn = f64::from(n) / 10.0 * std::f64::consts::TAU;
                    middle.p(u, v + r * turn.cos(), row + r * turn.sin())
                })
                .collect();
            let uv: Vec<P2> = (0..10)
                .map(|n| {
                    let turn = f64::from(n) / 10.0 * std::f64::consts::TAU;
                    [r * turn.cos(), r * turn.sin()]
                })
                .collect();
            kit.face(
                &ring,
                &uv,
                Some(middle.p(1.0, v, row)),
                look(Part::Led, on, tone),
            );
        }
    }
}

/// The white corrugated bridge at the end of the straight.
fn footbridge(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let (a, b): (P2, P2) = ([-4466.0, 16026.0], [-4389.0, 16006.0]);
    let way = unit(sub(b, a));
    let deck = kit.ground(track.point(296.0, 0.0)) + 6.4;
    let spot = Spot {
        at: a,
        y: deck,
        ahead: way,
    };
    let long = dist(a, b);
    let sheet = look(Part::Sheet, 0, Tone::White);
    kit.far = true;
    kit.block(&spot, [0.0, long], [-1.6, 1.6], [0.0, 1.35], sheet);
    kit.block(&spot, [0.0, long], [-1.6, 1.6], [2.75, 3.15], sheet);
    let glass = look(Part::Fence, 1, Tone::Silver);
    for side in [-1.55, 1.55] {
        kit.panel(
            [
                spot.p(0.0, side, 1.35),
                spot.p(long, side, 1.35),
                spot.p(long, side, 2.75),
                spot.p(0.0, side, 2.75),
            ],
            None,
            glass,
            [0.0, 0.0],
        );
    }
    let concrete = look(Part::Concrete, 0, Tone::Beige);
    for u in [1.5, 13.6, long - 17.0, long - 1.5] {
        let at = add(a, mul(way, u));
        let foot = kit.ground(at) - deck;
        kit.block(
            &spot,
            [u - 0.45, u + 0.45],
            [-0.8, 0.8],
            [foot, 0.0],
            concrete,
        );
        kit.solid = false;
        let c = |v: f64, w: f64| spot.p(u, v, w);
        kit.stop([
            c(-0.9, foot),
            c(0.9, foot),
            c(0.9, foot + 3.0),
            c(-0.9, foot + 3.0),
        ]);
    }
    // Stairs at both ends, that turn back once on their way down.
    let steel = look(Part::Steel, 0, Tone::White);
    for (u, sign) in [(0.0, -1.0), (long, 1.0)] {
        let far_end = u + sign * 7.0;
        let foot = kit.ground(add(a, mul(way, u))) - deck;
        let half_way = foot / 2.0;
        kit.block(
            &spot,
            [u.min(u + sign * 1.6), u.max(u + sign * 1.6)],
            [-1.6, 4.8],
            [-0.2, 0.0],
            concrete,
        );
        kit.block(
            &spot,
            [
                far_end.min(far_end + sign * 1.6),
                far_end.max(far_end + sign * 1.6),
            ],
            [1.6, 6.2],
            [half_way - 0.2, half_way],
            concrete,
        );
        for (v, from, to, y0, y1) in [
            (3.2, u + sign * 1.6, far_end, 0.0, half_way),
            (4.8, far_end, u + sign * 1.6, half_way, foot),
        ] {
            let q = [
                spot.p(from, v - 0.8, y0),
                spot.p(to, v - 0.8, y1),
                spot.p(to, v + 0.8, y1),
                spot.p(from, v + 0.8, y0),
            ];
            kit.panel(
                q,
                Some(spot.p(from, v, foot - 5.0)),
                look(Part::Steps, 0, Tone::Grey),
                [2.0, 0.0],
            );
            for side in [-0.8, 0.8] {
                kit.panel(
                    [
                        spot.p(from, v + side, y0 - 0.2),
                        spot.p(to, v + side, y1 - 0.2),
                        spot.p(to, v + side, y1 + 1.0),
                        spot.p(from, v + side, y0 + 1.0),
                    ],
                    None,
                    look(Part::Sheet, 0, Tone::White),
                    [0.0, 0.0],
                );
            }
        }
        for (x, v) in [
            (u + sign * 1.5, 4.6),
            (far_end + sign * 1.5, 1.8),
            (far_end + sign * 1.5, 6.0),
        ] {
            kit.tube(spot.p(x, v, foot - 0.5), spot.p(x, v, 0.0), 0.12, 5, steel);
        }
    }
    kit.far = false;
    // Its name, on both faces.
    let text = "AUTÓDROMO DE INTERLAGOS";
    let tall = 0.85;
    let wide = super::letters::width(text) * tall;
    let ink = look(Part::Paint, 0, Tone::Navy);
    let from = 13.6 + (long - 30.0 - wide) / 2.0;
    kit.write(text, spot.p(from, 1.63, 0.25), way, tall, ink);
    kit.write(
        text,
        spot.p(from + wide, -1.63, 0.25),
        mul(way, -1.0),
        tall,
        ink,
    );
}

fn gantry(kit: &mut Kit, survey: &Survey, s: f64, text: &str) {
    let track = &survey.track;
    let half = track.at(s).half;
    let (a, b) = (
        kit.spot(track, s, half + 3.0),
        kit.spot(track, s, -(half + 3.0)),
    );
    kit.far = true;
    beam(kit, &a, &b, 6.2, 1.0, 0.8, Tone::White);
    let y = a.y.max(b.y) + 6.0;
    let spot = Spot {
        y,
        ..kit.spot(track, s, 0.0)
    };
    let wide = half * 0.86;
    kit.block(
        &spot,
        [-0.62, -0.5],
        [-wide, wide],
        [-0.1, 1.5],
        look(Part::Paint, 0, Tone::Teal),
    );
    kit.far = false;
    // Read by who drives: to the right of who looks ahead.
    let tall = 0.95;
    let long = super::letters::width(text) * tall;
    let way = right(spot.ahead);
    kit.write(
        text,
        spot.p(-0.64, -long / 2.0, 0.22),
        way,
        tall,
        look(Part::Paint, 1, Tone::White),
    );
}

/// Metres left to the corners where they brake, on the outside.
fn boards(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    for (corner, side) in [
        (328.0, 1.0),
        (1352.0, 1.0),
        (1995.0, -1.0),
        (2690.0, -1.0),
        (3222.0, 1.0),
    ] {
        for (metres, text) in [(200.0, "200"), (150.0, "150"), (100.0, "100"), (50.0, "50")] {
            let s = corner - metres;
            let lat = side * (track.at(s).half + 2.35);
            let spot = kit.spot(track, s, lat);
            kit.tube(
                spot.p(0.0, 0.0, 0.0),
                spot.p(0.0, 0.0, 1.3),
                0.04,
                4,
                look(Part::Steel, 0, Tone::Grey),
            );
            kit.block(
                &spot,
                [-0.04, 0.04],
                [-0.62, 0.62],
                [0.95, 1.95],
                look(Part::Paint, 0, Tone::White),
            );
            let tall = 0.62;
            let long = super::letters::width(text) * tall;
            let way = right(spot.ahead);
            kit.write(
                text,
                spot.p(-0.05, -long / 2.0, 1.14),
                way,
                tall,
                look(Part::Paint, 0, Tone::Black),
            );
        }
    }
}

pub const CORNERS: [(f64, f64, &str); 13] = [
    (300.0, 1.0, "S DO SENNA"),
    (560.0, 1.0, "CURVA DO SOL"),
    (960.0, 1.0, "RETA OPOSTA"),
    (1338.0, 1.0, "DESCIDA DO LAGO"),
    (1985.0, -1.0, "FERRADURA"),
    (2280.0, -1.0, "LARANJINHA"),
    (2470.0, 1.0, "PINHEIRINHO"),
    (2676.0, -1.0, "BICO DE PATO"),
    (2930.0, 1.0, "MERGULHO"),
    (3190.0, 1.0, "JUNÇÃO"),
    (3470.0, 1.0, "SUBIDA DOS BOXES"),
    (3750.0, 1.0, "ARQUIBANCADAS"),
    (4212.0, 1.0, "RETA DOS BOXES"),
];

/// The names of the corners, white on green over the rail.
fn corners(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    for (s, side, name) in CORNERS {
        let Some(out) = clear_side(survey, s, side, 9.0) else {
            continue;
        };
        let spot = kit.spot(track, s, side * out);
        let tall = 0.6;
        let long = super::letters::width(name) * tall;
        let half = long / 2.0 + 0.35;
        kit.far = true;
        kit.block(
            &spot,
            [-0.05, 0.05],
            [-half, half],
            [1.5, 2.6],
            look(Part::Paint, 0, Tone::Green),
        );
        kit.far = false;
        for v in [-half * 0.8, half * 0.8] {
            kit.tube(
                spot.p(0.06, v, 0.0),
                spot.p(0.06, v, 2.5),
                0.05,
                4,
                look(Part::Steel, 0, Tone::Grey),
            );
        }
        let way = right(spot.ahead);
        kit.write(
            name,
            spot.p(-0.06, -long / 2.0, 1.74),
            way,
            tall,
            look(Part::Paint, 0, Tone::White),
        );
    }
}

/// How far from the middle of the track something may stand on that side: past the
/// first fence, or `most` metres from its edge.
fn clear_side(survey: &Survey, s: f64, side: f64, most: f64) -> Option<f64> {
    let p = survey.track.at(s);
    let out = mul(right(p.ahead), side);
    let edge = p.half;
    let hit = super::barriers::first_fence(survey, p.at, out, edge + 1.0, edge + 40.0);
    Some(hit.map_or(edge + most, |d| (d + 1.2).min(edge + 40.0)))
}

/// Boards of the brands of the city on the rail, where cameras look.
fn hoardings(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let lap = track.length;
    let runs: [(f64, f64, f64, f64); 9] = [
        (4240.0, lap + 280.0, 1.0, 2.52),
        (380.0, 470.0, 1.0, 0.0),
        (600.0, 760.0, 1.0, 0.0),
        (900.0, 1330.0, 1.0, 0.0),
        (1400.0, 1560.0, 1.0, 0.0),
        (2010.0, 2140.0, -1.0, 0.0),
        (2430.0, 2560.0, 1.0, 0.0),
        (3000.0, 3240.0, 1.0, 0.0),
        (3560.0, 3700.0, 1.0, 0.0),
    ];
    let mut turn = 0u64;
    for (from, to, side, lat) in runs {
        let mut s = from;
        while s + 4.0 < to {
            turn += 1;
            let group = turn / 5;
            let brand = (hash(group + 31) % u64::from(BRANDS)) as u8;
            let place = |s: f64| -> Option<P2> {
                let p = track.at(s);
                if lat > 0.0 {
                    return Some(track.point(s, side * (p.half + lat)));
                }
                let out = mul(right(p.ahead), side);
                let d =
                    super::barriers::first_fence(survey, p.at, out, p.half + 2.0, p.half + 42.0)?;
                // In front of the tyres, where there are some.
                Some(add(p.at, mul(out, d - 0.95)))
            };
            // Read from the track: to the right of who looks at that side.
            let ends = if side > 0.0 {
                [s, s + 4.0]
            } else {
                [s + 4.0, s]
            };
            if let (Some(a), Some(b)) = (place(ends[0]), place(ends[1]))
                && (3.2..5.2).contains(&dist(a, b))
            {
                let (a, b) = if side > 0.0 { (b, a) } else { (a, b) };
                let y = [kit.ground(a) + 0.08, kit.ground(b) + 0.08];
                let mid = lerp(a, b, 0.5);
                if crate::geo::dot(right(unit(sub(b, a))), sub(track.at(s).at, mid)) > 0.0 {
                    kit.advert([a[0], y[0], a[1]], [b[0], y[1], b[1]], brand);
                } else {
                    kit.advert([b[0], y[1], b[1]], [a[0], y[0], a[1]], brand);
                }
            }
            s += 4.05;
        }
    }
}

/// A cabin on short legs with its number and a panel of light for the flags.
fn marshal(kit: &mut Kit, survey: &Survey, d: &Drawn) {
    let middle = Rect::around(&d.points).middle();
    let spot = super::stands::facing(&survey.track, middle, kit.ground(middle));
    let Some(b) = survey.track.beside(middle) else {
        return;
    };
    let toward = -b.lat.signum();
    let orange = look(Part::Sheet, 0, Tone::Orange);
    let white = look(Part::Sheet, 0, Tone::White);
    kit.far = true;
    kit.block(&spot, [-1.35, 1.35], [-1.2, 1.2], [0.0, 2.0], white);
    kit.block(&spot, [-1.35, 1.35], [-1.2, 1.2], [2.95, 3.2], orange);
    kit.far = false;
    for (u, v) in [(-1.3, -1.15), (1.3, -1.15), (1.3, 1.15), (-1.3, 1.15)] {
        kit.tube(
            spot.p(u, v, 2.0),
            spot.p(u, v, 3.0),
            0.05,
            4,
            look(Part::Steel, 0, Tone::White),
        );
    }
    let front = toward * 1.22;
    kit.block(
        &spot,
        [-0.5, 0.5],
        [
            front.min(front + toward * 0.04),
            front.max(front + toward * 0.04),
        ],
        [0.7, 1.7],
        look(Part::Paint, 0, Tone::Navy),
    );
    let tall = 0.7;
    let long = super::letters::width(d.name) * tall;
    let way = mul(spot.ahead, toward);
    let start = spot.p(-toward * long / 2.0, front + toward * 0.06, 0.85);
    kit.write(d.name, start, way, tall, look(Part::Paint, 0, Tone::White));
    // It faces who comes.
    let panel = Spot {
        at: add(
            spot.at,
            add(mul(spot.ahead, -1.6), mul(right(spot.ahead), toward * 1.3)),
        ),
        ..spot
    };
    kit.tube(
        panel.p(0.0, 0.0, 0.0),
        panel.p(0.0, 0.0, 2.3),
        0.06,
        5,
        look(Part::Steel, 0, Tone::Black),
    );
    kit.block(
        &panel,
        [-0.08, 0.08],
        [-0.55, 0.55],
        [2.2, 3.1],
        look(Part::Paint, 0, Tone::Black),
    );
    kit.block(
        &panel,
        [-0.10, -0.08],
        [-0.5, 0.5],
        [2.25, 3.05],
        look(Part::Led, 0, Tone::Green),
    );
    let c = |u: f64, v: f64, w: f64| spot.p(u, v, w);
    for v in [-1.2, 1.2] {
        kit.stop([
            c(-1.35, v, 0.0),
            c(1.35, v, 0.0),
            c(1.35, v, 2.0),
            c(-1.35, v, 2.0),
        ]);
    }
    for u in [-1.35, 1.35] {
        kit.stop([
            c(u, -1.2, 0.0),
            c(u, 1.2, 0.0),
            c(u, 1.2, 2.0),
            c(u, -1.2, 2.0),
        ]);
    }
}

/// Walls around an outline and a flat roof.
fn shed(kit: &mut Kit, d: &Drawn, seed: u64, high: f64) {
    let ring = &d.points;
    let size = crate::geo::area2(ring).abs() / 2.0;
    let middle = Rect::around(ring).middle();
    let high = high * (0.85 + 0.35 * draw(seed, 1)) + if size > 600.0 { 1.6 } else { 0.0 };
    let foot = ring.iter().map(|p| kit.ground(*p)).fold(f64::MAX, f64::min);
    let top = ring.iter().map(|p| kit.ground(*p)).fold(f64::MIN, f64::max) + high;
    let tones = [Tone::White, Tone::Beige, Tone::White, Tone::Silver];
    let tone = tones[(draw(seed, 2) * 4.0) as usize % 4];
    let part = if high > 6.0 {
        Part::Sheet
    } else {
        Part::Concrete
    };
    let wall = look(part, 0, tone);
    let glass = look(Part::Glazing, 0, Tone::White);
    let inner = [middle[0], (foot + top) / 2.0, middle[1]];
    kit.far = true;
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let q = |y0: f64, y1: f64| {
            [
                [a[0], y0, a[1]],
                [b[0], y0, b[1]],
                [b[0], y1, b[1]],
                [a[0], y1, a[1]],
            ]
        };
        let long = dist(a, b);
        if long < 0.05 {
            continue;
        }
        kit.panel(q(foot - 0.3, top - 1.9), Some(inner), wall, [0.0, 0.0]);
        let band = if long > 6.0 { glass } else { wall };
        kit.panel(q(top - 1.9, top - 0.8), Some(inner), band, [0.0, 0.0]);
        kit.panel(q(top - 0.8, top + 0.3), Some(inner), wall, [0.0, high]);
        kit.stop(q(foot - 0.3, foot + 3.5));
    }
    let shape = vec![crate::poly::piece(ring)];
    let mut lid = Vec::new();
    for s in &shape {
        crate::poly::triangulate(s, |t| lid.push(t.map(crate::poly::p2)));
    }
    let roof = look(Part::Floor, 0, Tone::Grey);
    for t in lid {
        let points = t.map(|p| [p[0], top, p[1]]);
        let below = [points[0][0], top - 9.0, points[0][2]];
        kit.face(&points, &t, Some(below), roof);
    }
    kit.far = false;
}

/// Freight containers side by side, some one on top of another: the first side of
/// the ring is as long as they are, one or two of them.
fn containers(kit: &mut Kit, d: &Drawn) {
    const LONG_M: f64 = 12.19;
    const WIDE_M: f64 = 2.44;
    const HIGH_M: f64 = 2.59;
    let &[a, b, c, ..] = d.points.as_slice() else {
        return;
    };
    let (along, across) = (sub(b, a), sub(c, b));
    let (ahead, row) = (crate::geo::unit(along), crate::geo::unit(across));
    let deep = (crate::geo::len(along) / LONG_M).round().max(1.0) as usize;
    let count = (crate::geo::len(across) / (WIDE_M + 0.12)) as usize;
    let tones = [
        Tone::Yellow,
        Tone::Navy,
        Tone::Yellow,
        Tone::Red,
        Tone::Silver,
        Tone::Charcoal,
    ];
    for k in 0..deep * count {
        let seed = hash(k as u64 ^ ((a[0] * 10.0) as i64 as u64));
        let (u, v) = ((k / count) as f64, (k % count) as f64);
        let at = add(
            a,
            add(
                mul(ahead, (u + 0.5) * (LONG_M + 0.3)),
                mul(row, (v + 0.5) * (WIDE_M + 0.12)),
            ),
        );
        let spot = Spot {
            at,
            y: kit.ground(at),
            ahead,
        };
        let floors = if draw(seed, 1) < 0.35 { 2 } else { 1 };
        kit.far = true;
        kit.solid = true;
        for floor in 0..floors {
            let tone = tones[(draw(seed, 2 + floor) * tones.len() as f64) as usize % tones.len()];
            let foot = f64::from(floor as u32) * HIGH_M + 0.02;
            kit.block(
                &spot,
                [-LONG_M / 2.0, LONG_M / 2.0],
                [-WIDE_M / 2.0, WIDE_M / 2.0],
                [foot, foot + HIGH_M - 0.02],
                look(Part::Sheet, 0, tone),
            );
        }
        kit.far = false;
        kit.solid = false;
    }
}

/// White pyramids of cloth, one after the other.
fn tent(kit: &mut Kit, d: &Drawn) {
    let ring = &d.points;
    if ring.len() < 3 {
        return;
    }
    // Along its longest side.
    let mut best = (0.0, [1.0, 0.0]);
    for k in 0..ring.len() {
        let e = sub(ring[(k + 1) % ring.len()], ring[k]);
        let long = crate::geo::len(e);
        if long > best.0 {
            best = (long, unit(e));
        }
    }
    let way = best.1;
    let side = right(way);
    let span = |axis: P2| {
        let all: Vec<f64> = ring.iter().map(|p| crate::geo::dot(*p, axis)).collect();
        let lo = all.iter().copied().fold(f64::MAX, f64::min);
        let hi = all.iter().copied().fold(f64::MIN, f64::max);
        [lo, hi]
    };
    let (u, v) = (span(way), span(side));
    let (long, wide) = (u[1] - u[0], v[1] - v[0]);
    let count = (long / wide.max(3.0)).round().clamp(1.0, 8.0) as usize;
    let cell = long / count as f64;
    let cloth = look(Part::Cloth, 1, Tone::White);
    let steel = look(Part::Steel, 0, Tone::White);
    for k in 0..count {
        let middle = add(
            mul(way, u[0] + (k as f64 + 0.5) * cell),
            mul(side, (v[0] + v[1]) / 2.0),
        );
        let spot = Spot {
            at: middle,
            y: kit.ground(middle),
            ahead: way,
        };
        let (hu, hv) = (cell / 2.0 - 0.05, wide / 2.0);
        let rim = [(-hu, -hv), (hu, -hv), (hu, hv), (-hu, hv)];
        for n in 0..4 {
            let (a, b) = (rim[n], rim[(n + 1) % 4]);
            kit.tube(spot.p(a.0, a.1, 0.0), spot.p(a.0, a.1, 2.8), 0.06, 4, steel);
            kit.far = true;
            // It hangs in a curve from its tip.
            let waist = |c: (f64, f64)| spot.p(c.0 * 0.42, c.1 * 0.42, 3.75);
            let q = [
                spot.p(a.0, a.1, 2.8),
                spot.p(b.0, b.1, 2.8),
                waist(b),
                waist(a),
            ];
            kit.panel(q, Some(spot.p(0.0, 0.0, 0.0)), cloth, [0.0, 0.0]);
            let tip = [waist(a), waist(b), spot.p(0.0, 0.0, 5.3)];
            kit.face(
                &tip,
                &[[0.0, 0.0], [cell * 0.4, 0.0], [cell * 0.2, 2.0]],
                Some(spot.p(0.0, 0.0, 0.0)),
                cloth,
            );
            kit.far = false;
        }
    }
}

/// Posts along the roads inside, and tall ones by the pits.
fn lamps(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let busy = |p: P2| {
        track.beside(p).is_some_and(|b| b.lat.abs() < 23.0)
            || survey.by_a_road(p, ROAD_HALF_M + 0.4)
            || survey.pit.beside(p).is_some_and(|b| b.lat.abs() < 9.0)
            || survey
                .drawn
                .iter()
                .filter(|d| {
                    matches!(
                        d.kind,
                        "house" | "hall" | "tent" | "container" | "arena" | "lake"
                    )
                })
                .any(|d| inside(p, std::slice::from_ref(&d.points)))
    };
    let mut placed: Vec<P2> = Vec::new();
    for d in survey.of("road") {
        let mut left = 12.0;
        for w in d.points.windows(2) {
            let long = dist(w[0], w[1]);
            let way = unit(sub(w[1], w[0]));
            while left < long {
                let p = add(lerp(w[0], w[1], left / long), mul(right(way), 3.6));
                if !busy(p) && kit.is_free(p, 0.6) && placed.iter().all(|q| dist(*q, p) > 26.0) {
                    placed.push(p);
                    let y = kit.ground(p);
                    kit.prop(
                        PropKind::StreetLight,
                        p,
                        y,
                        yaw_of(mul(right(way), -1.0)),
                        1.0,
                    );
                }
                left += 36.0;
            }
            left -= long;
        }
    }
    // Behind the stands and the pit building.
    for (s, lat) in [
        (47.0, 24.0),
        (122.0, 24.0),
        (4226.0, 24.0),
        (300.0, 26.0),
        (4092.0, 24.0),
    ] {
        let p = track.point(s, lat);
        let y = kit.ground(p);
        kit.prop(PropKind::Mast, p, y, 0.0, 1.0);
    }
}

fn trees(kit: &mut Kit, survey: &Survey) {
    let clear = |p: P2| {
        let far_from = |line: &super::survey::Line, room: f64| {
            line.beside(p)
                .is_none_or(|b| b.lat.abs() > line.at(b.s).half + room)
        };
        far_from(&survey.track, 15.0)
            && !survey.by_a_road(p, ROAD_HALF_M + 1.3)
            && far_from(&survey.pit, 7.0)
            && !survey
                .drawn
                .iter()
                .filter(|d| matches!(d.kind, "house" | "hall" | "tent" | "arena" | "lake"))
                .any(|d| inside(p, std::slice::from_ref(&d.points)))
    };
    let one = |kit: &mut Kit, kind: PropKind, p: P2, seed: u64| {
        if clear(p) {
            let y = kit.ground(p);
            let turn = draw(seed, 3) * std::f64::consts::TAU;
            let scale = 0.8 + 0.5 * draw(seed, 4);
            kit.prop(kind, p, y, turn as f32, scale as f32);
        }
    };
    for (n, d) in survey.of("tree").enumerate() {
        one(kit, PropKind::Tree, d.points[0], n as u64);
    }
    for (n, d) in survey.of("trees").enumerate() {
        for (k, p) in super::kit::walked(&d.points, 7.0).into_iter().enumerate() {
            one(kit, PropKind::Tree, p, (n * 1000 + k) as u64);
        }
    }
    for (kind, room, prop) in [
        ("wood", 6.5, PropKind::Grove),
        ("scrub", 11.0, PropKind::Bush),
    ] {
        for d in survey.of(kind) {
            let r = Rect::around(&d.points);
            let (nx, nz) = (
                ((r.max[0] - r.min[0]) / room) as usize + 1,
                ((r.max[1] - r.min[1]) / room) as usize + 1,
            );
            for k in 0..nx * nz {
                let seed = hash(k as u64 ^ ((r.min[0] as i64 as u64) << 20));
                let p = [
                    r.min[0] + ((k % nx) as f64 + draw(seed, 1)) * room,
                    r.min[1] + ((k / nx) as f64 + draw(seed, 2)) * room,
                ];
                if inside(p, std::slice::from_ref(&d.points)) {
                    one(kit, prop, p, seed);
                }
            }
        }
    }
}
