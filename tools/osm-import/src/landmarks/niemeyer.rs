//! What Oscar Niemeyer left in the Parque Ibirapuera: the marquise that ties
//! the pavilions together, the Oca, the Auditório and the pavilions themselves.
//! Plans and heights are those of OpenStreetMap, the rest comes from
//! photographs. Sources in docs/mapa.md.

use super::Landmark;
use super::figures::{Man, Statue, Wear};
use super::park::{Finish, Stage};
use crate::buildings::Body;
use crate::geo::{P2, Rect, add, area2, dist, dot, inside, lerp, mul, project, right, sub, unit};
use crate::ground::KERB_M;
use crate::mesh::BlockBuilder;
use crate::poly::{self, Shapes};
use crate::sculpt::{Axes, P3, plus};
use crate::terrain::Terrain;

const UP: P3 = [0.0, 1.0, 0.0];
const DOWN: P3 = [0.0, -1.0, 0.0];

fn middle(body: &Body) -> P2 {
    lerp(body.bounds.min, body.bounds.max, 0.5)
}

/// Counted so that the inside lies to the left of the way round, whatever the
/// map says: out is then `right`.
fn round(ring: &[P2]) -> Vec<P2> {
    let mut ring = ring.to_vec();
    if ring.first() == ring.last() {
        ring.pop();
    }
    if area2(&ring) > 0.0 {
        ring.reverse();
    }
    ring
}

/// Two corners of the plan and the way out between them.
fn sides_of(ring: &[P2]) -> impl Iterator<Item = (P2, P2, P2)> + '_ {
    (0..ring.len()).map(|k| {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        (a, b, right(unit(sub(b, a))))
    })
}

fn stand(p: P2, y: f64) -> P3 {
    [p[0], y, p[1]]
}

fn flat(n: P2) -> P3 {
    [n[0], 0.0, n[1]]
}

// ---- the marquise

/// From the floor to the ceiling at the lowest, and the band round the slab, m.
const CLEAR: f64 = 3.6;
const BAND: f64 = 0.78;
/// Between two columns, and from them to the edge.
const EVERY: f64 = 11.0;
const INWARD: f64 = 3.4;

/// Under a flat slab of 28,000 m² one goes from pavilion to pavilion. Drawn in
/// the blocks it lies in, as the ground is.
pub fn marquise_in(
    body: &Body,
    terrain: &Terrain,
    bounds: &Rect,
    near: bool,
    block: &mut BlockBuilder,
) {
    if !body.bounds.overlaps(bounds) {
        return;
    }
    let whole = vec![body.shape.clone()];
    let mine = poly::intersect(&whole, &poly::rect(bounds));
    if mine.is_empty() {
        return;
    }
    let rings = &body.rings;
    let floor = rings
        .iter()
        .flatten()
        .map(|p| terrain.height(*p))
        .fold(f64::MIN, f64::max);
    let ceiling = floor + KERB_M + CLEAR;
    // The map is the frame: x and z are those of the world.
    let mut s = Stage::new(Landmark::Marquise, ([0.0; 2], [1.0, 0.0]), 0.0, near, block);
    s.sheet(&mine, ceiling + BAND, UP, Finish::Lid);
    s.sheet(&mine, ceiling + 0.12, DOWN, Finish::Soffit);
    let holds = |p: P2| (0..2).all(|k| p[k] >= bounds.min[k] && p[k] < bounds.max[k]);
    for (n, ring) in poly::to_rings(&body.shape).iter().enumerate() {
        let mut ring = round(ring);
        if n > 0 {
            ring.reverse();
        }
        let bend = |k: usize| {
            let way = |k: usize| {
                let k = k % ring.len();
                right(unit(sub(ring[(k + 1) % ring.len()], ring[k])))
            };
            let (a, b) = (way(k + ring.len() - 1), way(k));
            // Round where the map has short pieces, sharp at a corner.
            if dot(a, b) > 0.8 {
                (unit(add(a, b)), unit(add(a, b)))
            } else {
                (a, b)
            }
        };
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            if !holds(lerp(a, b, 0.5)) {
                continue;
            }
            let (na, nb) = (flat(bend(k).1), flat(bend(k + 1).0));
            let y = [ceiling, ceiling + BAND];
            s.bent(
                [
                    stand(a, y[0]),
                    stand(b, y[0]),
                    stand(b, y[1]),
                    stand(a, y[1]),
                ],
                [na, nb, nb, na],
                Finish::Rim,
            );
            // Its lower edge hangs a hand below the ceiling.
            let deep = |p: P2, n: P3| sub(p, mul([n[0], n[2]], 0.35));
            let lip = [a, b, deep(b, nb), deep(a, na)].map(|p| stand(p, ceiling));
            s.quad(lip, DOWN, Finish::Rim);
        }
    }
    if !near {
        return;
    }
    s.floor(&mine, terrain, Finish::Floor);
    for p in columns(rings) {
        if holds(p) {
            let foot = terrain.height(p) + KERB_M;
            s.column(p, [foot - 0.2, ceiling + 0.14], 0.27, Finish::White);
        }
    }
}

/// A row along every edge, and between the rows a grid.
fn columns(rings: &[Vec<P2>]) -> Vec<P2> {
    let edges: Vec<[P2; 2]> = rings
        .iter()
        .flat_map(|r| (0..r.len()).map(|k| [r[k], r[(k + 1) % r.len()]]))
        .collect();
    let to_edge = |p: P2| {
        edges
            .iter()
            .map(|[a, b]| project(p, *a, *b).1)
            .fold(f64::MAX, f64::min)
    };
    let mut found: Vec<P2> = Vec::new();
    let mut put = |p: P2, room: f64| {
        if inside(p, rings) && to_edge(p) > INWARD - 0.3 && found.iter().all(|q| dist(*q, p) > room)
        {
            found.push(p);
        }
    };
    for (n, ring) in rings.iter().enumerate() {
        let mut ring = round(ring);
        if n > 0 {
            ring.reverse();
        }
        let mut left = 0.0;
        for (a, b, out) in sides_of(&ring) {
            let long = dist(a, b);
            while left < long {
                let p = sub(lerp(a, b, left / long.max(1e-9)), mul(out, INWARD));
                put(p, EVERY * 0.75);
                left += EVERY / 4.0;
            }
            left -= long;
        }
    }
    let bounds = Rect::around(rings.iter().flatten());
    let steps = |k: usize| ((bounds.max[k] - bounds.min[k]) / EVERY) as i32 + 1;
    for j in 0..steps(1) {
        for i in 0..steps(0) {
            let p = add(bounds.min, [f64::from(i) * EVERY, f64::from(j) * EVERY]);
            put(p, EVERY * 0.85);
        }
    }
    found
}

// ---- the Oca

/// Half the dome at the ground, and how high it is, m.
const OCA: P2 = [38.0, 18.0];
const EYES: usize = 32;

