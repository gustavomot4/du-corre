//! Smooth height fields on a regular grid, found by least squares.
//!
//! The ground, the clean elevation model and the bridge decks are all the same
//! problem: stay close to some known heights, bend as little as possible, and
//! obey a few directional rules (a road is flat across). Each wish is a term
//! `w · (Σ c·h − t)²`; the sum is quadratic, so conjugate gradients finds the
//! single best surface.

use rayon::prelude::*;

/// Half of the symmetric 13-point stencil.
const OFFSETS: [(isize, isize); 6] = [(1, 0), (0, 1), (1, 1), (-1, 1), (2, 0), (0, 2)];

pub struct Field {
    pub nx: usize,
    pub nz: usize,
    /// Zeros around the arrays, so the stencil never leaves them.
    pad: usize,
    diagonal: Vec<f64>,
    off: [Vec<f64>; 6],
    rhs: Vec<f64>,
}

impl Field {
    pub fn new(nx: usize, nz: usize) -> Self {
        let pad = 2 * nx + 2;
        let n = nx * nz + 2 * pad;
        Self {
            nx,
            nz,
            pad,
            diagonal: vec![0.0; n],
            off: std::array::from_fn(|_| vec![0.0; n]),
            rhs: vec![0.0; n],
        }
    }

    pub fn index(&self, i: usize, j: usize) -> usize {
        j * self.nx + i
    }

    /// Adds `weight · (Σ c·h − target)²`. Nodes must be stencil neighbours.
    pub fn term(&mut self, nodes: &[(usize, usize, f64)], target: f64, weight: f64) {
        for (k, a) in nodes.iter().enumerate() {
            let ia = self.pad + self.index(a.0, a.1);
            self.diagonal[ia] += weight * a.2 * a.2;
            self.rhs[ia] += weight * a.2 * target;
            for b in &nodes[k + 1..] {
                let (dx, dz) = (b.0 as isize - a.0 as isize, b.1 as isize - a.1 as isize);
                let ib = self.pad + self.index(b.0, b.1);
                let c = weight * a.2 * b.2;
                if let Some(o) = OFFSETS.iter().position(|o| *o == (dx, dz)) {
                    self.off[o][ia] += c;
                } else if let Some(o) = OFFSETS.iter().position(|o| *o == (-dx, -dz)) {
                    self.off[o][ib] += c;
                } else {
                    debug_assert!(false, "nodes too far apart: {dx}, {dz}");
                }
            }
        }
    }

    pub fn pull(&mut self, i: usize, j: usize, target: f64, weight: f64) {
        self.term(&[(i, j, 1.0)], target, weight);
    }

    /// Resists bending around every node, `weight(i, j)` in m⁴ relative to a
    /// unit pull: the fourth power of the length over which it smooths.
    pub fn bend(&mut self, step: [f64; 2], weight: impl Fn(usize, usize) -> f64) {
        let [sx, sz] = step;
        for j in 0..self.nz {
            for i in 0..self.nx {
                let w = weight(i, j);
                if i > 0 && i + 1 < self.nx {
                    let k = w / sx.powi(4);
                    self.term(&[(i - 1, j, 1.0), (i, j, -2.0), (i + 1, j, 1.0)], 0.0, k);
                }
                if j > 0 && j + 1 < self.nz {
                    let k = w / sz.powi(4);
                    self.term(&[(i, j - 1, 1.0), (i, j, -2.0), (i, j + 1, 1.0)], 0.0, k);
                }
                if i + 1 < self.nx && j + 1 < self.nz {
                    let k = 2.0 * w / (sx * sz).powi(2);
                    let twist = [
                        (i, j, 1.0),
                        (i + 1, j, -1.0),
                        (i, j + 1, -1.0),
                        (i + 1, j + 1, 1.0),
                    ];
                    self.term(&twist, 0.0, k);
                }
            }
        }
    }

