//! The stadium of Itaquera, 2014: a white roof as long as the pitch is wide lies over
//! two buildings, the western one all in milk glass, the eastern one with a screen of
//! glass louvres; to the south and to the north there is only the lower ring of seats
//! and one looks in from the square. No crest and no sponsor, and the screen shows a
//! drawing of ours (docs/itaquera.md).
//!
//! Beside it, the footbridge from the station with its red roof.
//!
//! In metres from the south-western corner: x to the east, z to the north, y up from
//! the square.

use dc_world::Surface;

use super::masonry::Wall;
use super::{Frame, Model, P3};
use crate::arena::{self, FIELD, PITCH, RIM};
use crate::dressing::Trim;
use crate::geo::{P2, dist, lerp};
use crate::mesh::quad;
use crate::terrain::Terrain;

/// `detail` of `Trim::Ashlar`, as in `arena_looks.gdshaderinc`.
const SEATS: u8 = 120;
const GRASS: u8 = 121;
const MILK_GLASS: u8 = 122;
const SCREEN: u8 = 123;
const PANELS: u8 = 124;
const ROOF: u8 = 125;
const CONCRETE: u8 = 126;
const DARK_GLASS: u8 = 127;
const SKYLIGHT: u8 = 128;
const STEEL: u8 = 129;
const RED_SHEET: u8 = 130;
const YELLOW: u8 = 131;
const RIBBON: u8 = 132;
/// A colour of `Trim::Lamp`.
const COLD_LAMP: u8 = 2;

/// Under side of the roof at its edges, how thick it is, and its rise in the middle.
const EAVES: f64 = 27.2;
const THICK: f64 = 3.9;
const ARCH: f64 = 3.0;
/// From west to east, with the southern and the northern edge at each end.
const ROOF_X: P2 = [26.5, 272.5];
const ROOF_Z: [P2; 2] = [[1.0, 33.0], [226.0, 194.0]];
/// The opening over the pitch.
const OPEN_X: P2 = [104.9, 194.6];
const OPEN_Z: P2 = [39.5, 188.4];

/// The western building, from end to end, and the eastern one.
const WEST_Z: P2 = [2.5, 223.6];
const EAST_Z: P2 = [31.1, 196.1];
/// The box of glass: how high it hangs.
const GLASS_Y: P2 = [4.2, 26.0];

/// Upper rows of a side: away from the middle of the pitch, and up.
const TIERS: [[P2; 2]; 2] = [[[59.4, 2.8], [69.8, 7.6]], [[65.6, 10.8], [91.6, 24.6]]];
/// Middle of the pitch, across.
const MIDDLE: f64 = 151.6;

fn rise(x: f64) -> f64 {
    let t = (x - f64::midpoint(ROOF_X[0], ROOF_X[1])) / ((ROOF_X[1] - ROOF_X[0]) / 2.0);
    ARCH * (1.0 - t * t)
}

fn edge(end: usize, x: f64) -> f64 {
    let t = (x - ROOF_X[0]) / (ROOF_X[1] - ROOF_X[0]);
    ROOF_Z[end][0] + (ROOF_Z[end][1] - ROOF_Z[end][0]) * t
}

