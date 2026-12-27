//! The hall beside the paddock: glass under one long white roof, bent like a
//! wing, with three courts that open it to the sky.

use super::kit::{Kit, P3, Part, Tone, look};
use super::survey::Drawn;
use crate::geo::{P2, Rect, add, dot, mul, right, sub, unit};
use crate::poly;

const EAVE_M: f64 = 9.4;
/// How much higher the middle of the roof is than its edges.
const BEND_M: f64 = 3.2;
const FASCIA_M: f64 = 1.1;
const FLOOR_M: f64 = 4.6;
const LETTER_M: f64 = 6.4;

/// Its long axis, from the middle.
struct Axes {
    middle: P2,
    way: P2,
    half: P2,
}

impl Axes {
    fn of(ring: &[P2]) -> Self {
        let n = ring.len() as f64;
        let mean = mul(ring.iter().fold([0.0; 2], |a, p| add(a, *p)), 1.0 / n);
        // The direction in which it reaches furthest.
        let reach = |way: P2| {
            let all = ring.iter().map(|p| dot(sub(*p, mean), way));
            let (lo, hi) = all.fold((f64::MAX, f64::MIN), |r, v| (r.0.min(v), r.1.max(v)));
            [lo, hi]
        };
        let mut way = [1.0, 0.0];
        let mut best = 0.0;
        for k in 0..180 {
            let a = f64::from(k).to_radians();
            let r = reach([a.cos(), a.sin()]);
            if r[1] - r[0] > best {
                best = r[1] - r[0];
                way = unit([a.cos(), a.sin()]);
            }
        }
        let (u, v) = (reach(way), reach(right(way)));
        let shift = add(
            mul(way, (u[0] + u[1]) / 2.0),
            mul(right(way), (v[0] + v[1]) / 2.0),
        );
        Self {
            middle: add(mean, shift),
            way,
            half: [(u[1] - u[0]) / 2.0, (v[1] - v[0]) / 2.0],
        }
    }

    fn local(&self, p: P2) -> P2 {
        let d = sub(p, self.middle);
        [dot(d, self.way), dot(d, right(self.way))]
    }

    fn global(&self, u: f64, v: f64) -> P2 {
        add(self.middle, add(mul(self.way, u), mul(right(self.way), v)))
    }
}

pub fn build(kit: &mut Kit, d: &Drawn) {
    let ring = &d.points;
    let axes = Axes::of(ring);
    let foot = ring.iter().map(|p| kit.ground(*p)).fold(f64::MAX, f64::min);
    let floor = ring.iter().map(|p| kit.ground(*p)).sum::<f64>() / ring.len() as f64;
    let over = |p: P2| {
        let across = axes.local(p)[1] / axes.half[1];
        floor + EAVE_M + BEND_M * (1.0 - across * across).max(0.0)
    };
    let inside: P3 = [axes.middle[0], floor + 4.0, axes.middle[1]];
    let glass = look(Part::Glazing, 0, Tone::Navy);
    let white = look(Part::Sheet, 0, Tone::White);
    let slab = look(Part::Concrete, 0, Tone::White);
    kit.far = true;
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let q = |a0: f64, b0: f64, b1: f64, a1: f64| {
            [
                [a[0], a0, a[1]],
                [b[0], b0, b[1]],
                [b[0], b1, b[1]],
                [a[0], a1, a[1]],
            ]
        };
        let (ta, tb) = (over(a), over(b));
        let first = floor + FLOOR_M;
        kit.panel(
            q(foot - 0.3, foot - 0.3, floor + 0.4, floor + 0.4),
            Some(inside),
            slab,
            [0.0; 2],
        );
        kit.panel(
            q(floor + 0.4, floor + 0.4, first - 0.4, first - 0.4),
            Some(inside),
            glass,
            [0.0; 2],
        );
        kit.panel(
            q(first - 0.4, first - 0.4, first + 0.2, first + 0.2),
            Some(inside),
            slab,
            [0.0; 2],
        );
        kit.panel(
            q(first + 0.2, first + 0.2, tb - FASCIA_M, ta - FASCIA_M),
            Some(inside),
            glass,
            [0.0; 2],
        );
        kit.panel(
            q(ta - FASCIA_M, tb - FASCIA_M, tb, ta),
            Some(inside),
            white,
            [0.0; 2],
        );
        kit.stop(q(foot - 0.3, foot - 0.3, floor + 3.5, floor + 3.5));
    }
    // The courts, and the roof around them.
    let courts: Vec<Vec<P2>> = [-0.55, 0.0, 0.55]
        .iter()
        .map(|at| {
            let u = at * axes.half[0];
            vec![
                axes.global(u - 8.0, -3.2),
                axes.global(u + 8.0, -3.2),
                axes.global(u + 8.0, 3.2),
                axes.global(u - 8.0, 3.2),
            ]
        })
        .collect();
    let holes = poly::union(&courts.iter().map(|c| poly::piece(c)).collect());
    let whole = vec![poly::piece(ring)];
    let bounds = Rect::around(ring);
    let mut lay = |shapes: &poly::Shapes, lift: f64, color: [u8; 4]| {
        crate::ground::drape(shapes, &bounds, 4.0, |t| {
            let points = t.map(|p| [p[0], over(p) + lift, p[1]]);
            let below = [points[0][0], points[0][1] - 9.0, points[0][2]];
            kit.face(&points, &t, Some(below), color);
        });
    };
    lay(&poly::subtract(&whole, &holes), 0.0, white);
    lay(&holes, -1.6, look(Part::Glazing, 0, Tone::Charcoal));
    // Its name, to be read from the air.
    let ink = look(Part::Paint, 0, Tone::Navy);
    for (text, v) in [("INTERLAGOS", 5.0), ("SÃO PAULO", -5.0 - LETTER_M)] {
        let pieces = super::letters::line(text);
        let wide = pieces.iter().flatten().fold(0.0f64, |m, p| m.max(p[0]));
        for piece in pieces {
            let points: Vec<P3> = piece
                .iter()
                .map(|p| {
                    let q =
                        axes.global((p[0] - wide / 2.0) * LETTER_M, v + (1.0 - p[1]) * LETTER_M);
                    [q[0], over(q) + 0.08, q[1]]
                })
                .collect();
            let below = [points[0][0], points[0][1] - 9.0, points[0][2]];
            kit.face(&points, &piece, Some(below), ink);
        }
    }
    kit.far = false;
}
