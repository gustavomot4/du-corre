//! Cables from pole to pole: three of medium voltage on the crossarm, the low
//! voltage below them and the thick bundle of the telephone companies, plus the
//! thin ones that go to the houses. The sag is the one of the power grid in
//! `art/lab/power_grid.gd`.

use std::collections::BTreeMap;

use dc_world::{BlockId, Surface};

use crate::buildings::Buildings;
use crate::geo::{P2, add, dist, lerp, mul, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};

/// A pole with wires: its foot, and the way from the street to the houses.
#[derive(Debug, Clone, Copy)]
pub struct Pole {
    pub at: P2,
    pub ground: f64,
    pub outward: P2,
}

/// Where a cable leaves the pole of `prop_meshes.gd`: height, distance towards
/// the street, radius, and sag as a share of the span.
struct Line {
    up: f64,
    out: f64,
    radius: f64,
    sag: f64,
}

const LINES: [Line; 7] = [
    Line {
        up: 8.93,
        out: 0.95,
        radius: 0.007,
        sag: 0.016,
    },
    Line {
        up: 8.93,
        out: 0.40,
        radius: 0.007,
        sag: 0.018,
    },
    Line {
        up: 8.93,
        out: -0.35,
        radius: 0.007,
        sag: 0.020,
    },
    Line {
        up: 7.25,
        out: 0.16,
        radius: 0.017,
        sag: 0.022,
    },
    Line {
        up: 5.75,
        out: 0.20,
        radius: 0.034,
        sag: 0.026,
    },
    Line {
        up: 5.62,
        out: 0.22,
        radius: 0.016,
        sag: 0.034,
    },
    Line {
        up: 5.40,
        out: 0.20,
        radius: 0.022,
        sag: 0.030,
    },
];
/// Longer than this there is no cable, metres.
const LONGEST_M: f64 = 58.0;
const DROP_M: f64 = 13.0;
const PIECES: usize = 8;

/// One cable between two points.
#[derive(Debug, Clone, Copy)]
pub struct Cable {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub radius: f64,
    pub sag: f64,
}

#[derive(Default)]
pub struct Wires {
    cables: BTreeMap<(i32, i32), Vec<Cable>>,
    pub spans: usize,
}

impl Wires {
    /// `rows` has the poles of each stretch of street, in order.
    pub fn string(rows: &[Vec<Pole>], houses: &Buildings) -> Self {
        let mut out = Self::default();
        for row in rows {
            for w in row.windows(2) {
                out.span(&w[0], &w[1], houses);
            }
        }
        // Over the junctions, to the nearest row that goes on.
        let mut ends: Vec<(usize, Pole)> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            if let (Some(a), Some(b)) = (row.first(), row.last()) {
                ends.push((i, *a));
                if row.len() > 1 {
                    ends.push((i, *b));
                }
            }
        }
        let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
        for i in 0..ends.len() {
            for j in i + 1..ends.len() {
                let d = dist(ends[i].1.at, ends[j].1.at);
                if ends[i].0 != ends[j].0 && d < LONGEST_M {
                    pairs.push((d, i, j));
                }
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let mut used = vec![false; ends.len()];
        for (_, i, j) in pairs {
            if !used[i] && !used[j] && out.span(&ends[i].1, &ends[j].1, houses) {
                used[i] = true;
                used[j] = true;
            }
        }
        for pole in rows.iter().flatten() {
            out.drops(pole, houses);
        }
        out
    }

    fn put(&mut self, cable: Cable) {
        let id = BlockId::containing(
            ((cable.a[0] + cable.b[0]) / 2.0) as f32,
            ((cable.a[2] + cable.b[2]) / 2.0) as f32,
        );
        self.cables.entry((id.x, id.z)).or_default().push(cable);
    }

    fn span(&mut self, a: &Pole, b: &Pole, houses: &Buildings) -> bool {
        let length = dist(a.at, b.at);
        let clear = (1..12).all(|k| !houses.blocked(lerp(a.at, b.at, f64::from(k) / 12.0), 0.5));
        if !(4.0..LONGEST_M).contains(&length) || !clear {
            return false;
        }
        // Rows on both sides of a street cross over without a twist.
        let flip = if crate::geo::dot(a.outward, b.outward) < 0.0 {
            -1.0
        } else {
            1.0
        };
        for line in &LINES {
            let end = |p: &Pole, k: f64| {
                let q = sub(p.at, mul(p.outward, line.out * k));
                [q[0], p.ground + line.up, q[1]]
            };
            self.put(Cable {
                a: end(a, 1.0),
                b: end(b, flip),
                radius: line.radius,
                sag: (length * line.sag).min(1.1),
            });
        }
        self.spans += 1;
        true
    }

    /// To the walls around it that are close enough.
    fn drops(&mut self, pole: &Pole, houses: &Buildings) {
        for way in [pole.outward, mul(pole.outward, -1.0)] {
            for turn in [-0.5, 0.35] {
                let across = crate::geo::right(way);
                let look = unit(add(way, mul(across, turn)));
                let Some((wall, top)) = houses.wall_towards(pole.at, look, DROP_M) else {
                    continue;
                };
                if dist(wall, pole.at) < 1.5 {
                    continue;
                }
                let up = (pole.ground + 6.0).min(top - 0.4);
                self.put(Cable {
                    a: [pole.at[0], pole.ground + 6.9, pole.at[1]],
                    b: [wall[0], up, wall[1]],
                    radius: 0.008,
                    sag: 0.25,
                });
            }
        }
    }

    pub fn emit(&self, id: BlockId, block: &mut BlockBuilder) {
        for cable in self.cables.get(&(id.x, id.z)).into_iter().flatten() {
            cable.emit(block);
        }
    }
}

impl Cable {
    /// Hangs in a parabola, which is as good as a catenary this flat.
    fn at(&self, t: f64) -> [f64; 3] {
        let mut p: [f64; 3] = std::array::from_fn(|k| self.a[k] + (self.b[k] - self.a[k]) * t);
        p[1] -= 4.0 * self.sag * t * (1.0 - t);
        p
    }

    /// Both edges of the ribbon in the same place: `wire.gdshader` opens it. The
    /// corners differ only in `uv`, so they are not wound like walls are.
    pub fn emit(&self, block: &mut BlockBuilder) {
        let way = |t: f64| {
            let (p, q) = (self.at((t - 0.02).max(0.0)), self.at((t + 0.02).min(1.0)));
            let d: [f64; 3] = std::array::from_fn(|k| q[k] - p[k]);
            let l = d.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-9);
            d.map(|c| c / l)
        };
        for k in 0..PIECES {
            let t = [k, k + 1].map(|k| k as f64 / PIECES as f64);
            let corner = |t: f64, side: f64| Vertex {
                at: self.at(t),
                normal: way(t),
                uv: [t, side * self.radius],
                color: [255; 4],
            };
            for tri in quad([
                corner(t[0], -1.0),
                corner(t[1], -1.0),
                corner(t[1], 1.0),
                corner(t[0], 1.0),
            ]) {
                block.draw_as_is(Surface::Wire, tri);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cable_hangs_below_its_ends() {
        let cable = Cable {
            a: [0.0, 8.0, 0.0],
            b: [30.0, 9.0, 0.0],
            radius: 0.01,
            sag: 0.6,
        };
        assert_eq!(cable.at(0.0), cable.a);
        assert_eq!(cable.at(1.0), cable.b);
        assert!((cable.at(0.5)[1] - 7.9).abs() < 1e-9);
    }
}
