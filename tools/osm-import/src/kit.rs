//! Simple solids that a few modules put together: boxes, beams, lattice and
//! cables. Each piece goes to the block its middle is in.

use std::collections::BTreeMap;

use dc_world::{BlockId, Surface};

use crate::buildings::Kind;
use crate::dressing::{BACK, BOTTOM, ENDS, FRONT, Shelf, TOP, Trim, paint};
use crate::geo::{P2, add, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, WHITE, quad};

pub type P3 = [f64; 3];

/// Half of the thickness of a cable, which `wire.gdshader` widens from afar.
const CABLE_M: f64 = 0.016;
/// Style of `Surface::Bars` of a lattice.
const LATTICE: u8 = 5;
/// Seed of a lattice in red and white that nobody lights at night.
pub const PAINTED: u8 = 8;
/// `Trim::Lamp` for the aeroplanes.
const RED_LAMP: u8 = 0;

/// Who sees a piece and who runs into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// Seen from near only.
    Detail,
    /// Seen from anywhere.
    Shape,
    /// The same, and solid.
    Solid,
}

struct Bit {
    surface: Surface,
    part: Part,
    raw: bool,
    t: [Vertex; 3],
}

#[derive(Default)]
pub struct Kit {
    bits: BTreeMap<(i32, i32), Vec<Bit>>,
}

pub fn trim(material: Trim, detail: u8) -> [u8; 4] {
    paint(5, material, detail, Kind::Public)
}

impl Kit {
    fn push(&mut self, bit: Bit) {
        let middle = |k: usize| bit.t.iter().map(|v| v.at[k]).sum::<f64>() / 3.0;
        let id = BlockId::containing(middle(0) as f32, middle(2) as f32);
        self.bits.entry((id.x, id.z)).or_default().push(bit);
    }

    pub fn put(&mut self, surface: Surface, part: Part, t: [Vertex; 3]) {
        self.push(Bit {
            surface,
            part,
            raw: false,
            t,
        });
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        for bit in self.bits.get(&(id.x, id.z)).into_iter().flatten() {
            if !near && bit.part == Part::Detail {
                continue;
            }
            if bit.raw {
                block.draw_as_is(bit.surface, bit.t);
            } else {
                block.draw(bit.surface, bit.t);
            }
            if near && bit.part == Part::Solid {
                block.collide(Surface::Concrete, bit.t);
            }
        }
    }

    /// A box: its middle, the way it lies, half of its length and width, and its
    /// two heights.
    pub fn cuboid(
        &mut self,
        (at, along): (P2, P2),
        half: P2,
        y: [f64; 2],
        color: [u8; 4],
        part: Part,
    ) {
        let shelf = Shelf {
            a: add(at, mul(along, -half[0])),
            b: add(at, mul(along, half[0])),
            outward: right(along),
            out: [-half[1], half[1]],
            y,
            v0: y[0],
        };
        for t in shelf.triangles(FRONT | BACK | ENDS | TOP | BOTTOM, color) {
            self.put(Surface::Trim, part, t);
        }
    }

    /// A square bar between two points.
    pub fn bar(&mut self, a: P3, b: P3, half: f64, color: [u8; 4], part: Part) {
        let d = unit3(minus(b, a));
        let side = if d[1].abs() > 0.95 {
            [1.0, 0.0, 0.0]
        } else {
            unit3(cross(d, [0.0, 1.0, 0.0]))
        };
        let up = cross(side, d);
        let long = minus(b, a).iter().map(|v| v * v).sum::<f64>().sqrt();
        let around = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
        for k in 0..4 {
            let (p, q) = (around[k], around[(k + 1) % 4]);
            let normal: P3 =
                std::array::from_fn(|i| (side[i] * (p.0 + q.0) + up[i] * (p.1 + q.1)) / 2.0);
            let corner = |at: P3, (s, u): (f64, f64), uv: P2| Vertex {
                at: std::array::from_fn(|i| at[i] + (side[i] * s + up[i] * u) * half),
                normal,
                uv,
                color,
            };
            let wide = 2.0 * half;
            for t in quad([
                corner(a, p, [0.0, 0.0]),
                corner(b, p, [long, 0.0]),
                corner(b, q, [long, wide]),
                corner(a, q, [0.0, wide]),
            ]) {
                self.put(Surface::Trim, part, t);
            }
        }
    }

