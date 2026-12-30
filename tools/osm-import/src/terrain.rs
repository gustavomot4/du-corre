//! The one height function of the map.
//!
//! Heights live on a 4 m grid and are linear over a fixed split of each cell,
//! so any polygon cut along the grid lies exactly on the surface. The grid is
//! bent to suit the streets first: flat across the carriageway, gentle along
//! it, back to the terrain within a few metres of the kerb.

use dc_world::StreetClass;

use crate::field::Field;
use crate::geo::{P2, Rect, dot, right, sub, unit};
use crate::ground::sidewalk_width;
use crate::streets::Network;

pub const CELL_M: f64 = 4.0;
/// Cells computed beyond the map, so its border behaves like the inside.
const MARGIN: usize = 10;
/// How hard a node that has to stay is held, where 1 is any other.
const PIN: f64 = 3e4;

#[derive(Debug, Clone)]
pub struct Terrain {
    pub origin: P2,
    pub nx: usize,
    pub nz: usize,
    pub heights: Vec<f64>,
}

impl Terrain {
    /// Samples `height` on a grid that covers the rectangle and its margin.
    pub fn sample(rect: &Rect, height: impl Fn(P2) -> f64) -> Self {
        let cells = |k: usize| ((rect.max[k] - rect.min[k]) / CELL_M).ceil() as usize;
        let (nx, nz) = (cells(0) + 1 + 2 * MARGIN, cells(1) + 1 + 2 * MARGIN);
        let edge = |k: usize| (rect.min[k] / CELL_M).floor() * CELL_M - MARGIN as f64 * CELL_M;
        let origin = [edge(0), edge(1)];
        let heights = (0..nx * nz)
            .map(|k| {
                height([
                    origin[0] + (k % nx) as f64 * CELL_M,
                    origin[1] + (k / nx) as f64 * CELL_M,
                ])
            })
            .collect();
        Self {
            origin,
            nx,
            nz,
            heights,
        }
    }

    pub fn bounds(&self) -> Rect {
        Rect {
            min: self.origin,
            max: self.node(self.nx - 1, self.nz - 1),
        }
    }

    pub fn node(&self, i: usize, j: usize) -> P2 {
        [
            self.origin[0] + i as f64 * CELL_M,
            self.origin[1] + j as f64 * CELL_M,
        ]
    }

    /// Cell and position inside it, 0..1.
    fn cell(&self, p: P2) -> (usize, usize, f64, f64) {
        let axis = |k: usize, n: usize| {
            let u = ((p[k] - self.origin[k]) / CELL_M).clamp(0.0, (n - 1) as f64);
            let i = (u.floor() as usize).min(n - 2);
            (i, u - i as f64)
        };
        let (i, u) = axis(0, self.nx);
        let (j, v) = axis(1, self.nz);
        (i, j, u, v)
    }

    /// The three nodes of the triangle under the point and their weights. The
    /// diagonal runs from the north-west to the south-east corner.
    pub fn weights(&self, p: P2) -> [(usize, f64); 3] {
        let (i, j, u, v) = self.cell(p);
        let at = |di: usize, dj: usize| (j + dj) * self.nx + i + di;
        if u >= v {
            [(at(0, 0), 1.0 - u), (at(1, 0), u - v), (at(1, 1), v)]
        } else {
            [(at(0, 0), 1.0 - v), (at(0, 1), v - u), (at(1, 1), u)]
        }
    }

    pub fn height(&self, p: P2) -> f64 {
        self.weights(p)
            .iter()
            .map(|(k, w)| self.heights[*k] * w)
            .sum()
    }

    /// Smooth shading normal: grid slopes blended with the height weights.
    pub fn normal(&self, p: P2) -> [f64; 3] {
        let mut slope = [0.0; 2];
        for (k, w) in self.weights(p) {
            let (i, j) = (k % self.nx, k / self.nx);
            let (l, r) = (i.saturating_sub(1), (i + 1).min(self.nx - 1));
            let (u, d) = (j.saturating_sub(1), (j + 1).min(self.nz - 1));
            slope[0] += w * (self.heights[j * self.nx + r] - self.heights[j * self.nx + l])
                / ((r - l) as f64 * CELL_M);
            slope[1] += w * (self.heights[d * self.nx + i] - self.heights[u * self.nx + i])
                / ((d - u) as f64 * CELL_M);
        }
        let l = (1.0 + dot(slope, slope)).sqrt();
        [-slope[0] / l, 1.0 / l, -slope[1] / l]
    }

