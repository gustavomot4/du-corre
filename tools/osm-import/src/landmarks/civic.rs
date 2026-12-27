//! Three buildings that the avenue kept from between 1903 and 1935: the school of
//! Ramos de Azevedo, the Instituto Pasteur and the church of São Luís Gonzaga. The
//! plans are the outlines of OpenStreetMap, in the frame of the building; heights and
//! ornaments were measured on photos (docs/mapa.md).

use super::masonry::{Carving, Finish, Hole, Iron, Leaf, Stone, Wall};
use super::theatre::glyph;
use super::{BRAND_DINER, Model, P3};
use crate::dressing::Trim;
use crate::geo::{P2, add, mul, right, sub, unit};

/// Holes side by side with the same finish.
fn row(at: &[f64], hole: impl Fn(f64) -> Hole, finish: Finish) -> Vec<(Hole, Finish)> {
    at.iter().map(|u| (hole(*u), finish)).collect()
}

/// `count` places along a wall, each in the middle of its bay.
fn bays(u: P2, count: usize) -> Vec<f64> {
    let step = (u[1] - u[0]) / count as f64;
    (0..count).map(|k| u[0] + step * (k as f64 + 0.5)).collect()
}

/// Of the school: the ground floor, the upper one and the cornice.
const SCHOOL: [f64; 4] = [0.9, 5.55, 10.6, 11.3];
const SCHOOL_STONES: [Stone; 2] = [Stone::SchoolCourses, Stone::SchoolMoulding];

const CHURCH_STONES: [Stone; 2] = [Stone::ChurchCourses, Stone::ChurchMoulding];
/// Its floor, the top of its columns, of what lies on them, and of the pediment.
const NAVE: [f64; 4] = [1.0, 11.2, 13.9, 17.3];