pub fn oca(body: &Body, near: bool, block: &mut BlockBuilder) {
    let at = middle(body);
    let radius = (OCA[0].powi(2) + OCA[1].powi(2)) / (2.0 * OCA[1]);
    let mut s = Stage::new(Landmark::Oca, (at, [1.0, 0.0]), body.street, near, block);
    let (across, up) = if near { (64, 14) } else { (24, 5) };
    let most = (OCA[0] / radius).asin();
    let turn = std::f64::consts::TAU;
    let point = |i: usize, j: usize| -> (P3, P3) {
        let a = turn * i as f64 / across as f64;
        let down = most * (1.0 - j as f64 / up as f64);
        let n = [down.sin() * a.cos(), down.cos(), down.sin() * a.sin()];
        let p = [
            n[0] * radius,
            n[1] * radius - radius + OCA[1],
            n[2] * radius,
        ];
        (p, n)
    };
    for j in 0..up {
        for i in 0..across {
            let c = [
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            ];
            s.bent(c.map(|c| c.0), c.map(|c| c.1), Finish::Shell);
        }
    }
    // The skirt goes on into the lawn, whatever the ground does.
    for i in 0..across {
        let (a, b) = (point(i, 0), point(i + 1, 0));
        let low = |p: P3| [p[0] * 1.01, -1.2, p[2] * 1.01];
        s.bent(
            [low(a.0), low(b.0), b.0, a.0],
            [a.1, b.1, b.1, a.1],
            Finish::Shell,
        );
    }
    if !near {
        return;
    }
    // Round windows all the way round, a little above the lawn.
    let down = ((2.2 + radius - OCA[1]) / radius).acos();
    for k in 0..EYES {
        let a = turn * (k as f64 + 0.5) / EYES as f64;
        let n = [down.sin() * a.cos(), down.cos(), down.sin() * a.sin()];
        let at = [
            n[0] * radius,
            n[1] * radius - radius + OCA[1],
            n[2] * radius,
        ];
        eye(&mut s, n, at);
    }
    // The door towards the marquise, under a thin slab.
    let way = unit(sub([-60.0, 2830.0], at));
    let side = right(way);
    let p = |x: f64, out: f64, y: f64| -> P3 {
        let q = add(mul(side, x), mul(way, out));
        [q[0], y, q[1]]
    };
    let (w, r) = (4.6, OCA[0]);
    s.tower(
        [
            p(-w, r - 6.0, 0.0),
            p(w, r - 6.0, 0.0),
            p(w, r + 0.2, 0.0),
            p(-w, r + 0.2, 0.0),
        ],
        [
            p(-w, r - 6.0, 3.0),
            p(w, r - 6.0, 3.0),
            p(w, r + 0.2, 3.0),
            p(-w, r + 0.2, 3.0),
        ],
        Finish::White,
    );
    let glass = [
        p(-w + 0.3, r + 0.24, 0.05),
        p(w - 0.3, r + 0.24, 0.05),
        p(w - 0.3, r + 0.24, 2.7),
        p(-w + 0.3, r + 0.24, 2.7),
    ];
    s.quad(glass, flat(way), Finish::Curtain);
    let slab = |y: f64| {
        [
            p(-w - 0.6, r - 2.0, y),
            p(w + 0.6, r - 2.0, y),
            p(w + 0.6, r + 5.0, y),
            p(-w - 0.6, r + 5.0, y),
        ]
    };
    s.tower(slab(3.0), slab(3.22), Finish::White);
    s.quad(slab(3.0), DOWN, Finish::White);
    let ring: Vec<P2> = (0..24)
        .map(|k| turn * f64::from(k) / 24.0)
        .map(|a| [OCA[0] * a.cos(), OCA[0] * a.sin()])
        .collect();
    for (a, b, _) in sides_of(&ring) {
        s.barrier([a, b], [-1.0, 5.0]);
    }
}

/// A round pane that lies flush in the shell.
fn eye(s: &mut Stage<'_>, n: P3, at: P3) {
    const SIDES: usize = 20;
    let axes = Axes::new(n, UP);
    let point = |k: usize, r: f64, out: f64| {
        let (y, x) = (std::f64::consts::TAU * k as f64 / SIDES as f64).sin_cos();
        plus(at, axes.at([x * r, out, y * r]))
    };
    for k in 0..SIDES {
        let ring = |r: P2, y: P2| {
            [
                point(k, r[0], y[0]),
                point(k + 1, r[0], y[0]),
                point(k + 1, r[1], y[1]),
                point(k, r[1], y[1]),
            ]
        };
        s.quad(ring([1.0, 1.13], [0.07, 0.01]), n, Finish::Rim);
        s.quad(ring([0.0, 1.0], [0.05, 0.05]), n, Finish::Pane);
    }
}

// ---- the pavilions

/// How one of the long pavilions is built.
#[derive(Clone, Copy)]
struct Pavilion {
    height: f64,
    floors: usize,
    /// White pillars that lean out before the glass.
    leaning: bool,
    /// Upright blades before the side the afternoon sun is on.
    blades: bool,
}

pub fn pavilion(
    landmark: Landmark,
    body: &Body,
    terrain: &Terrain,
    near: bool,
    block: &mut BlockBuilder,
) {
    let how = match landmark {
        Landmark::Bienal => Pavilion {
            height: 22.4,
            floors: 4,
            leaning: false,
            blades: true,
        },
        Landmark::AfroMuseum => Pavilion {
            height: 11.7,
            floors: 2,
            leaning: true,
            blades: false,
        },
        _ => Pavilion {
            height: 13.2,
            floors: 2,
            leaning: true,
            blades: false,
        },
    };
    let mut s = Stage::new(landmark, ([0.0; 2], [1.0, 0.0]), body.street, near, block);
    let shape: Shapes = vec![body.shape.clone()];
    s.sheet(&shape, how.height - 0.35, UP, Finish::Lid);
    for (n, ring) in poly::to_rings(&body.shape).iter().enumerate() {
        let mut ring = round(ring);
        if n > 0 {
            ring.reverse();
        }
        for (a, b, out) in sides_of(&ring) {
            face(&mut s, &how, terrain, (a, b, out), body.street);
        }
    }
}

