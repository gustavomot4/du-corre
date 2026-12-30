//! What a neighbourhood shares: the football pitches of beaten earth or worn grass,
//! with their lines, goals and wire, and the flights of steps between two streets.
//! Places and sizes from the map; paint and wear are ours. Asked for by `pitches` in
//! `area.toml`.

use dc_world::{BlockId, Surface};

use crate::arena;
use crate::buildings::Kind;
use crate::dressing::{Trim, paint};
use crate::geo::{
    P2, Rect, Region, add, dist, dot, draw, hash, inside, lerp, mul, right, sub, unit,
};
use crate::ground::drape;
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::osm::Osm;
use crate::poly;
use crate::streets::Network;
use crate::terrain::Terrain;

/// `arena_looks.gdshaderinc`: beaten earth, worn grass, a painted court, white paint
/// and the steps, plain and painted by the neighbours.
const EARTH: u8 = 133;
const GRASS: u8 = 134;
const COURT: u8 = 135;
const LINES: u8 = 136;
const STEPS: u8 = 137;
const PAINTED: u8 = 138;
/// The seed that sends `Trim::Ashlar` to the looks of the landmarks.
const SEED: u8 = 255;
/// Style of bars.gdshader.
const WIRE: u8 = 2;

/// Grass lies this much over the ground of the map, and a pitch a little more, m.
const OVER_M: f64 = 0.19;
/// Sides of a pitch: shorter ones are something else.
const LEAST_M: [f64; 2] = [9.0, 14.0];
/// Longer than this, eleven play on each side.
const LARGE_M: f64 = 76.0;
const STEP_M: [f64; 2] = [0.17, 0.32];
/// Flatter than this, nobody would build steps, m.
const RISE_M: f64 = 1.2;
const MOST_STEPS: usize = 90;

struct Pitch {
    middle: P2,
    /// Along it, from goal to goal.
    along: P2,
    /// Half the length and half the width.
    half: P2,
    finish: u8,
    luck: u64,
}

struct Flight {
    from: P2,
    to: P2,
    half: f64,
    finish: u8,
}

#[derive(Default)]
pub struct Pitches {
    pitches: Vec<Pitch>,
    flights: Vec<Flight>,
}

/// Of a crooked piece of ground, the pitch takes no less than this share of each side.
const LEAST_SHARE: f64 = 0.6;

/// The largest rectangle along the longest side that fits in an outline, near enough:
/// its middle, the way it runs and half of each side.
fn oblong(ring: &[P2]) -> Option<(P2, P2, P2)> {
    let long = (0..ring.len())
        .map(|k| (ring[k], ring[(k + 1) % ring.len()]))
        .max_by(|a, b| dist(a.0, a.1).total_cmp(&dist(b.0, b.1)))?;
    let along = unit(sub(long.1, long.0));
    let across = right(along);
    let span = |d: P2| {
        let at = ring.iter().map(|p| dot(*p, d));
        at.fold([f64::MAX, f64::MIN], |s, v| [s[0].min(v), s[1].max(v)])
    };
    let (u, v) = (span(along), span(across));
    let half = [(u[1] - u[0]) / 2.0, (v[1] - v[0]) / 2.0];
    let at = |u: f64, v: f64| add(mul(along, u), mul(across, v));
    let middle = at(f64::midpoint(u[0], u[1]), f64::midpoint(v[0], v[1]));
    let shape = poly::from_rings(&[ring.to_vec()]);
    let whole = poly::area(&shape);
    if whole > 0.86 * 4.0 * half[0] * half[1] {
        return Some((middle, along, half));
    }
    // Not square: something smaller in it, a little to one side if need be.
    let mut best: Option<(f64, (P2, P2, P2))> = None;
    for (i, j) in (0..=8).flat_map(|i| (0..=8).map(move |j| (i, j))) {
        let share = |k: i32| 1.0 - (1.0 - LEAST_SHARE) * f64::from(k) / 8.0;
        let less = [half[0] * share(i), half[1] * share(j)];
        let size = less[0] * less[1];
        if best.as_ref().is_some_and(|b| b.0 >= size) {
            continue;
        }
        let room = [half[0] - less[0], half[1] - less[1]];
        for (m, n) in (-4..=4).flat_map(|m| (-4..=4).map(move |n| (m, n))) {
            let away = [m, n].map(|k| f64::from(k) / 4.0);
            let middle = add(middle, at(away[0] * room[0], away[1] * room[1]));
            // The sides may bulge over the edge by a hand or two.
            let inner = [less[0] - 0.4, less[1] - 0.4];
            let fits = (0..16).all(|k| {
                let t = f64::from(k % 4) / 2.0 - 1.0;
                let [a, b] = match k / 4 {
                    0 => [t, -1.0],
                    1 => [1.0, t],
                    2 => [-t, 1.0],
                    _ => [-1.0, -t],
                };
                inside(
                    add(middle, at(a * inner[0], b * inner[1])),
                    &[ring.to_vec()],
                )
            });
            if fits {
                best = Some((size, (middle, along, less)));
                break;
            }
        }
    }
    best.map(|b| b.1)
}