impl Model<'_> {
    /// An urn on a pedestal.
    fn vase(&mut self, c: P2, y: f64, tall: f64, color: [u8; 4]) {
        let r = |r: f64, h: f64| [r * tall, y + h * tall];
        let profile = [
            r(0.22, 0.0),
            r(0.22, 0.10),
            r(0.10, 0.18),
            r(0.12, 0.28),
            r(0.36, 0.52),
            r(0.38, 0.66),
            r(0.30, 0.72),
            r(0.20, 0.84),
            r(0.07, 0.92),
            r(0.0, 1.0),
        ];
        self.lathe(c, &profile, if self.near { 10 } else { 5 }, color);
    }

    pub(super) fn school(&mut self) {
        let light = self.dressed(Stone::SchoolMoulding);
        let [floor, upper, cornice, top] = SCHOOL;
        // From the ends to the middle, each a step further out.
        let boxes: [(P2, P2); 3] = [
            ([0.9, 43.1], [2.1, 16.5]),
            ([4.1, 39.3], [0.75, 16.55]),
            ([12.3, 31.2], [0.0, 17.6]),
        ];
        let barred = Finish::of(Leaf::Barred);
        for (n, (x, z)) in boxes.into_iter().enumerate() {
            for (k, w) in Wall::round(x, z).into_iter().enumerate() {
                let all = [0.0, w.long];
                let (mut low, mut high) = (Vec::new(), Vec::new());
                let window = |u: f64| Hole::new(u, 0.52, [1.55, 4.45]);
                let above = |u: f64| Hole::new(u, 0.52, [6.35, 9.15]);
                match (n, k) {
                    (0, 0) => {
                        // Two slender arches at each end, over the porch.
                        let ends = [1.0, 2.35, w.long - 2.35, w.long - 1.0];
                        let arch = |u: f64| Hole::new(u, 0.42, [6.5, 8.85]).arched(0.42);
                        high = row(&ends, arch, barred);
                    }
                    (1, 0) => {
                        let pairs = [1.7, 2.95, 5.45, 6.7];
                        let mut at = pairs.to_vec();
                        at.extend(pairs.iter().rev().map(|u| w.long - u));
                        low = row(&at, window, barred);
                        high = row(&at, above, barred);
                    }
                    (2, 0) => {
                        let at = bays([0.35, w.long - 0.35], 6);
                        low = row(&at, |u| Hole::new(u, 0.78, [1.55, 4.5]), barred);
                        high = row(&at, |u| Hole::new(u, 0.72, [6.55, 9.35]), barred);
                    }
                    (0, 1 | 3) | (2, 2) => {
                        let count = (w.long / 2.9).round() as usize;
                        let at = bays(all, count);
                        low = row(&at, window, barred);
                        high = row(&at, above, barred);
                    }
                    _ => {}
                }
                // What a bigger box hides has no windows and is not drawn.
                let hidden = matches!((n, k), (0 | 1, 2));
                if !hidden {
                    self.pierced_wall(w, all, [floor, upper], &low, SCHOOL_STONES);
                    self.pierced_wall(w, all, [upper, cornice], &high, SCHOOL_STONES);
                }
                self.oblong(w, all, [-1.2, floor], 0.06, light);
                self.stop(w, [-0.5, top]);
            }
            let out = 0.10 * n as f64;
            self.mouldings(
                x,
                z,
                &[
                    ([floor - 0.05, floor + 0.12], 0.10),
                    ([upper - 0.12, upper + 0.10], 0.09),
                    ([cornice - 0.62, cornice - 0.50], 0.06),
                    ([cornice - 0.08, cornice + 0.12], 0.34),
                    ([cornice + 0.12, cornice + 0.28], 0.62),
                    ([cornice + 0.28, top + out], 0.06),
                    ([top + out, top + out + 0.12], 0.16),
                ],
                light,
            );
        }
        self.school_front(light);
        // The roof behind the parapets.
        self.mansard([1.4, 42.6], [2.6, 16.0], top - 0.5, 1.5, 6.4, Trim::Clay);
        self.school_porch([39.55, 43.35], 40.0, light);
        self.school_porch([0.65, 4.45], 4.0, light);
        let fence = Wall::new([0.4, -3.7], [48.6, -3.2]);
        let gates = [(2.2, 1.1, false), (41.1, 1.1, true)];
        // Shrubs between the fence and the windows.
        let leaves = self.trim(Trim::Hedge, 0);
        for x in [[5.2, 20.6], [23.0, 38.2]] {
            self.cuboid(x, [-0.6, 0.72], [-3.1, -1.9], leaves);
        }
        let looks = [Stone::SchoolPlaster, Stone::SchoolMoulding];
        self.garden_fence(fence, &gates, looks, Iron::Posts(1.62));
    }

    /// The middle of the front: pilasters, what is carved over the windows, and an
    /// attic with urns.
    fn school_front(&mut self, light: [u8; 4]) {
        let [floor, upper, cornice, top] = SCHOOL;
        let w = Wall::new([12.3, 0.0], [31.2, 0.0]);
        let at = bays([0.35, w.long - 0.35], 6);
        let step = at[1] - at[0];
        for k in 0..=6 {
            let u = (0.35 + step * k as f64).clamp(0.34, w.long - 0.34);
            let half = 0.26;
            self.lump(
                w,
                [u - half, u + half],
                [upper + 0.1, cornice - 0.62],
                [0.0, 0.12],
                light,
            );
            self.lump(
                w,
                [u - half - 0.07, u + half + 0.07],
                [9.55, 9.98],
                [0.0, 0.20],
                light,
            );
        }
        for u in at {
            let crown = Hole::new(u, 0.62, [9.42, 10.02]);
            self.carving(w, crown, 0.10, Carving::Garland);
            // A round pediment over the window of the ground floor.
            let steps = if self.near { 8 } else { 3 };
            let bow = |k: usize, r: f64| {
                let t = std::f64::consts::PI * (0.18 + 0.64 * k as f64 / steps as f64);
                [u - r * 1.22 * t.cos(), 4.02 + r * 0.98 * t.sin()]
            };
            for k in 0..steps {
                let (a, b, c, d) = (bow(k, 1.0), bow(k + 1, 1.0), bow(k + 1, 1.16), bow(k, 1.16));
                self.plate(w, &[a, b, c, d], 0.22, light);
                let lid: Vec<P3> = [(d, 0.0), (c, 0.0), (c, 0.22), (d, 0.22)]
                    .map(|(p, out)| w.at(p[0], p[1], out))
                    .to_vec();
                self.face(dc_world::Surface::Trim, &lid, [0.0, 1.0, 0.0], light);
                let sill = [(a, 0.0), (b, 0.0), (b, 0.22), (a, 0.22)]
                    .map(|(p, out)| w.at(p[0], p[1], out));
                self.face(dc_world::Surface::Trim, &sill, [0.0, -1.0, 0.0], light);
            }
            let panel = Hole::new(u, 0.70, [5.72, 6.30]);
            self.carving(w, panel, 0.04, Carving::Shell);
        }
        // The attic and its urns.
        let attic = [top + 0.3, top + 1.25];
        self.lump(w, [2.2, w.long - 2.2], attic, [-0.9, -0.12], light);
        self.back(w, [2.2, w.long - 2.2], attic, -0.9, light);
        self.lump(
            w,
            [2.05, w.long - 2.05],
            [attic[1], attic[1] + 0.14],
            [-1.0, 0.0],
            light,
        );
        for u in [0.55, 2.7, w.long - 2.7, w.long - 0.55] {
            let c = w.at(u, 0.0, -0.45);
            let foot = if (2.0..w.long - 2.0).contains(&u) {
                attic[1] + 0.14
            } else {
                top + 0.32
            };
            self.cuboid(
                [c[0] - 0.3, c[0] + 0.3],
                [foot, foot + 0.3],
                [c[2] - 0.3, c[2] + 0.3],
                light,
            );
            self.vase([c[0], c[2]], foot + 0.3, 1.05, light);
        }
        for c in [[4.6, 1.25], [38.8, 1.25], [1.4, 2.6], [42.6, 2.6]] {
            self.vase(c, top + 0.2, 0.85, light);
        }
        self.lump(
            w,
            [0.0, w.long],
            [floor - 0.05, floor + 0.14],
            [0.0, 0.14],
            light,
        );
    }

    /// A low house before each end, with the door under an arch.
    fn school_porch(&mut self, x: P2, inner: f64, light: [u8; 4]) {
        let z = [-0.55, 2.2];
        let floor = SCHOOL[0];
        let [front, right, _, left] = Wall::round(x, z);
        let middle = front.long / 2.0;
        let door = Finish {
            leaf: Leaf::Wood,
            deep: 0.9,
            frame: 0.28,
            sill: false,
        };
        let arch = Hole::new(middle, 1.02, [floor * 0.55, 2.95]).arched(1.02);
        self.pierced_wall(
            front,
            [0.0, front.long],
            [floor * 0.5, 5.1],
            &[(arch, door)],
            SCHOOL_STONES,
        );
        for w in [right, left] {
            self.pierced_wall(w, [0.0, w.long], [-1.2, 5.1], &[], SCHOOL_STONES);
            self.stop(w, [-0.5, 5.1]);
        }
        self.stop(front, [-0.5, 5.1]);
        self.oblong(front, [0.0, front.long], [-1.2, floor * 0.5], 0.04, light);
        self.mouldings(x, z, &[([5.0, 5.2], 0.16), ([5.2, 5.34], 0.30)], light);
        self.carving(
            front,
            Hole::new(middle, 0.62, [4.15, 4.85]),
            0.12,
            Carving::Shell,
        );
        // The parapet climbs in steps towards the taller wall.
        let climb = if inner < 20.0 { -1.0 } else { 1.0 };
        for (from, to, high) in [(0.0, 1.0, 0.75), (0.0, 0.62, 1.1), (0.0, 0.30, 1.45)] {
            let ends = if climb > 0.0 {
                [from, to]
            } else {
                [1.0 - to, 1.0 - from]
            };
            let u = ends.map(|t: f64| t * front.long);
            self.lump(front, u, [5.34, 5.34 + high], [-0.34, 0.0], light);
            self.back(front, u, [5.34, 5.34 + high], -0.34, light);
        }
        self.stoop(
            front,
            [middle - 1.3, middle + 1.3],
            floor * 0.5,
            Stone::Plinth,
        );
    }

    pub(super) fn pasteur(&mut self) {
        const EAVES: f64 = 8.55;
        let white = self.dressed(Stone::WhiteMoulding);
        let ochre = self.dressed(Stone::OchrePlaster);
        let stones = [Stone::OchrePlaster, Stone::WhiteMoulding];
        let (x, z) = ([0.0, 17.6], [0.1, 17.0]);
        let guarded = Finish {
            deep: 0.20,
            frame: 0.24,
            ..Finish::of(Leaf::Barred)
        };
        let sash = Finish {
            leaf: Leaf::Casement,
            ..guarded
        };
        let door = Finish {
            leaf: Leaf::Wood,
            deep: 0.45,
            frame: 0.26,
            sill: false,
        };
        for (k, w) in Wall::round(x, z).into_iter().enumerate() {
            let all = [0.0, w.long];
            let at = bays([0.35, w.long - 0.35], 5);
            let low = |u: f64| Hole::new(u, 0.62, [1.45, 3.85]).arched(0.16);
            let high = |u: f64| Hole::new(u, 0.62, [5.95, 7.85]).arched(0.14);
            let mut under = row(&at, low, guarded);
            let mut over = row(&at, high, sash);
            if k == 0 {
                under[2] = (Hole::new(at[2], 0.85, [0.55, 3.95]).arched(0.26), door);
                over[2] = (Hole::new(at[2], 0.78, [5.3, 7.85]).arched(0.14), sash);
            }
            self.pierced_wall(w, all, [0.5, 4.75], &under, stones);
            self.pierced_wall(w, all, [4.75, EAVES], &over, stones);
            self.oblong(w, all, [-1.2, 0.5], 0.08, self.dressed(Stone::Plinth));
            self.stop(w, [-0.5, EAVES]);
            // Flat pilasters between the windows, and a medal in a frame between
            // the floors.
            let step = at[1] - at[0];
            for n in 0..=5 {
                let u = (0.35 + step * n as f64).clamp(0.3, w.long - 0.3);
                self.lump(
                    w,
                    [u - 0.24, u + 0.24],
                    [0.5, EAVES - 0.2],
                    [0.0, 0.09],
                    ochre,
                );
            }
            for (n, u) in at.iter().enumerate() {
                if k == 0 && n == 2 {
                    continue;
                }
                self.lump(w, [u - 0.55, u + 0.55], [4.62, 5.42], [0.0, 0.05], ochre);
                let c = w.at(*u, 5.02, 0.07);
                let half = [
                    w.way[0].abs().mul_add(0.13, 0.04),
                    w.way[1].abs().mul_add(0.13, 0.04),
                ];
                self.cuboid(
                    [c[0] - half[0], c[0] + half[0]],
                    [4.84, 5.20],
                    [c[2] - half[1], c[2] + half[1]],
                    white,
                );
            }
        }
        // A deep white eave, and clay on four slopes.
        let out = 1.05;
        let (ex, ez) = ([x[0] - out, x[1] + out], [z[0] - out, z[1] + out]);
        self.cuboid(ex, [EAVES, EAVES + 0.24], ez, white);
        let lead = self.dressed(Stone::Lead);
        self.mouldings(ex, ez, &[([EAVES + 0.24, EAVES + 0.36], 0.06)], lead);
        self.mansard(ex, ez, EAVES + 0.34, 3.6, 8.0, Trim::Clay);
        // The balcony over the door, and the little gable over all of it.
        let w = Wall::new([x[0], z[0]], [x[1], z[0]]);
        let u = w.long / 2.0;
        self.lump(w, [u - 1.25, u + 1.25], [4.95, 5.18], [0.0, 0.62], white);
        self.brackets(w, [u - 1.0, u + 1.0], [4.35, 4.95], 0.5, 2.0, white);
        let rail = [w.at(u - 1.18, 0.0, 0.54), w.at(u + 1.18, 0.0, 0.54)];
        self.balustrade([rail[0][0], rail[0][2]], [rail[1][0], rail[1][2]], 5.18);
        self.lump(
            w,
            [u - 0.72, u + 0.72],
            [4.42, 4.90],
            [0.0, 0.16],
            self.dressed(Stone::Plinth),
        );
        let y = EAVES + 0.5;
        self.lump(w, [u - 1.9, u + 1.9], [y, y + 1.0], [-1.6, 0.0], ochre);
        self.lump(
            w,
            [u - 2.1, u + 2.1],
            [y + 1.0, y + 1.22],
            [-1.6, 0.16],
            white,
        );
        for way in [-1.0, 1.0] {
            let at = u + way * 1.6;
            self.lump(w, [at - 0.24, at + 0.24], [y, y + 1.0], [0.0, 0.14], white);
        }
        let peak = [[u - 1.7, y + 1.22], [u + 1.7, y + 1.22], [u, y + 1.95]];
        self.plate(w, &peak, 0.0, ochre);
        for way in [0, 1] {
            let (a, b) = (peak[way], peak[2]);
            let lid = [
                w.at(a[0], a[1], 0.12),
                w.at(b[0], b[1], 0.12),
                w.at(b[0], b[1], -1.6),
                w.at(a[0], a[1], -1.6),
            ];
            self.face(dc_world::Surface::Trim, &lid, [0.0, 1.0, 0.0], white);
        }
        let c = w.at(u, 0.0, -0.3);
        self.vase([c[0], c[2]], y + 1.85, 1.0, white);
        self.stoop(w, [u - 1.1, u + 1.1], 0.5, Stone::Plinth);
        // A low rail keeps people off the windows.
        for ends in [[0.3, u - 1.6], [u + 1.6, w.long - 0.3]] {
            self.spears(w, ends, [0.0, 0.92], 0.75);
        }
    }

    /// The stairs and the lifts of the pyramid, in a tower of brown stone with no
    /// windows but a slit at each floor.
    pub(super) fn brown_slab(&mut self) {
        const TOP: f64 = 101.0;
        const STOREY: f64 = 3.6;
        let stone = self.dressed(Stone::BrownGranite);
        let dark = self.trim(Trim::Window, 0);
        let [w, d] = self.f.size;
        for (k, wall) in Wall::round([0.0, w], [0.0, d]).into_iter().enumerate() {
            self.oblong(wall, [0.0, wall.long], [0.0, TOP], 0.0, stone);
            self.stop(wall, [0.0, TOP.min(30.0)]);
            if k == 1 || k == 3 {
                let u = wall.long * 0.5;
                let floors = if self.near {
                    (TOP / STOREY) as usize
                } else {
                    0
                };
                for n in 2..floors {
                    let y = STOREY * n as f64 + 1.1;
                    self.oblong(wall, [u - 1.6, u + 1.6], [y, y + 0.7], 0.03, dark);
                }
            }
        }
        self.cuboid(
            [0.0, w],
            [TOP - 0.1, TOP],
            [0.0, d],
            self.trim(Trim::Concrete, 0),
        );
    }

    /// The house of the sandwiches: white, with a bowed porch of giant columns.
    pub(super) fn diner(&mut self) {
        const FLOOR: f64 = 0.35;
        const UPPER: f64 = 4.55;
        const TOP: f64 = 7.75;
        let white = self.dressed(Stone::WhiteMoulding);
        let stones = [Stone::WhitePlaster, Stone::WhiteMoulding];
        let glass = Finish {
            leaf: Leaf::Shop,
            deep: 0.22,
            frame: 0.16,
            sill: false,
        };
        let sash = Finish::of(Leaf::Casement);
        let boxes: [(P2, P2); 2] = [([0.7, 18.2], [1.6, 20.0]), ([0.0, 19.8], [20.0, 24.8])];
        for (n, (x, z)) in boxes.into_iter().enumerate() {
            for (k, w) in Wall::round(x, z).into_iter().enumerate() {
                let all = [0.0, w.long];
                if (n, k) == (1, 0) || (n, k) == (0, 2) {
                    continue;
                }
                let count = (w.long / 3.6).round().max(1.0) as usize;
                let at = if (n, k) == (0, 0) {
                    vec![2.4, 6.4, 8.85, 11.3, 15.1]
                } else {
                    bays(all, count)
                };
                let low = row(&at, |u| Hole::new(u, 0.95, [0.75, 3.35]), glass);
                let high = row(&at, |u| Hole::new(u, 0.72, [5.15, 7.05]), sash);
                self.pierced_wall(w, all, [FLOOR, UPPER], &low, stones);
                self.pierced_wall(w, all, [UPPER, TOP], &high, stones);
                self.oblong(w, all, [-1.2, FLOOR], 0.06, self.dressed(Stone::Plinth));
                self.stop(w, [-0.5, TOP]);
            }
            self.mouldings(
                x,
                z,
                &[
                    ([UPPER - 0.30, UPPER - 0.05], 0.12),
                    ([TOP - 0.55, TOP - 0.42], 0.08),
                    ([TOP, TOP + 0.18], 0.36),
                    ([TOP + 0.18, TOP + 0.36], 0.62),
                    ([TOP + 0.36, TOP + 0.97], 0.02),
                    ([TOP + 0.97, TOP + 1.10], 0.12),
                ],
                white,
            );
            for w in Wall::round(x, z) {
                self.brackets(
                    w,
                    [0.15, w.long - 0.15],
                    [TOP - 0.20, TOP],
                    0.24,
                    0.34,
                    white,
                );
            }
            self.cuboid(
                [x[0] + 0.1, x[1] - 0.1],
                [TOP + 0.2, TOP + 0.4],
                [z[0] + 0.1, z[1] - 0.1],
                self.dressed(Stone::Lead),
            );
        }
        // Balconies on brackets beside the porch.
        let front = Wall::new([0.7, 1.6], [18.2, 1.6]);
        for u in [2.4, 15.1] {
            self.lump(
                front,
                [u - 1.45, u + 1.45],
                [UPPER - 0.05, UPPER + 0.16],
                [0.0, 0.85],
                white,
            );
            self.brackets(
                front,
                [u - 1.1, u + 1.1],
                [UPPER - 0.65, UPPER - 0.05],
                0.66,
                2.2,
                white,
            );
            let rail = [u - 1.38, u + 1.38].map(|u| front.at(u, 0.0, 0.75));
            self.balustrade(
                [rail[0][0], rail[0][2]],
                [rail[1][0], rail[1][2]],
                UPPER + 0.16,
            );
        }
        // The great porch, two floors high, and the round one of the side door.
        self.round_porch([9.55, 5.2], 5.2, [-0.75, 0.75], [FLOOR, TOP], 4, 0.42);
        self.round_porch([18.2, 10.7], 3.7, [0.82, 2.32], [FLOOR, UPPER], 5, 0.21);
        self.round_porch([17.6, 5.0], 1.5, [0.55, 2.35], [FLOOR, UPPER], 2, 0.17);
        // The board over the roof.
        let c = 9.45;
        let board = [c - 4.8, c + 4.8];
        let z = 3.0;
        let frame = self.trim(Trim::Metal, 0);
        self.cuboid(
            [board[0] - 0.1, board[1] + 0.1],
            [10.9, 13.5],
            [z, z + 0.35],
            frame,
        );
        for x in [board[0] + 1.0, board[1] - 1.0] {
            self.cuboid([x, x + 0.15], [8.1, 10.9], [z + 0.1, z + 0.25], frame);
        }
        for ends in [
            [[board[0], z - 0.03], [board[1], z - 0.03]],
            [[board[1], z + 0.38], [board[0], z + 0.38]],
        ] {
            self.advert(ends, [11.0, 13.4], BRAND_DINER, false);
        }
    }

    /// Part of a circle that stands before a wall on `count` columns, with a terrace
    /// on it. `turn` goes from the street round to the right, in radians.
    fn round_porch(&mut self, c: P2, r: f64, turn: P2, y: P2, count: usize, thick: f64) {
        let white = self.dressed(Stone::WhiteMoulding);
        let marble = self.dressed(Stone::Marble);
        let steps = if self.near { 14 } else { 6 };
        let rim = |t: f64, r: f64| {
            let (s, co) = (turn[0] + (turn[1] - turn[0]) * t).sin_cos();
            [c[0] + r * s, c[1] - r * co]
        };
        let tall = y[1] - y[0];
        let beam = [y[1] - tall * 0.09, y[1] + 0.02];
        for k in 0..steps {
            let t = [k, k + 1].map(|k| k as f64 / steps as f64);
            let bands = [
                (beam, 0.0),
                ([y[1] + 0.02, y[1] + 0.18], 0.26),
                ([y[1] + 0.18, y[1] + 0.34], 0.48),
                ([-1.2, y[0]], 0.12),
            ];
            for (h, out) in bands {
                let (a, b) = (rim(t[0], r + out), rim(t[1], r + out));
                let away = sub(mul(add(a, b), 0.5), c);
                let face = [
                    [a[0], h[0], a[1]],
                    [b[0], h[0], b[1]],
                    [b[0], h[1], b[1]],
                    [a[0], h[1], a[1]],
                ];
                self.face(
                    dc_world::Surface::Trim,
                    &face,
                    [away[0], 0.0, away[1]],
                    white,
                );
                for (h, up) in [(h[0], -1.0), (h[1], 1.0)] {
                    let color = if h == y[0] { marble } else { white };
                    // A flat piece as far as the wall behind.
                    let (p, q) = (rim(t[0], r * 0.72), rim(t[1], r * 0.72));
                    let lid = [
                        [a[0], h, a[1]],
                        [b[0], h, b[1]],
                        [q[0], h, q[1]],
                        [p[0], h, p[1]],
                    ];
                    self.face(dc_world::Surface::Trim, &lid, [0.0, up, 0.0], color);
                }
            }
            self.balustrade(rim(t[0], r - 0.1), rim(t[1], r - 0.1), y[1] + 0.34);
        }
        for k in 0..count {
            let p = rim((k as f64 + 0.5) / count as f64, r - thick * 1.5);
            self.column(p, thick, [y[0], beam[0]], white);
        }
    }

    pub(super) fn church(&mut self) {
        let light = self.dressed(Stone::ChurchMoulding);
        let wall = self.dressed(Stone::ChurchCourses);
        let [floor, capital, cornice, _] = NAVE;
        const WIDE: f64 = 16.1;
        const DEEP: f64 = 62.2;
        /// Depth of the porch, and where its opening starts and ends.
        const PORCH: f64 = 4.6;
        const OPEN: P2 = [3.3, 12.8];
        let front = Wall::new([0.0, 0.0], [WIDE, 0.0]);
        // The blocks at the corners and the walls of the porch.
        for (x, side) in [([0.0, OPEN[0]], 1), ([OPEN[1], WIDE], 3)] {
            let [f, ..] = Wall::round(x, [0.0, PORCH]);
            self.oblong(f, [0.0, f.long], [floor, capital], 0.0, wall);
            let inner = Wall::round(x, [0.0, PORCH])[side];
            self.oblong(inner, [0.0, inner.long], [floor, capital], 0.0, wall);
            // The square pillar at the edge of the opening.
            let u = if side == 1 { x[1] - 0.62 } else { x[0] + 0.62 };
            self.lump(
                front,
                [u - 0.55, u + 0.55],
                [floor, capital - 0.55],
                [0.0, 0.14],
                light,
            );
            self.lump(
                front,
                [u - 0.64, u + 0.64],
                [capital - 0.55, capital],
                [0.0, 0.24],
                light,
            );
            self.stop(f, [-0.5, capital]);
        }
        let back = Wall::new([OPEN[0], PORCH], [OPEN[1], PORCH]);
        let middle = back.long / 2.0;
        let door = Finish {
            leaf: Leaf::Wood,
            deep: 0.5,
            frame: 0.34,
            sill: false,
        };
        let glass = Finish {
            leaf: Leaf::Stained,
            deep: 0.4,
            frame: 0.34,
            sill: true,
        };
        let entry = [(Hole::new(middle, 1.25, [floor, 5.3]), door)];
        let light_above = [(Hole::new(middle, 1.55, [6.9, 7.9]).arched(1.55), glass)];
        self.pierced_wall(back, [0.0, back.long], [floor, 6.4], &entry, CHURCH_STONES);
        self.pierced_wall(
            back,
            [0.0, back.long],
            [6.4, capital],
            &light_above,
            CHURCH_STONES,
        );
        self.stop(back, [-0.5, capital]);
        self.cuboid(OPEN, [capital - 0.1, capital], [0.1, PORCH], light);
        let marble = self.dressed(Stone::Marble);
        self.cuboid(
            OPEN,
            [-1.2, floor - 0.1],
            [0.4, PORCH],
            self.dressed(Stone::Plinth),
        );
        self.cuboid(OPEN, [floor - 0.1, floor], [0.3, PORCH], marble);
        let steps = Wall::new([OPEN[0], 0.4], [OPEN[1], 0.4]);
        self.stoop(steps, [0.0, steps.long], floor, Stone::Marble);
        for x in [6.35, 9.75] {
            self.ionic([x, 0.95], 0.56, [floor, capital], light);
        }
        self.church_sides(WIDE, DEEP);
        // Foot, belts and the great cornice all round.
        let (x, z) = ([0.0, WIDE], [0.0, DEEP]);
        for (k, w) in Wall::round(x, z).into_iter().enumerate() {
            if k > 0 {
                self.oblong(
                    w,
                    [0.0, w.long],
                    [-1.2, floor],
                    0.12,
                    self.dressed(Stone::Plinth),
                );
            }
        }
        for x in [[-0.12, OPEN[0]], [OPEN[1], WIDE + 0.12]] {
            let w = Wall::new([x[0], -0.12], [x[1], -0.12]);
            self.oblong(
                w,
                [0.0, w.long],
                [-1.2, floor],
                0.0,
                self.dressed(Stone::Plinth),
            );
        }
        self.mouldings(
            x,
            z,
            &[
                ([capital, capital + 0.42], 0.10),
                ([capital + 0.42, capital + 0.56], 0.20),
                ([capital + 0.56, cornice - 0.72], 0.06),
                ([cornice - 0.72, cornice - 0.52], 0.24),
                ([cornice - 0.32, cornice - 0.12], 0.62),
                ([cornice - 0.12, cornice], 0.76),
            ],
            light,
        );
        for w in Wall::round(x, z) {
            // Little blocks under the cornice, as close as teeth.
            self.brackets(
                w,
                [0.1, w.long - 0.1],
                [cornice - 0.52, cornice - 0.32],
                0.34,
                0.42,
                light,
            );
        }
        self.church_pediment(front, light);
        self.engraved(
            front,
            "IN HONOREM SANCTI ALOISII",
            [WIDE / 2.0, capital + 0.84],
            0.62,
        );
        // The parapet that hides the roof, and the roof.
        self.mouldings(
            x,
            [2.6, DEEP],
            &[
                ([cornice, cornice + 0.95], -0.35),
                ([cornice + 0.95, cornice + 1.1], -0.22),
            ],
            light,
        );
        self.mansard(
            [0.8, WIDE - 0.8],
            [3.4, DEEP - 0.8],
            cornice + 0.7,
            2.0,
            7.0,
            Trim::Clay,
        );
        // The house of the priests along the right side.
        let house = ([WIDE, 18.6], [5.7, 63.0]);
        for (k, w) in Wall::round(house.0, house.1).into_iter().enumerate() {
            if k == 3 {
                continue;
            }
            let count = (w.long / 3.4).round().max(1.0) as usize;
            let at = bays([0.0, w.long], count);
            let plain = Finish::of(Leaf::Casement);
            let low = row(&at, |u| Hole::new(u, 0.45, [1.9, 3.5]), plain);
            let high = row(&at, |u| Hole::new(u, 0.45, [5.2, 6.8]), plain);
            self.pierced_wall(w, [0.0, w.long], [-1.2, 4.3], &low, CHURCH_STONES);
            self.pierced_wall(w, [0.0, w.long], [4.3, 7.8], &high, CHURCH_STONES);
            self.stop(w, [-0.5, 7.8]);
        }
        self.mouldings(house.0, house.1, &[([7.7, 8.0], 0.22)], light);
        // Iron with golden points, right at the sidewalk.
        let fence = Wall::new([-0.4, -1.5], [16.5, -1.5]);
        self.garden_fence(
            fence,
            &[(8.45, 1.7, true)],
            [Stone::Plinth, Stone::ChurchMoulding],
            Iron::Posts(1.45),
        );
    }

    /// Arched windows over square ones between flat pilasters, on the sides.
    fn church_sides(&mut self, wide: f64, deep: f64) {
        let light = self.dressed(Stone::ChurchMoulding);
        let [floor, capital, ..] = NAVE;
        const BAY: f64 = 5.2;
        let glass = Finish {
            leaf: Leaf::Stained,
            deep: 0.34,
            frame: 0.30,
            sill: true,
        };
        let low = Finish {
            leaf: Leaf::Casement,
            ..glass
        };
        for (k, w) in Wall::round([0.0, wide], [0.0, deep])
            .into_iter()
            .enumerate()
        {
            if k == 0 {
                continue;
            }
            let count = (w.long / BAY).round().max(1.0) as usize;
            let at = bays([0.0, w.long], count);
            let below = row(&at, |u| Hole::new(u, 0.72, [2.4, 4.9]), low);
            let above = row(&at, |u| Hole::new(u, 0.92, [6.9, 8.9]).arched(0.92), glass);
            self.pierced_wall(w, [0.0, w.long], [floor, 5.9], &below, CHURCH_STONES);
            self.pierced_wall(w, [0.0, w.long], [5.9, capital], &above, CHURCH_STONES);
            let step = w.long / count as f64;
            for n in 0..=count {
                let u = (step * n as f64).clamp(0.55, w.long - 0.55);
                self.lump(
                    w,
                    [u - 0.5, u + 0.5],
                    [floor, capital - 0.5],
                    [0.0, 0.16],
                    light,
                );
                self.lump(
                    w,
                    [u - 0.6, u + 0.6],
                    [capital - 0.5, capital],
                    [0.0, 0.26],
                    light,
                );
            }
            self.stop(w, [-0.5, capital]);
        }
    }

    /// A column whose capital curls to both sides.
    fn ionic(&mut self, c: P2, r: f64, y: P2, color: [u8; 4]) {
        let gold = self.dressed(Stone::Gilded);
        let (low, high) = (y[0], y[1]);
        let shaft = [
            [1.36 * r, low],
            [1.36 * r, low + 0.20],
            [1.22 * r, low + 0.30],
            [1.05 * r, low + 0.42],
            [r, low + 0.50],
            [0.99 * r, low + (high - low) * 0.35],
            [0.86 * r, high - 0.62],
        ];
        self.lathe(c, &shaft, if self.near { 18 } else { 7 }, color);
        let q = 1.45 * r;
        self.cuboid(
            [c[0] - q, c[0] + q],
            [low - 0.06, low + 0.12],
            [c[1] - q, c[1] + q],
            color,
        );
        self.cuboid(
            [c[0] - q, c[0] + q],
            [high - 0.16, high],
            [c[1] - q, c[1] + q],
            gold,
        );
        let v = 1.05 * r;
        self.cuboid(
            [c[0] - v, c[0] + v],
            [high - 0.62, high - 0.16],
            [c[1] - v, c[1] + v],
            gold,
        );
        if !self.near {
            return;
        }
        // The curls are rolls that lie from front to back.
        const SIDES: usize = 14;
        for way in [-1.0, 1.0] {
            let (x, h, roll) = (c[0] + way * 1.12 * r, high - 0.48, 0.30);
            let rim = |k: usize, r: f64, z: f64| {
                let (s, co) = (k as f64 * std::f64::consts::TAU / SIDES as f64).sin_cos();
                [x + r * co, h + r * s, z]
            };
            let z = [c[1] - 1.3 * r, c[1] + 1.3 * r];
            for k in 0..SIDES {
                let out = rim(k, 1.0, 0.0);
                let out = [out[0] - x, out[1] - h, 0.0];
                let side = [
                    rim(k, roll, z[0]),
                    rim(k + 1, roll, z[0]),
                    rim(k + 1, roll, z[1]),
                    rim(k, roll, z[1]),
                ];
                self.face(dc_world::Surface::Trim, &side, out, gold);
                for (z, look) in [(z[0], -1.0), (z[1], 1.0)] {
                    // A groove between the rim and the eye.
                    let lip = [
                        rim(k, roll, z),
                        rim(k + 1, roll, z),
                        rim(k + 1, roll * 0.66, z),
                        rim(k, roll * 0.66, z),
                    ];
                    self.face(dc_world::Surface::Trim, &lip, [0.0, 0.0, look], gold);
                    let inner = z - look * 0.05;
                    let eye = [
                        rim(k, roll * 0.66, inner),
                        rim(k + 1, roll * 0.66, inner),
                        [x, h, inner + look * 0.06],
                    ];
                    self.face(dc_world::Surface::Trim, &eye, [0.0, 0.0, look], gold);
                }
            }
        }
    }

    /// Letters on the stone over the columns, round a point of the wall.
    fn engraved(&mut self, w: Wall, text: &str, middle: P2, tall: f64) {
        if !self.near {
            return;
        }
        const GAP: f64 = 0.42;
        let color = self.dressed(Stone::Lead);
        let letters: Vec<_> = text.chars().map(glyph).collect();
        let whole: f64 = letters.iter().map(|l| l.0 + GAP).sum::<f64>() - GAP;
        let mut at = middle[0] - whole * tall / 2.0;
        for (wide, strokes) in letters {
            for s in strokes {
                let [a, b] = s.map(|v| [at + v[0] * tall, middle[1] + v[1] * tall]);
                let along = mul(unit(sub(b, a)), tall * 0.05);
                let n = right(along);
                let (a, b) = (sub(a, along), add(b, along));
                self.plate(
                    w,
                    &[sub(a, n), sub(b, n), add(b, n), add(a, n)],
                    0.075,
                    color,
                );
            }
            at += (wide + GAP) * tall;
        }
    }

    /// The gable over the porch, with a sun in it and the cross on top.
    fn church_pediment(&mut self, w: Wall, light: [u8; 4]) {
        let [_, _, foot, peak] = NAVE;
        let wall = self.dressed(Stone::ChurchCourses);
        let middle = w.long / 2.0;
        let ends = [[2.4, foot], [w.long - 2.4, foot]];
        self.plate(w, &[ends[0], ends[1], [middle, peak - 0.35]], 0.05, wall);
        for (a, way) in [(ends[0], -1.0), (ends[1], 1.0)] {
            // Two mouldings that lean, one over the other.
            for (thick, out) in [([0.0, 0.26], 0.34), ([0.26, 0.42], 0.62)] {
                let line = |t: f64| [[a[0] + way * 0.55, a[1] + t], [middle, peak - 0.35 + t]];
                let (l, h) = (line(thick[0]), line(thick[1]));
                self.plate(w, &[l[0], l[1], h[1], h[0]], out, light);
                for (edge, up) in [(l, -1.0), (h, 1.0)] {
                    let face = [
                        w.at(edge[0][0], edge[0][1], -2.4),
                        w.at(edge[1][0], edge[1][1], -2.4),
                        w.at(edge[1][0], edge[1][1], out),
                        w.at(edge[0][0], edge[0][1], out),
                    ];
                    self.face(dc_world::Surface::Trim, &face, [0.0, up, 0.0], light);
                }
            }
        }
        let sun = Hole::new(middle, 1.05, [foot + 0.55, foot + 2.5]);
        self.carving(w, sun, 0.12, Carving::Sun);
        // The attic behind it, with a step at each side.
        self.lump(
            w,
            [0.35, w.long - 0.35],
            [foot, foot + 1.5],
            [-2.4, -0.45],
            wall,
        );
        self.lump(
            w,
            [3.2, w.long - 3.2],
            [foot, foot + 2.6],
            [-2.3, -0.6],
            wall,
        );
        let y = peak + 0.05;
        self.lump(
            w,
            [middle - 0.75, middle + 0.75],
            [y - 0.6, y + 0.35],
            [-1.1, 0.1],
            light,
        );
        let post = [middle - 0.17, middle + 0.17];
        self.lump(w, post, [y + 0.35, y + 2.7], [-0.65, -0.33], light);
        self.back(w, post, [y + 0.35, y + 2.7], -0.65, light);
        let arms = [middle - 0.82, middle + 0.82];
        self.lump(w, arms, [y + 1.55, y + 1.88], [-0.65, -0.33], light);
        self.back(w, arms, [y + 1.55, y + 1.88], -0.65, light);
    }
}