    /// Where a line crosses the triangulation: parameters 0..1, sorted, ends
    /// included. Between two of them the surface is straight.
    pub fn crossings(&self, a: P2, b: P2) -> Vec<f64> {
        let mut out = vec![0.0, 1.0];
        let line = |va: f64, vb: f64, out: &mut Vec<f64>| {
            let (lo, hi) = (va.min(vb), va.max(vb));
            if hi - lo < 1e-9 {
                return;
            }
            let mut k = (lo / CELL_M).floor() + 1.0;
            while k * CELL_M < hi {
                out.push((k * CELL_M - va) / (vb - va));
                k += 1.0;
            }
        };
        // The grid starts at a multiple of the cell, so world lines are grid lines.
        line(a[0], b[0], &mut out);
        line(a[1], b[1], &mut out);
        line(a[0] - a[1], b[0] - b[1], &mut out);
        out.sort_by(f64::total_cmp);
        out.dedup_by(|b, a| *b - *a < 1e-6);
        out
    }

    /// Nodes inside a box, clamped to the grid.
    pub fn nodes_in(&self, r: &Rect) -> impl Iterator<Item = (usize, usize)> + use<> {
        let axis = |k: usize, n: usize| {
            let lo = ((r.min[k] - self.origin[k]) / CELL_M)
                .ceil()
                .clamp(0.0, n as f64) as usize;
            let hi = ((r.max[k] - self.origin[k]) / CELL_M)
                .floor()
                .clamp(-1.0, (n - 1) as f64);
            lo..(hi + 1.0) as usize
        };
        let (xs, zs) = (axis(0, self.nx), axis(1, self.nz));
        zs.flat_map(move |j| xs.clone().map(move |i| (i, j)))
    }

    /// Bends the terrain to carry the streets. The nodes in `pins` stay.
    pub fn fit_streets(&self, net: &Network, pins: &[usize]) -> Self {
        let n = self.nx * self.nz;
        // Off the streets the ground may bend within some 7 m.
        let mut bend = vec![7.0f64.powi(4); n];
        let mut pull = vec![1.0f64; n];
        // One entry per (cell triangle, street over it).
        let mut across: Vec<(u32, Over)> = Vec::new();
        for e in &net.edges {
            let smooth = match (e.class, e.link) {
                (StreetClass::Trunk | StreetClass::Primary, false) => 30.0f64,
                (StreetClass::Secondary | StreetClass::Tertiary, false) => 24.0,
                _ => 18.0,
            };
            for k in 0..e.points.len() - 1 {
                let (mut a, mut b) = (e.points[k], e.points[k + 1]);
                // A bridge shapes the ground only where it lands.
                if e.bridge {
                    let (first, last) = (e.landing(0), e.length() - e.landing(1));
                    if e.along[k] < first {
                        b = e.at(e.along[k + 1].min(first)).0;
                    } else if e.along[k + 1] > last {
                        a = e.at(e.along[k].max(last)).0;
                    } else {
                        continue;
                    }
                }
                let half = e.half[k].max(e.half[k + 1]);
                let reach = half + 2.0;
                // Every triangle that touches the sidewalk, however wide it is.
                let paved = half + sidewalk_width(e) + 2.7;
                let normal = right(unit(sub(b, a)));
                let near = Rect::around(&[a, b]).grown(paved.max(reach) + CELL_M);
                for (i, j) in self.nodes_in(&near) {
                    let p = self.node(i, j);
                    let d = crate::geo::project(p, a, b).1;
                    if d < reach + CELL_M {
                        let q = j * self.nx + i;
                        bend[q] = bend[q].max(smooth.powi(4));
                        pull[q] = 0.6;
                    }
                    if i + 1 >= self.nx || j + 1 >= self.nz {
                        continue;
                    }
                    for (half_cell, c) in [[2.0, 1.0], [1.0, 2.0]].into_iter().enumerate() {
                        let centre = [p[0] + c[0] * CELL_M / 3.0, p[1] + c[1] * CELL_M / 3.0];
                        let d = crate::geo::project(centre, a, b).1;
                        if d < reach.max(paved) {
                            let id = 2 * (j * self.nx + i) + half_cell;
                            let weight = if d < half { 1.0 } else { 0.5 };
                            across.push((
                                id as u32,
                                Over {
                                    beside: d >= reach,
                                    rank: e.rank(),
                                    half,
                                    normal,
                                    weight,
                                },
                            ));
                        }
                    }
                }
            }
        }
        let mut field = Field::new(self.nx, self.nz);
        across.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.order(&b.1)));
        for group in across.chunk_by(|a, b| a.0 == b.0) {
            let id = group[0].0 as usize;
            let (i, j) = (id / 2 % self.nx, id / 2 / self.nx);
            let first = group[0].1;
            // A sidewalk gives way to any carriageway.
            let group: Vec<_> = group
                .iter()
                .filter(|(_, o)| o.beside == first.beside)
                .collect();
            // Streets that cross: the more important one stays flat across and
            // the other climbs onto it. Equals share a tilted plane.
            let crossed: Vec<&Over> = group
                .iter()
                .map(|(_, o)| o)
                .filter(|o| dot(o.normal, first.normal).abs() < 0.9)
                .collect();
            let leads = crossed
                .iter()
                .all(|o| o.rank > first.rank + 1 || o.half * 1.4 < first.half);
            let rules: Vec<(P2, f64)> = if leads {
                vec![(first.normal, first.weight)]
            } else {
                let mut rules = vec![(first.normal, 0.03 * first.weight)];
                rules.extend(crossed.iter().map(|o| (o.normal, 0.03 * o.weight)));
                rules
            };
            for (normal, weight) in rules {
                let (gx, gz) = (normal[0] / CELL_M, normal[1] / CELL_M);
                let nodes = if id.is_multiple_of(2) {
                    [(i, j, -gx), (i + 1, j, gx - gz), (i + 1, j + 1, gz)]
                } else {
                    [(i, j, -gz), (i, j + 1, gz - gx), (i + 1, j + 1, gx)]
                };
                field.term(&nodes, 0.0, 3000.0 * weight);
            }
        }
        for q in pins {
            pull[*q] = PIN;
        }
        field.bend([CELL_M; 2], |i, j| bend[j * self.nx + i]);
        for (k, (t, w)) in self.heights.iter().zip(&pull).enumerate() {
            field.pull(k % self.nx, k / self.nx, *t, *w);
        }
        let (heights, _) = field.solve(&self.heights, 2e-5, 4000);
        Self {
            heights,
            ..self.clone()
        }
    }
}