impl Pitches {
    pub fn find(osm: &Osm, net: &Network, terrain: &Terrain) -> Self {
        let mut out = Self::default();
        for area in osm.areas.iter().filter(|a| a.tags.is("leisure", "pitch")) {
            let tags = &area.tags;
            let played = |s: &str| tags.is("sport", s);
            if tags.has("sport") && !(played("soccer") || played("futsal") || played("multi")) {
                continue;
            }
            let Some((middle, along, half)) = area.rings.first().and_then(|r| oblong(r)) else {
                continue;
            };
            let sides = [2.0 * half[1], 2.0 * half[0]];
            if sides[0] < LEAST_M[0] || sides[1] < LEAST_M[1] || arena::is_open(middle) {
                continue;
            }
            let luck = hash(area.id as u64 ^ 0x51f0);
            let finish = if tags.is_any("surface", &["ground", "dirt", "earth", "sand"]) {
                EARTH
            } else if tags.is_any("surface", &["concrete", "asphalt", "paved"])
                || !tags.has("surface") && (played("futsal") || played("multi") || sides[1] < 34.0)
            {
                COURT
            } else if tags.has("surface") || draw(luck, 1) < 0.35 {
                GRASS
            } else {
                EARTH
            };
            out.pitches.push(Pitch {
                middle,
                along,
                half,
                finish,
                luck,
            });
        }
        for way in osm.ways.iter().filter(|w| w.tags.is("highway", "steps")) {
            // Those of stations and footbridges come with what they climb to.
            if ["bridge", "tunnel", "indoor", "layer", "level"]
                .map(|k| way.tags.has(k))
                .contains(&true)
            {
                continue;
            }
            let half = way.tags.metres("width").unwrap_or(2.4).clamp(1.4, 6.0) / 2.0;
            let painted = draw(hash(way.id as u64), 3) < 0.4;
            for ends in osm.points(way).windows(2) {
                let rise = terrain.height(ends[1]) - terrain.height(ends[0]);
                let long = dist(ends[0], ends[1]);
                let clear = (0..=8).all(|k| {
                    let p = lerp(ends[0], ends[1], f64::from(k) / 8.0);
                    !net.on_carriageway(p, half + 0.3, false) && !arena::is_open(p)
                });
                if rise.abs() < RISE_M || rise.abs() > long || !clear {
                    continue;
                }
                let (from, to) = if rise > 0.0 {
                    (ends[0], ends[1])
                } else {
                    (ends[1], ends[0])
                };
                out.flights.push(Flight {
                    from,
                    to,
                    half,
                    finish: if painted { PAINTED } else { STEPS },
                });
            }
        }
        out
    }

    pub fn count(&self) -> [usize; 2] {
        [self.pitches.len(), self.flights.len()]
    }

