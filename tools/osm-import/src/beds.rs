//! Flower beds that the map draws one by one: roses in rows with a low clipped edge
//! (`garden:style=rosarium`), and shrubs in the narrow strips of the same garden.

use std::collections::HashMap;
use std::f64::consts::TAU;

use dc_world::{BlockId, Surface};

use crate::buildings::Kind;
use crate::dressing::{Trim, paint};
use crate::geo::{
    P2, Rect, Region, add, area2, dist, draw, inside, mul, project, right, sub, unit,
};
use crate::ground::is_paved_square;
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::osm::Osm;
use crate::poly;
use crate::terrain::Terrain;

const ROW_M: f64 = 1.25;
const PLANT_M: f64 = 0.95;
/// From the edge of a bed to the middle of its border, and of its first plant.
const BORDER_IN_M: f64 = 0.16;
const PLANT_IN_M: f64 = 0.60;
/// Narrower beds hold shrubs and no roses.
const STRIP_M: f64 = 3.6;
/// `detail` of `Trim::Hedge`: leaves, then the roses, one colour each.
const LEAVES: u8 = 0;
const ROSES: u8 = 2;
const COLOURS: u64 = 4;

struct Bush {
    at: P2,
    size: f64,
    colour: u8,
}

/// Clipped on all sides: its outline and how high it is.
struct Clipped {
    ring: Vec<P2>,
    tall: f64,
}

#[derive(Default)]
struct Planted {
    bushes: Vec<Bush>,
    borders: Vec<[P2; 2]>,
    strips: Vec<Clipped>,
}

#[derive(Default)]
pub struct Beds {
    blocks: HashMap<(i32, i32), Planted>,
}

fn block_of(p: P2) -> (i32, i32) {
    let id = BlockId::containing(p[0] as f32, p[1] as f32);
    (id.x, id.z)
}

impl Beds {
    pub fn find(osm: &Osm, region: Region) -> Self {
        let parks: Vec<_> = osm.areas.iter().filter(|a| is_paved_square(a)).collect();
        let mut out = Self::default();
        for area in osm.areas.iter().filter(|a| a.tags.is("leisure", "garden")) {
            let Some(ring) = area.rings.first().filter(|r| r.len() > 2) else {
                continue;
            };
            let middle = mul(
                ring.iter().fold([0.0; 2], |s, p| add(s, *p)),
                1.0 / ring.len() as f64,
            );
            if !ring.iter().all(|p| region.holds(*p, 2.0)) {
                continue;
            }
            let ends = |k: usize| [ring[k], ring[(k + 1) % ring.len()]];
            let along = (0..ring.len())
                .map(ends)
                .max_by(|a, b| dist(a[0], a[1]).total_cmp(&dist(b[0], b[1])))
                .map_or([1.0, 0.0], |[a, b]| unit(sub(b, a)));
            let long = (0..ring.len())
                .map(|k| dist(ends(k)[0], ends(k)[1]))
                .fold(1.0, f64::max);
            if area.tags.is("garden:style", "rosarium") {
                out.roses(ring, along, area.id as u64);
            } else if area2(ring).abs() / 2.0 / long < STRIP_M
                && parks.iter().any(|p| inside(middle, &p.rings))
            {
                for shape in poly::offset(&poly::from_rings(&area.rings), -0.3) {
                    let Some(ring) = poly::to_rings(&shape).into_iter().next() else {
                        continue;
                    };
                    let tall = 0.65 + 0.25 * draw(area.id as u64, 1);
                    out.blocks
                        .entry(block_of(middle))
                        .or_default()
                        .strips
                        .push(Clipped { ring, tall });
                }
            }
        }
        out
    }

    fn roses(&mut self, ring: &[P2], along: P2, seed: u64) {
        for shape in poly::offset(&vec![poly::piece(ring)], -BORDER_IN_M) {
            for inner in poly::to_rings(&shape) {
                for k in 0..inner.len() {
                    let ends = [inner[k], inner[(k + 1) % inner.len()]];
                    let middle = mul(add(ends[0], ends[1]), 0.5);
                    self.blocks
                        .entry(block_of(middle))
                        .or_default()
                        .borders
                        .push(ends);
                }
            }
        }
        let bounds = Rect::around(ring);
        let corner = bounds.min;
        let reach = dist(bounds.min, bounds.max);
        let across = right(along);
        let rows = (reach / ROW_M) as i64;
        let plants = (reach / PLANT_M) as i64;
        for i in -rows..=rows {
            // A colour to each pair of rows.
            let colour = (draw(seed, i.div_euclid(2) as u64) * COLOURS as f64) as u8;
            for k in -plants..=plants {
                let one = seed ^ ((i + 512) as u64) << 40 ^ ((k + 512) as u64) << 20;
                let p = add(
                    add(corner, mul(across, i as f64 * ROW_M)),
                    mul(along, k as f64 * PLANT_M + 0.16 * (draw(one, 1) - 0.5)),
                );
                let free = |a: P2, b: P2| project(p, a, b).1 > PLANT_IN_M;
                let clear = (0..ring.len()).all(|k| free(ring[k], ring[(k + 1) % ring.len()]));
                if bounds.contains(p) && clear && inside(p, std::slice::from_ref(&ring.to_vec())) {
                    let bush = Bush {
                        at: p,
                        size: 0.72 + 0.38 * draw(one, 2),
                        colour,
                    };
                    self.blocks
                        .entry(block_of(p))
                        .or_default()
                        .bushes
                        .push(bush);
                }
            }
        }
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let Some(planted) = self.blocks.get(&(id.x, id.z)) else {
            return;
        };
        for bush in &planted.bushes {
            bush.emit(terrain, block);
        }
        for ends in &planted.borders {
            border(*ends, terrain, block);
        }
        for strip in &planted.strips {
            strip.emit(terrain, block);
        }
    }
}