impl Model<'_> {
    pub(super) fn stadium(&mut self, terrain: &Terrain) {
        self.f = Frame {
            corner: arena::CORNER,
            x: arena::EAST,
            z: arena::NORTH,
            size: [280.0, 228.0],
            y: terrain.height(arena::on_map([40.0, -8.0])) + crate::ground::KERB_M,
        };
        self.pitch();
        self.lower_ring();
        for way in [-1.0, 1.0] {
            self.side_stand(way);
        }
        self.west_building();
        self.east_building();
        self.great_roof();
        self.square_things(terrain);
    }

    /// A flat face of one of the finishes above, by its corners.
    fn plane(&mut self, finish: u8, points: &[P3], toward: P3) {
        let color = self.of(finish).stone();
        self.face(Surface::Trim, points, toward, color);
    }

    fn pitch(&mut self) {
        let ([a, b], [c, d]) = (FIELD.x, FIELD.z);
        let flat = [[a, PITCH, c], [b, PITCH, c], [b, PITCH, d], [a, PITCH, d]];
        self.plane(GRASS, &flat, [0.0, 1.0, 0.0]);
        if !self.near {
            return;
        }
        // Goals, their nets left out from afar.
        let white = self.of(STEEL).stone();
        let mid = 113.9;
        let y = |h: f64| PITCH + h;
        for (z, back) in [(61.1, -2.0), (166.7, 2.0)] {
            for s in [-3.66, 3.66] {
                self.bar(
                    [MIDDLE + s, y(0.0), z],
                    [MIDDLE + s, y(2.5), z],
                    0.06,
                    white,
                );
                self.bar(
                    [MIDDLE + s, y(2.44), z],
                    [MIDDLE + s, y(0.0), z + back],
                    0.03,
                    white,
                );
            }
            self.bar(
                [MIDDLE - 3.66, y(2.44), z],
                [MIDDLE + 3.66, y(2.44), z],
                0.06,
                white,
            );
        }
        // The benches, sunk between the first rows of the western side.
        for z in [mid - 22.0, mid + 10.0] {
            self.of(DARK_GLASS);
            let color = self.stone();
            self.cuboid([111.4, 113.2], [y(0.0), y(2.1)], [z, z + 12.0], color);
        }
    }

    /// Seats all round, from the wall by the pitch up to the square.
    fn lower_ring(&mut self) {
        let (low, high) = (FIELD.corners(), RIM.corners());
        let first = PITCH + 1.5;
        for k in 0..8 {
            let n = (k + 1) % 8;
            let ([a, b], [c, d]) = ([low[k], low[n]], [high[k], high[n]]);
            let slope = [
                [a[0], first, a[1]],
                [b[0], first, b[1]],
                [d[0], 0.1, d[1]],
                [c[0], 0.1, c[1]],
            ];
            self.plane(SEATS, &slope, [0.0, 1.0, 0.0]);
            let wall = [
                [a[0], PITCH, a[1]],
                [b[0], PITCH, b[1]],
                [b[0], first + 0.9, b[1]],
                [a[0], first + 0.9, a[1]],
            ];
            let inward = [MIDDLE - a[0] - b[0] + MIDDLE, 0.0, 227.8 - a[1] - b[1]];
            self.plane(PANELS, &wall, inward);
            // The rail over the last row: a low wall where one looks in.
            let w = Wall::new(c, d);
            let color = self.of(CONCRETE).stone();
            self.lump(w, [0.0, w.long], [-0.4, 1.15], [-0.12, 0.12], color);
            self.back(w, [0.0, w.long], [-0.4, 1.15], -0.12, color);
            self.stop(w, [-0.6, 2.2]);
        }
        if !self.near {
            return;
        }
        // Under the seats of the two ends: bars and lavatories, low and plain.
        for (z, count) in [([20.5, 25.5], 5), ([202.6, 207.0], 4)] {
            for k in 0..count {
                let x = 112.0 + 17.0 * f64::from(k);
                let color = self.of(PANELS).stone();
                self.cuboid([x, x + 9.5], [0.0, 3.1], z, color);
                let dark = self.of(DARK_GLASS).stone();
                let front = if z[0] < 100.0 {
                    z[0] - 0.03
                } else {
                    z[1] + 0.03
                };
                let glass = [
                    [x + 0.6, 1.0, front],
                    [x + 8.9, 1.0, front],
                    [x + 8.9, 2.5, front],
                    [x + 0.6, 2.5, front],
                ];
                let out = if z[0] < 100.0 { -1.0 } else { 1.0 };
                self.face(Surface::Trim, &glass, [0.0, 0.0, out], dark);
            }
        }
    }

    /// The upper rows of the west, -1, or of the east, the rooms between them and the
    /// walls that close their ends.
    fn side_stand(&mut self, way: f64) {
        let z = if way < 0.0 { [24.0, 203.0] } else { EAST_Z };
        let x = |off: f64| MIDDLE + way * off;
        for [a, b] in TIERS {
            let slope = [
                [x(a[0]), a[1], z[0]],
                [x(a[0]), a[1], z[1]],
                [x(b[0]), b[1], z[1]],
                [x(b[0]), b[1], z[0]],
            ];
            self.plane(SEATS, &slope, [0.0, 1.0, 0.0]);
            // The front of the slab, and its under side.
            let front = [
                [x(a[0]), a[1] - 1.1, z[0]],
                [x(a[0]), a[1] - 1.1, z[1]],
                [x(a[0]), a[1] + 0.9, z[1]],
                [x(a[0]), a[1] + 0.9, z[0]],
            ];
            self.plane(PANELS, &front, [-way, 0.0, 0.0]);
            let below = [
                [x(a[0]), a[1] - 1.1, z[0]],
                [x(a[0]), a[1] - 1.1, z[1]],
                [x(b[0]), b[1] - 1.6, z[1]],
                [x(b[0]), b[1] - 1.6, z[0]],
            ];
            self.plane(CONCRETE, &below, [0.0, -1.0, 0.0]);
        }
        // Rooms with a view between the two, and what stands behind the last row.
        for (off, y) in [(69.8, [7.6, 13.0]), (91.6, [24.6, 27.8])] {
            let glass = [
                [x(off), y[0], z[0]],
                [x(off), y[0], z[1]],
                [x(off), y[1], z[1]],
                [x(off), y[1], z[0]],
            ];
            self.plane(DARK_GLASS, &glass, [-way, 0.0, 0.0]);
        }
        let under = [
            [x(58.6), 0.0, z[0]],
            [x(58.6), 0.0, z[1]],
            [x(59.4), 2.8, z[1]],
            [x(59.4), 2.8, z[0]],
        ];
        self.plane(CONCRETE, &under, [-way, 0.0, 0.0]);
        // The ends: white sheets cut along the rows.
        let profile = [
            [58.6, 0.0],
            [59.4, 3.7],
            [66.0, 7.0],
            [65.6, 11.7],
            [91.6, 25.6],
            [91.6, 28.2],
            [104.0, 27.6],
            [104.0, 0.0],
        ];
        for (at, out) in [(z[0], -1.0), (z[1], 1.0)] {
            // Fans from its lowest inner corner would cross the notch: two pieces.
            let lower = [profile[0], profile[1], profile[2], [104.0, 7.0], profile[7]];
            let upper = [
                profile[2],
                profile[3],
                profile[4],
                profile[5],
                profile[6],
                [104.0, 7.0],
            ];
            for piece in [&lower[..], &upper[..]] {
                let points: Vec<P3> = piece.iter().map(|p| [x(p[0]), p[1], at]).collect();
                self.plane(PANELS, &points, [0.0, 0.0, out]);
            }
            self.stop(Wall::new([x(58.6), at], [x(104.0), at]), [-0.5, 5.0]);
        }
    }

    /// The front of milk glass, which leans over the square and ripples over the
    /// doors like a net that was hit.
    fn west_building(&mut self) {
        let ([z0, z1], [low, high]) = (WEST_Z, GLASS_Y);
        let (across, up) = if self.near { (44, 8) } else { (6, 1) };
        let ripple = |z: f64, y: f64| {
            let off = [(z - 113.8) / 34.0, (y - 9.0) / 6.0];
            let r = off[0] * off[0] + off[1] * off[1];
            let fade = ((y - low) / 2.0).clamp(0.0, 1.0);
            15.5 - 2.2 * (-r).exp() * fade * (0.55 + 0.45 * (off[0] * 5.0).cos())
        };
        let color = self.of(MILK_GLASS).stone();
        let at = |k: usize, j: usize| {
            let z = z1 + (z0 - z1) * k as f64 / f64::from(across);
            let y = low + (high - low) * j as f64 / f64::from(up);
            ([ripple(z, y), y, z], [z1 - z, y])
        };
        for k in 0..across as usize {
            for j in 0..up as usize {
                let corners = [at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j + 1)];
                let v = corners.map(|([x, y, z], uv)| {
                    // How the sheet turns there.
                    let slope = |d: P2| ripple(z + d[0], y + d[1]) - ripple(z - d[0], y - d[1]);
                    let n = [-1.0, slope([0.0, 0.5]), slope([0.5, 0.0])];
                    self.vertex([x, y, z], super::unit3(n), uv, color)
                });
                for t in quad(v) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
        // It hangs over the pavement, and the ground floor stands back.
        let soffit = [
            [13.0, low, z0],
            [22.5, low, z0],
            [22.5, low, z1],
            [13.0, low, z1],
        ];
        self.plane(PANELS, &soffit, [0.0, -1.0, 0.0]);
        let foot = [
            [22.5, 0.0, z0],
            [22.5, 0.0, z1],
            [22.5, low, z1],
            [22.5, low, z0],
        ];
        self.plane(DARK_GLASS, &foot, [-1.0, 0.0, 0.0]);
        self.stop(Wall::new([16.0, z1], [16.0, z0]), [-0.5, 5.0]);
        let lid = [
            [15.5, high, z0],
            [60.0, high, z0],
            [60.0, high, z1],
            [15.5, high, z1],
        ];
        self.plane(ROOF, &lid, [0.0, 1.0, 0.0]);
        for (z, out) in [(z0, -1.0), (z1, 1.0)] {
            // The glass goes round the corner; then a slanting wall of white sheets.
            let glass = [[15.5, low], [29.0, low], [23.5, high], [15.5, high]];
            let sheets = [
                [29.0, 0.0],
                [68.0, 0.0],
                [60.0, high + 1.6],
                [28.0, high + 1.6],
                [23.5, high],
                [29.0, low],
            ];
            for (finish, piece) in [(MILK_GLASS, &glass[..]), (PANELS, &sheets[..])] {
                let points: Vec<P3> = piece.iter().map(|p| [p[0], p[1], z]).collect();
                self.plane(finish, &points, [0.0, 0.0, out]);
            }
            self.stop(Wall::new([16.0, z], [68.0, z]), [-0.5, 5.0]);
        }
        // Between the ends of the building and those of the stand: low rooms of glass
        // under a terrace, and the wall over them.
        for z in [[z0, 24.0], [203.0, z1]] {
            let dark = self.of(DARK_GLASS).stone();
            self.cuboid([60.0, 90.0], [0.0, 10.4], z, dark);
            let color = self.of(PANELS).stone();
            self.cuboid([59.4, 90.6], [10.4, 11.4], [z[0] - 0.4, z[1] + 0.4], color);
            let wall = [
                [60.0, 11.4, z[0]],
                [60.0, 11.4, z[1]],
                [60.0, high + 1.6, z[1]],
                [60.0, high + 1.6, z[0]],
            ];
            self.plane(PANELS, &wall, [1.0, 0.0, 0.0]);
            for at in z {
                self.stop(Wall::new([60.0, at], [90.0, at]), [-0.5, 5.0]);
            }
            self.stop(Wall::new([90.0, z[0]], [90.0, z[1]]), [-0.5, 5.0]);
        }
        if !self.near {
            return;
        }
        // Round pillars below the glass, and the steps up to the doors.
        let color = self.of(CONCRETE).stone();
        for k in 0..=22 {
            let z = z0 + 1.2 + (z1 - z0 - 2.4) * f64::from(k) / 22.0;
            self.limb([18.2, -0.3, z], [18.2, low, z], [0.42, 0.42], 8, color);
        }
        for k in 0..4 {
            let (y, back) = (0.16 * f64::from(k + 1), 0.4 * f64::from(k));
            let color = self.of(CONCRETE).stone();
            self.cuboid(
                [1.0 + back, 22.4],
                [-0.3, y],
                [99.2 + back, 128.4 - back],
                color,
            );
        }
        // The canopy over them, one white sheet on slender posts.
        let color = self.of(PANELS).stone();
        self.cuboid([-1.0, 15.0], [3.7, 4.1], [101.0, 126.6], color);
        let steel = self.of(STEEL).stone();
        for z in [102.0, 113.8, 125.6] {
            self.bar([0.0, 0.0, z], [0.0, 3.7, z], 0.10, steel);
        }
    }

    /// The front of louvres leans out at its top; at night it is a screen.
    fn east_building(&mut self) {
        let [z0, z1] = EAST_Z;
        let (low, high) = (4.0, 26.0);
        let front = [
            [273.4, low, z0],
            [273.4, low, z1],
            [280.6, high, z1],
            [280.6, high, z0],
        ];
        let color = self.of(SCREEN).stone();
        self.shell(&front, [1.0, 0.0, 0.0], color);
        let foot = [
            [270.0, 0.0, z0],
            [270.0, 0.0, z1],
            [270.0, low, z1],
            [270.0, low, z0],
        ];
        self.plane(DARK_GLASS, &foot, [1.0, 0.0, 0.0]);
        for (x, y, up) in [([270.0, 273.4], low, -1.0), ([255.0, 280.6], high, 1.0)] {
            let flat = [[x[0], y, z0], [x[1], y, z0], [x[1], y, z1], [x[0], y, z1]];
            self.plane(PANELS, &flat, [0.0, up, 0.0]);
        }
        for (z, out) in [(z0, -1.0), (z1, 1.0)] {
            let sheets = [
                [255.0, 0.0],
                [270.0, 0.0],
                [270.0, low],
                [273.4, low],
                [280.6, high],
                [255.0, high + 1.6],
            ];
            // In two, because of the step over the pavement.
            let points: Vec<P3> = sheets[2..].iter().map(|p| [p[0], p[1], z]).collect();
            self.plane(PANELS, &points, [0.0, 0.0, out]);
            let below = [sheets[0], sheets[1], sheets[2], [255.0, high + 1.6]];
            let points: Vec<P3> = below.iter().map(|p| [p[0], p[1], z]).collect();
            self.plane(PANELS, &points, [0.0, 0.0, out]);
            self.stop(Wall::new([255.0, z], [272.0, z]), [-0.5, 5.0]);
        }
        self.stop(Wall::new([272.0, z0], [272.0, z1]), [-0.5, 5.0]);
        if !self.near {
            return;
        }
        let color = self.of(CONCRETE).stone();
        for k in 0..=16 {
            let z = z0 + 1.0 + (z1 - z0 - 2.0) * f64::from(k) / 16.0;
            self.bar([271.6, -0.3, z], [272.6, low, z], 0.34, color);
        }
    }

    fn great_roof(&mut self) {
        // Strips from west to east; over the pitch only their ends are left.
        let steps: &[f64] = if self.near {
            &[
                26.5, 45.0, 65.0, 85.0, 104.9, 127.0, 149.5, 172.0, 194.6, 214.0, 233.0, 253.0,
                272.5,
            ]
        } else {
            &[26.5, 65.0, 104.9, 149.5, 194.6, 233.0, 272.5]
        };
        for x in steps.windows(2) {
            let (x0, x1) = (x[0], x[1]);
            let open = x0 >= OPEN_X[0] - 0.1 && x1 <= OPEN_X[1] + 0.1;
            let pieces: Vec<[P2; 2]> = if open {
                vec![
                    [[edge(0, x0), edge(0, x1)], [OPEN_Z[0]; 2]],
                    [[OPEN_Z[1]; 2], [edge(1, x0), edge(1, x1)]],
                ]
            } else {
                vec![[[edge(0, x0), edge(0, x1)], [edge(1, x0), edge(1, x1)]]]
            };
            for [a, b] in pieces {
                for (over, up, finish) in [(THICK, 1.0, ROOF), (0.0, -1.0, PANELS)] {
                    let y = [x0, x1].map(|x| EAVES + rise(x) + over);
                    let sheet = [
                        [x0, y[0], a[0]],
                        [x1, y[1], a[1]],
                        [x1, y[1], b[1]],
                        [x0, y[0], b[0]],
                    ];
                    self.plane(finish, &sheet, [0.0, up, 0.0]);
                }
            }
            // The rim of both ends, and of the opening.
            let band = |z: P2| {
                let y = [x0, x1].map(|x| EAVES + rise(x));
                [
                    [x0, y[0] - 0.2, z[0]],
                    [x1, y[1] - 0.2, z[1]],
                    [x1, y[1] + THICK + 0.3, z[1]],
                    [x0, y[0] + THICK + 0.3, z[0]],
                ]
            };
            self.plane(PANELS, &band([edge(0, x0), edge(0, x1)]), [0.0, 0.0, -1.0]);
            self.plane(PANELS, &band([edge(1, x0), edge(1, x1)]), [0.0, 0.0, 1.0]);
            if open {
                self.plane(PANELS, &band([OPEN_Z[0]; 2]), [0.0, 0.0, 1.0]);
                self.plane(PANELS, &band([OPEN_Z[1]; 2]), [0.0, 0.0, -1.0]);
            }
        }
        for (x, z, out) in [
            (ROOF_X[0], [edge(0, ROOF_X[0]), edge(1, ROOF_X[0])], -1.0),
            (ROOF_X[1], [edge(0, ROOF_X[1]), edge(1, ROOF_X[1])], 1.0),
            (OPEN_X[0], OPEN_Z, 1.0),
            (OPEN_X[1], OPEN_Z, -1.0),
        ] {
            let y = EAVES + rise(x);
            let band = [
                [x, y - 0.2, z[0]],
                [x, y - 0.2, z[1]],
                [x, y + THICK + 0.3, z[1]],
                [x, y + THICK + 0.3, z[0]],
            ];
            self.plane(PANELS, &band, [out, 0.0, 0.0]);
        }
        // Along the pitch the roof ends in strips the sun comes through.
        for (x, way) in [(OPEN_X[0], 1.0), (OPEN_X[1], -1.0)] {
            let y = EAVES + rise(x) + 0.6;
            for up in [1.0, -1.0] {
                let strip = [
                    [x, y, OPEN_Z[0]],
                    [x + way * 9.0, y + 0.5, OPEN_Z[0]],
                    [x + way * 9.0, y + 0.5, OPEN_Z[1]],
                    [x, y, OPEN_Z[1]],
                ];
                self.plane(SKYLIGHT, &strip, [0.0, up, 0.0]);
            }
        }
        self.trusses();
    }

    /// Bellies of steel tubes under the four edges that span the pitch, and the struts
    /// the roof stands on over the two buildings.
    fn trusses(&mut self) {
        let steel = self.of(STEEL).stone();
        let count = if self.near { 18 } else { 4 };
        let (a, b) = (70.0, 232.0);
        type Line = fn(f64) -> f64;
        let lines: [Line; 4] = [
            |x| edge(0, x) + 1.2,
            |_| OPEN_Z[0] - 1.2,
            |_| OPEN_Z[1] + 1.2,
            |x| edge(1, x) - 1.2,
        ];
        for line in lines {
            let at = |k: usize| {
                let t = k as f64 / f64::from(count);
                let x = a + (b - a) * t;
                let sag = 5.6 * 4.0 * t * (1.0 - t);
                (x, EAVES + rise(x), sag)
            };
            for k in 0..count as usize {
                let ((x0, y0, s0), (x1, y1, s1)) = (at(k), at(k + 1));
                self.bar(
                    [x0, y0 - s0, line(x0)],
                    [x1, y1 - s1, line(x1)],
                    0.42,
                    steel,
                );
                if self.near {
                    self.bar([x1, y1 - s1, line(x1)], [x1, y1, line(x1)], 0.16, steel);
                    let up = k % 2 == 0;
                    let (p, q) = if up { (s0, 0.0) } else { (0.0, s1) };
                    self.bar([x0, y0 - p, line(x0)], [x1, y1 - q, line(x1)], 0.13, steel);
                }
            }
        }
        if !self.near {
            return;
        }
        for (x, z) in [([19.5, 31.0], WEST_Z), ([276.0, 265.0], EAST_Z)] {
            let n = ((z[1] - z[0]) / 9.0).round() as usize;
            for k in 0..=n {
                let z = z[0] + 1.0 + (z[1] - z[0] - 2.0) * k as f64 / n as f64;
                let top = EAVES + rise(x[1]);
                self.bar([x[0], 26.0, z], [x[1], top, z], 0.13, steel);
                self.bar([x[1], 26.0, z], [x[1], top, z], 0.16, steel);
            }
        }
    }

    /// Posts, the fence between the square and the seats, and the gates.
    fn square_things(&mut self, terrain: &Terrain) {
        let steel = self.of(STEEL).stone();
        let f = self.f;
        let ground = move |p: P2| terrain.height(f.plan(p[0], p[1])) - f.y + crate::ground::KERB_M;
        for [x, z] in arena::MASTS {
            let y = ground([x, z]);
            if !self.near {
                continue;
            }
            self.limb([x, y - 0.3, z], [x, y + 15.5, z], [0.17, 0.09], 6, steel);
            for (dx, dz) in [(1.5, 0.0), (-1.5, 0.0), (0.0, 1.5), (0.0, -1.5)] {
                self.bar([x, y + 15.3, z], [x + dx, y + 15.5, z + dz], 0.05, steel);
                let lamp = self.trim(Trim::Lamp, COLD_LAMP);
                let (a, b) = (x + dx, z + dz);
                self.cuboid(
                    [a - 0.32, a + 0.32],
                    [y + 15.4, y + 15.6],
                    [b - 0.32, b + 0.32],
                    lamp,
                );
            }
        }
        if !self.near {
            return;
        }
        // The two bows of fence round the ends of the ring.
        let south = [
            [69.8, 2.0],
            [71.2, -11.7],
            [77.9, -19.4],
            [96.9, -22.7],
            [136.8, -26.8],
            [175.2, -26.4],
            [213.1, -21.5],
            [251.0, 5.0],
            [251.5, 31.0],
        ];
        let north = [
            [258.5, 197.0],
            [258.5, 219.6],
            [248.3, 233.9],
            [225.9, 247.9],
            [179.0, 255.3],
            [117.3, 253.7],
            [77.9, 247.0],
            [71.2, 237.6],
            [71.0, 224.6],
        ];
        for bow in [south, north] {
            for ends in bow.windows(2) {
                let n = (dist(ends[0], ends[1]) / 12.0).ceil().max(1.0) as usize;
                for k in 0..n {
                    let p = [k, k + 1].map(|k| lerp(ends[0], ends[1], k as f64 / n as f64));
                    let w = Wall::new(p[0], p[1]);
                    self.spears(w, [0.0, w.long], [0.0, 2.4], 0.0);
                    self.bar(
                        [p[0][0], -0.2, p[0][1]],
                        [p[0][0], 2.5, p[0][1]],
                        0.05,
                        steel,
                    );
                    self.stop(w, [-0.3, 2.4]);
                }
            }
        }
        // Turnstiles under a white sheet at the middle of each bow.
        for (z, x) in [(-26.6, [140.0, 172.0]), (254.6, [140.0, 172.0])] {
            let white = self.of(PANELS).stone();
            self.cuboid(x, [3.2, 3.6], [z - 3.0, z + 3.0], white);
            for k in 0..9 {
                let x = x[0] + 0.6 + (x[1] - x[0] - 1.2) * f64::from(k) / 8.0;
                let body = self.of(STEEL).stone();
                self.cuboid([x - 0.2, x + 0.2], [0.0, 1.1], [z - 1.0, z + 1.0], body);
                self.bar([x, 1.0, z], [x, 3.2, z], 0.06, body);
            }
        }
        // Loudspeakers and floodlights hang along the opening.
        let lamp = self.trim(Trim::Lamp, COLD_LAMP);
        for k in 0..14 {
            let x = OPEN_X[0] + (OPEN_X[1] - OPEN_X[0]) * (f64::from(k) + 0.5) / 14.0;
            for z in [OPEN_Z[0] + 0.9, OPEN_Z[1] - 0.9] {
                let y = EAVES + rise(x) - 0.9;
                self.cuboid([x - 1.6, x + 1.6], [y, y + 0.6], [z - 0.3, z + 0.3], lamp);
            }
        }
    }

    /// The way from the station to the square, over the avenue: a beam of concrete
    /// with a ribbon of windows, yellow struts and a roof of red sheets.
    pub(super) fn red_footbridge(&mut self, terrain: &Terrain) {
        let long = arena::BRIDGE_M;
        self.f = Frame {
            corner: arena::BRIDGE,
            x: [-arena::OVER[1], arena::OVER[0]],
            z: arena::OVER,
            size: [13.6, long],
            y: 0.0,
        };
        let f = self.f;
        let ground = move |z: f64| terrain.height(f.plan(0.0, z)) + crate::ground::KERB_M;
        // Over the lorries of the avenue, and level with where it lands.
        let streets = [32.0, 38.0, 52.0, 61.0, 112.0, 116.0, 120.0].map(ground);
        let floor = streets
            .into_iter()
            .fold(f64::MIN, f64::max)
            .max(ground(long) - 6.8)
            + 7.0;
        self.f.y = floor;
        let (half, z) = (6.2, [-1.5, long]);
        let y = |h: f64| ground(h) - floor;
        for (finish, u, v) in [
            (CONCRETE, half, [-1.7, 1.1]),
            (RED_SHEET, half + 0.75, [3.1, 4.9]),
        ] {
            let color = self.of(finish).stone();
            self.cuboid([-u, u], v, z, color);
        }
        for side in [-1.0, 1.0] {
            let x = side * (half - 0.08);
            let band = [
                [x, 1.1, z[0]],
                [x, 1.1, z[1]],
                [x, 3.1, z[1]],
                [x, 3.1, z[0]],
            ];
            self.plane(RIBBON, &band, [side, 0.0, 0.0]);
        }
        for (at, out) in [(z[0], -1.0), (z[1], 1.0)] {
            let end = [
                [-6.1, 1.1, at],
                [6.1, 1.1, at],
                [6.1, 3.1, at],
                [-6.1, 3.1, at],
            ];
            self.plane(DARK_GLASS, &end, [0.0, 0.0, out]);
        }
        for at in [20.0, 45.0, 72.5, 93.8, 107.0, 129.0] {
            let low = y(at) - 1.0;
            if low > -2.5 {
                continue;
            }
            let color = self.of(CONCRETE).stone();
            self.cuboid([-1.7, 1.7], [low, -1.7], [at - 0.7, at + 0.7], color);
            for side in [-1.0, 1.0] {
                for (dx, dz) in [(5.6, 0.0), (4.4, 3.2), (4.4, -3.2)] {
                    let foot = (-4.4_f64).max(low + 1.0);
                    let struts = self.of(YELLOW).stone();
                    let a = [side * 1.5, foot, at];
                    self.bar(a, [side * dx, -1.7, at + dz], 0.17, struts);
                }
            }
            for w in Wall::round([-1.7, 1.7], [at - 0.7, at + 0.7]) {
                self.stop(w, [low, -1.7]);
            }
        }
        // The stairs up to the square, on the bank behind the avenue.
        let color = self.of(CONCRETE).stone();
        let land = y(long + 14.0);
        let steps = if self.near { 24 } else { 1 };
        for k in 0..steps {
            let t = f64::from(k) / f64::from(steps);
            let top = land * t;
            let z = [long + 14.0 * t, long + 14.0 * (t + 1.0 / f64::from(steps))];
            let low = y(z[1]).min(top) - 1.2;
            self.cuboid([-5.0, 5.0], [low, top.max(low + 0.2)], z, color);
        }
        // Two lifts in towers of glass.
        for (x, at) in [(9.0, 22.0), (9.0, 128.0)] {
            let low = y(at) - 0.6;
            if low > -2.0 {
                continue;
            }
            let glass = self.of(DARK_GLASS).stone();
            self.cuboid([x - 1.5, x + 1.5], [low, 4.2], [at - 1.5, at + 1.5], glass);
            let cap = self.of(PANELS).stone();
            self.cuboid([x - 1.8, x + 1.8], [4.2, 4.6], [at - 1.8, at + 1.8], cap);
            self.cuboid([6.2, x - 1.5], [-0.3, 3.1], [at - 1.1, at + 1.1], cap);
            for w in Wall::round([x - 1.5, x + 1.5], [at - 1.5, at + 1.5]) {
                self.stop(w, [low, 2.0]);
            }
        }
    }
}
