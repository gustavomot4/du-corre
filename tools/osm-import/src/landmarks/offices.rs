//! The offices that everybody knows from the car, along the Avenida Faria Lima and
//! the Marginal: the black one with a gap as tall as ten floors over a house of the
//! 18th century, the crystal and the grey one with round columns of steel. The plans
//! are the outlines of the map; heights and proportions are of what is published
//! about them (docs/marginal-pinheiros.md).
//!
//! `x` runs from left to right as seen from the avenue and `z` away from it.

use dc_world::Surface;

use super::masonry::{Finish, Hole, Leaf, Stone, Wall};
use super::museum::PAINT_GRAPHITE;
use super::{Model, P3};
use crate::buildings::{Body, FRONT, Kind};
use crate::dressing::Trim;
use crate::geo::{P2, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::mesh::quad;

/// Below the street, for ground that falls away.
const FOOT: f64 = -2.5;

/// Pátio Victor Malzoni: 19 floors, and 11 over a gap 43 m wide and 30 m tall.
pub(super) const GAP_TOP: f64 = 80.0;
const GAP: P2 = [49.0, 92.0];
const GAP_TALL: f64 = 30.0;

/// The tower of 125 m at the end of the avenue.
pub(super) const CRYSTAL_TOP: f64 = 125.0;

/// Plaza Centenário.
pub(super) const STEEL_TOP: f64 = 131.0;
const COLUMN_TOP: f64 = 139.0;
/// Its round columns, in `office_looks.gdshaderinc`.
const COLUMN: u8 = 113;
const STEEL_STOREY: f64 = 3.9;
const LOBBY: f64 = 8.0;

impl Model<'_> {
    /// Black glass from the ground to the roof, with the gap in the middle.
    pub(super) fn gate_of_glass(&mut self) {
        let [w, d] = self.f.size;
        let (front, back) = (1.5, d - 4.5);
        let look = self.landmark as u8;
        for x in [[1.5, GAP[0]], [GAP[1], w - 1.5]] {
            self.glass_box([x, [front, back]], [FOOT, GAP_TOP], look);
        }
        // The floors over the gap: only what the towers do not hide.
        for (z, out) in [(front, -1.0), (back, 1.0)] {
            let ends = [[GAP[0], z], [GAP[1], z]];
            self.pane(ends, [0.0, out], [GAP_TALL, GAP_TOP], look);
        }
        let dark = self.trim(Trim::Paint, PAINT_GRAPHITE);
        let lid = |y: f64, x: P2| {
            [
                [x[0], y, front],
                [x[1], y, front],
                [x[1], y, back],
                [x[0], y, back],
            ]
        };
        self.face(Surface::Trim, &lid(GAP_TALL, GAP), [0.0, -1.0, 0.0], dark);
        self.face(
            Surface::Trim,
            &lid(GAP_TOP - 0.6, [1.5, w - 1.5]),
            [0.0, 1.0, 0.0],
            self.trim(Trim::Concrete, 0),
        );
        for x in [[12.0, 36.0], [w - 36.0, w - 12.0]] {
            let grey = self.trim(Trim::Sheet, 0);
            self.cuboid(x, [GAP_TOP - 0.6, GAP_TOP + 4.0], [12.0, back - 10.0], grey);
        }
        if self.near {
            // Lines of light under the floors.
            let lamp = self.trim(Trim::Lamp, 2);
            for k in 0..6 {
                let z = front + 4.0 + 7.0 * f64::from(k);
                let x = [GAP[0] + 1.5, GAP[1] - 1.5];
                self.cuboid(x, [GAP_TALL - 0.06, GAP_TALL], [z, z + 0.12], lamp);
            }
            self.floor(GAP, [front, back], 0.06);
        }
        let middle = (GAP[0] + GAP[1]) * 0.5;
        self.colonial_house([middle, front + 22.0]);
    }

    /// Pavement that carries a car, on the level of the street.
    fn floor(&mut self, x: P2, z: P2, y: f64) {
        let stone = self.trim(Trim::Ashlar, 1);
        let sheet = [
            [x[0], y, z[0]],
            [x[1], y, z[0]],
            [x[1], y, z[1]],
            [x[0], y, z[1]],
        ];
        self.face(Surface::Trim, &sheet, [0.0, 1.0, 0.0], stone);
        let v = sheet.map(|p| self.vertex(p, [0.0, 1.0, 0.0], [0.0; 2], stone));
        for t in quad(v) {
            self.block.collide(Surface::Concrete, t);
        }
        for w in Wall::round(x, z) {
            self.oblong(w, [0.0, w.long], [FOOT, y], 0.0, stone);
        }
    }

    /// Four upright walls of glass that stop a car.
    fn glass_box(&mut self, [x, z]: [P2; 2], y: P2, look: u8) {
        let sides = [
            ([[x[0], z[0]], [x[1], z[0]]], [0.0, -1.0]),
            ([[x[1], z[0]], [x[1], z[1]]], [1.0, 0.0]),
            ([[x[1], z[1]], [x[0], z[1]]], [0.0, 1.0]),
            ([[x[0], z[1]], [x[0], z[0]]], [-1.0, 0.0]),
        ];
        for (ends, out) in sides {
            self.pane(ends, out, y, look);
        }
        for w in Wall::round(x, z) {
            self.stop(w, [y[0], y[1].min(30.0)]);
        }
    }

    /// The house of rammed earth: white, one floor, four waters of tiles and a porch
    /// between two rooms.
    fn colonial_house(&mut self, [cx, cz]: P2) {
        const HALF: P2 = [11.0, 8.0];
        const PORCH: f64 = 4.2;
        const DEEP: f64 = 3.4;
        const EAVES: f64 = 3.9;
        const OUT: f64 = 1.3;
        const RIDGE: f64 = 8.4;
        const FLOOR: f64 = 0.45;
        let (x, z) = ([cx - HALF[0], cx + HALF[0]], [cz - HALF[1], cz + HALF[1]]);
        let stones = [Stone::WhitePlaster, Stone::WhitePlaster];
        let shutter = Finish {
            leaf: Leaf::Wood,
            deep: 0.35,
            frame: 0.0,
            sill: false,
        };
        let window = |u: f64| (Hole::new(u, 0.55, [1.45, 2.95]), shutter);
        let door = |u: f64| (Hole::new(u, 0.65, [FLOOR, 2.95]), shutter);
        let rooms = [
            // Left and right of the porch, and the wall behind it.
            ([x[0], cx - PORCH], z[0], vec![window(3.4)]),
            ([cx + PORCH, x[1]], z[0], vec![window(3.4)]),
            ([cx - PORCH, cx + PORCH], z[0] + DEEP, vec![door(4.2)]),
        ];
        for (x, z, holes) in rooms {
            let w = Wall::new([x[0], z], [x[1], z]);
            self.pierced_wall(w, [0.0, w.long], [0.0, EAVES], &holes, stones);
        }
        let white = self.dressed(Stone::WhitePlaster);
        for (u, out) in [(cx - PORCH, 1.0), (cx + PORCH, -1.0)] {
            let cheek = [
                [u, 0.0, z[0]],
                [u, 0.0, z[0] + DEEP],
                [u, EAVES, z[0] + DEEP],
                [u, EAVES, z[0]],
            ];
            self.face(Surface::Trim, &cheek, [out, 0.0, 0.0], white);
        }
        for (k, w) in Wall::round(x, z).into_iter().enumerate() {
            self.stop(w, [FOOT, EAVES]);
            if k > 0 {
                let holes: Vec<_> = (0..(w.long / 5.0) as usize)
                    .map(|n| window(2.5 + 5.0 * n as f64))
                    .collect();
                self.pierced_wall(w, [0.0, w.long], [0.0, EAVES], &holes, stones);
            }
        }
        // Two posts of wood hold the roof over the porch.
        let wood = self.trim(Trim::Wood, 0);
        for u in [cx - 1.5, cx + 1.5] {
            let post = [u - 0.12, u + 0.12];
            self.cuboid(post, [0.0, EAVES], [z[0] + 0.1, z[0] + 0.34], wood);
        }
        let lamp = self.trim(Trim::Lamp, 1);
        for u in [cx - 1.5, cx + 1.5] {
            let z = z[0] + DEEP;
            self.cuboid([u - 0.1, u + 0.1], [2.5, 2.8], [z - 0.2, z], lamp);
        }
        let stone = self.dressed(Stone::Plinth);
        self.cuboid(
            [cx - PORCH, cx + PORCH],
            [0.0, FLOOR],
            [z[0], z[0] + DEEP],
            stone,
        );
        // The roof, with the ridge along the front.
        let (l, r) = (x[0] - OUT, x[1] + OUT);
        let (f, b) = (z[0] - OUT, z[1] + OUT);
        let run = (b - f) * 0.5;
        let ridge = [[l + run, RIDGE, cz], [r - run, RIDGE, cz]];
        let low = EAVES - 0.25;
        let tiles = self.trim(Trim::Clay, 0);
        let eaves = [[l, low, f], [r, low, f], [r, low, b], [l, low, b]];
        let waters: [(Vec<P3>, P3); 4] = [
            (
                vec![eaves[0], eaves[1], ridge[1], ridge[0]],
                [0.0, 1.0, -1.0],
            ),
            (vec![eaves[1], eaves[2], ridge[1]], [1.0, 1.0, 0.0]),
            (
                vec![eaves[2], eaves[3], ridge[0], ridge[1]],
                [0.0, 1.0, 1.0],
            ),
            (vec![eaves[3], eaves[0], ridge[0]], [-1.0, 1.0, 0.0]),
        ];
        for (water, toward) in waters {
            self.face(Surface::Trim, &water, toward, tiles);
        }
        self.face(Surface::Trim, &eaves, [0.0, -1.0, 0.0], wood);
    }

    /// Six corners on the ground and four at the top, so the two narrow ends fold.
    pub(super) fn crystal(&mut self) {
        const FOLD: f64 = 6.5;
        let [w, d] = self.f.size;
        let (z0, z1) = (1.0, d - 1.0);
        let middle = d * 0.5;
        let look = self.landmark as u8;
        let top = CRYSTAL_TOP;
        // Of an end: its corners below, the fold between them and the edge above.
        let ends = [
            (w - 1.0, w - 1.0 - FOLD, w - 1.0 - FOLD * 0.45, 1.0),
            (1.0, 1.0 + FOLD, 1.0 + FOLD * 0.45, -1.0),
        ];
        for (fold, corner, high, out) in ends {
            let (a, b) = ([corner, FOOT, z0], [corner, FOOT, z1]);
            let p = [fold, FOOT, middle];
            let (c, e) = ([high, top, z0], [high, top, z1]);
            self.facet(&[a, p, c], [out, 0.0, -0.4], look);
            self.facet(&[p, e, c], [out, 0.0, 0.0], look);
            self.facet(&[p, b, e], [out, 0.0, 0.4], look);
        }
        let [(_, right_low, right_high, _), (_, left_low, left_high, _)] = ends;
        for (z, out) in [(z0, -1.0), (z1, 1.0)] {
            let side = [
                [left_low, FOOT, z],
                [right_low, FOOT, z],
                [right_high, top, z],
                [left_high, top, z],
            ];
            self.facet(&side, [0.0, 0.0, out], look);
        }
        for w in Wall::round([left_low, right_low], [z0, z1]) {
            self.stop(w, [FOOT, 30.0]);
        }
        // Behind the edge of glass, the roof and its machines.
        let roof = [
            [left_high, z0],
            [right_high, z0],
            [right_high, z1],
            [left_high, z1],
        ]
        .map(|p| [p[0], top - 2.5, p[1]]);
        let concrete = self.trim(Trim::Concrete, 0);
        self.face(Surface::Trim, &roof, [0.0, 1.0, 0.0], concrete);
        let grey = self.trim(Trim::Sheet, 0);
        self.cuboid(
            [w * 0.3, w * 0.7],
            [top - 2.5, top - 0.5],
            [d * 0.3, d * 0.7],
            grey,
        );
    }

    /// A flat piece of glass that may lean, `UV.y` the height above the street.
    fn facet(&mut self, points: &[P3], toward: P3, look: u8) {
        let (a, b, c) = (points[0], points[1], points[2]);
        let edge = |p: P3, q: P3| [0, 1, 2].map(|k| q[k] - p[k]);
        let n = super::unit3(super::cross3(edge(a, b), edge(a, c)));
        let turned = n[0] * toward[0] + n[1] * toward[1] + n[2] * toward[2] < 0.0;
        let n = if turned { n.map(|v| -v) } else { n };
        let along = unit([n[2], -n[0]]);
        let color = [look, Kind::Landmark as u8 | FRONT, 250, 32];
        let v: Vec<_> = points
            .iter()
            .map(|p| self.vertex(*p, n, [dot([p[0], p[2]], along), p[1]], color))
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(Surface::Facade, [v[0], v[k], v[k + 1]]);
        }
    }

    /// Panels of grey aluminium between bands of black glass that stand out floor by
    /// floor, and a round column in the middle of both long sides, up to a ring for
    /// helicopters.
    pub(super) fn steel_tower(&mut self, body: &Body) {
        let [w, d] = self.f.size;
        let look = self.landmark as u8;
        let panel = self.trim(Trim::Metal, 0);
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
                let mut out = mul(right(unit(sub(ends[1], ends[0]))), -1.0);
                if cross(self.f.x, self.f.z) < 0.0 {
                    out = mul(out, -1.0);
                }
                let middle = lerp(ends[0], ends[1], 0.5);
                let round = (middle[0] - w * 0.5).abs() < w * 0.12
                    && (middle[1] - d * 0.5).abs() > d * 0.27;
                let (what, top) = if round {
                    (COLUMN, COLUMN_TOP - 3.0)
                } else {
                    (look, STEEL_TOP)
                };
                self.pane(ends, out, [FOOT, top], what);
                if self.near && !round && long > 1.5 {
                    self.steel_bands(ends, out, panel);
                }
            }
        }
        for z in [d * 0.22, d * 0.78] {
            let c = [w * 0.5, z];
            self.column(c, d * 0.2, [STEEL_TOP - 1.0, COLUMN_TOP], panel);
        }
        let concrete = self.trim(Trim::Concrete, 0);
        body.slab(self.f.y + STEEL_TOP - 0.8, 1.0, concrete, &mut |t| {
            self.block.draw(Surface::Trim, t);
        });
        let (x, z) = ([w * 0.33, w * 0.67], [d * 0.15, d * 0.85]);
        self.cuboid(x, [STEEL_TOP - 0.8, COLUMN_TOP - 1.0], z, panel);
        self.helipad([w * 0.5, d * 0.5], COLUMN_TOP + 0.4, d * 0.36);
    }

    /// The sills that stand out under the glass of each floor.
    fn steel_bands(&mut self, ends: [P2; 2], out: P2, color: [u8; 4]) {
        let (a, b) = if cross(sub(ends[1], ends[0]), out) < 0.0 {
            (ends[0], ends[1])
        } else {
            (ends[1], ends[0])
        };
        let w = Wall::new(a, b);
        // Whichever way the ends run, the wall must look out.
        let w = if dot(w.out(), out) < 0.0 {
            Wall::new(b, a)
        } else {
            w
        };
        let floors = ((STEEL_TOP - LOBBY) / STEEL_STOREY) as usize;
        for k in 0..floors {
            let y = LOBBY + STEEL_STOREY * k as f64;
            self.lump(w, [0.0, w.long], [y - 0.25, y + 1.05], [0.0, 0.45], color);
        }
    }

    /// Where helicopters land.
    fn helipad(&mut self, c: P2, y: f64, half: f64) {
        let grey = self.trim(Trim::Concrete, 0);
        let (x, z) = ([c[0] - half, c[0] + half], [c[1] - half, c[1] + half]);
        self.cuboid(x, [y - 0.4, y], z, grey);
        let color = self.trim(Trim::Helipad, 0);
        let v = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|uv: P2| {
            let p = [c[0] + half * uv[0], y + 0.02, c[1] + half * uv[1]];
            self.vertex(p, [0.0, 1.0, 0.0], uv, color)
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }
}
