//! Pieces of the sambadrome in its own measures: `u` metres along the runway
//! from its western stands, `v` across it with the river to the right and `w` up.

use crate::autodrome::kit::{Kit, P3, Spot};
use crate::geo::P2;

/// Where things are and what they are made with.
pub struct Site<'k, 'a> {
    pub kit: &'k mut Kit<'a>,
    pub spot: Spot,
}

/// One side of the runway: 1 by the river, -1 by the avenue.
pub type Side = f64;

impl Site<'_, '_> {
    pub fn p(&self, [u, v, w]: P3) -> P3 {
        self.spot.p(u, v, w)
    }

    /// A flat piece with metres in UV, looking away from `from`.
    pub fn panel(&mut self, q: [P3; 4], from: P3, color: [u8; 4], start: P2) {
        let q = q.map(|p| self.p(p));
        let from = self.p(from);
        self.kit.panel(q, Some(from), color, start);
    }

    pub fn block(&mut self, u: P2, v: P2, w: P2, color: [u8; 4]) {
        let spot = self.spot;
        self.kit.block(&spot, u, v, w, color);
    }

    pub fn tube(&mut self, a: P3, b: P3, radius: f64, sides: usize, color: [u8; 4]) {
        let (a, b) = (self.p(a), self.p(b));
        self.kit.tube(a, b, radius, sides, color);
    }

    /// Only to be hit: upright, from `a` to `b` in plan.
    pub fn stop(&mut self, a: P2, b: P2, high: f64) {
        let q = [
            [a[0], a[1], -1.0],
            [b[0], b[1], -1.0],
            [b[0], b[1], high],
            [a[0], a[1], high],
        ];
        let q = q.map(|p| self.p(p));
        self.kit.stop(q);
    }

    /// A rib: the strip between two lines drawn on an upright plane across the
    /// runway, `u` thick.
    pub fn rib(&mut self, u: P2, inner: &[P2], outer: &[P2], color: [u8; 4]) {
        let at = |u: f64, p: P2| [u, p[0], p[1]];
        let half = (u[0] + u[1]) / 2.0;
        for (a, b) in inner.windows(2).zip(outer.windows(2)) {
            let heart = [0, 1].map(|k| (a[0][k] + a[1][k] + b[0][k] + b[1][k]) / 4.0);
            for side in u {
                let q = [
                    at(side, a[0]),
                    at(side, b[0]),
                    at(side, b[1]),
                    at(side, a[1]),
                ];
                self.panel(q, at(half, heart), color, [0.0, a[0][1].max(0.3)]);
            }
            for (edge, other) in [(a, b), (b, a)] {
                let q = [
                    at(u[0], edge[0]),
                    at(u[1], edge[0]),
                    at(u[1], edge[1]),
                    at(u[0], edge[1]),
                ];
                let middle = [0, 1].map(|k| (other[0][k] + other[1][k]) / 2.0);
                self.panel(q, at(half, middle), color, [0.0, edge[0][1].max(0.3)]);
            }
        }
    }

    /// The same along the runway: lines on an upright plane of `u` and `w`, `v`
    /// thick.
    pub fn flight(&mut self, v: P2, low: &[P2], high: &[P2], color: [u8; 4]) {
        let at = |v: f64, p: P2| [p[0], v, p[1]];
        let half = (v[0] + v[1]) / 2.0;
        for (a, b) in low.windows(2).zip(high.windows(2)) {
            let heart = [0, 1].map(|k| (a[0][k] + a[1][k] + b[0][k] + b[1][k]) / 4.0);
            for side in v {
                let q = [
                    at(side, a[0]),
                    at(side, a[1]),
                    at(side, b[1]),
                    at(side, b[0]),
                ];
                self.panel(q, at(half, heart), color, [0.0, a[0][1].max(0.3)]);
            }
            for (edge, other) in [(a, b), (b, a)] {
                let q = [
                    at(v[0], edge[0]),
                    at(v[0], edge[1]),
                    at(v[1], edge[1]),
                    at(v[1], edge[0]),
                ];
                let middle = [0, 1].map(|k| (other[0][k] + other[1][k]) / 2.0);
                self.panel(q, at(half, middle), color, [0.0, 0.6]);
            }
        }
    }
}
