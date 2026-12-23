//! The fuel station at the corner of the Rua Augusta with the Rua Peixoto
//! Gomide, where people bring their cars at night. The survey has only the
//! outline of its roof. The company on the sign is invented.
//!
//! Its own frame: u along the wall at the back of the lot, v from there towards
//! the crossing, metres.

use dc_world::{Company, Shops, Surface, Tune, When};

use crate::buildings::Kind;
use crate::dressing::{self, BACK, BOTTOM, ENDS, FRONT, Shelf, TOP, Trim};
use crate::geo::{P2, Rect, add, dist, inside, mul, right, sub, unit};
use crate::ground::KERB_M;
use crate::mesh::BlockBuilder;
use crate::osm::Osm;
use crate::poly;
use crate::terrain::Terrain;

const WAY: i64 = 420_429_451;
const SHOP: [[f64; 2]; 2] = [[2.6, 13.4], [0.05, 3.1]];
const SHOP_M: f64 = 3.5;
const CANOPY: [[f64; 2]; 2] = [[2.6, 14.0], [5.0, 12.6]];
/// Under the canopy, and over it.
const CEILING_M: f64 = 4.7;
const FASCIA_M: f64 = 0.8;
const ISLAND: [[f64; 2]; 2] = [[4.4, 12.2], [8.35, 9.25]];
const COLUMNS: [P2; 2] = [[5.3, 8.8], [11.3, 8.8]];
const PUMPS: [P2; 2] = [[7.2, 8.8], [9.4, 8.8]];
const TOTEM: P2 = [4.9, 15.6];
/// Names of shops.toml.
const SIGN_NAME: &str = "POSTO CARAMELO";
const SIGN_SHOP: &str = "CONVENIÊNCIA 24 E POUCO";
/// White on orange, in trim.gdshader.
const ORANGE: u8 = 8;

/// Cars brought to be seen: middle, and where they point.
pub const CARS: [(P2, P2); 5] = [
    ([6.1, 5.9], [1.0, 0.10]),
    ([11.4, 6.2], [0.97, 0.24]),
    ([8.3, 11.0], [-1.0, 0.08]),
    ([7.3, 13.7], [-0.94, 0.34]),
    ([14.9, 9.2], [0.16, 0.99]),
];
/// The one with the boot open and the bass.
const LOUD: usize = 3;

/// Who stands where: middle of the circle and how many, or one by one with
/// something to look at.
const CIRCLES: [(P2, u32); 4] = [
    ([8.9, 4.3], 4),
    ([3.3, 8.1], 3),
    ([10.7, 12.6], 3),
    ([12.95, 8.9], 3),
];
const ONLOOKERS: [(P2, P2); 6] = [
    ([5.4, 7.35], [6.1, 5.9]),
    ([6.4, 7.45], [6.1, 5.9]),
    ([11.6, 7.75], [11.4, 6.2]),
    ([7.6, 12.45], [7.3, 13.7]),
    ([4.7, 13.2], [7.3, 13.7]),
    ([16.4, 9.4], [14.9, 9.2]),
];

pub struct Station {
    origin: P2,
    u: P2,
    v: P2,
    lot: Vec<Vec<P2>>,
    bounds: Rect,
    /// Of the ground, at the highest corner of the canopy.
    base: f64,
    /// Cells of the name and of the shop.
    signs: [u8; 2],
}

/// A handful of people, where they stand and where they look.
pub struct Party {
    pub company: Company,
    pub when: When,
    pub spots: Vec<(P2, P2)>,
}

