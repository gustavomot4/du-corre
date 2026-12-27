//! The garden of Praça Ramos de Azevedo below the theatre: the wall of rough stone
//! with its balustrade, the terrace of the monument to Carlos Gomes, the two
//! flights of steps and the pool with the horses, of 1922.
//!
//! In a frame of its own: x along the wall, z away from the street into the garden
//! and y up from the pavement above, metres. Plan from the map, the rest from
//! photographs that were only looked at. Sources in docs/mapa.md.

use dc_world::Surface;

use super::walls::Place;
use super::{Frame, Model, P3};
use crate::dressing::Trim;
use crate::geo::{P2, add, dist, dot, lerp, mul, sub, unit};
use crate::ground::KERB_M;
use crate::mesh::quad;
use crate::old_town::{RAMOS_FLOOR, RAMOS_PAVED_M, RAMOS_WALK_M, RAMOS_WALL};
use crate::terrain::Terrain;

/// `detail` of `Trim::Ashlar`, shared with the theatre.
const SAND: u8 = 0;
const STEP: u8 = 1;
const BRONZE: u8 = 7;
const ROUGH: u8 = 13;
const MARBLE: u8 = 14;
const GREY: u8 = 15;

/// The middle of the monument along the wall.
const AXIS: f64 = 63.2;
/// Half of the terrace, where the steps begin, and how long each flight is.
const TERRACE: f64 = 6.8;
const FLIGHT: f64 = 11.5;
/// The steps lie between these, away from the street.
const STEPS: P2 = [2.9, 5.5];
const RAIL: f64 = 0.95;
/// The rim of the pool, half way from one end to the other and back along the wall.
const POOL: [P2; 13] = [
    [1789.3, -1729.0],
    [1790.0, -1727.1],
    [1793.2, -1726.2],
    [1798.8, -1727.0],
    [1803.7, -1730.5],
    [1806.7, -1734.3],
    [1808.7, -1737.6],
    [1809.5, -1740.8],
    [1809.9, -1744.0],
    [1809.0, -1747.1],
    [1807.8, -1750.2],
    [1806.3, -1752.2],
    [1805.2, -1751.9],
];

fn frame(terrain: &Terrain) -> Frame {
    let [corner, end] = RAMOS_WALL;
    let x = unit(sub(end, corner));
    let mut f = Frame {
        corner,
        x,
        z: [x[1], -x[0]],
        size: [dist(corner, end), 40.0],
        y: 0.0,
    };
    f.y = level(&f, terrain, AXIS);
    f
}

/// World height of the pavement above the wall, right before the ground is cut: a
/// hair higher than it, so that neither shows through the other.
fn level(f: &Frame, terrain: &Terrain, x: f64) -> f64 {
    terrain.height(f.plan(x, RAMOS_PAVED_M)) + KERB_M + 0.006
}