/// A street over a grid triangle.
#[derive(Debug, Clone, Copy)]
struct Over {
    /// Over the sidewalk only.
    beside: bool,
    rank: u8,
    half: f64,
    /// Across the street.
    normal: P2,
    weight: f64,
}

impl Over {
    fn order(&self, o: &Self) -> std::cmp::Ordering {
        self.beside
            .cmp(&o.beside)
            .then(self.rank.cmp(&o.rank))
            .then(o.half.total_cmp(&self.half))
            .then(o.weight.total_cmp(&self.weight))
            .then(self.normal[0].total_cmp(&o.normal[0]))
            .then(self.normal[1].total_cmp(&o.normal[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hills() -> Terrain {
        let r = Rect {
            min: [-64.0, -64.0],
            max: [64.0, 64.0],
        };
        Terrain::sample(&r, |p| 5.0 + (p[0] * 0.05).sin() * 3.0 + p[1] * 0.04)
    }

    #[test]
    fn heights_are_continuous_and_exact_on_the_nodes() {
        let t = hills();
        assert!((t.height([8.0, -12.0]) - (5.0 + 0.4f64.sin() * 3.0 - 0.48)).abs() < 1e-12);
        // Across every kind of edge of the triangulation.
        for p in [[4.0, 1.3], [1.7, 8.0], [2.5, 2.5], [-3.0, -7.0]] {
            for d in [[1e-7, 0.0], [0.0, 1e-7], [-1e-7, 1e-7]] {
                let q = [p[0] + d[0], p[1] + d[1]];
                assert!((t.height(p) - t.height(q)).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn the_surface_is_straight_between_crossings() {
        let t = hills();
        let (a, b) = ([-13.0, 7.0], [21.0, -18.5]);
        let cuts = t.crossings(a, b);
        assert!(cuts.len() > 15);
        for w in cuts.windows(2) {
            let h = |k: f64| t.height(crate::geo::lerp(a, b, k));
            let middle = h((w[0] + w[1]) / 2.0);
            assert!((middle - (h(w[0]) + h(w[1])) / 2.0).abs() < 1e-9);
        }
    }
}
