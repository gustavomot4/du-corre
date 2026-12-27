//! Obelisco Mausoléu aos Heróis de 32, by Galileo Emendabili: a shaft of
//! travertine 72 m high with reliefs round its foot, on a mound that ends in
//! the wall of the mausoleum, with three arches. The plan is that of
//! OpenStreetMap, the rest comes from photographs. Sources in docs/mapa.md.
//!
//! Its frame: x along the wall, y up from the ground of the shaft and z towards
//! the park.

use dc_world::Surface;

use super::Landmark;
use super::figures::{Man, Statue, Wear};
use super::park::{Finish, Stage};
use crate::buildings::Body;
use crate::geo::{P2, Rect, dist, dot, lerp, right, sub};
use crate::ground::KERB_M;
use crate::mesh::BlockBuilder;
use crate::poly;
use crate::sculpt::{Axes, Cast, Clay, P3};
use crate::terrain::Terrain;

/// Along the wall, on the map: southeast.
const WAY: P2 = [0.6, 0.8];
/// Of the shaft: half its sides at the foot and where the point begins, m.
const FOOT: P2 = [3.95, 3.33];
const HEAD: P2 = [2.72, 2.30];
const NECK: f64 = 70.4;
const TIP: f64 = 72.075;
/// How far the mound stands above the ground of the avenue.
const MOUND: f64 = 4.6;
/// From the shaft to the middle of the wall.
const WALL: P2 = [1.6, 51.6];
/// Half of the straight piece of the wall and of the whole, and how far its ends
/// come out.
const STRAIGHT: f64 = 10.5;
const HALF: f64 = 58.0;
const COMES_OUT: f64 = 12.0;
/// The paved round and the water about it.
const ROUND: f64 = 25.5;
const POOL: P2 = [27.6, 38.6];
/// Where the water stops, before the way in: half of that angle.
const OPEN: f64 = 0.78;

/// Of the wall: where it stands at `x` from its middle.
fn front(x: f64) -> f64 {
    WALL[1] + ((x - WALL[0]).abs() - STRAIGHT).max(0.0) * COMES_OUT / (HALF - STRAIGHT)
}

/// The mound above the ground there, m.
fn mound(x: f64, z: f64) -> f64 {
    if z > front(x) {
        return 0.0;
    }
    let ease = |v: f64| {
        let v = v.clamp(0.0, 1.0);
        v * v * (3.0 - 2.0 * v)
    };
    let side = ((x - WALL[0]).abs() - STRAIGHT) / 74.0;
    let back = (x.hypot(z) - 41.0) / 32.0;
    let back = if z > 0.0 {
        side.max(0.0)
    } else {
        back.max(0.0)
    };
    MOUND * (1.0 - side.clamp(0.0, 1.0)).min(1.0 - ease(back))
}

struct Site<'a> {
    terrain: &'a Terrain,
    at: P2,
    /// Of the top of the mound, on the map.
    level: f64,
}

impl Site<'_> {
    fn plan(&self, x: f64, z: f64) -> P2 {
        let out = [-WAY[1], WAY[0]];
        [
            self.at[0] + WAY[0] * x + out[0] * z,
            self.at[1] + WAY[1] * x + out[1] * z,
        ]
    }

    /// The other way round.
    fn own(&self, p: P2) -> P2 {
        let d = sub(p, self.at);
        [dot(d, WAY), dot(d, [-WAY[1], WAY[0]])]
    }

    /// Height of the ground below the mound, from its top.
    fn below(&self, x: f64, z: f64) -> f64 {
        self.terrain.height(self.plan(x, z)) + KERB_M - self.level
    }

    /// And of what one walks on.
    fn ground(&self, x: f64, z: f64) -> f64 {
        let (own, up) = (self.below(x, z), mound(x, z));
        // Over the grass that is there, and level with it at the rim.
        let own = own + 0.02 * (up * 10.0).min(1.0);
        let flat = (up / MOUND - 0.94).max(0.0) / 0.06;
        (own + up) * (1.0 - flat)
    }
}