    /// What lies in one block; a pitch on a border is laid by both.
    pub fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let cell = Region::one(id).rect();
        for pitch in &self.pitches {
            pitch.emit(&cell, terrain, block);
        }
        for flight in &self.flights {
            if cell.contains(lerp(flight.from, flight.to, 0.5)) {
                flight.emit(terrain, block);
            }
        }
    }
}

fn look(finish: u8) -> [u8; 4] {
    paint(SEED, Trim::Ashlar, finish, Kind::Industrial)
}

impl Pitch {
    fn at(&self, [u, v]: P2) -> P2 {
        add(
            self.middle,
            add(mul(self.along, u), mul(right(self.along), v)),
        )
    }

    fn emit(&self, cell: &Rect, terrain: &Terrain, block: &mut BlockBuilder) {
        let [l, w] = self.half;
        let ring = [[-l, -w], [l, -w], [l, w], [-l, w]].map(|p| self.at(p));
        if !Rect::around(&ring).grown(4.0).overlaps(cell) {
            return;
        }
        let mine = poly::intersect(&poly::from_rings(&[ring.to_vec()]), &poly::rect(cell));
        let color = look(self.finish);
        drape(&mine, cell, 4.0, |t| {
            let corners = t.map(|p| {
                let d = sub(p, self.middle);
                Vertex {
                    at: [p[0], terrain.height(p) + OVER_M, p[1]],
                    normal: terrain.normal(p),
                    // Metres from the middle, over how large it is: for the wear.
                    uv: [dot(d, self.along), dot(d, right(self.along))],
                    color,
                }
            });
            block.draw(Surface::Trim, corners);
        });
        for line in self.lines() {
            self.stripe(line, cell, terrain, block);
        }
        for end in [-1.0, 1.0] {
            self.goal(end, cell, terrain, block);
            self.wire(end, cell, terrain, block);
        }
    }

    /// How far the lines are from the edge.
    fn edge(&self) -> f64 {
        if self.half[0] * 2.0 > LARGE_M {
            2.2
        } else {
            0.9
        }
    }

