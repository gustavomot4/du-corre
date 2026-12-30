//! Walls of concrete that part the carriageways of an expressway and keep the
//! cars out of the river: the profile everybody calls New Jersey.

use dc_world::{BlockId, Surface};

use crate::buildings::Kind;
use crate::dressing::{BACK, ENDS, FRONT, Shelf, TOP, Trim, paint};
use crate::geo::{P2, add, dist, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, WHITE, quad};
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// Across the wall from its middle, and above the road, m.
const PROFILE: [P2; 7] = [
    [-0.30, -0.6],
    [-0.30, 0.08],
    [-0.17, 0.33],
    [-0.08, 0.81],
    [0.08, 0.81],
    [0.17, 0.33],
    [0.30, 0.08],
];
const LAST: P2 = [0.30, -0.6];
/// From the edge of the carriageway to the middle of the wall.
const ASIDE_M: f64 = 0.55;
const STEP_M: f64 = 4.0;
/// What a wall keeps from any other carriageway, from its middle.
const ROOM_M: f64 = 0.75;
/// Shorter ones are only something to crash into.
const LEAST_M: f64 = 16.0;

/// A piece of wall: a line on the ground.
#[derive(Debug)]
struct Run {
    line: Vec<P2>,
    /// A rail of steel on posts, as beside a highway, instead of concrete.
    steel: bool,
}

#[derive(Debug, Default)]
pub struct Barriers {
    runs: Vec<Run>,
    pub length: f64,
}

/// The ways of an expressway: no crossings, no parked cars, walls on both sides.
fn is_express(e: &Edge) -> bool {
    e.express && e.one_way && !e.bridge
}

impl Barriers {
    pub fn build(net: &Network) -> Self {
        let mut out = Self::default();
        for (i, e) in net.edges.iter().enumerate().filter(|(_, e)| is_express(e)) {
            for hand in [-1.0, 1.0] {
                out.along(net, i, e, hand);
            }
        }
        out
    }

    fn along(&mut self, net: &Network, own: usize, e: &Edge, hand: f64) {
        let count = (e.length() / STEP_M).ceil().max(1.0) as usize;
        let mut run: Vec<P2> = Vec::new();
        for k in 0..=count {
            let s = e.length() * k as f64 / count as f64;
            let (p, d, half) = e.at(s);
            let at = add(p, mul(right(d), hand * (half + ASIDE_M)));
            let free = net.near(at, ROOM_M).into_iter().all(|j| {
                let o = &net.edges[j];
                j == own || o.bridge || {
                    let (t, away) = o.nearest(at);
                    away > o.at(t).2 + ROOM_M
                }
            });
            // Two carriageways side by side share one wall, the one on the left.
            let shared = hand > 0.0 && self.taken(at);
            if free && !shared {
                run.push(at);
            } else {
                self.close(std::mem::take(&mut run), e.shoulder > 0.0);
            }
        }
        self.close(run, e.shoulder > 0.0);
    }

    fn taken(&self, p: P2) -> bool {
        self.runs.iter().any(|r| {
            r.line
                .windows(2)
                .any(|w| crate::geo::project(p, w[0], w[1]).1 < 0.9)
        })
    }

    fn close(&mut self, line: Vec<P2>, steel: bool) {
        let long: f64 = line.windows(2).map(|w| dist(w[0], w[1])).sum();
        if long > LEAST_M {
            self.length += long;
            self.runs.push(Run { line, steel });
        }
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
        for run in &self.runs {
            run.emit(id, terrain, near, block);
        }
    }
}

impl Run {
    fn emit(&self, id: BlockId, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
        let p = &self.line;
        let mut along = 0.0;
        // Square to the bend, so that two pieces share their ends.
        let square = |k: usize| {
            let before = p[k.saturating_sub(1)];
            let after = p[(k + 1).min(p.len() - 1)];
            right(unit(sub(after, before)))
        };
        for k in 0..p.len() - 1 {
            let long = dist(p[k], p[k + 1]);
            let middle = crate::geo::lerp(p[k], p[k + 1], 0.5);
            let here = BlockId::containing(middle[0] as f32, middle[1] as f32) == id;
            if here {
                let ends = [(k, along), (k + 1, along + long)];
                self.piece(ends, square, terrain, near, block);
            }
            along += long;
        }
    }

