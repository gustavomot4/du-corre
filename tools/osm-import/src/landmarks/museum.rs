//! The museum on four red pillars and its black tower on the other side of the
//! Rua Plínio Figueiredo. The boxes come from OpenStreetMap; what is on them was
//! counted on photos (docs/mapa.md).
//!
//! `x` runs from left to right as seen from the avenue and `z` away from it.

use dc_world::Surface;

use super::{Model, P3};
use crate::buildings::{Body, FRONT, Kind};
use crate::dressing::{self, Shelf, Trim};
use crate::geo::{P2, add, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::mesh::quad;

/// Between two posts of the glass (in facade.gdshader).
const PANE: f64 = 1.485;
/// The slab below the glass and the beam above it (in facade.gdshader).
const SLAB: f64 = 0.75;
const BEAM: f64 = 1.95;
/// Between two of the concrete blades across the roof, and how tall they are.
const BLADE_EVERY: f64 = 3.55;
const BLADE: f64 = 1.45;
/// The red beams along the roof, from the front, m.
const BEAMS: [P2; 2] = [[4.1, 7.0], [22.0, 24.9]];

/// Of the pools at the two ends: how far out, and their rim.
const POOL: f64 = 7.2;
const RIM: f64 = 0.38;

/// Where the skin of the tower begins, over the glass of the ground floor.
const SKIN: f64 = 4.95;
/// Of the glass behind the edge of the skin.
const RECESS: f64 = 1.4;

/// The walls of the tower that are plain, and the slot of glass at its corner, in
/// `landmark_looks.gdshaderinc`.
const PLAIN: u8 = 42;
const SLOT: u8 = 43;

impl Model<'_> {
    /// On the raised box, whose walls are drawn as any other gallery.
    pub(super) fn museum(&mut self, body: &Body) {
        let foot = body.foot - body.street;
        let top = body.top - body.street;
        let ring = &body.rings[0];
        let frame = self.trim(Trim::Metal, 0);
        for k in 0..ring.len() {
            let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
            let long = dist(p, q);
            if long < 3.0 {
                continue;
            }
            let along = unit(sub(q, p));
            let outward = mul(right(along), -1.0);
            let shelf = |s: [f64; 2], out: f64, y: P2| Shelf {
                a: add(p, mul(along, s[0])),
                b: add(p, mul(along, s[1])),
                outward,
                out: [0.0, out],
                y: y.map(|y| body.street + y),
                v0: body.street,
            };
            let glass = [foot + SLAB, top - BEAM];
            for n in 0..=(long / PANE) as usize {
                let s = n as f64 * PANE;
                let post = shelf([s - 0.035, s + 0.035], 0.16, glass);
                post.emit(
                    self.block,
                    Surface::Trim,
                    dressing::FRONT | dressing::ENDS,
                    frame,
                );
            }
            let middle = foot + SLAB + (top - BEAM - foot - SLAB) * 0.52;
            let faces = dressing::FRONT | dressing::TOP | dressing::BOTTOM;
            shelf([0.0, long], 0.10, [middle - 0.06, middle + 0.06]).emit(
                self.block,
                Surface::Trim,
                faces,
                frame,
            );
        }
        self.blades(top);
        self.under(foot);
    }

    fn blades(&mut self, top: f64) {
        let [w, d] = self.f.size;
        let concrete = self.trim(Trim::Concrete, 0);
        let bays = (w / BLADE_EVERY).round().max(1.0);
        // Between the beams, and down to the edges of the roof outside them.
        let parts = [
            [0.15, BEAMS[0][0]],
            [BEAMS[0][1], BEAMS[1][0]],
            [BEAMS[1][1], d - 0.15],
        ];
        for k in 1..bays as usize {
            let x = w * k as f64 / bays;
            for (n, z) in parts.into_iter().enumerate() {
                let ends = match n {
                    0 => [0.35, BLADE],
                    1 => [BLADE, BLADE],
                    _ => [BLADE, 0.35],
                };
                self.blade(x, z, top, ends, concrete);
            }
        }
    }

    /// An upright sheet across the roof, as tall at its ends as `tall` says.
    fn blade(&mut self, x: f64, z: P2, y: f64, tall: P2, color: [u8; 4]) {
        const HALF: f64 = 0.11;
        for side in [-1.0, 1.0] {
            let x = x + HALF * side;
            self.face(
                Surface::Trim,
                &[
                    [x, y, z[0]],
                    [x, y, z[1]],
                    [x, y + tall[1], z[1]],
                    [x, y + tall[0], z[0]],
                ],
                [side, 0.0, 0.0],
                color,
            );
        }
        let lid = [
            [x - HALF, y + tall[0], z[0]],
            [x + HALF, y + tall[0], z[0]],
            [x + HALF, y + tall[1], z[1]],
            [x - HALF, y + tall[1], z[1]],
        ];
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], color);
    }

    /// The open stairs and the lift of glass that go up into the box.
    fn under(&mut self, foot: f64) {
        let [w, _] = self.f.size;
        let x = [w * 0.60, w * 0.60 + 3.0];
        let glass = self.trim(Trim::Glass, 0);
        let steel = self.trim(Trim::Metal, 0);
        let lift = ([x[1] + 6.4, x[1] + 9.2], [9.4, 12.2]);
        self.cuboid(lift.0, [0.0, foot], lift.1, glass);
        for i in lift.0 {
            for j in lift.1 {
                self.cuboid(
                    [i - 0.09, i + 0.09],
                    [0.0, foot],
                    [j - 0.09, j + 0.09],
                    steel,
                );
            }
        }
        // Two flights the same way, with a landing between them.
        let z = [13.2, 15.8];
        let half = foot / 2.0;
        self.flight([x[0] - 4.4, x[0] + 2.0], [0.0, half], z);
        self.slab_of([x[0] + 2.0, x[0] + 3.8], half, z);
        self.flight([x[0] + 3.8, x[0] + 10.2], [half, foot], z);
    }

    fn slab_of(&mut self, x: P2, y: f64, z: P2) {
        let concrete = self.trim(Trim::Concrete, 0);
        self.cuboid(x, [y - 0.3, y], z, concrete);
        for z in z {
            self.balustrade_of_steel([x[0], y, z], [x[1], y, z]);
        }
    }

    /// Steps over a leaning slab, with a rail on both sides.
    fn flight(&mut self, x: P2, y: P2, z: P2) {
        const DEEP: f64 = 0.34;
        let concrete = self.trim(Trim::Concrete, 0);
        let steps = ((y[1] - y[0]) / 0.17).round().max(1.0);
        let run = (x[1] - x[0]) / steps;
        let rise = (y[1] - y[0]) / steps;
        for k in 0..steps as usize {
            let (a, h) = (x[0] + run * k as f64, y[0] + rise * (k as f64 + 1.0));
            let tread = [
                [a, h, z[0]],
                [a + run, h, z[0]],
                [a + run, h, z[1]],
                [a, h, z[1]],
            ];
            self.face(Surface::Trim, &tread, [0.0, 1.0, 0.0], concrete);
            let riser = [
                [a, h - rise, z[0]],
                [a, h - rise, z[1]],
                [a, h, z[1]],
                [a, h, z[0]],
            ];
            self.face(Surface::Trim, &riser, [-1.0, 0.0, 0.0], concrete);
        }
        let below = |x: f64, y: f64| (x, y - DEEP);
        let ((a, l), (b, h)) = (below(x[0], y[0]), below(x[1], y[1]));
        let under = [[a, l, z[0]], [b, h, z[0]], [b, h, z[1]], [a, l, z[1]]];
        self.face(Surface::Trim, &under, [0.3, -1.0, 0.0], concrete);
        for (z, out) in [(z[0], -1.0), (z[1], 1.0)] {
            let cheek = [
                [a, l, z],
                [b, h, z],
                [b, h + DEEP + 0.1, z],
                [a, l + DEEP + 0.1, z],
            ];
            self.face(Surface::Trim, &cheek, [0.0, 0.0, out], concrete);
            self.balustrade_of_steel([x[0], y[0], z], [x[1], y[1], z]);
        }
    }

    /// Thin posts under a rail.
    fn balustrade_of_steel(&mut self, a: P3, b: P3) {
        const TALL: f64 = 1.0;
        let steel = self.trim(Trim::Metal, 0);
        let at = |t: f64| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
        let posts = (dist([a[0], a[2]], [b[0], b[2]]) / 1.1).ceil().max(1.0) as usize;
        for k in 0..=posts {
            let p = at(k as f64 / posts as f64);
            let r = 0.02;
            self.cuboid(
                [p[0] - r, p[0] + r],
                [p[1], p[1] + TALL],
                [p[2] - r, p[2] + r],
                steel,
            );
        }
        for up in [0.5, TALL] {
            let rail = [
                [a[0], a[1] + up - 0.03, a[2]],
                [b[0], b[1] + up - 0.03, b[2]],
                [b[0], b[1] + up + 0.03, b[2]],
                [a[0], a[1] + up + 0.03, a[2]],
            ];
            for out in [-1.0, 1.0] {
                self.face(Surface::Trim, &rail, [0.0, 0.0, out], steel);
            }
        }
    }

    /// Dark water in the two trays the pillars stand in.
    pub(super) fn pools(&mut self) {
        let water = self.trim(Trim::Paint, PAINT_WATER);
        for (x, z) in pools(self.f.size) {
            const IN: f64 = 0.25;
            let y = RIM + 0.012;
            let sheet = [
                [x[0] + IN, y, z[0] + IN],
                [x[1] - IN, y, z[0] + IN],
                [x[1] - IN, y, z[1] - IN],
                [x[0] + IN, y, z[1] - IN],
            ];
            self.face(Surface::Trim, &sheet, [0.0, 1.0, 0.0], water);
        }
    }

    /// The black tower, all of it.
    pub(super) fn annex(&mut self, body: &Body) {
        let top = body.top - body.street;
        let grey = self.trim(Trim::Paint, PAINT_GRAPHITE);
        for ring in &body.rings {
            for k in 0..ring.len() {
                let ends = [ring[k], ring[(k + 1) % ring.len()]].map(|p| {
                    let from = sub(p, self.f.corner);
                    [dot(from, self.f.x), dot(from, self.f.z)]
                });
                let long = dist(ends[0], ends[1]);
                if long < 0.05 {
                    continue;
                }
                let way = unit(sub(ends[1], ends[0]));
                let mut out = mul(right(way), -1.0);
                // The frame may mirror the plan.
                if cross(self.f.x, self.f.z) < 0.0 {
                    out = mul(out, -1.0);
                }
                let middle = lerp(ends[0], ends[1], 0.5);
                let front = out[1] < -0.7 && middle[1] < 3.0;
                let side = out[0] < -0.7 && middle[1] < 34.0;
                let slot = out[0] > 0.7 && middle[1] < 6.0;
                let look = if front || side {
                    self.landmark as u8
                } else if slot {
                    SLOT
                } else {
                    PLAIN
                };
                let lifted = front || side || slot;
                let foot = if lifted { SKIN } else { -0.6 };
                self.pane(ends, out, [foot, top], look);
                if lifted {
                    // The glass below, a step back, and the edge over it.
                    let back = ends.map(|p| sub(p, mul(out, RECESS)));
                    self.pane(back, out, [-0.6, SKIN], self.landmark as u8);
                    let edge = [
                        [ends[0][0], SKIN, ends[0][1]],
                        [ends[1][0], SKIN, ends[1][1]],
                        [back[1][0], SKIN, back[1][1]],
                        [back[0][0], SKIN, back[0][1]],
                    ];
                    self.face(Surface::Trim, &edge, [0.0, -1.0, 0.0], grey);
                }
            }
        }
        body.slab(top + body.street - 0.8, 1.0, grey, &mut |t| {
            self.block.draw(Surface::Trim, t);
        });
    }

    /// An upright wall of `landmark_looks.gdshaderinc`, measured in metres.
    pub(super) fn pane(&mut self, ends: [P2; 2], out: P2, y: P2, look: u8) {
        let long = dist(ends[0], ends[1]);
        let color = [
            look,
            Kind::Landmark as u8 | FRONT,
            (y[1] * 2.0).round().clamp(0.0, 255.0) as u8,
            32,
        ];
        let n = [out[0], 0.0, out[1]];
        let v = [
            (ends[0], 0.0, y[0]),
            (ends[1], long, y[0]),
            (ends[1], long, y[1]),
            (ends[0], 0.0, y[1]),
        ]
        .map(|(p, u, h)| self.vertex([p[0], h, p[1]], n, [u, h], color));
        for t in quad(v) {
            self.block.draw(Surface::Facade, t);
        }
    }
}

/// `detail` of `Trim::Paint`.
pub const PAINT_WATER: u8 = 0;
pub const PAINT_GRAPHITE: u8 = 1;

/// The two trays, from the size of the box.
fn pools([w, d]: P2) -> [(P2, P2); 2] {
    let z = [0.3, d + 2.0];
    [([-POOL, -0.05], z), ([w + 0.05, w + POOL], z)]
}

/// What a car can hit below the museum.
pub(super) fn solids(size: P2) -> Vec<(P2, P2, f64)> {
    pools(size).into_iter().map(|(x, z)| (x, z, RIM)).collect()
}