    fn lines(&self) -> Vec<[P2; 2]> {
        let [l, w] = self.half.map(|v| v - self.edge());
        let large = l * 2.0 > LARGE_M - 6.0;
        let mut all = vec![
            [[-l, -w], [l, -w]],
            [[l, -w], [l, w]],
            [[l, w], [-l, w]],
            [[-l, w], [-l, -w]],
            [[0.0, -w], [0.0, w]],
        ];
        let boxes: &[P2] = if large {
            &[[16.5, 20.15], [5.5, 9.16]]
        } else {
            &[[6.0, 5.0]]
        };
        for end in [-1.0, 1.0] {
            for [deep, half] in boxes {
                let half = half.min(w - 1.0);
                let (a, b) = (end * l, end * (l - deep));
                all.extend([
                    [[a, -half], [b, -half]],
                    [[b, -half], [b, half]],
                    [[b, half], [a, half]],
                ]);
            }
        }
        let r = if large { 9.15 } else { 2.6 };
        let sides = if large { 24 } else { 14 };
        let at = |k: i32| {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / f64::from(sides)).sin_cos();
            [r * c, r * s]
        };
        all.extend((0..sides).map(|k| [at(k), at(k + 1)]));
        all
    }

    /// A line of paint or of lime, laid over the bumps.
    fn stripe(&self, [a, b]: [P2; 2], cell: &Rect, terrain: &Terrain, block: &mut BlockBuilder) {
        let (a, b) = (self.at(a), self.at(b));
        let long = dist(a, b);
        let n = (long / 2.0).ceil().max(1.0) as usize;
        let way = mul(unit(sub(b, a)), 0.03);
        let side = mul(right(unit(sub(b, a))), 0.055);
        let color = look(LINES);
        for k in 0..n {
            let [p, q] = [k, k + 1].map(|k| lerp(a, b, k as f64 / n as f64));
            if !cell.contains(lerp(p, q, 0.5)) {
                continue;
            }
            let corner = |p: P2, u: f64, v: f64| Vertex {
                at: [p[0], terrain.height(p) + OVER_M + 0.04, p[1]],
                normal: [0.0, 1.0, 0.0],
                uv: [u, v],
                color,
            };
            let u = [k, k + 1].map(|k| long * k as f64 / n as f64);
            let (p, q) = (sub(p, way), add(q, way));
            for t in quad([
                corner(add(p, side), u[0], 0.0),
                corner(add(q, side), u[1], 0.0),
                corner(sub(q, side), u[1], 0.11),
                corner(sub(p, side), u[0], 0.11),
            ]) {
                block.draw(Surface::Trim, t);
            }
        }
    }

    fn goal(&self, end: f64, cell: &Rect, terrain: &Terrain, block: &mut BlockBuilder) {
        let l = self.half[0] - self.edge();
        let large = l * 2.0 > LARGE_M - 6.0;
        let [half, tall] = if large { [3.66, 2.44] } else { [1.6, 2.05] };
        let foot = self.at([end * l, 0.0]);
        if !cell.contains(foot) {
            return;
        }
        let y = terrain.height(foot) + OVER_M;
        let out = mul(self.along, end);
        let post = |v: f64| self.at([end * l, v]);
        for v in [-half, half] {
            pole(block, post(v), out, [y - 0.4, y + tall], 0.06, true);
            pole(
                block,
                add(post(v), mul(out, 1.1)),
                out,
                [y - 0.4, y + 0.9],
                0.03,
                false,
            );
        }
        beam(
            block,
            post(-half),
            post(half),
            [y + tall - 0.12, y + tall],
            0.06,
        );
    }

    /// Wire behind the goals, so that the ball stays; all round a small one.
    fn wire(&self, end: f64, cell: &Rect, terrain: &Terrain, block: &mut BlockBuilder) {
        let [l, w] = self.half;
        let small = l * 2.0 < 45.0;
        let deep = l + 0.6;
        let tall = if small { 3.2 } else { 4.2 };
        let wide = if small { w + 0.6 } else { w.min(14.0) };
        let mut spans = vec![[[end * deep, -end * wide], [end * deep, end * wide]]];
        // One corner of it is always open: that is where people come in.
        if small {
            let gap = if end > 0.0 { 2.2 } else { 0.0 };
            spans.push([[end * deep, end * wide], [-end * (deep - gap), end * wide]]);
        }
        let rust = draw(self.luck, 5) < 0.5;
        let color = paint(u8::from(rust), Trim::Metal, WIRE, Kind::Industrial);
        for [a, b] in spans {
            let (a, b) = (self.at(a), self.at(b));
            let long = dist(a, b);
            let n = (long / 4.0).ceil().max(1.0) as usize;
            let out = right(unit(sub(b, a)));
            for k in 0..n {
                let [p, q] = [k, k + 1].map(|k| lerp(a, b, k as f64 / n as f64));
                if !cell.contains(lerp(p, q, 0.5)) {
                    continue;
                }
                let y = [p, q].map(|p| terrain.height(p));
                pole(
                    block,
                    p,
                    unit(sub(b, a)),
                    [y[0] - 0.4, y[0] + tall],
                    0.035,
                    false,
                );
                let corner = |p: P2, u: f64, foot: f64, h: f64| Vertex {
                    at: [p[0], foot + h, p[1]],
                    normal: [out[0], 0.0, out[1]],
                    uv: [u, h],
                    color,
                };
                let u = [k, k + 1].map(|k| long * k as f64 / n as f64);
                for t in quad([
                    corner(p, u[0], y[0], 0.0),
                    corner(q, u[1], y[1], 0.0),
                    corner(q, u[1], y[1], tall),
                    corner(p, u[0], y[0], tall),
                ]) {
                    block.draw(Surface::Bars, t);
                    if small {
                        block.collide(Surface::Facade, t);
                    }
                }
            }
        }
    }
}

