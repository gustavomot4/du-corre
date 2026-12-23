//! The famous buildings of the avenue, by their place in the map: what the
//! survey does not say about them. Streets, parks and stations keep their real
//! names; every company on a sign is invented (docs/mapa.md).
//!
//! Each one is built in a frame of its own: x to the right as seen from the
//! avenue, y up from its sidewalk, z away from the avenue.

use dc_world::{Shops, Surface};

use crate::buildings::{Body, CONCRETE, FRONT, Kind, Side};
use crate::dressing::{self, Shelf, Trim};
use crate::geo::{P2, add, dist, dot, inside, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::poly;
use crate::streets::Network;

/// The number is what `landmark_looks.gdshaderinc` goes by: change both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Landmark {
    /// Conjunto Nacional: shops round the whole block, a terrace over them...
    Podium = 0,
    /// ...and the long tower behind it, with the clock on top.
    Slab = 1,
    /// The bank at the corner of the Rua Augusta, all in copper fins.
    Bank = 2,
    /// The dark one that gets narrower to the top and plays with lights.
    Pyramid = 3,
    /// Concrete ribs, a flight of steps and the tallest mast.
    Broadcaster = 4,
    Treasury = 5,
    MilkGlass = 6,
    GlassTower = 7,
    /// Residência Joaquim Franco de Melo, 1905, never restored.
    OldMansion = 8,
    /// Casa das Rosas.
    RoseHouse = 9,
    /// The white mansion that sells sandwiches.
    Diner = 10,
    Church = 11,
    /// What the pyramid stands on.
    PyramidFoot = 12,
    /// From `kiosks`, not from the map.
    Newsstand = 13,
    MetroStairs = 14,
}

const PLACES: [(i64, Landmark); 13] = [
    (258_418_502, Landmark::Podium),
    (1_218_038_200, Landmark::Slab),
    (300_541_049, Landmark::Bank),
    (407_403_382, Landmark::Pyramid),
    (1_460_250_380, Landmark::Broadcaster),
    (115_800_685, Landmark::Treasury),
    (315_938_639, Landmark::MilkGlass),
    (301_601_821, Landmark::GlassTower),
    (406_888_708, Landmark::OldMansion),
    (301_601_819, Landmark::RoseHouse),
    (406_706_669, Landmark::Diner),
    (316_590_804, Landmark::Church),
    (407_381_485, Landmark::PyramidFoot),
];

/// Outlines drawn twice, and pieces of what is modelled here.
const REPEATED: [i64; 4] = [1_041_613_184, 115_800_661, 407_381_494, 407_381_509];

pub fn is_repeated(id: i64) -> bool {
    REPEATED.contains(&id)
}

const AVENUE: &str = "Avenida Paulista";
/// Names of shops.toml that have one place of their own.
const SIGN_BROADCASTER: &str = "RÁDIO E TV GAROA";
const SIGN_METRO: &str = "METRÔ";
const SIGN_NEWS: &str = "BANCA NOTÍCIA VELHA";
/// Brands of shops.toml.
const BRAND_BANK: &str = "eu-juro";
const BRAND_DINER: &str = "big-benga";
/// Colours of a sign, in trim.gdshader.
const YELLOW_ON_RED: u8 = 1;
const WHITE_ON_NAVY: u8 = 2;
const WHITE_ON_BLUE: u8 = 3;
/// Styles of bars.gdshader.
const BALUSTERS: u8 = 4;
const LATTICE: u8 = 5;
/// Colours of a lamp.
const RED_LAMP: u8 = 0;

impl Landmark {
    pub fn of(id: i64) -> Option<Self> {
        PLACES.iter().find(|(i, _)| *i == id).map(|(_, l)| *l)
    }

    pub fn is_mansion(self) -> bool {
        matches!(self, Self::OldMansion | Self::RoseHouse | Self::Diner)
    }

    /// Of the walls, where the survey has it wrong or has none.
    pub fn height(self) -> Option<f64> {
        match self {
            Self::Podium => Some(11.0),
            Self::Slab => Some(88.0),
            Self::Pyramid => Some(99.5),
            Self::OldMansion => Some(6.6),
            Self::RoseHouse => Some(9.0),
            Self::Diner => Some(8.7),
            Self::Church => Some(11.5),
            Self::PyramidFoot => Some(6.4),
            Self::Newsstand => Some(2.6),
            Self::MetroStairs => Some(1.05),
            _ => None,
        }
    }

    /// Width aimed at for a bay, metres.
    pub fn bay(self) -> f64 {
        match self {
            Self::Slab => 3.3,
            Self::Bank => 0.95,
            Self::Broadcaster => 2.4,
            Self::Treasury => 3.0,
            Self::MilkGlass => 1.2,
            Self::GlassTower => 1.25,
            Self::Church => 3.4,
            _ => 2.9,
        }
    }

    pub fn parapet(self) -> f64 {
        match self {
            Self::Podium | Self::Broadcaster | Self::Treasury => 1.0,
            _ => 0.0,
        }
    }

    /// Whether the outline of the map stands as walls.
    pub fn is_walled(self) -> bool {
        self != Self::Pyramid && !self.is_kiosk()
    }

    /// Small, and on the sidewalk.
    pub fn is_kiosk(self) -> bool {
        matches!(self, Self::Newsstand | Self::MetroStairs)
    }

    pub fn has_shops(self) -> bool {
        self == Self::Podium
    }
}

/// Where a landmark stands, as seen from the avenue.
#[derive(Debug, Clone, Copy)]
struct Frame {
    corner: P2,
    x: P2,
    z: P2,
    /// Width and depth of the box round the outline.
    size: P2,
    y: f64,
}

