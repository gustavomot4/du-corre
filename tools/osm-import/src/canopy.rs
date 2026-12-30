//! Trees where they really stand, from a survey: `crowns.png` of an area says
//! how tall they are every four metres, and where they close into a wood.
//!
//! A hill of forest has hundreds of thousands of trunks that nobody sees from the
//! road. Beside the streets every tree is a tree; behind them the wood is one
//! surface over the measured crowns, near and far alike.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use dc_world::{BlockId, Surface};

use crate::buildings::{Buildings, Kind};
use crate::decks::Decks;
use crate::dressing::{Trim, paint};
use crate::error::{ImportError, Result};
use crate::geo::{P2, Rect, Region, add, draw, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::streets::Network;
use crate::terrain::Terrain;

pub const CELL_M: f64 = 4.0;
/// Of a pixel: the wood is closed there. The rest is a height.
const CLOSED: u8 = 0x80;
const PER_METRE: f64 = 4.0;
/// Trunks are trees up to here from a street, and up to here from a wall.
const TRUNKS_M: f64 = 19.0;
const WALL_M: f64 = 7.0;
/// Around the area, as `crowns.png` has them.
const AROUND: i32 = 1;
/// Cells to the side of one in the distance.
const COARSE: usize = 4;
/// The surface comes this far down where it ends, as a share of its height.
const SHOULDER: f64 = 0.62;
/// This far from a street the wood still ends in trees, so many cells of them.
const SEEN_M: f64 = 110.0;
const RIM: u16 = 2;
/// Of a slope, in the light.
const SOFT: f64 = 0.65;
/// Below the ground, so that no light passes under it.
const FOOT_M: f64 = 0.6;
/// What is lower is a bush.
const LOW_M: f64 = 4.5;

pub struct Canopy {
    min: P2,
    nx: usize,
    nz: usize,
    pixels: Vec<u8>,
    /// Where the wood is one surface.
    shell: Vec<bool>,
}

fn bad(path: &Path) -> impl Fn(png::DecodingError) -> ImportError + '_ {
    move |e| ImportError::io(path)(std::io::Error::other(e))
}

impl Canopy {
    /// `region` is the whole area, whatever part of it is being made.
    pub fn read(path: &Path, region: Region) -> Result<Self> {
        let file = File::open(path).map_err(ImportError::io(path))?;
        let mut reader = png::Decoder::new(BufReader::new(file))
            .read_info()
            .map_err(bad(path))?;
        let mut pixels = vec![0; reader.output_buffer_size().unwrap_or(0)];
        let info = reader.next_frame(&mut pixels).map_err(bad(path))?;
        let (nx, nz) = (info.width as usize, info.height as usize);
        let rect = region.rect().grown(256.0 * f64::from(AROUND));
        let wide = |k: usize| ((rect.max[k] - rect.min[k]) / CELL_M).round() as usize;
        if info.color_type != png::ColorType::Grayscale
            || info.bit_depth != png::BitDepth::Eight
            || [nx, nz] != [wide(0), wide(1)]
        {
            return Err(ImportError::Dem("crowns.png is of another area"));
        }
        pixels.truncate(nx * nz);
        Ok(Self {
            min: rect.min,
            nx,
            nz,
            shell: vec![false; pixels.len()],
            pixels,
        })
    }

    fn cell(&self, p: P2) -> Option<usize> {
        let i = ((p[0] - self.min[0]) / CELL_M).floor();
        let j = ((p[1] - self.min[1]) / CELL_M).floor();
        (i >= 0.0 && j >= 0.0 && i < self.nx as f64 && j < self.nz as f64)
            .then(|| j as usize * self.nx + i as usize)
    }

    fn middle(&self, k: usize) -> P2 {
        let (i, j) = (k % self.nx, k / self.nx);
        [
            self.min[0] + (i as f64 + 0.5) * CELL_M,
            self.min[1] + (j as f64 + 0.5) * CELL_M,
        ]
    }

    fn tall(&self, k: usize) -> f64 {
        f64::from(self.pixels[k] & !CLOSED) / PER_METRE
    }