pub fn emit(body: &Body, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
    let at = lerp(body.bounds.min, body.bounds.max, 0.5);
    let site = Site {
        terrain,
        at,
        level: terrain.height(at) + KERB_M + MOUND,
    };
    let mut s = Stage::new(Landmark::Obelisco, (at, WAY), site.level, near, block);
    round(&mut s);
    if near {
        forecourt(&mut s, &site);
    }
    wall(&mut s, &site);
    if near {
        s.solid(
            [[-FOOT[0], -1.0, -FOOT[1]], [FOOT[0], -1.0, FOOT[1]]],
            [[-FOOT[0], 12.0, -FOOT[1]], [FOOT[0], 12.0, FOOT[1]]],
        );
    }
    shaft(&mut s);
    if near {
        // Its four sides, each as if it were the front.
        for side in 0..4 {
            let (mut way, mut half) = (WAY, (FOOT, HEAD));
            for _ in 0..side {
                way = right(way);
                half = ([half.0[1], half.0[0]], [half.1[1], half.1[0]]);
            }
            let mut s = Stage::new(Landmark::Obelisco, (at, way), site.level, near, s.block());
            reliefs(&mut s, side, half);
        }
    }
}

/// Half the width of the shaft at a height, along one of the sides.
fn half_at((foot, head): (P2, P2), side: usize, y: f64) -> f64 {
    foot[side] + (head[side] - foot[side]) * y / NECK
}

fn shaft(s: &mut Stage<'_>) {
    let ring = |y: f64, half: P2| -> [P3; 4] {
        [
            [-half[0], y, -half[1]],
            [half[0], y, -half[1]],
            [half[0], y, half[1]],
            [-half[0], y, half[1]],
        ]
    };
    s.tower(ring(-0.4, FOOT), ring(NECK, HEAD), Finish::Travertine);
    let edge = ring(NECK, HEAD);
    for k in 0..4 {
        let (a, b) = (edge[k], edge[(k + 1) % 4]);
        let tip = [0.0, TIP, 0.0];
        let out = [a[0] + b[0], 1.0, a[2] + b[2]];
        s.quad([a, b, tip, tip], out, Finish::Travertine);
    }
    if s.near {
        s.cube(
            [-0.03, TIP - 0.2, -0.03],
            [0.03, TIP + 1.9, 0.03],
            Finish::Dark,
        );
    }
}

/// Soldiers, students and those who worked for them: four to a side, one over
/// the other, now by the left edge and now by the right one.
fn reliefs(s: &mut Stage<'_>, side: usize, half: (P2, P2)) {
    const ROWS: [f64; 4] = [5.1, 10.8, 16.3, 21.2];
    for (row, y) in ROWS.into_iter().enumerate() {
        let which = (row + side) % 4;
        let hand = if (row + side).is_multiple_of(2) {
            -1.0
        } else {
            1.0
        };
        let x = hand * (half_at(half, 0, y) - 2.2);
        let mut clay = group(which, hand);
        let mut parts = std::mem::take(&mut clay.bodies);
        parts.append(&mut clay.heads);
        for part in &parts {
            let mut cast = part.cast(0.07).simple(part, 0.035);
            press(&mut cast, |p| {
                let y = p[1] + y;
                [p[0] + x, y, half_at(half, 1, y) + 0.05 + p[2] * 0.42]
            });
            s.cast(&cast, Finish::Relief);
        }
    }
    // The doors of bronze, with their panels.
    if side == 0 {
        let z = |y: f64| half_at(half, 1, y) + 0.04;
        let door = |x: [f64; 2], y: [f64; 2], out: f64| -> [P3; 4] {
            [
                [x[0], y[0], z(y[0]) + out],
                [x[1], y[0], z(y[0]) + out],
                [x[1], y[1], z(y[1]) + out],
                [x[0], y[1], z(y[1]) + out],
            ]
        };
        s.quad(
            door([-1.05, 1.05], [0.0, 3.35], 0.0),
            [0.0, 0.0, 1.0],
            Finish::Bronze,
        );
        for row in 0..4 {
            for hand in [-1.0, 1.0] {
                let y = 0.2 + 0.79 * f64::from(row);
                let x: P2 = [0.12 * hand, 0.92 * hand];
                s.quad(
                    door(x, [y, y + 0.64], 0.05),
                    [0.0, 0.0, 1.0],
                    Finish::Bronze,
                );
            }
        }
    }
}

/// Flattens a figure against the wall.
fn press(cast: &mut Cast, to: impl Fn(P3) -> P3) {
    for (p, n) in cast.points.iter_mut().zip(&mut cast.normals) {
        *p = to(*p);
        *n = crate::sculpt::unit([n[0], n[1], n[2] / 0.42]);
    }
}