fn face(
    s: &mut Stage<'_>,
    how: &Pavilion,
    terrain: &Terrain,
    (a, b, out): (P2, P2, P2),
    street: f64,
) {
    const SLAB: f64 = 0.55;
    let long = dist(a, b);
    let way = unit(sub(b, a));
    let foot = terrain.height(a).min(terrain.height(b)) - street - 0.4;
    let storey = how.height / how.floors as f64;
    let top = how.height;
    let wall = |from: f64, to: f64, y: [f64; 2], deep: f64| -> [P3; 4] {
        let p = |t: f64| sub(add(a, mul(way, t)), mul(out, deep));
        [
            stand(p(from), y[0]),
            stand(p(to), y[0]),
            stand(p(to), y[1]),
            stand(p(from), y[1]),
        ]
    };
    let n = flat(out);
    s.barrier([a, b], [foot, top.min(6.0)]);
    // The short ends are blind and white.
    if long < 60.0 {
        s.quad(wall(0.0, long, [foot, top], 0.0), n, Finish::White);
        if s.near && long > 20.0 {
            s.quad(
                wall(long * 0.5 - 3.0, long * 0.5 + 3.0, [0.0, 3.0], -0.03),
                n,
                Finish::Curtain,
            );
        }
        return;
    }
    let deep = if how.leaning { 1.6 } else { 0.55 };
    let sunny = how.blades && out[1] < 0.0;
    for k in 0..how.floors {
        let y = storey * k as f64;
        let low = if k == 0 { foot } else { y };
        s.quad(
            wall(0.0, long, [low, y + storey - SLAB], deep),
            n,
            Finish::Curtain,
        );
        let band = [y + storey - SLAB, y + storey];
        s.quad(wall(0.0, long, band, 0.0), n, Finish::White);
        for (y, toward) in [(band[0], DOWN), (band[1], UP)] {
            let (p, q) = (wall(0.0, long, [y, y], 0.0), wall(0.0, long, [y, y], deep));
            s.quad([p[0], p[1], q[1], q[0]], toward, Finish::White);
        }
    }
    for t in [0.0, long] {
        let p = [wall(t, t, [foot, top], 0.0), wall(t, t, [foot, top], deep)];
        let end = [p[0][0], p[1][0], p[1][3], p[0][3]];
        for toward in [flat(way), flat(mul(way, -1.0))] {
            s.quad(end, toward, Finish::White);
        }
    }
    if !s.near {
        if sunny {
            s.quad(
                wall(0.0, long, [storey, top - SLAB], -0.05),
                n,
                Finish::Blades,
            );
        }
        return;
    }
    let every = 10.0;
    let count = (long / every).round().max(1.0) as usize;
    for k in 0..=count {
        let t = long * k as f64 / count as f64;
        let p = |t: f64, o: f64, y: f64| stand(add(add(a, mul(way, t)), mul(out, o)), y);
        if how.leaning {
            // From a narrow foot out to the edge of the roof.
            if k == count {
                continue;
            }
            let t = t + long / count as f64 / 2.0;
            let ring = |o: f64, half: f64, thick: f64, y: f64| {
                [
                    p(t - half, o - thick, y),
                    p(t + half, o - thick, y),
                    p(t + half, o, y),
                    p(t - half, o, y),
                ]
            };
            s.tower(
                ring(-0.9, 0.16, 0.5, foot),
                ring(1.5, 0.30, 0.9, top - SLAB),
                Finish::White,
            );
        } else {
            let c = add(add(a, mul(way, t.clamp(0.4, long - 0.4))), mul(out, -0.05));
            s.column(c, [foot, storey - SLAB], 0.28, Finish::White);
        }
    }
    if sunny {
        let blades = (long / 0.95) as usize;
        for k in 0..blades {
            let t = (k as f64 + 0.5) * long / blades as f64;
            for y in [
                [storey, storey * 2.0 - SLAB],
                [storey * 2.0, storey * 3.0 - SLAB],
                [storey * 3.0, top - SLAB],
            ] {
                let p = wall(t, t, y, -0.02);
                let q = wall(t + 0.22, t + 0.22, y, 0.50);
                let blade = [p[0], q[0], q[3], p[3]];
                s.quad(blade, flat(way), Finish::Blades);
                s.quad(blade, flat(mul(way, -1.0)), Finish::Blades);
            }
        }
    }
}

// ---- the state assembly across the avenue

/// The Palácio Nove de Julho: a box of grey screens round a courtyard, with the
/// way in cut out of its northern end. After Adolpho Rubio Morales.
pub fn assembly(body: &Body, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
    const TOP: f64 = 21.2;
    const BAND: f64 = 1.1;
    let mut s = Stage::new(
        Landmark::Assembly,
        ([0.0; 2], [1.0, 0.0]),
        body.street,
        near,
        block,
    );
    let shape: Shapes = vec![body.shape.clone()];
    s.sheet(&shape, TOP - 0.7, UP, Finish::Lid);
    for (n, ring) in poly::to_rings(&body.shape).iter().enumerate() {
        let mut ring = round(ring);
        if n > 0 {
            ring.reverse();
        }
        for (a, b, out) in sides_of(&ring) {
            let long = dist(a, b);
            let way = unit(sub(b, a));
            let foot = terrain.height(a).min(terrain.height(b)) - body.street - 0.4;
            let wall = |from: f64, to: f64, y: [f64; 2], deep: f64| -> [P3; 4] {
                let p = |t: f64| sub(add(a, mul(way, t)), mul(out, deep));
                [
                    stand(p(from), y[0]),
                    stand(p(to), y[0]),
                    stand(p(to), y[1]),
                    stand(p(from), y[1]),
                ]
            };
            let toward = flat(out);
            s.barrier([a, b], [foot, 6.0]);
            s.quad(
                wall(0.0, long, [TOP - BAND, TOP], -0.25),
                toward,
                Finish::White,
            );
            let (p, q) = (
                wall(0.0, long, [TOP - BAND, TOP - BAND], -0.25),
                wall(0.0, long, [TOP - BAND, TOP - BAND], 0.0),
            );
            s.quad([p[0], p[1], q[1], q[0]], DOWN, Finish::White);
            if n > 0 {
                // Offices round the courtyard: piers of stone and bands of glass.
                s.quad(
                    wall(0.0, long, [foot, TOP - BAND], 0.35),
                    toward,
                    Finish::Curtain,
                );
                for k in 0..=(long / 6.0) as usize {
                    let t = 6.0 * k as f64;
                    let to = (t + 0.9).min(long);
                    s.quad(
                        wall(t, to, [foot, TOP - BAND], 0.0),
                        toward,
                        Finish::Plaster,
                    );
                }
                for k in 1..6 {
                    let y = 3.4 * f64::from(k);
                    s.quad(wall(0.0, long, [y - 0.9, y], 0.12), toward, Finish::Plaster);
                }
                continue;
            }
            s.quad(wall(0.0, long, [foot, 1.6], 0.5), toward, Finish::Dark);
            // The way in, seen from the street a little left of the middle.
            let entry = if out[1] < -0.7 && long > 50.0 {
                [long * 0.19, long * 0.32]
            } else {
                [long, long]
            };
            for [from, to] in [[0.0, entry[0]], [entry[1], long]] {
                if to - from > 0.5 {
                    s.quad(
                        wall(from, to, [1.6, TOP - BAND], 0.0),
                        toward,
                        Finish::Screen,
                    );
                    let (p, q) = (
                        wall(from, to, [1.6, 1.6], 0.0),
                        wall(from, to, [1.6, 1.6], 0.5),
                    );
                    s.quad([p[0], p[1], q[1], q[0]], DOWN, Finish::Plaster);
                }
            }
            if entry[1] < long {
                let [from, to] = entry;
                s.quad(
                    wall(from, to, [foot, TOP - BAND], 3.0),
                    toward,
                    Finish::Curtain,
                );
                for (t, side) in [(from, way), (to, mul(way, -1.0))] {
                    let (p, q) = (
                        wall(t, t, [foot, TOP - BAND], 0.0),
                        wall(t, t, [foot, TOP - BAND], 3.0),
                    );
                    s.quad([p[0], q[0], q[3], p[3]], flat(side), Finish::Plaster);
                }
                // A flight of stairs that comes far out over the lawn.
                let steps = if s.near { 16 } else { 4 };
                for k in 0..steps {
                    let t = f64::from(k) / f64::from(steps);
                    let reach = 13.0 * (1.0 - t);
                    let y = 2.9 * (t + 1.0 / f64::from(steps));
                    let ring = |y: f64| {
                        let p = |t: f64, r: f64| stand(add(add(a, mul(way, t)), mul(out, r)), y);
                        [p(from, -3.0), p(to, -3.0), p(to, reach), p(from, reach)]
                    };
                    s.tower(ring(foot), ring(y), Finish::White);
                }
            }
        }
    }
}