    /// Height of the tree over a point, if there is one.
    pub fn crown(&self, p: P2) -> Option<f64> {
        self.cell(p).map(|k| self.tall(k)).filter(|h| *h > 0.0)
    }

    /// Whether the crowns touch each other there.
    pub fn is_closed(&self, p: P2) -> bool {
        self.cell(p).is_some_and(|k| self.pixels[k] & CLOSED != 0)
    }

    /// Whether what is seen there is the surface, and not trees one by one.
    pub fn covers(&self, p: P2) -> bool {
        self.cell(p).is_some_and(|k| self.shell[k])
    }

    /// Decides where the wood is one surface: away from all that is driven on and
    /// from what people live in.
    pub fn close(&mut self, net: &Network, houses: &Buildings, decks: &Decks) {
        let mut free = vec![true; self.pixels.len()];
        for e in &net.edges {
            for (k, w) in e.points.windows(2).enumerate() {
                let reach = e.half[k].max(e.half[k + 1]) + TRUNKS_M;
                self.mark(&mut free, w[0], w[1], reach);
            }
        }
        let street = self.steps_from(|k| !free[k]);
        let open = self.steps_from(|k| self.pixels[k] & CLOSED == 0);
        for (k, free) in free.iter_mut().enumerate() {
            if *free && self.pixels[k] & CLOSED != 0 {
                let p = self.middle(k);
                let seen = f64::from(street[k]) * CELL_M < SEEN_M;
                *free = !(seen && open[k] <= RIM)
                    && !houses.blocked(p, WALL_M)
                    && !decks.covers(p, WALL_M);
            }
        }
        // A cell alone would be a post of leaves.
        let shut = |i: usize, j: usize| {
            let k = j * self.nx + i;
            free[k] && self.pixels[k] & CLOSED != 0
        };
        let mut shell = vec![false; self.pixels.len()];
        for j in 1..self.nz.saturating_sub(1) {
            for i in 1..self.nx.saturating_sub(1) {
                shell[j * self.nx + i] = shut(i, j)
                    && (shut(i - 1, j) || shut(i + 1, j))
                    && (shut(i, j - 1) || shut(i, j + 1));
            }
        }
        self.shell = shell;
    }

    /// How many cells away the nearest one like that is, corners counting as one.
    fn steps_from(&self, like: impl Fn(usize) -> bool) -> Vec<u16> {
        let far = u16::MAX - 1;
        let mut steps: Vec<u16> = (0..self.pixels.len())
            .map(|k| if like(k) { 0 } else { far })
            .collect();
        let (nx, nz) = (self.nx as isize, self.nz as isize);
        let behind = [(-1, 0), (-1, -1), (0, -1), (1, -1)];
        for back in [false, true] {
            for n in 0..steps.len() {
                let k = if back { steps.len() - 1 - n } else { n };
                let (i, j) = ((k % self.nx) as isize, (k / self.nx) as isize);
                for (di, dj) in behind {
                    let (di, dj) = if back { (-di, -dj) } else { (di, dj) };
                    let (i, j) = (i + di, j + dj);
                    if (0..nx).contains(&i) && (0..nz).contains(&j) {
                        steps[k] = steps[k].min(steps[(j * nx + i) as usize] + 1);
                    }
                }
            }
        }
        steps
    }

    fn mark(&self, free: &mut [bool], a: P2, b: P2, reach: f64) {
        let bounds = Rect::around(&[a, b]).grown(reach);
        let at = |v: f64, k: usize, n: usize| {
            ((v - self.min[k]) / CELL_M).floor().clamp(0.0, n as f64) as usize
        };
        let (i0, i1) = (
            at(bounds.min[0], 0, self.nx),
            at(bounds.max[0] + CELL_M, 0, self.nx),
        );
        let (j0, j1) = (
            at(bounds.min[1], 1, self.nz),
            at(bounds.max[1] + CELL_M, 1, self.nz),
        );
        for j in j0..j1 {
            for i in i0..i1 {
                let k = j * self.nx + i;
                if crate::geo::project(self.middle(k), a, b).1 < reach {
                    free[k] = false;
                }
            }
        }
    }