    fn piece(
        &self,
        ends: [(usize, f64); 2],
        square: impl Fn(usize) -> P2,
        terrain: &Terrain,
        near: bool,
        block: &mut BlockBuilder,
    ) {
        if self.steel {
            self.rail(ends, &square, terrain, near, block);
            return;
        }
        let p = &self.line;
        let mut rim: Vec<P2> = PROFILE.to_vec();
        rim.push(LAST);
        if !near {
            rim = vec![rim[0], rim[3], rim[4], LAST];
        }
        let corner = |(k, u): (usize, f64), q: P2, n: P2, v: f64| {
            let side = square(k);
            let at = add(p[k], mul(side, q[0]));
            Vertex {
                at: [at[0], terrain.height(p[k]) + q[1], at[1]],
                normal: [side[0] * n[0], n[1], side[1] * n[0]],
                uv: [u, v],
                color: WHITE,
            }
        };
        for w in rim.windows(2) {
            let d = unit(sub(w[1], w[0]));
            // Out of the wall: the profile goes up on the left and over.
            let n = [-d[1], d[0]];
            let face = [
                corner(ends[0], w[0], n, w[0][1]),
                corner(ends[1], w[0], n, w[0][1]),
                corner(ends[1], w[1], n, w[1][1]),
                corner(ends[0], w[1], n, w[1][1]),
            ];
            for t in quad(face) {
                if near {
                    block.both(Surface::Concrete, Surface::Concrete, t);
                } else {
                    block.draw(Surface::Concrete, t);
                }
            }
        }
        // The ends of a wall are closed.
        for (which, out) in [(0, -1.0), (1, 1.0)] {
            let (k, u) = ends[which];
            if (which == 0 && k == 0) || (which == 1 && k + 1 == p.len()) {
                let way = mul(right(square(k)), -out);
                let mut fan: Vec<Vertex> = Vec::new();
                for q in &rim {
                    let mut v = corner((k, u), *q, [0.0, 1.0], q[1]);
                    v.normal = [way[0], 0.0, way[1]];
                    v.uv = [q[0], q[1]];
                    fan.push(v);
                }
                for i in 1..fan.len() - 1 {
                    block.draw(Surface::Concrete, [fan[0], fan[i], fan[i + 1]]);
                }
            }
        }
    }

    /// Two waves of galvanised steel at the height of a bumper, and their posts.
    fn rail(
        &self,
        ends: [(usize, f64); 2],
        square: &impl Fn(usize) -> P2,
        terrain: &Terrain,
        near: bool,
        block: &mut BlockBuilder,
    ) {
        /// Across the rail and above the road, up one face.
        const WAVES: [P2; 5] = [
            [0.045, 0.45],
            [0.095, 0.53],
            [0.045, 0.61],
            [0.095, 0.69],
            [0.045, 0.77],
        ];
        const POST_M: f64 = 0.05;
        let p = &self.line;
        let steel = paint(0, Trim::Rail, 2, Kind::Public);
        let corner = |(k, u): (usize, f64), q: P2, n: P2| {
            let side = square(k);
            let at = add(p[k], mul(side, q[0]));
            Vertex {
                at: [at[0], terrain.height(p[k]) + q[1], at[1]],
                normal: [side[0] * n[0], n[1], side[1] * n[0]],
                uv: [u, q[1]],
                color: steel,
            }
        };
        let waves: &[P2] = if near { &WAVES } else { &[WAVES[0], WAVES[4]] };
        for hand in [-1.0, 1.0] {
            for w in waves.windows(2) {
                let [a, b] = [w[0], w[1]].map(|q| [q[0] * hand, q[1]]);
                let d = unit(sub(b, a));
                let n = [d[1] * hand, -d[0] * hand];
                for t in quad([
                    corner(ends[0], a, n),
                    corner(ends[1], a, n),
                    corner(ends[1], b, n),
                    corner(ends[0], b, n),
                ]) {
                    block.draw(Surface::Trim, t);
                }
            }
            if !near {
                continue;
            }
            let n = [hand, 0.0];
            let face = [0.0, 0.8].map(|y| [hand * 0.07, y]);
            for t in quad([
                corner(ends[0], face[0], n),
                corner(ends[1], face[0], n),
                corner(ends[1], face[1], n),
                corner(ends[0], face[1], n),
            ]) {
                block.collide(Surface::Concrete, t);
            }
        }
        if !near {
            return;
        }
        let k = ends[0].0;
        let post = Shelf {
            a: add(p[k], mul(right(square(k)), -POST_M)),
            b: add(p[k], mul(right(square(k)), POST_M)),
            outward: square(k),
            out: [-0.045, 0.045],
            y: [-0.3, 0.74].map(|y| y + terrain.height(p[k])),
            v0: terrain.height(p[k]),
        };
        post.emit(block, Surface::Trim, FRONT | BACK | ENDS | TOP, steel);
    }
}