// ---- the planetarium, the Japanese pavilion and the navigator

/// A white dome on a round wall, with a yellow rim and a porch of metal. After
/// Eduardo Corona, Roberto Tibau and Antônio Carlos Pitombo.
pub fn planetarium(body: &Body, near: bool, block: &mut BlockBuilder) {
    let at = middle(body);
    let mut s = Stage::new(
        Landmark::Planetarium,
        (at, [1.0, 0.0]),
        body.street,
        near,
        block,
    );
    let sides = if near { 48 } else { 16 };
    s.lathe(
        &[[14.4, -1.6], [14.4, 0.25], [14.0, 0.25]],
        sides,
        Finish::Rough,
    );
    s.lathe(&[[14.0, 0.2], [14.0, 4.3]], sides, Finish::Plaster);
    // The rim is yellow, and the dome starts right behind it.
    s.lathe(&[[14.0, 4.1], [17.0, 4.3]], sides, Finish::Soffit);
    s.lathe(
        &[[17.0, 4.3], [16.9, 4.85], [15.6, 5.1]],
        sides,
        Finish::Yellow,
    );
    let (rise, half) = (8.9, 15.6);
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let from = f64::asin(half / radius);
    let dome: Vec<P2> = (0..=10)
        .map(|k| from * (1.0 - f64::from(k) / 10.0))
        .map(|a| [radius * a.sin(), 5.1 + rise - radius * (1.0 - a.cos())])
        .collect();
    s.lathe(&dome, sides, Finish::Metal);
    s.pipe([0.0, 13.8, 0.0], [0.0, 16.4, 0.0], 0.05, Finish::Steel);
    s.cube([-4.2, -0.2, -14.6], [4.2, 3.3, -13.0], Finish::Curtain);
    if near {
        let ring: Vec<P2> = (0..20)
            .map(|k| (std::f64::consts::TAU * f64::from(k) / 20.0).sin_cos())
            .map(|(z, x)| [14.4 * x, 14.4 * z])
            .collect();
        for (a, b, _) in sides_of(&ring) {
            s.barrier([a, b], [-1.6, 4.0]);
        }
    }
}

/// The porch of the planetarium, which the map has apart from it.
pub fn porch(body: &Body, near: bool, block: &mut BlockBuilder) {
    // Its own middle lies 26.2 m before that of the dome.
    let at = add(middle(body), [0.0, 26.2]);
    let mut s = Stage::new(Landmark::Porch, (at, [1.0, 0.0]), body.street, near, block);
    // The porch grows wider and higher towards the visitors, clad in metal.
    let (low, high) = ([-13.4, 3.1], [-34.0, 4.5]);
    let (tail, brow) = (4.4, 7.8);
    let under = [
        [-tail, low[1], low[0]],
        [tail, low[1], low[0]],
        [brow, high[1], high[0]],
        [-brow, high[1], high[0]],
    ];
    s.quad(under, DOWN, Finish::Steel);
    let over = under.map(|p| [p[0], 5.7, p[2]]);
    s.quad(over, UP, Finish::Steel);
    for (k, out) in [
        (1, [1.0, 0.0, 0.0]),
        (2, [0.0, 0.0, -1.0]),
        (3, [-1.0, 0.0, 0.0]),
    ] {
        let j = (k + 1) % 4;
        s.quad([under[k], under[j], over[j], over[k]], out, Finish::Steel);
    }
}

/// Height of the edge of the roof of the Japanese pavilion.
const EAVES: f64 = 3.9;

/// White panels between dark posts, below brown roofs with a hip at every end.
pub fn japanese(body: &Body, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
    let mut s = Stage::new(
        Landmark::Japanese,
        ([0.0; 2], [1.0, 0.0]),
        body.street,
        near,
        block,
    );
    let shape: Shapes = vec![body.shape.clone()];
    let walls = poly::offset(&shape, -1.0);
    let foot = body
        .rings
        .iter()
        .flatten()
        .map(|p| terrain.height(*p))
        .fold(f64::MAX, f64::min)
        - body.street;
    s.sheet(&shape, 0.45, UP, Finish::Wood);
    s.fence(&shape, [0.28, 0.45], Finish::Wood);
    s.fence(&walls, [foot, 0.35], Finish::Dark);
    s.fence(&walls, [0.45, EAVES], Finish::Paper);
    // The roof reaches past the porch.
    let roof = poly::offset(&shape, 0.45);
    s.sheet(&roof, EAVES - 0.16, DOWN, Finish::Wood);
    s.fence(&roof, [EAVES - 0.16, EAVES + 0.02], Finish::Wood);
    s.hip(
        &roof,
        [EAVES + 0.02, 0.46, if near { 0.7 } else { 2.0 }],
        Finish::Shingle,
    );
    for ring in &body.rings {
        for (a, b, _) in sides_of(&round(ring)) {
            s.barrier([a, b], [foot, 3.0]);
        }
    }
    garden(body.street, terrain, near, block);
}

/// The middle of the garden, off the end of the longer wing.
const GARDEN: P2 = [-566.0, 2731.0];