    /// The trees that stand apart: the highest point of each crown and its height.
    pub fn apart(&self, region: Region) -> impl Iterator<Item = (u64, P2, f64)> + use<'_> {
        (0..self.pixels.len()).filter_map(move |k| {
            let v = self.pixels[k];
            let tall = f64::from(v) / PER_METRE;
            if v & CLOSED != 0 || tall < LOW_M || !region.holds(self.middle(k), 1.0) {
                return None;
            }
            let (i, j) = (k % self.nx, k / self.nx);
            let around = (j.max(1) - 1..=(j + 1).min(self.nz - 1))
                .flat_map(|j| (i.max(1) - 1..=(i + 1).min(self.nx - 1)).map(move |i| (i, j)));
            let top = around
                .map(|(i, j)| j * self.nx + i)
                .filter(|q| *q != k)
                // Of two alike, the first one.
                .all(|q| {
                    let other = self.pixels[q] & !CLOSED;
                    other < v || other == v && q > k
                });
            if !top {
                return None;
            }
            let p = self.middle(k);
            // Counted from the world, so that a larger area keeps its trees.
            let seed = self.seed(p);
            let off = |n: u64| (draw(seed, n) - 0.5) * 0.6 * CELL_M;
            Some((seed, add(p, [off(1), off(2)]), tall))
        })
    }

    fn seed(&self, p: P2) -> u64 {
        let number = |v: f64| ((v / CELL_M).floor() as i64 as u64) & 0xff_ffff;
        0xca << 48 | number(p[1]) << 24 | number(p[0])
    }

    /// The surface of the wood over one block.
    pub fn emit(&self, id: BlockId, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
        let step = if near { 1 } else { COARSE };
        let bounds = Region::one(id).rect();
        let first = |k: usize| ((bounds.min[k] - self.min[k]) / CELL_M).round() as isize;
        let (i0, j0) = (first(0), first(1));
        let across = (256.0 / CELL_M) as usize / step;
        let size = CELL_M * step as f64;
        // Two more around, so that both sides of a border see the same.
        let side = across + 4;
        let covered: Vec<Option<f64>> = (0..side * side)
            .map(|n| {
                let (i, j) = (n % side, n / side);
                self.mean(
                    i0 + (i as isize - 2) * step as isize,
                    j0 + (j as isize - 2) * step as isize,
                    step,
                )
            })
            .collect();
        if covered.iter().all(Option::is_none) {
            return;
        }
        // A corner belongs to the four cells around it, whatever their block.
        let corner = |i: usize, j: usize| -> Vertex {
            let cells = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)];
            let crowns: Vec<f64> = cells
                .iter()
                .filter_map(|(i, j)| covered[j * side + i])
                .collect();
            let whole = crowns.len() == 4;
            let mean = crowns.iter().sum::<f64>() / crowns.len().max(1) as f64;
            let at = [
                bounds.min[0] + (i as f64 - 1.0) * size,
                bounds.min[1] + (j as f64 - 1.0) * size,
            ];
            let seed = self.seed([at[0] + 0.1, at[1] + 0.1]);
            // On the line between two blocks, or one ends where the other does not.
            let border = [i, j].iter().any(|k| *k == 1 || *k == across + 1);
            // The end of a wood is no staircase: a corner alone goes in, and one that
            // is missing gets filled.
            let round = |axis: usize| {
                let to = |(x, z): &(usize, usize)| {
                    let k = [*x - i, *z - j][axis] as f64 - 0.5;
                    if covered[z * side + x].is_some() {
                        k * size
                    } else {
                        0.0
                    }
                };
                let sum: f64 = cells.iter().map(to).sum();
                match crowns.len() {
                    1 => sum * 0.62,
                    3 => sum * -0.45,
                    _ => 0.0,
                }
            };
            let off = |axis: usize| {
                if border {
                    0.0
                } else {
                    round(axis) + (draw(seed, 3 + axis as u64) - 0.5) * 0.5 * size
                }
            };
            let p = [at[0] + off(0), at[1] + off(1)];
            // Every other corner is a crown and the ones between are gaps.
            let lift = if near { 1.7 } else { 2.6 };
            let bump = (draw(seed, 5) - 0.45) * lift;
            let share = if whole { 1.0 } else { SHOULDER };
            let tall = (mean * share + bump).max(1.5);
            Vertex {
                at: [p[0], terrain.height(p) + tall, p[1]],
                normal: [0.0, 1.0, 0.0],
                uv: [(0.5 + 0.5 * bump / lift).clamp(0.0, 1.0), tall],
                color: paint(0, Trim::Forest, 0, Kind::House),
            }
        };
        let n = across + 3;
        let mut corners: Vec<Vertex> = (0..n * n).map(|k| corner(k % n, k / n)).collect();
        // Rounded: the slope of the crowns, not as steep as it is.
        for k in 0..corners.len() {
            let (i, j) = (k % n, k / n);
            let h = |i: usize, j: usize| corners[j * n + i].at[1];
            let (l, r) = (i.max(1) - 1, (i + 1).min(n - 1));
            let (u, d) = (j.max(1) - 1, (j + 1).min(n - 1));
            let slope = [
                (h(r, j) - h(l, j)) * SOFT / ((r - l) as f64 * size),
                (h(i, d) - h(i, u)) * SOFT / ((d - u) as f64 * size),
            ];
            let long = (1.0 + slope[0] * slope[0] + slope[1] * slope[1]).sqrt();
            corners[k].normal = [-slope[0] / long, 1.0 / long, -slope[1] / long];
        }
        for j in 0..across {
            for i in 0..across {
                let there = |i: usize, j: usize| covered[(j + 1) * side + i + 1].is_some();
                if !there(i + 1, j + 1) {
                    continue;
                }
                let v = |i: usize, j: usize| corners[(j + 1) * n + i + 1];
                for t in quad([v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1)]) {
                    block.draw(Surface::Trim, t);
                }
                let sides = [
                    (there(i + 1, j), v(i, j), v(i + 1, j)),
                    (there(i + 2, j + 1), v(i + 1, j), v(i + 1, j + 1)),
                    (there(i + 1, j + 2), v(i + 1, j + 1), v(i, j + 1)),
                    (there(i, j + 1), v(i, j + 1), v(i, j)),
                ];
                for (_, a, b) in sides.iter().filter(|s| !s.0) {
                    let wall = skirt(a, b);
                    for t in wall.triangles() {
                        block.draw(Surface::Trim, t);
                    }
                }
            }
        }
    }

    /// The crowns of a cell of `step` pixels, if most of it is surface.
    fn mean(&self, i: isize, j: isize, step: usize) -> Option<f64> {
        let (mut sum, mut count) = (0.0, 0usize);
        for y in j..j + step as isize {
            for x in i..i + step as isize {
                if x < 0 || y < 0 || x >= self.nx as isize || y >= self.nz as isize {
                    continue;
                }
                let k = y as usize * self.nx + x as usize;
                if self.shell[k] {
                    sum += self.tall(k);
                    count += 1;
                }
            }
        }
        (count * 2 > step * step).then(|| sum / count as f64)
    }
}

/// From the last crowns down to the ground, facing out.
fn skirt(a: &Vertex, b: &Vertex) -> Wall {
    let (p, q) = ([a.at[0], a.at[2]], [b.at[0], b.at[2]]);
    let ground = [a.at[1] - a.uv[1], b.at[1] - b.uv[1]];
    Wall {
        a: p,
        b: q,
        bottom: ground.map(|h| h - FOOT_M),
        top: [a.at[1], b.at[1]],
        normal: mul(right(unit(sub(q, p))), -1.0),
        u: [0.0; 2],
        v0: ground,
        color: paint(0, Trim::Forest, 1, Kind::House),
    }
}
