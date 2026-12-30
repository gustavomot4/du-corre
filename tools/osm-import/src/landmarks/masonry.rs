//! What the old houses are put together with: walls with openings cut into them,
//! cornices on brackets, balustrades, dormers and roofs with leads on their edges.
//!
//! A `Wall` is seen from outside: `u` runs to the right along it, `y` is metres above
//! the pavement and `out` metres in front of it.

use std::f64::consts::PI;

use dc_world::Surface;

use super::{Model, P3, minus, unit3};
use crate::buildings::Kind;
use crate::dressing::{self, Trim};
use crate::geo::{P2, add, dist, mul, sub, unit};
use crate::mesh::quad;

/// `detail` of `Trim::Masonry`, in the order of `masonry_looks.gdshaderinc`.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Stone {
    /// Casa das Rosas: pale stone in courses, its mouldings and its plinth.
    RoseCourses = 0,
    RoseMoulding = 1,
    Plinth = 2,
    Marble = 3,
    /// The house of 1905: plaster in courses, plain, and its mouldings.
    OldCourses = 4,
    OldPlaster = 5,
    OldMoulding = 6,
    /// The school of the avenue, yellow in courses.
    SchoolCourses = 7,
    SchoolPlaster = 8,
    /// Leads and gutters.
    Lead = 9,
    SchoolMoulding = 10,
    /// The Instituto Pasteur.
    OchrePlaster = 11,
    WhiteMoulding = 12,
    /// The church of São Luís: rosy blocks, and the capitals.
    ChurchCourses = 13,
    ChurchMoulding = 14,
    Gilded = 15,
    /// The house of the sandwiches.
    WhitePlaster = 16,
    /// Polished slabs, beside the pyramid.
    BrownGranite = 17,
    /// The broadcaster: concrete cast in small forms, and its letters.
    Boards = 18,
    Letters = 19,
    /// Between the canopy of the shops and the louvres.
    BluePost = 20,
    /// The steel louvres of the mall.
    Slat = 21,
    /// The piers of the bank at the corner of the Rua Augusta.
    RosyGranite = 22,
    /// From 32 on, the Radial Leste. Palácio das Indústrias: rosy brick, pale stone in
    /// courses, its mouldings, brown brick, what is carved, and iron painted red.
    PalaceRose = 32,
    PalaceAshlar = 33,
    PalaceMoulding = 34,
    PalaceBrick = 35,
    PalaceCarved = 36,
    PalaceIron = 37,
    /// Matriz do Bom Jesus do Brás: grey render, its mouldings, the rosy doors, the
    /// capitals, the saints of the niches, Christ on the gable and a dome of tiles.
    MatrizRender = 38,
    MatrizMoulding = 39,
    MatrizPink = 40,
    MatrizGold = 41,
    MatrizSaint = 42,
    MatrizChrist = 43,
    MatrizDome = 44,
    /// Hospedaria dos Imigrantes.
    HostelCream = 45,
    HostelWhite = 46,
    /// Cotonifício Crespi, and the stadium behind it.
    MillBrick = 47,
    MillPale = 48,
    Maroon = 49,
    /// São José do Belém.
    BelemCream = 50,
    BelemRed = 51,
    /// From 56 on, Vila Madalena and Pinheiros. Igreja do Calvário: cream render, its
    /// white pilasters, the capitals and the plates in brown, its foot, and the piers
    /// of the belfry.
    CalvarioCream = 56,
    CalvarioWhite = 57,
    CalvarioBrown = 58,
    CalvarioFoot = 59,
    CalvarioRed = 60,
    /// Faculdade de Medicina: pale blocks, and what is cut in them.
    MedicinaPale = 61,
    MedicinaCut = 62,
    /// Matriz de Nossa Senhora do Ó: yellow render, its mouldings, the stone it stands
    /// on, the copper of the spire and the dome.
    FreguesiaYellow = 120,
    FreguesiaCream = 121,
    FreguesiaFoot = 122,
    FreguesiaSpire = 123,
    FreguesiaDome = 124,
}