impl Station {
    pub fn find(osm: &Osm, terrain: &Terrain, shops: &Shops) -> Option<Self> {
        let area = osm.areas.iter().find(|a| a.id == WAY)?;
        let ring: Vec<_> = area.rings.first()?.iter().map(|p| poly::pt(*p)).collect();
        let ring: Vec<P2> = poly::simplify_ring(&ring, 0.3)
            .into_iter()
            .map(poly::p2)
            .collect();
        let n = ring.len();
        // The long straight side is the wall of the building behind.
        let k = (0..n).max_by(|a, b| {
            let length = |k: usize| dist(ring[k], ring[(k + 1) % n]);
            length(*a).total_cmp(&length(*b))
        })?;
        let ends = [ring[k], ring[(k + 1) % n]];
        // Seen from the street, u goes to the right of whoever faces it.
        let (origin, u, v) = [ends, [ends[1], ends[0]]].into_iter().find_map(|[a, b]| {
            let u = unit(sub(b, a));
            let v = mul(right(u), -1.0);
            let deep = add(add(a, mul(u, 8.0)), mul(v, 5.0));
            inside(deep, &area.rings).then_some((a, u, v))
        })?;
        let mut found = Self {
            origin,
            u,
            v,
            bounds: Rect::around(area.rings.iter().flatten()),
            lot: area.rings.clone(),
            base: 0.0,
            signs: [shops.cell(SIGN_NAME)?, shops.cell(SIGN_SHOP)?],
        };
        let corners = CANOPY[0].map(|u| CANOPY[1].map(|v| [u, v]));
        found.base = corners
            .as_flattened()
            .iter()
            .map(|p| terrain.height(found.plan(*p)) + KERB_M)
            .fold(f64::MIN, f64::max);
        Some(found)
    }

    pub fn plan(&self, p: P2) -> P2 {
        add(self.origin, add(mul(self.u, p[0]), mul(self.v, p[1])))
    }

    fn way(&self, d: P2) -> P2 {
        unit(add(mul(self.u, d[0]), mul(self.v, d[1])))
    }

    /// Whether a point is in the lot, which is open to the street.
    pub fn holds(&self, p: P2, margin: f64) -> bool {
        self.bounds.grown(margin).contains(p)
            && (inside(p, &self.lot)
                || self.lot.iter().any(|r| {
                    (0..r.len())
                        .any(|k| crate::geo::project(p, r[k], r[(k + 1) % r.len()]).1 < margin)
                }))
    }

    pub fn outline(&self) -> (Rect, Vec<Vec<P2>>) {
        (self.bounds, self.lot.clone())
    }

    pub fn middle(&self) -> P2 {
        self.plan([8.0, 8.0])
    }

    /// Places and headings of the cars.
    pub fn cars(&self) -> Vec<(P2, P2)> {
        CARS.map(|(p, d)| (self.plan(p), self.way(d))).to_vec()
    }

    pub fn parties(&self) -> Vec<Party> {
        let night = |company, spots| Party {
            company,
            when: When::Night,
            spots,
        };
        let mut out: Vec<Party> = CIRCLES
            .iter()
            .enumerate()
            .map(|(k, (p, n))| night(Company::Talk, circle(self.plan(*p), *n, k as f64 * 0.7)))
            .collect();
        let spots = ONLOOKERS.map(|(p, to)| (self.plan(p), self.way(sub(to, p))));
        out.push(night(Company::Talk, spots.to_vec()));
        // Whoever fills the tanks, at any hour.
        out.push(Party {
            company: Company::Seller,
            when: When::Always,
            spots: vec![(self.plan([8.3, 7.95]), self.way([0.0, -1.0]))],
        });
        out
    }

    /// Where the music and the voices come from.
    pub fn sounds(&self) -> Vec<(P2, P2, Tune)> {
        let (p, d) = CARS[LOUD];
        let boot = sub(p, mul(unit(d), 1.9));
        vec![
            (self.plan(boot), self.way(mul(d, -1.0)), Tune::Bass),
            (self.middle(), self.way([0.0, 1.0]), Tune::Chatter),
        ]
    }

    /// Lamps in the ceiling: place and height.
    pub fn lamps(&self) -> Vec<(P2, f64)> {
        let y = self.base + CEILING_M - 0.06;
        [[5.2, 6.7], [11.4, 6.7], [5.2, 10.9], [11.4, 10.9]]
            .map(|p| (self.plan(p), y))
            .to_vec()
    }

