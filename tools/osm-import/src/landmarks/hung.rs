//! Two towers of the avenue that are more than a skin on their outline: the dark
//! slabs hung on shafts of concrete of the Banco Central, and the grey sheets cut by
//! slots of the Sesc. Measured on the map and on photos (docs/mapa.md).

use super::masonry::{Stone, Wall};
use super::{Landmark, Model};
use crate::dressing::Trim;
use crate::geo::P2;

/// `detail` of `Trim::Paint`, as in `modern.rs`.
const PAINT_GRAPHITE: u8 = 1;
const PAINT_BLUE: u8 = 6;
const PAINT_WHITE: u8 = 7;
const PAINT_DARK: u8 = 8;
const PAINT_ORANGE: u8 = 9;

/// The floors of the bank: `CENTRAL_BANK` of `landmark_looks.gdshaderinc` counts them
/// from the first one.
const FIRST: f64 = 4.6;
const STOREY: f64 = 3.25;
const fn floor(n: u8) -> f64 {
    FIRST + STOREY * n as f64
}

impl Model<'_> {
    /// The face of a dark slab: rows of windows between fins that stand out of it.
    fn finned(&mut self, wall: Wall, y: P2, crown: f64, dark: [u8; 4]) {
        const EVERY: f64 = 1.74;
        let ends = [0.0, wall.long].map(|u| {
            let p = wall.at(u, 0.0, 0.0);
            [p[0], p[2]]
        });
        self.pane(ends, wall.out(), y, Landmark::Treasury as u8);
        let top = y[1] + crown;
        for (low, high) in [(y[0] - 0.35, y[0] + 0.1), (top - 0.45, top)] {
            self.lump(wall, [0.0, wall.long], [low, high], [-0.1, 0.62], dark);
        }
        let bays = (wall.long / EVERY).round();
        let step = if self.near { 1 } else { 4 };
        for k in (0..=bays as usize).step_by(step) {
            let u = wall.long * k as f64 / bays;
            let half = if self.near { 0.085 } else { 0.2 };
            self.lump(wall, [u - half, u + half], [y[0], top], [0.0, 0.6], dark);
        }
    }

    /// Four slabs round a core, each cut in two, with shafts of concrete between them.
    pub(super) fn central_bank(&mut self, foot: f64) {
        const CROWN: f64 = 5.4;
        let low = [floor(0), floor(8)];
        let high = [floor(9), floor(22)];
        let [w, d] = self.f.size;
        let dark = self.trim(Trim::Paint, PAINT_GRAPHITE);
        let cast = self.dressed(Stone::Boards);
        let roof = self.trim(Trim::Concrete, 0);
        let glass = Landmark::GlassTower as u8;

        // The core, with a hall of glass at its foot.
        let core = ([5.0, w - 5.0], [2.6, d - 3.2]);
        for wall in Wall::round(core.0, core.1) {
            self.oblong(wall, [0.0, wall.long], [FIRST - 1.0, high[1]], 0.0, cast);
            let ends = [0.0, wall.long].map(|u| {
                let p = wall.at(u, 0.0, 0.0);
                [p[0], p[2]]
            });
            self.pane(ends, wall.out(), [foot, FIRST - 1.0], glass);
        }
        self.flat(core.0, core.1, high[1], 1.0, roof);
        self.cuboid(
            [9.0, w - 9.0],
            [high[1], high[1] + 3.0],
            [14.0, d - 14.0],
            cast,
        );

        // The four shafts.
        for x in [[3.6, 9.2], [w - 8.9, w - 3.4]] {
            for z in [[3.4, 9.4], [d - 9.6, d - 4.0]] {
                self.cuboid(x, [foot, high[1] + CROWN + 0.8], z, cast);
            }
        }

        // The slabs: the narrow ones look at the streets with a crown open to the sky.
        let slabs = [
            ([5.6, w - 5.2], [0.0, 3.6], 0, CROWN),
            ([w - 4.7, w], [10.3, 36.4], 1, 1.4),
            ([5.3, w - 5.7], [d - 3.6, d], 2, CROWN),
            ([0.0, 4.6], [10.3, 36.1], 3, 1.4),
        ];
        for (x, z, front, crown) in slabs {
            for (y, crown) in [(low, 0.0), (high, crown)] {
                for (k, wall) in Wall::round(x, z).into_iter().enumerate() {
                    if k == front {
                        self.finned(wall, y, crown, dark);
                    } else if (k + 2) % 4 != front {
                        // The ends: sheets of dark metal as high as the crown.
                        self.oblong(
                            wall,
                            [0.0, wall.long],
                            [y[0] - 0.35, y[1] + crown],
                            0.0,
                            dark,
                        );
                    }
                }
                self.flat(x, z, y[1], 1.0, roof);
                self.flat(x, z, y[0] - 0.35, -1.0, cast);
            }
            // Pillars under the ends.
            for px in x {
                for pz in z {
                    let inside = |p: f64, r: P2| {
                        if p == r[0] {
                            [p, p + 0.9]
                        } else {
                            [p - 0.9, p]
                        }
                    };
                    self.cuboid(inside(px, x), [foot, low[0]], inside(pz, z), cast);
                }
            }
        }
        if self.near {
            // The braces behind the open crown.
            for z in [3.0, d - 3.0] {
                for k in 0..5 {
                    let u = 9.4 + 2.2 * f64::from(k);
                    self.bar(
                        [u, high[1], z],
                        [u + 2.2, high[1] + CROWN - 0.6, z],
                        0.06,
                        dark,
                    );
                    self.bar(
                        [u + 2.2, high[1], z],
                        [u, high[1] + CROWN - 0.6, z],
                        0.06,
                        dark,
                    );
                }
            }
        }
    }

    /// Grey sheets with slots between them, no two alike, a side of glass with the
    /// stairs behind it, and round shafts.
    pub(super) fn arts_tower(&mut self, foot: f64) {
        const TOP: f64 = 58.9;
        const LOW: f64 = 7.4;
        const STOREY: f64 = 3.43;
        let [w, d] = self.f.size;
        let (x, z) = ([6.1, w], [0.0, d]);
        let sheets = Landmark::ArtsTower as u8;
        let glass = Landmark::GlassTower as u8;
        let white = self.trim(Trim::Paint, PAINT_WHITE);
        let dark = self.trim(Trim::Paint, PAINT_DARK);
        let cast = self.dressed(Stone::Boards);
        let warm = self.dressed(Stone::OldPlaster);
        let grey = self.trim(Trim::Paint, PAINT_GRAPHITE);
        for (k, wall) in Wall::round(x, z).into_iter().enumerate() {
            let ends = [0.0, wall.long].map(|u| {
                let p = wall.at(u, 0.0, 0.0);
                [p[0], p[2]]
            });
            let look = if k == 1 { glass } else { sheets };
            self.pane(ends, wall.out(), [LOW, TOP], look);
        }
        self.flat(x, z, TOP - 0.8, 1.0, self.trim(Trim::Concrete, 0));
        // The hall is open to the sidewalk, under a deep slab on pillars.
        self.cuboid([x[0] - 0.3, x[1] + 0.3], [5.4, LOW], [-0.6, d], grey);
        self.pane([[x[0], 4.0], [x[1], 4.0]], [0.0, -1.0], [foot, 5.4], glass);
        for wall in [
            Wall::new([x[1], 4.0], [x[1], d]),
            Wall::new([x[0], d], [x[0], 4.0]),
        ] {
            self.oblong(wall, [0.0, wall.long], [foot, 5.4], 0.0, grey);
        }
        for px in [x[0] + 0.6, (x[0] + x[1]) * 0.5, x[1] - 0.6] {
            self.pillar([px, 0.5], 0.42, [foot, 5.4], cast);
        }

        // The shafts, and the wall of concrete that joins them to the tower.
        let sides = if self.near { 20 } else { 10 };
        for pz in [9.1, 22.4] {
            self.lathe([2.25, pz], &[[2.25, foot], [2.25, TOP + 0.6]], sides, cast);
            self.lathe(
                [2.25, pz],
                &[[2.25, TOP + 0.55], [0.01, TOP + 0.62]],
                sides,
                cast,
            );
        }
        self.cuboid([2.0, x[0]], [foot, TOP - 1.5], [10.0, 21.6], warm);

        let side = Wall::new([w, 0.0], [w, d]);
        let floors = ((TOP - LOW) / STOREY) as usize;
        for n in 0..floors {
            let y = LOW + STOREY * n as f64;
            // Little terraces at the corner.
            self.cuboid([w - 1.3, w + 0.25], [y - 0.1, y + 1.0], [-0.25, 1.5], warm);
            if self.near {
                // The flights behind the glass.
                let run = if n % 2 == 0 { [2.2, 8.6] } else { [8.6, 2.2] };
                self.bar(
                    side.at(run[0], y, 0.05),
                    side.at(run[1], y + STOREY, 0.05),
                    0.06,
                    white,
                );
            }
        }
        if self.near {
            // The rail of glass of the lookout, and what washes the windows.
            for wall in Wall::round([x[0] + 0.3, x[1] - 0.3], [0.3, 14.0]) {
                let u = [0.0, wall.long];
                self.lump(wall, u, [TOP + 1.1, TOP + 1.16], [0.0, 0.06], white);
                self.oblong(wall, u, [TOP, TOP + 1.1], 0.03, self.trim(Trim::Glass, 0));
            }
            self.cuboid(
                [w - 3.2, w - 0.6],
                [TOP + 0.4, TOP + 1.8],
                [15.0, 17.4],
                dark,
            );
        }
        self.flag([(x[0] + x[1]) * 0.5, 2.0], TOP);
    }

    /// Piers of polished granite as wide as the dark glass between them, up to the
    /// sky. `foot` is where they begin.
    fn granite_piers(&mut self, wall: Wall, y: P2) {
        const EVERY: f64 = 1.8;
        let stone = self.dressed(Stone::RosyGranite);
        let ends = [0.0, wall.long].map(|u| {
            let p = wall.at(u, 0.0, 0.0);
            [p[0], p[2]]
        });
        self.pane(ends, wall.out(), y, Landmark::Bank as u8);
        let count = ((wall.long - 0.9) / EVERY).round();
        for k in 0..=count as usize {
            let u = 0.45 + (wall.long - 0.9) * k as f64 / count;
            self.lump(wall, [u - 0.45, u + 0.45], y, [0.0, 0.42], stone);
        }
        self.lump(
            wall,
            [0.0, wall.long],
            [y[1] - 0.5, y[1] + 0.6],
            [-0.2, 0.44],
            stone,
        );
    }

    /// The bank at the corner of the Rua Augusta.
    pub(super) fn bank(&mut self, foot: f64) {
        const TOP: f64 = 89.6;
        /// Of the gallery at the avenue.
        const LOW: f64 = 5.6;
        let [w, d] = self.f.size;
        let stone = self.dressed(Stone::RosyGranite);
        for (k, wall) in Wall::round([0.0, w], [0.0, d]).into_iter().enumerate() {
            let from = if k == 0 { LOW } else { foot };
            self.granite_piers(wall, [from, TOP]);
        }
        let roof = self.trim(Trim::Concrete, 0);
        self.flat([0.0, w], [0.0, d], TOP, 1.0, roof);
        self.cuboid([6.0, w - 6.0], [TOP, TOP + 3.2], [6.0, d - 6.0], stone);
        // The pad of steel over all of it.
        let steel = self.trim(Trim::Metal, 0);
        self.cuboid([3.4, 27.0], [TOP + 3.2, TOP + 3.7], [3.0, 27.0], steel);

        // The gallery: wide doors between piers, under a beam.
        let street = Wall::new([0.0, 0.0], [w, 0.0]);
        self.lump(street, [0.0, w], [LOW - 0.7, LOW], [-0.3, 0.44], stone);
        let hall = [[0.0, 2.4], [w, 2.4]];
        self.pane(
            hall,
            [0.0, -1.0],
            [foot, LOW - 0.7],
            Landmark::GlassTower as u8,
        );
        self.flat([0.0, w], [0.0, 2.4], LOW - 0.7, -1.0, stone);
        let doors = 9;
        for k in 0..=doors {
            let u = 0.45 + (w - 0.9) * f64::from(k) / f64::from(doors);
            self.cuboid([u - 0.45, u + 0.45], [foot, LOW - 0.7], [-0.4, 0.9], stone);
        }

        // The garden along the avenue, a rail of glass behind it, and the sign by the
        // corner.
        if self.near {
            self.cuboid([7.0, w - 1.0], [foot.min(0.0), 0.55], [-5.6, -3.6], stone);
            let leaf = self.trim(Trim::Hedge, 0);
            self.cuboid([7.2, w - 1.2], [0.5, 1.0], [-5.4, -4.1], leaf);
            for k in 0..9 {
                let u = 8.5 + 2.9 * f64::from(k);
                self.lathe(
                    [u, -4.7],
                    &[[0.1, 0.9], [0.65, 1.25], [0.45, 1.75], [0.02, 1.95]],
                    6,
                    leaf,
                );
            }
            let glass = self.trim(Trim::Glass, 0);
            self.cuboid([0.0, w], [0.1, 1.25], [-3.3, -3.26], glass);
        }
        self.cuboid([2.9, 4.9], [foot.min(0.0), 8.1], [-2.7, -2.4], stone);
        self.advert(
            [[3.3, -2.75], [4.5, -2.75]],
            [2.1, 6.9],
            super::BRAND_BANK,
            true,
        );
    }

    /// Its lower wing, down the Rua Augusta, in the same granite.
    pub(super) fn bank_wing(&mut self, foot: f64) {
        const TOP: f64 = 21.4;
        let [w, d] = self.f.size;
        for wall in Wall::round([0.0, w], [0.0, d]) {
            self.granite_piers(wall, [foot, TOP]);
        }
        self.flat([0.0, w], [0.0, d], TOP, 1.0, self.trim(Trim::Concrete, 0));
        if self.near {
            // Trees and bushes on its terrace.
            let leaf = self.trim(Trim::Hedge, 0);
            for k in 0..7 {
                let (x, z) = (3.0 + 4.6 * f64::from(k), 2.5 + 2.2 * f64::from(k * 3 % 4));
                let tall = 1.6 + 0.5 * f64::from(k * 5 % 3);
                self.lathe(
                    [x, z],
                    &[
                        [0.2, TOP],
                        [1.1, TOP + tall * 0.5],
                        [0.8, TOP + tall],
                        [0.05, TOP + tall * 1.25],
                    ],
                    7,
                    leaf,
                );
            }
        }
    }

    /// The house of photographs: a box of milky glass held over an open square, a red
    /// room inside it and a floor cut open to the avenue. The rooms behind the glass
    /// are painted by `landmark_looks.gdshaderinc`, which has the same heights.
    pub(super) fn photo_house(&mut self, foot: f64) {
        const LOW: f64 = 5.0;
        const TOP: f64 = 40.7;
        /// The floor open to the air, and how far in it goes.
        const OPEN: P2 = [17.4, 19.9];
        const DEEP: f64 = 4.2;
        /// The stairs are on the left of this.
        const STAIRS: f64 = 4.0;
        /// Looks of the shader, besides the one of the front.
        const SIDES: u8 = 57;
        const HALL: u8 = 58;
        let [w, d] = self.f.size;
        let front = Landmark::MilkGlass as u8;
        let steel = self.trim(Trim::Paint, PAINT_WHITE);
        let dark = self.trim(Trim::Paint, PAINT_GRAPHITE);
        let black = self.trim(Trim::Paint, PAINT_DARK);
        let cast = self.dressed(Stone::Boards);
        let glass = self.trim(Trim::Glass, 0);
        let lamp = self.trim(Trim::Lamp, 1);

        // The skin, round the open floor.
        let (left, right) = ([0.0, 0.0], [w, 0.0]);
        let toward = [0.0, -1.0];
        self.pane([left, right], toward, [LOW, OPEN[0]], front);
        self.pane([left, [STAIRS, 0.0]], toward, OPEN, front);
        self.pane([left, right], toward, [OPEN[1], TOP], front);
        let east = ([w, 0.0], [w, DEEP], [w, d]);
        self.pane([east.0, east.2], [1.0, 0.0], [LOW, OPEN[0]], SIDES);
        self.pane([east.1, east.2], [1.0, 0.0], OPEN, SIDES);
        self.pane([east.0, east.2], [1.0, 0.0], [OPEN[1], TOP], SIDES);
        self.pane([[w, d], [0.0, d]], [0.0, 1.0], [LOW, TOP], SIDES);
        self.pane([[0.0, d], left], [-1.0, 0.0], [LOW, TOP], SIDES);

        // The floor over the avenue: what is behind it, its rail and its lamps.
        self.pane([[STAIRS, DEEP], [w, DEEP]], toward, OPEN, HALL);
        self.pane([[STAIRS, 0.0], [STAIRS, DEEP]], [1.0, 0.0], OPEN, HALL);
        self.flat([STAIRS, w], [0.0, DEEP], OPEN[0], 1.0, cast);
        self.flat([STAIRS, w], [0.0, DEEP], OPEN[1], -1.0, steel);
        self.cuboid(
            [STAIRS, w + 0.05],
            [OPEN[0] - 0.2, OPEN[0] + 0.12],
            [-0.08, 0.3],
            steel,
        );
        self.cuboid(
            [STAIRS, w + 0.05],
            [OPEN[1] - 0.05, OPEN[1] + 0.2],
            [-0.08, 0.3],
            steel,
        );
        if self.near {
            self.cuboid(
                [STAIRS, w],
                [OPEN[0] + 0.12, OPEN[0] + 1.1],
                [0.36, 0.39],
                glass,
            );
            self.cuboid(
                [STAIRS, w],
                [OPEN[0] + 1.1, OPEN[0] + 1.15],
                [0.33, 0.42],
                steel,
            );
            self.cuboid(
                [w - 0.42, w - 0.36],
                [OPEN[0], OPEN[0] + 1.15],
                [0.4, DEEP],
                glass,
            );
            for z in [1.3, 2.7] {
                let x = [STAIRS + 0.8, w - 0.8];
                self.cuboid(x, [OPEN[1] - 0.06, OPEN[1] - 0.02], [z, z + 0.1], lamp);
            }
        }

        // The rim of the box, the lid and what stands on the roof.
        for y in [[LOW - 0.35, LOW + 0.05], [TOP - 0.1, TOP + 0.12]] {
            for wall in Wall::round([0.0, w], [0.0, d]) {
                self.lump(wall, [0.0, wall.long], y, [-0.3, 0.06], steel);
            }
        }
        for corner in [[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]] {
            for y in [[LOW, OPEN[0]], [OPEN[0], OPEN[1]], [OPEN[1], TOP]] {
                if y == OPEN && corner == [w, 0.0] {
                    continue;
                }
                self.pillar(corner, 0.07, y, steel);
            }
        }
        self.flat([0.0, w], [0.0, d], TOP, 1.0, self.trim(Trim::Concrete, 0));
        self.cuboid([1.2, w - 1.2], [TOP, TOP + 1.9], [2.4, d - 2.4], black);
        self.cuboid([0.8, w - 0.8], [TOP + 1.9, TOP + 2.9], [1.8, d - 2.0], dark);
        self.cuboid([1.2, 4.4], [TOP + 2.9, TOP + 4.1], [5.0, 12.0], cast);

        // The square under it, open from the avenue to the café.
        self.flat([0.0, w], [0.0, d], LOW - 0.35, -1.0, black);
        let back = 24.0;
        self.pane([[0.0, back], [w, back]], toward, [foot, LOW - 0.35], HALL);
        self.cuboid([0.0, 3.2], [foot, LOW - 0.35], [6.0, back], cast);
        for z in [7.6, 17.0] {
            self.cuboid([w - 1.6, w - 0.9], [foot, LOW - 0.35], [z, z + 1.2], cast);
        }
        self.cuboid([-0.2, 0.0], [foot, LOW - 0.35], [6.0, d], dark);
        self.cuboid([w, w + 0.2], [foot, LOW - 0.35], [back, d], dark);
        if self.near {
            for k in 0..9 {
                let z = 0.9 + 2.4 * f64::from(k);
                let x = [0.8, w - 0.8];
                self.cuboid(x, [LOW - 0.42, LOW - 0.36], [z, z + 0.09], lamp);
            }
            // Posters by the entrance, and the escalators that go up behind.
            for (x, paint) in [(0.35, PAINT_ORANGE), (1.75, PAINT_BLUE)] {
                let poster = self.trim(Trim::Paint, paint);
                self.cuboid([x, x + 1.1], [0.5, 2.6], [5.9, 6.0], poster);
            }
        }
        for x in [6.2, 8.0] {
            for (side, half) in [(x, 0.06), (x + 1.2, 0.06)] {
                self.bar([side, 0.7, 14.0], [side, LOW, 21.5], half, black);
                self.bar([side, 0.2, 14.0], [side, LOW - 0.5, 21.5], 0.16, black);
            }
        }
        // The dark walls of the lot.
        for x in [[-3.4, -3.1], [w + 0.22, w + 0.45]] {
            self.cuboid(x, [foot, 3.7], [0.3, d - 2.0], dark);
        }
    }
}