    /// A tower of four legs: heights above its foot and half of its side there.
    pub fn lattice(&mut self, (at, along): (P2, P2), foot: f64, levels: &[P2]) {
        let n = right(along);
        let color = [PAINTED, Trim::Metal as u8, LATTICE, Kind::Public as u8];
        let mut cell = 0.0;
        for w in levels.windows(2) {
            // Cells about as tall as they are wide.
            let rise = w[1][0] - w[0][0];
            let cells = (rise / (w[0][1] + w[1][1])).round().max(1.0);
            for (a, b) in [
                ([1.0, 1.0], [-1.0, 1.0]),
                ([-1.0, 1.0], [-1.0, -1.0]),
                ([-1.0, -1.0], [1.0, -1.0]),
                ([1.0, -1.0], [1.0, 1.0]),
            ] {
                let flat = add(mul(n, (a[0] + b[0]) / 2.0), mul(along, (a[1] + b[1]) / 2.0));
                let corner = |c: P2, [y, half]: P2, uv: P2| {
                    let p = add(at, add(mul(n, c[0] * half), mul(along, c[1] * half)));
                    Vertex {
                        at: [p[0], foot + y, p[1]],
                        normal: [flat[0], 0.0, flat[1]],
                        uv,
                        color,
                    }
                };
                for t in quad([
                    corner(a, w[0], [0.0, cell]),
                    corner(b, w[0], [1.0, cell]),
                    corner(b, w[1], [1.0, cell + cells]),
                    corner(a, w[1], [0.0, cell + cells]),
                ]) {
                    self.put(Surface::Bars, Part::Shape, t);
                }
            }
            cell += cells;
        }
    }

    pub fn beacon(&mut self, at: P3) {
        let lamp = paint(5, Trim::Lamp, RED_LAMP, Kind::Landmark);
        let y = [at[1], at[1] + 0.6];
        self.cuboid(
            ([at[0], at[2]], [1.0, 0.0]),
            [0.3, 0.3],
            y,
            lamp,
            Part::Shape,
        );
    }

    pub fn cable(&mut self, a: P3, b: P3) {
        let d = unit3(minus(b, a));
        let corner = |at: P3, u: f64, side: f64| Vertex {
            at,
            normal: d,
            uv: [u, side * CABLE_M],
            color: WHITE,
        };
        for t in quad([
            corner(a, 0.0, -1.0),
            corner(b, 1.0, -1.0),
            corner(b, 1.0, 1.0),
            corner(a, 0.0, 1.0),
        ]) {
            self.push(Bit {
                surface: Surface::Wire,
                part: Part::Detail,
                raw: true,
                t,
            });
        }
    }

    /// A flat polygon, looking up or down.
    pub fn sheet(&mut self, shape: &crate::poly::Shape, y: f64, up: bool, color: [u8; 4]) {
        let mut all = Vec::new();
        crate::poly::triangulate(shape, |t| all.push(t));
        for t in all {
            let t = t.map(|p| {
                let p = crate::poly::p2(p);
                Vertex {
                    at: [p[0], y, p[1]],
                    normal: [0.0, if up { 1.0 } else { -1.0 }, 0.0],
                    uv: p,
                    color,
                }
            });
            self.put(Surface::Trim, Part::Shape, t);
        }
    }

    /// An upright strip between two points, each end with its own heights.
    pub fn wall(&mut self, ends: [P3; 2], tall: [f64; 2], out: P2, look: Look) {
        let long = crate::geo::dist([ends[0][0], ends[0][2]], [ends[1][0], ends[1][2]]);
        let corner = |k: usize, up: f64| Vertex {
            at: [ends[k][0], ends[k][1] + up, ends[k][2]],
            normal: [out[0], 0.0, out[1]],
            uv: [look.from + long * k as f64, up],
            color: look.color,
        };
        for t in quad([
            corner(0, 0.0),
            corner(1, 0.0),
            corner(1, tall[1]),
            corner(0, tall[0]),
        ]) {
            self.put(look.surface, look.part, t);
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub surface: Surface,
    pub part: Part,
    pub color: [u8; 4],
    /// Metres along it where this piece begins.
    pub from: f64,
}

fn minus(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit3(a: P3) -> P3 {
    let long = a.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
    a.map(|v| v / long)
}

/// The way from one point to another, seen from above.
pub fn way(a: P3, b: P3) -> P2 {
    unit(sub([b[0], b[2]], [a[0], a[2]]))
}