/// An upright bar, square across.
fn pole(block: &mut BlockBuilder, at: P2, along: P2, y: P2, half: f64, solid: bool) {
    let across = right(along);
    let corner = |a: f64, b: f64| add(at, add(mul(along, a * half), mul(across, b * half)));
    let ring = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let color = look(LINES);
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        let out = add(
            mul(along, (a[0] + b[0]) / 2.0),
            mul(across, (a[1] + b[1]) / 2.0),
        );
        let point = |c: P2, u: f64, h: f64| {
            let p = corner(c[0], c[1]);
            Vertex {
                at: [p[0], h, p[1]],
                normal: [out[0], 0.0, out[1]],
                uv: [u, h - y[0]],
                color,
            }
        };
        for t in quad([
            point(a, 0.0, y[0]),
            point(b, 2.0 * half, y[0]),
            point(b, 2.0 * half, y[1]),
            point(a, 0.0, y[1]),
        ]) {
            if solid {
                block.both(Surface::Trim, Surface::Concrete, t);
            } else {
                block.draw(Surface::Trim, t);
            }
        }
    }
}

/// A level bar between two points.
fn beam(block: &mut BlockBuilder, a: P2, b: P2, y: P2, half: f64) {
    let side = mul(right(unit(sub(b, a))), half);
    let long = dist(a, b);
    let color = look(LINES);
    let faces = {
        let (l, r) = ([add(a, side), add(b, side)], [sub(a, side), sub(b, side)]);
        let n = unit(side);
        [
            (
                [(l[0], y[0]), (l[1], y[0]), (l[1], y[1]), (l[0], y[1])],
                [n[0], 0.0, n[1]],
            ),
            (
                [(r[0], y[0]), (r[1], y[0]), (r[1], y[1]), (r[0], y[1])],
                [-n[0], 0.0, -n[1]],
            ),
            (
                [(l[0], y[1]), (l[1], y[1]), (r[1], y[1]), (r[0], y[1])],
                [0.0, 1.0, 0.0],
            ),
            (
                [(l[0], y[0]), (l[1], y[0]), (r[1], y[0]), (r[0], y[0])],
                [0.0, -1.0, 0.0],
            ),
        ]
    };
    for (corners, normal) in faces {
        let u = [0.0, long, long, 0.0];
        let v: [Vertex; 4] = std::array::from_fn(|k| Vertex {
            at: [corners[k].0[0], corners[k].1, corners[k].0[1]],
            normal,
            uv: [u[k], if k > 1 { 0.1 } else { 0.0 }],
            color,
        });
        for t in quad(v) {
            block.draw(Surface::Trim, t);
        }
    }
}

