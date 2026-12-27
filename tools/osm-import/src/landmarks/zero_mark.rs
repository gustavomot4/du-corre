//! The Marco Zero, in the middle of Praça da Sé: the point from which the roads of São
//! Paulo are measured. Six sides of marble on two steps of granite, with a map in
//! bronze on top.
//!
//! The letters stand out of dark panels, as on the real one. The emblems show the same
//! things as the real ones and are drawn anew.

use std::f64::consts::{PI, TAU};

use dc_world::Surface;

use super::theatre::glyph;
use super::{Model, P3};
use crate::geo::{P2, add, lerp, mul, right, sub, unit};
use crate::ground::KERB_M;
use crate::se_square::{ZERO, on_map};
use crate::terrain::Terrain;

const CUT: u8 = 9;
const TRAVERTINE: u8 = 18;
const SLATE: u8 = 19;
const BRASS: u8 = 20;

/// Lines from the left and the foot of the face they are cut in.
type Drawing = Vec<Vec<P2>>;

/// The faces, on from the north against the clock.
const NAMES: [([&str; 2], &str); 6] = [
    (["MINAS", "GERAIS"], "MINAS"),
    (["", "GOIAS"], "GOIAS"),
    (["MATO", "GROSSO"], "MATO GROSSO"),
    (["", "PARANA"], "PARANA"),
    (["", "SANTOS"], "SANTOS"),
    (["RIO DE", "JANEIRO"], "RIO"),
];
const STEPS_M: f64 = 0.28;
/// From the middle to the faces, how wide they are, and where they begin and end.
const FACE_M: f64 = 0.35;
const WIDE_M: f64 = 0.404;
const SHAFT_M: P2 = [STEPS_M + 0.37, STEPS_M + 1.07];
const TOP_M: f64 = STEPS_M + 1.145;

/// The streets on the bronze, from the middle: towards Santos and towards Rio, in cm.
const ROADS: [&[P2]; 8] = [
    &[
        [-17.8, 12.4],
        [-14.3, 9.9],
        [-10.0, 6.0],
        [-6.6, 2.2],
        [-1.9, 2.7],
        [0.0, 5.3],
        [3.9, 5.8],
        [5.0, 10.8],
        [1.8, 14.3],
        [1.8, 20.5],
    ],
    &[
        [-1.9, 2.7],
        [-5.0, -1.2],
        [-8.9, -2.2],
        [-12.4, -3.9],
        [-14.3, -6.2],
        [-18.5, -8.0],
    ],
    &[[-14.4, -9.3], [-14.4, -16.0]],
    &[
        [5.0, 5.8],
        [8.1, 10.8],
        [10.0, 12.0],
        [14.7, 8.9],
        [18.9, 9.3],
    ],
    &[[0.0, -1.2], [5.0, -5.8], [8.1, -10.4]],
    &[
        [5.8, -7.7],
        [4.6, -12.0],
        [10.8, -14.8],
        [12.4, -15.5],
        [14.7, -19.3],
    ],
    &[[5.4, -7.0], [8.5, -5.2]],
    // The river.
    &[
        [-19.0, 3.0],
        [-17.0, 4.3],
        [-15.1, 7.3],
        [-12.0, 12.0],
        [-12.4, 16.0],
    ],
];

/// A flat piece of the mark: its corner, what goes right and up on it, and out of it.
#[derive(Clone, Copy)]
struct Leaf {
    o: P3,
    u: P3,
    v: P3,
    n: P3,
}

impl Leaf {
    fn at(&self, q: P2, out: f64) -> P3 {
        [0, 1, 2].map(|i| self.o[i] + self.u[i] * q[0] + self.v[i] * q[1] + self.n[i] * out)
    }
}

/// Part of an oval round `c`, leaning by `lean`.
fn oval(c: P2, r: P2, lean: f64, turn: P2, steps: usize) -> Vec<P2> {
    (0..=steps)
        .map(|k| on_oval(c, r, lean, lerp1(turn, k as f64 / steps as f64)))
        .collect()
}

fn lerp1(a: P2, t: f64) -> f64 {
    a[0] + (a[1] - a[0]) * t
}

fn on_oval(c: P2, r: P2, lean: f64, a: f64) -> P2 {
    let (x, y) = (r[0] * a.cos(), r[1] * a.sin());
    let (sin, cos) = lean.sin_cos();
    [c[0] + x * cos - y * sin, c[1] + x * sin + y * cos]
}

