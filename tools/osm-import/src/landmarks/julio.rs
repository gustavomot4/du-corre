//! Estação Júlio Prestes, by Cristiano Stockler das Neves, 1938: the colonnade over
//! the square, the tower of the clock, the front on Rua Mauá between two curved
//! loggias, and the sheds of the platforms behind. Outline and heights of the map; the
//! rest from photographs that were only looked at (docs/mapa.md). Materials in
//! `julio_looks.gdshaderinc`: change both together.

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model, P3};
use crate::buildings::{Body, Kind};
use crate::dressing::{self, Trim};
use crate::geo::{P2, dist};
use crate::julio;
use crate::mesh::quad;

const STONE: u8 = 64;
const BANDED: u8 = 65;
const GRANITE: u8 = 66;
const PANES: u8 = 67;
const ROOF: u8 = 68;
const SHED: u8 = 50;
const SCREEN: u8 = 52;
const IRON: u8 = 53;
const BRONZE: u8 = 7;
const STEEL: u8 = 17;
const CANOPY: u8 = 32;
const DIAL: u8 = 1;

/// Top of the plinth, the ledge over the ground floor, the frieze, the cornice and the
/// top of the parapet.
const PLINTH: f64 = 1.35;
const LEDGE: P2 = [8.2, 9.0];
const FRIEZE: P2 = [18.6, 21.0];
const EAVES: f64 = 22.0;
pub(super) const TOP: f64 = 23.7;

/// The front on the square: two pavilions, the colonnade between them and one bay
/// more, up to the tower.
const LONG: f64 = 102.4;
const PAVILIONS: [P2; 2] = [[0.0, 17.0], [78.0, 95.0]];
const COLUMNS: usize = 11;
/// The first loggia, the front on Rua Mauá and the second loggia.
const BEND: [P2; 4] = [[113.6, -0.4], [117.9, 0.5], [122.0, 2.1], [125.8, 5.1]];
const MAUA: [P2; 2] = [[127.1, 4.1], [140.9, 21.2]];
const TURN: [P2; 4] = [[139.8, 22.2], [141.7, 26.3], [142.7, 31.0], [142.6, 35.7]];
const PIER: [P2; 3] = [[144.1, 36.3], [143.1, 39.3], [141.2, 40.7]];
const REAR: [P2; 2] = [[120.0, 57.5], [0.9, 57.9]];
/// How deep the loggias are.
const DEEP: f64 = 1.75;

/// The middle of the tower, half of its shaft and the height of its clocks.
const TOWER: P2 = [107.9, 1.2];
const HALF: f64 = 4.65;
const CLOCK: f64 = 38.3;
/// The foot of the tower, which comes out to the pavement.
const FOOT: [P2; 6] = [
    [102.4, 0.0],
    [102.7, -2.2],
    [104.6, -4.6],
    [111.2, -4.6],
    [113.1, -2.2],
    [113.4, -0.4],
];

/// How a bay of the ground floor is closed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Door,
    Grille,
}