/// `detail` of `Trim::Joinery`: what closes an opening. UV is metres from the middle
/// of its foot; the kind of building gives way to half of its width, of 32 to the
/// metre.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Leaf {
    /// Brown louvres, closed.
    Louvres = 0,
    /// Pale casements with small panes, a light behind.
    Casement = 1,
    /// A door of wrought iron over glass.
    Iron = 2,
    /// Nothing: a dark room.
    Open = 3,
    /// Panelled doors with a light over them.
    Wood = 4,
    /// Small panes behind an iron grille.
    Barred = 5,
    /// The coloured glass of a church.
    Stained = 6,
    /// The clear one of a shop, lit all night.
    Shop = 7,
}

/// `detail` of `Trim::Ornament`, carved in a panel. UV and width as in `Leaf`.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Carving {
    /// Rings with a cross in them, seen through, side by side.
    Rings = 0,
    /// A lozenge between scrolls.
    Lozenge = 1,
    /// A shell between leaves.
    Shell = 2,
    /// Garlands that hang from a knot.
    Garland = 3,
    /// Rays round a disc.
    Sun = 4,
}

/// What stands between the spears of a garden fence.
#[derive(Clone, Copy)]
pub enum Iron {
    /// Piers of stone, with a ball on those of a gate.
    Piers,
    /// Posts of cast iron, and how high it all is.
    Posts(f64),
}

#[derive(Debug, Clone, Copy)]
pub struct Wall {
    pub from: P2,
    pub way: P2,
    pub long: f64,
}

impl Wall {
    /// From its left end to its right one, as seen from outside.
    pub fn new(left: P2, right: P2) -> Self {
        Self {
            from: left,
            way: unit(sub(right, left)),
            long: dist(left, right),
        }
    }

    pub fn out(&self) -> P2 {
        [self.way[1], -self.way[0]]
    }

    pub fn at(&self, u: f64, y: f64, out: f64) -> P3 {
        let p = add(add(self.from, mul(self.way, u)), mul(self.out(), out));
        [p[0], y, p[1]]
    }

    pub fn normal(&self) -> P3 {
        let o = self.out();
        [o[0], 0.0, o[1]]
    }

    /// The four walls round a box, front, right, back and left.
    pub fn round(x: P2, z: P2) -> [Self; 4] {
        [
            Self::new([x[0], z[0]], [x[1], z[0]]),
            Self::new([x[1], z[0]], [x[1], z[1]]),
            Self::new([x[1], z[1]], [x[0], z[1]]),
            Self::new([x[0], z[1]], [x[0], z[0]]),
        ]
    }
}

/// A hole in a wall: its middle, half of its width, its foot, where its sides end and
/// how much its head rises over that.
#[derive(Debug, Clone, Copy)]
pub struct Hole {
    pub u: f64,
    pub half: f64,
    pub y: P2,
    pub rise: f64,
}

impl Hole {
    pub fn new(u: f64, half: f64, y: P2) -> Self {
        Self {
            u,
            half,
            y,
            rise: 0.0,
        }
    }

    pub fn arched(self, rise: f64) -> Self {
        Self { rise, ..self }
    }

    /// The head from left to right, `off` metres outside of the edge.
    fn head(&self, off: f64, steps: usize) -> Vec<P2> {
        if self.rise < 1e-6 {
            return vec![
                [self.u - self.half - off, self.y[1] + off],
                [self.u + self.half + off, self.y[1] + off],
            ];
        }
        (0..=steps)
            .map(|k| {
                let (s, c) = (k as f64 * PI / steps as f64).sin_cos();
                [
                    self.u - (self.half + off) * c,
                    self.y[1] + (self.rise + off) * s,
                ]
            })
            .collect()
    }

    fn top(&self) -> f64 {
        self.y[1] + self.rise
    }
}

/// How an opening is finished.
#[derive(Clone, Copy)]
pub struct Finish {
    pub leaf: Leaf,
    /// How deep it lies.
    pub deep: f64,
    /// Width of the moulding round it; none at 0.
    pub frame: f64,
    pub sill: bool,
}

