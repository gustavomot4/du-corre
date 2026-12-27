//! The mall and the blue tower beside its park, where the mansion of the Matarazzo
//! family stood: a curtain of glass that turns the corners, a box behind steel
//! louvres under a frame of white stone, and a canopy over the doors. Measured on
//! photos (docs/mapa.md).

use dc_world::Surface;

use super::masonry::{Stone, Wall};
use super::theatre::glyph;
use super::{Landmark, Model, P3};
use crate::buildings::{FRONT, Kind};
use crate::dressing::Trim;
use crate::geo::{P2, add, dist, dot, lerp, mul, sub, unit};
use crate::mesh::quad;

/// What the mall is called here.
const NAME: &str = "SHOPPING PAULICEIA";
/// `detail` of `Trim::Paint`, as in `modern.rs`.
const PAINT_WHITE: u8 = 7;
const PAINT_DARK: u8 = 8;

/// A bend from `a` to `b` pulled towards `c`.
fn bend(a: P2, c: P2, b: P2, pieces: usize) -> Vec<P2> {
    (0..=pieces)
        .map(|k| {
            let t = k as f64 / pieces as f64;
            lerp(lerp(a, c, t), lerp(c, b, t), t)
        })
        .collect()
}

impl Model<'_> {
    /// Glass that follows a line of points, seen with the first one on the left, its
    /// picture going on from one piece to the next.
    fn curtain(&mut self, line: &[P2], y: P2, look: u8) {
        const SHARP: f64 = 0.85;
        let color = [
            look,
            Kind::Landmark as u8 | FRONT,
            (y[1] * 2.0).round().clamp(0.0, 255.0) as u8,
            32,
        ];
        let out: Vec<P2> = line
            .windows(2)
            .map(|w| Wall::new(w[0], w[1]).out())
            .collect();
        // Shared by two pieces that meet in a bend, and not in a corner.
        let shared = |k: usize, other: Option<&P2>| match other {
            Some(o) if dot(out[k], *o) > SHARP => unit(add(out[k], *o)),
            _ => out[k],
        };
        let mut u = 0.0;
        for (k, w) in line.windows(2).enumerate() {
            let long = dist(w[0], w[1]);
            let ends = [
                shared(k, k.checked_sub(1).and_then(|p| out.get(p))),
                shared(k, out.get(k + 1)),
            ];
            let v = [
                (0, u, y[0]),
                (1, u + long, y[0]),
                (1, u + long, y[1]),
                (0, u, y[1]),
            ]
            .map(|(i, u, h)| {
                let (p, n) = (w[i], ends[i]);
                self.vertex([p[0], h, p[1]], [n[0], 0.0, n[1]], [u, h], color)
            });
            for t in quad(v) {
                self.block.draw(Surface::Facade, t);
            }
            u += long;
        }
    }

    /// A flat roof over any outline.
    fn roof_of(&mut self, line: &[P2], y: f64) {
        let color = self.trim(Trim::Concrete, 0);
        let points: Vec<P3> = line.iter().map(|p| [p[0], y, p[1]]).collect();
        self.face(Surface::Trim, &points, [0.0, 1.0, 0.0], color);
    }

    pub(super) fn blue_tower(&mut self, foot: f64) {
        const TOP: f64 = 80.0;
        /// Of the floors with clear glass, under the mirror.
        const MIRROR: f64 = 8.6;
        let [w, d] = self.f.size;
        let mut line = bend([0.0, 2.2], [w * 0.55, -1.6], [w - 4.0, 1.4], 6);
        line.extend(bend([w - 4.0, 1.4], [w, 2.2], [w, 6.5], 4).split_off(1));
        line.extend(bend([w, 6.5], [w + 0.4, d * 0.5], [w - 1.5, d - 4.0], 3).split_off(1));
        line.extend(bend([w - 1.5, d - 4.0], [w - 2.0, d], [w - 6.0, d], 4).split_off(1));
        line.extend([[0.4, d], [0.0, 2.2]]);
        self.curtain(&line, [MIRROR, TOP], Landmark::BlueTower as u8);
        self.curtain(&line, [foot, MIRROR], Landmark::GlassTower as u8);
        self.roof_of(&line[..line.len() - 1], TOP - 2.4);
        let louvres = self.trim(Trim::Slats, 0);
        self.cuboid(
            [w * 0.3, w * 0.7],
            [TOP - 2.4, TOP + 1.8],
            [8.0, d - 8.0],
            louvres,
        );

        // Two blocks of stone carry the canopy of the drive.
        let stone = self.dressed(Stone::WhitePlaster);
        for x in [w * 0.34, w - 6.0] {
            self.cuboid([x, x + 1.7], [foot, 6.5], [-3.6, 1.0], stone);
        }
        self.steel_canopy([w * 0.18, w + 2.0], [-6.0, 1.2], 6.5);
    }

    /// Beams of dark steel, close together, in a frame.
    fn steel_canopy(&mut self, x: P2, z: P2, y: f64) {
        let dark = self.trim(Trim::Paint, PAINT_DARK);
        for z in z {
            self.cuboid(x, [y, y + 0.42], [z - 0.08, z + 0.08], dark);
        }
        let count = if self.near {
            ((x[1] - x[0]) / 1.1).round()
        } else {
            2.0
        };
        for k in 0..=count as usize {
            let u = x[0] + (x[1] - x[0]) * k as f64 / count;
            self.cuboid([u - 0.05, u + 0.05], [y + 0.04, y + 0.36], z, dark);
        }
        let glass = self.trim(Trim::Glass, 0);
        self.cuboid(x, [y + 0.42, y + 0.45], z, glass);
    }

    pub(super) fn mall(&mut self, foot: f64) {
        const TOP: f64 = 28.9;
        const FRAME: f64 = 27.5;
        const BOX: f64 = 7.2;
        const CANOPY: f64 = 6.3;
        /// Of the glass that rises behind the box.
        const HIGH: f64 = 36.0;
        const REAR: f64 = 24.0;
        let [w, d] = self.f.size;
        let mirror = Landmark::BlueTower as u8;
        let stone = self.dressed(Stone::WhitePlaster);
        let pale = self.trim(Trim::Paint, PAINT_WHITE);
        let dark = self.trim(Trim::Paint, PAINT_DARK);

        // The glass between the tower and the box, and what stands behind it.
        let left = bend([32.8, 49.9], [33.4, 34.0], [35.5, 21.0], 3);
        let mut line = left;
        line.extend(bend([35.5, 21.0], [46.5, 13.5], [53.0, 2.8], 5).split_off(1));
        self.curtain(&line, [foot, HIGH], mirror);
        let high = [
            vec![[53.0, 2.8], [54.0, 6.0]],
            bend([54.0, 6.0], [70.0, 4.4], [w - 1.0, 9.0], 4),
            vec![[w - 1.0, 9.0], [w - 1.0, 46.0], [32.8, 49.9]],
        ]
        .concat();
        self.curtain(&high, [TOP - 0.4, HIGH], mirror);
        let mut lid = line.clone();
        lid.extend(high.into_iter().skip(1));
        self.roof_of(&lid, HIGH - 0.6);

        // The box: louvres in front of glass, in a frame of stone.
        let front = Wall::new([53.0, 2.8], [w - 2.2, 0.3]);
        let ends = [front.from, add(front.from, mul(front.way, front.long))];
        self.pane(ends, front.out(), [CANOPY, FRAME], mirror);
        self.pane(
            ends,
            front.out(),
            [foot, CANOPY],
            Landmark::GlassTower as u8,
        );
        let every = if self.near { 0.5 } else { 2.5 };
        let mut y = BOX;
        while y < FRAME - 0.1 {
            let slat = [y, y + every * 0.36];
            self.lump(
                front,
                [0.0, front.long],
                slat,
                [0.75, 0.95],
                self.dressed(Stone::Slat),
            );
            y += every;
        }
        if self.near {
            for k in 0..=6 {
                let u = front.long * f64::from(k) / 6.0;
                self.lump(front, [u - 0.05, u + 0.05], [BOX, FRAME], [0.0, 0.75], dark);
            }
        }
        self.lump(
            front,
            [-0.4, front.long + 2.6],
            [FRAME, TOP],
            [-3.0, 1.9],
            stone,
        );
        let pier = [front.long, front.long + 2.6];
        self.lump(front, pier, [foot, FRAME], [-2.0, 1.5], stone);
        self.roof_of(
            &[
                [53.0, 2.8],
                [w - 2.2, 0.3],
                [w, 0.0],
                [w, 12.0],
                [54.0, 12.0],
            ],
            TOP,
        );

        // The canopy over the doors, and the name on its edge.
        let out = 5.2;
        self.lump(
            front,
            [-3.0, front.long - 0.2],
            [CANOPY, CANOPY + 0.5],
            [0.0, out],
            dark,
        );
        self.capitals(front, 1.6, [CANOPY - 0.98, 0.86], out - 0.25, pale);

        // The sides and the back, plain, with the grilles of the machines.
        let grille = self.trim(Trim::Slats, 0);
        for (wall, top) in [
            (Wall::new([w, 0.0], [w, d - 3.0]), TOP),
            (Wall::new([w, d - 3.0], [1.3, d]), REAR),
            (Wall::new([1.3, d], [0.0, 51.2]), REAR),
            (Wall::new([0.0, 51.2], [32.8, 49.9]), REAR),
        ] {
            self.oblong(wall, [0.0, wall.long], [foot, top], 0.0, stone);
            let bays = (wall.long / 13.0).floor().max(1.0);
            for k in 0..bays as usize {
                let u = wall.long * (k as f64 + 0.5) / bays;
                self.oblong(
                    wall,
                    [u - 3.4, u + 3.4],
                    [top - 5.4, top - 2.4],
                    0.05,
                    grille,
                );
                self.oblong(wall, [u - 3.4, u + 3.4], [foot + 1.4, 3.4], 0.05, grille);
            }
        }
        self.roof_of(&[[0.0, 51.2], [w, 46.0], [w, d - 3.0], [1.3, d]], REAR);
        self.cuboid([14.0, 60.0], [REAR, REAR + 3.6], [62.0, 88.0], grille);

        // Tall pots on the pavement of the drive.
        if self.near {
            let leaf = self.trim(Trim::Hedge, 0);
            for k in 0..6 {
                let (x, z) = (37.0 + 2.6 * f64::from(k), 3.4 - 0.25 * f64::from(k));
                self.lathe([x, z], &[[0.34, 0.0], [0.48, 1.05]], 4, dark);
                self.lathe(
                    [x, z],
                    &[[0.4, 1.0], [0.75, 1.5], [0.35, 2.1], [0.03, 2.3]],
                    7,
                    leaf,
                );
            }
        }
    }

    /// Capitals of `NAME` that stand by themselves, from `u` on, their foot and size in
    /// `y`.
    fn capitals(&mut self, w: Wall, u: f64, [foot, tall]: P2, out: f64, color: [u8; 4]) {
        const THICK: f64 = 0.055;
        if !self.near {
            return;
        }
        let mut at = u;
        for c in NAME.chars() {
            let (wide, strokes) = glyph(c);
            for [a, b] in strokes {
                let [a, b] = [a, b].map(|p| [at + p[0] * tall, foot + p[1] * tall]);
                let d = mul(unit(sub(b, a)), THICK);
                let n = [-d[1], d[0]];
                let (a, b) = (sub(a, d), add(b, d));
                let shape = [sub(a, n), sub(b, n), add(b, n), add(a, n)];
                self.plate(w, &shape, out, color);
            }
            at += (wide + 0.26) * tall;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_capital_of_the_name_can_be_drawn() {
        for c in NAME.chars().filter(|c| *c != ' ') {
            assert!(!glyph(c).1.is_empty(), "{c}");
        }
    }

    #[test]
    fn a_bend_begins_and_ends_where_it_is_told() {
        let line = bend([0.0, 0.0], [1.0, 0.0], [1.0, 1.0], 4);
        assert_eq!((line[0], line[4]), ([0.0, 0.0], [1.0, 1.0]));
    }
}