impl Flight {
    /// Treads, risers and a low wall on each side, from the foot up.
    fn emit(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        let heights = [self.from, self.to].map(|p| terrain.height(p) + 0.1);
        let rise = heights[1] - heights[0];
        let n = ((rise / STEP_M[0]).round() as usize).clamp(2, MOST_STEPS);
        let long = dist(self.from, self.to);
        let way = unit(sub(self.to, self.from));
        let side = mul(right(way), self.half);
        // The steps end together with the climb; what is left over is a landing.
        let run = long.min(n as f64 * STEP_M[1] * 2.2);
        let start = (long - run) / 2.0;
        let color = look(self.finish);
        let at = |s: f64| add(self.from, mul(way, s));
        let face = |block: &mut BlockBuilder, v: [(P2, f64, P2); 4], normal: [f64; 3]| {
            let v = v.map(|(p, y, uv)| Vertex {
                at: [p[0], y, p[1]],
                normal,
                uv,
                color,
            });
            for t in quad(v) {
                block.draw(Surface::Trim, t);
            }
        };
        let w = 2.0 * self.half;
        for k in 0..n {
            let s = [k, k + 1].map(|k| start + run * k as f64 / n as f64);
            let y = [k, k + 1].map(|k| heights[0] + rise * k as f64 / n as f64);
            let (p, q) = (at(s[0]), at(s[1]));
            let step = k as f64;
            // UV: across the steps, and which one it is, the riser in its first half.
            face(
                block,
                [
                    (add(p, side), y[0], [0.0, step]),
                    (sub(p, side), y[0], [w, step]),
                    (sub(p, side), y[1], [w, step + 0.49]),
                    (add(p, side), y[1], [0.0, step + 0.49]),
                ],
                [-way[0], 0.0, -way[1]],
            );
            face(
                block,
                [
                    (add(p, side), y[1], [0.0, step + 0.51]),
                    (sub(p, side), y[1], [w, step + 0.51]),
                    (sub(q, side), y[1], [w, step + 0.99]),
                    (add(q, side), y[1], [0.0, step + 0.99]),
                ],
                [0.0, 1.0, 0.0],
            );
        }
        // The two walls follow the climb.
        for out in [1.0, -1.0] {
            let n = [unit(side)[0] * out, 0.0, unit(side)[1] * out];
            let inner = mul(side, out);
            let outer = mul(side, out * (1.0 + 0.22 / self.half));
            let ends = [start, start + run].map(at);
            let y = [heights[0], heights[1]];
            let color = look(STEPS);
            let point = |p: P2, h: f64, uv: P2, normal: [f64; 3]| Vertex {
                at: [p[0], h, p[1]],
                normal,
                uv,
                color,
            };
            let faces = [
                (outer, outer, [-0.8, 0.55], n),
                (inner, inner, [0.0, 0.55], n.map(|v| -v)),
                (inner, outer, [0.55, 0.55], [0.0, 1.0, 0.0]),
            ];
            for (low, high, h, normal) in faces {
                for t in quad([
                    point(add(ends[0], low), y[0] + h[0], [0.0, 0.6], normal),
                    point(add(ends[1], low), y[1] + h[0], [run, 0.6], normal),
                    point(add(ends[1], high), y[1] + h[1], [run, 0.9], normal),
                    point(add(ends[0], high), y[0] + h[1], [0.0, 0.9], normal),
                ]) {
                    block.both(Surface::Trim, Surface::Concrete, t);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pitch_is_the_ground_or_what_fits_in_it() {
        let turned = |[x, z]: P2| {
            let (s, c) = 0.4_f64.sin_cos();
            [100.0 + c * x - s * z, 50.0 + s * x + c * z]
        };
        let ring = [[0.0, 0.0], [90.0, 0.0], [90.0, 50.0], [0.0, 50.0]].map(turned);
        let found = oblong(&ring);
        assert!(found.is_some_and(|(middle, along, half)| {
            dist(middle, turned([45.0, 25.0])) < 1e-6
                && dot(along, unit(sub(ring[1], ring[0]))).abs() > 0.999
                && (half[0] - 45.0).abs() < 1e-6
                && (half[1] - 25.0).abs() < 1e-6
        }));
        // Crooked ground has a smaller one, all of it inside.
        let crooked = [[0.0, 0.0], [90.0, 0.0], [70.0, 60.0], [0.0, 40.0]];
        let found = oblong(&crooked);
        assert!(found.is_some_and(|(middle, along, half)| {
            let corner = |a: f64, b: f64| {
                add(
                    middle,
                    add(mul(along, a * half[0]), mul(right(along), b * half[1])),
                )
            };
            half[0] * half[1] * 4.0 > 2200.0
                && [[-0.9, -0.9], [0.9, -0.9], [0.9, 0.9], [-0.9, 0.9]]
                    .iter()
                    .all(|c| inside(corner(c[0], c[1]), &[crooked.to_vec()]))
        }));
        let sliver = [[0.0, 0.0], [90.0, 0.0], [0.0, 30.0]];
        assert!(oblong(&sliver).is_none());
    }
}