/// What shines round an oval.
fn rays(c: P2, r: P2, lean: f64, turn: P2, n: usize) -> Drawing {
    (0..n)
        .map(|k| {
            let a = lerp1(turn, k as f64 / (n - 1) as f64);
            let far = if k % 2 == 0 { 0.045 } else { 0.03 };
            vec![
                on_oval(c, r, lean, a),
                on_oval(c, [r[0] + far, r[1] + far], lean, a),
            ]
        })
        .collect()
}

/// The lamp and the pick of a miner.
fn lamp() -> Drawing {
    let c = [0.2, 0.44];
    let mut d = rays(c, [0.088, 0.125], 0.0, [-0.5, 0.75], 8);
    d.extend(rays(c, [0.088, 0.125], 0.0, [PI - 0.95, PI + 0.55], 8));
    for by in [0.0, 0.014] {
        let (w, h) = (0.064 - by, 0.050);
        let mut rim = oval([0.2, 0.44 + h], [w, w], 0.0, [0.0, PI], 8);
        rim.extend(oval([0.2, 0.44 - h], [w, 0.045 - by], 0.0, [PI, TAU], 8));
        rim.push(rim[0]);
        d.push(rim);
    }
    for x in [0.175, 0.2, 0.225] {
        d.push(vec![[x, 0.365], [x, 0.475]]);
    }
    for y in [0.385, 0.415, 0.445, 0.475] {
        d.push(vec![[0.151, y], [0.249, y]]);
    }
    d.push(vec![
        [0.142, 0.365],
        [0.095, 0.285],
        [0.072, 0.298],
        [0.139, 0.41],
    ]);
    d.push(vec![
        [0.243, 0.545],
        [0.262, 0.578],
        [0.284, 0.565],
        [0.258, 0.52],
    ]);
    let mut head = oval([0.215, 0.49], [0.105, 0.135], -0.55, [0.55, 2.15], 8);
    head.extend(oval([0.215, 0.49], [0.105, 0.098], -0.55, [2.15, 0.55], 8));
    d.push(head);
    d
}

/// The pan of who washed gold, shining.
fn pan() -> Drawing {
    let (c, lean) = ([0.205, 0.41], 0.72);
    let mut d = rays(c, [0.158, 0.098], lean, [0.1, PI + 0.25], 17);
    d.push(oval(c, [0.145, 0.085], lean, [0.0, TAU], 20));
    d.push(oval([0.211, 0.405], [0.128, 0.066], lean, [0.0, TAU], 18));
    d.push(vec![
        [0.118, 0.345],
        [0.145, 0.352],
        [0.158, 0.372],
        [0.182, 0.366],
        [0.200, 0.384],
        [0.226, 0.372],
    ]);
    for [x, y] in [[0.15, 0.335], [0.175, 0.345], [0.2, 0.358]] {
        d.push(oval([x, y], [0.006, 0.006], 0.0, [0.0, TAU], 4));
    }
    d
}

/// The hat, the quilted coat and the horn of who went inland.
fn coat() -> Drawing {
    let mut d = vec![
        oval([0.19, 0.555], [0.125, 0.026], 0.12, [0.0, TAU], 16),
        oval([0.19, 0.565], [0.066, 0.078], 0.12, [0.1, PI - 0.1], 10),
        // The plume.
        vec![
            [0.255, 0.585],
            [0.285, 0.645],
            [0.335, 0.655],
            [0.352, 0.615],
            [0.325, 0.622],
            [0.300, 0.605],
            [0.262, 0.572],
        ],
        // The coat, with its collar and its skirts.
        vec![
            [0.135, 0.505],
            [0.095, 0.478],
            [0.062, 0.375],
            [0.092, 0.362],
            [0.122, 0.43],
            [0.112, 0.265],
            [0.2, 0.245],
            [0.278, 0.265],
            [0.262, 0.43],
            [0.262, 0.478],
            [0.225, 0.505],
            [0.18, 0.488],
            [0.135, 0.505],
        ],
        vec![[0.18, 0.488], [0.196, 0.248]],
        vec![[0.119, 0.345], [0.27, 0.345]],
        // The horn, on its strap.
        vec![[0.13, 0.5], [0.285, 0.375]],
        vec![
            [0.27, 0.395],
            [0.305, 0.375],
            [0.325, 0.325],
            [0.352, 0.312],
            [0.345, 0.262],
            [0.305, 0.272],
            [0.292, 0.33],
            [0.268, 0.36],
        ],
    ];
    for k in 0..4 {
        let y = 0.455 - 0.028 * f64::from(k);
        d.push(vec![[0.135, y - 0.02], [0.255, y + 0.02]]);
        d.push(vec![[0.135, y + 0.02], [0.255, y - 0.02]]);
    }
    d
}