/// Raked gravel at the entrance, and on it an island of clipped shrubs behind a
/// low hedge, with a lantern of stone.
fn garden(ground: f64, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
    let round = |rx: f64, rz: f64| -> Vec<P2> {
        (0..36)
            .map(|k| f64::from(k) * std::f64::consts::TAU / 36.0)
            .map(|a| add(GARDEN, [rx * a.cos(), rz * a.sin()]))
            .collect()
    };
    let set = |at: P2| (at, [1.0, 0.0]);
    let mut s = Stage::new(Landmark::Japanese, set([0.0; 2]), ground, near, block);
    s.floor(
        &vec![poly::piece(&round(14.0, 12.5))],
        terrain,
        Finish::Gravel,
    );
    if !near {
        return;
    }
    let foot = |p: P2| terrain.height(p) + KERB_M - ground;
    // The hedge, in short straight pieces that follow the ground.
    let (outer, inner) = (round(7.2, 5.4), round(6.3, 4.5));
    for k in 0..36 {
        let j = (k + 1) % 36;
        let y = foot(outer[k]).min(foot(outer[j]));
        let ring = |y: f64| [outer[k], outer[j], inner[j], inner[k]].map(|p| [p[0], y, p[1]]);
        Stage::new(Landmark::Japanese, set([0.0; 2]), ground, near, block).tower(
            ring(y - 0.3),
            ring(y + 0.55),
            Finish::Hedge,
        );
    }
    for [x, z, r, h] in SHRUBS {
        let at = add(GARDEN, [x, z]);
        let y = foot(at);
        let dome: Vec<P2> = [
            [0.86, -0.1],
            [1.0, 0.3],
            [0.86, 0.66],
            [0.52, 0.92],
            [0.0, 1.0],
        ]
        .map(|[a, b]: P2| [r * a, y + h * b])
        .to_vec();
        Stage::new(Landmark::Japanese, set(at), ground, near, block).lathe(
            &dome,
            14,
            Finish::Hedge,
        );
    }
    let at = add(GARDEN, [9.4, -5.0]);
    let y = foot(at);
    let lantern: Vec<P2> = LANTERN.map(|[r, h]: P2| [r, y + h]).to_vec();
    Stage::new(Landmark::Japanese, set(at), ground, near, block).lathe(&lantern, 8, Finish::Rough);
    for [x, z, r, h] in STONES {
        let at = add(GARDEN, [x, z]);
        let y = foot(at);
        let stone: Vec<P2> = [[1.0, -0.2], [0.92, 0.45], [0.55, 0.9], [0.0, 1.0]]
            .map(|[a, b]: P2| [r * a, y + h * b])
            .to_vec();
        Stage::new(Landmark::Japanese, set(at), ground, near, block).lathe(
            &stone,
            7,
            Finish::Rough,
        );
    }
}

/// Of the garden, from its middle: x, z, radius and height.
const SHRUBS: [[f64; 4]; 5] = [
    [-2.6, 0.4, 1.75, 2.2],
    [1.6, -1.1, 1.3, 1.5],
    [3.6, 0.9, 1.05, 1.2],
    [0.6, 2.1, 0.9, 0.95],
    [-0.2, -2.6, 0.8, 0.85],
];
const STONES: [[f64; 4]; 5] = [
    [10.2, -3.9, 0.55, 0.6],
    [8.6, -6.2, 0.35, 0.35],
    [-9.4, 5.2, 0.7, 0.75],
    [-10.3, 4.2, 0.4, 0.4],
    [5.0, 8.4, 0.45, 0.4],
];
/// Radius and height of a lantern: foot, post, light, roof and knob.
const LANTERN: [P2; 11] = [
    [0.42, -0.1],
    [0.42, 0.22],
    [0.17, 0.3],
    [0.15, 1.05],
    [0.36, 1.15],
    [0.24, 1.25],
    [0.24, 1.55],
    [0.55, 1.62],
    [0.14, 1.92],
    [0.12, 2.05],
    [0.0, 2.15],
];

/// Pedro Álvares Cabral in bronze before a sail of concrete, with the sea at his
/// feet. After Luiz Morrone and Agostinho Vidigal; the words are left out.
pub fn navigator(body: &Body, near: bool, block: &mut BlockBuilder) {
    // He looks at the avenue, with his back to the lake.
    let (at, across) = (middle(body), [-0.882, -0.471]);
    let behind = [across[1], -across[0]];
    for [x, z, r, h] in WAVES.into_iter().filter(|_| near) {
        let own = add(at, add(mul(across, x), mul(behind, -z)));
        let mut s = Stage::new(Landmark::Navigator, (own, across), body.street, near, block);
        let foot = KERB_M - 0.12;
        let wave: Vec<P2> = [
            [1.0, 0.0],
            [0.62, 0.20],
            [0.34, 0.52],
            [0.13, 0.88],
            [0.0, 1.0],
        ]
        .map(|[a, b]: P2| [r * a, foot + (h + 0.12) * b])
        .to_vec();
        s.lathe(&wave, 20, Finish::Plaster);
    }
    let mut s = Stage::new(Landmark::Navigator, (at, across), body.street, near, block);
    sail(&mut s);
    // The pedestal, and on it the arms of Portugal: the shield ends round below.
    let (half, foot, top) = (1.25, 0.75, 3.0);
    s.cube(
        [-half + 0.2, -0.3, -1.1],
        [half - 0.2, foot, 0.75],
        Finish::Dark,
    );
    s.cube([-half, foot, -1.2], [half, top, 1.1], Finish::Plaster);
    s.solid(
        [[-half, 0.0, -1.2], [half, 0.0, 1.2]],
        [[-half, 6.0, -1.2], [half, 6.0, 1.2]],
    );
    s.pipe([-7.2, 0.0, 1.0], [-7.2, 7.4, 1.0], 0.045, Finish::Dark);
    if near {
        let steps = 14;
        let rim = |k: usize| {
            let x = half * (2.0 * k as f64 / f64::from(steps) - 1.0);
            [
                x,
                foot + 0.45 - 0.95 * (1.0 - (x / half).powi(2)).max(0.0).sqrt(),
            ]
        };
        for k in 0..steps as usize {
            let (a, b) = (rim(k), rim(k + 1));
            let face = [
                [a[0], a[1], 1.22],
                [b[0], b[1], 1.22],
                [b[0], top, 1.22],
                [a[0], top, 1.22],
            ];
            s.quad(face, [0.0, 0.0, 1.0], Finish::Plaster);
            let under = [
                [a[0], a[1], 1.22],
                [b[0], b[1], 1.22],
                [b[0], b[1], 0.7],
                [a[0], a[1], 0.7],
            ];
            s.quad(under, DOWN, Finish::Plaster);
        }
        for [x, y] in [
            [-0.92, 2.55],
            [0.0, 2.62],
            [0.92, 2.55],
            [-0.92, 1.6],
            [0.92, 1.6],
            [-0.62, 0.72],
            [0.62, 0.72],
        ] {
            s.cube(
                [x - 0.17, y - 0.17, 1.2],
                [x + 0.17, y + 0.04, 1.28],
                Finish::Rim,
            );
            for t in [-0.12, 0.0, 0.12] {
                s.cube(
                    [x + t - 0.04, y + 0.04, 1.2],
                    [x + t + 0.04, y + 0.19, 1.28],
                    Finish::Rim,
                );
            }
        }
        for [x, y] in [
            [0.0, 2.08],
            [-0.42, 1.68],
            [0.0, 1.68],
            [0.42, 1.68],
            [0.0, 1.26],
        ] {
            s.cube(
                [x - 0.17, y - 0.17, 1.2],
                [x + 0.17, y + 0.17, 1.27],
                Finish::Rim,
            );
        }
    }
    let mut man = Man::standing(0.0, 0.0, 90.0);
    man.tall = 4.5;
    man.wears = Wear::Cloak;
    man.beard = true;
    man.turns = [0.0, 0.0, -16.0];
    man.feet = [[0.03, 0.0, 0.045], [0.0, 0.0, 0.045]];
    // Both arms open, up to the new land.
    man.hands = [[0.05, 0.13, 0.30], [0.05, 0.17, 0.28]];
    let mut statue = Statue::default();
    man.model(&mut statue);
    if let Some(cloth) = statue.bodies.first_mut() {
        // A tunic to the knees, the sword, and an open coat with wide sleeves.
        cloth.limb([0.0, 2.45, 0.05], [0.0, 1.35, 0.05], 0.34, 0.46);
        cloth.limb([-0.34, 2.45, 0.42], [0.22, 1.15, 0.62], 0.045, 0.03);
        for side in [-1.0, 1.0] {
            let fall = [
                ([0.36, 3.62, 0.12], 0.17),
                ([0.56, 2.3, 0.16], 0.17),
                ([0.66, 0.55, 0.05], 0.20),
            ];
            cloth.chain(&fall.map(|([x, y, z], r)| ([side * x, y, z], r)));
            cloth.limb(
                [side * 0.60, 3.78, 0.02],
                [side * 1.45, 4.12, 0.12],
                0.17,
                0.23,
            );
            cloth.limb(
                [side * 0.30, 3.0, -0.34],
                [side * 0.36, 0.5, -0.42],
                0.26,
                0.32,
            );
        }
    }
    s.shift([0.0, top]);
    let cell = if near { 0.05 } else { 0.34 };
    for clay in statue.bodies.iter().chain(&statue.heads) {
        s.cast(&clay.cast(cell).simple(clay, cell * 0.6), Finish::Bronze);
    }
}

