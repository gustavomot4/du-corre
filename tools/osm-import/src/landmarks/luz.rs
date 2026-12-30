//! Estação da Luz, 1901: yellow stone and red brick, French roofs of zinc, the tower
//! of the clock, and a shed of iron over tracks that lie below the street. Plan and
//! tracks of the map; heights measured on photographs that were only looked at
//! (docs/mapa.md). Stone, brick and iron in `station_looks.gdshaderinc`: change both
//! together. The cutting is in `../luz.rs`.

use std::f64::consts::PI;

use dc_world::Surface;

use super::walls::{Lace, Place, Window};
use super::{Frame, Model, P3};
use crate::buildings::{Body, Kind};
use crate::dressing::{self, Trim};
use crate::geo::{P2, add, dist, mul, sub};
use crate::luz::{self, COVER, ENDS, PLATFORMS, TRACKS, WALLS};
use crate::mesh::quad;
use crate::terrain::Terrain;

/// `detail` of `Trim::Ashlar`, from where `station_looks.gdshaderinc` begins.
const STONE: u8 = 47;
const BRICK: u8 = 48;
const ZINC: u8 = 49;
const SHED: u8 = 50;
const SKYLIGHT: u8 = 51;
const SCREEN: u8 = 52;
const IRON: u8 = 53;
const FLOOR: u8 = 54;
const BALLAST: u8 = 55;
const OLD_BRICK: u8 = 56;
const TRAIN: u8 = 57;
const LINING: u8 = 58;
const DARK: u8 = 33;
const ROOF_GLASS: u8 = 62;
const STEEL: u8 = 17;
const TILE: u8 = 22;
/// The paving over the banks, a little above that of the sidewalks beside it.
const KERB: f64 = 0.21;
const CONCRETE: u8 = 32;
/// `detail` of a clock with hands.
const DIAL: u8 = 1;

/// The building by the park: its walls, and the lower front before them.
const LONG: P2 = [17.3, 144.4];
const DEEP: P2 = [4.4, 20.3];
const PORCH: P2 = [13.2, 148.1];
const PORCH_TOP: f64 = 5.4;
/// Ledges over the first floor and over the second.
const MIDDLE: P2 = [13.2, 14.3];
const EAVES: P2 = [20.3, 21.4];
pub(in crate::landmarks) const TOP: f64 = 22.0;
/// The pavilions in the line of the front, and the tower.
const PAVILIONS: [P2; 3] = [[17.3, 25.1], [72.5, 88.3], [136.7, 144.4]];
const TOWER: P2 = [98.6, 105.6];
const TOWER_AT: P2 = [102.1, 7.9];
const BAY: f64 = 4.1;

/// The shed: its length, the middle of its arch and half of it, where it springs and
/// how high it goes, and the roof on top of it.
const HALL: P2 = [8.2, 153.4];
const AXIS: f64 = 40.0;
const ARCH: f64 = 14.6;
const ARCH_R: f64 = 18.6;
const ARCH_C: f64 = -2.1;
const LANTERN: P2 = [6.4, 1.5];
/// The outer walls of the shed, and how tall they are.
const SIDES: P2 = [20.3, 60.2];
const SIDE_TOP: f64 = 8.2;
/// Middles of the four tracks, across.
const LINES: [f64; 4] = [27.2, 30.9, 45.2, 49.0];
/// Platforms, across.
const QUAYS: [P2; 3] = [[19.7, 24.9], [33.3, 42.9], [51.3, 55.3]];