fn group(which: usize, hand: f64) -> Statue {
    let mut s = Statue::default();
    // They look away from the edge they are at.
    let ahead = if hand < 0.0 { 0.0 } else { 180.0 };
    let tilt = 25.0 * hand;
    let man = |x: f64| {
        let mut m = Man::standing(x * -hand, 0.0, ahead + tilt);
        m.tall = 5.4;
        m
    };
    match which {
        // Strides with a case of ammunition on the shoulder.
        0 => {
            let mut m = man(0.1);
            m.hips = 0.44;
            m.feet = [[0.24, 0.0, 0.03], [-0.24, 0.0, 0.03]];
            m.leans = [8.0, 0.0];
            m.hands = [[0.14, -0.20, 0.0], [-0.02, 0.10, 0.06]];
            m.model(&mut s);
            let mut case = Clay::new(0.02);
            case.block(
                [-hand * -0.45, 4.15, 0.1],
                Axes::STRAIGHT,
                [0.95, 0.42, 0.45],
                0.05,
            );
            s.bodies.push(case);
        }
        // One stands in a long dress, the other sews at her feet.
        1 => {
            let mut m = man(-0.45);
            m.wears = Wear::Cloak;
            m.hands = [[0.10, -0.24, -0.02], [0.12, -0.22, -0.03]];
            m.turns = [0.0, 0.0, 14.0];
            m.model(&mut s);
            let mut m = man(0.95);
            m.tall = 4.9;
            m.hips = 0.24;
            m.faces += 180.0;
            m.leans = [34.0, 0.0];
            m.feet = [[0.12, 0.0, 0.04], [-0.10, 0.0, 0.05]];
            m.hands = [[0.20, -0.20, -0.02], [0.18, -0.24, 0.0]];
            m.turns = [0.0, 0.0, 22.0];
            m.wears = Wear::Roll;
            m.model(&mut s);
        }
        // Digs, bent over the spade.
        2 => {
            let mut m = man(-0.35);
            m.hips = 0.42;
            m.leans = [44.0, 0.0];
            m.feet = [[0.20, 0.0, 0.03], [-0.22, 0.0, 0.03]];
            m.hands = [[0.16, -0.30, 0.0], [0.05, -0.32, 0.0]];
            m.turns = [0.0, 0.0, 14.0];
            m.model(&mut s);
            let mut spade = Clay::new(0.03);
            spade.limb(
                [hand * 0.35, 2.0, 0.55],
                [-hand * 1.85, 0.35, 0.55],
                0.07,
                0.07,
            );
            spade.block(
                [-hand * 2.05, 0.22, 0.55],
                Axes::STRAIGHT,
                [0.36, 0.13, 0.10],
                0.04,
            );
            s.bodies.push(spade);
        }
        // Crouches with the rifle.
        _ => {
            let mut m = man(0.0);
            m.tall = 5.8;
            m.hips = 0.30;
            m.leans = [18.0, 0.0];
            m.feet = [[0.20, 0.0, 0.04], [-0.26, 0.0, 0.04]];
            m.hands = [[0.20, -0.14, 0.0], [0.14, -0.20, 0.0]];
            m.cap = true;
            m.model(&mut s);
            let mut rifle = Clay::new(0.02);
            rifle.limb([hand * 0.9, 1.2, 0.7], [-hand * 1.7, 2.7, 0.7], 0.09, 0.05);
            s.bodies.push(rifle);
        }
    }
    s
}