/// Waves of concrete in the lawn: to the right, towards the avenue, radius, height.
const WAVES: [[f64; 4]; 14] = [
    [-1.5, 1.5, 1.35, 0.95],
    [1.6, 1.4, 1.45, 1.05],
    [-3.3, 0.6, 1.0, 0.85],
    [2.6, -0.4, 0.9, 0.8],
    [-2.2, -0.9, 0.9, 0.9],
    [-4.7, 1.4, 0.55, 0.4],
    [-3.6, -2.0, 0.7, 0.7],
    [-6.6, -0.8, 0.6, 0.4],
    [5.6, 0.8, 1.35, 0.95],
    [4.2, -2.4, 0.8, 0.6],
    [1.0, -2.2, 0.9, 0.8],
    [3.2, -5.6, 1.0, 0.8],
    [-1.6, -5.8, 0.9, 0.7],
    [-6.4, -5.2, 0.8, 0.6],
];

/// A mast that bends to a point, and the long stroke down from it.
fn sail(s: &mut Stage<'_>) {
    const BACK: f64 = -4.2;
    const THICK: f64 = 0.6;
    // Outer and inner edge, from the foot of the mast on.
    const STROKE: [[P2; 2]; 9] = [
        [[-5.9, -0.5], [-4.8, -0.5]],
        [[-5.9, 5.3], [-4.8, 5.1]],
        [[-5.78, 6.4], [-4.75, 5.9]],
        [[-5.45, 7.4], [-4.6, 6.6]],
        [[-4.95, 8.25], [-4.3, 7.25]],
        [[-3.9, 9.1], [-3.85, 7.75]],
        [[0.2, 5.3], [-0.3, 4.4]],
        [[4.0, 1.75], [3.2, 1.05]],
        [[5.7, 0.0], [4.6, -0.3]],
    ];
    for pair in STROKE.windows(2) {
        let ([a, b], [c, d]) = (pair[0], pair[1]);
        for z in [BACK - THICK, BACK + THICK] {
            let toward = [0.0, 0.0, z - BACK];
            s.quad(
                [
                    [a[0], a[1], z],
                    [b[0], b[1], z],
                    [d[0], d[1], z],
                    [c[0], c[1], z],
                ],
                toward,
                Finish::Plaster,
            );
        }
        for ([p, q], sign) in [([a, c], 1.0), ([b, d], -1.0)] {
            let (low, high) = (BACK - THICK, BACK + THICK);
            let other = if sign > 0.0 { sub(a, b) } else { sub(b, a) };
            s.quad(
                [
                    [p[0], p[1], low],
                    [q[0], q[1], low],
                    [q[0], q[1], high],
                    [p[0], p[1], high],
                ],
                [other[0], other[1], 0.0],
                Finish::Plaster,
            );
        }
    }
    let foot = |x: f64, y: P2| [[x - 0.6, y[0], BACK - THICK], [x + 0.6, y[1], BACK + THICK]];
    s.solid(foot(-5.3, [0.0, 0.0]), foot(-5.3, [5.0, 5.0]));
    s.barrier([[2.6, BACK], [5.6, BACK]], [-0.2, 2.2]);
}

// ---- the metal bridge over the lake

/// Where the hump of steel crosses the narrow part of the lake.
const BRIDGE: [P2; 2] = [[-388.2, 2857.2], [-372.2, 2826.0]];
const BRIDGE_HALF: f64 = 1.6;
const BRIDGE_RISE: f64 = 1.9;

pub fn bridge_in(terrain: &Terrain, bounds: &Rect, near: bool, block: &mut BlockBuilder) {
    let [a, b] = BRIDGE;
    let middle = lerp(a, b, 0.5);
    if !bounds.contains(middle) {
        return;
    }
    let long = dist(a, b);
    let mut s = Stage::new(Landmark::Marquise, (a, unit(sub(b, a))), 0.0, near, block);
    let ends = [a, b].map(|p| terrain.height(p) + KERB_M);
    let count = if near { 24 } else { 6 };
    let at = |k: usize| {
        let t = k as f64 / count as f64;
        let hump = (std::f64::consts::PI * t).sin();
        (
            t * long,
            ends[0] + (ends[1] - ends[0]) * t + BRIDGE_RISE * hump * hump.sqrt(),
        )
    };
    for k in 0..count {
        let ((x, y), (u, v)) = (at(k), at(k + 1));
        let h = BRIDGE_HALF;
        s.tread(
            [[x, y, -h], [u, v, -h], [u, v, h], [x, y, h]],
            Finish::Steel,
        );
        s.quad(
            [
                [x, y - 0.3, -h],
                [u, v - 0.3, -h],
                [u, v - 0.3, h],
                [x, y - 0.3, h],
            ],
            DOWN,
            Finish::Dark,
        );
        for z in [-h, h] {
            let out = [0.0, 0.0, z.signum()];
            s.quad(
                [
                    [x, y - 0.3, z],
                    [u, v - 0.3, z],
                    [u, v + 0.06, z],
                    [x, y + 0.06, z],
                ],
                out,
                Finish::Steel,
            );
            if near {
                for up in [0.38, 0.72, 1.08] {
                    s.pipe(
                        [x, y + up, z],
                        [u, v + up, z],
                        if up > 1.0 { 0.035 } else { 0.015 },
                        Finish::Steel,
                    );
                }
                s.pipe([x, y, z], [x, y + 1.08, z], 0.025, Finish::Steel);
                s.barrier([[x, z], [u, z]], [y.min(v) - 0.3, y.max(v) + 1.1]);
            }
        }
    }
}

// ---- the footbridge over the avenues