impl Model<'_> {
    pub(super) fn luz(&mut self, body: &Body, terrain: &Terrain) {
        self.f = Frame {
            corner: luz::CORNER,
            x: luz::WEST,
            z: luz::IN,
            size: [1.0, 1.0],
            y: body.street,
        };
        let ground = terrain.height(luz::on_map([80.0, -2.0])) - body.street;
        self.front_block(ground);
        self.tower_of_luz();
        self.shed();
        self.side_of_maua(terrain);
        for at in [[4.1, 22.4], [4.1, 57.5], [157.6, 22.4], [157.6, 57.5]] {
            self.corner_tower(at);
        }
        self.cutting(terrain);
        self.lodge();
        self.low_rooms([-7.0, 13.0], [7.0, 17.6], ground);
        self.low_rooms([148.9, 168.0], [7.0, 18.0], ground);
        for rim in luz::DOMES {
            self.metro_dome(rim, terrain);
        }
    }

    /// Glass over the halls of the metro, on a low wall of concrete.
    fn metro_dome(&mut self, rim: &[P2], terrain: &Terrain) {
        let n = rim.len() as f64;
        let c = rim.iter().fold([0.0; 2], |c, p| add(c, mul(*p, 1.0 / n)));
        let y = terrain.height(luz::on_map(c)) - self.f.y;
        // The ring of the map may go either way round: walls look outwards.
        let turn: f64 = (0..rim.len())
            .map(|k| crate::geo::cross(rim[k], rim[(k + 1) % rim.len()]))
            .sum();
        let mut ring = rim.to_vec();
        if turn < 0.0 {
            ring.reverse();
        }
        self.of(CONCRETE).upright(&ring, [y - 1.2, y + 0.75]);
        let concrete = self.stone();
        let steps = if self.near { 4 } else { 1 };
        let at = |p: P2, k: usize| {
            let a = std::f64::consts::FRAC_PI_2 * k as f64 / steps as f64;
            let q = add(c, mul(sub(p, c), 0.94 * a.cos()));
            [q[0], y + 0.75 + 3.1 * a.sin(), q[1]]
        };
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let edge = [
                [a[0], y + 0.75, a[1]],
                [b[0], y + 0.75, b[1]],
                at(b, 0),
                at(a, 0),
            ];
            self.face(Surface::Trim, &edge, [0.0, 1.0, 0.0], concrete);
        }
        self.of(ROOF_GLASS);
        let glass = self.stone();
        for (k, step) in (0..ring.len()).flat_map(|k| (0..steps).map(move |s| (k, s))) {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let out = sub(mul(add(a, b), 0.5), c);
            let quad = [at(a, step), at(b, step), at(b, step + 1), at(a, step + 1)];
            self.shell(&quad, [out[0], 4.0, out[1]], glass);
        }
    }

    /// A little pavilion of the station under a roof of tiles, by the forecourt.
    fn lodge(&mut self) {
        let c = [-12.9, 11.2];
        let ring = Self::square_round(c, 3.1);
        self.of(STONE).upright(&ring, [-1.0, 4.4]);
        for k in 0..4 {
            let (p, long) = Self::from_to(ring[k], ring[(k + 1) % 4]);
            self.of(BRICK).sheet(p, [0.0, long], [-1.0, 1.0], 0.03);
            for u in [long / 2.0 - 1.1, long / 2.0 + 1.1] {
                self.arched(p, u, 0.62, [1.3, 2.9]);
            }
        }
        self.of(STONE);
        self.hoops(&ring, &[([4.0, 4.4], 0.4)]);
        self.of(TILE);
        let tile = self.stone();
        self.spire(c, &[[3.6, 4.4], [0.15, 6.6]], 4, tile);
    }

    /// Low rooms of brick beside the station.
    fn low_rooms(&mut self, x: P2, z: P2, ground: f64) {
        let ring = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        self.of(BRICK).upright(&ring, [ground.min(0.0) - 0.8, 4.3]);
        self.of(STONE);
        self.hoops(&ring, &[([0.0, 0.7], 0.1), ([4.0, 4.6], 0.25)]);
        for k in [0, 2] {
            let (p, long) = Self::from_to(ring[k], ring[k + 1]);
            let count = (long / 3.4).round();
            for i in 0..count as usize {
                self.arched(p, long * (i as f64 + 0.5) / count, 0.7, [1.1, 2.8]);
            }
        }
        self.of(DARK);
        let tar = self.stone();
        let lid = ring.map(|q| [q[0], 4.4, q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], tar);
    }

    fn from_to(a: P2, b: P2) -> (Place, f64) {
        Place::between(a, b)
    }

    /// A round-headed window with a moulding over it, on the wall.
    fn arched(&mut self, p: Place, u: f64, half: f64, y: P2) {
        let w = Window {
            u,
            half,
            y,
            deep: 0.0,
            lace: Lace::Panes,
        };
        // From afar the small ones are only noise.
        if self.near || half > 0.6 {
            self.lace(p, w, 0.05);
        }
        if self.near {
            self.of(STONE);
            self.hood(p, w, [0.0, 0.22], 0.17);
            self.block_on(
                p,
                [u - half - 0.3, u + half + 0.3],
                [y[0] - 0.22, y[0]],
                [0.0, 0.2],
            );
        }
    }

    /// Stone box with a roofed cap and a knob: they stand all along the roof.
    fn stone_cap(&mut self, c: P2, y: f64, tall: f64) {
        self.of(STONE);
        let stone = self.stone();
        let r = tall * 0.17;
        if !self.near {
            self.spire(
                c,
                &[[r, y], [r, y + tall * 0.6], [0.05, y + tall]],
                4,
                stone,
            );
            return;
        }
        let shape = [
            [r * 1.15, y],
            [r * 1.15, y + tall * 0.10],
            [r, y + tall * 0.12],
            [r, y + tall * 0.55],
            [r * 1.35, y + tall * 0.58],
            [r * 1.35, y + tall * 0.63],
            [r * 0.75, y + tall * 0.74],
            [r * 0.42, y + tall * 0.80],
            [r * 0.10, y + tall],
        ];
        self.spire(c, &shape, 4, stone);
    }

    /// A gabled window that stands on the ledge of the roof, its head round.
    fn round_dormer(&mut self, p: Place, u: f64, y: f64, half: f64) {
        let tall = half * 2.1;
        self.of(STONE);
        self.block_on(p, [u - half, u + half], [y, y + tall], [-1.6, 0.1]);
        self.block_on(
            p,
            [u - half - 0.15, u + half + 0.15],
            [y + tall, y + tall + 0.25],
            [-1.6, 0.28],
        );
        let head = Window {
            u,
            half: half + 0.05,
            y: [y, y + tall + 0.25],
            deep: 0.0,
            lace: Lace::Panes,
        };
        let steps = self.arc_steps();
        self.slabs(p, &head.head(0.0, steps), 0.05);
        if self.near {
            self.slabs_behind(p, &head.head(0.0, steps), -0.5);
            self.hood(p, head, [-0.24, 0.0], 0.24);
        }
        self.arched(
            p.moved(0.0, 0.08),
            u,
            half * 0.42,
            [y + 0.35, y + tall * 0.62],
        );
    }

    /// The other side of a piece of wall that stands alone.
    fn slabs_behind(&mut self, p: Place, corners: &[P2], out: f64) {
        let v: Vec<P3> = corners.iter().map(|c| p.at(c[0], c[1], out)).collect();
        let color = self.stone();
        self.face(Surface::Trim, &v, p.out().map(|n| -n), color);
    }

    /// A steep roof of zinc with a flared cap and a rod.
    fn french_roof(&mut self, c: P2, half: f64, y: f64, tall: f64) {
        self.of(ZINC);
        let zinc = self.stone();
        let shape = [
            [half, y],
            [half * 0.92, y + tall * 0.06],
            [half * 0.52, y + tall * 0.78],
            [half * 0.70, y + tall * 0.81],
            [half * 0.62, y + tall * 0.86],
            [half * 0.16, y + tall * 0.96],
            [half * 0.05, y + tall],
        ];
        if self.near {
            self.spire(c, &shape, 4, zinc);
        } else {
            self.spire(c, &[shape[0], shape[2], shape[6]], 4, zinc);
        }
        self.of(STEEL);
        let steel = self.stone();
        let mast = |h: f64| [c[0], h, c[1]];
        if self.near {
            self.limb(
                mast(y + tall - 0.2),
                mast(y + tall * 1.75),
                [0.07, 0.03],
                4,
                steel,
            );
        }
    }

    fn front_block(&mut self, ground: f64) {
        let [l, r] = LONG;
        let [f, b] = DEEP;
        // Four walls of stone; brick only between the pilasters.
        let ring = [[l, f], [r, f], [r, b], [l, b]];
        for k in 0..4 {
            let (p, long) = Self::from_to(ring[k], ring[(k + 1) % 4]);
            let low = if k == 2 {
                TRACKS
            } else {
                ground.min(0.0) - 0.8
            };
            self.of(STONE).sheet(p, [0.0, long], [low, EAVES[1]], 0.0);
        }
        self.of(DARK);
        let tar = self.stone();
        let lid = ring.map(|q| [q[0], EAVES[1], q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], tar);
        self.of(STONE);
        let ledges = [
            ([6.0, 6.35], 0.3),
            ([MIDDLE[0], MIDDLE[0] + 0.35], 0.35),
            ([MIDDLE[0] + 0.35, MIDDLE[1]], 0.75),
            ([EAVES[0], EAVES[0] + 0.4], 0.4),
            ([EAVES[0] + 0.4, EAVES[1]], 0.95),
        ];
        self.hoops(&ring, &ledges);
        let (front, long) = Self::from_to(ring[0], ring[1]);
        let (back, _) = Self::from_to(ring[2], ring[3]);
        let mut wings = Vec::new();
        let mut from = PAVILIONS[0][1];
        for stop in [PAVILIONS[1], TOWER, PAVILIONS[2]] {
            wings.push([from, stop[0]]);
            from = stop[1];
        }
        // The tower stands between the middle and the rest of the front.
        for [a, z] in wings {
            self.brick_bays(front, [a - l, z - l]);
            self.brick_bays(back, [long - (z - l), long - (a - l)]);
        }
        for [a, z] in PAVILIONS {
            self.french_pavilion(front, [a - l, z - l]);
            self.french_pavilion(back, [long - (z - l), long - (a - l)]);
        }
        for (a, b) in [(ring[1], ring[2]), (ring[3], ring[0])] {
            let (p, long) = Self::from_to(a, b);
            self.end_wall(p, long);
        }
        // French roofs at the four corners and a long one in the middle.
        for x in [l + 3.9, r - 3.9] {
            for z in [f + 3.9, b - 3.9] {
                self.french_roof([x, z], 2.7, EAVES[1], 9.0);
            }
        }
        self.of(ZINC);
        let zinc = self.stone();
        let [a, z] = PAVILIONS[1];
        let slopes = |x: P2, d: P2, y: f64| {
            [
                [x[0], y, d[0]],
                [x[1], y, d[0]],
                [x[1], y, d[1]],
                [x[0], y, d[1]],
            ]
        };
        let low = slopes([a + 1.2, z - 1.2], [f + 1.4, b - 1.4], EAVES[1]);
        let high = slopes([a + 3.4, z - 3.4], [f + 4.6, b - 4.6], EAVES[1] + 5.6);
        for k in 0..4 {
            let n = (k + 1) % 4;
            let out = [
                [0.0, 0.3, -1.0],
                [1.0, 0.3, 0.0],
                [0.0, 0.3, 1.0],
                [-1.0, 0.3, 0.0],
            ][k];
            self.shell(&[low[k], low[n], high[n], high[k]], out, zinc);
        }
        self.face(Surface::Trim, &high, [0.0, 1.0, 0.0], zinc);
        self.porch_front(ground);
    }

    /// A row of bays: a tall window in brick below, a round-headed one above.
    fn brick_bays(&mut self, p: Place, u: P2) {
        let count = ((u[1] - u[0]) / BAY).round().max(1.0);
        let wide = (u[1] - u[0]) / count;
        for k in 0..count as usize {
            let m = u[0] + wide * (k as f64 + 0.5);
            let h = wide / 2.0 - 0.42;
            self.of(BRICK);
            self.sheet(p, [m - h, m + h], [6.9, 12.7], 0.02);
            self.sheet(p, [m - h, m + h], [16.0, 19.9], 0.02);
            self.arched(p, m, 0.72, [7.6, 10.6]);
            self.arched(p, m, 0.62, [15.9, 18.5]);
            if self.near {
                self.of(STONE);
                // A little temple round the lower one, plates under the upper one.
                for side in [-1.0, 1.0] {
                    let c = m + side * 1.16;
                    self.block_on(p, [c - 0.16, c + 0.16], [7.4, 11.6], [0.0, 0.2]);
                }
                self.block_on(p, [m - 1.45, m + 1.45], [11.6, 12.0], [0.0, 0.34]);
                self.block_on(p, [m - h + 0.1, m + h - 0.1], [14.6, 15.3], [0.0, 0.12]);
            }
        }
        for k in 0..=count as usize {
            let c = u[0] + wide * k as f64;
            self.of(STONE);
            self.block_on(p, [c - 0.38, c + 0.38], [6.35, MIDDLE[0]], [0.0, 0.26]);
            self.block_on(p, [c - 0.38, c + 0.38], [MIDDLE[1], EAVES[0]], [0.0, 0.26]);
            self.block_on(
                p,
                [c - 0.3, c + 0.3],
                [EAVES[1], EAVES[1] + 1.05],
                [-0.4, 0.3],
            );
        }
        let (a, b) = (p.at(u[0], 0.0, 0.05), p.at(u[1], 0.0, 0.05));
        self.balustrade([a[0], a[2]], [b[0], b[2]], EAVES[1]);
    }

    /// A pavilion stands a little out of the line, with a dormer and its pinnacles.
    fn french_pavilion(&mut self, p: Place, u: P2) {
        let (long, m) = (u[1] - u[0], f64::midpoint(u[0], u[1]));
        for side in [u[0] + 0.75, u[1] - 0.75] {
            self.of(STONE);
            self.block_on(
                p,
                [side - 0.75, side + 0.75],
                [0.0, MIDDLE[0]],
                [-0.1, 0.45],
            );
            self.block_on(
                p,
                [side - 0.75, side + 0.75],
                [MIDDLE[1], EAVES[0]],
                [-0.1, 0.45],
            );
            let c = p.at(side, 0.0, -0.3);
            self.stone_cap([c[0], c[2]], EAVES[1], 3.4);
        }
        self.of(BRICK);
        self.sheet(
            p,
            [m - long / 2.0 + 1.7, m + long / 2.0 - 1.7],
            [9.8, 12.7],
            0.02,
        );
        self.sheet(
            p,
            [m - long / 2.0 + 1.7, m + long / 2.0 - 1.7],
            [16.6, 19.9],
            0.02,
        );
        let middles: Vec<f64> = if long > 12.0 {
            vec![m - 4.2, m, m + 4.2]
        } else {
            vec![m]
        };
        for c in &middles {
            self.arched(p, *c, 0.95, [7.0, 10.6]);
            for side in [-1.42, 0.0, 1.42] {
                self.arched(p, c + side, 0.5, [15.6, 18.4]);
            }
            self.round_dormer(p, *c, EAVES[1], 1.35);
        }
    }

    /// An end of the building: three bays, the middle one narrow.
    fn end_wall(&mut self, p: Place, long: f64) {
        let m = long / 2.0;
        for c in [0.75, m - 1.85, m + 1.85, long - 0.75] {
            self.of(STONE);
            self.block_on(p, [c - 0.75, c + 0.75], [-0.5, MIDDLE[0]], [-0.1, 0.4]);
            self.block_on(p, [c - 0.75, c + 0.75], [MIDDLE[1], EAVES[0]], [-0.1, 0.4]);
            let q = p.at(c, 0.0, -0.3);
            self.stone_cap([q[0], q[2]], EAVES[1], 3.4);
        }
        let outer = [m - 5.0, m + 5.0];
        for c in outer {
            self.of(BRICK);
            self.sheet(p, [c - 1.9, c + 1.9], [9.8, 12.7], 0.02);
            self.sheet(p, [c - 1.9, c + 1.9], [16.6, 19.9], 0.02);
            self.arched(p, c, 0.95, [7.0, 10.6]);
            for side in [-1.25, 0.0, 1.25] {
                self.arched(p, c + side, 0.46, [15.6, 18.4]);
            }
            self.round_dormer(p, c, EAVES[1], 1.35);
        }
        self.arched(p, m, 0.72, [7.0, 10.6]);
        self.arched(p, m, 0.5, [15.6, 18.4]);
        self.round_dormer(p, m, EAVES[1], 0.7);
        let (a, b) = (p.at(0.4, 0.0, 0.05), p.at(long - 0.4, 0.0, 0.05));
        self.balustrade([a[0], a[2]], [b[0], b[2]], EAVES[1]);
    }

    /// The ground floor comes out to the pavement: arches, and a roof of glass and iron.
    fn porch_front(&mut self, ground: f64) {
        let [l, r] = PORCH;
        let low = ground.min(0.0) - 0.8;
        let ring = [[l, 0.3], [r, 0.3], [r, DEEP[0]], [l, DEEP[0]]];
        for k in [0, 1, 3] {
            let (p, long) = Self::from_to(ring[k], ring[(k + 1) % 4]);
            self.of(STONE).sheet(p, [0.0, long], [low, PORCH_TOP], 0.0);
        }
        self.of(FLOOR);
        let floor = self.stone();
        let lid = ring.map(|q| [q[0], PORCH_TOP, q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], floor);
        self.of(STONE);
        self.hoops(
            &ring,
            &[
                ([PORCH_TOP - 0.55, PORCH_TOP - 0.2], 0.2),
                ([PORCH_TOP - 0.2, PORCH_TOP + 0.05], 0.45),
            ],
        );
        let (p, long) = Self::from_to(ring[0], ring[1]);
        let count = (long / BAY).round();
        let wide = long / count;
        for k in 0..count as usize {
            let m = wide * (k as f64 + 0.5);
            self.arched(p, m, 1.05, [0.1, 2.7]);
            if self.near {
                self.of(BRICK);
                for side in [-1.0, 1.0] {
                    let c = m + side * (wide / 2.0 - 0.28);
                    self.block_on(p, [c - 0.28, c + 0.28], [0.8, 3.0], [0.0, 0.06]);
                }
            }
        }
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            if k != 2 {
                self.balustrade(a, b, PORCH_TOP + 0.05);
            }
        }
        // The canopy over who gets out of a car.
        self.of(IRON);
        self.block_on(p, [18.0, long - 18.0], [4.05, 4.45], [2.95, 3.1]);
        self.of(SKYLIGHT);
        let glass = self.stone();
        let slope = |y: f64| {
            [
                p.at(18.0, 4.4 + y, 0.0),
                p.at(long - 18.0, 4.4 + y, 0.0),
                p.at(long - 18.0, 4.1 + y, 3.05),
                p.at(18.0, 4.1 + y, 3.05),
            ]
        };
        self.shell(&slope(0.0), [0.0, 1.0, 0.0], glass);
        self.shell(&slope(-0.05), [0.0, -1.0, 0.0], glass);
        if self.near {
            self.of(IRON);
            let iron = self.stone();
            for k in 0..=((long - 36.0) / 8.2) as usize {
                let u = 18.1 + 8.2 * k as f64;
                self.limb(p.at(u, 3.2, 0.0), p.at(u, 4.1, 2.9), [0.06, 0.05], 4, iron);
                self.limb(p.at(u, 4.3, 0.0), p.at(u, 4.1, 3.0), [0.05, 0.05], 4, iron);
            }
        }
    }

    fn square_round(c: P2, half: f64) -> [P2; 4] {
        [
            [c[0] - half, c[1] - half],
            [c[0] + half, c[1] - half],
            [c[0] + half, c[1] + half],
            [c[0] - half, c[1] + half],
        ]
    }

    fn tower_of_luz(&mut self) {
        let c = TOWER_AT;
        let shaft = Self::square_round(c, 3.5);
        self.of(STONE).upright(&shaft, [-0.5, 30.0]);
        for k in 0..4 {
            let (p, long) = Self::from_to(shaft[k], shaft[(k + 1) % 4]);
            self.of(STONE);
            for u in [0.62, long - 0.62] {
                self.block_on(p, [u - 0.62, u + 0.62], [0.0, 30.0], [-0.05, 0.3]);
            }
            // Three slender recesses of brick, a window at the top of each.
            for u in [long / 2.0 - 1.35, long / 2.0, long / 2.0 + 1.35] {
                self.of(BRICK);
                self.sheet(p, [u - 0.48, u + 0.48], [8.0, 28.8], 0.03);
                self.arched(p, u, 0.36, [25.6, 28.0]);
                self.of(STONE);
                if self.near && u > long / 2.0 {
                    self.block_on(p, [u - 0.86, u - 0.50], [7.4, 28.8], [0.0, 0.16]);
                    self.block_on(p, [u - 2.21, u - 1.85], [7.4, 28.8], [0.0, 0.16]);
                }
            }
        }
        self.of(STONE);
        self.hoops(
            &shaft,
            &[
                ([13.2, 14.3], 0.5),
                ([21.0, 21.9], 0.5),
                ([29.2, 29.7], 0.45),
                ([29.7, 30.6], 1.0),
            ],
        );
        // The room of the clock.
        let room = Self::square_round(c, 3.3);
        self.of(STONE).upright(&room, [30.4, 39.2]);
        let dial = dressing::paint(self.landmark as u8, Trim::Clock, DIAL, Kind::Landmark);
        for k in 0..4 {
            let (p, long) = Self::from_to(room[k], room[(k + 1) % 4]);
            let m = long / 2.0;
            self.of(BRICK);
            self.sheet(p, [m - 2.35, m + 2.35], [31.3, 38.2], 0.03);
            self.of(STONE);
            for u in [0.42, long - 0.42] {
                self.block_on(p, [u - 0.42, u + 0.42], [30.4, 38.6], [0.0, 0.28]);
            }
            self.block_on(p, [m - 2.3, m + 2.3], [31.8, 32.3], [0.0, 0.18]);
            let y = 35.5;
            self.ring(p, [m, y], [1.72, 2.15], [0.0, 0.3]);
            let corner = |s: &Self, a: f64, b: f64| {
                s.vertex(
                    p.at(m + 1.75 * (2.0 * a - 1.0), y + 1.75 * (2.0 * b - 1.0), 0.1),
                    p.out(),
                    [a, b],
                    dial,
                )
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
        }
        self.of(STONE);
        self.hoops(&room, &[([38.5, 38.9], 0.4), ([38.9, 39.6], 0.95)]);
        let stone = self.stone();
        let lid = Self::square_round(c, 3.3).map(|q| [q[0], 39.6, q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], stone);
        for q in Self::square_round(c, 3.1) {
            self.stone_cap(q, 39.6, 3.0);
        }
        // The open one over it.
        let loggia = Self::square_round(c, 2.45);
        self.of(STONE).upright(&loggia, [39.6, 47.2]);
        for k in 0..4 {
            let (p, long) = Self::from_to(loggia[k], loggia[(k + 1) % 4]);
            let m = long / 2.0;
            self.of(BRICK);
            self.sheet(p, [m - 1.75, m + 1.75], [40.6, 46.2], 0.03);
            self.arched(p, m, 0.78, [41.4, 44.6]);
            self.of(STONE);
            for u in [m - 1.35, m + 1.35] {
                self.block_on(p, [u - 0.2, u + 0.2], [40.4, 46.2], [0.0, 0.24]);
            }
            for u in [0.3, long - 0.3] {
                self.block_on(p, [u - 0.3, u + 0.3], [39.6, 46.6], [0.0, 0.24]);
            }
        }
        self.of(STONE);
        self.hoops(&loggia, &[([46.4, 46.8], 0.35), ([46.8, 47.5], 0.95)]);
        let edge = Self::square_round(c, 3.0);
        for k in 0..4 {
            self.balustrade(edge[k], edge[(k + 1) % 4], 47.5);
            self.stone_cap(edge[k], 47.5, 2.1);
        }
        let stone = self.stone();
        let lid = edge.map(|q| [q[0], 47.5, q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], stone);
        let drum = Self::square_round(c, 1.85);
        self.of(BRICK).upright(&drum, [47.5, 50.6]);
        for k in 0..4 {
            let (p, long) = Self::from_to(drum[k], drum[(k + 1) % 4]);
            self.arched(p, long / 2.0, 0.5, [48.2, 49.6]);
        }
        self.of(STONE);
        self.hoops(&drum, &[([50.2, 50.9], 0.35)]);
        self.of(ZINC);
        let zinc = self.stone();
        let sides = if self.near { 16 } else { 6 };
        let dome = [
            [2.15, 50.9],
            [2.05, 51.8],
            [1.65, 52.7],
            [0.95, 53.3],
            [0.35, 53.6],
            [0.42, 53.9],
            [0.12, 54.5],
        ];
        self.lathe(c, &dome, sides, zinc);
        self.of(STEEL);
        let steel = self.stone();
        self.limb(
            [c[0], 54.3, c[1]],
            [c[0], 59.8, c[1]],
            [0.08, 0.03],
            5,
            steel,
        );
    }

    /// One of the four towers the ends of the shed stand between.
    fn corner_tower(&mut self, c: P2) {
        let foot = Self::square_round(c, 4.1);
        let shaft = Self::square_round(c, 3.4);
        self.of(STONE).upright(&foot, [TRACKS, 4.2]);
        self.of(STONE).upright(&shaft, [4.2, 13.6]);
        for k in 0..4 {
            let (p, long) = Self::from_to(shaft[k], shaft[(k + 1) % 4]);
            let m = long / 2.0;
            self.of(BRICK);
            self.sheet(p, [m - 2.4, m + 2.4], [4.6, 8.0], 0.03);
            for u in [m - 1.45, m, m + 1.45] {
                self.arched(p, u, 0.45, [5.0, 7.0]);
            }
            self.of(STONE);
            for u in [0.45, long - 0.45] {
                self.block_on(p, [u - 0.45, u + 0.45], [4.2, 13.4], [0.0, 0.24]);
            }
            // A half moon with a wheel in it.
            let moon = Window {
                u: m,
                half: 1.75,
                y: [10.1, 10.4],
                deep: 0.0,
                lace: Lace::Panes,
            };
            self.lace(p, moon, 0.05);
            self.hood(p, moon, [0.0, 0.4], 0.3);
            self.block_on(p, [m - 2.2, m + 2.2], [9.7, 10.1], [0.0, 0.3]);
        }
        self.of(STONE);
        self.hoops(&foot, &[([3.8, 4.3], 0.25)]);
        self.hoops(
            &shaft,
            &[
                ([8.3, 8.9], 0.35),
                ([13.0, 13.4], 0.35),
                ([13.4, 14.1], 0.75),
            ],
        );
        let stone = self.stone();
        let lid = Self::square_round(c, 3.6).map(|q| [q[0], 14.1, q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], stone);
        for q in Self::square_round(c, 3.1) {
            self.stone_cap(q, 14.1, 2.4);
        }
        let bell = Self::square_round(c, 2.35);
        self.of(BRICK).upright(&bell, [14.1, 18.4]);
        for k in 0..4 {
            let (p, long) = Self::from_to(bell[k], bell[(k + 1) % 4]);
            self.arched(p, long / 2.0, 0.6, [14.9, 16.7]);
            self.of(STONE);
            for u in [0.3, long - 0.3] {
                self.block_on(p, [u - 0.3, u + 0.3], [14.1, 18.0], [0.0, 0.2]);
            }
        }
        self.of(STONE);
        self.hoops(&bell, &[([17.7, 18.0], 0.25), ([18.0, 18.6], 0.6)]);
        self.french_roof(c, 2.75, 18.6, 6.0);
    }

    /// Height of the arch this far from its middle.
    fn arch(z: f64) -> f64 {
        ARCH_C + (ARCH_R * ARCH_R - z * z).max(0.0).sqrt()
    }

    /// A strip of roof along the shed, seen from both sides.
    fn roof_strip(&mut self, a: P2, b: P2, run: f64, x: P2, [over, under]: [u8; 2]) {
        let long = dist(a, b);
        // Across and up: over it is whichever way goes up.
        let up = if b[0] < a[0] { -1.0 } else { 1.0 };
        let n = [(a[1] - b[1]) * up / long, (b[0] - a[0]).abs() / long];
        for (finish, way) in [(over, 1.0), (under, -1.0)] {
            if finish == 0 {
                continue;
            }
            self.of(finish);
            let color = self.stone();
            let v = [
                (x[0], a, 0.0),
                (x[1], a, 0.0),
                (x[1], b, long),
                (x[0], b, long),
            ]
            .map(|(x, q, s)| {
                let at = [x, q[1] - if way < 0.0 { 0.12 } else { 0.0 }, AXIS + q[0]];
                self.vertex(
                    at,
                    [0.0, n[1] * way, n[0] * way],
                    [x - HALL[0], run + s],
                    color,
                )
            });
            for t in quad(v) {
                self.block.draw(Surface::Trim, t);
            }
        }
    }

    fn shed(&mut self) {
        let steps = if self.near { 16 } else { 6 };
        let at = |k: usize| {
            let z = -ARCH + 2.0 * ARCH * k as f64 / steps as f64;
            [z, Self::arch(z)]
        };
        let mut run = 0.0;
        for k in 0..steps {
            let (a, b) = (at(k), at(k + 1));
            let m = f64::midpoint(a[0], b[0]).abs();
            // Under the roof on top of it the arch is open.
            let inside = if self.near { LINING } else { 0 };
            if m > LANTERN[0] {
                self.roof_strip(a, b, run, HALL, [SHED, inside]);
            }
            run += dist(a, b);
        }
        // The aisles are glass down to the walls.
        for way in [-1.0, 1.0] {
            let a = [way * ARCH, Self::arch(ARCH)];
            let b = [way * (SIDES[1] - AXIS - 0.1), SIDE_TOP];
            let inside = if self.near { SKYLIGHT } else { 0 };
            self.roof_strip(a, b, 0.0, HALL, [SKYLIGHT, inside]);
        }
        // The upper roof: low walls of lattice, and two slopes of glass.
        let [half, up] = LANTERN;
        let foot = Self::arch(half);
        let x = [HALL[0] + 6.0, HALL[1] - 6.0];
        for way in [-1.0, 1.0] {
            let eaves = [way * (half + 0.3), foot + up];
            let ridge = [0.0, foot + up + 2.3];
            let inside = if self.near { SKYLIGHT } else { 0 };
            self.roof_strip(eaves, ridge, 0.0, x, [SHED, inside]);
            let (a, b) = (AXIS + way * half, x);
            let wall = if way < 0.0 {
                Self::from_to([b[0], a], [b[1], a])
            } else {
                Self::from_to([b[1], a], [b[0], a])
            };
            self.of(SCREEN);
            self.glazed(wall.0, [0.0, wall.1], [foot, foot + up], 0.0, 0.0);
        }
        for (x, way) in [(x[0], -1.0), (x[1], 1.0)] {
            self.of(IRON);
            let iron = self.stone();
            let gable = [
                [x, foot, AXIS - half],
                [x, foot + up, AXIS - half - 0.3],
                [x, foot + up + 2.3, AXIS],
                [x, foot + up, AXIS + half + 0.3],
                [x, foot, AXIS + half],
            ];
            self.shell(&gable, [way, 0.0, 0.0], iron);
        }
        for end in HALL {
            self.shed_end(end, steps);
        }
        if self.near {
            self.ribs(steps);
            self.foot_bridges();
        }
    }

    /// The great half circle of glass over the tracks, and the beam it stands on.
    fn shed_end(&mut self, x: f64, steps: usize) {
        let out = if x < 80.0 { -1.0 } else { 1.0 };
        let foot = Self::arch(ARCH) - 1.2;
        let color = {
            self.of(SCREEN);
            self.stone()
        };
        for way in [1.0, -1.0] {
            if !self.near && way < 0.0 {
                continue;
            }
            let point = |z: f64, y: f64| ([x + 0.08 * out * way, y, AXIS + z], [z, y - foot]);
            for k in 0..steps {
                let z = |k: usize| -ARCH + 2.0 * ARCH * k as f64 / steps as f64;
                let (a, b) = (z(k), z(k + 1));
                let v = [
                    point(a, foot),
                    point(b, foot),
                    point(b, Self::arch(b)),
                    point(a, Self::arch(a)),
                ]
                .map(|(p, uv)| self.vertex(p, [out * way, 0.0, 0.0], uv, color));
                for t in quad(v) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
        self.of(IRON);
        let iron = self.stone();
        let p = |z: f64, y: f64| [x, y, AXIS + z];
        // Two bars with a lattice between them.
        let (low, high) = (foot - 2.6, foot);
        for y in [low, high] {
            self.limb(p(-ARCH, y), p(ARCH, y), [0.2, 0.2], 4, iron);
        }
        if self.near {
            const CROSSES: usize = 14;
            for k in 0..CROSSES {
                let z = |k: usize| -ARCH + 2.0 * ARCH * k as f64 / CROSSES as f64;
                self.limb(p(z(k), low), p(z(k + 1), high), [0.07, 0.07], 4, iron);
                self.limb(p(z(k), high), p(z(k + 1), low), [0.07, 0.07], 4, iron);
            }
        }
        for k in 0..steps {
            let z = |k: usize| -ARCH + 2.0 * ARCH * k as f64 / steps as f64;
            let (a, b) = (z(k), z(k + 1));
            self.limb(
                p(a, Self::arch(a) + 0.1),
                p(b, Self::arch(b) + 0.1),
                [0.32, 0.32],
                4,
                iron,
            );
        }
        // Glass of the aisles.
        for way in [-1.0, 1.0] {
            self.of(SCREEN);
            let dim = self.stone();
            let side = [
                p(way * ARCH, foot - 2.6),
                p(way * 19.0, foot - 2.6),
                p(way * 19.0, SIDE_TOP),
                p(way * ARCH, Self::arch(ARCH)),
            ];
            self.shell(&side, [out, 0.0, 0.0], dim);
        }
    }

    /// Lattice ribs under the roof, each on its own foot.
    fn ribs(&mut self, steps: usize) {
        self.of(IRON);
        let iron = self.stone();
        let count = 15;
        for i in 1..count {
            let x = HALL[0] + (HALL[1] - HALL[0]) * f64::from(i) / f64::from(count);
            let p = |z: f64, y: f64| [x, y, AXIS + z];
            let z = |k: usize| -ARCH + 2.0 * ARCH * k as f64 / steps as f64;
            for k in 0..steps {
                let (a, b) = (z(k), z(k + 1));
                let (ya, yb) = (Self::arch(a) - 0.25, Self::arch(b) - 0.25);
                self.limb(p(a, ya - 1.0), p(b, yb - 1.0), [0.09, 0.09], 3, iron);
                let (from, to) = if k % 2 == 0 { (0.0, 1.0) } else { (1.0, 0.0) };
                self.limb(p(a, ya - from), p(b, yb - to), [0.05, 0.05], 3, iron);
            }
            for way in [-1.0, 1.0] {
                // It goes on down to the platform, leaning on the wall.
                let knee = Self::arch(ARCH);
                self.limb(
                    p(way * ARCH, knee - 0.3),
                    p(way * 17.4, 0.2),
                    [0.12, 0.12],
                    4,
                    iron,
                );
                self.limb(
                    p(way * ARCH, knee - 1.4),
                    p(way * 16.6, 0.2),
                    [0.12, 0.12],
                    4,
                    iron,
                );
                self.limb(
                    p(way * 16.9, 0.0),
                    p(way * 16.9, PLATFORMS),
                    [0.2, 0.2],
                    6,
                    iron,
                );
            }
        }
    }

    /// The two bridges from one side to the other, at the height of the street.
    fn foot_bridges(&mut self) {
        for x in [84.6, 128.2] {
            self.of(IRON);
            let iron = self.stone();
            let (a, b) = (24.0, 56.0);
            self.cuboid([x - 1.6, x + 1.6], [-0.45, 0.0], [a, b], iron);
            for side in [x - 1.6, x + 1.6] {
                let n = 10;
                for k in 0..n {
                    let z = |k: i32| a + (b - a) * f64::from(k) / f64::from(n);
                    let top = |k: i32| 1.2 + 1.5 * (PI * f64::from(k) / f64::from(n)).sin();
                    let p = |k: i32, y: f64| [side, y, z(k)];
                    self.limb(p(k, top(k)), p(k + 1, top(k + 1)), [0.11, 0.11], 4, iron);
                    self.limb(p(k, 0.0), p(k + 1, top(k + 1)), [0.06, 0.06], 4, iron);
                    self.limb(p(k, top(k)), p(k + 1, 0.0), [0.06, 0.06], 4, iron);
                    self.limb(p(k + 1, 0.0), p(k + 1, top(k + 1)), [0.07, 0.07], 4, iron);
                }
            }
        }
    }

    /// The wall along Rua Mauá, and the way in from the city.
    fn side_of_maua(&mut self, terrain: &Terrain) {
        let (l, r, z) = (8.2, 153.4, SIDES[1]);
        let (p, long) = Self::from_to([r, z], [l, z]);
        let ground = (0..6)
            .map(|k| {
                let x = l + (r - l) * f64::from(k) / 5.0;
                terrain.height(luz::on_map([x, z + 4.5])) - self.f.y
            })
            .fold(0.0, f64::min);
        self.of(STONE)
            .sheet(p, [0.0, long], [ground - 0.8, SIDE_TOP], 0.0);
        let (q, _) = Self::from_to([l, z - 0.4], [r, z - 0.4]);
        if self.near {
            self.of(BRICK).sheet(q, [0.0, long], [0.0, SIDE_TOP], 0.0);
        }
        let count = (long / 4.84).round();
        let wide = long / count;
        for k in 0..count as usize {
            let m = wide * (k as f64 + 0.5);
            self.of(BRICK);
            self.sheet(
                p,
                [m - wide / 2.0 + 0.5, m + wide / 2.0 - 0.5],
                [1.2, 6.9],
                0.02,
            );
            self.arched(p, m, 1.0, [1.7, 4.8]);
            if self.near {
                self.arched(q, long - m, 0.9, [0.1, 3.8]);
                self.of(STONE);
                let c = m + wide / 2.0;
                self.block_on(p, [c - 0.5, c + 0.5], [ground, 7.2], [0.0, 0.28]);
            }
        }
        self.of(STONE);
        self.block_on(p, [0.0, long], [ground - 0.3, 1.0], [0.0, 0.32]);
        self.block_on(p, [0.0, long], [7.2, 7.6], [-0.1, 0.3]);
        self.block_on(p, [0.0, long], [7.6, SIDE_TOP + 0.1], [-0.5, 0.65]);
        // The hall of the entrance.
        let ring = [[99.1, 64.9], [62.9, 64.9], [62.9, z], [99.1, z]];
        for k in [0, 1, 3] {
            let (p, long) = Self::from_to(ring[k], ring[(k + 1) % 4]);
            self.of(STONE)
                .sheet(p, [0.0, long], [ground - 0.8, 9.6], 0.0);
        }
        self.of(STONE);
        self.hoops(&ring, &[([8.4, 8.8], 0.3), ([8.8, 9.6], 0.75)]);
        self.of(DARK);
        let tar = self.stone();
        let lid = ring.map(|q| [q[0], 9.6, q[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], tar);
        let (p, long) = Self::from_to(ring[0], ring[1]);
        let wide = long / 7.0;
        for k in 0..7 {
            let m = wide * (f64::from(k) + 0.5);
            self.of(BRICK);
            self.sheet(
                p,
                [m - wide / 2.0 + 0.6, m + wide / 2.0 - 0.6],
                [5.4, 8.2],
                0.02,
            );
            self.arched(p, m, 1.45, [0.0, 4.6]);
            self.of(STONE);
            for c in [m - wide / 2.0, m + wide / 2.0] {
                self.block_on(p, [c - 0.45, c + 0.45], [ground, 8.4], [-0.1, 0.35]);
            }
        }
        for c in [0.4, long - 0.4] {
            let q = p.at(c, 0.0, -0.4);
            self.stone_cap([q[0], q[2]], 9.6, 3.0);
        }
        self.round_dormer(p, long / 2.0, 9.6, 1.6);
        self.of(IRON);
        self.block_on(p, [2.0, long - 2.0], [4.7, 5.0], [2.9, 3.05]);
        self.of(SKYLIGHT);
        let glass = self.stone();
        for (drop, up) in [(0.0, 1.0), (0.05, -1.0)] {
            let slope = [
                p.at(2.0, 5.3 - drop, 0.0),
                p.at(long - 2.0, 5.3 - drop, 0.0),
                p.at(long - 2.0, 4.95 - drop, 3.0),
                p.at(2.0, 4.95 - drop, 3.0),
            ];
            self.shell(&slope, [0.0, up, 0.0], glass);
        }
    }

    /// Tracks, platforms and the walls that hold the streets back.
    fn cutting(&mut self, terrain: &Terrain) {
        let [a, b] = ENDS;
        let [n, s] = WALLS;
        self.of(BALLAST);
        let stones = self.stone();
        let lane = |m: &mut Self, z: P2, middle: f64| {
            let v = [(a, z[0]), (b, z[0]), (b, z[1]), (a, z[1])]
                .map(|(x, z)| m.vertex([x, TRACKS, z], [0.0, 1.0, 0.0], [x, z - middle], stones));
            for t in quad(v) {
                m.block.draw(Surface::Trim, t);
                if m.near {
                    m.block.collide(Surface::Lot, t);
                }
            }
        };
        let edges = [
            QUAYS[0][1],
            29.05,
            QUAYS[1][0],
            QUAYS[1][1],
            47.1,
            QUAYS[2][0],
        ];
        for (k, z) in [
            [edges[0], edges[1]],
            [edges[1], edges[2]],
            [edges[3], edges[4]],
            [edges[4], edges[5]],
        ]
        .into_iter()
        .enumerate()
        {
            lane(self, z, LINES[k]);
        }
        self.of(STEEL);
        let steel = self.stone();
        for line in if self.near { &LINES[..] } else { &[] } {
            for way in [-0.835, 0.835] {
                let z = line + way;
                self.cuboid(
                    [a, b],
                    [TRACKS, TRACKS + 0.17],
                    [z - 0.035, z + 0.035],
                    steel,
                );
            }
        }
        for z in QUAYS {
            let top = [[a, z[0]], [b, z[0]], [b, z[1]], [a, z[1]]];
            let top = top.map(|q| [q[0], PLATFORMS, q[1]]);
            self.firm(Surface::Concrete, top, [0.0, 1.0, 0.0]);
            self.of(FLOOR);
            let floor = self.stone();
            self.cuboid([a, b], [TRACKS, PLATFORMS], z, floor);
        }
        self.retaining_walls(terrain);
        if self.near {
            self.platform_things();
        }
        // Each end is the dark under a street.
        self.of(DARK);
        for (p, long) in [Self::from_to([a, n], [a, s]), Self::from_to([b, s], [b, n])] {
            self.sheet(p, [0.0, long], [TRACKS, 0.9], 0.0);
        }
        self.of(OLD_BRICK);
        let brick = self.stone();
        for x in [[a - 0.45, a + 0.15], [b - 0.15, b + 0.45]] {
            self.cuboid(x, [-3.0, 1.25], [n, s], brick);
        }
        self.of(STONE);
        let stone = self.stone();
        for x in [[a - 0.55, a + 0.25], [b - 0.25, b + 0.55]] {
            self.cuboid(x, [1.25, 1.47], [n - 0.5, s + 0.5], stone);
        }
    }

    /// Hard to a wheel and never seen.
    pub(super) fn firm(&mut self, surface: Surface, corners: [P3; 4], out: P3) {
        if !self.near {
            return;
        }
        let v = corners.map(|p| self.vertex(p, out, [0.0; 2], [0; 4]));
        for t in quad(v) {
            self.block.collide(surface, t);
        }
    }

    fn retaining_walls(&mut self, terrain: &Terrain) {
        let [a, b] = ENDS;
        let [n, s] = WALLS;
        // Beside the building and the shed there is a floor instead of a street.
        let open = [[a, HALL[0] - 8.0], [HALL[1] + 8.0, b]];
        for [l, r] in open {
            for (z, out) in [(n, -1.0), (s, 1.0)] {
                let count = ((r - l) / 6.0).ceil() as usize;
                for k in 0..count {
                    let x = [k, k + 1].map(|k| l + (r - l) * k as f64 / count as f64);
                    let height = |x: f64, o: f64| {
                        terrain.height(luz::on_map([x, z + out * o])) - self.f.y + KERB
                    };
                    let low = x.map(|x| height(x, COVER + 0.4));
                    // As steep as it takes to go over what the ground left standing.
                    let rise = (0..7)
                        .flat_map(|i| (4..20).map(move |j| (i, 0.3 * f64::from(j))))
                        .map(|(i, o)| {
                            let t = f64::from(i) / 6.0;
                            let q = x[0] + (x[1] - x[0]) * t;
                            let over = height(q, o) - (low[0] + (low[1] - low[0]) * t);
                            over * COVER / (COVER - o)
                        })
                        .fold(0.0, f64::max)
                        .min(1.2);
                    let y = low.map(|y| y + rise);
                    let top = y[0].max(y[1]) + 1.25;
                    // Seen from the tracks, from the street, and the paving behind it.
                    self.of(OLD_BRICK);
                    let near = if out < 0.0 { [x[1], x[0]] } else { x };
                    let (p, long) = Self::from_to([near[0], z], [near[1], z]);
                    self.sheet(p, [0.0, long], [TRACKS, top], 0.0);
                    let (q, _) =
                        Self::from_to([near[1], z + out * 0.45], [near[0], z + out * 0.45]);
                    self.sheet(q, [0.0, long], [y[0].min(y[1]) - 0.6, top], 0.0);
                    self.of(STONE);
                    self.block_on(q, [0.0, long], [top, top + 0.22], [-0.55, 0.1]);
                    if self.near && k % 2 == 0 {
                        self.block_on(q, [-0.4, 0.4], [top - 1.8, top + 0.5], [-0.6, 0.18]);
                    }
                    self.of(FLOOR);
                    let floor = self.stone();
                    let far = z + out * COVER;
                    let strip = [
                        [x[0], y[0], z],
                        [x[1], y[1], z],
                        [x[1], low[1], far],
                        [x[0], low[0], far],
                    ];
                    self.face(Surface::Trim, &strip, [0.0, 1.0, 0.0], floor);
                    self.firm(Surface::Sidewalk, strip, [0.0, 1.0, 0.0]);
                    for (z, way) in [(z, -out), (z + out * 0.45, out)] {
                        let wall = [
                            [x[0], TRACKS, z],
                            [x[1], TRACKS, z],
                            [x[1], top, z],
                            [x[0], top, z],
                        ];
                        let toward = [0.0, 0.0, way];
                        self.firm(Surface::Concrete, wall, toward);
                    }
                }
            }
        }
        // In the shed: a wall of arches under each gallery, and the gallery.
        for (z, out, edge) in [(n + 0.7, -1.0, 23.4), (s, 1.0, 54.0)] {
            let [l, r] = HALL;
            let ends = if out < 0.0 {
                [[r, z], [l, z]]
            } else {
                [[l, z], [r, z]]
            };
            let (p, long) = Self::from_to(ends[0], ends[1]);
            self.of(OLD_BRICK)
                .sheet(p, [0.0, long], [PLATFORMS, 0.0], 0.0);
            let count = if self.near { 30 } else { 0 };
            for k in 0..count {
                let m = long * (f64::from(k) + 0.5) / f64::from(count);
                self.arched(p, m, 1.3, [PLATFORMS, PLATFORMS + 2.2]);
            }
            self.of(FLOOR);
            let floor = self.stone();
            let back = if out < 0.0 { DEEP[1] } else { SIDES[1] };
            let z = if out < 0.0 {
                [back, edge]
            } else {
                [edge, back]
            };
            self.cuboid([l, r], [-0.35, 0.0], z, floor);
            if self.near {
                self.balustrade([l, edge], [r, edge], 0.0);
                self.balustrade([r, edge], [l, edge], 0.0);
            }
        }
        // And across the ends of the paving, where the cutting stops.
        self.of(FLOOR);
        let floor = self.stone();
        for (x, out) in [(a, -1.0), (b, 1.0)] {
            let street = self.f.y;
            let y =
                |z: f64| terrain.height(luz::on_map([x + out * (COVER + 0.4), z])) - street + KERB;
            let far = x + out * COVER;
            let (from, to) = (n - COVER, s + COVER);
            for k in 0..16 {
                let z = [k, k + 1].map(|k| from + (to - from) * f64::from(k) / 16.0);
                let strip = [
                    [x, y(z[0]), z[0]],
                    [far, y(z[0]), z[0]],
                    [far, y(z[1]), z[1]],
                    [x, y(z[1]), z[1]],
                ];
                self.face(Surface::Trim, &strip, [0.0, 1.0, 0.0], floor);
                self.firm(Surface::Sidewalk, strip, [0.0, 1.0, 0.0]);
            }
            for (x, way) in [(x, -out), (x + out * 0.5, out)] {
                let wall = [[x, TRACKS, n], [x, TRACKS, s], [x, 1.4, s], [x, 1.4, n]];
                let toward = [way, 0.0, 0.0];
                self.firm(Surface::Concrete, wall, toward);
            }
        }
    }

    /// The canopy of wood by the northern platform, the lamps, and two trains.
    fn platform_things(&mut self) {
        let (l, r) = (-58.0, 0.0);
        self.of(ZINC);
        let zinc = self.stone();
        for up in [1.0, -1.0] {
            let y = if up > 0.0 { 0.0 } else { -0.08 };
            let slope = [
                [l, -0.2 + y, WALLS[0]],
                [r, -0.2 + y, WALLS[0]],
                [r, -0.95 + y, 26.0],
                [l, -0.95 + y, 26.0],
            ];
            self.shell(&slope, [0.0, up, 0.0], zinc);
        }
        self.of(STONE);
        let white = self.stone();
        self.cuboid([l, r], [-1.45, -0.95], [25.95, 26.03], white);
        self.of(IRON);
        let iron = self.stone();
        for k in 0..12 {
            let x = l + 2.5 + 5.0 * f64::from(k);
            self.limb(
                [x, PLATFORMS, 24.0],
                [x, -0.75, 24.0],
                [0.11, 0.09],
                6,
                iron,
            );
        }
        for k in 0..20 {
            let x = -52.0 + 13.5 * f64::from(k);
            for z in [35.0, 41.2] {
                self.of(IRON);
                self.limb(
                    [x, PLATFORMS, z],
                    [x, PLATFORMS + 3.3, z],
                    [0.07, 0.05],
                    5,
                    iron,
                );
                let globe = self.trim(Trim::Lamp, 1);
                let y = PLATFORMS + 3.3;
                let ball = [
                    [0.05, y],
                    [0.24, y + 0.16],
                    [0.24, y + 0.32],
                    [0.04, y + 0.48],
                ];
                self.lathe([x, z], &ball, 6, globe);
            }
        }
        for (line, from, cars) in [(LINES[1], -41.0, 6), (LINES[2], 36.0, 6)] {
            for k in 0..cars {
                let x = from + 20.6 * f64::from(k);
                self.train_car([x, x + 20.1], line);
            }
        }
    }

    /// A commuter train with no company on it: red and white.
    fn train_car(&mut self, x: P2, z: f64) {
        self.of(TRAIN);
        let (low, high) = (TRACKS + 0.95, TRACKS + 4.0);
        let half = 1.45;
        for (a, b) in [
            ([x[0], z - half], [x[1], z - half]),
            ([x[1], z + half], [x[0], z + half]),
        ] {
            let (p, long) = Self::from_to(a, b);
            self.glazed(p, [0.0, long], [low, high - 0.4], 0.0, 0.0);
        }
        self.of(STEEL);
        let grey = self.stone();
        for (x, way) in [(x[0], -1.0), (x[1], 1.0)] {
            let end = [
                [x, low, z - half],
                [x, low, z + half],
                [x, high - 0.4, z + half],
                [x, high, z + 0.7],
                [x, high, z - 0.7],
                [x, high - 0.4, z - half],
            ];
            self.shell(&end, [way, 0.0, 0.0], grey);
        }
        let roof = [
            [-half, high - 0.4],
            [-0.7, high],
            [0.7, high],
            [half, high - 0.4],
        ];
        for w in roof.windows(2) {
            let slope = [
                [x[0], w[0][1], z + w[0][0]],
                [x[1], w[0][1], z + w[0][0]],
                [x[1], w[1][1], z + w[1][0]],
                [x[0], w[1][1], z + w[1][0]],
            ];
            self.shell(&slope, [0.0, 1.0, 0.0], grey);
        }
        self.of(DARK);
        let dark = self.stone();
        for from in [x[0] + 1.6, x[1] - 4.6] {
            self.cuboid(
                [from, from + 3.0],
                [TRACKS + 0.17, low],
                [z - 1.1, z + 1.1],
                dark,
            );
        }
    }
}