    fn apply(&self, x: &[f64], y: &mut [f64]) {
        let (pad, nx) = (self.pad, self.nx);
        let strides = OFFSETS.map(|(dx, dz)| dx + dz * nx as isize);
        y[pad..pad + nx * self.nz]
            .par_chunks_mut(nx)
            .enumerate()
            .with_min_len(16)
            .for_each(|(j, row)| {
                let base = pad + j * nx;
                let xs = &x[base..base + nx];
                for ((y, d), x) in row.iter_mut().zip(&self.diagonal[base..base + nx]).zip(xs) {
                    *y = d * x;
                }
                for (off, stride) in self.off.iter().zip(strides) {
                    let ahead = base.wrapping_add_signed(stride);
                    let behind = base.wrapping_add_signed(-stride);
                    let lines = off[base..base + nx]
                        .iter()
                        .zip(&x[ahead..ahead + nx])
                        .zip(off[behind..behind + nx].iter().zip(&x[behind..behind + nx]));
                    for (y, ((ca, xa), (cb, xb))) in row.iter_mut().zip(lines) {
                        *y += ca * xa + cb * xb;
                    }
                }
            });
    }

    /// Row by row and summed in order, so threads never change the result.
    fn dot(&self, a: &[f64], b: &[f64]) -> f64 {
        let rows: Vec<f64> = a
            .par_chunks(self.nx)
            .zip(b.par_chunks(self.nx))
            .with_min_len(16)
            .map(|(a, b)| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>())
            .collect();
        rows.iter().sum()
    }

    /// Starts from `guess` and stops when the residual has dropped by
    /// `tolerance`. Returns the heights and the iterations used.
    pub fn solve(&self, guess: &[f64], tolerance: f64, limit: usize) -> (Vec<f64>, usize) {
        let n = self.diagonal.len();
        let mut x = vec![0.0; n];
        x[self.pad..self.pad + guess.len()].copy_from_slice(guess);
        let mut ax = vec![0.0; n];
        self.apply(&x, &mut ax);
        let mut r: Vec<f64> = self.rhs.iter().zip(&ax).map(|(b, a)| b - a).collect();
        let inverse: Vec<f64> = self
            .diagonal
            .iter()
            .map(|d| if *d > 0.0 { 1.0 / d } else { 0.0 })
            .collect();
        let mut z: Vec<f64> = r.iter().zip(&inverse).map(|(r, m)| r * m).collect();
        let mut p = z.clone();
        let mut rz = self.dot(&r, &z);
        let goal = rz * tolerance * tolerance;
        let mut used = 0;
        while used < limit && rz > goal && rz > 0.0 {
            self.apply(&p, &mut ax);
            let alpha = rz / self.dot(&p, &ax);
            let chunk = 16 * self.nx;
            x.par_chunks_mut(chunk)
                .zip(p.par_chunks(chunk))
                .for_each(|(x, p)| x.iter_mut().zip(p).for_each(|(x, p)| *x += alpha * p));
            r.par_chunks_mut(chunk)
                .zip(ax.par_chunks(chunk))
                .zip(z.par_chunks_mut(chunk).zip(inverse.par_chunks(chunk)))
                .for_each(|((r, a), (z, m))| {
                    for (((r, a), z), m) in r.iter_mut().zip(a).zip(z).zip(m) {
                        *r -= alpha * a;
                        *z = *r * m;
                    }
                });
            let next = self.dot(&r, &z);
            let beta = next / rz;
            p.par_chunks_mut(chunk)
                .zip(z.par_chunks(chunk))
                .for_each(|(p, z)| p.iter_mut().zip(z).for_each(|(p, z)| *p = z + beta * *p));
            rz = next;
            used += 1;
        }
        x.truncate(self.pad + self.nx * self.nz);
        x.drain(..self.pad);
        (x, used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bent_sheet_passes_near_its_anchors_and_stays_a_plane() {
        // Three corners of a plane, no other data: bending must carry the plane
        // to every node.
        let mut f = Field::new(12, 9);
        f.bend([4.0, 4.0], |_, _| 100.0);
        let plane = |i: usize, j: usize| 3.0 + 0.5 * i as f64 - 0.25 * j as f64;
        for (i, j) in [(0, 0), (11, 0), (0, 8)] {
            f.pull(i, j, plane(i, j), 1.0);
        }
        let (h, _) = f.solve(&[0.0; 108], 1e-10, 5000);
        for j in 0..9 {
            for i in 0..12 {
                assert!((h[j * 12 + i] - plane(i, j)).abs() < 1e-3);
            }
        }
    }
}