/// The Passarela Ciccillo Matarazzo from the museum to the park: up along the
/// museum, straight over the avenues and down in a bend.
const CROSSING: [P2; 11] = [
    [431.2, 3043.3],
    [450.3, 3045.8],
    [469.8, 3051.5],
    [478.2, 3065.4],
    [352.7, 3122.0],
    [348.2, 3122.7],
    [343.5, 3121.0],
    [340.6, 3117.6],
    [338.9, 3113.2],
    [340.3, 3104.7],
    [344.2, 3091.4],
];
/// The first and the last of the points that lie high.
const HIGH: [usize; 2] = [3, 4];
/// Where between the carriageways a pillar stands, from the first of them, m.
const PILLARS: [f64; 7] = [3.0, 29.5, 53.0, 66.7, 84.0, 101.0, 122.0];

pub fn crossing_in(terrain: &Terrain, bounds: &Rect, near: bool, block: &mut BlockBuilder) {
    if !bounds.overlaps(&Rect::around(&CROSSING)) {
        return;
    }
    let [from, to] = HIGH.map(|k| CROSSING[k]);
    let long = dist(from, to);
    let ground = |p: P2| terrain.height(p) + KERB_M;
    let top = (0..=20)
        .map(|k| ground(lerp(from, to, f64::from(k) / 20.0)))
        .fold(f64::MIN, f64::max)
        + 6.1;
    // How far along each ramp a point is, from the ground up.
    let climb = |points: &[P2]| -> Vec<f64> {
        let mut s = 0.0;
        let mut out = vec![0.0];
        for w in points.windows(2) {
            s += dist(w[0], w[1]);
            out.push(s);
        }
        out.iter().map(|v| v / s).collect()
    };
    let last = CROSSING.len() - 1;
    let start = ground(CROSSING[0]);
    let end = ground(CROSSING[last]);
    let up = climb(&CROSSING[..=HIGH[0]]);
    let down = climb(&CROSSING[HIGH[1]..]);
    let high = |k: usize| {
        if k <= HIGH[0] {
            start + (top - start) * up[k]
        } else {
            top + (end - top) * down[k - HIGH[1]]
        }
    };
    let side = |k: usize| {
        let before = unit(sub(CROSSING[k.max(1)], CROSSING[k.max(1) - 1]));
        let after = unit(sub(
            CROSSING[(k + 1).min(last)],
            CROSSING[(k + 1).min(last) - 1],
        ));
        let half = unit(add(right(before), right(after)));
        mul(half, 1.45 / dot(half, right(after)).max(0.5))
    };
    let mut s = Stage::new(Landmark::Marquise, ([0.0; 2], [1.0, 0.0]), 0.0, near, block);
    let holds = |p: P2| (0..2).all(|k| p[k] >= bounds.min[k] && p[k] < bounds.max[k]);
    for k in 0..last {
        let (a, b) = (CROSSING[k], CROSSING[k + 1]);
        let (u, v) = (side(k), side(k + 1));
        let count = (dist(a, b) / 4.0).ceil();
        for i in 0..count as usize {
            let at = |i: usize| {
                let t = i as f64 / count;
                (
                    lerp(a, b, t),
                    lerp(u, v, t),
                    high(k) + (high(k + 1) - high(k)) * t,
                )
            };
            let ((p, m, y), (q, n, z)) = (at(i), at(i + 1));
            if !holds(lerp(p, q, 0.5)) {
                continue;
            }
            let point = |p: P2, m: P2, t: f64, y: f64| {
                let p = add(p, mul(m, t));
                [p[0], y, p[1]]
            };
            let across = |t: f64, y: f64, z: f64| [point(p, m, t, y), point(q, n, t, z)];
            let ([a, b], [c, d]) = (across(-1.0, y, z), across(1.0, y, z));
            s.tread([a, b, d, c], Finish::Floor);
            let ([a, b], [c, d]) = (
                across(-1.0, y - 0.7, z - 0.7),
                across(1.0, y - 0.7, z - 0.7),
            );
            s.quad([a, b, d, c], DOWN, Finish::Soffit);
            for t in [-1.0, 1.0] {
                let out = [m[0] * t, 0.0, m[1] * t];
                let ([a, b], [c, d]) = (across(t, y - 0.7, z - 0.7), across(t, y + 0.12, z + 0.12));
                s.quad([a, b, d, c], out, Finish::Rim);
                if near {
                    for rail in [0.45, 0.8, 1.15] {
                        let [a, b] = across(t * 0.96, y + rail, z + rail);
                        s.pipe(a, b, if rail > 1.0 { 0.035 } else { 0.018 }, Finish::Steel);
                    }
                    let post = [point(p, m, t * 0.96, y), point(p, m, t * 0.96, y + 1.15)];
                    s.pipe(post[0], post[1], 0.028, Finish::Steel);
                    let [a, b] = across(t, y, z);
                    s.barrier(
                        [[a[0], a[2]], [b[0], b[2]]],
                        [y.min(z) - 0.7, y.max(z) + 1.2],
                    );
                }
            }
        }
    }
    for u in PILLARS {
        let p = lerp(from, to, u / long);
        if holds(p) {
            s.column(p, [terrain.height(p) - 0.3, top - 0.6], 0.42, Finish::Rim);
        }
    }
}

// ---- the Auditório

/// Heights of the low end, where one goes in, and of the wall of the stage, m.
const WEDGE: P2 = [0.5, 20.0];
/// The way in is cut into the slope: half its width and how far it goes.
const CUT: P2 = [4.3, 28.0];
/// The red flame over it, seen from the side: metres from the low end and up,
/// for its upper face and its lower one.
const FLAME: [[f64; 4]; 13] = [
    [38.0, 9.4, 38.0, 9.0],
    [33.0, 8.9, 32.5, 7.2],
    [29.5, 10.0, 28.6, 6.7],
    [27.0, 11.6, 26.2, 7.4],
    [24.8, 12.7, 24.0, 9.0],
    [22.5, 13.0, 22.0, 10.4],
    [20.0, 12.7, 19.8, 10.9],
    [17.4, 12.2, 17.4, 10.5],
    [15.0, 12.3, 14.8, 10.6],
    [12.0, 13.2, 11.7, 11.3],
    [8.0, 14.9, 7.7, 13.0],
    [4.0, 16.6, 3.7, 14.7],
    [0.0, 18.3, 0.6, 16.3],
];
const FLAME_HALF: f64 = 4.0;

