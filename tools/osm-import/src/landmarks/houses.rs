//! The two mansions left from the first Paulista: the Casa das Rosas of 1935 and the
//! house of Joaquim Franco de Melo of 1905. The plans are the outlines of
//! OpenStreetMap, in the frame of the house; heights and ornaments were measured on
//! photos (docs/mapa.md).

use super::Model;
use super::masonry::{Carving, Finish, Hole, Iron, Leaf, Stone, Wall};
use crate::dressing::Trim;
use crate::geo::P2;

/// Floor of the ground floor, of the upper one, and the eaves of the Casa das Rosas.
const ROSE_FLOOR: f64 = 1.0;
const ROSE_UPPER: f64 = 5.7;
const ROSE_EAVES: f64 = 9.35;
/// Its tower, its body and its porch on the plan.
const TOWER: (P2, P2) = ([3.3, 8.7], [0.0, 5.4]);
const BODY: (P2, P2) = ([3.3, 18.0], [4.6, 23.2]);
const PORCH: (P2, P2) = ([12.3, 21.1], [1.4, 16.9]);

impl Model<'_> {
    pub(super) fn rose_house(&mut self) {
        let stones = [Stone::RoseCourses, Stone::RoseMoulding];
        let light = self.dressed(Stone::RoseMoulding);
        let plinth = self.dressed(Stone::Plinth);
        self.rose_tower(stones);
        // The body: its walls, seen above the porch and under it.
        let [front, side, back, left] = Wall::round(BODY.0, BODY.1);
        let shut = Finish::of(Leaf::Louvres);
        // Some are open, with the lights of the library behind.
        let sash = Finish::of(Leaf::Casement);
        let door = Finish::of(Leaf::Iron);
        let low = [ROSE_FLOOR, ROSE_UPPER - 0.4];
        let high = [ROSE_UPPER - 0.4, ROSE_EAVES];
        let window = |u: f64, half: f64| Hole::new(u, half, [2.0, 4.1]);
        let upper = |u: f64, half: f64| Hole::new(u, half, [6.1, 8.35]);
        // What the tower leaves of the front starts at its right side.
        let from = TOWER.0[1] - BODY.0[0];
        let doors = [
            (Hole::new(from + 1.7, 0.85, [ROSE_FLOOR + 0.02, 4.0]), door),
            (window(from + 4.9, 0.7), sash),
            (window(from + 7.6, 0.7), sash),
        ];
        self.pierced_wall(front, [from, front.long], low, &doors, stones);
        let above = [
            (upper(from + 1.7, 0.55), shut),
            (upper(from + 6.0, 1.05), sash),
        ];
        self.pierced_wall(front, [from, front.long], high, &above, stones);
        let row = |w: Wall, count: usize, make: &dyn Fn(f64) -> Hole, f: Finish| {
            (0..count)
                .map(|k| (make(w.long * (k as f64 + 0.5) / count as f64), f))
                .collect::<Vec<_>>()
        };
        for w in [side, back, left] {
            let count = (w.long / 3.7).round().max(1.0) as usize;
            let mut lows = row(w, count, &|u| window(u, 0.6), shut);
            let mut highs = row(w, count, &|u| upper(u, 0.6), shut);
            for (_, finish) in lows.iter_mut().step_by(2) {
                *finish = sash;
            }
            for (_, finish) in highs.iter_mut().skip(1).step_by(2) {
                *finish = sash;
            }
            self.pierced_wall(w, [0.0, w.long], low, &lows, stones);
            self.pierced_wall(w, [0.0, w.long], high, &highs, stones);
        }
        self.foot(BODY.0, BODY.1, plinth);
        self.rose_cornice(BODY.0, BODY.1, light);
        // Under the porch the wall has a belt, and the roof stands back from the eaves.
        let eaves = ROSE_EAVES + 0.62;
        let (x, z) = (
            [BODY.0[0] + 0.25, BODY.0[1] - 0.25],
            [BODY.1[0] + 0.25, BODY.1[1] - 0.25],
        );
        self.leaded_roof(x, z, eaves, 3.1, 1.7, Trim::Slate);
        self.rose_dormers(eaves);
        // The bay on the left and the kitchens behind.
        let (bx, bz) = ([0.0, 3.4], [11.1, 16.2]);
        for w in Wall::round(bx, bz) {
            let half = (w.long * 0.2).min(0.6);
            for (y, h) in [
                (low, window(w.long / 2.0, half)),
                (high, upper(w.long / 2.0, half)),
            ] {
                self.pierced_wall(w, [0.0, w.long], y, &[(h, shut)], stones);
            }
        }
        self.foot(bx, bz, plinth);
        self.rose_cornice(bx, bz, light);
        self.leaded_roof(bx, bz, eaves, 2.2, 1.1, Trim::Slate);
        let (kx, kz) = ([4.0, 11.7], [23.2, 32.4]);
        for w in Wall::round(kx, kz) {
            let count = (w.long / 3.2).round().max(1.0) as usize;
            let holes = row(w, count, &|u| window(u, 0.5), shut);
            self.pierced_wall(w, [0.0, w.long], [ROSE_FLOOR, 6.4], &holes, stones);
        }
        self.foot(kx, kz, plinth);
        self.mouldings(kx, kz, &[([6.2, 6.5], 0.3)], light);
        self.mansard(
            [kx[0] - 0.2, kx[1] + 0.2],
            [kz[0], kz[1] + 0.2],
            6.5,
            2.0,
            3.6,
            Trim::Clay,
        );
        self.rose_porch();
        for w in Wall::round(BODY.0, BODY.1) {
            self.stop(w, [-0.5, ROSE_EAVES]);
        }
        // The garden of the map, from the neighbour to the culture centre.
        let fence = Wall::new([-4.9, -8.9], [45.6, -8.2]);
        let gates = [(15.2, 1.5, false), (30.6, 2.0, true)];
        self.garden_fence(
            fence,
            &gates,
            [Stone::Plinth, Stone::RoseMoulding],
            Iron::Piers,
        );
    }

    /// The wall below the floor, with nothing in it.
    fn foot(&mut self, x: P2, z: P2, color: [u8; 4]) {
        for w in Wall::round([x[0] - 0.08, x[1] + 0.08], [z[0] - 0.08, z[1] + 0.08]) {
            self.oblong(w, [0.0, w.long], [-1.2, 1.0], 0.0, color);
        }
    }

    fn rose_cornice(&mut self, x: P2, z: P2, light: [u8; 4]) {
        let y = ROSE_EAVES;
        self.mouldings(
            x,
            z,
            &[
                ([5.28, 5.42], 0.07),
                ([y - 0.95, y - 0.85], 0.06),
                ([y, y + 0.16], 0.52),
                ([y + 0.16, y + 0.30], 0.66),
                ([y + 0.30, y + 0.62], 0.30),
            ],
            light,
        );
        for w in Wall::round(x, z) {
            self.brackets(w, [0.1, w.long - 0.1], [y - 0.62, y], 0.46, 0.56, light);
        }
    }

    fn rose_tower(&mut self, stones: [Stone; 2]) {
        let light = self.dressed(Stone::RoseMoulding);
        let plinth = self.dressed(Stone::Plinth);
        let (x, z) = TOWER;
        let shut = Finish::of(Leaf::Louvres);
        let middle = (x[1] - x[0]) / 2.0;
        for (k, w) in Wall::round(x, z).into_iter().enumerate() {
            let all = [0.0, w.long];
            // The side that looks at the entrance is plain stone, as is the back.
            let (low, high): (Vec<_>, Vec<_>) = match k {
                0 | 3 => (
                    vec![(Hole::new(middle, 0.62, [1.5, 4.2]), shut)],
                    vec![(Hole::new(middle, 0.74, [6.0, 8.0]).arched(0.38), shut)],
                ),
                _ => (Vec::new(), Vec::new()),
            };
            self.pierced_wall(w, all, [ROSE_FLOOR, 5.3], &low, stones);
            self.pierced_wall(w, all, [5.3, ROSE_EAVES], &high, stones);
            self.stop(w, [-0.5, ROSE_EAVES]);
        }
        self.foot(x, z, plinth);
        self.rose_cornice(x, z, light);
        // The balcony on its front.
        let front = Wall::new([x[0], z[0]], [x[1], z[0]]);
        self.lump(
            front,
            [middle - 1.75, middle + 1.75],
            [5.12, 5.42],
            [0.0, 1.0],
            light,
        );
        self.brackets(
            front,
            [middle - 1.4, middle + 1.4],
            [4.5, 5.12],
            0.8,
            2.8,
            light,
        );
        let rail = Wall::new(
            [x[0] + middle - 1.7, z[0] - 0.95],
            [x[0] + middle + 1.7, z[0] - 0.95],
        );
        self.carved_parapet(rail, [0.0, rail.long], 5.42, Stone::RoseMoulding);
        let y = ROSE_EAVES + 0.62;
        let (rx, rz) = ([x[0] + 0.2, x[1] - 0.2], [z[0] + 0.2, z[1] - 0.2]);
        self.leaded_roof(rx, rz, y, 4.7, 1.55, Trim::Slate);
        // A flat top with iron round it, and a point at each corner.
        let top = y + 4.7;
        let (tx, tz) = ([rx[0] + 1.35, rx[1] - 1.35], [rz[0] + 1.35, rz[1] - 1.35]);
        let lead = self.dressed(Stone::Lead);
        self.cuboid(tx, [top, top + 0.24], tz, lead);
        if self.near {
            for w in Wall::round(tx, tz) {
                self.cresting(w, top + 0.24, 0.62);
            }
        }
        for i in tx {
            for j in tz {
                let spike = [
                    [0.09, top + 0.24],
                    [0.05, top + 0.62],
                    [0.12, top + 0.80],
                    [0.03, top + 1.0],
                    [0.0, top + 1.75],
                ];
                self.lathe([i, j], &spike, 6, lead);
            }
        }
        let front = Wall::new(
            [x[0] + middle - 0.85, rz[0] - 0.05],
            [x[0] + middle + 0.85, rz[0] - 0.05],
        );
        self.dormer(front, y, 1.75, 1.3, Stone::RoseMoulding);
        let left = Wall::new(
            [rx[0] - 0.05, rz[0] + middle + 0.65],
            [rx[0] - 0.05, rz[0] + middle - 1.05],
        );
        self.dormer(left, y, 1.75, 1.3, Stone::RoseMoulding);
    }

    fn rose_dormers(&mut self, y: f64) {
        let (x, z) = BODY;
        let front = z[0] + 0.2;
        for c in [12.3, 15.9] {
            let w = Wall::new([c - 0.75, front], [c + 0.75, front]);
            self.dormer(w, y, 1.55, 1.3, Stone::RoseMoulding);
        }
        for c in [7.2, 11.6, 16.0, 20.4] {
            let right = x[1] - 0.2;
            let w = Wall::new([right, c - 0.75], [right, c + 0.75]);
            self.dormer(w, y, 1.55, 1.3, Stone::RoseMoulding);
            if c > 8.0 && !(9.0..18.0).contains(&c) {
                let left = x[0] + 0.2;
                let w = Wall::new([left, c + 0.75], [left, c - 0.75]);
                self.dormer(w, y, 1.55, 1.3, Stone::RoseMoulding);
            }
        }
    }

    /// Round the corner of the house, with a terrace on it and the entrance at its
    /// left end under a bowed gable.
    fn rose_porch(&mut self) {
        let light = self.dressed(Stone::RoseMoulding);
        let plinth = self.dressed(Stone::Plinth);
        let marble = self.dressed(Stone::Marble);
        let (x, z) = PORCH;
        let entry = [TOWER.0[1], x[0]];
        let inner = [BODY.0[1], BODY.1[0]];
        // The floor and the ceiling, in two arms.
        let arms = [
            ([entry[0], x[1]], [z[0], inner[1]]),
            ([inner[0], x[1]], [inner[1], z[1]]),
        ];
        for (x, z) in arms {
            self.cuboid(x, [-1.2, ROSE_FLOOR - 0.12], z, plinth);
            self.cuboid(x, [ROSE_FLOOR - 0.12, ROSE_FLOOR], z, marble);
            self.cuboid(x, [4.75, 5.42], z, light);
        }
        let front = Wall::new([entry[0], z[0]], [x[1], z[0]]);
        let side = Wall::new([x[1], z[0]], [x[1], z[1]]);
        let end = Wall::new([x[1], z[1]], [inner[0], z[1]]);
        for w in [front, side, end] {
            self.lump(w, [-0.12, w.long + 0.12], [5.42, 5.58], [-0.2, 0.32], light);
            self.lump(w, [-0.05, w.long + 0.05], [5.58, 5.72], [-0.2, 0.20], light);
        }
        let start = entry[1] - entry[0];
        self.carved_parapet(front, [start, front.long], 5.72, Stone::RoseMoulding);
        self.carved_parapet(side, [0.0, side.long], 5.72, Stone::RoseMoulding);
        self.carved_parapet(end, [0.0, end.long], 5.72, Stone::RoseMoulding);
        // Square pillars, two at the entrance, and little vases between the others.
        let half = 0.23;
        let line = z[0] + 0.36;
        let mut stand = vec![
            [entry[0] + 0.42, line],
            [entry[0] + 3.1, line],
            [entry[1] + 0.35, line],
        ];
        stand.extend([16.6, x[1] - 0.36].map(|x| [x, line]));
        stand.extend([5.2, 9.1, 13.0, z[1] - 0.36].map(|z| [x[1] - 0.36, z]));
        for c in &stand {
            self.pillar(*c, half, [ROSE_FLOOR, 4.75], light);
        }
        let mut low = |a: P2, b: P2| {
            self.balustrade(a, b, ROSE_FLOOR);
        };
        for k in 2..stand.len() - 1 {
            let (a, b) = (stand[k], stand[k + 1]);
            let gap = |p: P2, q: P2| {
                let way = crate::geo::unit(crate::geo::sub(q, p));
                crate::geo::add(p, crate::geo::mul(way, half))
            };
            low(gap(a, b), gap(b, a));
        }
        // The bowed gable over the entrance.
        let gable = Wall::new([entry[0] + 0.1, z[0]], [entry[0] + 3.45, z[0]]);
        let steps = if self.near { 12 } else { 5 };
        let (c, r, up) = (gable.long / 2.0, gable.long / 2.0, 1.05);
        let bow = |k: usize, grown: f64| {
            let (s, co) = (k as f64 * std::f64::consts::PI / steps as f64).sin_cos();
            [c - (r + grown) * co, 5.45 + (up + grown) * s]
        };
        for k in 0..steps {
            let (a, b) = (bow(k, 0.0), bow(k + 1, 0.0));
            self.plate(gable, &[[c, 5.45], b, a], 0.10, light);
            let (e, g) = (bow(k, 0.22), bow(k + 1, 0.22));
            self.plate(gable, &[a, b, g, e], 0.42, light);
            for (p, q, turn) in [(e, g, 1.0), (a, b, -1.0)] {
                let face = [
                    gable.at(p[0], p[1], -0.3),
                    gable.at(q[0], q[1], -0.3),
                    gable.at(q[0], q[1], 0.42),
                    gable.at(p[0], p[1], 0.42),
                ];
                let out = [(p[0] + q[0]) / 2.0 - c, (p[1] + q[1]) / 2.0 - 5.0];
                let toward = [
                    gable.way[0] * out[0] * turn,
                    out[1] * turn,
                    gable.way[1] * out[0] * turn,
                ];
                self.face(dc_world::Surface::Trim, &face, toward, light);
            }
        }
        let shell = Hole::new(c, 1.05, [5.50, 5.62]).arched(0.72);
        self.carving(gable, shell, 0.14, Carving::Shell);
        let steps = Wall::new([entry[0] + 0.75, z[0]], [entry[0] + 2.8, z[0]]);
        self.stoop(steps, [0.0, steps.long], ROSE_FLOOR, Stone::Marble);
        self.stop(front, [-0.5, 1.8]);
        self.stop(side, [-0.5, 1.8]);
        self.stop(end, [-0.5, 1.8]);
    }

    pub(super) fn old_mansion(&mut self) {
        let light = self.dressed(Stone::OldMoulding);
        let plinth = self.dressed(Stone::Plinth);
        let stones = [Stone::OldPlaster, Stone::OldMoulding];
        let floor = 1.3;
        let shut = Finish::of(Leaf::Louvres);
        // The long house behind, one floor over a cellar with small windows.
        let boxes = [([2.0, 14.3], [5.4, 15.2]), ([0.0, 14.2], [15.2, 35.0])];
        for (n, (x, z)) in boxes.into_iter().enumerate() {
            for (k, w) in Wall::round(x, z).into_iter().enumerate() {
                if n == 0 && (k == 0 || k == 2) {
                    // The front has its own, and the back is inside.
                    continue;
                }
                let count = (w.long / 3.1).round().max(1.0);
                let holes: Vec<_> = (0..count as usize)
                    .map(|k| {
                        let u = w.long * (k as f64 + 0.5) / count;
                        (Hole::new(u, 0.58, [2.1, 4.4]).arched(0.16), shut)
                    })
                    .collect();
                self.pierced_wall(w, [0.0, w.long], [floor - 0.1, 5.5], &holes, stones);
                let vents: Vec<_> = holes
                    .iter()
                    .map(|(h, _)| {
                        let vent = Finish::of(Leaf::Open).bare();
                        (Hole::new(h.u, 0.38, [0.35, 0.85]), vent)
                    })
                    .collect();
                self.pierced_wall(
                    w,
                    [0.0, w.long],
                    [-1.2, floor - 0.1],
                    &vents,
                    [Stone::Plinth; 2],
                );
                self.stop(w, [-0.5, 5.5]);
            }
            self.mouldings(
                x,
                z,
                &[
                    ([floor - 0.16, floor], 0.08),
                    ([4.85, 4.97], 0.06),
                    ([5.5, 5.66], 0.38),
                    ([5.66, 6.35], 0.05),
                    ([6.35, 6.47], 0.16),
                ],
                light,
            );
        }
        self.mansard([2.3, 13.9], [5.7, 15.6], 6.1, 2.4, 2.0, Trim::Clay);
        self.mansard([0.2, 14.0], [15.2, 34.8], 6.1, 3.2, 5.6, Trim::Clay);
        self.old_pavilion(floor);
        self.old_loggia(floor, plinth);
        self.old_turret();
        // Along the park that keeps the trees of the old garden, as on the map.
        let fence = Wall::new([-18.6, -3.9], [18.9, -3.3]);
        let gates = [(29.1, 1.2, false), (35.4, 1.6, false)];
        self.garden_fence(
            fence,
            &gates,
            [Stone::OldPlaster, Stone::OldMoulding],
            Iron::Piers,
        );
        let side = Wall::new([19.1, -3.3], [19.1, 35.0]);
        let old = self.dressed(Stone::OldPlaster);
        self.lump(side, [0.0, side.long], [-1.2, 2.6], [-0.2, 0.0], old);
        self.back(side, [0.0, side.long], [-1.2, 2.6], -0.2, old);
        self.stop(side, [-0.5, 2.6]);
    }

    /// The room that comes forward on the left, under a round gable.
    fn old_pavilion(&mut self, floor: f64) {
        let light = self.dressed(Stone::OldMoulding);
        let (x, z) = ([2.1, 6.2], [0.0, 5.6]);
        let half = (x[1] - x[0]) / 2.0;
        let spring = 5.9;
        let stones = [Stone::OldCourses, Stone::OldMoulding];
        let casement = Finish::of(Leaf::Casement);
        let window = Hole::new(half, 0.82, [2.35, 3.95]).arched(0.55);
        let [front, right, _, left] = Wall::round(x, z);
        self.pierced_wall(
            front,
            [0.0, front.long],
            [floor, spring],
            &[(window, casement)],
            stones,
        );
        for w in [right, left] {
            self.pierced_wall(w, [0.0, w.long], [floor, spring], &[], stones);
            self.stop(w, [-0.5, spring]);
        }
        self.stop(front, [-0.5, spring]);
        self.foot_of_old(x, z);
        // The gable: a half circle of wall, a deep round moulding and what it carries.
        let steps = if self.near { 18 } else { 7 };
        let arc = |r: f64, k: usize| {
            let (s, c) = (k as f64 * std::f64::consts::PI / steps as f64).sin_cos();
            [half - r * c, spring + r * s]
        };
        let wall = self.dressed(Stone::OldCourses);
        for k in 0..steps {
            let (a, b) = (arc(half, k), arc(half, k + 1));
            self.plate(front, &[[half, spring], b, a], 0.0, wall);
            for (r, out) in [
                ([half - 0.32, half - 0.12], 0.10),
                ([half - 0.12, half + 0.22], 0.38),
            ] {
                let ring = [
                    arc(r[0], k),
                    arc(r[0], k + 1),
                    arc(r[1], k + 1),
                    arc(r[1], k),
                ];
                self.plate(front, &ring, out, light);
            }
            for (r, turn, back) in [(half + 0.22, 1.0, -1.6), (half - 0.12, -1.0, 0.0)] {
                let (p, q) = (arc(r, k), arc(r, k + 1));
                let out = [(p[0] + q[0]) / 2.0 - half, (p[1] + q[1]) / 2.0 - spring];
                let face = [
                    front.at(p[0], p[1], back),
                    front.at(q[0], q[1], back),
                    front.at(q[0], q[1], 0.38),
                    front.at(p[0], p[1], 0.38),
                ];
                let toward = [out[0] * turn, out[1] * turn, 0.0];
                self.face(dc_world::Surface::Trim, &face, toward, light);
            }
            if self.near && k > 0 {
                // Brackets that follow the curve.
                let (p, q) = (arc(half - 0.34, k), arc(half - 0.12, k));
                self.bar(
                    front.at(p[0], p[1], 0.14),
                    front.at(q[0], q[1], 0.30),
                    0.07,
                    light,
                );
            }
        }
        self.carving(
            front,
            Hole::new(half, 0.92, [6.25, 6.55]).arched(0.95),
            0.05,
            Carving::Shell,
        );
        self.carving(
            front,
            Hole::new(half, 0.75, [5.05, 5.85]),
            0.05,
            Carving::Garland,
        );
        // Columns that stand half out of the corners, on tall feet.
        for u in [0.28, front.long - 0.28] {
            let c = front.at(u, 0.0, 0.16);
            self.lump(
                front,
                [u - 0.36, u + 0.36],
                [-0.4, 1.75],
                [0.0, 0.50],
                light,
            );
            self.column([c[0], c[2]], 0.25, [1.75, 5.05], light);
            self.lump(
                front,
                [u - 0.34, u + 0.34],
                [5.05, 5.55],
                [0.0, 0.46],
                light,
            );
            self.lump(front, [u - 0.40, u + 0.40], [5.55, 5.9], [0.0, 0.54], light);
        }
        self.lump(
            front,
            [0.55, front.long - 0.55],
            [1.12, 1.35],
            [0.0, 0.55],
            light,
        );
        let rail = 0.42;
        let ends = [
            front.at(0.62, 0.0, rail),
            front.at(front.long - 0.62, 0.0, rail),
        ];
        self.balustrade([ends[0][0], ends[0][2]], [ends[1][0], ends[1][2]], 1.35);
        // A round roof of tiles runs back from the gable.
        let clay = self.trim(Trim::Clay, 0);
        for k in 0..steps {
            let (p, q) = (arc(half + 0.1, k), arc(half + 0.1, k + 1));
            let out = [
                (p[0] + q[0]) / 2.0 - half,
                (p[1] + q[1]) / 2.0 - spring,
                0.0,
            ];
            let face = [
                front.at(p[0], p[1], -1.6),
                front.at(q[0], q[1], -1.6),
                front.at(q[0], q[1], -5.0),
                front.at(p[0], p[1], -5.0),
            ];
            self.face(dc_world::Surface::Trim, &face, out, clay);
        }
    }

    fn foot_of_old(&mut self, x: P2, z: P2) {
        let plinth = self.dressed(Stone::Plinth);
        for w in Wall::round([x[0] - 0.06, x[1] + 0.06], [z[0] - 0.06, z[1] + 0.06]) {
            self.oblong(w, [0.0, w.long], [-1.2, 1.3], 0.0, plinth);
        }
    }

    /// Three openings with soft corners before the door, a balustrade on top.
    fn old_loggia(&mut self, floor: f64, plinth: [u8; 4]) {
        let light = self.dressed(Stone::OldMoulding);
        let stones = [Stone::OldPlaster, Stone::OldMoulding];
        let (x, z) = ([6.2, 14.3], [2.6, 5.4]);
        let front = Wall::new([x[0], z[0]], [x[1], z[0]]);
        let open = Finish {
            leaf: Leaf::Open,
            deep: 0.42,
            frame: 0.0,
            sill: false,
        };
        // An arch seen through: the wall as thick as it is, and nothing behind.
        let arches = [(1.68, 0.68, 0.45), (4.35, 1.5, 0.55), (7.05, 0.68, 0.45)];
        let mut left = 0.0;
        let wall = self.dressed(Stone::OldPlaster);
        for (u, half, rise) in arches {
            let h = Hole::new(u, half, [floor, 3.75]).arched(rise);
            self.thick_arch(front, [left, u + half], [floor, 4.6], h, open.deep, wall);
            left = u + half;
        }
        self.oblong(front, [left, front.long], [floor, 4.6], 0.0, wall);
        for u in [0.62, 2.62, 6.10, front.long - 0.32] {
            self.lump(
                front,
                [u - 0.20, u + 0.20],
                [floor, 4.05],
                [0.0, 0.13],
                light,
            );
            self.lump(front, [u - 0.27, u + 0.27], [4.05, 4.6], [0.0, 0.24], light);
            self.lump(
                front,
                [u - 0.26, u + 0.26],
                [floor, floor + 0.85],
                [0.0, 0.20],
                light,
            );
        }
        // The rooms behind, their door and the floor between.
        let back = Wall::new([x[0], z[1]], [x[1], z[1]]);
        let holes = [
            (Hole::new(1.68, 0.5, [2.1, 3.9]), Finish::of(Leaf::Casement)),
            (
                Hole::new(4.35, 0.95, [floor + 0.02, 4.0]).arched(0.3),
                Finish::of(Leaf::Iron),
            ),
            (Hole::new(7.05, 0.5, [2.1, 3.9]), Finish::of(Leaf::Casement)),
        ];
        self.pierced_wall(back, [0.0, back.long], [floor, 4.6], &holes, stones);
        let marble = self.dressed(Stone::Marble);
        self.cuboid(x, [-1.2, floor - 0.1], z, plinth);
        self.cuboid(x, [floor - 0.1, floor], z, marble);
        self.cuboid([x[0] + 0.1, x[1] - 0.1], [4.5, 4.62], z, light);
        for (u, half, _) in [arches[0], arches[2]] {
            let (a, b) = (front.at(u - half, 0.0, -0.2), front.at(u + half, 0.0, -0.2));
            self.balustrade([a[0], a[2]], [b[0], b[2]], floor);
        }
        self.stoop(front, [3.15, 5.55], floor, Stone::Marble);
        for u in [3.0, 5.7] {
            self.lump(
                front,
                [u - 0.22, u + 0.22],
                [-0.4, floor + 0.55],
                [0.0, 1.5],
                light,
            );
        }
        // What lies on the arches.
        for (y, out) in [
            ([4.6, 5.05], 0.10),
            ([5.05, 5.35], 0.02),
            ([5.35, 5.5], 0.36),
            ([5.5, 5.62], 0.46),
        ] {
            self.lump(front, [0.0, front.long + out], y, [-0.4, out], light);
        }
        self.brackets(
            front,
            [0.5, front.long - 0.1],
            [5.1, 5.35],
            0.28,
            0.36,
            light,
        );
        let y = 5.62;
        for u in [0.55, 2.62] {
            self.lump(
                front,
                [u - 0.18, u + 0.18],
                [y, y + 0.98],
                [-0.36, 0.02],
                light,
            );
        }
        let at = |u: f64| {
            let p = front.at(u, 0.0, -0.16);
            [p[0], p[2]]
        };
        self.balustrade(at(0.75), at(2.44), y);
        self.balustrade(at(2.8), at(5.1), y);
        self.stop(front, [-0.5, 5.5]);
    }

    /// The part of a wall up to the right edge of an arch, with its thickness.
    fn thick_arch(&mut self, w: Wall, u: P2, y: P2, h: Hole, deep: f64, color: [u8; 4]) {
        self.oblong(w, [u[0], h.u - h.half], y, 0.0, color);
        const N: usize = 14;
        let soft = |k: usize| {
            // Flat in the middle and round at the corners.
            let t = k as f64 / N as f64 * std::f64::consts::PI;
            let (s, c) = t.sin_cos();
            let fold = |v: f64| v.signum() * v.abs().powf(0.55);
            [h.u - h.half * fold(c), h.y[1] + h.rise * fold(s)]
        };
        for k in 0..N {
            let (a, b) = (soft(k), soft(k + 1));
            self.plate(w, &[a, b, [b[0], y[1]], [a[0], y[1]]], 0.0, color);
            let face = [
                w.at(a[0], a[1], 0.0),
                w.at(b[0], b[1], 0.0),
                w.at(b[0], b[1], -deep),
                w.at(a[0], a[1], -deep),
            ];
            let middle = h.u - (a[0] + b[0]) / 2.0;
            self.face(
                dc_world::Surface::Trim,
                &face,
                [w.way[0] * middle, -0.6, w.way[1] * middle],
                color,
            );
        }
        for (u, turn) in [(h.u - h.half, 1.0), (h.u + h.half, -1.0)] {
            let face = [
                w.at(u, y[0], 0.0),
                w.at(u, h.y[1], 0.0),
                w.at(u, h.y[1], -deep),
                w.at(u, y[0], -deep),
            ];
            self.face(
                dc_world::Surface::Trim,
                &face,
                [w.way[0] * turn, 0.0, w.way[1] * turn],
                color,
            );
        }
    }

    /// The turret on the right with its onion of scales.
    fn old_turret(&mut self) {
        let light = self.dressed(Stone::OldMoulding);
        let stones = [Stone::OldPlaster, Stone::OldMoulding];
        let (x, z) = ([11.5, 14.3], [2.6, 5.4]);
        let y = [5.62, 8.15];
        for w in Wall::round(x, z) {
            let louvre = Finish {
                frame: 0.13,
                ..Finish::of(Leaf::Louvres)
            };
            let hole = Hole::new(w.long / 2.0, 0.44, [6.75, 7.5]).arched(0.44);
            self.pierced_wall(w, [0.0, w.long], y, &[(hole, louvre)], stones);
            for u in [0.24, w.long - 0.24] {
                self.lump(w, [u - 0.17, u + 0.17], [6.5, 7.95], [0.0, 0.09], light);
                self.lump(w, [u - 0.22, u + 0.22], [7.95, 8.15], [0.0, 0.16], light);
            }
            // The cornice bends up over the window.
            let steps = if self.near { 8 } else { 3 };
            let bow = |k: usize, r: f64| {
                let (s, c) = (k as f64 * std::f64::consts::PI / steps as f64).sin_cos();
                [w.long / 2.0 - (0.85 + r) * c, 8.35 + (0.38 + r) * s]
            };
            for k in 0..steps {
                self.plate(
                    w,
                    &[bow(k, 0.0), bow(k + 1, 0.0), bow(k + 1, 0.16), bow(k, 0.16)],
                    0.42,
                    light,
                );
                self.plate(
                    w,
                    &[[w.long / 2.0, 8.35], bow(k + 1, 0.0), bow(k, 0.0)],
                    0.20,
                    light,
                );
                let (a, b) = (bow(k, 0.16), bow(k + 1, 0.16));
                let lid = [
                    w.at(a[0], a[1], 0.42),
                    w.at(b[0], b[1], 0.42),
                    w.at(b[0], b[1], -0.2),
                    w.at(a[0], a[1], -0.2),
                ];
                self.face(dc_world::Surface::Trim, &lid, [0.0, 1.0, 0.0], light);
            }
        }
        self.mouldings(
            x,
            z,
            &[
                ([6.3, 6.5], 0.12),
                ([8.15, 8.35], 0.18),
                ([8.35, 8.5], 0.40),
                ([8.5, 8.95], 0.02),
            ],
            light,
        );
        let c = [(x[0] + x[1]) / 2.0, (z[0] + z[1]) / 2.0];
        // Its foot spreads over the cornice before the bulb.
        let onion = [
            [1.75, 8.95],
            [1.34, 9.25],
            [1.12, 9.50],
            [1.26, 9.85],
            [1.42, 10.25],
            [1.40, 10.60],
            [1.16, 11.05],
            [0.80, 11.50],
            [0.50, 11.95],
            [0.30, 12.35],
            [0.22, 12.70],
        ];
        let sides = if self.near { 20 } else { 8 };
        let scales = self.trim(Trim::Copper, 2);
        self.lathe(c, &onion, sides, scales);
        let copper = self.trim(Trim::Copper, 0);
        let tip = [
            [0.22, 12.70],
            [0.34, 12.82],
            [0.20, 12.98],
            [0.13, 13.3],
            [0.05, 15.6],
            [0.0, 15.9],
        ];
        self.lathe(c, &tip, 8, copper);
        self.lathe([x[1] + 0.02, z[0] - 0.02], &[[0.0, 0.0]], 3, copper);
    }
}