/// The pine of the south, and a small one farther away.
fn pine() -> Drawing {
    let mut d = Vec::new();
    for (x, foot, tall) in [(0.178, 0.215, 1.0), (0.300, 0.235, 0.5)] {
        let at = |a: f64, h: f64| [x + a * tall, foot + h * tall];
        d.push(vec![at(-0.013, 0.0), at(-0.008, 0.40)]);
        d.push(vec![at(0.013, 0.0), at(0.008, 0.40)]);
        for (h, wide) in [(0.27, 0.085), (0.32, 0.125), (0.36, 0.14)] {
            for side in [-1.0, 1.0] {
                d.push(vec![
                    at(side * 0.01, h - 0.05),
                    at(side * wide * 0.6, h - 0.025),
                    at(side * wide, h + 0.03),
                ]);
                let tuft = at(side * wide, h + 0.034);
                d.push(oval(tuft, [0.026 * tall, 0.015 * tall], 0.0, [0.0, PI], 5));
            }
        }
        d.push(oval(
            at(0.0, 0.405),
            [0.06 * tall, 0.03 * tall],
            0.0,
            [0.0, PI],
            7,
        ));
    }
    d.push(vec![
        [0.03, 0.215],
        [0.15, 0.222],
        [0.27, 0.212],
        [0.372, 0.235],
    ]);
    d
}

/// A steamer that comes in to the port.
fn steamer() -> Drawing {
    let mut d = vec![
        vec![
            [0.045, 0.375],
            [0.085, 0.285],
            [0.315, 0.285],
            [0.362, 0.392],
            [0.285, 0.375],
            [0.045, 0.375],
        ],
        vec![[0.068, 0.325], [0.332, 0.325]],
        vec![[0.115, 0.375], [0.115, 0.42], [0.275, 0.42], [0.275, 0.375]],
        vec![[0.145, 0.42], [0.145, 0.455], [0.245, 0.455], [0.245, 0.42]],
        vec![[0.082, 0.375], [0.082, 0.575]],
        vec![[0.308, 0.380], [0.308, 0.575]],
        vec![[0.082, 0.575], [0.168, 0.455]],
        vec![[0.308, 0.575], [0.226, 0.455]],
        // Its smoke.
        vec![
            [0.182, 0.545],
            [0.165, 0.585],
            [0.125, 0.600],
            [0.112, 0.64],
            [0.052, 0.65],
        ],
        vec![
            [0.212, 0.545],
            [0.202, 0.605],
            [0.158, 0.622],
            [0.142, 0.665],
            [0.082, 0.678],
        ],
    ];
    for x in [0.172, 0.202] {
        d.push(vec![
            [x, 0.455],
            [x, 0.54],
            [x + 0.02, 0.54],
            [x + 0.02, 0.455],
        ]);
    }
    for k in 0..5 {
        let x = 0.13 + 0.033 * f64::from(k);
        d.push(oval([x, 0.398], [0.007, 0.007], 0.0, [0.0, TAU], 6));
    }
    d.extend(sea(0.255));
    d.extend(sea(0.225));
    d
}

/// Waves right across.
fn sea(y: f64) -> Drawing {
    vec![
        (0..=16)
            .map(|k| {
                let up = if k % 2 == 0 { 0.0 } else { 0.012 };
                [0.035 + 0.0205 * f64::from(k), y + up]
            })
            .collect(),
    ]
}

/// The sugar loaf over the bay, under the leaves of a banana tree.
fn sugar_loaf() -> Drawing {
    let mut d = vec![
        vec![
            [0.035, 0.255],
            [0.062, 0.36],
            [0.092, 0.435],
            [0.132, 0.472],
            [0.170, 0.462],
            [0.202, 0.405],
            [0.232, 0.325],
            [0.262, 0.262],
        ],
        vec![
            [0.140, 0.470],
            [0.152, 0.395],
            [0.142, 0.325],
            [0.168, 0.262],
        ],
        vec![
            [0.216, 0.365],
            [0.255, 0.372],
            [0.292, 0.352],
            [0.335, 0.302],
            [0.368, 0.290],
        ],
    ];
    for (tip, bend) in [
        ([0.075, 0.545], 0.045),
        ([0.155, 0.665], 0.030),
        ([0.262, 0.672], -0.028),
    ] {
        let foot = [0.365, 0.455];
        let long = sub(tip, foot);
        let side = mul(right(unit(long)), 1.0);
        let spine = |t: f64| add(lerp(foot, tip, t), mul(side, -bend * (t * PI).sin()));
        d.push((0..=8).map(|k| spine(f64::from(k) / 8.0)).collect());
        for hand in [-1.0, 1.0] {
            d.push(
                (0..=8)
                    .map(|k| {
                        let t = f64::from(k) / 8.0;
                        let half = 0.034 * (t.powf(0.8) * PI).sin();
                        add(spine(t), mul(side, hand * half))
                    })
                    .collect(),
            );
            for k in 1..5 {
                let t = 0.18 + 0.15 * f64::from(k);
                d.push(vec![
                    spine(t),
                    add(spine(t + 0.07), mul(side, hand * 0.022)),
                ]);
            }
        }
    }
    d.extend(sea(0.235));
    d
}