impl Bush {
    fn emit(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        const SIDES: usize = 6;
        const PROFILE: [[f64; 2]; 4] = [[0.10, 0.0], [0.36, 0.34], [0.30, 0.60], [0.0, 0.74]];
        let y = terrain.height(self.at);
        let color = paint(1, Trim::Hedge, ROSES + self.colour, Kind::Landmark);
        let point = |k: usize, s: usize| {
            let turn = (s % SIDES) as f64 * TAU / SIDES as f64;
            let (sn, cs) = turn.sin_cos();
            let [r, up] = PROFILE[k];
            let lean = (up / 0.74).mul_add(1.4, -0.4);
            let n = [cs, lean, sn];
            let l = n.iter().map(|v| v * v).sum::<f64>().sqrt();
            Vertex {
                at: [
                    self.at[0] + r * cs * self.size,
                    y + up * self.size,
                    self.at[1] + r * sn * self.size,
                ],
                normal: n.map(|v| v / l),
                uv: [s as f64 * 0.38, up],
                color,
            }
        };
        for k in 1..PROFILE.len() {
            for s in 0..SIDES {
                let face = [
                    point(k - 1, s),
                    point(k - 1, s + 1),
                    point(k, s + 1),
                    point(k, s),
                ];
                let last = k + 1 == PROFILE.len();
                for t in quad(face).into_iter().take(if last { 1 } else { 2 }) {
                    block.draw(Surface::Trim, t);
                }
            }
        }
    }
}

/// An upright piece of hedge, from the ground of each end.
fn side(ends: [P2; 2], out: P2, tall: f64, terrain: &Terrain, block: &mut BlockBuilder) {
    let color = paint(1, Trim::Hedge, LEAVES, Kind::Landmark);
    let long = dist(ends[0], ends[1]);
    let corner = |k: usize, up: f64| Vertex {
        at: [ends[k][0], terrain.height(ends[k]) + up, ends[k][1]],
        normal: [out[0], 0.0, out[1]],
        uv: [k as f64 * long, up],
        color,
    };
    for t in quad([
        corner(0, -0.05),
        corner(1, -0.05),
        corner(1, tall),
        corner(0, tall),
    ]) {
        block.draw(Surface::Trim, t);
    }
}

fn border(ends: [P2; 2], terrain: &Terrain, block: &mut BlockBuilder) {
    const TALL: f64 = 0.30;
    const HALF: f64 = 0.14;
    let n = right(unit(sub(ends[1], ends[0])));
    for way in [1.0, -1.0] {
        let by = mul(n, HALF * way);
        side(ends.map(|p| add(p, by)), mul(n, way), TALL, terrain, block);
    }
    let color = paint(1, Trim::Hedge, LEAVES, Kind::Landmark);
    let top = |k: usize, way: f64| {
        let p = add(ends[k], mul(n, HALF * way));
        Vertex {
            at: [p[0], terrain.height(ends[k]) + TALL, p[1]],
            normal: [0.0, 1.0, 0.0],
            uv: [k as f64 * dist(ends[0], ends[1]), TALL],
            color,
        }
    };
    for t in quad([top(0, 1.0), top(1, 1.0), top(1, -1.0), top(0, -1.0)]) {
        block.draw(Surface::Trim, t);
    }
}

impl Clipped {
    fn emit(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        let around = area2(&self.ring).signum();
        for k in 0..self.ring.len() {
            let ends = [self.ring[k], self.ring[(k + 1) % self.ring.len()]];
            let out = mul(right(unit(sub(ends[1], ends[0]))), -around);
            side(ends, out, self.tall, terrain, block);
        }
        let color = paint(1, Trim::Hedge, LEAVES, Kind::Landmark);
        poly::triangulate(&poly::piece(&self.ring), |t| {
            let corners = t.map(|p| {
                let p = poly::p2(p);
                Vertex {
                    at: [p[0], terrain.height(p) + self.tall, p[1]],
                    normal: [0.0, 1.0, 0.0],
                    uv: [p[0], self.tall],
                    color,
                }
            });
            block.draw(Surface::Trim, corners);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roses_keep_off_the_edge_of_their_bed() {
        let ring = [[0.0, 0.0], [9.0, 0.0], [9.0, 5.0], [0.0, 5.0]];
        let mut beds = Beds::default();
        beds.roses(&ring, [1.0, 0.0], 7);
        let bushes: Vec<P2> = beds
            .blocks
            .values()
            .flat_map(|b| b.bushes.iter().map(|b| b.at))
            .collect();
        assert!(bushes.len() > 20, "{}", bushes.len());
        for p in bushes {
            assert!(
                p[0] > 0.6 && p[0] < 8.4 && p[1] > 0.6 && p[1] < 4.4,
                "{p:?}"
            );
        }
    }
}
