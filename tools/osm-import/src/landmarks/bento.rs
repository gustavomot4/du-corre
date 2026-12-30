//! Mosteiro de São Bento de São Paulo, by Richard Berndl, 1910 to 1922: the college
//! with its curved gables on the corner, the long wing of render and terracotta, the
//! wing beside the church, and the trench of the metro on the square before them. The
//! church is in `abbey.rs`. Outline of the map; heights and windows from photographs
//! that were only looked at (docs/mapa.md). Materials in `bento_looks.gdshaderinc`:
//! change both together.

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model, P3};
use crate::bento;
use crate::buildings::Body;
use crate::geo::{P2, add, lerp, mul, right, sub};
use crate::ground::KERB_M;
use crate::terrain::Terrain;

const RENDER: u8 = 100;
pub(super) const GRANITE: u8 = 101;
pub(super) const STONE: u8 = 102;
pub(super) const SLABS: u8 = 103;
pub(super) const CLAY: u8 = 104;
pub(super) const GOLD: u8 = 105;
pub(super) const LEADED: u8 = 106;
const FLOOR: u8 = 107;
const PANES: u8 = 108;
pub(super) const TILE: u8 = 22;
const CONCRETE: u8 = 32;
const DARK: u8 = 33;
const STEEL: u8 = 17;
const WHITE_ROOF: u8 = 68;

/// The eaves of the wings, and the top of the balustrade beside the church.
const EAVES: f64 = 16.2;
const RAIL: f64 = 16.5;
pub(super) const TOP: f64 = 16.2;
/// The college: its side, its cornice and the top of its attic.
const SIDE: f64 = 15.0;
const CORNICE: f64 = 17.2;
const ATTIC: f64 = 20.6;
/// The front: the college, six bays, and the wing beside the church.
const BAYS: P2 = [SIDE, 37.4];
const FRONT: f64 = 50.2;
/// How far back the western wing goes.
const DEEP: f64 = 42.6;

/// What is seen in a hole of a wall.
#[derive(Clone, Copy)]
pub(super) enum Pane {
    /// The picture of its own lace.
    Laced,
    /// Leaded glass, or whatever else it is of.
    Of(u8),
}

fn hole(u: f64, half: f64, y: P2, lace: Lace) -> Window {
    Window {
        u,
        half,
        y,
        deep: 0.32,
        lace,
    }
}