impl Model<'_> {
    fn frame_of_julio(&mut self, body: &Body) {
        self.f = Frame {
            corner: julio::CORNER,
            x: julio::ALONG,
            z: julio::IN,
            size: [1.0, 1.0],
            y: body.street,
        };
    }

    pub(super) fn julio_prestes(&mut self, body: &Body) {
        self.frame_of_julio(body);
        let low = body.foot - body.street - 0.5;
        let front = Place::between([0.0, 0.0], [LONG, 0.0]).0;
        for u in PAVILIONS {
            self.jp_pavilion(front.moved(u[0], 0.0), u[1] - u[0], low);
        }
        let [l, r] = [PAVILIONS[0][1], PAVILIONS[1][0]];
        let bay = (r - l) / COLUMNS as f64;
        for k in 0..COLUMNS {
            let way = if (2..9).contains(&k) {
                Way::Door
            } else {
                Way::Grille
            };
            self.jp_bay(front.moved(l + bay * k as f64, 0.0), bay, low, way);
        }
        self.jp_cheeks(front, [l, r]);
        self.jp_columns(front, l, bay, 0..COLUMNS + 1);
        self.of(BRONZE);
        self.letters(
            front.moved(0.0, 0.03),
            "ESTRADA DE FERRO SOROCABANA",
            f64::midpoint(l, r),
            19.3,
            0.85,
        );
        self.jp_marquise(front, [l + bay * 2.0, l + bay * 9.0]);
        let last = [PAVILIONS[1][1], LONG];
        self.jp_bay(front.moved(last[0], 0.0), last[1] - last[0], low, Way::Door);
        self.jp_cheeks(front, last);
        self.jp_columns(front, last[0], last[1] - last[0], 0..2);
        for ring in [BEND, TURN] {
            for w in ring.windows(2) {
                let (p, long) = Place::between(w[0], w[1]);
                self.jp_bay(p, long, low, Way::Grille);
            }
            for (k, w) in ring.windows(2).enumerate() {
                let (p, long) = Place::between(w[0], w[1]);
                self.jp_columns(p, 0.0, long, 0..if k == 2 { 2 } else { 1 });
                if k != 1 {
                    let end = if k == 0 { [0.0, 60.0] } else { [-60.0, long] };
                    self.jp_cheeks(p, end);
                }
            }
        }
        let (p, long) = Place::between(MAUA[0], MAUA[1]);
        self.jp_pavilion(p, long, low);
        let ring = Self::jp_ring();
        // The small steps between the parts, and what is not seen from the streets.
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            if long < 2.6 || a[1] > 39.0 || b[1] > 35.8 {
                self.jp_plain(p, long, low);
            }
        }
        self.jp_ledges(&ring);
        self.jp_top(&ring);
        self.jp_tower(low);
    }

    fn jp_ring() -> Vec<P2> {
        let mut ring = vec![[0.0, 0.0], [LONG, 0.0]];
        ring.extend(BEND);
        ring.extend(MAUA);
        ring.extend(TURN);
        ring.extend(PIER);
        ring.extend(REAR);
        ring
    }

    /// The plinth of granite, open where one goes in.
    fn jp_plinth(&mut self, p: Place, long: f64, low: f64, door: Option<f64>) {
        self.of(GRANITE);
        let m = long / 2.0;
        match door {
            Some(half) => {
                self.block_on(p, [0.0, m - half], [low, PLINTH], [0.0, 0.14]);
                self.block_on(p, [m + half, long], [low, PLINTH], [0.0, 0.14]);
            }
            None => self.block_on(p, [0.0, long], [low, PLINTH], [0.0, 0.14]),
        }
    }

    /// The mouldings that go round everything.
    fn jp_ledges(&mut self, ring: &[P2]) {
        self.of(STONE);
        self.hoops(
            ring,
            &[
                ([LEDGE[0], LEDGE[0] + 0.45], 0.14),
                ([LEDGE[0] + 0.45, LEDGE[1]], 0.42),
                ([FRIEZE[0], FRIEZE[0] + 0.3], 0.12),
                ([FRIEZE[1] - 1.05, FRIEZE[1] - 0.75], 0.16),
                ([FRIEZE[1], FRIEZE[1] + 0.35], 0.45),
                ([FRIEZE[1] + 0.35, EAVES], 1.0),
            ],
        );
        if !self.near {
            return;
        }
        self.of(STONE);
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            if a[1] > 36.0 {
                continue;
            }
            let count = (long / 0.8).floor() as usize;
            for k in 0..count {
                let u = long * (k as f64 + 0.5) / count as f64;
                self.block_on(p, [u - 0.17, u + 0.17], [20.62, 21.0], [0.0, 0.38]);
            }
        }
    }

    /// Three lights side by side and a small one over each, with bars of iron.
    fn jp_lights(&mut self, p: Place, u: f64, y: P2) {
        const WIDE: f64 = 1.62;
        self.of(PANES)
            .glazed(p, [u - WIDE, u + WIDE], y, 0.03, 9.0 * u.round());
        if !self.near {
            return;
        }
        self.of(STONE);
        for d in [-0.56, 0.56] {
            self.block_on(p, [u + d - 0.15, u + d + 0.15], y, [0.0, 0.2]);
        }
        let bar = y[1] - (y[1] - y[0]) * 0.31;
        self.block_on(
            p,
            [u - WIDE, u + WIDE],
            [bar - 0.14, bar + 0.14],
            [0.0, 0.2],
        );
        for side in [u - WIDE - 0.2, u + WIDE] {
            self.block_on(p, [side, side + 0.2], [y[0], y[1] + 0.2], [0.0, 0.14]);
        }
        self.block_on(
            p,
            [u - WIDE - 0.3, u + WIDE + 0.3],
            [y[0] - 0.22, y[0]],
            [0.0, 0.26],
        );
    }

    /// One bay of a loggia: an arch in banded stone, and the wall behind the columns.
    fn jp_bay(&mut self, p: Place, long: f64, low: f64, way: Way) {
        let m = long / 2.0;
        let w = Window {
            u: m,
            half: 1.3,
            y: [if way == Way::Door { low + 0.55 } else { 1.9 }, 5.2],
            deep: 0.7,
            lace: Lace::Gate,
        };
        self.of(BANDED).pierced(p, [0.0, long], [low, LEDGE[0]], w);
        self.jp_plinth(p, long, low, (way == Way::Door).then_some(1.6));
        if self.near {
            self.of(STONE);
            self.hood(p, w, [0.3, 1.25], 0.12);
            self.block_on(p, [m - 0.3, m + 0.3], [6.55, 8.0], [0.0, 0.34]);
        }
        // The floor of the loggia, its ceiling and the wall at its back.
        self.of(STONE);
        self.sheet(p, [0.0, long], LEDGE, 0.0);
        self.sheet(p, [0.0, long], [FRIEZE[0], TOP], 0.0);
        self.sheet(p, [-0.6, long + 0.6], [LEDGE[1], FRIEZE[0]], -DEEP);
        let stone = self.stone();
        for (h, up) in [(LEDGE[1], 1.0), (FRIEZE[0], -1.0)] {
            let slab = [
                p.at(0.0, h, 0.0),
                p.at(long, h, 0.0),
                p.at(long + 0.6, h, -DEEP),
                p.at(-0.6, h, -DEEP),
            ];
            self.face(Surface::Trim, &slab, [0.0, up, 0.0], stone);
        }
        let back = p.moved(0.0, -DEEP);
        self.jp_lights(back, m, [10.3, 13.4]);
        self.jp_lights(back, m, [14.5, 17.7]);
        if self.near {
            self.of(STONE);
            self.block_on(back, [m - 1.9, m + 1.9], [13.75, 14.0], [0.0, 0.2]);
            let (a, b) = (p.at(0.85, 0.0, -0.3), p.at(long - 0.85, 0.0, -0.3));
            self.balustrade([a[0], a[2]], [b[0], b[2]], LEDGE[1]);
        }
    }

    /// The two ends of a loggia.
    fn jp_cheeks(&mut self, p: Place, [l, r]: P2) {
        self.of(STONE);
        let stone = self.stone();
        for (u, way) in [(l, 1.0), (r, -1.0)] {
            if u.abs() > 59.0 && u.abs() < 61.0 {
                continue;
            }
            let wall = [
                p.at(u, LEDGE[1], 0.0),
                p.at(u, LEDGE[1], -DEEP),
                p.at(u, FRIEZE[0], -DEEP),
                p.at(u, FRIEZE[0], 0.0),
            ];
            let toward = [p.u[0] * way, 0.0, p.u[1] * way];
            self.face(Surface::Trim, &wall, toward, stone);
        }
    }

    /// Columns of a colonnade, one `bay` from the next.
    fn jp_columns(&mut self, p: Place, from: f64, bay: f64, which: std::ops::Range<usize>) {
        for k in which {
            let u = from + bay * k as f64;
            let c = p.at(u, 0.0, -0.62);
            self.of(STONE);
            self.block_on(p, [u - 0.8, u + 0.8], [LEDGE[1], 10.15], [-1.4, 0.12]);
            self.block_on(p, [u - 0.45, u + 0.45], [10.15, FRIEZE[0]], [-DEEP, -1.45]);
            self.jp_column([c[0], c[2]], 0.6, [10.15, FRIEZE[0]]);
        }
    }

    /// A fluted column with leaves and scrolls under its slab.
    fn jp_column(&mut self, c: P2, r: f64, [low, high]: P2) {
        let stone = self.stone();
        if !self.near {
            self.lathe(c, &[[r, low], [0.85 * r, high]], 5, stone);
            return;
        }
        let neck = high - 2.1 * r;
        let shaft = [
            [1.38 * r, low],
            [1.38 * r, low + 0.16],
            [1.12 * r, low + 0.26],
            [1.24 * r, low + 0.36],
            [r, low + 0.48],
            [0.98 * r, low + (neck - low) * 0.4],
            [0.84 * r, neck],
        ];
        self.lathe(c, &shaft, 16, stone);
        let bell = [
            [0.96 * r, neck],
            [0.96 * r, neck + 0.08],
            [0.86 * r, neck + 0.12],
            [1.12 * r, neck + 0.75 * r],
            [0.95 * r, neck + 0.85 * r],
            [1.30 * r, neck + 1.55 * r],
            [1.05 * r, neck + 1.70 * r],
        ];
        self.lathe(c, &bell, 10, stone);
        let h = 1.22 * r;
        self.cuboid(
            [c[0] - h, c[0] + h],
            [high - 0.38 * r, high],
            [c[1] - h, c[1] + h],
            stone,
        );
        for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let at = |by: f64, y: f64| [c[0] + x * by * r, y, c[1] + z * by * r];
            self.limb(
                at(0.72, neck + 0.9 * r),
                at(1.12, high - 0.4 * r),
                [0.10, 0.17],
                5,
                stone,
            );
        }
    }

    /// Between two banded piers, a large arch of glass, and a crest over the cornice.
    fn jp_pavilion(&mut self, p: Place, long: f64, low: f64) {
        let m = long / 2.0;
        let pier = 3.6 + (long - 17.0) * 0.2;
        let half = m - pier - 0.75;
        self.jp_plinth(p.moved(0.0, 0.42), long, low, None);
        self.of(BANDED);
        self.sheet(p, [0.0, long], [low, LEDGE[0]], 0.0);
        self.of(STONE);
        self.sheet(p, [0.0, long], LEDGE, 0.0);
        self.sheet(p, [0.0, long], [FRIEZE[0], TOP], 0.0);
        let spring = 18.2 - half;
        let arch = Window {
            u: m,
            half,
            y: [10.0, spring],
            deep: 0.9,
            lace: Lace::Panes,
        };
        let span = [pier, long - pier];
        self.pierced(p, span, [LEDGE[1], FRIEZE[0]], arch);
        for u in [[0.0, pier], [long - pier, long]] {
            let c = f64::midpoint(u[0], u[1]);
            self.of(BANDED);
            self.sheet(p, u, [LEDGE[1], FRIEZE[0]], 0.42);
            if self.near {
                self.block_on(p, u, [LEDGE[1], FRIEZE[0]], [0.0, 0.42]);
                self.block_on(p, u, [PLINTH, LEDGE[0]], [0.0, 0.42]);
                self.of(STONE).block_on(p, u, LEDGE, [0.0, 0.8]);
                self.block_on(p, u, [FRIEZE[0], FRIEZE[1]], [0.0, 0.42]);
            }
            for y in [[2.0, 6.7], [10.4, 13.4], [14.6, 17.4]] {
                self.of(PANES);
                self.sheet(p, [c - 0.62, c + 0.62], y, 0.46);
                self.of(STONE);
                self.block_on(p, [c - 0.8, c + 0.8], [y[1], y[1] + 0.3], [0.4, 0.58]);
                self.block_on(p, [c - 0.8, c + 0.8], [y[0] - 0.25, y[0]], [0.4, 0.62]);
            }
        }
        // Three tall grilles at the street, the one in the middle under a pediment.
        for d in [-2.35, 0.0, 2.35] {
            self.of(PANES);
            self.sheet(p, [m + d - 0.85, m + d + 0.85], [2.0, 6.5], 0.03);
            if self.near {
                self.of(IRON);
                for k in 0..4 {
                    let u = m + d - 0.55 + 0.37 * f64::from(k);
                    self.block_on(p, [u - 0.02, u + 0.02], [2.0, 6.5], [0.04, 0.09]);
                }
                self.of(STONE);
                for side in [m + d - 1.1, m + d + 0.86] {
                    self.block_on(p, [side, side + 0.24], [1.7, 6.75], [0.0, 0.18]);
                }
            }
        }
        if self.near {
            self.of(STONE);
            self.block_on(p, [m - 3.6, m + 3.6], [6.75, 7.1], [0.0, 0.3]);
            self.gable(p, [m - 1.5, m + 1.5], [7.1, 8.1], [0.0, 0.36]);
            // The uprights of the great window and the band between its floors.
            for d in [-half * 0.34, half * 0.34] {
                let head = spring + (half * half - d * d).sqrt();
                self.block_on(p, [m + d - 0.24, m + d + 0.24], [10.0, head], [-0.95, -0.6]);
            }
            self.block_on(p, [m - half, m + half], [13.5, 14.5], [-0.95, -0.65]);
            self.hood(p, arch, [0.38, 1.0], 0.28);
            self.block_on(p, [m - 0.55, m + 0.55], [18.1, 19.6], [0.0, 0.5]);
            self.jp_shield(p, [m, 18.9], 0.85, 0.5);
        }
        self.jp_crest(p, m, pier, long);
    }

    /// A shield in relief between two garlands, all of the same stone.
    fn jp_shield(&mut self, p: Place, [u, y]: P2, r: f64, out: f64) {
        if !self.near {
            return;
        }
        self.of(STONE);
        let stone = self.stone();
        for (by, off) in [(1.0, 0.10), (0.78, 0.22)] {
            let ring: Vec<P2> = [
                [-0.55, 0.62],
                [0.0, 0.78],
                [0.55, 0.62],
                [0.60, -0.05],
                [0.32, -0.55],
                [0.0, -0.80],
                [-0.32, -0.55],
                [-0.60, -0.05],
            ]
            .map(|[a, b]: P2| [u + a * r * by, y + b * r * by])
            .to_vec();
            self.slabs(p, &ring, out + off);
            for k in 0..ring.len() {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                let edge = [(a, out), (b, out), (b, out + off), (a, out + off)]
                    .map(|(c, o)| p.at(c[0], c[1], o));
                let away = [f64::midpoint(a[0], b[0]) - u, f64::midpoint(a[1], b[1]) - y];
                let toward = [p.u[0] * away[0], away[1], p.u[1] * away[0]];
                self.face(Surface::Trim, &edge, toward, stone);
            }
        }
        for way in [-1.0, 1.0] {
            let at = |a: f64, b: f64| p.at(u + way * a * r, y + b * r, out + 0.06);
            self.limb(at(0.6, 0.6), at(1.02, 0.1), [0.14 * r, 0.2 * r], 5, stone);
            self.limb(at(1.02, 0.1), at(0.85, -0.6), [0.2 * r, 0.09 * r], 5, stone);
        }
    }

    /// What stands on the cornice of a pavilion.
    fn jp_crest(&mut self, p: Place, m: f64, pier: f64, long: f64) {
        self.of(STONE);
        for u in [pier / 2.0, long - pier / 2.0] {
            self.block_on(p, [u - 1.35, u + 1.35], [EAVES, 24.9], [-0.8, 0.2]);
            self.block_on(p, [u - 1.55, u + 1.55], [24.9, 25.25], [-0.95, 0.38]);
            self.jp_shield(p, [u, 23.6], 0.95, 0.2);
        }
        self.block_on(p, [m - 2.1, m + 2.1], [EAVES, 26.2], [-1.1, 0.25]);
        self.block_on(p, [m - 2.45, m + 2.45], [26.2, 26.55], [-1.3, 0.5]);
        if self.near {
            for d in [-1.75, 1.75] {
                self.block_on(p, [m + d - 0.3, m + d + 0.3], [22.3, 26.2], [0.2, 0.48]);
            }
        }
        self.jp_shield(p, [m, 24.2], 1.3, 0.25);
        // A curved head, flat on both sides.
        const RISE: f64 = 0.95;
        let steps = if self.near { 10 } else { 3 };
        let at = |k: usize| {
            let a = std::f64::consts::PI * k as f64 / f64::from(steps as u32);
            [m - 2.4 * a.cos(), 26.55 + RISE * a.sin()]
        };
        let stone = self.stone();
        for k in 0..steps {
            let (a, b) = (at(k), at(k + 1));
            for (out, way) in [(0.4, 1.0), (-1.2, -1.0)] {
                let part = [[a[0], 26.55], [b[0], 26.55], b, a];
                let v = part.map(|c| p.at(c[0], c[1], out));
                self.face(Surface::Trim, &v, p.out().map(|n| n * way), stone);
            }
            let lid = [(a, 0.4), (b, 0.4), (b, -1.2), (a, -1.2)];
            let v = lid.map(|(c, out)| p.at(c[0], c[1], out));
            self.face(Surface::Trim, &v, [0.0, 1.0, 0.0], stone);
        }
    }

    /// Walls that nobody stops to look at: arches at the street and two rows of windows.
    fn jp_plain(&mut self, p: Place, long: f64, low: f64) {
        self.of(BANDED).sheet(p, [0.0, long], [low, LEDGE[0]], 0.0);
        self.jp_plinth(p, long, low, None);
        self.of(STONE).sheet(p, [0.0, long], [LEDGE[0], TOP], 0.0);
        let count = (long / if self.near { 6.6 } else { 14.0 }).floor() as usize;
        for k in 0..count {
            let bay = long / count as f64;
            let u = bay * (k as f64 + 0.5);
            let w = Window {
                u,
                half: 1.3,
                y: [1.9, 5.2],
                deep: 0.0,
                lace: Lace::Gate,
            };
            self.lace(p, w, 0.03);
            self.jp_lights(p, u, [10.3, 13.4]);
            self.jp_lights(p, u, [14.5, 17.7]);
            self.of(STONE);
            let side = bay * k as f64;
            self.block_on(
                p,
                [(side - 0.5).max(0.0), side + 0.5],
                [LEDGE[1], FRIEZE[0]],
                [0.0, 0.25],
            );
        }
    }

    /// The parapet with its knobs, the flat roof and the one of the hall.
    fn jp_top(&mut self, ring: &[P2]) {
        self.of(STONE);
        let stone = self.stone();
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            if long < 1.0 {
                continue;
            }
            self.block_on(p, [0.0, long], [EAVES - 0.3, TOP], [-0.45, -0.1]);
            self.block_on(p, [0.0, long], [TOP, TOP + 0.2], [-0.6, 0.06]);
            // One over each column.
            let (from, count, step) = match k {
                0 => (PAVILIONS[0][1], COLUMNS, (78.0 - 17.0) / COLUMNS as f64),
                2..=4 | 8..=10 => (0.0, 1, long),
                _ => continue,
            };
            for j in 0..=count {
                let u = from + step * j as f64;
                self.of(STONE);
                self.block_on(p, [u - 0.42, u + 0.42], [EAVES, TOP + 0.75], [-0.7, 0.12]);
                if self.near {
                    let c = p.at(u, 0.0, -0.3);
                    let y = TOP + 0.75;
                    let knob = [
                        [0.3, y],
                        [0.12, y + 0.12],
                        [0.3, y + 0.3],
                        [0.33, y + 0.5],
                        [0.2, y + 0.72],
                        [0.02, y + 0.82],
                    ];
                    self.lathe([c[0], c[2]], &knob, 8, stone);
                }
            }
        }
        self.of(ROOF);
        let roof = self.stone();
        let c = [70.0, 26.0];
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let lid = [c, a, b].map(|q| [q[0], EAVES, q[1]]);
            self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], roof);
        }
        // The hall of concerts, under a roof of its own.
        let (x, z) = ([20.0, 84.0], [14.0, 46.0]);
        self.cuboid(x, [EAVES, 24.6], z, roof);
        let ridge = [[x[0] + 9.0, 27.6, 30.0], [x[1] - 9.0, 27.6, 30.0]];
        let e = |x: f64, z: f64| [x, 24.6, z];
        let slopes: [(Vec<P3>, P3); 4] = [
            (
                vec![e(x[0], z[0]), e(x[1], z[0]), ridge[1], ridge[0]],
                [0.0, 1.0, -0.3],
            ),
            (
                vec![e(x[0], z[1]), e(x[1], z[1]), ridge[1], ridge[0]],
                [0.0, 1.0, 0.3],
            ),
            (
                vec![e(x[0], z[0]), e(x[0], z[1]), ridge[0]],
                [-0.3, 1.0, 0.0],
            ),
            (
                vec![e(x[1], z[0]), e(x[1], z[1]), ridge[1]],
                [0.3, 1.0, 0.0],
            ),
        ];
        for (slope, toward) in slopes {
            self.shell(&slope, toward, roof);
        }
    }

    /// The roof of iron and glass over the doors.
    fn jp_marquise(&mut self, p: Place, u: P2) {
        const Y: f64 = 6.55;
        self.of(CANOPY);
        self.block_on(p, u, [Y, Y + 0.16], [0.0, 4.2]);
        self.block_on(
            p,
            [u[0] - 0.05, u[1] + 0.05],
            [Y - 0.12, Y + 0.42],
            [4.1, 4.3],
        );
        if !self.near {
            return;
        }
        for side in [u[0], u[1]] {
            self.block_on(
                p,
                [side - 0.1, side + 0.1],
                [Y - 0.12, Y + 0.42],
                [0.0, 4.2],
            );
        }
        self.of(BRONZE);
        let iron = self.stone();
        let count = 7;
        for k in 0..=count {
            let at = u[0] + (u[1] - u[0]) * f64::from(k) / f64::from(count);
            let c = |y: f64, out: f64| p.at(at, y, out);
            self.limb(c(3.9, 0.1), c(5.6, 0.75), [0.13, 0.12], 5, iron);
            self.limb(c(5.6, 0.75), c(6.45, 2.6), [0.12, 0.08], 5, iron);
            self.limb(c(6.45, 0.0), c(6.45, 4.1), [0.07, 0.07], 4, iron);
        }
    }

    fn jp_square(half: f64, cut: f64) -> Vec<P2> {
        let [x, z] = TOWER;
        let (h, i) = (half, half - cut);
        if cut < 0.05 {
            return vec![
                [x - h, z - h],
                [x + h, z - h],
                [x + h, z + h],
                [x - h, z + h],
            ];
        }
        vec![
            [x - i, z - h],
            [x + i, z - h],
            [x + h, z - i],
            [x + h, z + i],
            [x + i, z + h],
            [x - i, z + h],
            [x - h, z + i],
            [x - h, z - i],
        ]
    }

    /// A storey of the tower: a ring of walls and its lid.
    fn jp_storey(&mut self, ring: &[P2], y: P2) {
        self.of(STONE).upright(ring, y);
        let stone = self.stone();
        let lid: Vec<P3> = ring.iter().map(|q| [q[0], y[1], q[1]]).collect();
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], stone);
    }

    fn jp_tower(&mut self, low: f64) {
        self.jp_foot(low);
        let shaft = Self::jp_square(HALF, 0.0);
        self.jp_storey(&shaft, [LEDGE[0], 43.4]);
        for k in 0..4 {
            let (p, long) = Place::between(shaft[k], shaft[(k + 1) % 4]);
            let m = long / 2.0;
            let from = if k == 0 { LEDGE[1] } else { 20.0 };
            self.of(STONE);
            for u in [[0.0, 2.55], [long - 2.55, long]] {
                self.block_on(p, u, [from, 37.0], [-0.05, 0.38]);
                if self.near {
                    self.block_on(p, [u[0] + 0.7, u[1] - 0.7], [from + 1.0, 35.8], [0.3, 0.5]);
                }
            }
            for row in 0..5 {
                let y = 10.0 + 5.25 * f64::from(row);
                if y > from {
                    self.jp_lights(p, m, [y, y + 3.5]);
                }
            }
            self.jp_clock(p, m);
        }
        self.of(STONE);
        self.hoops(&shaft, &[([43.0, 43.4], 0.55), ([43.4, 44.1], 0.95)]);
        self.jp_crown();
    }

    /// The door, under a balcony that comes out with the foot of the tower.
    fn jp_foot(&mut self, low: f64) {
        for (k, w) in FOOT.windows(2).enumerate() {
            let (p, long) = Place::between(w[0], w[1]);
            self.of(BANDED);
            if k == 2 {
                let door = Window {
                    u: long / 2.0,
                    half: 1.45,
                    y: [low + 0.55, 5.0],
                    deep: 0.8,
                    lace: Lace::Gate,
                };
                self.pierced(p, [0.0, long], [low, LEDGE[0]], door);
                self.of(STONE);
                self.hood(p, door, [0.3, 1.1], 0.16);
                for u in [0.75, long - 0.75] {
                    self.block_on(p, [u - 0.35, u + 0.35], [6.2, 8.2], [0.0, 0.55]);
                }
            } else {
                self.sheet(p, [0.0, long], [low, LEDGE[0]], 0.0);
            }
            self.jp_plinth(p, long, low, (k == 2).then_some(1.8));
            self.of(STONE);
            self.block_on(p, [-0.2, long + 0.2], LEDGE, [-0.4, 0.42]);
            self.block_on(p, [0.0, long], [LEDGE[1], LEDGE[1] + 0.12], [-0.3, 0.1]);
            self.balustrade(w[0], w[1], LEDGE[1]);
            for q in w {
                let c = [[q[0] - 0.28, q[0] + 0.28], [q[1] - 0.28, q[1] + 0.28]];
                let stone = self.stone();
                if self.near {
                    self.cuboid(c[0], [LEDGE[1], 10.1], c[1], stone);
                }
            }
        }
        let stone = self.stone();
        let floor = FOOT.map(|q| [q[0], LEDGE[1], q[1]]);
        self.face(Surface::Trim, &floor, [0.0, 1.0, 0.0], stone);
    }

    /// A clock in an arch that lifts the cornice, and the arms of the state over it.
    fn jp_clock(&mut self, p: Place, m: f64) {
        self.of(STONE);
        for u in [[-0.9, m - 2.75], [m + 2.75, 2.0 * m + 0.9]] {
            self.block_on(p, u, [36.9, 37.4], [-0.05, 0.55]);
            self.block_on(p, u, [37.4, 38.2], [-0.05, 1.05]);
        }
        let head = Window {
            u: m,
            half: 2.3,
            y: [37.0, CLOCK],
            deep: 0.0,
            lace: Lace::Panes,
        };
        self.hood(p, head, [0.0, 0.62], 0.6);
        self.hood(p, head, [0.62, 1.05], 1.0);
        self.ring(p, [m, CLOCK], [1.95, 2.28], [0.0, 0.32]);
        let dial = dressing::paint(self.landmark as u8, Trim::Clock, DIAL, Kind::Landmark);
        let corner = |s: &Self, a: f64, b: f64| {
            let at = |t: f64| 1.95 * (2.0 * t - 1.0);
            s.vertex(p.at(m + at(a), CLOCK + at(b), 0.1), p.out(), [a, b], dial)
        };
        let v = [
            corner(self, 0.0, 0.0),
            corner(self, 1.0, 0.0),
            corner(self, 1.0, 1.0),
            corner(self, 0.0, 1.0),
        ];
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
        self.of(STONE);
        self.block_on(p, [m - 1.1, m + 1.1], [41.3, 44.4], [0.0, 0.9]);
        self.jp_shield(p, [m, 42.7], 1.35, 0.9);
        if self.near {
            for way in [-1.0, 1.0] {
                // The scrolls that hold it, down to the cornice.
                let stone = self.stone();
                self.limb(
                    p.at(m + way * 1.2, 43.4, 0.5),
                    p.at(m + way * 3.3, 41.2, 0.35),
                    [0.42, 0.3],
                    6,
                    stone,
                );
                self.limb(
                    p.at(m + way * 3.3, 41.2, 0.35),
                    p.at(m + way * 3.9, 38.4, 0.35),
                    [0.3, 0.46],
                    6,
                    stone,
                );
            }
        }
    }

    /// Two storeys with cut corners, a dome, its lantern and the flag.
    fn jp_crown(&mut self) {
        let [x, z] = TOWER;
        let first = Self::jp_square(3.95, 1.15);
        self.jp_storey(&first, [44.1, 49.6]);
        let second = Self::jp_square(3.5, 1.1);
        self.jp_storey(&second, [49.6, 53.6]);
        for (ring, y) in [(&first, [45.0, 48.2]), (&second, [50.4, 52.4])] {
            for k in 0..8 {
                let (p, long) = Place::between(ring[k], ring[(k + 1) % 8]);
                if k % 2 == 0 {
                    self.of(PANES);
                    self.sheet(p, [long / 2.0 - 0.75, long / 2.0 + 0.75], y, 0.04);
                    self.of(STONE);
                    for d in [-0.95, 0.75] {
                        let u = long / 2.0 + d;
                        self.block_on(p, [u, u + 0.2], [y[0] - 0.3, y[1] + 0.2], [0.0, 0.16]);
                    }
                    for u in [0.35, long - 0.35] {
                        self.block_on(
                            p,
                            [u - 0.35, u + 0.35],
                            [y[0] - 0.8, y[1] + 0.7],
                            [0.0, 0.22],
                        );
                    }
                }
            }
        }
        self.of(STONE);
        self.hoops(&first, &[([44.1, 44.6], 0.3), ([48.9, 49.6], 0.65)]);
        self.hoops(&second, &[([53.0, 53.6], 0.5)]);
        let stone = self.stone();
        if self.near {
            for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let at = |by: f64| [x + dx * by, z + dz * by];
                let urn = |y: f64, s: f64| {
                    [
                        [0.62, 0.0],
                        [0.62, 0.5],
                        [0.3, 0.7],
                        [0.72, 1.3],
                        [0.78, 2.0],
                        [0.42, 2.5],
                        [0.5, 2.8],
                        [0.05, 3.4],
                    ]
                    .map(|[r, h]| [r * s, y + h * s])
                };
                self.lathe(at(4.0), &urn(44.1, 1.0), 8, stone);
                self.lathe(at(3.1), &urn(49.6, 0.6), 8, stone);
            }
        }
        let sides = if self.near { 20 } else { 8 };
        let dome = [
            [3.45, 53.6],
            [3.45, 54.1],
            [3.2, 54.2],
            [3.05, 55.3],
            [2.6, 56.4],
            [1.85, 57.3],
            [1.3, 57.7],
        ];
        self.lathe([x, z], &dome, sides, stone);
        for k in 0..4 {
            let ring = Self::jp_square(2.55, 0.0);
            let (p, long) = Place::between(ring[k], ring[(k + 1) % 4]);
            self.of(STONE);
            self.ring(p, [long / 2.0, 55.4], [0.55, 0.85], [0.0, 0.75]);
            self.disc(p, [long / 2.0, 55.4], 0.6, 0.62, Lace::Eye);
        }
        self.of(STONE);
        let lantern = [
            [1.5, 57.6],
            [1.5, 57.9],
            [1.05, 58.0],
            [1.05, 59.8],
            [1.35, 59.9],
            [1.35, 60.1],
            [0.85, 60.6],
            [0.35, 61.0],
            [0.1, 61.3],
        ];
        self.lathe([x, z], &lantern, sides / 2, stone);
        if self.near {
            self.of(PANES);
            for k in 0..4 {
                let ring = Self::jp_square(0.98, 0.0);
                let (p, long) = Place::between(ring[k], ring[(k + 1) % 4]);
                self.sheet(p, [long / 2.0 - 0.3, long / 2.0 + 0.3], [58.3, 59.5], 0.1);
            }
        }
        self.of(STEEL);
        let steel = self.stone();
        self.limb([x, 61.2, z], [x, 65.8, z], [0.08, 0.05], 5, steel);
        let flag = self.trim(Trim::Rose, 2);
        for way in [-1.0, 1.0] {
            let corner = |u: f64, v: f64| {
                let p = [x + (u + 1.0) * 1.35, 64.8 + v * 0.9, z + way * 0.02];
                self.vertex(p, [0.0, 0.0, way], [u, v], flag)
            };
            let v = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
    }

    /// The platforms: a wall along Alameda Cleveland and three roofs side by side.
    pub(super) fn julio_sheds(&mut self, body: &Body) {
        self.frame_of_julio(body);
        let low = body.foot - body.street - 0.5;
        const WALL: f64 = 10.4;
        let ring = [[-221.0, 0.3], [0.0, 0.3], [0.0, 54.4], [-221.0, 54.4]];
        for k in 0..4 {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % 4]);
            if k == 1 {
                continue;
            }
            self.of(BANDED).sheet(p, [0.0, long], [low, 5.4], 0.0);
            self.of(STONE).sheet(p, [0.0, long], [5.4, WALL], 0.0);
            if !self.near {
                self.of(PANES);
                for y in [[1.7, 4.6], [6.3, 8.9]] {
                    self.sheet(p, [1.0, long - 1.0], y, 0.03);
                }
                continue;
            }
            let bays = (long / 6.6).round();
            for j in 0..bays as usize {
                let u = long * (j as f64 + 0.5) / bays;
                let tall = if k == 3 { 0.1 } else { 1.7 };
                self.of(PANES);
                self.sheet(p, [u - 1.5, u + 1.5], [tall, 4.6], 0.03);
                self.sheet(p, [u - 1.5, u + 1.5], [6.3, 8.9], 0.03);
                self.of(STONE);
                self.block_on(p, [u - 1.7, u + 1.7], [4.6, 4.95], [0.0, 0.14]);
                self.block_on(p, [u - 1.7, u + 1.7], [6.0, 6.3], [0.0, 0.2]);
                self.block_on(p, [u - 0.1, u + 0.1], [6.3, 8.9], [0.0, 0.1]);
                let side = long * j as f64 / bays;
                self.block_on(p, [side, side + 0.8], [0.0, WALL - 0.7], [0.0, 0.26]);
            }
        }
        self.of(GRANITE);
        self.hoops(&ring, &[([-0.6, 1.0], 0.12)]);
        self.of(STONE);
        self.hoops(
            &ring,
            &[([5.2, 5.6], 0.22), ([9.4, 9.7], 0.3), ([9.7, WALL], 0.55)],
        );
        // Three gables of glass and zinc over the tracks.
        for k in 0..3 {
            let z = [0.6, 1.6].map(|t| 0.9 + 17.7 * (f64::from(k) + t - 0.6));
            let m = f64::midpoint(z[0], z[1]);
            let (a, b) = (-220.6, -0.3);
            for (from, way) in [(z[0], -1.0), (z[1], 1.0)] {
                let eave = from;
                let break_ = m + way * 3.0;
                let y = |z: f64| 10.2 + 4.1 * (1.0 - (z - m).abs() / 8.85);
                for (finish, p, q) in [(SHED, eave, break_), (51, break_, m)] {
                    self.of(finish);
                    let skin = self.stone();
                    let v = [[a, y(p), p], [b, y(p), p], [b, y(q), q], [a, y(q), q]];
                    self.shell(&v, [0.0, 1.0, way * 0.4], skin);
                }
            }
            self.of(SCREEN);
            let skin = self.stone();
            for (x, way) in [(a, -1.0), (b, 1.0)] {
                let v = [[x, 10.2, z[0]], [x, 10.2, z[1]], [x, 14.3, m]];
                self.face(Surface::Trim, &v, [way, 0.0, 0.0], skin);
            }
        }
        debug_assert!(dist(ring[0], ring[1]) > 200.0);
    }
}
