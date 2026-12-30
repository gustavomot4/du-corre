//! The other end of the avenue: the white and grey slabs of the Edifício Nações
//! Unidas, the tower of blue glass in a net of white steel with a drum and a mast
//! on its roof (Itaú Cultural), and the pavilion of cedar sticks (Japan House).
//! Measured on the map and on photos (docs/mapa.md).

use dc_world::Surface;

use super::masonry::{Stone, Wall};
use super::{Landmark, Model, P3};
use crate::dressing::Trim;
use crate::geo::{P2, hash, unit};

/// `detail` of `Trim::Paint`, as in `modern.rs`; from 9 on they are of this file.
const PAINT_YELLOW: u8 = 5;
const PAINT_WHITE: u8 = 7;
const PAINT_DARK: u8 = 8;
const PAINT_ORANGE: u8 = 9;
const PAINT_ROSY: u8 = 10;
const PAINT_CEDAR: u8 = 11;
const PAINT_SLATE: u8 = 12;

/// Half of the thickness of the net of steel.
const NET: f64 = 0.17;

impl Model<'_> {
    pub(super) fn nations(&mut self, foot: f64) {
        const TOP: f64 = 64.0;
        /// Of the first band of windows.
        const LOW: f64 = 5.2;
        let [w, d] = self.f.size;
        let rows = Landmark::Nations as u8;
        let glass = Landmark::GlassTower as u8;
        let slate = self.trim(Trim::Paint, PAINT_SLATE);
        let rosy = self.trim(Trim::Paint, PAINT_ROSY);
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let dark = self.trim(Trim::Paint, PAINT_DARK);
        let roof = self.trim(Trim::Concrete, 0);

        // Two slabs, one behind the other, and the lifts between them.
        let front = ([0.0, w], [0.0, 11.2]);
        let rear = ([20.1, w - 3.5], [15.8, d]);
        for ((x, z), blind) in [(front, slate), (rear, rosy)] {
            for (k, wall) in Wall::round(x, z).into_iter().enumerate() {
                let ends = [
                    wall.from,
                    [
                        wall.from[0] + wall.way[0] * wall.long,
                        wall.from[1] + wall.way[1] * wall.long,
                    ],
                ];
                if k % 2 == 0 {
                    self.pane(ends, wall.out(), [LOW, TOP], rows);
                    self.pane(ends, wall.out(), [foot, LOW], glass);
                    // The slab over the shops and the edge of the roof.
                    self.lump(wall, [0.0, wall.long], [LOW - 0.5, LOW], [0.0, 0.5], white);
                    self.lump(
                        wall,
                        [0.0, wall.long],
                        [TOP, TOP + 0.7],
                        [-0.3, 0.12],
                        white,
                    );
                } else {
                    self.oblong(wall, [0.0, wall.long], [foot, TOP + 0.7], 0.0, blind);
                    if k == 1 {
                        // Shops under a dark slab, at the crossing.
                        let ahead = [0.0, wall.long].map(|u| {
                            let p = wall.at(u, 0.0, 0.04);
                            [p[0], p[2]]
                        });
                        self.pane(ahead, wall.out(), [foot, LOW - 1.2], glass);
                        self.lump(
                            wall,
                            [0.0, wall.long],
                            [LOW - 1.2, LOW - 0.8],
                            [0.0, 1.4],
                            dark,
                        );
                    }
                    if self.near {
                        // Thin edges of concrete stand out of the blind ends.
                        for u in [0.0, wall.long - 0.3] {
                            self.lump(wall, [u, u + 0.3], [LOW, TOP + 0.7], [0.0, 0.12], blind);
                        }
                    }
                }
            }
            self.flat(x, z, TOP, 1.0, roof);
        }
        let lifts = self.dressed(Stone::Boards);
        self.cuboid([23.6, w - 7.8], [foot, TOP + 3.4], [11.2, 15.8], lifts);
        self.cuboid([12.0, 17.0], [TOP, TOP + 2.8], [3.0, 8.0], white);

        // The yellow lattice of the corner, over the shops.
        let street = Wall::new([0.0, 0.0], [w, 0.0]);
        let yellow = self.trim(Trim::Paint, PAINT_YELLOW);
        let panel = [w - 13.0, w - 1.2];
        self.lump(street, panel, [LOW, LOW + 3.5], [0.0, 0.32], dark);
        if self.near {
            let (across, up) = (24, 7);
            for k in 0..=across {
                let u = panel[0] + (panel[1] - panel[0]) * f64::from(k) / f64::from(across);
                self.lump(
                    street,
                    [u - 0.09, u + 0.09],
                    [LOW, LOW + 3.5],
                    [0.32, 0.5],
                    yellow,
                );
            }
            for k in 0..=up {
                let y = LOW + 3.5 * f64::from(k) / f64::from(up);
                self.lump(street, panel, [y - 0.09, y + 0.09], [0.32, 0.48], yellow);
            }
            // The legs that lean under the front.
            for k in 0..6 {
                let u = 3.0 + 6.2 * f64::from(k);
                for lean in [-1.3, 1.3] {
                    self.bar([u, foot, -0.25], [u + lean, LOW - 0.5, -0.25], 0.2, slate);
                }
            }
        } else {
            self.oblong(street, panel, [LOW, LOW + 3.5], 0.5, yellow);
        }
    }

    /// White bars over glass: out from the sides to a short link in the middle, and
    /// back to them. `rows` of them go up a piece `u` of the wall.
    fn net(&mut self, wall: Wall, u: P2, y: P2, rows: u32, out: f64, color: [u8; 4]) {
        let at = |s: f64, h: f64| -> P3 { wall.at(u[0] + (u[1] - u[0]) * s, h, out) };
        let rise = (y[1] - y[0]) / f64::from(rows);
        for s in [0.0, 1.0] {
            self.bar(at(s, y[0]), at(s, y[1]), NET * 1.35, color);
        }
        for h in y {
            self.bar(at(0.0, h), at(1.0, h), NET * 1.35, color);
        }
        if !self.near {
            return;
        }
        for k in 0..rows {
            let low = y[0] + rise * f64::from(k);
            let (mid, high) = (low + rise * 0.5, low + rise);
            self.bar(at(0.32, mid), at(0.68, mid), NET, color);
            for (side, inner) in [(0.0, 0.32), (1.0, 0.68)] {
                self.bar(at(side, low), at(inner, mid), NET, color);
                self.bar(at(inner, mid), at(side, high), NET, color);
            }
        }
    }

    /// The tower in a net of white steel, with its drum.
    pub(super) fn drum_tower(&mut self, foot: f64) {
        const TOP: f64 = 58.0;
        /// Where the blue glass begins, over the halls.
        const HALLS: f64 = 14.5;
        let [w, _] = self.f.size;
        let (x, z) = ([0.0, w - 0.4], [0.0, 32.6]);
        let mirror = Landmark::BlueTower as u8;
        let clear = Landmark::GlassTower as u8;
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let sheets = self.dressed(Stone::WhitePlaster);
        let dark = self.trim(Trim::Paint, PAINT_DARK);

        let walls = Wall::round(x, z);
        for (k, wall) in walls.into_iter().enumerate() {
            let end = wall.at(wall.long, 0.0, 0.0);
            let ends = [wall.from, [end[0], end[2]]];
            self.pane(ends, wall.out(), [HALLS, TOP], mirror);
            let sides = k % 2 == 1;
            // The corner towards the avenue is of clear glass down to the floor.
            let clear_part = match k {
                0 => [0.0, wall.long],
                1 => [0.0, 7.5],
                3 => [wall.long - 7.5, wall.long],
                _ => [0.0, 0.0],
            };
            if clear_part[1] > clear_part[0] {
                let ends = clear_part.map(|u| {
                    let p = wall.at(u, 0.0, 0.0);
                    [p[0], p[2]]
                });
                self.pane(ends, wall.out(), [foot, HALLS], clear);
            }
            let shut = match k {
                0 => [0.0, 0.0],
                1 => [7.5, wall.long],
                3 => [0.0, wall.long - 7.5],
                _ => [0.0, wall.long],
            };
            self.oblong(wall, shut, [foot, HALLS], 0.0, sheets);
            // The net covers the front, and one strip of each side.
            let strip = match k {
                1 => [12.5, 21.0],
                3 => [wall.long - 21.0, wall.long - 12.5],
                _ => [0.0, wall.long],
            };
            if k != 2 {
                self.net(wall, strip, [HALLS, TOP], 7, 0.12, white);
            }
            for y in [HALLS, TOP] {
                self.bar(
                    wall.at(0.0, y, 0.12),
                    wall.at(wall.long, y, 0.12),
                    0.26,
                    white,
                );
            }
            if sides && self.near {
                // Big braces over the closed halls.
                let near_corner = |u: f64| if k == 1 { u } else { wall.long - u };
                for (a, b) in [
                    (7.5, 11.5),
                    (15.5, 11.5),
                    (15.5, 20.0),
                    (25.0, 20.0),
                    (25.0, 30.0),
                ] {
                    self.bar(
                        wall.at(near_corner(a), HALLS, 0.1),
                        wall.at(near_corner(b), foot.max(0.0), 0.1),
                        0.2,
                        white,
                    );
                }
            }
            if k != 2 && self.near {
                // Sunshades and braces in front of the clear glass.
                for n in 0..8 {
                    let y = 3.4 + 1.4 * f64::from(n);
                    self.lump(wall, clear_part, [y, y + 0.12], [0.0, 0.55], white);
                }
                let [a, b] = clear_part;
                let mid = (a + b) * 0.5;
                for (p, q) in [
                    ([a, HALLS], [mid, 8.9]),
                    ([b, HALLS], [mid, 8.9]),
                    ([mid, 8.9], [a, 3.4]),
                    ([mid, 8.9], [b, 3.4]),
                ] {
                    self.bar(
                        wall.at(p[0], p[1], 0.6),
                        wall.at(q[0], q[1], 0.6),
                        0.2,
                        white,
                    );
                }
            }
        }
        // The four corners.
        for px in x {
            for pz in z {
                self.bar([px, foot, pz], [px, TOP + 0.3, pz], 0.3, white);
            }
        }
        self.flat(x, z, TOP - 0.6, 1.0, self.trim(Trim::Concrete, 0));
        // The stairs, in a round shaft of concrete behind.
        let shaft = self.dressed(Stone::WhitePlaster);
        self.cuboid([4.6, 7.8], [foot, TOP + 1.5], [32.6, 38.6], shaft);

        // A glass canopy over the way in, and the yellow wall inside of it.
        self.cuboid([w * 0.2, w * 0.8], [3.1, 3.3], [-2.6, 0.0], white);
        let yellow = self.trim(Trim::Paint, PAINT_YELLOW);
        self.cuboid([w * 0.58, w * 0.7], [foot, 7.6], [-0.5, -0.1], yellow);
        self.oval_drum([w * 0.48, 9.5], TOP);
        self.cuboid([2.0, w - 2.4], [TOP - 0.6, TOP + 2.4], [18.0, 30.0], dark);
    }

    /// A drum of black steel on legs, half of it dressed in orange sheet, and the
    /// mast in the middle.
    fn oval_drum(&mut self, c: P2, foot: f64) {
        const R: P2 = [7.6, 5.6];
        const LOW: f64 = 6.4;
        const TALL: f64 = 8.2;
        const SIDES: usize = 20;
        let dark = self.trim(Trim::Paint, PAINT_DARK);
        let orange = self.trim(Trim::Paint, PAINT_ORANGE);
        let steel = self.trim(Trim::Metal, 0);
        // The long way of the oval goes along the tower.
        let rim = |k: usize, r: f64| -> P2 {
            let (s, cs) = (k as f64 * std::f64::consts::TAU / SIDES as f64).sin_cos();
            [c[0] + r * R[1] * cs, c[1] + r * R[0] * s]
        };
        let [low, high] = [foot + LOW, foot + LOW + TALL];
        for k in 0..SIDES {
            let (a, b) = (rim(k, 1.0), rim(k + 1, 1.0));
            // Dressed on the half that looks down the avenue.
            let dressed = (6..14).contains(&k);
            if dressed {
                for turn in [1.0, -1.0] {
                    let out = unit([b[1] - a[1], a[0] - b[0]]);
                    let face = [
                        [a[0], low, a[1]],
                        [b[0], low, b[1]],
                        [b[0], high, b[1]],
                        [a[0], high, a[1]],
                    ];
                    let color = if turn > 0.0 { orange } else { dark };
                    self.face(
                        Surface::Trim,
                        &face,
                        [out[0] * turn, 0.0, out[1] * turn],
                        color,
                    );
                }
            }
            if !self.near {
                continue;
            }
            for y in [low, low + TALL * 0.5, high] {
                self.bar([a[0], y, a[1]], [b[0], y, b[1]], 0.13, dark);
            }
            if k % 2 == 0 {
                self.bar([a[0], low, a[1]], [a[0], high + 1.0, a[1]], 0.1, dark);
                let hub = rim(k, 0.16);
                self.bar([a[0], low, a[1]], [hub[0], low, hub[1]], 0.1, dark);
                self.bar([a[0], low, a[1]], [hub[0], low + 3.0, hub[1]], 0.07, dark);
                self.bar(
                    [a[0], high + 1.0, a[1]],
                    [rim(k + 2, 1.0)[0], high + 1.0, rim(k + 2, 1.0)[1]],
                    0.05,
                    steel,
                );
            }
        }
        for k in [2, 8, 12, 18] {
            let (a, b) = (rim(k, 0.8), rim(k, 0.62));
            self.bar(
                [a[0], foot - 0.6, a[1]],
                [b[0], low + 0.2, b[1]],
                0.24,
                steel,
            );
        }
        self.lattice(
            c,
            foot,
            &[
                [0.0, 1.5],
                [LOW, 1.5],
                [18.0, 1.1],
                [28.0, 0.55],
                [34.0, 0.12],
            ],
        );
        let lamp = self.trim(Trim::Lamp, super::RED_LAMP);
        let y = foot + 34.0;
        self.cuboid(
            [c[0] - 0.25, c[0] + 0.25],
            [y, y + 0.5],
            [c[1] - 0.25, c[1] + 0.25],
            lamp,
        );
    }

    /// The old bank behind a curtain of cedar slats, no two of the same length, and
    /// with a wall of pierced white slabs on the side of the square.
    pub(super) fn cedar_house(&mut self, foot: f64) {
        const TOP: f64 = 14.4;
        /// Foot and head of the two rows of windows.
        const PANES: [P2; 2] = [[0.0, 4.1], [6.2, 9.5]];
        const BASE: f64 = 3.3;
        let [w, d] = self.f.size;
        let slate = self.trim(Trim::Paint, PAINT_SLATE);
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let dark = self.trim(Trim::Paint, PAINT_DARK);
        let cedar = self.trim(Trim::Paint, PAINT_CEDAR);
        let roof = self.trim(Trim::Concrete, 0);
        let glass = Landmark::CedarHouse as u8;

        // The hall along the avenue, and the wing behind its left half.
        let hall = ([0.0, w], [0.0, 16.8]);
        let wing = ([0.0, 20.8], [16.8, d]);
        for (x, z) in [hall, wing] {
            for wall in Wall::round(x, z) {
                self.oblong(wall, [0.0, wall.long], [foot, TOP], 0.0, slate);
            }
            self.flat(x, z, TOP - 0.5, 1.0, roof);
        }
        let street = Wall::new([0.0, 0.0], [w, 0.0]);
        self.oblong(street, [0.0, w], [foot.min(0.0), TOP], 0.02, dark);
        for y in PANES {
            self.pane([[0.4, -0.05], [w - 0.4, -0.05]], street.out(), y, glass);
        }
        // Dark steel round the roof, for the screens to hang from.
        self.lump(street, [-0.2, w + 0.2], [TOP - 0.25, TOP], [0.0, 1.3], dark);

        let luck = |k: usize, of: u64| (hash(k as u64 * 97 + of) % 1000) as f64 / 1000.0;
        // The curtain goes on past the corner, as a gate.
        let long = w + 3.4;
        if self.near {
            let every = 0.31;
            for k in 0..(long / every) as usize {
                let u = every * (k as f64 + 0.3 + 0.5 * luck(k, 1));
                let wide = 0.045 + 0.035 * luck(k, 2);
                let out = 0.95 + 0.22 * luck(k, 3);
                let tiers = [
                    ([0.12, 2.3 + 2.1 * luck(k, 4)], 0.92),
                    ([3.0 + 1.9 * luck(k, 5), 6.4 + 1.7 * luck(k, 6)], 0.75),
                    ([7.3 + 2.1 * luck(k, 7), 11.4 + 2.9 * luck(k, 8)], 0.85),
                    ([10.6 + luck(k, 9), TOP + 0.1], 0.5),
                ];
                for (n, (y, share)) in tiers.into_iter().enumerate() {
                    let gate = u > w && n > 0;
                    if luck(k, 20 + n as u64) < share && !gate {
                        self.lump(street, [u - wide, u + wide], y, [out, out + 0.1], cedar);
                    }
                }
            }
            // Thin rods carry them, none of them all the way.
            for (n, y) in [0.25, 1.7, 3.05, 4.4, 5.6, 7.0, 8.1, 9.0, 10.4, 11.8, 13.2]
                .into_iter()
                .enumerate()
            {
                let mut from = -0.1;
                let mut k = 0;
                // Only the lowest reach the gate.
                let end = if y < 3.5 { long } else { w };
                while from < end {
                    let to = (from + 5.0 + 7.0 * luck(n * 40 + k, 11)).min(end);
                    let y = y + 0.3 * (luck(n * 40 + k, 12) - 0.5);
                    self.lump(street, [from, to], [y, y + 0.045], [0.88, 0.94], dark);
                    from = to - 0.4 + 1.2 * luck(n * 40 + k, 13);
                    k += 1;
                }
            }
            for u in [0.3, w * 0.25, w * 0.5, w * 0.75, w - 0.3] {
                self.lump(street, [u - 0.05, u + 0.05], [0.0, TOP], [0.72, 0.84], dark);
            }
        } else {
            let mut u = 0.4;
            while u < w {
                self.oblong(street, [u - 0.2, u + 0.2], [0.1, TOP], 1.0, cedar);
                u += 1.3;
            }
        }

        // The square: upright slabs of white concrete cut at all heights, so that the
        // dark behind them shows, over a plain foot.
        let square = Wall::new([w, 0.0], [w, 16.8]);
        self.oblong(square, [0.0, square.long], [BASE, TOP], 0.03, dark);
        if !self.near {
            self.oblong(square, [0.0, square.long], [BASE, TOP], 0.2, white);
            return;
        }
        let count = (square.long / 0.34).floor();
        for k in 0..count as usize {
            let u = square.long * (k as f64 + 0.5) / count;
            let mut y = BASE - 0.5 * luck(k, 30);
            let mut n = 0;
            while y < TOP - 0.4 {
                let to = (y + 0.7 + 1.5 * luck(k * 9 + n, 31)).min(TOP + 0.15);
                self.lump(square, [u - 0.12, u + 0.12], [y, to], [0.06, 0.2], white);
                y = to + 0.12 + 0.2 * luck(k * 9 + n, 32);
                n += 1;
            }
        }
    }

    /// The low hall round the tower of the drum: glass under a white slab at the
    /// avenue, plain white with plants on its roof along the side.
    pub(super) fn drum_foot(&mut self, foot: f64) {
        const TOP: f64 = 5.0;
        let [w, d] = self.f.size;
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let sheets = self.dressed(Stone::WhitePlaster);
        // The tower begins here, seen from this corner.
        let (x, z) = (6.2, 4.4);
        self.cuboid([0.0, x], [foot, TOP], [0.9, d], sheets);
        self.pane(
            [[x, 2.6], [w, 2.6]],
            [0.0, -1.0],
            [foot, TOP - 0.5],
            Landmark::GlassTower as u8,
        );
        self.cuboid([x, w], [TOP - 0.5, TOP], [0.0, z], white);
        if self.near {
            for k in 0..4 {
                let u = x + 0.4 + (w - x - 0.8) * f64::from(k) / 3.0;
                self.bar([u, foot, 0.5], [u, TOP - 0.5, 0.5], 0.11, white);
            }
            let leaf = self.trim(Trim::Hedge, 0);
            self.cuboid([0.3, x - 0.4], [TOP, TOP + 0.75], [1.2, 2.2], leaf);
            self.cuboid([0.3, 1.2], [TOP, TOP + 0.7], [2.2, d - 2.0], leaf);
        }
    }
}