/// The grass of the mound, as much of it as lies in a block.
pub fn mound_in(
    body: &Body,
    terrain: &Terrain,
    bounds: &Rect,
    near: bool,
    block: &mut BlockBuilder,
) {
    const REACH: f64 = 84.0;
    let at = lerp(body.bounds.min, body.bounds.max, 0.5);
    let level = terrain.height(at) + KERB_M + MOUND;
    let site = Site { terrain, at, level };
    let step = if near { 2.0 } else { 8.0 };
    // What is behind the wall, on the map.
    let far = [[-90.0, -80.0], [90.0, -80.0]];
    let bends = [HALF + 32.0, HALF, STRAIGHT, -STRAIGHT, -HALF, -HALF - 32.0];
    let mut ring: Vec<P2> = far.iter().map(|[x, z]| site.plan(*x, *z)).collect();
    ring.extend(bends.iter().map(|x| {
        let x = x + WALL[0];
        site.plan(x, front(x) - 0.3)
    }));
    let behind = vec![poly::piece(&ring)];
    let mut s = Stage::new(Landmark::Obelisco, (at, WAY), level, near, block);
    let cells = |axis: usize| {
        let count = ((bounds.max[axis] - bounds.min[axis]) / step).round() as i32;
        (0..count).map(move |k| bounds.min[axis] + f64::from(k) * step)
    };
    for z in cells(1) {
        for x in cells(0) {
            let cell = Rect {
                min: [x, z],
                max: [x + step, z + step],
            };
            if dist(lerp(cell.min, cell.max, 0.5), at) > REACH {
                continue;
            }
            for shape in poly::intersect(&behind, &poly::rect(&cell)) {
                let rings = poly::to_rings(&shape);
                let points = rings.iter().flatten().map(|p| site.own(*p));
                if points.clone().all(|p| mound(p[0], p[1]) <= 0.0) {
                    continue;
                }
                poly::triangulate(&shape, |t| {
                    let corners = t.map(|p| {
                        let [x, z] = site.own(poly::p2(p));
                        [x, site.ground(x, z), z]
                    });
                    s.ground(corners, Surface::Grass);
                });
            }
        }
    }
}

/// Stone before the doors, up to the sidewalk of the avenue.
fn forecourt(s: &mut Stage<'_>, site: &Site<'_>) {
    let edge = |x: f64, out: f64| site.plan(WALL[0] + x, front(WALL[0] + x) + out);
    let ring: Vec<P2> = [-34.0, -STRAIGHT, STRAIGHT, 34.0]
        .iter()
        .map(|x| edge(*x, -0.2))
        .chain([34.0, 9.0].iter().map(|x| edge(*x, 9.0)))
        .chain([edge(6.0, 27.0), edge(-6.0, 27.0)])
        .chain([-9.0, -34.0].iter().map(|x| edge(*x, 9.0)))
        .collect();
    s.floor(&vec![poly::piece(&ring)], site.terrain, Finish::Slabs);
    // Masts for the flags, between the palms of the avenue.
    for k in 0..8 {
        let (x, z) = (WALL[0] - 54.0 + 15.5 * f64::from(k), WALL[1] + 28.0);
        let y = site.below(x, z);
        s.pipe([x, y, z], [x, y + 17.0, z], 0.075, Finish::Steel);
    }
}

/// The paved round on the mound and the water about it.
fn round(s: &mut Stage<'_>) {
    let turn = std::f64::consts::TAU;
    let sides = if s.near { 48 } else { 16 };
    let at = |a: f64, r: f64, y: f64| -> P3 { [r * a.sin(), y, -r * a.cos()] };
    let up = [0.0, 1.0, 0.0];
    for k in 0..sides {
        let a = [k, k + 1].map(|k| turn * f64::from(k) / f64::from(sides));
        let ring = |r: P2, y: f64| {
            [
                at(a[0], r[0], y),
                at(a[1], r[0], y),
                at(a[1], r[1], y),
                at(a[0], r[1], y),
            ]
        };
        s.quad(ring([0.0, ROUND], 0.06), up, Finish::Slabs);
        // `a` starts behind the shaft and passes before it at half a turn.
        let middle = (a[0] + a[1]) / 2.0;
        if (middle - turn / 2.0).abs() > OPEN {
            s.quad(ring([ROUND, POOL[0] - 0.35], 0.06), up, Finish::Slabs);
            let [p, q, r, t] = ring(POOL, 0.10);
            s.ground([p, q, r], Surface::Water);
            s.ground([p, r, t], Surface::Water);
            for r in [POOL[0] - 0.35, POOL[1]] {
                s.quad(ring([r, r + 0.35], 0.30), up, Finish::Travertine);
                for (r, out) in [(r, -1.0), (r + 0.35, 1.0)] {
                    let face = [
                        at(a[0], r, -0.1),
                        at(a[1], r, -0.1),
                        at(a[1], r, 0.30),
                        at(a[0], r, 0.30),
                    ];
                    let p = at(middle, out, 0.0);
                    s.quad(face, p, Finish::Travertine);
                }
            }
        }
    }
}

