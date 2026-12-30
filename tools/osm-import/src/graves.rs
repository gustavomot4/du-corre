//! Cemeteries: rows of family tombs between alleys, headstones, crosses and small
//! chapels, inside the wall that yards.rs puts round them. None is a real tomb.

use std::collections::BTreeMap;

use dc_world::{BlockId, PropKind, Surface};

use crate::buildings::{Buildings, Kind};
use crate::dressing::{Trim, paint};
use crate::geo::{P2, Rect, Region, add, dist, dot, draw, hash, inside, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::osm::{Area, Osm};
use crate::poly;
use crate::props::ByBlock;
use crate::streets::Network;
use crate::terrain::Terrain;

/// From one tomb to the next along a row, and from row to row, m.
const PITCH_M: [f64; 2] = [3.1, 4.2];
/// An alley after so many of them, this wide.
const ALLEY_EVERY: [i64; 2] = [14, 9];
const ALLEY_M: [f64; 2] = [3.6, 2.2];
/// Kept clear along the wall, and by the lanes and the houses.
const WALL_M: f64 = 2.6;
const LANE_M: f64 = 3.4;
const HOUSE_M: f64 = 2.4;
/// Tombs this near to a carriageway stop a car.
const SOLID_M: f64 = 22.0;
/// Deeper than this nobody in the street sees more than the slabs.
const SEEN_M: f64 = 70.0;

/// `east_looks.gdshaderinc`: three granites, white render and the front of a chapel.
const GRANITES: [u8; 3] = [86, 87, 88];
const RENDER: u8 = 89;
const CHAPEL: u8 = 90;
/// The seed that sends `Trim::Ashlar` to the looks of the landmarks.
const SEED: u8 = 255;

pub fn is_cemetery(a: &Area) -> bool {
    a.tags.is("landuse", "cemetery") || a.tags.is("amenity", "grave_yard")
}

enum Shape {
    Slab,
    Headstone,
    Cross,
    Chapel,
}

struct Tomb {
    at: P2,
    /// Along the row.
    along: P2,
    /// Half the width and half the length.
    half: [f64; 2],
    y: f64,
    tall: f64,
    shape: Shape,
    finish: u8,
    luck: u64,
    /// Where a car may come in from the street.
    solid: bool,
}

#[derive(Default)]
pub struct Graves {
    tombs: BTreeMap<(i32, i32), Vec<Tomb>>,
}

/// The way of the longest side.
fn grain(ring: &[P2]) -> P2 {
    let sides = (0..ring.len()).map(|k| (ring[k], ring[(k + 1) % ring.len()]));
    let long = sides.max_by(|a, b| dist(a.0, a.1).total_cmp(&dist(b.0, b.1)));
    long.map_or([1.0, 0.0], |(a, b)| unit(sub(b, a)))
}

impl Graves {
    pub fn build(
        osm: &Osm,
        region: Region,
        net: &Network,
        houses: &Buildings,
        terrain: &Terrain,
        props: &ByBlock,
    ) -> Self {
        let mut out = Self::default();
        for area in osm.areas.iter().filter(|a| is_cemetery(a)) {
            let outer = area.rings.iter().max_by(|a, b| {
                let size = |r: &[P2]| poly::area(&poly::from_rings(&[r.to_vec()]));
                size(a).total_cmp(&size(b))
            });
            let Some(outer) = outer else { continue };
            let shape = poly::from_rings(&area.rings);
            let field: Vec<_> = poly::offset(&shape, -WALL_M)
                .iter()
                .map(poly::to_rings)
                .collect();
            let deep: Vec<_> = poly::offset(&shape, -SEEN_M)
                .iter()
                .map(poly::to_rings)
                .collect();
            let axes = {
                let along = grain(outer);
                [along, right(along)]
            };
            let block = [0, 1].map(|k| ALLEY_EVERY[k] as f64 * PITCH_M[k] + ALLEY_M[k]);
            let bounds = Rect::around(outer);
            let middle = bounds.middle();
            let reach = 0.5 * dist(bounds.min, bounds.max);
            let count = [0, 1].map(|k| (reach / block[k]).ceil() as i64 * ALLEY_EVERY[k]);
            for i in -count[0]..count[0] {
                for j in -count[1]..count[1] {
                    let cell = [i, j];
                    let spot = [0, 1].map(|k| {
                        let alleys = cell[k].div_euclid(ALLEY_EVERY[k]) as f64 * ALLEY_M[k];
                        (cell[k] as f64 + 0.5) * PITCH_M[k] + alleys
                    });
                    let at = add(middle, add(mul(axes[0], spot[0]), mul(axes[1], spot[1])));
                    let id = BlockId::containing(at[0] as f32, at[1] as f32);
                    let within = |rings: &[Vec<Vec<P2>>]| rings.iter().any(|r| inside(at, r));
                    if !region.has(id)
                        || !within(&field)
                        || net.on_carriageway(at, LANE_M, false)
                        || houses.blocked(at, HOUSE_M)
                    {
                        continue;
                    }
                    let (x, z) = id.origin();
                    let trees = props.get(&(id.x, id.z)).map_or(&[][..], Vec::as_slice);
                    let shaded = trees.iter().any(|p| {
                        let foot = [x + p.position[0], z + p.position[2]].map(f64::from);
                        matches!(p.kind, PropKind::Tree) && dist(foot, at) < 1.7
                    });
                    let luck = hash(0x9a7e << 32 ^ (i as u64) << 16 ^ j as u64 ^ area.id as u64);
                    // Some are earth, or were never sold.
                    if shaded || draw(luck, 1) < 0.10 {
                        continue;
                    }
                    let pick = draw(luck, 2);
                    let shape = if pick < 0.06 {
                        Shape::Chapel
                    } else if within(&deep) || pick < 0.40 {
                        Shape::Slab
                    } else if pick < 0.78 {
                        Shape::Headstone
                    } else {
                        Shape::Cross
                    };
                    let stone = (draw(luck, 3) * 4.0) as usize;
                    let chapel = matches!(shape, Shape::Chapel);
                    out.tombs.entry((id.x, id.z)).or_default().push(Tomb {
                        at,
                        along: axes[0],
                        half: if chapel {
                            [1.05, 1.35]
                        } else {
                            [0.65 + 0.55 * draw(luck, 4), 1.15 + 0.3 * draw(luck, 5)]
                        },
                        y: terrain.height(at),
                        tall: if chapel {
                            2.5 + 0.8 * draw(luck, 6)
                        } else {
                            0.35 + 0.6 * draw(luck, 6)
                        },
                        shape,
                        finish: GRANITES.get(stone).copied().unwrap_or(RENDER),
                        luck,
                        solid: net.on_carriageway(at, SOLID_M, false),
                    });
                }
            }
        }
        out
    }

    pub fn count(&self) -> usize {
        self.tombs.values().map(Vec::len).sum()
    }

    pub fn emit(&self, id: BlockId, block: &mut BlockBuilder) {
        for tomb in self.tombs.get(&(id.x, id.z)).into_iter().flatten() {
            tomb.emit(block);
        }
    }
}

impl Tomb {
    /// A box on the tomb: its middle, half its width and length, and its heights
    /// over the ground.
    fn chest(&self, block: &mut BlockBuilder, to: P2, half: [f64; 2], y: [f64; 2], front: u8) {
        let (d, n) = (self.along, right(self.along));
        let middle = add(self.at, add(mul(d, to[0]), mul(n, to[1])));
        let corner = |a: f64, b: f64| add(middle, add(mul(d, a * half[0]), mul(n, b * half[1])));
        // Each tomb takes its tone from where it is on an endless sheet of stone.
        let apart = 16.0 * (self.luck % 256) as f64;
        let color = |finish| paint(SEED, Trim::Ashlar, finish, Kind::Industrial);
        let [low, high] = y.map(|y| self.y + y);
        let ring = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            let mut out = right(unit(sub(b, a)));
            if dot(out, sub(a, middle)) < 0.0 {
                out = mul(out, -1.0);
            }
            let long = dist(a, b);
            let point = |p: P2, u: f64, h: f64| Vertex {
                at: [p[0], h, p[1]],
                normal: [out[0], 0.0, out[1]],
                uv: [apart + u, h - self.y],
                color: color(if k == 0 { front } else { self.finish }),
            };
            let u = [-0.5 * long, 0.5 * long];
            for t in quad([
                point(a, u[0], low),
                point(b, u[1], low),
                point(b, u[1], high),
                point(a, u[0], high),
            ]) {
                // Its foot is in the ground: what stands on it stops nobody.
                if self.solid && y[0] < 0.0 {
                    block.both(Surface::Trim, Surface::Concrete, t);
                } else {
                    block.draw(Surface::Trim, t);
                }
            }
        }
        let top = |k: usize, u: f64, v: f64| Vertex {
            at: [ring[k][0], high, ring[k][1]],
            normal: [0.0, 1.0, 0.0],
            uv: [apart + u, 8.0 + v],
            color: color(self.finish),
        };
        let [w, l] = half;
        for t in quad([top(0, -w, -l), top(1, w, -l), top(2, w, l), top(3, -w, l)]) {
            block.draw(Surface::Trim, t);
        }
    }

    fn cross(&self, block: &mut BlockBuilder, back: f64, y: f64, tall: f64) {
        self.chest(block, [0.0, back], [0.06, 0.06], [y, y + tall], self.finish);
        let arms = y + 0.68 * tall;
        self.chest(
            block,
            [0.0, back],
            [0.27 * tall, 0.055],
            [arms, arms + 0.12],
            self.finish,
        );
    }

    fn emit(&self, block: &mut BlockBuilder) {
        let [w, l] = self.half;
        let foot = -0.35;
        match self.shape {
            Shape::Slab => {
                self.chest(block, [0.0; 2], self.half, [foot, self.tall], self.finish);
            }
            Shape::Headstone => {
                self.chest(block, [0.0; 2], self.half, [foot, self.tall], self.finish);
                let up = self.tall + 0.45 + 0.7 * draw(self.luck, 7);
                self.chest(
                    block,
                    [0.0, l - 0.17],
                    [0.82 * w, 0.14],
                    [self.tall, up],
                    self.finish,
                );
            }
            Shape::Cross => {
                self.chest(block, [0.0; 2], self.half, [foot, self.tall], self.finish);
                self.cross(block, l - 0.25, self.tall, 0.9 + 0.6 * draw(self.luck, 7));
            }
            Shape::Chapel => {
                let front = if self.finish == RENDER {
                    CHAPEL
                } else {
                    self.finish
                };
                self.chest(block, [0.0; 2], self.half, [foot, self.tall], front);
                let eaves = [w + 0.12, l + 0.12];
                self.chest(
                    block,
                    [0.0; 2],
                    eaves,
                    [self.tall, self.tall + 0.16],
                    self.finish,
                );
                self.chest(
                    block,
                    [0.0; 2],
                    [0.55 * w, 0.55 * l],
                    [self.tall + 0.16, self.tall + 0.5],
                    self.finish,
                );
                self.cross(block, -0.4 * l, self.tall + 0.5, 0.8);
            }
        }
    }
}