pub fn auditorium(body: &Body, near: bool, block: &mut BlockBuilder) {
    let ring = round(&body.rings[0]);
    if ring.len() != 4 {
        return;
    }
    // The shortest side is the way in, and the wall of the stage is opposite.
    let long = |k: usize| dist(ring[k % 4], ring[(k + 1) % 4]);
    let entry = (0..4)
        .min_by(|i, j| long(*i).total_cmp(&long(*j)))
        .unwrap_or(0);
    let [a, b, c, d] = std::array::from_fn(|k| ring[(entry + k) % 4]);
    let (from, to) = (lerp(a, b, 0.5), lerp(c, d, 0.5));
    let depth = dist(from, to);
    let way = unit(sub(to, from));
    let side = unit(sub(b, a));
    let mut s = Stage::new(
        Landmark::Auditorium,
        ([0.0; 2], [1.0, 0.0]),
        body.street,
        near,
        block,
    );
    let high = |t: f64| WEDGE[0] + (WEDGE[1] - WEDGE[0]) * t;
    let plan = |x: f64, z: f64| add(from, add(mul(side, x), mul(way, z)));
    let (left, right_) = (|t: f64| lerp(a, d, t), |t: f64| lerp(b, c, t));
    let out = |p: P2, q: P2| flat(right(unit(sub(q, p))));
    let foot = |p: P2| stand(p, -0.8);
    let white = Finish::Plaster;
    // The two sides, which are triangles, and the wall of the stage.
    s.quad(
        [foot(b), foot(c), stand(c, WEDGE[1]), stand(b, WEDGE[0])],
        out(b, c),
        white,
    );
    s.quad(
        [foot(d), foot(a), stand(a, WEDGE[0]), stand(d, WEDGE[1])],
        out(d, a),
        white,
    );
    s.quad(
        [foot(c), foot(d), stand(d, WEDGE[1]), stand(c, WEDGE[1])],
        out(c, d),
        white,
    );
    // The slope, on both sides of the way in and behind it.
    let (half, deep) = CUT.into();
    let t = deep / depth;
    let up = [-way[0] * 0.23, 1.0, -way[1] * 0.23];
    let edge = |x: f64, z: f64| stand(plan(x, z), high(z / depth));
    let slope = |p: P2, t: f64| stand(p, high(t));
    s.quad(
        [
            slope(left(0.0), 0.0),
            edge(-half, 0.0),
            edge(-half, deep),
            slope(left(t), t),
        ],
        up,
        white,
    );
    s.quad(
        [
            edge(half, 0.0),
            slope(right_(0.0), 0.0),
            slope(right_(t), t),
            edge(half, deep),
        ],
        up,
        white,
    );
    s.quad(
        [
            slope(left(t), t),
            slope(right_(t), t),
            slope(right_(1.0), 1.0),
            slope(left(1.0), 1.0),
        ],
        up,
        white,
    );
    for (p, q) in [(a, plan(-half, 0.0)), (plan(half, 0.0), b)] {
        s.quad(
            [foot(p), foot(q), stand(q, WEDGE[0]), stand(p, WEDGE[0])],
            out(a, b),
            white,
        );
    }
    for x in [-half, half] {
        let low = |z: f64| foot(plan(x, z));
        s.quad(
            [low(0.0), low(deep), edge(x, deep), edge(x, 0.0)],
            flat(mul(side, -x)),
            white,
        );
    }
    let wall = |x: P2, z: f64, y: P2| {
        [
            stand(plan(x[0], z), y[0]),
            stand(plan(x[1], z), y[0]),
            stand(plan(x[1], z), y[1]),
            stand(plan(x[0], z), y[1]),
        ]
    };
    let toward = flat(mul(way, -1.0));
    s.quad(
        wall([-half, half], deep, [0.0, 3.1]),
        toward,
        Finish::Curtain,
    );
    s.quad(wall([-half, half], deep, [3.1, high(t)]), toward, white);
    let floor = [[-half, 0.0], [half, 0.0], [half, deep], [-half, deep]]
        .map(|[x, z]| stand(plan(x, z), KERB_M + 0.04));
    s.quad(floor, UP, Finish::Slabs);
    // Behind the stage a door as wide as it opens to the lawn.
    s.quad(
        wall([-9.0, 9.0], depth + 0.06, [0.6, 8.6]),
        flat(way),
        Finish::Red,
    );
    flame(&mut s, plan);
    for (p, q) in [
        (b, c),
        (c, d),
        (d, a),
        (a, plan(-half, 0.0)),
        (plan(half, 0.0), b),
    ] {
        s.barrier([p, q], [-1.0, 5.0]);
    }
    for x in [-half, half] {
        s.barrier([plan(x, 0.0), plan(x, deep)], [-1.0, 5.0]);
    }
    s.barrier([plan(-half, deep), plan(half, deep)], [-1.0, 5.0]);
}

/// A sheet of steel that comes out of the building like a tongue of fire.
fn flame(s: &mut Stage<'_>, plan: impl Fn(f64, f64) -> P2) {
    // Points between those of the table, on a smooth way through them.
    const FINER: usize = 4;
    let last = FLAME.len() - 1;
    let at = |k: usize, t: f64| -> [f64; 4] {
        let p = |i: isize| FLAME[(k as isize + i).clamp(0, last as isize) as usize];
        std::array::from_fn(|c| {
            let (a, b, c, d) = (p(-1)[c], p(0)[c], p(1)[c], p(2)[c]);
            0.5 * (2.0 * b
                + (c - a) * t
                + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        })
    };
    let steps = if s.near { FINER } else { 1 };
    let mut line: Vec<[f64; 4]> = (0..last)
        .flat_map(|k| (0..steps).map(move |m| (k, m as f64 / steps as f64)))
        .map(|(k, t)| at(k, t))
        .collect();
    line.push(FLAME[last]);
    let along = |x: f64, z: f64, y: f64| stand(plan(x, z), y);
    // Normals in the plane it is seen in, turned into the map's.
    let normal = |p: P2, q: P2, sign: f64| {
        let d = unit(sub(q, p));
        let (z, y) = (-d[1] * sign, d[0] * sign);
        let (o, a) = (plan(0.0, 0.0), plan(0.0, 1.0));
        let w = sub(a, o);
        [w[0] * z, y, w[1] * z]
    };
    let h = FLAME_HALF;
    for k in 0..line.len() - 1 {
        let (p, q) = (line[k], line[k + 1]);
        for (c, sign) in [(0, -1.0), (2, 1.0)] {
            let around = |i: usize| {
                let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
                normal([a[c], a[c + 1]], [b[c], b[c + 1]], sign)
            };
            let (n, m) = (around(k), around(k + 1));
            s.bent(
                [
                    along(-h, p[c], p[c + 1]),
                    along(h, p[c], p[c + 1]),
                    along(h, q[c], q[c + 1]),
                    along(-h, q[c], q[c + 1]),
                ],
                [n, n, m, m],
                Finish::Red,
            );
        }
        for x in [-h, h] {
            let face = [
                along(x, p[2], p[3]),
                along(x, q[2], q[3]),
                along(x, q[0], q[1]),
                along(x, p[0], p[1]),
            ];
            let o = sub(plan(x, 0.0), plan(0.0, 0.0));
            s.quad(face, flat(o), Finish::Red);
        }
    }
    let e = line[line.len() - 1];
    let end = [
        along(-h, e[2], e[3]),
        along(h, e[2], e[3]),
        along(h, e[0], e[1]),
        along(-h, e[0], e[1]),
    ];
    let o = sub(plan(0.0, -1.0), plan(0.0, 0.0));
    s.quad(end, flat(o), Finish::Red);
}
