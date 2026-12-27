//! Statues: shapes given by how far a point is from them, melted into each
//! other like clay and then cast as triangles (surface nets).

use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Metres, in a frame of its own: y is up.
pub type P3 = [f64; 3];

pub fn plus(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn less(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn times(a: P3, k: f64) -> P3 {
    a.map(|v| v * k)
}

pub fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn long(a: P3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: P3) -> P3 {
    times(a, 1.0 / long(a).max(1e-9))
}

pub fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn between(a: P3, b: P3, t: f64) -> P3 {
    plus(a, times(less(b, a), t))
}

/// Three directions at right angles.
#[derive(Debug, Clone, Copy)]
pub struct Axes(pub [P3; 3]);

impl Axes {
    pub const STRAIGHT: Self = Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);

    /// The second is `up`; the first is as near to `ahead` as that allows.
    pub fn new(up: P3, ahead: P3) -> Self {
        let up = unit(up);
        let side = unit(cross(ahead, up));
        Self([cross(up, side), up, side])
    }

    /// Of a point given along them.
    pub fn at(&self, p: P3) -> P3 {
        let [a, b, c] = self.0;
        plus(times(a, p[0]), plus(times(b, p[1]), times(c, p[2])))
    }

    fn along(&self, p: P3) -> P3 {
        self.0.map(|axis| dot(axis, p))
    }
}

#[derive(Debug, Clone, Copy)]
enum Shape {
    /// From one ball to another.
    Limb {
        ends: [P3; 2],
        radii: [f64; 2],
    },
    Egg {
        at: P3,
        axes: Axes,
        radii: P3,
    },
    /// A box with round edges.
    Block {
        at: P3,
        axes: Axes,
        half: P3,
        round: f64,
    },
}

impl Shape {
    fn distance(&self, p: P3) -> f64 {
        match *self {
            Self::Limb { ends, radii } => {
                let way = less(ends[1], ends[0]);
                let t = (dot(less(p, ends[0]), way) / dot(way, way).max(1e-12)).clamp(0.0, 1.0);
                long(less(p, between(ends[0], ends[1], t))) - radii[0] - (radii[1] - radii[0]) * t
            }
            Self::Egg { at, axes, radii } => {
                let q = axes.along(less(p, at));
                let near = [q[0] / radii[0], q[1] / radii[1], q[2] / radii[2]];
                let steep = [near[0] / radii[0], near[1] / radii[1], near[2] / radii[2]];
                let k = long(near);
                if k < 1e-6 {
                    return -radii[0].min(radii[1]).min(radii[2]);
                }
                k * (k - 1.0) / long(steep)
            }
            Self::Block {
                at,
                axes,
                half,
                round,
            } => {
                let q = axes.along(less(p, at));
                let over: P3 = std::array::from_fn(|k| q[k].abs() - half[k] + round);
                long(over.map(|v| v.max(0.0))) + over[0].max(over[1]).max(over[2]).min(0.0) - round
            }
        }
    }

    fn bounds(&self) -> [P3; 2] {
        let around = |at: P3, r: P3| [less(at, r), plus(at, r)];
        match self {
            Self::Limb { ends, radii } => {
                let r = radii[0].max(radii[1]);
                [
                    std::array::from_fn(|k| ends[0][k].min(ends[1][k]) - r),
                    std::array::from_fn(|k| ends[0][k].max(ends[1][k]) + r),
                ]
            }
            Self::Egg { at, axes, radii: r }
            | Self::Block {
                at, axes, half: r, ..
            } => around(
                *at,
                std::array::from_fn(|k| (0..3).map(|i| axes.0[i][k].abs() * r[i]).sum()),
            ),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Stroke {
    shape: Shape,
    /// How far it melts into what is there, metres.
    soft: f64,
}

/// What a sculptor puts together, one stroke after another.
#[derive(Debug, Clone, Default)]
pub struct Clay {
    strokes: Vec<Stroke>,
    soft: f64,
}

/// The surface of it.
#[derive(Debug, Clone, Default)]
pub struct Cast {
    pub points: Vec<P3>,
    pub normals: Vec<P3>,
    pub triangles: Vec<[usize; 3]>,
}

impl Clay {
    pub fn new(soft: f64) -> Self {
        Self {
            strokes: Vec::new(),
            soft,
        }
    }

    /// How far the next strokes melt into the others.
    pub fn melt(&mut self, soft: f64) -> &mut Self {
        self.soft = soft;
        self
    }

    fn stroke(&mut self, shape: Shape) -> &mut Self {
        self.strokes.push(Stroke {
            shape,
            soft: self.soft,
        });
        self
    }

    pub fn limb(&mut self, a: P3, b: P3, from: f64, to: f64) -> &mut Self {
        let (ends, radii) = ([a, b], [from, to]);
        self.stroke(Shape::Limb { ends, radii })
    }

    /// Through all the points, with a radius at each.
    pub fn chain(&mut self, points: &[(P3, f64)]) -> &mut Self {
        for pair in points.windows(2) {
            self.limb(pair[0].0, pair[1].0, pair[0].1, pair[1].1);
        }
        self
    }

    pub fn egg(&mut self, at: P3, axes: Axes, radii: P3) -> &mut Self {
        self.stroke(Shape::Egg { at, axes, radii })
    }

    pub fn block(&mut self, at: P3, axes: Axes, half: P3, round: f64) -> &mut Self {
        self.stroke(Shape::Block {
            at,
            axes,
            half,
            round,
        })
    }

    /// Everything of another one, as it was put on.
    pub fn with(&mut self, other: &Self) -> &mut Self {
        self.strokes.extend(&other.strokes);
        self
    }

    /// Below zero inside.
    pub fn distance(&self, p: P3) -> f64 {
        self.strokes.iter().fold(1e6, |d, s| {
            let own = s.shape.distance(p);
            let k = s.soft.max(1e-6);
            let h = (k - (d - own).abs()).max(0.0) / k;
            d.min(own) - h * h * k * 0.25
        })
    }

    fn slope(&self, p: P3) -> P3 {
        const STEP: f64 = 0.01;
        unit(std::array::from_fn(|k| {
            let (mut a, mut b) = (p, p);
            a[k] += STEP;
            b[k] -= STEP;
            self.distance(a) - self.distance(b)
        }))
    }

    fn bounds(&self) -> [P3; 2] {
        let mut all = [[f64::MAX; 3], [f64::MIN; 3]];
        for s in &self.strokes {
            let [low, high] = s.shape.bounds();
            for k in 0..3 {
                all[0][k] = all[0][k].min(low[k]);
                all[1][k] = all[1][k].max(high[k]);
            }
        }
        all
    }

    /// In cells of this size, metres.
    pub fn cast(&self, cell: f64) -> Cast {
        let [low, high] = self.bounds();
        let low = low.map(|v| ((v / cell).floor() - 2.0) * cell);
        let n: [usize; 3] =
            std::array::from_fn(|k| ((high[k] - low[k]) / cell).ceil() as usize + 3);
        let corner = |i: [usize; 3]| -> P3 { std::array::from_fn(|k| low[k] + i[k] as f64 * cell) };
        let index = |i: [usize; 3]| (i[2] * n[1] + i[1]) * n[0] + i[0];
        let cells = || {
            (0..n[2])
                .flat_map(move |z| (0..n[1]).flat_map(move |y| (0..n[0]).map(move |x| [x, y, z])))
        };
        let field: Vec<f64> = cells().map(|i| self.distance(corner(i))).collect();
        let mut cast = Cast::default();
        let mut vertex = vec![usize::MAX; field.len()];
        for i in cells().filter(|i| (0..3).all(|k| i[k] + 1 < n[k])) {
            let mut sum = [0.0; 3];
            let mut crossings = 0.0;
            for from in 0..8usize {
                for axis in 0..3 {
                    if from >> axis & 1 == 1 {
                        continue;
                    }
                    let a: [usize; 3] = std::array::from_fn(|k| i[k] + (from >> k & 1));
                    let mut b = a;
                    b[axis] += 1;
                    let (da, db) = (field[index(a)], field[index(b)]);
                    if (da < 0.0) != (db < 0.0) {
                        sum = plus(sum, between(corner(a), corner(b), da / (da - db)));
                        crossings += 1.0;
                    }
                }
            }
            if crossings == 0.0 {
                continue;
            }
            let mut p = times(sum, 1.0 / crossings);
            // The middle of the crossings lies inside of every bulge.
            for _ in 0..2 {
                let off = self.distance(p).clamp(-0.4 * cell, 0.4 * cell);
                p = less(p, times(self.slope(p), off));
            }
            vertex[index(i)] = cast.points.len();
            cast.points.push(p);
            cast.normals.push(self.slope(p));
        }
        for i in cells().filter(|i| (0..3).all(|k| i[k] > 0 && i[k] + 1 < n[k])) {
            for axis in 0..3 {
                let mut next = i;
                next[axis] += 1;
                if (field[index(i)] < 0.0) == (field[index(next)] < 0.0) {
                    continue;
                }
                let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
                let round = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, b)| {
                    let mut c = i;
                    c[u] -= a;
                    c[v] -= b;
                    vertex[index(c)]
                });
                if round.contains(&usize::MAX) {
                    continue;
                }
                let [a, b, c, d] = round;
                let far = |a: usize, b: usize| long(less(cast.points[a], cast.points[b]));
                let halves = if far(a, c) < far(b, d) {
                    [[a, b, c], [a, c, d]]
                } else {
                    [[a, b, d], [b, c, d]]
                };
                cast.triangles.extend(halves);
            }
        }
        cast
    }
}

/// How far a point is from many planes at once, squared (Garland and Heckbert).
#[derive(Debug, Clone, Copy, Default)]
struct Planes([f64; 10]);

impl Planes {
    fn of(n: P3, d: f64) -> Self {
        let v = [n[0], n[1], n[2], d];
        let mut q = [0.0; 10];
        let mut at = 0;
        for i in 0..4 {
            for j in i..4 {
                q[at] = v[i] * v[j];
                at += 1;
            }
        }
        Self(q)
    }

    fn and(self, other: Self) -> Self {
        Self(std::array::from_fn(|k| self.0[k] + other.0[k]))
    }

    fn error(&self, p: P3) -> f64 {
        let q = &self.0;
        let [x, y, z] = p;
        x * (q[0] * x + 2.0 * (q[1] * y + q[2] * z + q[3]))
            + y * (q[4] * y + 2.0 * (q[5] * z + q[6]))
            + z * (q[7] * z + 2.0 * q[8])
            + q[9]
    }
}

/// An edge that could become a point: what it costs, its ends, how often each
/// had changed by then and where the point would be.
struct Collapse {
    cost: f64,
    ends: [usize; 2],
    seen: [u32; 2],
    to: P3,
}

impl PartialEq for Collapse {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Collapse {}

impl PartialOrd for Collapse {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Collapse {
    /// The cheapest comes first out of a heap.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then(other.ends.cmp(&self.ends))
    }
}

impl Cast {
    /// With as few triangles as stay within `off` metres of what `clay` is.
    pub fn simple(mut self, clay: &Clay, off: f64) -> Self {
        let corners = |t: &[usize; 3], points: &[P3]| t.map(|i| points[i]);
        let across = |[a, b, c]: [P3; 3]| cross(less(b, a), less(c, a));
        let mut planes = vec![Planes::default(); self.points.len()];
        let mut around: Vec<Vec<usize>> = vec![Vec::new(); self.points.len()];
        for (k, t) in self.triangles.iter().enumerate() {
            let c = corners(t, &self.points);
            let n = unit(across(c));
            for i in t {
                planes[*i] = planes[*i].and(Planes::of(n, -dot(n, c[0])));
                around[*i].push(k);
            }
        }
        let mut changes = vec![0u32; self.points.len()];
        let propose = |a: usize, b: usize, points: &[P3], planes: &[Planes], changes: &[u32]| {
            let all = planes[a].and(planes[b]);
            let tries = [points[a], points[b], between(points[a], points[b], 0.5)];
            let (cost, to) = tries
                .map(|p| (all.error(p).max(0.0), p))
                .into_iter()
                .min_by(|x, y| x.0.total_cmp(&y.0))?;
            // Long thin ones shade badly.
            let cost = cost + 1e-5 * long(less(points[a], points[b])).powi(2);
            (cost < off * off).then_some(Collapse {
                cost,
                ends: [a, b],
                seen: [changes[a], changes[b]],
                to,
            })
        };
        let mut heap = BinaryHeap::new();
        for t in &self.triangles {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if a < b {
                    heap.extend(propose(a, b, &self.points, &planes, &changes));
                }
            }
        }
        let mut gone = vec![false; self.triangles.len()];
        while let Some(Collapse {
            ends: [a, b],
            seen,
            to,
            ..
        }) = heap.pop()
        {
            if [changes[a], changes[b]] != seen {
                continue;
            }
            let ring = |i: usize, triangles: &[[usize; 3]]| {
                let mut all: Vec<usize> = around[i]
                    .iter()
                    .flat_map(|k| triangles[*k])
                    .filter(|j| *j != i)
                    .collect();
                all.sort_unstable();
                all.dedup();
                all
            };
            let (near_a, near_b) = (ring(a, &self.triangles), ring(b, &self.triangles));
            let shared = near_a.iter().filter(|i| near_b.contains(i)).count();
            let turns = around[a].iter().chain(&around[b]).any(|k| {
                let t = self.triangles[*k];
                if t.contains(&a) && t.contains(&b) {
                    return false;
                }
                let before = across(corners(&t, &self.points));
                let after = across(t.map(|i| if i == a || i == b { to } else { self.points[i] }));
                dot(unit(before), unit(after)) < 0.6
            });
            if shared != 2 || turns {
                continue;
            }
            self.points[a] = to;
            planes[a] = planes[a].and(planes[b]);
            for k in std::mem::take(&mut around[b]) {
                let t = &mut self.triangles[k];
                if t.contains(&a) {
                    gone[k] = true;
                    let other = t.iter().copied().find(|i| *i != a && *i != b);
                    around[a].retain(|j| *j != k);
                    if let Some(other) = other {
                        around[other].retain(|j| *j != k);
                    }
                } else {
                    *t = t.map(|i| if i == b { a } else { i });
                    around[a].push(k);
                }
            }
            changes[a] += 1;
            changes[b] = u32::MAX;
            for other in near_a.into_iter().chain(near_b) {
                if other != a && other != b {
                    heap.extend(propose(a, other, &self.points, &planes, &changes));
                }
            }
        }
        let mut place = vec![usize::MAX; self.points.len()];
        let mut left = Self::default();
        for (t, _) in self.triangles.iter().zip(&gone).filter(|(_, gone)| !**gone) {
            left.triangles.push(t.map(|i| {
                if place[i] == usize::MAX {
                    place[i] = left.points.len();
                    left.points.push(self.points[i]);
                    left.normals.push(clay.slope(self.points[i]));
                }
                place[i]
            }));
        }
        left
    }

    /// Without what is deeper than `by` metres inside one of the others.
    pub fn outside<'a>(mut self, others: impl Iterator<Item = &'a Clay>, by: f64) -> Self {
        let mut hidden = vec![false; self.points.len()];
        for clay in others {
            let [low, high] = clay.bounds();
            for (p, gone) in self.points.iter().zip(&mut hidden) {
                *gone |= (0..3).all(|k| p[k] > low[k] && p[k] < high[k]) && clay.distance(*p) < -by;
            }
        }
        self.triangles.retain(|t| t.iter().any(|i| !hidden[*i]));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_is_cast_round_and_closed() {
        let mut clay = Clay::new(0.0);
        clay.egg([3.0, 1.0, -2.0], Axes::STRAIGHT, [1.0; 3]);
        let cast = clay.cast(0.2);
        let mut edges = std::collections::HashMap::new();
        for t in &cast.triangles {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|n| *n == 2));
        for (p, n) in cast.points.iter().zip(&cast.normals) {
            let out = less(*p, [3.0, 1.0, -2.0]);
            assert!((long(out) - 1.0).abs() < 0.01);
            assert!(dot(unit(out), *n) > 0.99);
        }
    }

    #[test]
    fn fewer_triangles_keep_the_shape_closed() {
        let mut clay = Clay::new(0.0);
        clay.block([0.0; 3], Axes::STRAIGHT, [2.0, 1.0, 1.0], 0.2);
        let whole = clay.cast(0.1);
        let all = whole.triangles.len();
        let simple = whole.simple(&clay, 0.01);
        assert!(
            simple.triangles.len() * 4 < all,
            "{}",
            simple.triangles.len()
        );
        let mut volume = 0.0;
        for t in &simple.triangles {
            let [a, b, c] = t.map(|i| simple.points[i]);
            volume += dot(a, cross(b, c)).abs() / 6.0;
            assert!(
                t.iter()
                    .all(|i| clay.distance(simple.points[*i]).abs() < 0.02)
            );
        }
        assert!((volume - 16.0).abs() < 0.6, "{volume}");
    }

    #[test]
    fn what_is_inside_another_is_dropped() {
        let mut clay = Clay::new(0.05);
        clay.block([0.0; 3], Axes::STRAIGHT, [1.0; 3], 0.1);
        let whole = clay.cast(0.2);
        let mut other = Clay::new(0.0);
        other.block([-1.0, 0.0, 0.0], Axes::STRAIGHT, [1.0, 3.0, 3.0], 0.1);
        let all = whole.triangles.len();
        assert!(whole.outside([&other].into_iter(), 0.05).triangles.len() < all * 2 / 3);
    }
}