    fn shelf(&self, u: [f64; 2], v: [f64; 2], y: [f64; 2]) -> Shelf {
        Shelf {
            a: self.plan([u[0], 0.0]),
            b: self.plan([u[1], 0.0]),
            outward: self.v,
            out: v,
            y,
            v0: self.base,
        }
    }

    /// A name over a face that looks along v, or back.
    fn sign(
        &self,
        u: [f64; 2],
        v: f64,
        y: [f64; 2],
        look: (u8, [f64; 2], bool),
        block: &mut BlockBuilder,
    ) {
        let (cell, crop, turned) = look;
        let ends = u.map(|u| self.plan([u, v]));
        // It is read from left to right by whoever faces it.
        let n = right(unit(sub(ends[1], ends[0])));
        let toward = if u[1] > u[0] {
            self.v
        } else {
            mul(self.v, -1.0)
        };
        let ends = if crate::geo::dot(n, toward) > 0.0 {
            ends
        } else {
            [ends[1], ends[0]]
        };
        dressing::board(block, ends, y, crop, cell, ORANGE, turned);
    }

    pub fn emit(&self, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
        let paint = |trim, detail| dressing::paint(3, trim, detail, Kind::Shop);
        let all = FRONT | BACK | ENDS | TOP | BOTTOM;
        let base = self.base;
        let foot = |p: P2| terrain.height(self.plan(p)) + KERB_M - 0.3;
        let solid = |shelf: &Shelf, faces, block: &mut BlockBuilder| {
            if near {
                for t in shelf.triangles(faces, [0; 4]) {
                    block.collide(Surface::Concrete, t);
                }
            }
        };
        // The canopy, with its name on the lit band.
        let y = [base + CEILING_M, base + CEILING_M + FASCIA_M];
        let roof = self.shelf(CANOPY[0], CANOPY[1], y);
        roof.emit(block, Surface::Trim, TOP | BOTTOM, paint(Trim::Sheet, 1));
        let [sign_name, sign_shop] = self.signs;
        let plain = [0, Trim::Sign as u8, sign_shop, ORANGE];
        for t in roof.triangles(FRONT | BACK | ENDS, plain) {
            // Any one point without letters gives the bare board.
            let bare = t.map(|v| crate::mesh::Vertex {
                uv: [0.002, 0.02],
                ..v
            });
            block.draw(Surface::Trim, bare);
        }
        let name = (sign_name, [0.0, 1.0], false);
        self.sign([5.2, 11.4], CANOPY[1][1] + 0.02, y, name, block);
        self.sign([11.4, 5.2], CANOPY[1][0] - 0.02, y, name, block);
        for p in COLUMNS {
            let around = |c: f64| [c - 0.17, c + 0.17];
            let shelf = self.shelf(around(p[0]), around(p[1]), [foot(p), y[0]]);
            shelf.emit(
                block,
                Surface::Trim,
                FRONT | BACK | ENDS,
                paint(Trim::Sheet, 1),
            );
            solid(&shelf, FRONT | BACK | ENDS, block);
        }
        // The totem at the corner is read from both streets.
        let high = foot(TOTEM) + 0.3;
        let totem = self.shelf(
            [TOTEM[0] - 0.5, TOTEM[0] + 0.5],
            [TOTEM[1] - 0.14, TOTEM[1] + 0.14],
            [high - 0.3, high + 6.6],
        );
        totem.emit(block, Surface::Trim, all, paint(Trim::Sheet, 0));
        solid(&totem, FRONT | BACK | ENDS, block);
        let name = (sign_name, [0.0, 1.0], true);
        let u = [TOTEM[0] - 0.42, TOTEM[0] + 0.42];
        let y = [high + 0.6, high + 6.4];
        self.sign(u, TOTEM[1] + 0.16, y, name, block);
        self.sign([u[1], u[0]], TOTEM[1] - 0.16, y, name, block);

        // The shop at the back.
        let low = SHOP[0].map(|u| foot([u, SHOP[1][1]]));
        let y = [low[0].min(low[1]) - 0.3, base + SHOP_M];
        let shop = self.shelf(SHOP[0], SHOP[1], y);
        shop.emit(
            block,
            Surface::Trim,
            FRONT | BACK | ENDS,
            paint(Trim::Plaster, 2),
        );
        shop.emit(block, Surface::Trim, TOP, paint(Trim::Concrete, 0));
        solid(&shop, FRONT | ENDS | TOP, block);
        if !near {
            return;
        }
        let front = SHOP[1][1];
        let glass = self.shelf(
            [SHOP[0][0] + 0.4, SHOP[0][1] - 0.4],
            [front, front + 0.03],
            [base + 0.12, base + 2.45],
        );
        glass.emit(block, Surface::Trim, FRONT, paint(Trim::Window, 0));
        let band = self.shelf(SHOP[0], [front, front + 0.35], [base + 2.6, base + 3.3]);
        band.emit(block, Surface::Trim, all, paint(Trim::Sheet, 1));
        let shop_name = (sign_shop, [0.0, 1.0], false);
        let y = [base + 2.65, base + 3.25];
        self.sign([5.6, 10.4], front + 0.37, y, shop_name, block);

        // The island with the pumps.
        let low = foot(ISLAND[0].map(|u| [u, ISLAND[1][0]])[0]);
        let top = low + 0.3 + 0.17;
        let island = self.shelf(ISLAND[0], ISLAND[1], [low - 0.4, top]);
        let faces = FRONT | BACK | ENDS | TOP;
        island.emit(block, Surface::Trim, faces, paint(Trim::Concrete, 0));
        solid(&island, faces, block);
        for p in PUMPS {
            let body = self.shelf(
                [p[0] - 0.45, p[0] + 0.45],
                [p[1] - 0.26, p[1] + 0.26],
                [top - 0.05, top + 1.75],
            );
            body.emit(
                block,
                Surface::Trim,
                FRONT | BACK | ENDS | TOP,
                paint(Trim::Sheet, 1),
            );
            solid(&body, FRONT | BACK | ENDS, block);
            let screen = self.shelf(
                [p[0] - 0.36, p[0] + 0.36],
                [p[1] - 0.275, p[1] + 0.275],
                [top + 0.95, top + 1.4],
            );
            screen.emit(block, Surface::Trim, FRONT | BACK, paint(Trim::Window, 0));
            let cap = self.shelf(
                [p[0] - 0.47, p[0] + 0.47],
                [p[1] - 0.28, p[1] + 0.28],
                [top + 1.45, top + 1.78],
            );
            for t in cap.triangles(FRONT | BACK | ENDS | TOP, plain) {
                let bare = t.map(|v| crate::mesh::Vertex {
                    uv: [0.002, 0.02],
                    ..v
                });
                block.draw(Surface::Trim, bare);
            }
            // The hoses hang at both ends.
            for side in [-1.0, 1.0] {
                let u = p[0] + side * 0.5;
                let hose = self.shelf(
                    [u - 0.04, u + 0.04],
                    [p[1] - 0.1, p[1] + 0.1],
                    [top + 0.35, top + 1.3],
                );
                hose.emit(block, Surface::Trim, all, paint(Trim::Metal, 0));
            }
        }
    }
}

/// People in a ring, all looking to its middle.
pub fn circle(at: P2, n: u32, turn: f64) -> Vec<(P2, P2)> {
    let radius = match n {
        0..=2 => 0.42,
        3 => 0.5,
        4 => 0.58,
        _ => 0.68,
    };
    (0..n)
        .map(|k| {
            let angle = turn + f64::from(k) * std::f64::consts::TAU / f64::from(n.max(1));
            let out = [angle.cos(), angle.sin()];
            (add(at, mul(out, radius)), mul(out, -1.0))
        })
        .collect()
}