impl Frame {
    fn new(landmark: Landmark, body: &Body, net: &Network) -> Self {
        let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
        let avenue = net
            .edges
            .iter()
            .filter(|e| landmark.is_kiosk() || e.name == AVENUE)
            .map(|e| {
                let (s, d) = e.nearest(middle);
                (d, e.at(s).0)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let along = body.longest_side();
        let toward = avenue.map_or(along, |(_, p)| unit(sub(p, middle)));
        // The side of the outline that looks at the avenue most squarely.
        let out = [
            along,
            mul(along, -1.0),
            right(along),
            mul(right(along), -1.0),
        ]
        .into_iter()
        .max_by(|a, b| dot(*a, toward).total_cmp(&dot(*b, toward)))
        .unwrap_or(along);
        let z = mul(out, -1.0);
        let x = right(z);
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &body.rings[0] {
            for (k, axis) in [x, z].into_iter().enumerate() {
                low[k] = low[k].min(dot(*p, axis));
                high[k] = high[k].max(dot(*p, axis));
            }
        }
        Self {
            corner: add(mul(x, low[0]), mul(z, low[1])),
            x,
            z,
            size: [high[0] - low[0], high[1] - low[1]],
            y: body.street,
        }
    }

    fn plan(&self, x: f64, z: f64) -> P2 {
        add(self.corner, add(mul(self.x, x), mul(self.z, z)))
    }

    /// From left to right, what the outline has right behind its front.
    fn face(&self, body: &Body) -> P2 {
        let steps = (self.size[0] / 0.25) as usize;
        let mut hits = (0..steps)
            .map(|k| (k as f64 + 0.5) * 0.25)
            .filter(|x| inside(self.plan(*x, 1.5), &body.rings));
        let first = hits.next().unwrap_or(0.0);
        [
            first - 0.12,
            hits.next_back().unwrap_or(self.size[0]) + 0.12,
        ]
    }

    /// The largest upright rectangle that fits in the outline.
    fn room(&self, body: &Body) -> ([f64; 2], [f64; 2]) {
        const STEP: f64 = 0.5;
        let count = |k: usize| (self.size[k] / STEP).ceil() as usize;
        let (across, deep) = (count(0), count(1));
        let mut free = vec![0usize; across];
        let mut best = (0, ([0.0, 1.0], [0.0, 1.0]));
        for j in 0..deep {
            for (i, run) in free.iter_mut().enumerate() {
                let p = self.plan((i as f64 + 0.5) * STEP, (j as f64 + 0.5) * STEP);
                *run = if inside(p, &body.rings) { *run + 1 } else { 0 };
            }
            for i in 0..across {
                let mut lowest = usize::MAX;
                for (k, run) in free.iter().enumerate().skip(i) {
                    lowest = lowest.min(*run);
                    let area = lowest * (k - i + 1);
                    if area > best.0 {
                        let at = |n: usize| n as f64 * STEP;
                        best = (area, ([at(i), at(k + 1)], [at(j + 1 - lowest), at(j + 1)]));
                    }
                }
            }
        }
        best.1
    }
}

type P3 = [f64; 3];

fn minus(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit3(a: P3) -> P3 {
    let l = dot3(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}

/// Draws in the frame of one landmark.
struct Model<'a> {
    f: Frame,
    landmark: Landmark,
    shops: &'a Shops,
    /// Close to the camera; otherwise only what shapes the skyline.
    near: bool,
    block: &'a mut BlockBuilder,
}

impl Model<'_> {
    fn trim(&self, trim: Trim, detail: u8) -> [u8; 4] {
        dressing::paint(self.landmark as u8, trim, detail, Kind::Landmark)
    }

    fn vertex(&self, p: P3, n: P3, uv: P2, color: [u8; 4]) -> Vertex {
        let at = self.f.plan(p[0], p[2]);
        let way = add(mul(self.f.x, n[0]), mul(self.f.z, n[2]));
        Vertex {
            at: [at[0], self.f.y + p[1], at[1]],
            normal: [way[0], n[1], way[1]],
            uv,
            color,
        }
    }

    /// A flat face with its corners in order. `toward` tells which side is out.
    /// UV in metres: along it, and up.
    fn face(&mut self, surface: Surface, points: &[P3], toward: P3, color: [u8; 4]) {
        let n = unit3(cross3(
            minus(points[1], points[0]),
            minus(points[2], points[0]),
        ));
        let n = if dot3(n, toward) < 0.0 {
            n.map(|v| -v)
        } else {
            n
        };
        let flat = n[1].abs() > 0.99;
        let along = if flat {
            [1.0, 0.0, 0.0]
        } else {
            unit3([n[2], 0.0, -n[0]])
        };
        let up = if flat {
            [0.0, 0.0, 1.0]
        } else {
            let up = cross3(n, along);
            if up[1] < 0.0 { up.map(|v| -v) } else { up }
        };
        let upright = n[1].abs() < 0.01;
        let v: Vec<Vertex> = points
            .iter()
            .map(|p| {
                let rise = if upright {
                    p[1]
                } else {
                    dot3(minus(*p, points[0]), up)
                };
                self.vertex(*p, n, [dot3(*p, along), rise], color)
            })
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(surface, [v[0], v[k], v[k + 1]]);
        }
    }

    fn cuboid(&mut self, x: [f64; 2], y: [f64; 2], z: [f64; 2], color: [u8; 4]) {
        let c = |i: usize, j: usize, k: usize| [x[i], y[j], z[k]];
        for (k, n) in [(0, [0.0, 0.0, -1.0]), (1, [0.0, 0.0, 1.0])] {
            let side = [c(0, 0, k), c(1, 0, k), c(1, 1, k), c(0, 1, k)];
            self.face(Surface::Trim, &side, n, color);
        }
        for (i, n) in [(0, [-1.0, 0.0, 0.0]), (1, [1.0, 0.0, 0.0])] {
            let side = [c(i, 0, 0), c(i, 0, 1), c(i, 1, 1), c(i, 1, 0)];
            self.face(Surface::Trim, &side, n, color);
        }
        for (j, up) in [(0, -1.0), (1, 1.0)] {
            // Nobody sees what lies on the ground.
            if j == 1 || y[0] > 2.0 {
                let lid = [c(0, j, 0), c(1, j, 0), c(1, j, 1), c(0, j, 1)];
                self.face(Surface::Trim, &lid, [0.0, up, 0.0], color);
            }
        }
    }

    /// Something turned on a lathe: radius and height, from the foot up.
    fn lathe(&mut self, [cx, cz]: P2, profile: &[[f64; 2]], sides: usize, color: [u8; 4]) {
        let slope = |k: usize| {
            let (a, b) = (
                profile[k.saturating_sub(1)],
                profile[(k + 1).min(profile.len() - 1)],
            );
            let l = (b[1] - a[1]).hypot(b[0] - a[0]).max(1e-9);
            [(b[1] - a[1]) / l, (a[0] - b[0]) / l]
        };
        let point = |k: usize, s: usize| {
            let turn = s as f64 * std::f64::consts::TAU / sides as f64;
            let (sn, cs) = turn.sin_cos();
            let ([r, y], [out, up]) = (profile[k], slope(k));
            (
                [cx + r * cs, y, cz + r * sn],
                [out * cs, up, out * sn],
                [turn * profile[k][0].max(0.4), y],
            )
        };
        for k in 1..profile.len() {
            for s in 0..sides {
                let corners = [
                    point(k - 1, s),
                    point(k - 1, s + 1),
                    point(k, s + 1),
                    point(k, s),
                ]
                .map(|(p, n, uv)| self.vertex(p, n, uv, color));
                for t in quad(corners) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
    }

    fn column(&mut self, c: P2, r: f64, [low, high]: [f64; 2], color: [u8; 4]) {
        let sides = if self.near { 10 } else { 5 };
        if self.near {
            let profile = [
                [1.35 * r, low],
                [1.35 * r, low + 0.16],
                [r, low + 0.22],
                [0.86 * r, high - 0.36],
                [1.32 * r, high - 0.2],
                [1.32 * r, high],
            ];
            self.lathe(c, &profile, sides, color);
        } else {
            self.lathe(c, &[[r, low], [r, high]], sides, color);
        }
    }

    /// A balustrade between two points, with a rail on top.
    fn balustrade(&mut self, a: P2, b: P2, foot: f64) {
        const TALL: f64 = 0.9;
        let color = dressing::paint(self.landmark as u8, Trim::Metal, BALUSTERS, Kind::Landmark);
        let d = unit(sub(b, a));
        let n = [d[1], 0.0, -d[0]];
        let l = dist(a, b);
        let corner = |p: P2, s: f64, y: f64| (p, s, y);
        let v = [
            corner(a, 0.0, 0.0),
            corner(b, l, 0.0),
            corner(b, l, TALL),
            corner(a, 0.0, TALL),
        ]
        .map(|(p, s, y)| self.vertex([p[0], foot + y, p[1]], n, [s, y], color));
        for t in quad(v) {
            self.block.draw(Surface::Bars, t);
        }
        if self.near {
            let rail = self.trim(Trim::Moulding, 0);
            let shelf = Shelf {
                a: self.f.plan(a[0], a[1]),
                b: self.f.plan(b[0], b[1]),
                outward: add(mul(self.f.x, n[0]), mul(self.f.z, n[2])),
                out: [-0.11, 0.11],
                y: [self.f.y + foot + TALL - 0.12, self.f.y + foot + TALL],
                v0: self.f.y,
            };
            let faces = dressing::FRONT | dressing::BACK | dressing::TOP | dressing::ENDS;
            shelf.emit(self.block, Surface::Trim, faces, rail);
        }
    }

    /// Four slopes that lean in, and a flat top.
    fn mansard(&mut self, x: P2, z: P2, y: f64, rise: f64, inset: f64, tile: Trim) {
        let color = self.trim(tile, 0);
        let (l, h) = (y, y + rise);
        let low = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        let i = inset
            .min((x[1] - x[0]) / 2.0 - 0.05)
            .min((z[1] - z[0]) / 2.0 - 0.05);
        let top = [
            [x[0] + i, z[0] + i],
            [x[1] - i, z[0] + i],
            [x[1] - i, z[1] - i],
            [x[0] + i, z[1] - i],
        ];
        for k in 0..4 {
            let n = (k + 1) % 4;
            let out = [
                [0.0, 0.3, -1.0],
                [1.0, 0.3, 0.0],
                [0.0, 0.3, 1.0],
                [-1.0, 0.3, 0.0],
            ][k];
            let slope = [
                [low[k][0], l, low[k][1]],
                [low[n][0], l, low[n][1]],
                [top[n][0], h, top[n][1]],
                [top[k][0], h, top[k][1]],
            ];
            self.face(Surface::Trim, &slope, out, color);
        }
        let lid = top.map(|p| [p[0], h, p[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], color);
    }

    /// Walls with the windows of the landmark itself, `bays` along each face.
    fn wing(&mut self, x: P2, y: P2, z: P2, bays: [f64; 2]) {
        let body = |bay: f64| {
            [
                self.landmark as u8,
                Kind::Landmark as u8 | FRONT,
                (y[1] * 2.0).round().clamp(0.0, 255.0) as u8,
                (bay * 32.0).round().clamp(1.0, 255.0) as u8,
            ]
        };
        let (wide, deep) = (x[1] - x[0], z[1] - z[0]);
        let walls = [
            ([x[0], z[0]], [x[1], z[0]], [0.0, 0.0, -1.0], wide, bays[0]),
            ([x[1], z[0]], [x[1], z[1]], [1.0, 0.0, 0.0], deep, bays[1]),
            ([x[0], z[1]], [x[0], z[0]], [-1.0, 0.0, 0.0], deep, bays[1]),
            ([x[1], z[1]], [x[0], z[1]], [0.0, 0.0, 1.0], wide, bays[0]),
        ];
        for (a, b, n, length, bays) in walls {
            let color = body(length / bays);
            let v = [
                (a, 0.0, y[0]),
                (b, bays, y[0]),
                (b, bays, y[1]),
                (a, 0.0, y[1]),
            ]
            .map(|(p, u, h)| self.vertex([p[0], h, p[1]], n, [u, h], color));
            for t in quad(v) {
                self.block.draw(Surface::Facade, t);
            }
        }
        let lid = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        let cap = self.trim(Trim::Concrete, 0);
        self.face(
            Surface::Trim,
            &lid.map(|p| [p[0], y[1], p[1]]),
            [0.0, 1.0, 0.0],
            cap,
        );
    }

    /// A board with a name of shops.toml, read from `a` to `b`. Turned ones read
    /// upwards.
    fn sign(&mut self, a: P3, b: P3, y: P2, name: &str, colors: u8, turned: bool) {
        let Some(cell) = self.shops.cell(name) else {
            return;
        };
        let ends = [self.f.plan(a[0], a[2]), self.f.plan(b[0], b[2])];
        let y = y.map(|y| y + self.f.y);
        dressing::board(self.block, ends, y, [0.0, 1.0], cell, colors, turned);
    }

    /// The advert of a brand, four times as long as wide, as `sign`.
    fn advert(&mut self, [a, b]: [P2; 2], y: P2, brand: &str, turned: bool) {
        let brand = self.shops.brand(brand).and_then(|b| u8::try_from(b).ok());
        if let Some(brand) = brand {
            let ends = [a, b].map(|p| self.f.plan(p[0], p[1]));
            let y = y.map(|y| y + self.f.y);
            dressing::advert(self.block, ends, y, brand, turned);
        }
    }

    /// Steps the whole width, down towards the avenue from `z`.
    fn steps(&mut self, x: P2, z: f64, top: f64, count: usize) {
        let color = self.trim(Trim::Concrete, 0);
        for k in 0..count {
            let n = count as f64;
            let h = top * (n - k as f64) / (n + 1.0);
            let out = 0.36 * (k as f64 + 1.0);
            self.cuboid(x, [-0.6, h], [z - out, z - out + 0.36], color);
        }
    }

    /// Four legs of lattice that lean together, with lamps for the aeroplanes.
    fn mast(&mut self, [cx, cz]: P2, foot: f64, height: f64, half: [f64; 2]) {
        let color = dressing::paint(self.landmark as u8, Trim::Metal, LATTICE, Kind::Landmark);
        let mut y = 0.0;
        let mut cell = 0.0;
        while y < height - 0.5 {
            let at = |y: f64| half[0] + (half[1] - half[0]) * (y / height).powf(0.8);
            let r0 = at(y);
            // As tall as wide, a few cells at once.
            let next = (y + (r0 * 8.0).max(6.0)).min(height);
            let r1 = at(next);
            let cells = ((next - y) / (r0 + r1)).round().max(1.0);
            for (dx, dz) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                let (sx, sz): (f64, f64) = (-dz, dx);
                let corner = |r: f64, h: f64, k: f64, u: f64, v: f64| {
                    self.vertex(
                        [cx + r * (dx + k * sx), foot + h, cz + r * (dz + k * sz)],
                        [dx, 0.0, dz],
                        [u, v],
                        color,
                    )
                };
                let v = [
                    corner(r0, y, -1.0, 0.0, cell),
                    corner(r0, y, 1.0, 1.0, cell),
                    corner(r1, next, 1.0, 1.0, cell + cells),
                    corner(r1, next, -1.0, 0.0, cell + cells),
                ];
                for t in quad(v) {
                    self.block.draw(Surface::Bars, t);
                }
            }
            y = next;
            cell += cells;
        }
        let lamp = self.trim(Trim::Lamp, RED_LAMP);
        for share in [0.5, 1.0] {
            let h = foot + height * share;
            let r = if share < 1.0 { half[0] * 0.62 } else { 0.3 };
            self.cuboid([cx - r, cx + r], [h, h + 0.6], [cz - r, cz + r], lamp);
        }
    }

    fn old_mansion(&mut self, body: &Body) {
        let w = self.f.size[0];
        let (wall, light) = (self.trim(Trim::Wall, 0), self.trim(Trim::Moulding, 0));
        let front = -3.2;
        // The pavilion under a round gable.
        let half = 2.3;
        self.wing([0.0, 2.0 * half], [-0.6, 7.2], [front, 1.2], [1.0, 1.0]);
        let arc = |r: f64, k: usize, n: usize| {
            let (s, c) = (k as f64 * std::f64::consts::PI / n as f64).sin_cos();
            [half - r * c, 7.2 + r * s]
        };
        let n = if self.near { 14 } else { 6 };
        let disc: Vec<P3> = (0..=n)
            .map(|k| {
                let [x, y] = arc(half, k, n);
                [x, y, front]
            })
            .collect();
        self.face(Surface::Trim, &disc, [0.0, 0.0, -1.0], wall);
        for k in 0..n {
            let (a, b) = (arc(half + 0.24, k, n), arc(half + 0.24, k + 1, n));
            let (c, d) = (arc(half - 0.3, k, n), arc(half - 0.3, k + 1, n));
            let z = front - 0.22;
            let out = [a[0] - half, a[1] - 7.0, 0.0];
            let back = 1.2;
            self.face(
                Surface::Trim,
                &[
                    [a[0], a[1], z],
                    [b[0], b[1], z],
                    [b[0], b[1], back],
                    [a[0], a[1], back],
                ],
                out,
                light,
            );
            self.face(
                Surface::Trim,
                &[
                    [a[0], a[1], z],
                    [b[0], b[1], z],
                    [d[0], d[1], z],
                    [c[0], c[1], z],
                ],
                [0.0, 0.0, -1.0],
                light,
            );
        }
        self.cuboid(
            [-0.15, 2.0 * half + 0.15],
            [6.95, 7.25],
            [front - 0.2, 1.2],
            light,
        );
        // The turret, open at the top, under its onion of copper.
        let (t0, t1) = (w - 3.1, w);
        let (c, z1) = ([w - 1.55, front + 1.55], front + 3.1);
        self.wing([t0, t1], [-0.6, 8.1], [front, z1], [1.0, 1.0]);
        self.cuboid(
            [t0 - 0.25, t1 + 0.25],
            [8.1, 8.45],
            [front - 0.25, z1 + 0.25],
            light,
        );
        for (i, j) in [
            (t0, front),
            (t1 - 0.5, front),
            (t0, z1 - 0.5),
            (t1 - 0.5, z1 - 0.5),
        ] {
            self.cuboid([i, i + 0.5], [8.45, 10.6], [j, j + 0.5], wall);
        }
        self.cuboid(
            [t0 - 0.2, t1 + 0.2],
            [10.6, 11.1],
            [front - 0.2, z1 + 0.2],
            light,
        );
        let onion = [
            [1.45, 11.1],
            [1.80, 11.6],
            [1.86, 12.1],
            [1.62, 12.7],
            [1.10, 13.3],
            [0.55, 13.9],
            [0.24, 14.5],
            [0.10, 15.1],
            [0.05, 17.4],
        ];
        let sides = if self.near { 16 } else { 8 };
        self.lathe(c, &onion, sides, self.trim(Trim::Copper, 0));
        // The porch between them.
        let (p0, p1) = (2.0 * half, t0);
        for k in 0..4 {
            let x = p0 + 0.45 + (p1 - p0 - 0.9) * f64::from(k) / 3.0;
            self.column([x, front + 0.45], 0.24, [1.1, 5.3], light);
        }
        self.cuboid([p0, p1], [5.3, 6.35], [front, 0.6], light);
        self.balustrade([p0, front + 0.12], [p1, front + 0.12], 6.35);
        let third = (p1 - p0) / 3.0;
        self.balustrade([p0, front + 0.3], [p0 + third, front + 0.3], 1.1);
        self.balustrade([p1 - third, front + 0.3], [p1, front + 0.3], 1.1);
        self.steps([p0 + third, p1 - third], front, 1.1, 6);
        let (x, z) = self.f.room(body);
        self.mansard(
            [x[0] - 0.3, x[1] + 0.3],
            [z[0].max(0.6), z[1] + 0.3],
            6.6,
            3.0,
            4.6,
            Trim::Clay,
        );
    }

    fn rose_house(&mut self, body: &Body) {
        let light = self.trim(Trim::Moulding, 0);
        let (x, z) = self.f.room(body);
        // A porch round the front and one side, with a terrace on it.
        let (f0, f1) = (x[0] + 4.6, x[1] + 2.6);
        let front = z[0] - 2.8;
        self.cuboid([f0, f1], [4.5, 5.3], [front, z[0] + 0.2], light);
        self.cuboid([x[1] - 0.2, f1], [4.5, 5.3], [z[0], z[1] * 0.8], light);
        self.balustrade([f0, front + 0.15], [f1, front + 0.15], 5.3);
        self.balustrade([f1 - 0.15, front], [f1 - 0.15, z[1] * 0.8], 5.3);
        self.balustrade([f0, front + 0.35], [f1 - 4.0, front + 0.35], 1.0);
        let spots = ((f1 - f0) / 3.0).round().max(2.0) as usize;
        for k in 0..=spots {
            let x = f0 + 0.6 + (f1 - f0 - 1.2) * k as f64 / spots as f64;
            for pair in [-0.3, 0.3] {
                self.column([x + pair, front + 0.4], 0.17, [1.0, 4.5], light);
            }
        }
        for k in 1..4 {
            let z = front + 0.4 + (z[1] * 0.8 - front - 0.8) * f64::from(k) / 3.0;
            self.column([f1 - 0.4, z], 0.17, [1.0, 4.5], light);
        }
        self.steps([f1 - 3.9, f1 - 0.9], front, 1.0, 5);
        self.mansard(
            [x[0] + 0.2, x[1] - 0.2],
            [z[0] + 0.2, z[1] - 0.2],
            9.0,
            2.7,
            1.3,
            Trim::Slate,
        );
        // The corner tower.
        let (t, d) = ([x[0] - 0.7, x[0] + 4.6], [z[0] - 1.1, z[0] + 4.2]);
        self.wing(t, [-0.6, 10.2], d, [2.0, 2.0]);
        self.cuboid(
            [t[0] - 0.3, t[1] + 0.3],
            [10.2, 10.6],
            [d[0] - 0.3, d[1] + 0.3],
            light,
        );
        self.mansard(t, d, 10.6, 3.6, 1.35, Trim::Slate);
        if self.near {
            let glass = self.trim(Trim::Window, 0);
            for k in 0..2 {
                let c = x[0] + 6.8 + 4.0 * f64::from(k);
                if c + 1.0 < x[1] {
                    let z = z[0] + 0.45;
                    self.cuboid([c - 0.75, c + 0.75], [9.1, 11.1], [z, z + 1.4], light);
                    self.cuboid([c - 0.5, c + 0.5], [9.4, 10.8], [z - 0.03, z], glass);
                }
            }
        }
    }

    fn diner(&mut self, body: &Body) {
        let light = self.trim(Trim::Moulding, 0);
        let (x, z) = self.f.room(body);
        let c = [(x[0] + x[1]) / 2.0, z[0] + 0.3];
        let r = ((x[1] - x[0]) * 0.27).clamp(3.0, 4.4);
        let n = if self.near { 12 } else { 6 };
        let rim = |k: usize, r: f64| {
            let (s, co) = (k as f64 * std::f64::consts::PI / n as f64).sin_cos();
            [c[0] - r * co, c[1] - r * s]
        };
        // Half a circle of columns, and a balcony over them.
        for k in 0..n {
            let (a, b) = (rim(k, r), rim(k + 1, r));
            let out = [a[0] - c[0], 0.0, a[1] - c[1]];
            self.face(
                Surface::Trim,
                &[
                    [a[0], 4.4, a[1]],
                    [b[0], 4.4, b[1]],
                    [b[0], 5.2, b[1]],
                    [a[0], 5.2, a[1]],
                ],
                out,
                light,
            );
            for (y, up) in [(4.4, -1.0), (5.2, 1.0)] {
                self.face(
                    Surface::Trim,
                    &[[a[0], y, a[1]], [b[0], y, b[1]], [c[0], y, c[1]]],
                    [0.0, up, 0.0],
                    light,
                );
            }
            self.balustrade(rim(k, r - 0.15), rim(k + 1, r - 0.15), 5.2);
        }
        for k in 0..6 {
            let turn = (f64::from(k) + 0.5) * std::f64::consts::PI / 6.0;
            let (s, co) = turn.sin_cos();
            let p = [c[0] - (r - 0.4) * co, c[1] - (r - 0.4) * s];
            self.column(p, 0.25, [0.0, 4.4], light);
        }
        let board = [c[0] - 4.8, c[0] + 4.8];
        let z = z[0] + 1.4;
        let frame = self.trim(Trim::Metal, 0);
        self.cuboid(
            [board[0] - 0.1, board[1] + 0.1],
            [10.9, 13.5],
            [z, z + 0.35],
            frame,
        );
        for x in [board[0] + 1.0, board[1] - 1.0] {
            self.cuboid([x, x + 0.15], [8.7, 10.9], [z + 0.1, z + 0.25], frame);
        }
        // The first shop of the brand.
        let y = [11.0, 13.4];
        for ends in [
            [[board[0], z - 0.03], [board[1], z - 0.03]],
            [[board[1], z + 0.38], [board[0], z + 0.38]],
        ] {
            self.advert(ends, y, BRAND_DINER, false);
        }
    }

    fn church(&mut self, body: &Body) {
        let light = self.trim(Trim::Moulding, 0);
        let (x, front) = (self.f.face(body), -3.4);
        let deep = self.f.size[1];
        for k in 0..6 {
            let x = x[0] + 0.8 + (x[1] - x[0] - 1.6) * f64::from(k) / 5.0;
            self.column([x, front + 0.7], 0.5, [1.0, 9.6], light);
        }
        self.cuboid(x, [9.6, 11.2], [front, 0.3], light);
        let middle = (x[0] + x[1]) / 2.0;
        let (y, peak) = (11.2, 14.4);
        self.face(
            Surface::Trim,
            &[[x[0], y, front], [x[1], y, front], [middle, peak, front]],
            [0.0, 0.0, -1.0],
            light,
        );
        let clay = self.trim(Trim::Clay, 0);
        for (side, out) in [
            (x[0] - 0.3, [-1.0, 1.0, 0.0]),
            (x[1] + 0.3, [1.0, 1.0, 0.0]),
        ] {
            let (a, b) = (front - 0.3, deep);
            self.face(
                Surface::Trim,
                &[
                    [side, y, a],
                    [side, y, b],
                    [middle, peak + 0.2, b],
                    [middle, peak + 0.2, a],
                ],
                out,
                clay,
            );
        }
        self.steps(x, front, 1.0, 6);
    }

    fn podium(&mut self) {
        let [w, d] = self.f.size;
        // The dome over the ramps, between the avenue and the tower.
        let c = [w * 0.5, d * 0.2];
        let r = 8.5;
        let n = if self.near { 8 } else { 4 };
        let profile: Vec<P2> = (0..=n)
            .map(|k| {
                let (s, co) = (f64::from(k) * std::f64::consts::FRAC_PI_2 / f64::from(n)).sin_cos();
                [r * co, 11.6 + r * 0.62 * s]
            })
            .collect();
        let copper = self.trim(Trim::Copper, 1);
        self.lathe(
            c,
            &[[r + 0.3, 11.0], [r + 0.3, 11.6]],
            20,
            self.trim(Trim::Concrete, 0),
        );
        self.lathe(c, &profile, if self.near { 20 } else { 10 }, copper);
    }

    fn slab(&mut self) {
        let [w, d] = self.f.size;
        let frame = self.trim(Trim::Metal, 0);
        // The clock the whole avenue goes by.
        let (x, z) = ([w * 0.62, w * 0.62 + 20.0], [d * 0.5 - 2.6, d * 0.5 + 2.6]);
        let y = [90.0, 98.0];
        self.cuboid(x, [88.0, y[0]], [z[0] + 1.0, z[1] - 1.0], frame);
        self.cuboid(x, y, z, frame);
        let clock = self.trim(Trim::Clock, 0);
        let faces = [
            ([x[0], z[0] - 0.05], [x[1], z[0] - 0.05]),
            ([x[1], z[1] + 0.05], [x[0], z[1] + 0.05]),
        ];
        for (a, b) in faces {
            let n = [0.0, 0.0, if a[1] < d * 0.5 { -1.0 } else { 1.0 }];
            let v = [
                (a, y[0], [0.0, 0.0]),
                (b, y[0], [1.0, 0.0]),
                (b, y[1], [1.0, 1.0]),
                (a, y[1], [0.0, 1.0]),
            ]
            .map(|(p, h, uv): (P2, f64, P2)| self.vertex([p[0], h, p[1]], n, uv, clock));
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        for (k, share) in [0.12, 0.42, 0.93].into_iter().enumerate() {
            let half = 3.0 + k as f64;
            let c = w * share;
            let concrete = self.trim(Trim::Concrete, 0);
            self.cuboid(
                [c - half, c + half],
                [88.0, 91.5],
                [d * 0.3, d * 0.7],
                concrete,
            );
        }
    }

    fn pyramid(&mut self) {
        let [w, d] = self.f.size;
        let (y0, y1) = (0.0, 99.5);
        // How far each side stands out at the foot: left, right, front, back.
        let (l, r, f, b) = (3.0, 9.0, 16.0, 3.0);
        let rows = if self.near { 24 } else { 8 };
        let color = [self.landmark as u8, Kind::Landmark as u8 | FRONT, 199, 32];
        let ring = |t: f64| {
            let s = 1.0 - t;
            [
                [-l * s, -f * s],
                [w + r * s, -f * s],
                [w + r * s, d + b * s],
                [-l * s, d + b * s],
            ]
        };
        let normals = [
            [0.0, f, -(y1 - y0)],
            [y1 - y0, r, 0.0],
            [0.0, b, y1 - y0],
            [-(y1 - y0), l, 0.0],
        ]
        .map(unit3);
        for row in 0..rows {
            let t = [row, row + 1].map(|k| f64::from(k) / f64::from(rows));
            let (low, high) = (ring(t[0]), ring(t[1]));
            let y = t.map(|t| y0 + t * (y1 - y0));
            for k in 0..4 {
                let n = (k + 1) % 4;
                // The lines lean with the edges.
                let wide = dist(ring(0.0)[k], ring(0.0)[n]);
                let v = [
                    (low[k], y[0], 0.0),
                    (low[n], y[0], wide),
                    (high[n], y[1], wide),
                    (high[k], y[1], 0.0),
                ]
                .map(|(p, h, u)| self.vertex([p[0], h, p[1]], normals[k], [u, h], color));
                for t in quad(v) {
                    self.block.draw(Surface::Facade, t);
                }
            }
        }
        let dark = self.trim(Trim::Metal, 0);
        self.cuboid([0.0, w], [y1 - 0.2, y1], [0.0, d], dark);
        self.cuboid([w * 0.25, w * 0.75], [y1, y1 + 4.5], [3.0, 14.0], dark);
        self.mast([w * 0.5, 8.0], y1 + 4.5, 12.0, [0.5, 0.15]);
    }

    fn broadcaster(&mut self, body: &Body) {
        let w = self.f.size[0];
        let top = body.top - self.f.y;
        let (x, z) = self.f.room(body);
        let middle = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
        let concrete = self.trim(Trim::Concrete, 0);
        self.cuboid(
            [middle[0] - 9.0, middle[0] + 9.0],
            [top, top + 5.0],
            [middle[1] - 9.0, middle[1] + 9.0],
            concrete,
        );
        self.mast(middle, top + 5.0, 78.0, [4.2, 0.35]);
        self.sign(
            [w * 0.5 - 12.0, 0.0, -0.7],
            [w * 0.5 + 12.0, 0.0, -0.7],
            [top - 4.4, top - 1.4],
            SIGN_BROADCASTER,
            WHITE_ON_NAVY,
            false,
        );
    }

    fn newsstand(&mut self) {
        let [w, d] = self.f.size;
        let h = 2.6;
        let (racks, posters) = (self.trim(Trim::Kiosk, 0), self.trim(Trim::Kiosk, 1));
        let walls = [
            ([0.0, 0.0], [w, 0.0], [0.0, 0.0, -1.0], posters),
            ([w, 0.0], [w, d], [1.0, 0.0, 0.0], posters),
            ([w, d], [0.0, d], [0.0, 0.0, 1.0], racks),
            ([0.0, d], [0.0, 0.0], [-1.0, 0.0, 0.0], posters),
        ];
        for (a, b, n, color) in walls {
            let l = dist(a, b);
            let v = [(a, 0.0, -0.4), (b, l, -0.4), (b, l, h), (a, 0.0, h)]
                .map(|(p, u, y)| self.vertex([p[0], y, p[1]], n, [u, y], color));
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
        let metal = self.trim(Trim::Moulding, 0);
        self.cuboid([-0.25, w + 0.25], [h, h + 0.14], [-0.2, d + 0.9], metal);
        let y = [h + 0.14, h + 0.72];
        self.cuboid([0.15, w - 0.15], y, [0.4, d - 0.4], metal);
        for (a, b, z) in [(0.2, w - 0.2, 0.37), (w - 0.2, 0.2, d - 0.37)] {
            self.sign([a, 0.0, z], [b, 0.0, z], y, SIGN_NEWS, YELLOW_ON_RED, false);
        }
    }

    fn metro_stairs(&mut self) {
        let [w, d] = self.f.size;
        let (stone, steel) = (self.trim(Trim::Concrete, 0), self.trim(Trim::Glass, 0));
        const THICK: f64 = 0.22;
        let y = [-0.4, 0.62];
        self.cuboid([0.0, w], y, [0.0, THICK], stone);
        self.cuboid([0.0, w], y, [d - THICK, d], stone);
        self.cuboid([w - THICK, w], y, [THICK, d - THICK], stone);
        // Glass over the low walls.
        for (a, b, n) in [
            ([0.0, 0.11], [w, 0.11], [0.0, 0.0, -1.0]),
            ([0.0, d - 0.11], [w, d - 0.11], [0.0, 0.0, 1.0]),
            ([w - 0.11, 0.0], [w - 0.11, d], [1.0, 0.0, 0.0]),
        ] {
            let l = dist(a, b);
            for k in [1.0, -1.0] {
                let n = [n[0] * k, 0.0, n[2] * k];
                let v = [(a, 0.0, 0.62), (b, l, 0.62), (b, l, 1.12), (a, 0.0, 1.12)]
                    .map(|(p, u, y)| self.vertex([p[0], y, p[1]], n, [u, y - 0.06], steel));
                for t in quad(v) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
        // The way down is only painted, in depth: UV runs across it and in.
        let hole = self.trim(Trim::Stairs, 0);
        let (l, r) = (0.15, w - THICK);
        let v = [
            ([l, THICK], [0.0, 0.0]),
            ([r, THICK], [0.0, r - l]),
            ([r, d - THICK], [d - 2.0 * THICK, r - l]),
            ([l, d - THICK], [d - 2.0 * THICK, 0.0]),
        ]
        .map(|(p, uv): (P2, P2)| self.vertex([p[0], 0.03, p[1]], [0.0, 1.0, 0.0], uv, hole));
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
        // The board people look for.
        let dark = self.trim(Trim::Metal, 0);
        self.cuboid([0.02, 0.14], [0.6, 3.5], [0.05, 0.17], dark);
        let (x, y) = ([0.14, 1.94], [2.85, 3.45]);
        self.cuboid(x, y, [0.06, 0.16], dark);
        for (a, b, z) in [(x[0], x[1], 0.05), (x[1], x[0], 0.17)] {
            let (a, b) = (self.f.plan(a, z), self.f.plan(b, z));
            let y = y.map(|y| y + self.f.y);
            let Some(cell) = self.shops.cell(SIGN_METRO) else {
                continue;
            };
            dressing::board(
                self.block,
                [a, b],
                y,
                [0.31, 0.69],
                cell,
                WHITE_ON_BLUE,
                false,
            );
        }
    }

    fn bank(&mut self) {
        let w = self.f.size[0];
        // Upright beside the corner, on both sides of it.
        let y = [5.0, 17.0];
        self.advert([[w - 4.4, -0.75], [w - 1.4, -0.75]], y, BRAND_BANK, true);
        self.advert([[w + 0.75, 1.4], [w + 0.75, 4.4]], y, BRAND_BANK, true);
    }
}

/// Everything but the plain walls. `sides` are the walls that can be seen.
pub fn dress(
    landmark: Landmark,
    body: &Body,
    sides: &[Side],
    net: &Network,
    (shops, near): (&Shops, bool),
    block: &mut BlockBuilder,
) {
    let mut m = Model {
        f: Frame::new(landmark, body, net),
        landmark,
        shops,
        near,
        block,
    };
    match landmark {
        Landmark::Podium => m.podium(),
        Landmark::Slab => m.slab(),
        Landmark::Bank => m.bank(),
        Landmark::Pyramid => m.pyramid(),
        Landmark::Broadcaster => m.broadcaster(body),
        Landmark::OldMansion => m.old_mansion(body),
        Landmark::RoseHouse => m.rose_house(body),
        Landmark::Diner => m.diner(body),
        Landmark::Church => m.church(body),
        Landmark::Newsstand => m.newsstand(),
        Landmark::MetroStairs => m.metro_stairs(),
        Landmark::Treasury | Landmark::MilkGlass | Landmark::GlassTower | Landmark::PyramidFoot => {
        }
    }
    // Cornices, the marquise of the podium and the balustrades of the mansions.
    let top = body.top + landmark.parapet();
    let color = m.trim(Trim::Moulding, 0);
    let rows: &[(f64, f64, f64)] = match landmark {
        Landmark::Podium => &[(-1.1, 0.0, 0.5)],
        Landmark::Slab => &[(-0.6, 0.0, 0.25)],
        l if l.is_mansion() => &[(-0.45, 0.0, 0.45), (-0.75, -0.45, 0.2)],
        Landmark::Church => &[(-0.5, 0.0, 0.4)],
        _ => &[],
    };
    for side in sides {
        let d = unit(sub(side.q, side.p));
        let shelf = |out: f64, y: [f64; 2]| Shelf {
            a: sub(side.p, mul(d, out)),
            b: add(side.q, mul(d, out)),
            outward: side.outward,
            out: [0.0, out],
            y,
            v0: body.street,
        };
        let faces = dressing::FRONT | dressing::TOP | dressing::BOTTOM;
        for (low, high, out) in rows {
            shelf(*out, [top + low, top + high]).emit(m.block, Surface::Trim, faces, color);
        }
        if landmark == Landmark::Podium && side.front {
            let marquise = shelf(2.6, [body.street + 4.15, body.street + 4.45]);
            let color = m.trim(Trim::Canopy, 0);
            marquise.emit(m.block, Surface::Trim, faces, color);
        }
        if landmark == Landmark::Diner {
            let rail = dressing::paint(landmark as u8, Trim::Metal, BALUSTERS, Kind::Landmark);
            let v0 = body.top;
            Shelf {
                v0,
                ..shelf(0.3, [v0, v0 + 0.9])
            }
            .emit(m.block, Surface::Bars, dressing::FRONT, rail);
        }
    }
}

/// Solid pieces in front of a landmark: the floors of the porches and the foot
/// of the stairs.
pub fn annexes(landmark: Landmark, body: &Body, net: &Network) -> Vec<Body> {
    let f = Frame::new(landmark, body, net);
    let w = f.size[0];
    let boxes: Vec<([f64; 2], [f64; 2], f64)> = match landmark {
        Landmark::OldMansion => vec![
            ([0.05, 4.55], [-3.15, 1.0], 7.1),
            ([w - 3.05, w - 0.05], [-3.15, 1.0], 8.0),
            ([4.55, w - 3.05], [-3.1, 1.0], 1.1),
        ],
        Landmark::RoseHouse => {
            let (x, z) = f.room(body);
            vec![
                ([x[0] + 4.6, x[1] + 2.6], [z[0] - 2.8, z[0] + 0.5], 1.0),
                ([x[1] - 0.5, x[1] + 2.6], [z[0] - 2.8, z[1] * 0.8], 1.0),
                ([x[0] - 0.65, x[0] + 4.55], [z[0] - 1.05, z[0] + 1.0], 10.1),
            ]
        }
        Landmark::Church => {
            vec![(f.face(body), [-3.4, 0.5], 1.0)]
        }
        _ => Vec::new(),
    };
    boxes
        .into_iter()
        .map(|(x, z, height)| {
            let ring = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]]
                .map(|p| f.plan(p[0], p[1]));
            let shape = poly::piece(&ring);
            Body {
                rings: poly::to_rings(&shape),
                bounds: poly::bounds(&shape),
                shape,
                kind: Kind::Painted,
                landmark: None,
                paint: CONCRETE,
                floors: 1,
                floating: false,
                top: body.street + height,
                ..body.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fixed_sign_is_in_the_list_of_shops() {
        let shops = Shops::shipped();
        assert!(shops.is_ok_and(|s| {
            let names = [SIGN_BROADCASTER, SIGN_METRO, SIGN_NEWS];
            let brands = [BRAND_BANK, BRAND_DINER];
            names.iter().all(|n| s.cell(n).is_some()) && brands.iter().all(|b| s.brand(b).is_some())
        }));
    }

    #[test]
    fn every_place_is_listed_once() {
        for (i, (id, landmark)) in PLACES.iter().enumerate() {
            assert_eq!(Landmark::of(*id), Some(*landmark));
            assert!(!is_repeated(*id));
            assert!(PLACES[..i].iter().all(|p| p.0 != *id && p.1 != *landmark));
        }
        assert_eq!(Landmark::of(1), None);
    }
}
