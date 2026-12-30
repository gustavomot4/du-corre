//! The square clock on the corner of the Edifício João Brícola, long that of a
//! department store: a white dial in a frame of iron over the canopy, lit at night.
//! From photographs that were only looked at (docs/mapa.md).

use super::walls::Place;
use super::{Frame, Model};
use crate::buildings::Body;
use crate::geo::{P2, add, lerp, mul, right, sub, unit};

/// The cut corner between Rua Xavier de Toledo and Praça Ramos de Azevedo.
const CUT: [P2; 2] = [[1721.3, -1700.0], [1720.9, -1704.9]];
/// Half of its width, and its foot and its top above the street.
const HALF: f64 = 2.08;
const TALL: P2 = [8.35, 11.15];
/// `detail` of the enamel and of the dark iron, in `bento_looks.gdshaderinc`.
const ENAMEL: u8 = 109;
const IRON: u8 = 110;

/// The strokes of a digit, in a box as wide as 1 and as tall as 1.5.
fn digit(c: char) -> &'static [P2] {
    match c {
        '0' => &[
            [0.5, 0.0],
            [0.1, 0.4],
            [0.1, 1.1],
            [0.5, 1.5],
            [0.9, 1.1],
            [0.9, 0.4],
            [0.5, 0.0],
        ],
        '1' => &[[0.2, 1.2], [0.55, 1.5], [0.55, 0.0]],
        '2' => &[
            [0.1, 1.15],
            [0.4, 1.5],
            [0.8, 1.35],
            [0.85, 0.95],
            [0.1, 0.0],
            [0.95, 0.0],
        ],
        '3' => &[
            [0.1, 1.3],
            [0.5, 1.5],
            [0.85, 1.2],
            [0.45, 0.8],
            [0.9, 0.45],
            [0.5, 0.0],
            [0.1, 0.2],
        ],
        '4' => &[[0.75, 0.0], [0.75, 1.5], [0.05, 0.45], [1.0, 0.45]],
        '5' => &[
            [0.9, 1.5],
            [0.2, 1.5],
            [0.15, 0.85],
            [0.6, 0.95],
            [0.9, 0.5],
            [0.55, 0.0],
            [0.1, 0.15],
        ],
        '6' => &[
            [0.8, 1.45],
            [0.25, 0.95],
            [0.1, 0.4],
            [0.5, 0.0],
            [0.9, 0.4],
            [0.55, 0.85],
            [0.15, 0.55],
        ],
        '7' => &[[0.05, 1.5], [0.95, 1.5], [0.35, 0.0]],
        '8' => &[
            [0.5, 0.8],
            [0.15, 1.15],
            [0.5, 1.5],
            [0.85, 1.15],
            [0.5, 0.8],
            [0.08, 0.4],
            [0.5, 0.0],
            [0.92, 0.4],
            [0.5, 0.8],
        ],
        _ => &[
            [0.2, 0.05],
            [0.75, 0.55],
            [0.9, 1.1],
            [0.5, 1.5],
            [0.1, 1.1],
            [0.45, 0.65],
            [0.85, 0.95],
        ],
    }
}

/// `line` with its corners cut off, twice, where the digit is round.
fn rounded(c: char) -> Vec<P2> {
    let mut line = digit(c).to_vec();
    if !"03689".contains(c) {
        return line;
    }
    for _ in 0..2 {
        let mut soft = vec![line[0]];
        for w in line.windows(2) {
            soft.extend([lerp(w[0], w[1], 0.25), lerp(w[0], w[1], 0.75)]);
        }
        soft.extend(line.last());
        line = soft;
    }
    line
}

/// Where a ray from the middle leaves the dial, `k` in minutes: a point of a box
/// `half` wide and `tall` to each side.
fn on_the_rim(k: f64, [half, tall]: P2) -> P2 {
    let (s, c) = (std::f64::consts::TAU * k / 60.0).sin_cos();
    let reach = (half / s.abs().max(1e-9)).min(tall / c.abs().max(1e-9));
    [s * reach, c * reach]
}

impl Model<'_> {
    pub(super) fn bricola_clock(&mut self, body: &Body) {
        let [a, b] = CUT;
        let along = unit(sub(b, a));
        // Seen from the square, left to right goes against the plan.
        let into = [-1.0, 1.0]
            .map(|k| mul(right(along), k))
            .into_iter()
            .min_by(|p, q| p[0].total_cmp(&q[0]))
            .unwrap_or(along);
        self.f = Frame {
            corner: lerp(a, b, 0.5),
            x: right(into),
            z: into,
            size: [1.0, 1.0],
            y: body.street,
        };
        let (p, _) = Place::between([0.0, 0.0], [1.0, 0.0]);
        let m = f64::midpoint(TALL[0], TALL[1]);
        let up = (TALL[1] - TALL[0]) / 2.0;
        self.of(IRON);
        self.block_on(p, [-HALF, HALF], TALL, [-0.4, 0.42]);
        self.of(ENAMEL);
        self.sheet(
            p,
            [0.07 - HALF, HALF - 0.07],
            [TALL[0] + 0.07, TALL[1] - 0.07],
            0.43,
        );
        if !self.near {
            return;
        }
        self.of(IRON);
        let face = p.moved(0.0, 0.44);
        let stroke = |m: &mut Self, a: P2, b: P2, half: f64| {
            let d = mul(unit(sub(b, a)), half);
            let n = right(d);
            let (a, b) = (sub(a, mul(d, 0.8)), add(b, mul(d, 0.8)));
            m.slabs(face, &[sub(a, n), sub(b, n), add(b, n), add(a, n)], 0.0);
        };
        for hour in 1..=12 {
            let text = hour.to_string();
            let mut c = on_the_rim(f64::from(hour) * 5.0, [HALF - 0.38, up - 0.36]);
            if matches!(hour, 1 | 5 | 7 | 11) {
                // Farther from the one in the middle than the ray would put them.
                c[0] = 0.82 * c[0].signum();
            }
            const SIZE: f64 = 0.315;
            let wide = SIZE * 1.12;
            let left = c[0] - wide * text.len() as f64 / 2.0;
            for (k, sign) in text.chars().enumerate() {
                let at = |q: P2| {
                    [
                        left + wide * k as f64 + SIZE * (0.06 + 0.88 * q[0]),
                        m + c[1] + SIZE * (q[1] - 0.75),
                    ]
                };
                for w in rounded(sign).windows(2) {
                    stroke(self, at(w[0]), at(w[1]), 0.045);
                }
            }
        }
        for minute in 0..60 {
            let long = if minute % 5 == 0 { 0.16 } else { 0.10 };
            let rim = on_the_rim(f64::from(minute), [HALF - 0.74, up - 0.68]);
            let (s, c) = (std::f64::consts::TAU * f64::from(minute) / 60.0).sin_cos();
            let end = [rim[0] - s * long, rim[1] - c * long];
            let half = if minute % 5 == 0 { 0.024 } else { 0.012 };
            stroke(self, [rim[0], m + rim[1]], [end[0], m + end[1]], half);
        }
        let iron = self.stone();
        for (turn, long, thick) in [(11.33 / 12.0, 0.50, 0.055), (0.333, 0.86, 0.04)] {
            let (s, c) = (std::f64::consts::TAU * turn).sin_cos();
            let at = |r: f64| face.at(r * s, m + r * c, 0.05);
            self.limb(at(-0.2), at(long), [thick, thick * 0.5], 5, iron);
        }
        self.ring(face, [0.0, m], [0.01, 0.06], [0.0, 0.08]);
    }
}
