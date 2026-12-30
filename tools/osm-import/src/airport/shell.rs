//! Walls and roofs over an outline of the map, for the buildings of the airport.

use crate::autodrome::kit::{Kit, P3, Part, Tone, look};
use crate::geo::{P2, add, area2, dist, dot, lerp, mul, right, sub, unit};
use crate::poly::{self, Shapes};

/// A stripe of a wall: from and to, metres over the floor, and what it is of.
pub type Band = (f64, f64, [u8; 4]);

/// One wall of an outline: its foot, seen from outside from left to right.
#[derive(Debug, Clone, Copy)]
pub struct Side {
    pub a: P2,
    pub b: P2,
    /// Out of the building.
    pub out: P2,
    pub long: f64,
}

impl Side {
    pub fn at(&self, u: f64, out: f64) -> P2 {
        add(lerp(self.a, self.b, u / self.long), mul(self.out, out))
    }

    pub fn p(&self, u: f64, out: f64, y: f64) -> P3 {
        let q = self.at(u, out);
        [q[0], y, q[1]]
    }
}

pub fn sides(ring: &[P2]) -> Vec<Side> {
    let turned = area2(ring) < 0.0;
    let n = ring.len();
    (0..n)
        .filter_map(|k| {
            let (mut a, mut b) = (ring[k], ring[(k + 1) % n]);
            if turned {
                (a, b) = (b, a);
            }
            let long = dist(a, b);
            // Counter-clockwise in (x, z): outside is on the left of who walks it.
            let way = unit(sub(b, a));
            let out = mul(right(way), -1.0);
            // Who looks at it from outside has `b` on the left.
            (long > 0.05).then_some(Side {
                a: b,
                b: a,
                out,
                long,
            })
        })
        .collect()
}

/// The floor of a building: the lowest ground along its walls, and the highest.
pub fn floor(kit: &Kit, ring: &[P2]) -> [f64; 2] {
    let mut out = [f64::MAX, f64::MIN];
    for p in ring {
        let y = kit.ground(*p);
        out = [out[0].min(y), out[1].max(y)];
    }
    out
}

/// A wall in stripes; what is below them goes down to the ground.
pub fn wall(kit: &mut Kit, side: &Side, y: f64, foot: f64, out: f64, bands: &[Band]) {
    for (from, to, color) in bands {
        let low = if *from <= 0.0 { foot.min(y) } else { y + from };
        let q = [
            side.p(0.0, out, low),
            side.p(side.long, out, low),
            side.p(side.long, out, y + to),
            side.p(0.0, out, y + to),
        ];
        let behind = side.p(side.long / 2.0, out - 5.0, low);
        kit.panel(q, Some(behind), *color, [0.0, low - y]);
    }
}

/// A flat face over shapes, seen from above or from below.
pub fn lid(kit: &mut Kit, shapes: &Shapes, y: f64, up: bool, color: [u8; 4]) {
    for shape in shapes {
        poly::triangulate(shape, |t| {
            let points = t.map(|p| {
                let q = poly::p2(p);
                [q[0], y, q[1]]
            });
            let uv = t.map(poly::p2);
            let inner = [
                points[0][0],
                if up { y - 5.0 } else { y + 5.0 },
                points[0][2],
            ];
            kit.face(&points, &uv, Some(inner), color);
        });
    }
}

/// A slab with its edge: the roof of something, or a floor that sticks out.
pub fn slab(kit: &mut Kit, shapes: &Shapes, y: [f64; 2], under: bool, color: [u8; 4]) {
    lid(kit, shapes, y[1], true, color);
    if under {
        lid(kit, shapes, y[0], false, color);
    }
    for ring in shapes.iter().flat_map(poly::to_rings) {
        for side in sides(&ring) {
            let q = [
                side.p(0.0, 0.0, y[0]),
                side.p(side.long, 0.0, y[0]),
                side.p(side.long, 0.0, y[1]),
                side.p(0.0, 0.0, y[1]),
            ];
            let behind = side.p(side.long / 2.0, -5.0, y[0]);
            kit.panel(q, Some(behind), color, [0.0, 0.0]);
        }
    }
}

pub const CONCRETE: [u8; 4] = [0, Part::Concrete as u8, 0, Tone::Grey as u8];

pub fn paint(tone: Tone) -> [u8; 4] {
    look(Part::Paint, 0, tone)
}

pub fn lit(tone: Tone) -> [u8; 4] {
    look(Part::Paint, 1, tone)
}

pub fn glass() -> [u8; 4] {
    look(Part::Glazing, 0, Tone::Black)
}

pub fn steel(tone: Tone) -> [u8; 4] {
    look(Part::Steel, 0, tone)
}

/// Whether a side looks the same way as `way`, more or less.
pub fn faces(side: &Side, way: P2, least: f64) -> bool {
    dot(side.out, way) > least
}