impl Finish {
    pub fn of(leaf: Leaf) -> Self {
        Self {
            leaf,
            deep: 0.28,
            frame: 0.16,
            sill: true,
        }
    }

    pub fn bare(self) -> Self {
        Self {
            frame: 0.0,
            sill: false,
            ..self
        }
    }
}

impl Model<'_> {
    pub(super) fn dressed(&self, stone: Stone) -> [u8; 4] {
        self.trim(Trim::Masonry, stone as u8)
    }

    pub(super) fn sized(&self, trim: Trim, detail: u8, half: f64) -> [u8; 4] {
        let [seed, part, detail, _] =
            dressing::paint(self.landmark as u8, trim, detail, Kind::Landmark);
        let half = (half * 32.0).round().clamp(1.0, 255.0) as u8;
        [seed, part, detail, half]
    }

    /// A flat piece of a wall by its corners in `u` and `y`, UV in the same metres.
    pub(super) fn plate(&mut self, w: Wall, corners: &[P2], out: f64, color: [u8; 4]) {
        let n = w.normal();
        let v: Vec<_> = corners
            .iter()
            .map(|c| self.vertex(w.at(c[0], c[1], out), n, *c, color))
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(Surface::Trim, [v[0], v[k], v[k + 1]]);
        }
    }

    pub(super) fn oblong(&mut self, w: Wall, u: P2, y: P2, out: f64, color: [u8; 4]) {
        if u[1] - u[0] > 1e-3 && y[1] - y[0] > 1e-3 {
            let corners = [[u[0], y[0]], [u[1], y[0]], [u[1], y[1]], [u[0], y[1]]];
            self.plate(w, &corners, out, color);
        }
    }

    /// A box on a wall, without its back.
    pub(super) fn lump(&mut self, w: Wall, u: P2, y: P2, out: P2, color: [u8; 4]) {
        self.oblong(w, u, y, out[1], color);
        if !self.near {
            return;
        }
        let side = [w.way[0], 0.0, w.way[1]];
        for (u, turn) in [(u[0], -1.0), (u[1], 1.0)] {
            let cheek = [
                w.at(u, y[0], out[0]),
                w.at(u, y[0], out[1]),
                w.at(u, y[1], out[1]),
                w.at(u, y[1], out[0]),
            ];
            self.face(Surface::Trim, &cheek, side.map(|v| v * turn), color);
        }
        for (y, up) in [(y[0], -1.0), (y[1], 1.0)] {
            let lid = [
                w.at(u[0], y, out[0]),
                w.at(u[1], y, out[0]),
                w.at(u[1], y, out[1]),
                w.at(u[0], y, out[1]),
            ];
            self.face(Surface::Trim, &lid, [0.0, up, 0.0], color);
        }
    }

    /// What closes an opening, or a carving, in front of a wall.
    fn picture(&mut self, w: Wall, h: Hole, out: f64, trim: Trim, detail: u8) {
        let color = self.sized(trim, detail, h.half);
        let n = w.normal();
        let steps = if self.near { 10 } else { 4 };
        let mut rim = vec![[h.u - h.half, h.y[0]], [h.u + h.half, h.y[0]]];
        rim.extend(h.head(0.0, steps).into_iter().rev());
        let v: Vec<_> = rim
            .iter()
            .map(|p| self.vertex(w.at(p[0], p[1], out), n, [p[0] - h.u, p[1] - h.y[0]], color))
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(Surface::Trim, [v[0], v[k], v[k + 1]]);
        }
    }

    pub(super) fn carving(&mut self, w: Wall, h: Hole, out: f64, carving: Carving) {
        self.picture(w, h, out, Trim::Ornament, carving as u8);
    }

    /// A wall between two heights with openings side by side, from left to right.
    pub(super) fn pierced_wall(
        &mut self,
        w: Wall,
        u: P2,
        y: P2,
        holes: &[(Hole, Finish)],
        stones: [Stone; 2],
    ) {
        let [wall, moulding] = stones.map(|s| self.dressed(s));
        if !self.near {
            self.oblong(w, u, y, 0.0, wall);
            for (h, f) in holes {
                self.picture(w, *h, 0.04, Trim::Joinery, f.leaf as u8);
            }
            return;
        }
        let mut left = u[0];
        for (h, f) in holes {
            let edge = [h.u - h.half, h.u + h.half];
            self.oblong(w, [left, edge[0]], y, 0.0, wall);
            self.oblong(w, edge, [y[0], h.y[0]], 0.0, wall);
            let head = h.head(0.0, 10);
            for p in head.windows(2) {
                let piece = [p[0], p[1], [p[1][0], y[1]], [p[0][0], y[1]]];
                self.plate(w, &piece, 0.0, wall);
            }
            self.reveal(w, *h, f.deep, wall);
            if f.leaf != Leaf::Open || f.deep < 1.0 {
                self.picture(w, *h, -f.deep, Trim::Joinery, f.leaf as u8);
            }
            if f.frame > 0.0 {
                self.architrave(w, *h, [0.0, f.frame], 0.06, moulding);
                let key = [h.top() + 0.02, h.top() + f.frame + 0.14];
                self.lump(w, [h.u - 0.11, h.u + 0.11], key, [0.0, 0.13], moulding);
            }
            if f.sill {
                let wide = h.half + f.frame + 0.06;
                let y = [h.y[0] - 0.16, h.y[0]];
                self.lump(w, [h.u - wide, h.u + wide], y, [-f.deep, 0.14], moulding);
            }
            left = edge[1];
        }
        self.oblong(w, [left, u[1]], y, 0.0, wall);
    }

    /// The thickness of a wall seen in an opening.
    fn reveal(&mut self, w: Wall, h: Hole, deep: f64, color: [u8; 4]) {
        let mut rim = vec![[h.u - h.half, h.y[0]]];
        rim.extend(h.head(0.0, 10));
        rim.push([h.u + h.half, h.y[0]]);
        let middle = [h.u, (h.y[0] + h.top()) / 2.0];
        let n = rim.len();
        for k in 0..n {
            let (a, b) = (rim[k], rim[(k + 1) % n]);
            let inward = sub(middle, mul(add(a, b), 0.5));
            let toward = [w.way[0] * inward[0], inward[1], w.way[1] * inward[0]];
            let side = [
                w.at(a[0], a[1], 0.0),
                w.at(b[0], b[1], 0.0),
                w.at(b[0], b[1], -deep),
                w.at(a[0], a[1], -deep),
            ];
            self.face(Surface::Trim, &side, toward, color);
        }
    }

    /// A moulding round an opening, between two distances from its edge.
    fn architrave(&mut self, w: Wall, h: Hole, off: P2, out: f64, color: [u8; 4]) {
        let line = |off: f64| {
            let mut rim = vec![[h.u - h.half - off, h.y[0]]];
            rim.extend(h.head(off, 10));
            rim.push([h.u + h.half + off, h.y[0]]);
            rim
        };
        let (a, b) = (line(off[0]), line(off[1]));
        for k in 1..a.len() {
            self.plate(w, &[a[k - 1], a[k], b[k], b[k - 1]], out, color);
            let edge = [
                w.at(b[k - 1][0], b[k - 1][1], 0.0),
                w.at(b[k][0], b[k][1], 0.0),
                w.at(b[k][0], b[k][1], out),
                w.at(b[k - 1][0], b[k - 1][1], out),
            ];
            let away = sub(b[k], a[k]);
            let toward = [w.way[0] * away[0], away[1].max(0.01), w.way[1] * away[0]];
            self.face(Surface::Trim, &edge, toward, color);
        }
    }

    /// Mouldings round a box, each row between two heights and that far out.
    pub(super) fn mouldings(&mut self, x: P2, z: P2, rows: &[(P2, f64)], color: [u8; 4]) {
        for (y, out) in rows {
            // Only the cornices show from afar.
            if !self.near && *out < 0.3 && y[1] - y[0] < 0.5 {
                continue;
            }
            let (x, z) = ([x[0] - out, x[1] + out], [z[0] - out, z[1] + out]);
            for w in Wall::round(x, z) {
                self.oblong(w, [0.0, w.long], *y, 0.0, color);
            }
            for (y, up) in [(y[0], -1.0), (y[1], 1.0)] {
                let lid = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
                self.face(
                    Surface::Trim,
                    &lid.map(|p| [p[0], y, p[1]]),
                    [0.0, up, 0.0],
                    color,
                );
            }
        }
    }

    /// Brackets under a cornice, along one wall.
    pub(super) fn brackets(&mut self, w: Wall, u: P2, y: P2, out: f64, every: f64, color: [u8; 4]) {
        if !self.near {
            return;
        }
        let count = ((u[1] - u[0]) / every).round().max(1.0);
        for k in 0..=count as usize {
            let at = u[0] + (u[1] - u[0]) * k as f64 / count;
            let half = 0.085;
            let low = y[0] + (y[1] - y[0]) * 0.45;
            self.lump(w, [at - half, at + half], [low, y[1]], [0.0, out], color);
            self.lump(
                w,
                [at - half, at + half],
                [y[0], low],
                [0.0, out * 0.45],
                color,
            );
        }
    }

    /// A pillar or a pilaster on a square plan, with its base and its capital.
    pub(super) fn pillar(&mut self, c: P2, half: f64, y: P2, color: [u8; 4]) {
        let around = |r: f64| ([c[0] - r, c[0] + r], [c[1] - r, c[1] + r]);
        let (x, z) = around(half);
        self.cuboid(x, y, z, color);
        if self.near {
            for (r, y) in [
                (half * 1.28, [y[0], y[0] + 0.18]),
                (half * 1.12, [y[1] - 0.62, y[1] - 0.55]),
                (half * 1.18, [y[1] - 0.30, y[1] - 0.16]),
                (half * 1.42, [y[1] - 0.16, y[1]]),
            ] {
                let (x, z) = around(r);
                self.cuboid(x, y, z, color);
            }
        }
    }

    /// A balustrade of carved panels between piers, along a wall.
    pub(super) fn carved_parapet(&mut self, w: Wall, u: P2, y: f64, stone: Stone) {
        const TALL: f64 = 0.98;
        const PIER: f64 = 0.24;
        let color = self.dressed(stone);
        let lead = self.dressed(stone);
        let long = u[1] - u[0];
        let bays = (long / 2.5).round().max(1.0);
        let wide = long / bays;
        for k in 0..bays as usize {
            let a = u[0] + wide * k as f64;
            let inside = [a + PIER, a + wide - PIER];
            self.lump(w, [a, inside[0]], [y, y + TALL], [-0.30, 0.0], color);
            self.lump(w, [inside[1], a + wide], [y, y + TALL], [-0.30, 0.0], color);
            self.lump(w, inside, [y, y + 0.16], [-0.26, -0.04], color);
            self.lump(
                w,
                inside,
                [y + TALL - 0.14, y + TALL],
                [-0.26, -0.04],
                color,
            );
            let h = Hole::new(
                (inside[0] + inside[1]) / 2.0,
                (inside[1] - inside[0]) / 2.0,
                [y + 0.16, y + TALL - 0.14],
            );
            let carving = if k % 2 == 0 {
                Carving::Rings
            } else {
                Carving::Lozenge
            };
            self.carving(w, h, -0.10, carving);
            let back = Wall::new(
                add(add(w.from, mul(w.way, w.long)), mul(w.out(), -0.40)),
                add(w.from, mul(w.out(), -0.40)),
            );
            let seen = Hole {
                u: w.long - h.u,
                ..h
            };
            self.carving(back, seen, -0.20, carving);
        }
        self.lump(
            w,
            [u[0] - 0.05, u[1] + 0.05],
            [y + TALL, y + TALL + 0.09],
            [-0.36, 0.06],
            lead,
        );
    }

    /// A bar between two points, square across.
    pub(super) fn bar(&mut self, a: P3, b: P3, half: f64, color: [u8; 4]) {
        let along = unit3(minus(b, a));
        let side = if along[1].abs() > 0.95 {
            [1.0, 0.0, 0.0]
        } else {
            unit3([along[2], 0.0, -along[0]])
        };
        let up = super::cross3(along, side);
        let corner =
            |p: P3, i: f64, j: f64| [0, 1, 2].map(|k| p[k] + half * (side[k] * i + up[k] * j));
        const ROUND: [P2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        for k in 0..4 {
            let (p, q) = (ROUND[k], ROUND[(k + 1) % 4]);
            let out = [0, 1, 2].map(|n| side[n] * (p[0] + q[0]) + up[n] * (p[1] + q[1]));
            let face = [
                corner(a, p[0], p[1]),
                corner(a, q[0], q[1]),
                corner(b, q[0], q[1]),
                corner(b, p[0], p[1]),
            ];
            self.face(Surface::Trim, &face, out, color);
        }
    }

    /// `mansard` with leads on its edges and a little curve at the foot.
    pub(super) fn leaded_roof(&mut self, x: P2, z: P2, y: f64, rise: f64, inset: f64, tile: Trim) {
        let foot = 0.22;
        self.mansard(x, z, y, rise * foot, inset * 0.42, tile);
        let i = inset * 0.42;
        let (x1, z1) = ([x[0] + i, x[1] - i], [z[0] + i, z[1] - i]);
        let (y1, rest) = (y + rise * foot, inset - i);
        self.mansard(x1, z1, y1, rise * (1.0 - foot), rest, tile);
        if !self.near {
            return;
        }
        let lead = self.dressed(Stone::Lead);
        let ring = |x: P2, z: P2, i: f64, y: f64| {
            [
                [x[0] + i, y, z[0] + i],
                [x[1] - i, y, z[0] + i],
                [x[1] - i, y, z[1] - i],
                [x[0] + i, y, z[1] - i],
            ]
        };
        let (low, middle) = (ring(x, z, 0.0, y), ring(x1, z1, 0.0, y1));
        let high = ring(x1, z1, rest, y + rise);
        for k in 0..4 {
            self.bar(low[k], middle[k], 0.07, lead);
            self.bar(middle[k], high[k], 0.07, lead);
            self.bar(high[k], high[(k + 1) % 4], 0.12, lead);
        }
    }

    /// A window that stands on a roof, under a round head with a ball on it. `w` is a
    /// wall as wide as the window whose foot is at `y`, and `deep` how far back it goes.
    pub(super) fn dormer(&mut self, w: Wall, y: f64, tall: f64, deep: f64, stone: Stone) {
        let color = self.dressed(stone);
        let wide = w.long;
        let half = wide / 2.0;
        let h = Hole::new(half, half * 0.52, [y + 0.12, y + tall - 0.25]);
        let finish = Finish {
            leaf: Leaf::Casement,
            deep: 0.16,
            frame: 0.0,
            sill: false,
        };
        self.pierced_wall(
            w,
            [0.0, wide],
            [y, y + tall],
            &[(h, finish)],
            [stone, stone],
        );
        let lead = self.dressed(Stone::Lead);
        for (u, turn) in [(0.0, -1.0), (wide, 1.0)] {
            let cheek = [
                w.at(u, y, 0.0),
                w.at(u, y, -deep),
                w.at(u, y + tall, -deep),
                w.at(u, y + tall, 0.0),
            ];
            let out = [w.way[0] * turn, 0.0, w.way[1] * turn];
            self.face(Surface::Trim, &cheek, out, color);
        }
        let ledge = [y + tall, y + tall + 0.12];
        self.lump(w, [-0.12, wide + 0.12], ledge, [-deep, 0.12], color);
        let steps = if self.near { 8 } else { 4 };
        let arch = |r: f64, k: usize| {
            let (s, c) = (k as f64 * PI / steps as f64).sin_cos();
            [half - r * c, ledge[1] + r * 0.72 * s]
        };
        for k in 0..steps {
            let (a, b) = (arch(half, k), arch(half, k + 1));
            self.plate(w, &[[half, ledge[1]], b, a], 0.02, color);
            let out = [
                w.way[0] * (a[0] + b[0] - wide),
                1.0,
                w.way[1] * (a[0] + b[0] - wide),
            ];
            let top = [
                w.at(a[0], a[1], 0.10),
                w.at(b[0], b[1], 0.10),
                w.at(b[0], b[1], -deep),
                w.at(a[0], a[1], -deep),
            ];
            self.face(Surface::Trim, &top, out, lead);
        }
        if self.near {
            let at = w.at(half, 0.0, -0.05);
            let foot = ledge[1] + half * 0.72;
            let ball = [
                [0.05, foot],
                [0.05, foot + 0.10],
                [0.11, foot + 0.18],
                [0.09, foot + 0.28],
                [0.0, foot + 0.33],
            ];
            self.lathe([at[0], at[2]], &ball, 8, color);
        }
    }

    /// Iron on the edge of a roof: posts with points and a rail.
    pub(super) fn cresting(&mut self, w: Wall, y: f64, tall: f64) {
        let iron = self.trim(Trim::Metal, 0);
        let count = (w.long / 0.22).round().max(2.0) as usize;
        for k in 0..=count {
            let u = w.long * k as f64 / count as f64;
            let high = if k % 2 == 0 { tall } else { tall * 0.72 };
            self.bar(w.at(u, y, 0.0), w.at(u, y + high, 0.0), 0.014, iron);
        }
        for up in [0.12, 0.55] {
            let y = y + tall * up;
            self.bar(w.at(0.0, y, 0.0), w.at(w.long, y, 0.0), 0.018, iron);
        }
    }

    /// Steps down from a floor, in front of a wall.
    pub(super) fn stoop(&mut self, w: Wall, u: P2, y: f64, stone: Stone) {
        let color = self.dressed(stone);
        let count = (y / 0.17).round().max(1.0);
        for k in 0..count as usize {
            let top = y * (count - k as f64) / (count + 1.0);
            let out = 0.32 * k as f64;
            self.lump(w, u, [-0.6, top], [out, out + 0.32], color);
        }
    }

    /// Iron spears on a low wall in front of a garden, between the posts of `iron`. A
    /// gate is its middle along the wall, half of its width and whether it stands open.
    pub(super) fn garden_fence(
        &mut self,
        w: Wall,
        gates: &[(f64, f64, bool)],
        looks: [Stone; 2],
        iron: Iron,
    ) {
        const PIER_M: f64 = 6.2;
        if !self.near {
            return;
        }
        let [plinth, light] = looks.map(|s| self.dressed(s));
        let (wall, tall) = match iron {
            Iron::Piers => ([-1.2, 0.62], 2.25),
            Iron::Posts(tall) => ([-1.2, 0.34], tall),
        };
        let mut from = 0.0;
        let ends = gates
            .iter()
            .map(|(u, half, _)| [u - half - 0.35, u + half + 0.35])
            .chain([[w.long, w.long]]);
        for [to, next] in ends {
            let thick = [-0.32, 0.0];
            self.lump(w, [from, to], wall, thick, plinth);
            self.back(w, [from, to], wall, thick[0], plinth);
            let cap = [wall[1], wall[1] + 0.09];
            self.lump(w, [from, to], cap, [-0.37, 0.05], light);
            self.back(w, [from, to], cap, -0.37, light);
            self.spears(w, [from, to], [cap[1], tall], -0.16);
            let start = w.at(from, 0.0, 0.0);
            let stretch = Wall {
                from: [start[0], start[2]],
                long: to - from,
                ..w
            };
            self.stop(stretch, [-0.5, tall]);
            let count = ((to - from) / PIER_M).round().max(1.0) as usize;
            for k in 1..count {
                let u = from + (to - from) * k as f64 / count as f64;
                self.fence_post(w, u, false, tall, iron, light);
            }
            from = next;
        }
        for (u, half, open) in gates {
            for way in [-1.0, 1.0] {
                self.fence_post(w, u + way * (half + 0.35), true, tall, iron, light);
                if *open {
                    // The leaf stands along the way in.
                    let hinge = u + way * half;
                    let leaf = [-0.3, -0.3 - half].map(|out| w.at(hinge, 0.0, out));
                    let leaf = Wall::new([leaf[0][0], leaf[0][2]], [leaf[1][0], leaf[1][2]]);
                    self.spears(leaf, [0.0, leaf.long], [0.08, tall + 0.1], 0.0);
                }
            }
            if !*open {
                self.spears(w, [u - half, u + half], [0.08, tall + 0.1], -0.16);
                let c = w.at(u - half, 0.0, 0.0);
                let shut = Wall {
                    from: [c[0], c[2]],
                    long: 2.0 * half,
                    ..w
                };
                self.stop(shut, [-0.5, tall]);
            }
        }
    }

    /// What holds a fence, taller beside a gate.
    fn fence_post(&mut self, w: Wall, u: f64, gate: bool, tall: f64, iron: Iron, light: [u8; 4]) {
        let c = w.at(u, 0.0, -0.16);
        let c = [c[0], c[2]];
        match iron {
            Iron::Piers if gate => {
                self.gate_post(w, u, 0.36, 2.75, light);
                let ball = [
                    [0.12, 2.87],
                    [0.10, 2.97],
                    [0.21, 3.05],
                    [0.26, 3.20],
                    [0.21, 3.35],
                    [0.0, 3.46],
                ];
                self.lathe(c, &ball, 14, light);
            }
            Iron::Piers => self.gate_post(w, u, 0.24, tall + 0.05, light),
            Iron::Posts(_) => {
                let black = self.trim(Trim::Metal, 0);
                let (r, high) = if gate {
                    (0.09, tall + 0.35)
                } else {
                    (0.05, tall + 0.1)
                };
                let post = [
                    [r * 1.5, 0.0],
                    [r * 1.5, 0.3],
                    [r, 0.36],
                    [r, high],
                    [r * 1.5, high + 0.05],
                    [r * 0.6, high + 0.12],
                    [r * 1.3, high + 0.2],
                    [0.0, high + 0.42],
                ];
                self.lathe(c, &post, 8, black);
            }
        }
    }

    /// The face of a `lump` that looks away from the street.
    pub(super) fn back(&mut self, w: Wall, u: P2, y: P2, out: f64, color: [u8; 4]) {
        let face = [
            w.at(u[0], y[0], out),
            w.at(u[1], y[0], out),
            w.at(u[1], y[1], out),
            w.at(u[0], y[1], out),
        ];
        self.face(Surface::Trim, &face, w.normal().map(|v| -v), color);
    }

    fn gate_post(&mut self, w: Wall, u: f64, half: f64, tall: f64, color: [u8; 4]) {
        let around = [-0.16 - half, -0.16 + half];
        self.lump(w, [u - half, u + half], [-1.2, tall], around, color);
        self.back(w, [u - half, u + half], [-1.2, tall], around[0], color);
        let cap = [tall, tall + 0.12];
        let wide = half + 0.07;
        let around = [-0.16 - wide, -0.16 + wide];
        self.lump(w, [u - wide, u + wide], cap, around, color);
        self.back(w, [u - wide, u + wide], cap, around[0], color);
    }

    pub(super) fn spears(&mut self, w: Wall, u: P2, y: P2, out: f64) {
        const POINTED_BARS: u8 = 1;
        let color = self.trim(Trim::Metal, POINTED_BARS);
        let n = w.normal();
        let v = [[u[0], y[0]], [u[1], y[0]], [u[1], y[1]], [u[0], y[1]]]
            .map(|c| self.vertex(w.at(c[0], c[1], out), n, [c[0], c[1] - y[0]], color));
        for t in quad(v) {
            self.block.draw(Surface::Bars, t);
        }
    }

    /// An upright wall for the cars only.
    pub(super) fn stop(&mut self, w: Wall, y: P2) {
        if !self.near {
            return;
        }
        let n = w.normal();
        let color = self.dressed(Stone::Plinth);
        let v = [
            w.at(0.0, y[0], 0.0),
            w.at(w.long, y[0], 0.0),
            w.at(w.long, y[1], 0.0),
            w.at(0.0, y[1], 0.0),
        ]
        .map(|p| self.vertex(p, n, [0.0; 2], color));
        for t in quad(v) {
            self.block.collide(Surface::Facade, t);
        }
    }
}