impl Model<'_> {
    /// Six sides round the origin, through `rows` of how far out and how high, with
    /// the last one closed.
    fn six(&mut self, rows: &[P2], finish: u8) {
        self.of(finish);
        let color = self.stone();
        let grown = 1.0 / (std::f64::consts::PI / 6.0).cos();
        let corner = |[r, y]: P2, k: usize| {
            let (sin, cos) = (std::f64::consts::PI / 3.0 * (k as f64 - 0.5)).sin_cos();
            [-sin * r * grown, y, cos * r * grown]
        };
        for w in rows.windows(2) {
            for k in 0..6 {
                let (sin, cos) = (std::f64::consts::PI / 3.0 * k as f64).sin_cos();
                let face = [
                    corner(w[0], k),
                    corner(w[0], k + 1),
                    corner(w[1], k + 1),
                    corner(w[1], k),
                ];
                let up = if (w[0][0] - w[1][0]).abs() > 0.4 * (w[1][1] - w[0][1]) {
                    1.0
                } else {
                    0.0
                };
                self.face(Surface::Trim, &face, [-sin, up, cos], color);
            }
        }
        let lid = rows[rows.len() - 1];
        for k in [0, 3] {
            let half = [0, 1, 2, 3].map(|j| corner(lid, k + j));
            self.face(Surface::Trim, &half, [0.0, 1.0, 0.0], color);
        }
    }

    /// A line cut in the stone.
    fn cut(&mut self, leaf: Leaf, line: &[P2], half: f64, out: f64) {
        let color = self.stone();
        for w in line.windows(2) {
            let d = mul(unit(sub(w[1], w[0])), half);
            let n = right(d);
            let (a, b) = (sub(w[0], mul(d, 0.6)), add(w[1], mul(d, 0.6)));
            let v = [sub(a, n), sub(b, n), add(b, n), add(a, n)].map(|q| leaf.at(q, out));
            self.face(Surface::Trim, &v, leaf.n, color);
        }
    }

    /// Fat letters that stand out of a dark panel, from `u[0]` to `u[1]`.
    fn relief(&mut self, leaf: Leaf, text: &str, u: P2, y: P2, finish: u8) {
        const GAP: f64 = 0.42;
        let tall = y[1] - y[0];
        let fat = tall * 0.105;
        self.of(CUT);
        let dark = self.stone();
        let panel = [[u[0], y[0]], [u[1], y[0]], [u[1], y[1]], [u[0], y[1]]];
        self.face(
            Surface::Trim,
            &panel.map(|q| leaf.at(q, 0.0015)),
            leaf.n,
            dark,
        );
        let whole = text.chars().map(|c| glyph(c).0 + GAP).sum::<f64>() - GAP;
        let edge = fat + tall * 0.05;
        let wide = (u[1] - u[0] - 2.0 * edge) / whole;
        let mut at = u[0] + edge;
        self.of(finish);
        for c in text.chars() {
            let (long, strokes) = glyph(c);
            for s in strokes {
                let line = s.map(|q| [at + q[0] * wide, y[0] + fat + q[1] * (tall - 2.0 * fat)]);
                self.cut(leaf, &line, fat, 0.003);
            }
            at += (long + GAP) * wide;
        }
    }

    /// The zero mark itself.
    pub(super) fn zero_mark(&mut self, terrain: &Terrain) {
        if !self.near {
            return;
        }
        let at = on_map(ZERO);
        // North is ahead.
        self.f = super::Frame {
            corner: at,
            x: [1.0, 0.0],
            z: [0.0, -1.0],
            size: [1.0, 1.0],
            y: terrain.height(at) + KERB_M,
        };
        let s = STEPS_M;
        self.six(&[[1.30, -0.15], [1.30, 0.13], [1.29, 0.14]], SLATE);
        self.six(&[[0.85, 0.14], [0.85, s - 0.01], [0.84, s]], SLATE);
        self.six(
            &[
                [0.43, s],
                [0.43, s + 0.30],
                [0.405, s + 0.325],
                [0.405, s + 0.345],
                [0.375, s + 0.37],
                [FACE_M, s + 0.375],
            ],
            TRAVERTINE,
        );
        self.six(
            &[
                [FACE_M, SHAFT_M[0]],
                [FACE_M, SHAFT_M[1]],
                [0.33, SHAFT_M[1] + 0.012],
                [0.33, SHAFT_M[1] + 0.034],
                [0.315, SHAFT_M[1] + 0.045],
            ],
            TRAVERTINE,
        );
        self.six(
            &[
                [0.302, SHAFT_M[1] + 0.045],
                [0.302, TOP_M - 0.004],
                [0.298, TOP_M],
            ],
            BRASS,
        );
        let emblems = [lamp(), pan(), coat(), pine(), steamer(), sugar_loaf()];
        let toward = |k: usize| {
            let (sin, cos) = (PI / 3.0 * k as f64).sin_cos();
            [-sin, cos]
        };
        for (k, (names, short)) in NAMES.into_iter().enumerate() {
            let n = toward(k);
            let u = [-n[1], n[0]];
            let o = sub(mul(n, FACE_M), mul(u, WIDE_M / 2.0));
            let face = Leaf {
                o: [o[0], SHAFT_M[0], o[1]],
                u: [u[0], 0.0, u[1]],
                v: [0.0, 1.0, 0.0],
                n: [n[0], 0.0, n[1]],
            };
            self.of(CUT);
            for line in &emblems[k] {
                self.cut(face, line, 0.0027, 0.0015);
            }
            for (name, y) in names.into_iter().zip([0.122, 0.035]) {
                if !name.is_empty() {
                    let half = 0.165_f64.min(0.029 * name.len() as f64 + 0.005);
                    let across = [WIDE_M / 2.0 - half, WIDE_M / 2.0 + half];
                    self.relief(face, name, across, [y, y + 0.074], TRAVERTINE);
                }
            }
            // The same names on the rim of the bronze, to be read from their side.
            let o = mul(n, 0.294);
            let rim = Leaf {
                o: [o[0], TOP_M, o[1]],
                u: [u[0], 0.0, u[1]],
                v: [-n[0], 0.0, -n[1]],
                n: [0.0, 1.0, 0.0],
            };
            let half = 0.0105 * short.len() as f64 + 0.004;
            self.relief(rim, short, [-half, half], [0.003, 0.033], BRASS);
            self.of(CUT);
            self.cut(rim, &[[-0.148, 0.037], [0.148, 0.037]], 0.0011, 0.0015);
        }
        let (rio, santos) = (toward(5), toward(4));
        let across = unit(sub(santos, mul(rio, 0.5)));
        let map = Leaf {
            o: [0.0, TOP_M, 0.0],
            u: [across[0], 0.0, across[1]],
            v: [rio[0], 0.0, rio[1]],
            n: [0.0, 1.0, 0.0],
        };
        self.of(CUT);
        for (k, road) in ROADS.into_iter().enumerate() {
            let line: Vec<P2> = road.iter().map(|q| mul(*q, 0.01)).collect();
            let half = if k == ROADS.len() - 1 { 0.0008 } else { 0.0022 };
            self.cut(map, &line, half, 0.0015);
        }
        for [a, b] in [
            [[-0.4, 0.4], [0.4, 0.4]],
            [[0.4, 0.4], [0.4, -0.4]],
            [[0.4, -0.4], [-0.4, -0.4]],
            [[-0.4, -0.4], [-0.4, 0.4]],
        ] {
            self.stands(a, b, [-0.2, TOP_M]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_emblems_stay_on_their_faces_and_off_the_names() {
        let drawings = [lamp(), pan(), coat(), pine(), steamer(), sugar_loaf()];
        for (d, (_, name)) in drawings.into_iter().zip(NAMES) {
            let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
            for q in d.into_iter().flatten() {
                low = [0, 1].map(|i| low[i].min(q[i]));
                high = [0, 1].map(|i| high[i].max(q[i]));
            }
            assert!(
                low[0] > 0.01 && high[0] < WIDE_M - 0.01,
                "{name} {low:?} {high:?}"
            );
            assert!(low[1] > 0.2 && high[1] < 0.70, "{name} {low:?} {high:?}");
        }
    }

    #[test]
    fn every_letter_of_the_mark_is_drawn() {
        for (names, short) in NAMES {
            for c in names.concat().chars().chain(short.chars()) {
                assert!(c == ' ' || !glyph(c).1.is_empty(), "{c}");
            }
        }
    }
}