/// The wall of the mausoleum: three arches, small windows in pairs, and the
/// posts and the green rails on its edge.
fn wall(s: &mut Stage<'_>, site: &Site<'_>) {
    const ARCHES: [f64; 3] = [-1.95, 0.0, 1.95];
    let foot = site.below(WALL[0], WALL[1] + 0.5);
    let bend = |x: f64| -> P2 { [WALL[0] + x, front(WALL[0] + x)] };
    // The straight piece round its openings: x, half the width, sill and top.
    let mut holes: Vec<[f64; 4]> = ARCHES.iter().map(|x| [x - 1.8, 0.72, 0.0, 2.45]).collect();
    for side in [-1.0, 1.0] {
        for x in [6.1, 6.9] {
            holes.push([
                x * side - if side < 0.0 { 1.2 } else { -0.6 },
                0.21,
                2.0,
                2.95,
            ]);
        }
    }
    let top = |x: f64| {
        let p = bend(x);
        site.ground(p[0], p[1] - 0.35).max(foot + 0.4) + 0.12
    };
    s.shift([WALL[0], foot]);
    let whole = [[-STRAIGHT, STRAIGHT], [-0.3, top(0.0) - foot]];
    s.pierced(whole, WALL[1], &holes);
    s.shift([-WALL[0], -foot]);
    // The two sides, which come forward and get lower.
    let pieces = 12;
    for side in [-1.0, 1.0] {
        for k in 0..pieces {
            let x = [k, k + 1]
                .map(|k| side * (STRAIGHT + (HALF - STRAIGHT) * f64::from(k) / f64::from(pieces)));
            let (a, b) = (bend(x[0]), bend(x[1]));
            let corners = [
                [a[0], foot - 0.6, a[1]],
                [b[0], foot - 0.6, b[1]],
                [b[0], top(x[1]), b[1]],
                [a[0], top(x[0]), a[1]],
            ];
            s.quad(corners, [0.0, 0.0, 1.0], Finish::Wall);
        }
    }
    let mut x = -HALF;
    let every = 2.05;
    while x < HALF {
        let next = (x + every).min(HALF);
        let (a, b) = (bend(x), bend(next));
        let back = |p: P2, d: f64| [p[0], p[1] - d];
        let rim = [
            [a[0], top(x), a[1]],
            [b[0], top(next), b[1]],
            [b[0], top(next), back(b, 0.45)[1]],
            [a[0], top(x), back(a, 0.45)[1]],
        ];
        s.quad(rim, [0.0, 1.0, 0.0], Finish::Wall);
        if s.near {
            s.barrier([a, b], [foot - 0.5, top(x).max(top(next)) + 0.7]);
            let p = back(a, 0.22);
            let y = top(x);
            s.cube(
                [p[0] - 0.15, y, p[1] - 0.15],
                [p[0] + 0.15, y + 0.72, p[1] + 0.15],
                Finish::Wall,
            );
            for h in [0.26, 0.54] {
                let q = back(b, 0.22);
                s.pipe(
                    [p[0], y + h, p[1]],
                    [q[0], top(next) + h, q[1]],
                    0.035,
                    Finish::Green,
                );
            }
        }
        x = next;
    }
    if s.near {
        // The white ramps on both sides of the doors.
        for side in [-1.0, 1.0] {
            let (a, b) = (bend(side * 6.5), bend(side * 22.0));
            let low = |p: P2, y: f64, d: f64| [p[0], foot + y, p[1] + d];
            let rail = [
                low(a, 0.0, 1.9),
                low(b, 0.9, 1.9),
                low(b, 1.75, 1.9),
                low(a, 0.85, 1.9),
            ];
            s.quad(rail, [0.0, 0.0, 1.0], Finish::White);
            s.quad(rail, [0.0, 0.0, -1.0], Finish::White);
            let deck = [
                low(a, 0.03, 0.0),
                low(b, 0.95, 0.0),
                low(b, 0.95, 1.9),
                low(a, 0.03, 1.9),
            ];
            s.quad(deck, [0.0, 1.0, 0.0], Finish::Slabs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mound_is_flat_on_top_and_ends_at_the_wall() {
        assert_eq!(mound(0.0, 0.0), MOUND);
        assert_eq!(mound(WALL[0], WALL[1] - 0.1), MOUND);
        assert_eq!(mound(WALL[0], WALL[1] + 0.1), 0.0);
        assert_eq!(mound(0.0, -80.0), 0.0);
        assert!(mound(50.0, 40.0) > 1.0 && mound(50.0, 40.0) < MOUND);
        // No step on the way down behind it.
        let down: Vec<f64> = (0..85).map(|k| mound(0.0, -f64::from(k))).collect();
        assert!(down.windows(2).all(|w| (w[0] - w[1]).abs() < 0.3));
    }
}