impl Model<'_> {
    fn frame_of_bento(&mut self, terrain: &Terrain) {
        self.f = Frame {
            corner: bento::CORNER,
            x: bento::ALONG,
            z: bento::IN,
            size: [1.0, 1.0],
            y: terrain.height(bento::on_map([40.0, -3.0])) + KERB_M,
        };
    }

    /// The frame, and the foot of the walls below the street.
    pub(super) fn stand_on_largo(&mut self, body: &Body, terrain: &Terrain) -> f64 {
        self.frame_of_bento(terrain);
        (body.foot - self.f.y).min(0.0) - 0.8
    }

    /// A wall with holes side by side, their sides and what is seen in them.
    pub(super) fn holed(&mut self, p: Place, u: P2, y: P2, holes: &[Window], pane: Pane) {
        if !self.near {
            self.sheet(p, u, y, 0.0);
            let wall = self.finish;
            self.of(LEADED);
            for w in holes.iter().filter(|w| w.half > 0.4) {
                let top = w.y[1] + 0.7 * w.half;
                self.sheet(p, [w.u - w.half, w.u + w.half], [w.y[0], top], 0.05);
            }
            self.of(wall);
            return;
        }
        let wall = self.finish;
        let steps = self.arc_steps();
        for (k, w) in holes.iter().enumerate() {
            let a = if k == 0 {
                u[0]
            } else {
                f64::midpoint(holes[k - 1].u, w.u)
            };
            let b = holes
                .get(k + 1)
                .map_or(u[1], |next| f64::midpoint(w.u, next.u));
            let (l, r) = (w.u - w.half, w.u + w.half);
            self.sheet(p, [a, l], y, 0.0);
            self.sheet(p, [r, b], y, 0.0);
            if w.y[0] > y[0] {
                self.sheet(p, [l, r], [y[0], w.y[0]], 0.0);
            }
            let head = w.head(0.0, steps);
            for e in head.windows(2) {
                self.slabs(p, &[e[0], e[1], [e[1][0], y[1]], [e[0][0], y[1]]], 0.0);
            }
            let mut rim = vec![[l, w.y[0]]];
            rim.extend(head.iter().copied());
            rim.extend([[r, w.y[0]], [l, w.y[0]]]);
            let middle = [w.u, f64::midpoint(w.y[0], w.y[1])];
            let stone = self.stone();
            for e in rim.windows(2) {
                let toward = sub(middle, lerp(e[0], e[1], 0.5));
                let toward = [p.u[0] * toward[0], toward[1], p.u[1] * toward[0]];
                let side = [(e[0], 0.0), (e[1], 0.0), (e[1], -w.deep), (e[0], -w.deep)]
                    .map(|(c, out)| p.at(c[0], c[1], out));
                self.face(Surface::Trim, &side, toward, stone);
            }
            match pane {
                Pane::Laced => self.lace(p, *w, -w.deep),
                Pane::Of(finish) => {
                    let mut glass = vec![[l, w.y[0]]];
                    glass.extend(head);
                    glass.push([r, w.y[0]]);
                    self.of(finish).slabs(p, &glass, -w.deep);
                    self.of(wall);
                }
            }
        }
    }

    pub(super) fn monastery(&mut self, body: &Body, terrain: &Terrain) {
        let low = self.stand_on_largo(body, terrain);
        let (front, _) = Place::between([0.0, 0.0], [FRONT, 0.0]);
        let (west, _) = Place::between([0.0, DEEP], [0.0, 0.0]);
        self.bento_college(front, low, true);
        self.bento_college(west.moved(DEEP - SIDE, 0.0), low, false);
        self.bento_bays(front, BAYS, 6, low);
        self.bento_bays(west, [0.0, DEEP - SIDE], 7, low);
        self.beside_the_church(front, low);
        // The attic of the college over the roofs of the wings.
        self.of(RENDER);
        for (a, b) in [([SIDE, 0.0], [SIDE, SIDE]), ([SIDE, SIDE], [0.0, SIDE])] {
            let (p, long) = Place::between(a, b);
            self.sheet(p, [0.0, long], [EAVES - 1.0, ATTIC], 0.0);
        }
        self.backs(low);
        self.courts(low);
        self.roofs_of_tile();
        self.trench(terrain);
        self.rail_of_the_square(terrain);
    }

    /// One face of the college: loggias between windows, an attic and a curved gable.
    fn bento_college(&mut self, p: Place, low: f64, portal: bool) {
        let m = SIDE / 2.0;
        self.of(RENDER);
        let panes = |u: f64, y: P2| hole(u, 0.5, y, Lace::Panes);
        for (y, sill, spring) in [
            ([low, 6.0], 1.9, 4.1),
            ([6.0, 11.4], 7.4, 9.3),
            ([11.4, CORNICE], 12.6, 14.5),
        ] {
            for (u, at) in [([0.0, m - 3.0], m - 5.3), ([m + 3.0, SIDE], m + 5.3)] {
                self.of(RENDER);
                self.holed(p, u, y, &[panes(at, [sill, spring])], Pane::Laced);
            }
        }
        // The two loggias, one over the other, and the reliefs between them.
        let deep = |u: f64, y: P2| Window {
            deep: 1.0,
            ..hole(u, 0.74, y, Lace::Panes)
        };
        let middle = [m - 3.0, m + 3.0];
        let three = |y: P2| [-1.86, 0.0, 1.86].map(|d| deep(m + d, y));
        self.of(RENDER);
        self.sheet(p, middle, [low, 7.2], 0.0);
        self.holed(p, middle, [7.2, 11.0], &three([7.5, 9.6]), Pane::Laced);
        self.sheet(p, middle, [11.0, 12.7], 0.0);
        self.holed(
            p,
            middle,
            [12.7, CORNICE],
            &three([12.9, 14.7]),
            Pane::Laced,
        );
        self.attic(p);
        if portal {
            self.portal_of_the_college(p, low);
        } else {
            self.of(RENDER);
            self.holed(
                p.moved(0.0, 0.03),
                middle,
                [low, 6.0],
                &[-1.86, 0.0, 1.86].map(|d| hole(m + d, 0.55, [1.7, 3.9], Lace::Panes)),
                Pane::Laced,
            );
            self.of(STONE);
            self.block_on(p, [m - 3.4, m + 3.4], [6.1, 6.4], [0.0, 1.35]);
            if self.near {
                let (a, b) = (p.at(m - 3.3, 0.0, 1.2), p.at(m + 3.3, 0.0, 1.2));
                self.balustrade([a[0], a[2]], [b[0], b[2]], 6.4);
                for d in [-3.2, -1.1, 1.1, 3.2] {
                    self.block_on(p, [m + d - 0.15, m + d + 0.15], [6.4, 7.4], [1.0, 1.32]);
                    self.block_on(p, [m + d - 0.2, m + d + 0.2], [5.3, 6.1], [0.0, 0.7]);
                }
            }
        }
        if !self.near {
            return;
        }
        self.of(CLAY);
        for d in [-1.86, 0.0, 1.86] {
            self.block_on(p, [m + d - 0.72, m + d + 0.72], [11.2, 12.5], [0.0, 0.07]);
            self.bento_rosette(p, [m + d, 11.85], 0.52);
        }
        let clay = self.stone();
        for d in [-0.93, 0.93] {
            for y in [[7.5, 9.6], [12.9, 14.7]] {
                let (a, b) = (p.at(m + d, y[0], -0.2), p.at(m + d, y[1], -0.2));
                self.limb(a, b, [0.17, 0.15], 8, clay);
            }
        }
        for d in [-5.3, 5.3] {
            for y in [6.1, 11.2] {
                self.bento_rosette(p, [m + d, y], 0.34);
            }
        }
        self.of(RENDER);
        for d in [-7.2, -4.0, -3.3, 3.3, 4.0, 7.2] {
            self.block_on(
                p,
                [m + d - 0.24, m + d + 0.24],
                [low, CORNICE - 0.7],
                [0.0, 0.2],
            );
        }
        self.of(STONE);
        self.block_on(p, [0.0, SIDE], [low, 0.9], [0.0, 0.28]);
    }

    /// A flower of terracotta on the wall.
    fn bento_rosette(&mut self, p: Place, [u, y]: P2, r: f64) {
        self.of(CLAY);
        self.ring(p, [u, y], [0.7 * r, r], [0.0, 0.1]);
        let clay = self.stone();
        for k in 0..5 {
            let (s, c) = (std::f64::consts::TAU * f64::from(k) / 5.0).sin_cos();
            let end = p.at(u + 0.7 * r * c, y + 0.7 * r * s, 0.05);
            self.limb(p.at(u, y, 0.09), end, [0.16 * r, 0.1 * r], 4, clay);
        }
    }

    fn attic(&mut self, p: Place) {
        let m = SIDE / 2.0;
        self.of(RENDER);
        let small = |d: f64| hole(m + d, 0.36, [18.0, 18.9], Lace::Panes);
        let square = |d: f64| Window {
            deep: 0.25,
            ..hole(m + d, 0.34, [18.2, 19.0], Lace::Sashes)
        };
        let row = [
            square(-5.3),
            small(-1.4),
            small(0.0),
            small(1.4),
            square(5.3),
        ];
        self.holed(p, [0.0, SIDE], [CORNICE, ATTIC], &row, Pane::Of(PANES));
        for (y, out) in [
            ([CORNICE - 0.55, CORNICE - 0.2], 0.3),
            ([CORNICE - 0.2, CORNICE + 0.12], 0.55),
            ([ATTIC - 0.5, ATTIC - 0.2], 0.25),
            ([ATTIC - 0.2, ATTIC + 0.1], 0.5),
        ] {
            self.block_on(p, [-out, SIDE + out], y, [-0.3, out]);
        }
        // The curve over the middle, and the round relief in it.
        const HALF: f64 = 3.5;
        const RISE: f64 = 2.75;
        let steps = if self.near { 14 } else { 4 };
        let arc = |k: usize, up: f64| {
            let a = std::f64::consts::PI * k as f64 / steps as f64;
            [m - (HALF + up) * a.cos(), ATTIC + (RISE + up) * a.sin()]
        };
        let skin = self.stone();
        for k in 0..steps {
            let (a, b) = (arc(k, 0.0), arc(k + 1, 0.0));
            self.slabs(p, &[a, [a[0], ATTIC], [b[0], ATTIC], b], 0.12);
            let (c, d) = (arc(k + 1, 0.3), arc(k, 0.3));
            self.slabs(p, &[a, b, c, d], 0.42);
            self.of(TILE);
            let tiles = self.stone();
            let up = lerp(c, d, 0.5);
            let toward = [
                p.u[0] * (up[0] - m) / HALF,
                (up[1] - ATTIC) / RISE,
                p.u[1] * (up[0] - m) / HALF,
            ];
            let lid =
                [(d, 0.42), (c, 0.42), (c, -4.0), (d, -4.0)].map(|(c, o)| p.at(c[0], c[1], o));
            self.shell(&lid, toward, tiles);
            self.of(RENDER);
            if self.near {
                let under = [(a, 0.42), (b, 0.42), (b, 0.0), (a, 0.0)];
                let under = under.map(|(c, o)| p.at(c[0], c[1], o));
                self.face(Surface::Trim, &under, toward.map(|v| -v), skin);
            }
        }
        if !self.near {
            return;
        }
        let c = [m, ATTIC + 1.25];
        let q = p.moved(0.0, 0.12);
        self.of(GOLD);
        self.ring(q, c, [0.86, 1.02], [0.0, 0.16]);
        let gold = self.stone();
        for k in 0..8 {
            let (s, co) = (std::f64::consts::TAU * f64::from(k) / 8.0).sin_cos();
            let (a, b) = ([0.2, 0.2], [0.8, 0.8]);
            self.limb(
                q.at(c[0] + a[0] * co, c[1] + a[1] * s, 0.04),
                q.at(c[0] + b[0] * co, c[1] + b[1] * s, 0.02),
                [0.13, 0.05],
                4,
                gold,
            );
        }
        self.ring(q, c, [0.1, 0.34], [0.0, 0.14]);
    }

    /// Three arches of stone before the door, the names over them and a mast each side.
    fn portal_of_the_college(&mut self, p: Place, low: f64) {
        const OUT: f64 = 1.3;
        let m = SIDE / 2.0;
        let q = p.moved(0.0, OUT);
        self.of(STONE);
        let arches = [-1.9, 0.0, 1.9].map(|d| Window {
            deep: 0.45,
            ..hole(m + d, 0.8, [0.3, 3.3], Lace::Gate)
        });
        self.holed(q, [m - 3.0, m + 3.0], [low, 5.0], &arches, Pane::Laced);
        for side in [-3.45, 3.45] {
            self.block_on(
                p,
                [m + side - 0.45, m + side + 0.45],
                [low, 5.0],
                [0.0, OUT + 0.12],
            );
        }
        self.block_on(p, [m - 4.0, m + 4.0], [5.0, 5.3], [0.0, OUT + 0.3]);
        self.block_on(p, [m - 3.9, m + 3.9], [5.3, 6.85], [0.0, OUT + 0.1]);
        self.block_on(p, [m - 4.05, m + 4.05], [6.85, 7.15], [0.0, OUT + 0.4]);
        self.firm_box(p, [m - 3.9, m + 3.9], [low, 4.0], OUT);
        if !self.near {
            return;
        }
        for d in [-2.8, -0.95, 0.95, 2.8] {
            self.block_on(p, [m + d - 0.2, m + d + 0.2], [4.4, 5.0], [OUT, OUT + 0.4]);
        }
        let stone = self.stone();
        for d in [-0.95, 0.95] {
            let c = q.at(m + d, 0.0, 0.1);
            let shape = [
                [0.24, 0.0],
                [0.24, 0.35],
                [0.17, 0.45],
                [0.15, 2.8],
                [0.26, 3.2],
                [0.26, 3.4],
            ];
            self.lathe([c[0], c[2]], &shape, 10, stone);
        }
        self.of(GOLD);
        let plate = p.moved(0.0, OUT + 0.13);
        self.letters(plate, "FACULDADE DE SÃO BENTO", m, 6.18, 0.40);
        self.letters(plate, "COLÉGIO DE SÃO BENTO", m, 5.50, 0.40);
        self.of(STEEL);
        let steel = self.stone();
        for d in [-2.6, 0.0, 2.6] {
            let (a, b) = (p.at(m + d, 7.1, OUT), p.at(m + d, 9.9, OUT + 1.7));
            self.limb(a, b, [0.05, 0.03], 5, steel);
        }
    }

    /// Hard to a wheel and never seen: the front and the sides of a box on a wall.
    pub(super) fn firm_box(&mut self, p: Place, u: P2, y: P2, out: f64) {
        let side = [p.u[0], 0.0, p.u[1]];
        for (a, b, toward) in [
            ([u[0], out], [u[1], out], p.out()),
            ([u[0], 0.0], [u[0], out], side.map(|v| -v)),
            ([u[1], 0.0], [u[1], out], side),
        ] {
            let wall = [
                p.at(a[0], y[0], a[1]),
                p.at(b[0], y[0], b[1]),
                p.at(b[0], y[1], b[1]),
                p.at(a[0], y[1], a[1]),
            ];
            self.firm(Surface::Concrete, wall, toward);
        }
    }

    /// The long wing: a wide window below and pairs of arched ones over it.
    fn bento_bays(&mut self, p: Place, u: P2, count: usize, low: f64) {
        let bay = (u[1] - u[0]) / count as f64;
        for k in 0..count {
            let l = u[0] + bay * k as f64;
            let m = l + bay / 2.0;
            let strip = [l, l + bay];
            self.of(RENDER);
            let wide = hole(m, 1.02, [1.7, 3.5], Lace::Panes);
            self.holed(p, strip, [low, 5.0], &[wide], Pane::Of(PANES));
            let pair = |y: P2| [-0.72, 0.72].map(|d| hole(m + d, 0.44, y, Lace::Panes));
            self.of(RENDER);
            self.holed(p, strip, [5.0, 10.0], &pair([6.8, 8.9]), Pane::Laced);
            self.holed(p, strip, [10.0, EAVES], &pair([11.7, 13.6]), Pane::Laced);
            if !self.near {
                continue;
            }
            for d in [-0.34, 0.34] {
                let head = 3.5 + (1.02_f64 * 1.02 - d * d).sqrt();
                self.block_on(p, [m + d - 0.09, m + d + 0.09], [1.7, head], [-0.3, -0.04]);
            }
            for d in [-0.72, 0.72] {
                for y in [6.55, 11.45] {
                    self.block_on(p, [m + d - 0.55, m + d + 0.55], [y, y + 0.2], [0.0, 0.14]);
                }
            }
            self.block_on(p, [l - 0.22, l + 0.22], [low, 15.4], [0.0, 0.17]);
            self.of(CLAY);
            self.block_on(p, [m - 0.36, m + 0.36], [5.15, 5.85], [0.0, 0.08]);
            self.bento_rosette(p, [m, 15.0], 0.24);
            for d in [-0.72, 0.72] {
                self.bento_rosette(p, [m + d, 10.55], 0.22);
            }
        }
        self.of(RENDER);
        self.block_on(p, [u[1] - 0.22, u[1]], [low, 15.4], [0.0, 0.17]);
        self.block_on(p, u, [15.4, 15.75], [0.0, 0.25]);
        self.block_on(p, u, [15.75, EAVES], [-0.4, 0.55]);
        self.of(STONE);
        self.block_on(p, u, [low, 0.9], [0.0, 0.24]);
    }

    /// Between the long wing and the church: a tall bay of granite with a small spire,
    /// a balcony of stone over the door and a balustrade over the cornice.
    fn beside_the_church(&mut self, p: Place, low: f64) {
        let [l, r] = [BAYS[1], FRONT];
        const TALL: P2 = [38.0, 41.6];
        self.of(RENDER);
        self.sheet(p, [l, 42.0], [low, EAVES], 0.0);
        let u = [42.0, r];
        let at = [43.3, 46.05, 48.8];
        let ground = [
            hole(at[0], 0.5, [1.5, 2.6], Lace::Panes),
            hole(at[1], 0.95, [0.2, 2.4], Lace::Panes),
            hole(at[2], 0.5, [1.5, 2.6], Lace::Panes),
        ];
        self.holed(p, u, [low, 5.0], &ground, Pane::Of(PANES));
        if self.near {
            let door = Window {
                lace: Lace::Panels,
                ..ground[1]
            };
            self.lace(p, door, -0.3);
        }
        for y in [[5.0, 10.4], [10.4, EAVES]] {
            let row: Vec<Window> = at
                .iter()
                .flat_map(|m| [-0.55, 0.55].map(|d| m + d))
                .map(|m| hole(m, 0.4, [y[0] + 1.4, y[0] + 4.0], Lace::Sashes))
                .collect();
            self.of(RENDER);
            self.holed(p, u, y, &row, Pane::Laced);
        }
        self.of(STONE);
        self.block_on(p, [l, r], [low, 0.9], [0.0, 0.24]);
        self.block_on(p, [41.9, 50.0], [5.0, 5.3], [0.0, 1.1]);
        self.block_on(p, [44.6, 47.5], [5.0, 5.3], [0.0, 1.6]);
        self.block_on(p, [l, r], [15.3, 15.7], [0.0, 0.3]);
        self.block_on(p, [l, r], [15.7, RAIL], [-0.5, 0.65]);
        // The tall bay: three slits of glass.
        let q = p.moved(0.0, 0.75);
        let long = f64::midpoint(TALL[0], TALL[1]);
        let slits = [-1.08, 0.0, 1.08].map(|d| Window {
            deep: 0.4,
            ..hole(long + d, 0.36, [4.9, 14.2], Lace::Panes)
        });
        self.of(STONE);
        self.holed(q, TALL, [4.4, 15.6], &slits, Pane::Of(PANES));
        self.block_on(p, TALL, [4.4, 4.5], [0.0, 0.75]);
        for side in [
            [TALL[0] - 0.02, TALL[0] + 0.3],
            [TALL[1] - 0.3, TALL[1] + 0.02],
        ] {
            self.block_on(p, side, [3.9, 15.6], [0.0, 0.85]);
        }
        self.block_on(p, [TALL[0] - 0.1, TALL[1] + 0.1], [15.6, 16.6], [-0.5, 1.0]);
        self.little_spire(p.at(long, 0.0, -0.3));
        if !self.near {
            return;
        }
        for (k, y) in [3.9, 3.4, 2.9].into_iter().enumerate() {
            let k = k as f64;
            self.block_on(
                p,
                [TALL[0] + 0.35 * k, TALL[1] - 0.35 * k],
                [y, y + 0.5],
                [0.0, 0.75 - 0.22 * k],
            );
        }
        for m in at {
            for side in [-1.05, 1.05] {
                self.block_on(
                    p,
                    [m + side - 0.08, m + side + 0.08],
                    [6.3, 14.6],
                    [0.0, 0.1],
                );
            }
            for y in [9.1, 14.5] {
                self.block_on(p, [m - 1.1, m + 1.1], [y, y + 0.18], [0.0, 0.16]);
            }
        }
        for (a, b, out) in [(42.0, 44.6, 1.0), (44.6, 47.5, 1.5), (47.5, 49.9, 1.0)] {
            let (from, to) = (p.at(a, 0.0, out), p.at(b, 0.0, out));
            self.balustrade([from[0], from[2]], [to[0], to[2]], 5.3);
            for u in [a, b] {
                self.block_on(
                    p,
                    [u - 0.17, u + 0.17],
                    [5.3, 6.45],
                    [out - 0.25, out + 0.12],
                );
                self.block_on(p, [u - 0.18, u + 0.18], [4.1, 5.0], [0.0, 0.7]);
            }
        }
        let (a, b) = (p.at(42.0, 0.0, 0.3), p.at(r, 0.0, 0.3));
        self.balustrade([a[0], a[2]], [b[0], b[2]], RAIL);
        let stone = self.stone();
        for u in [42.2, 44.7, 47.4, 49.9] {
            self.block_on(p, [u - 0.2, u + 0.2], [RAIL, RAIL + 1.2], [0.05, 0.5]);
            let c = p.at(u, 0.0, 0.28);
            let ball = [
                [0.08, RAIL + 1.2],
                [0.22, RAIL + 1.4],
                [0.22, RAIL + 1.6],
                [0.02, RAIL + 1.8],
            ];
            self.lathe([c[0], c[2]], &ball, 8, stone);
        }
    }

    /// Eight slender openings, a crown of small gables and a cone.
    fn little_spire(&mut self, c: P3) {
        let c = [c[0], c[2]];
        self.of(STONE);
        let stone = self.stone();
        let y = 16.6;
        self.spire(
            c,
            &[[1.55, y], [1.55, y + 1.2], [1.7, y + 1.3], [1.7, y + 1.5]],
            8,
            stone,
        );
        self.of(DARK);
        let dark = self.stone();
        self.spire(c, &[[1.02, y + 1.5], [1.02, y + 4.6]], 8, dark);
        self.of(STONE);
        if self.near {
            for k in 0..8 {
                let a = (f64::from(k) + 0.5) * std::f64::consts::TAU / 8.0;
                let q = [c[0] + 1.36 * a.cos(), c[1] + 1.36 * a.sin()];
                let post = [
                    [0.2, y + 1.5],
                    [0.2, y + 5.0],
                    [0.26, y + 5.1],
                    [0.03, y + 6.0],
                ];
                self.lathe(q, &post, 6, stone);
            }
        }
        let hat = [
            [1.5, y + 4.5],
            [1.5, y + 4.9],
            [1.25, y + 5.0],
            [0.75, y + 6.3],
            [0.55, y + 6.4],
            [0.12, y + 8.0],
            [0.2, y + 8.1],
            [0.04, y + 8.5],
        ];
        self.spire(c, &hat, 8, stone);
    }

    /// The walls nobody walks along: the same render, and windows drawn on it.
    fn plain_wall(&mut self, a: P2, b: P2, y: P2) {
        let (p, long) = Place::between(a, b);
        self.of(RENDER).sheet(p, [0.0, long], y, 0.0);
        let count = (long / 3.7).floor() as usize;
        for k in 0..count {
            let m = long * (k as f64 + 0.5) / count as f64;
            for sill in [1.9, 7.0, 11.9].into_iter().filter(|s| *s > y[0]) {
                let w = hole(m, 0.75, [sill, sill + 1.9], Lace::Panes);
                if self.near {
                    self.lace(p, w, 0.04);
                } else if sill > 6.0 {
                    self.of(LEADED);
                    self.sheet(p, [m - 0.75, m + 0.75], [sill, sill + 2.4], 0.05);
                    self.of(RENDER);
                }
            }
        }
        self.block_on(p, [0.0, long], [EAVES - 0.4, EAVES], [-0.2, 0.4]);
    }

    fn backs(&mut self, low: f64) {
        const RING: [P2; 12] = [
            [39.5, 87.6],
            [9.8, 87.9],
            [9.9, 91.9],
            [0.8, 91.9],
            [0.7, 76.6],
            [1.9, 76.5],
            [1.9, 73.6],
            [8.6, 73.6],
            [8.4, 54.5],
            [3.8, 53.0],
            [3.8, DEEP],
            [0.0, DEEP],
        ];
        for e in RING.windows(2) {
            self.plain_wall(e[0], e[1], [low, EAVES]);
        }
        self.plain_wall([39.0, 78.8], [39.0, 87.6], [low, EAVES]);
        self.plain_wall([51.4, 24.0], [51.8, 47.1], [low, EAVES]);
    }

    /// The two courts, seen from the towers around: a low white roof in one, a cloister.
    fn courts(&mut self, low: f64) {
        const WHITE: f64 = 5.2;
        let first = [[13.0, 13.2], [47.3, 13.2], [47.3, 28.9], [13.0, 28.9]];
        let second = [[20.7, 47.0], [37.9, 47.0], [37.9, 75.2], [20.7, 75.2]];
        for ring in [first, second] {
            for k in 0..4 {
                // They look into the court.
                self.plain_wall(ring[(k + 1) % 4], ring[k], [low, EAVES]);
            }
        }
        let (p, long) = Place::between([31.5, 13.2], [31.5, 28.9]);
        self.of(RENDER);
        self.sheet(p, [0.0, long], [low, WHITE], 0.0);
        for (x, z, finish) in [
            ([13.0, 31.5], [13.2, 28.9], WHITE_ROOF),
            ([31.5, 33.6], [13.2, 28.9], TILE),
        ] {
            self.of(finish);
            let skin = self.stone();
            let y = |x: f64| if x > 32.0 { WHITE - 1.0 } else { WHITE };
            let lid = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]]
                .map(|q| [q[0], y(q[0]), q[1]]);
            self.shell(&lid, [0.0, 1.0, 0.0], skin);
        }
    }

    /// Two slopes of tile over a box, their ridge along its longer side; `hips` lean
    /// in the ends too, the one with the lower number first.
    pub(super) fn tiled(&mut self, x: P2, z: P2, y: f64, rise: f64, hips: [bool; 2]) {
        const OVER: f64 = 0.55;
        let along = x[1] - x[0] > z[1] - z[0];
        let (long, wide) = if along { (x, z) } else { (z, x) };
        let m = f64::midpoint(wide[0], wide[1]);
        let half = (wide[1] - wide[0]) / 2.0;
        let place = |l: f64, w: f64, y: f64| if along { [l, y, w] } else { [w, y, l] };
        let drop = y - rise * OVER / half;
        let ends = [long[0] - OVER, long[1] + OVER];
        let ridge = [0, 1].map(|k| {
            let way = if k == 0 { 1.0 } else { -1.0 };
            ends[k] + if hips[k] { way * (half + OVER) } else { 0.0 }
        });
        self.of(TILE);
        let tiles = self.stone();
        for way in [-1.0, 1.0] {
            let w = m + way * (half + OVER);
            let v = [
                place(ends[0], w, drop),
                place(ends[1], w, drop),
                place(ridge[1], m, y + rise),
                place(ridge[0], m, y + rise),
            ];
            self.shell(&v, place(0.0, way, 1.5), tiles);
        }
        for k in 0..2 {
            let way = if k == 0 { -1.0 } else { 1.0 };
            let v = [
                place(ends[k], m - half - OVER, drop),
                place(ends[k], m + half + OVER, drop),
                place(ridge[k], m, y + rise),
            ];
            if hips[k] {
                self.shell(&v, place(way, 0.0, 1.5), tiles);
            } else {
                self.of(RENDER);
                let wall = self.stone();
                self.face(Surface::Trim, &v, place(way, 0.0, 0.0), wall);
                self.of(TILE);
            }
        }
    }

    fn roofs_of_tile(&mut self) {
        self.tiled([14.0, 50.4], [0.0, 13.2], EAVES, 4.2, [false, false]);
        self.tiled([0.0, 13.0], [14.0, DEEP], EAVES, 4.2, [false, true]);
        self.tiled([3.8, 51.4], [28.9, 46.9], EAVES, 5.2, [true, true]);
        self.tiled([8.5, 20.7], [38.0, 76.0], EAVES, 4.0, [false, false]);
        self.tiled([0.8, 38.8], [75.2, 87.8], EAVES, 4.0, [true, true]);
        self.of(TILE);
        let tiles = self.stone();
        for (x, z) in [
            ([3.8, 8.5], [46.9, 54.5]),
            ([0.8, 9.9], [87.8, 91.9]),
            ([47.2, 51.4], [13.2, 28.9]),
        ] {
            let lid = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
            let lid = lid.map(|q| [q[0], EAVES, q[1]]);
            self.shell(&lid, [0.0, 1.0, 0.0], tiles);
        }
        // The tent of the college, a little hollow, with its crown.
        let c = SIDE / 2.0;
        let shape = [
            [c + 0.5, ATTIC + 0.05],
            [4.6, 22.3],
            [2.2, 24.1],
            [0.5, 26.0],
            [0.15, 26.3],
        ];
        self.spire([c, c], &shape, 4, tiles);
        self.of(STONE);
        let stone = self.stone();
        let crown = [
            [0.3, 26.1],
            [0.45, 26.4],
            [0.12, 26.6],
            [0.3, 27.0],
            [0.02, 27.6],
        ];
        self.lathe([c, c], &crown, 8, stone);
    }

    /// Where the metro sees the sky: walls of concrete, a stair and the way under the
    /// square.
    fn trench(&mut self, terrain: &Terrain) {
        const STAIR: P2 = [-36.0, -29.0];
        const RUN: f64 = 9.6;
        let ring = bento::TRENCH;
        let out = bento::wider(bento::COVER);
        let thick = bento::wider(0.35);
        // A finger over the ground, which comes up to its edge.
        let base = self.f.y;
        let street = |q: P2| bento::before(terrain, q) - base + KERB_M + 0.012;
        let edge = ring.map(street);
        let (every, rows) = if self.near { (2.6, 3) } else { (12.0, 1) };
        let n = ring.len();
        for k in 0..n {
            let l = (k + 1) % n;
            let (a, b) = (ring[k], ring[l]);
            let parts = (crate::geo::dist(out[k], out[l]) / every).ceil().max(1.0) as usize;
            for j in 0..parts {
                let t = [j, j + 1].map(|j| j as f64 / parts as f64);
                let near = t.map(|t| lerp(a, b, t));
                let far = t.map(|t| lerp(out[k], out[l], t));
                let back = t.map(|t| lerp(thick[k], thick[l], t));
                self.of(FLOOR);
                let floor = self.stone();
                for i in 0..rows {
                    let [s, e] = [i, i + 1].map(|i| f64::from(i) / f64::from(rows));
                    let strip = [
                        lerp(near[0], far[0], s),
                        lerp(near[1], far[1], s),
                        lerp(near[1], far[1], e),
                        lerp(near[0], far[0], e),
                    ]
                    .map(|q| [q[0], street(q), q[1]]);
                    // Its corners are not on one plane.
                    let [v, w, x, y] = strip;
                    self.face(Surface::Trim, &[v, w, x], [0.0, 1.0, 0.0], floor);
                    self.face(Surface::Trim, &[v, x, y], [0.0, 1.0, 0.0], floor);
                    self.firm(Surface::Sidewalk, strip, [0.0, 1.0, 0.0]);
                }
                let y = near.map(street);
                self.side_of_the_trench(near, back, y, (k == 0).then_some(STAIR));
            }
        }
        if self.near {
            // The mark of the metro by the street.
            const MARK: P2 = [55.6, -43.4];
            let lift = street(MARK);
            let kept = (self.f.corner, self.f.y);
            self.f.corner = bento::on_map(MARK);
            self.f.y += lift;
            self.metro_board(0.0);
            (self.f.corner, self.f.y) = kept;
        }
        let flat =
            |ring: &[P2], y: f64| -> Vec<P3> { ring.iter().map(|q| [q[0], y, q[1]]).collect() };
        self.of(FLOOR);
        let floor = self.stone();
        let bottom = flat(&ring, bento::FLOOR);
        self.face(Surface::Trim, &bottom, [0.0, 1.0, 0.0], floor);
        for k in 1..n / 2 {
            let quad = [
                bottom[0],
                bottom[2 * k - 1],
                bottom[2 * k],
                bottom[(2 * k + 1) % n],
            ];
            self.firm(Surface::Sidewalk, quad, [0.0, 1.0, 0.0]);
        }
        // The stair, from the side of the church down to the west.
        let head = f64::midpoint(edge[0], edge[1]);
        let steps = if self.near { 24 } else { 1 };
        let east = ring[0][0];
        self.of(CONCRETE);
        let concrete = self.stone();
        for k in 0..steps {
            let t = [k, k + 1].map(|k| f64::from(k) / f64::from(steps));
            let x = t.map(|t| east - RUN * t);
            let y = head + (bento::FLOOR - head) * t[1];
            self.cuboid([x[1], x[0]], [bento::FLOOR, y], STAIR, concrete);
        }
        let ramp = [
            [east, head, STAIR[0]],
            [east, head, STAIR[1]],
            [east - RUN, bento::FLOOR, STAIR[1]],
            [east - RUN, bento::FLOOR, STAIR[0]],
        ];
        self.firm(Surface::Sidewalk, ramp, [0.0, 1.0, 0.0]);
        // The dark way under the square to the Anhangabaú, and the doors of the metro.
        let (west, long) = Place::between(ring[3], ring[4]);
        let (south, side) = Place::between(ring[1], ring[2]);
        for (p, u) in [
            (west, [0.6, long - 0.6]),
            (south, [side - 14.0, side - 2.0]),
        ] {
            // Inside out: these walls are seen from the trench.
            let p = Place {
                n: mul(p.n, -1.0),
                ..p
            };
            self.of(DARK);
            self.sheet(p, u, [bento::FLOOR, bento::FLOOR + 2.9], 0.04);
            self.of(CONCRETE);
            self.block_on(
                p,
                [u[0] - 0.4, u[1] + 0.4],
                [bento::FLOOR + 2.9, bento::FLOOR + 3.5],
                [0.0, 0.9],
            );
        }
    }

    /// A piece of the wall of the trench, from its floor to a rail of concrete, with a
    /// gap where the stair goes through.
    fn side_of_the_trench(&mut self, near: [P2; 2], back: [P2; 2], y: P2, gap: Option<P2>) {
        const TALL: f64 = 1.05;
        self.of(CONCRETE);
        let concrete = self.stone();
        let away = bento::outwards(near[0], near[1]);
        let out = [away[0], 0.0, away[1]];
        let at = |q: P2, y: f64| [q[0], y, q[1]];
        let below = [
            at(near[0], bento::FLOOR),
            at(near[1], bento::FLOOR),
            at(near[1], y[1]),
            at(near[0], y[0]),
        ];
        self.face(Surface::Trim, &below, out.map(|v| -v), concrete);
        self.firm(Surface::Concrete, below, out.map(|v| -v));
        let clear = gap.map(|[a, b]| {
            let along = |z: f64| ((z - near[0][1]) / (near[1][1] - near[0][1])).clamp(0.0, 1.0);
            let (s, t) = (along(a), along(b));
            [s.min(t), s.max(t)]
        });
        let pieces = match clear {
            Some([s, t]) => vec![[0.0, s], [t, 1.0]],
            None => vec![[0.0, 1.0]],
        };
        for [s, t] in pieces {
            if t - s < 0.01 {
                continue;
            }
            let cut = |a: P2, b: P2| [lerp(a, b, s), lerp(a, b, t)];
            let ([a, b], [c, d]) = (cut(near[0], near[1]), cut(back[0], back[1]));
            let h = [s, t].map(|t| y[0] + (y[1] - y[0]) * t);
            let inner = [
                at(a, h[0]),
                at(b, h[1]),
                at(b, h[1] + TALL),
                at(a, h[0] + TALL),
            ];
            let outer = [
                at(c, h[0] - 0.3),
                at(d, h[1] - 0.3),
                at(d, h[1] + TALL),
                at(c, h[0] + TALL),
            ];
            let lid = [
                at(a, h[0] + TALL),
                at(b, h[1] + TALL),
                at(d, h[1] + TALL),
                at(c, h[0] + TALL),
            ];
            for (v, toward) in [
                (inner, out.map(|v| -v)),
                (outer, out),
                (lid, [0.0, 1.0, 0.0]),
            ] {
                self.face(Surface::Trim, &v, toward, concrete);
                self.firm(Surface::Concrete, v, toward);
            }
        }
    }

    /// The low rail of iron along the red pavement, open before the doors.
    fn rail_of_the_square(&mut self, terrain: &Terrain) {
        if !self.near {
            return;
        }
        const Z: f64 = -9.4;
        self.of(DARK);
        let iron = self.stone();
        let street = self.f.y;
        for [a, b] in [[12.0, 41.0], [49.0, 56.0]] {
            let count = ((b - a) / 1.45_f64).round() as usize;
            let foot = |x: f64| terrain.height(bento::on_map([x, Z])) - street + KERB_M;
            for k in 0..count {
                let x = [k, k + 1].map(|k| a + (b - a) * k as f64 / count as f64);
                let y = x.map(foot);
                self.limb(
                    [x[0], y[0] - 0.1, Z],
                    [x[0], y[0] + 0.98, Z],
                    [0.045, 0.045],
                    5,
                    iron,
                );
                for h in [0.18, 0.86] {
                    self.limb(
                        [x[0], y[0] + h, Z],
                        [x[1], y[1] + h, Z],
                        [0.025, 0.025],
                        4,
                        iron,
                    );
                }
                for j in 1..8 {
                    let t = f64::from(j) / 8.0;
                    let (u, v) = (x[0] + (x[1] - x[0]) * t, y[0] + (y[1] - y[0]) * t);
                    self.limb([u, v + 0.18, Z], [u, v + 0.86, Z], [0.014, 0.014], 3, iron);
                }
                let wall = [
                    [x[0], y[0], Z],
                    [x[1], y[1], Z],
                    [x[1], y[1] + 0.95, Z],
                    [x[0], y[0] + 0.95, Z],
                ];
                self.firm(Surface::Concrete, wall, [0.0, 0.0, -1.0]);
                self.firm(Surface::Concrete, wall, [0.0, 0.0, 1.0]);
            }
        }
    }

    /// A low house behind the church, of the same render and tiles.
    pub(super) fn cloister_house(&mut self, body: &Body, terrain: &Terrain) {
        let low = self.stand_on_largo(body, terrain);
        let top = body.top - self.f.y;
        let ring = self.rim(body);
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            self.of(RENDER).sheet(p, [0.0, long], [low, top], 0.0);
            let count = (long / 3.4).floor() as usize;
            for j in 0..count {
                let m = long * (j as f64 + 0.5) / count as f64;
                let mut sill = 1.5;
                while sill + 2.2 < top {
                    self.lace(p, hole(m, 0.6, [sill, sill + 1.7], Lace::Sashes), 0.04);
                    sill += 3.7;
                }
            }
            self.block_on(p, [0.0, long], [top - 0.35, top], [-0.2, 0.4]);
        }
        let c = mul(
            ring.iter().fold([0.0; 2], |c, q| add(c, *q)),
            1.0 / ring.len() as f64,
        );
        self.of(TILE);
        let tiles = self.stone();
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let out = right(sub(b, a));
            let v = [
                [a[0], top, a[1]],
                [b[0], top, b[1]],
                [c[0], top + 2.4, c[1]],
            ];
            self.shell(&v, [-out[0], 6.0, -out[1]], tiles);
        }
    }
}