impl Model<'_> {
    pub(super) fn ramos_garden(&mut self, terrain: &Terrain) {
        self.f = frame(terrain);
        let floor = RAMOS_FLOOR + KERB_M - self.f.y;
        let up = |m: &Self, x: f64| level(&m.f, terrain, x) - m.f.y;
        let long = self.f.size[0];
        let (left, right) = (AXIS - TERRACE, AXIS + TERRACE);
        // The pavement above goes on up to the wall.
        let stops: Vec<f64> = (0..=24)
            .map(|k| long * f64::from(k) / 24.0)
            .chain([left - FLIGHT, left, right, right + FLIGHT])
            .collect();
        let mut stops = stops;
        stops.sort_by(f64::total_cmp);
        let by_steps = |x: f64| x > left - FLIGHT && x < right + FLIGHT;
        for w in stops.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b - a < 0.05 {
                continue;
            }
            let [ya, yb] = [a, b].map(|x| up(self, x));
            let edge = if by_steps(f64::midpoint(a, b)) {
                STEPS[0]
            } else {
                RAMOS_WALK_M
            };
            self.paving(&[
                [a, ya, RAMOS_PAVED_M],
                [b, yb, RAMOS_PAVED_M],
                [b, yb, edge],
                [a, ya, edge],
            ]);
            self.retaining([a, edge], [b, edge], floor, [ya, yb], true);
        }
        // Both ends of the paving.
        for (x, way) in [(0.0, -1.0), (long, 1.0)] {
            let y = up(self, x);
            let (from, to) = ([x, RAMOS_PAVED_M], [x, RAMOS_WALK_M]);
            if way < 0.0 {
                self.retaining(to, from, floor, [y; 2], false);
            } else {
                self.retaining(from, to, floor, [y; 2], false);
            }
        }
        self.terrace(floor);
        for way in [-1.0, 1.0] {
            self.garden_stairs(way, floor);
        }
        if self.near {
            self.pool(floor);
            self.glory(floor);
        }
        self.composer();
        if self.near {
            self.crowd(floor);
        }
    }

    /// Flagstones, which also hold who drives over them.
    fn paving(&mut self, corners: &[P3; 4]) {
        let v = corners.map(|p| {
            let at = self.f.plan(p[0], p[2]);
            self.vertex(p, [0.0, 1.0, 0.0], at, [0, 8, 0, 0])
        });
        for t in quad(v) {
            if self.near {
                self.block.both(Surface::Sidewalk, Surface::Sidewalk, t);
            } else {
                self.block.draw(Surface::Sidewalk, t);
            }
        }
    }

    /// Rough stone from the garden up to a course of dressed stone, with its
    /// balustrade. It is solid up to the rail.
    fn retaining(&mut self, a: P2, b: P2, floor: f64, top: P2, rail: bool) {
        // From left to right as seen from the garden, which is where it looks.
        let (p, long) = Place::between(b, a);
        let top = [top[1], top[0]];
        self.of(ROUGH);
        let stone = self.stone();
        let face = [
            p.at(0.0, floor - 1.2, 0.0),
            p.at(long, floor - 1.2, 0.0),
            p.at(long, top[1] - 0.45, 0.0),
            p.at(0.0, top[0] - 0.45, 0.0),
        ];
        self.face(Surface::Trim, &face, p.out(), stone);
        self.of(SAND);
        let sand = self.stone();
        for (out, y) in [(0.14, [-0.45, 0.04]), (0.24, [-0.12, 0.04])] {
            let at = |u: f64, o: f64, h: f64, k: usize| p.at(u, top[k] + h, o);
            let front = [
                at(0.0, out, y[0], 0),
                at(long, out, y[0], 1),
                at(long, out, y[1], 1),
                at(0.0, out, y[1], 0),
            ];
            self.face(Surface::Trim, &front, p.out(), sand);
            let lid = [
                at(0.0, out, y[1], 0),
                at(long, out, y[1], 1),
                at(long, -0.24, y[1], 1),
                at(0.0, -0.24, y[1], 0),
            ];
            self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], sand);
        }
        if rail {
            self.railing([a, b], [top[1], top[0]]);
        }
        let solid = [
            p.at(0.0, floor - 1.2, 0.0),
            p.at(long, floor - 1.2, 0.0),
            p.at(long, top[1] + RAIL, 0.0),
            p.at(0.0, top[0] + RAIL, 0.0),
        ];
        self.barrier(&solid);
    }

    /// Nothing drives through this, from either side.
    fn barrier(&mut self, corners: &[P3; 4]) {
        if !self.near {
            return;
        }
        let v = corners.map(|c| self.vertex(c, [0.0, 0.0, 1.0], [0.0; 2], [0; 4]));
        for t in quad(v) {
            self.block.collide(Surface::Concrete, t);
        }
    }

    /// Balusters under a rail of stone between two posts.
    fn railing(&mut self, [a, b]: [P2; 2], [ya, yb]: P2) {
        let (p, long) = Place::between(a, b);
        if !self.near {
            return;
        }
        let color = crate::dressing::paint(
            self.landmark as u8,
            Trim::Metal,
            super::BALUSTERS,
            crate::buildings::Kind::Landmark,
        );
        let v = [
            (0.0, ya, 0.0),
            (long, yb, 0.0),
            (long, yb, RAIL),
            (0.0, ya, RAIL),
        ]
        .map(|(u, y, h)| self.vertex(p.at(u, y + h, 0.0), p.out(), [u, h], color));
        for t in quad(v) {
            self.block.draw(Surface::Bars, t);
        }
        self.of(SAND);
        let stone = self.stone();
        for (side, toward) in [(0.13, 1.0), (-0.13, -1.0)] {
            let face = [
                p.at(0.0, ya + RAIL - 0.14, side),
                p.at(long, yb + RAIL - 0.14, side),
                p.at(long, yb + RAIL, side),
                p.at(0.0, ya + RAIL, side),
            ];
            self.face(Surface::Trim, &face, p.out().map(|v| v * toward), stone);
        }
        let lid = [
            p.at(0.0, ya + RAIL, 0.13),
            p.at(long, yb + RAIL, 0.13),
            p.at(long, yb + RAIL, -0.13),
            p.at(0.0, ya + RAIL, -0.13),
        ];
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], stone);
        self.post(a, [ya, ya + RAIL + 0.1]);
    }

    fn post(&mut self, c: P2, [low, high]: P2) {
        self.of(SAND);
        let stone = self.stone();
        let r = 0.24;
        self.cuboid(
            [c[0] - r, c[0] + r],
            [low, high],
            [c[1] - r, c[1] + r],
            stone,
        );
    }

    /// The round terrace the monument stands on.
    fn terrace(&mut self, floor: f64) {
        let rim: Vec<P2> = [
            (-1.0, STEPS[0]),
            (-1.0, STEPS[1]),
            (-0.82, 6.7),
            (-0.45, 7.5),
            (0.0, 7.75),
            (0.45, 7.5),
            (0.82, 6.7),
            (1.0, STEPS[1]),
            (1.0, STEPS[0]),
        ]
        .into_iter()
        .map(|(x, z)| [AXIS + TERRACE * x, z])
        .collect();
        for w in rim.windows(2) {
            // The steps leave through its two sides.
            let open = (w[0][0] - w[1][0]).abs() < 0.01;
            if !open {
                self.retaining(w[0], w[1], floor, [0.0; 2], true);
            }
            let to = |p: P2, y: f64| [p[0], y, p[1]];
            let middle = [AXIS, 0.01, STEPS[0]];
            let v = [middle, to(w[0], 0.01), to(w[1], 0.01), to(w[1], 0.01)];
            self.paving(&v);
        }
        self.post(rim[1], [0.0, RAIL + 0.1]);
        self.post(rim[7], [0.0, RAIL + 0.1]);
        // The small door of the pump house.
        if self.near {
            let (p, long) = Place::between(rim[5], rim[3]);
            self.of(SAND);
            let m = long / 2.0;
            self.block_on(p, [m - 0.75, m + 0.75], [floor, floor + 1.9], [-0.3, 0.38]);
            let dark = self.trim(Trim::Metal, 0);
            self.cuboid(
                [AXIS - 0.45, AXIS + 0.45],
                [floor, floor + 1.55],
                [7.8, 7.96],
                dark,
            );
        }
    }

    /// Steps that go down along the wall from one side of the terrace.
    fn garden_stairs(&mut self, way: f64, floor: f64) {
        let count = if self.near { 18 } else { 4 };
        let x = |k: f64| AXIS + way * (TERRACE + FLIGHT * k / f64::from(count));
        self.of(STEP);
        let stone = self.stone();
        for k in 0..count {
            let k = f64::from(k);
            let y = floor * (k + 1.0) / f64::from(count);
            let (a, b) = (x(k), x(k + 1.0));
            self.cuboid([a.min(b), a.max(b)], [floor - 0.5, y], STEPS, stone);
        }
        let (a, b) = (x(0.0), x(f64::from(count)));
        self.railing([[a, STEPS[1]], [b, STEPS[1]]], [0.0, floor + 0.1]);
        // The wall below that rail.
        self.of(SAND);
        let stone = self.stone();
        let side = [
            [a, floor - 0.5, STEPS[1] + 0.13],
            [b, floor - 0.5, STEPS[1] + 0.13],
            [b, floor + 0.1, STEPS[1] + 0.13],
            [a, 0.0, STEPS[1] + 0.13],
        ];
        self.face(Surface::Trim, &side, [0.0, 0.0, 1.0], stone);
        self.barrier(&[
            [a, floor - 0.5, STEPS[1]],
            [b, floor - 0.5, STEPS[1]],
            [b, floor + RAIL, STEPS[1]],
            [a, RAIL, STEPS[1]],
        ]);
        self.post([b, STEPS[1]], [floor - 0.4, floor + RAIL + 0.35]);
    }

    /// Where a point of the map is in this frame.
    pub(super) fn local(&self, p: P2) -> P2 {
        let d = sub(p, self.f.corner);
        [dot(d, self.f.x), dot(d, self.f.z)]
    }

    /// The stone rim of the water, and rocks at the foot of the terrace.
    fn pool(&mut self, floor: f64) {
        let rim = POOL.map(|p| self.local(p));
        self.of(GREY);
        for w in rim.windows(2) {
            let (p, long) = Place::between(w[1], w[0]);
            for (y, out) in [([-0.4, 0.5], [-0.22, 0.2]), ([0.38, 0.62], [-0.3, 0.32])] {
                self.block_on(p, [0.0, long], y.map(|v| v + floor), out);
            }
            self.barrier(&[
                p.at(0.0, floor - 0.4, 0.0),
                p.at(long, floor - 0.4, 0.0),
                p.at(long, floor + 0.6, 0.0),
                p.at(0.0, floor + 0.6, 0.0),
            ]);
        }
        self.of(ROUGH);
        let stone = self.stone();
        for (x, z, r) in [
            (-7.6, 7.3, 0.95),
            (-6.2, 8.4, 0.7),
            (-4.4, 9.2, 1.0),
            (4.6, 9.1, 0.9),
            (6.3, 8.2, 1.05),
            (7.9, 7.2, 0.75),
            (-9.4, 6.9, 0.6),
            (9.6, 6.8, 0.65),
        ] {
            let shape = [
                [r * 1.05, floor - 0.3],
                [r * 1.1, floor + r * 0.2],
                [r * 0.8, floor + r * 0.62],
                [r * 0.25, floor + r * 0.8],
                [0.02, floor + r * 0.78],
            ];
            self.lathe([AXIS + x, z], &shape, 6, stone);
        }
    }

    /// Draws with the front of a figure towards `way`, standing at the origin.
    fn turned(&mut self, c: P2, way: P2, draw: impl FnOnce(&mut Self)) {
        let old = self.f;
        let way = unit(way);
        // `z` goes away from who looks at the front.
        let z = mul(way, -1.0);
        let x = crate::geo::right(z);
        let turn = |v: P2| add(mul(old.x, v[0]), mul(old.z, v[1]));
        self.f = Frame {
            corner: old.plan(c[0], c[1]),
            x: turn(x),
            z: turn(z),
            ..old
        };
        draw(self);
        self.f = old;
    }

    /// Glory on her car drawn by three sea horses, in the water before the terrace.
    fn glory(&mut self, floor: f64) {
        self.of(BRONZE);
        for (x, z, way) in [
            (-2.6, 11.2, [-0.45, 1.0]),
            (0.0, 12.1, [0.0, 1.0]),
            (2.6, 11.2, [0.45, 1.0]),
        ] {
            self.turned([AXIS + x, z], way, |m| m.horse(floor + 0.35, 1.0));
        }
        let bronze = self.stone();
        // The shell of the car, and her above it with open wings.
        let shell = [
            [1.7, floor - 0.2],
            [1.9, floor + 0.7],
            [1.3, floor + 1.5],
            [0.7, floor + 2.0],
            [0.3, floor + 2.3],
        ];
        self.lathe([AXIS, 9.0], &shell, 10, bronze);
        self.turned([AXIS, 9.1], [0.0, 1.0], |m| {
            m.of(BRONZE);
            let y = floor + 2.1;
            m.muse(
                [0.0, 0.0],
                y,
                2.5,
                [0.0, -1.0],
                [[-0.32, 1.12, 0.1], [0.3, 0.95, 0.16]],
            );
            for way in [-1.0, 1.0] {
                let feather = [
                    [way * 0.12, y + 1.75, 0.2],
                    [way * 0.95, y + 3.0, 0.45],
                    [way * 1.25, y + 2.35, 0.5],
                    [way * 0.55, y + 1.1, 0.3],
                ];
                let bronze = m.stone();
                for toward in [-1.0, 1.0] {
                    m.face(Surface::Trim, &feather, [0.0, 0.0, toward], bronze);
                }
            }
        });
    }

    /// A horse that rears out of the water, its chest towards -z.
    fn horse(&mut self, y: f64, big: f64) {
        let bronze = self.stone();
        let at = |x: f64, h: f64, z: f64| [x * big, y + h * big, z * big];
        let r = |a: f64, b: f64| [a * big, b * big];
        // The body, thick at the chest, the neck and the long head.
        self.limb(
            at(0.0, 0.35, 1.5),
            at(0.0, 1.15, 0.0),
            r(0.42, 0.46),
            8,
            bronze,
        );
        self.limb(
            at(0.0, 1.15, 0.0),
            at(0.0, 1.55, -0.32),
            r(0.46, 0.30),
            8,
            bronze,
        );
        self.limb(
            at(0.0, 1.45, -0.2),
            at(0.0, 2.25, -0.62),
            r(0.31, 0.17),
            7,
            bronze,
        );
        self.limb(
            at(0.0, 2.3, -0.52),
            at(0.0, 1.95, -1.12),
            r(0.17, 0.09),
            6,
            bronze,
        );
        for way in [-1.0, 1.0] {
            self.limb(
                at(way * 0.08, 2.3, -0.5),
                at(way * 0.1, 2.52, -0.5),
                r(0.05, 0.015),
                4,
                bronze,
            );
            // Fore legs that beat the air, and what is left of the hind ones.
            let knee = at(way * 0.26, 1.2 + 0.12 * way, -0.85);
            self.limb(at(way * 0.22, 1.25, -0.2), knee, r(0.15, 0.09), 6, bronze);
            self.limb(
                knee,
                at(way * 0.27, 0.66 + 0.2 * way, -1.05),
                r(0.08, 0.05),
                5,
                bronze,
            );
            self.limb(
                at(way * 0.24, 0.45, 1.3),
                at(way * 0.3, -0.3, 0.9),
                r(0.22, 0.1),
                6,
                bronze,
            );
        }
        // The mane, and the tail curled over the water.
        for k in 0..4 {
            let k = f64::from(k);
            self.limb(
                at(0.0, 1.62 + 0.2 * k, -0.06 - 0.11 * k),
                at(0.05, 1.5 + 0.2 * k, 0.22 - 0.1 * k),
                r(0.10, 0.02),
                4,
                bronze,
            );
        }
        self.limb(
            at(0.0, 0.4, 1.5),
            at(0.0, 0.9, 2.1),
            r(0.16, 0.1),
            5,
            bronze,
        );
        self.limb(
            at(0.0, 0.9, 2.1),
            at(0.0, 1.3, 1.8),
            r(0.1, 0.03),
            5,
            bronze,
        );
    }

    /// Carlos Gomes in his chair, over the pedestal in steps, with two mourners of
    /// marble at his feet.
    fn composer(&mut self) {
        let z = 3.6;
        self.of(GREY);
        let stone = self.stone();
        let boxes: &[(f64, P2)] = if self.near {
            &[
                (2.3, [-0.2, 0.35]),
                (1.95, [0.35, 0.7]),
                (1.55, [0.7, 2.0]),
                (1.68, [2.0, 2.2]),
                (1.3, [2.2, 3.45]),
                (1.45, [3.45, 3.7]),
            ]
        } else {
            &[(1.9, [-0.2, 1.4]), (1.4, [1.4, 3.7])]
        };
        for (r, y) in boxes {
            self.cuboid(
                [AXIS - r, AXIS + r],
                *y,
                [z - r * 0.92, z + r * 0.92],
                stone,
            );
        }
        self.of(BRONZE);
        let bronze = self.stone();
        if !self.near {
            self.lathe([AXIS, z], &[[0.9, 3.7], [0.75, 5.0], [0.1, 6.3]], 4, bronze);
            return;
        }
        // The chair is a block with a back.
        self.cuboid(
            [AXIS - 0.75, AXIS + 0.75],
            [3.7, 4.55],
            [z - 0.95, z + 0.25],
            bronze,
        );
        self.cuboid(
            [AXIS - 0.75, AXIS + 0.75],
            [4.55, 5.1],
            [z - 0.95, z - 0.7],
            bronze,
        );
        // `seated` looks along x.
        self.turned([AXIS, z - 0.35], [-1.0, 0.0], |m| {
            m.of(BRONZE);
            m.seated([0.0, 0.0], 3.85, 2.55, 1.0);
        });
        for way in [-1.0, 1.0] {
            self.of(GREY);
            let stone = self.stone();
            let x = AXIS + way * 3.35;
            self.cuboid([x - 0.8, x + 0.8], [-0.2, 0.3], [z - 0.85, z + 0.85], stone);
            self.cuboid([x - 0.65, x + 0.65], [0.3, 1.5], [z - 0.7, z + 0.7], stone);
            self.of(MARBLE);
            self.turned([x, z], [-1.0, way * 0.6], |m| {
                m.seated([0.0, 0.0], 1.55, 1.75, 1.0)
            });
        }
        // The two great lamps of iron at the ends of the terrace.
        for way in [-1.0, 1.0] {
            let c = [AXIS + way * (TERRACE + 0.05), STEPS[1] - 0.1];
            self.candelabrum(c, 0.75);
        }
    }

    /// Characters of his operas, of bronze, by the steps and among the trees.
    fn crowd(&mut self, floor: f64) {
        let foot = |way: f64| [AXIS + way * (TERRACE + FLIGHT + 1.3), 6.6];
        let places = [
            (foot(-1.0), [-0.3, 1.0], 0.75, false),
            (foot(1.0), [0.3, 1.0], 0.75, false),
            ([AXIS - 15.5, 15.5], [-0.4, 1.0], 1.35, false),
            ([AXIS + 16.0, 15.0], [0.5, 1.0], 1.35, true),
            ([AXIS - 27.0, 9.5], [0.0, 1.0], 1.35, true),
            ([AXIS + 27.0, 9.5], [0.0, 1.0], 1.35, false),
        ];
        for (k, (c, way, tall, sits)) in places.into_iter().enumerate() {
            self.of(GREY);
            let stone = self.stone();
            let y = floor + tall;
            self.cuboid(
                [c[0] - 0.95, c[0] + 0.95],
                [floor - 0.5, floor + 0.25],
                [c[1] - 0.95, c[1] + 0.95],
                stone,
            );
            self.cuboid(
                [c[0] - 0.7, c[0] + 0.7],
                [floor + 0.25, y],
                [c[1] - 0.7, c[1] + 0.7],
                stone,
            );
            let lift = 0.03 * k as f64;
            self.turned(c, way, |m| {
                m.of(BRONZE);
                if sits {
                    m.turned([0.0, 0.0], [1.0, 0.0], |m| {
                        m.seated([0.0, 0.0], y, 2.0, 1.0)
                    });
                } else {
                    m.muse(
                        [0.0, 0.0],
                        y,
                        2.15,
                        [0.0, -1.0],
                        [[-0.2, 0.62 + lift, 0.2], [0.16, 0.8 - lift, 0.16]],
                    );
                }
            });
            let ends = [
                lerp(c, [c[0] - 1.0, c[1]], 0.95),
                lerp(c, [c[0] + 1.0, c[1]], 0.95),
            ];
            self.barrier(&[
                [ends[0][0], floor - 0.5, c[1]],
                [ends[1][0], floor - 0.5, c[1]],
                [ends[1][0], y + 1.0, c[1]],
                [ends[0][0], y + 1.0, c[1]],
            ]);
        }
    }
}
