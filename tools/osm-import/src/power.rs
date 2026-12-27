//! The high-voltage lines along the river: towers of steel lattice where the map
//! has them, with the three cables of each side and the one of the lightning.

use std::collections::BTreeMap;

use dc_world::{BlockId, Surface};

use crate::buildings::Kind;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, Rect, add, dist, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, WHITE, Wall, quad};
use crate::osm::Osm;
use crate::streets::Network;
use crate::terrain::Terrain;

type P3 = [f64; 3];

/// Half of the tower at a height above its foot.
const BODY: [P2; 4] = [[0.0, 2.6], [17.0, 0.95], [21.0, 0.75], [34.5, 0.55]];
const TIP_M: f64 = 37.5;
/// Height and reach of the arms.
const ARMS: [P2; 3] = [[22.5, 4.1], [27.0, 4.6], [31.5, 3.8]];
const ARM_DEEP_M: f64 = 1.5;
/// Chain of discs a cable hangs from.
const CHAIN_M: f64 = 1.3;
const CABLE_M: f64 = 0.013;
/// A cable hangs this much of its span.
const SAG: f64 = 0.028;
/// Longer than this, the line went over something the map does not show.
const LONGEST_M: f64 = 520.0;
const PIECES: usize = 8;

/// Style of `Surface::Bars` of a lattice, and the seed of the one without paint.
const LATTICE: u8 = 5;
const BARE: u8 = 7;

struct Tower {
    at: P2,
    /// Along the line.
    way: P2,
    foot: f64,
}

#[derive(Default)]
pub struct Power {
    towers: Vec<Tower>,
    spans: Vec<[usize; 2]>,
}

impl Power {
    pub fn find(osm: &Osm, net: &Network, terrain: &Terrain) -> Self {
        let map = terrain.bounds();
        let mut index: BTreeMap<i64, usize> = BTreeMap::new();
        let mut places: Vec<(P2, P2)> = Vec::new();
        let mut spans = Vec::new();
        let lines = osm
            .ways
            .iter()
            .filter(|w| w.tags.is("power", "line") && !w.tags.is("location", "underground"));
        for way in lines {
            let mut last: Option<usize> = None;
            for id in &way.nodes {
                let Some(node) = osm.node(*id).filter(|n| n.tags.is("power", "tower")) else {
                    continue;
                };
                let i = *index.entry(*id).or_insert_with(|| {
                    places.push((aside(node.at, net), [0.0, 0.0]));
                    places.len() - 1
                });
                if let Some(j) = last.filter(|j| *j != i) {
                    let d = unit(sub(places[i].0, places[j].0));
                    for k in [i, j] {
                        places[k].1 = add(places[k].1, d);
                    }
                    spans.push([j, i]);
                }
                last = Some(i);
            }
        }
        let towers: Vec<Tower> = places
            .into_iter()
            .map(|(at, way)| Tower {
                at,
                way: if way == [0.0, 0.0] {
                    [0.0, 1.0]
                } else {
                    unit(way)
                },
                foot: terrain.height(at),
            })
            .collect();
        spans.retain(|[a, b]| {
            let ends = [towers[*a].at, towers[*b].at];
            dist(ends[0], ends[1]) < LONGEST_M && Rect::around(&ends).overlaps(&map)
        });
        Self { towers, spans }
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        let here = |p: P2| BlockId::containing(p[0] as f32, p[1] as f32) == id;
        for tower in self.towers.iter().filter(|t| here(t.at)) {
            tower.emit(near, block);
        }
        if !near {
            return;
        }
        for [a, b] in &self.spans {
            let (a, b) = (&self.towers[*a], &self.towers[*b]);
            let long = dist(a.at, b.at);
            for wire in 0..7 {
                let ends = [a.hook(wire), b.hook(wire)];
                let point = |t: f64| -> P3 {
                    let mut p: P3 =
                        std::array::from_fn(|i| ends[0][i] + (ends[1][i] - ends[0][i]) * t);
                    p[1] -= 4.0 * SAG * long * t * (1.0 - t);
                    p
                };
                for k in 0..PIECES {
                    let t = [k, k + 1].map(|k| k as f64 / PIECES as f64);
                    let middle = point((t[0] + t[1]) / 2.0);
                    if here([middle[0], middle[2]]) {
                        cable(block, [point(t[0]), point(t[1])]);
                    }
                }
            }
        }
    }

    /// Whether something would stand among the legs.
    pub fn stands_on(&self, p: P2) -> bool {
        self.towers.iter().any(|t| dist(t.at, p) < 4.2)
    }
}

/// The map is a metre or two off here and there: off the street, then.
fn aside(p: P2, net: &Network) -> P2 {
    let free = |q: &P2| !net.on_carriageway(*q, 3.4, false);
    (0..12)
        .flat_map(|k| {
            (0..8).map(move |a| {
                let (s, c) = (f64::from(a) * std::f64::consts::FRAC_PI_4).sin_cos();
                add(p, [f64::from(k) * c, f64::from(k) * s])
            })
        })
        .find(free)
        .unwrap_or(p)
}

fn half_at(y: f64) -> f64 {
    let k = BODY.partition_point(|b| b[0] <= y).clamp(1, BODY.len() - 1);
    let t = (y - BODY[k - 1][0]) / (BODY[k][0] - BODY[k - 1][0]);
    BODY[k - 1][1] + (BODY[k][1] - BODY[k - 1][1]) * t.min(1.0)
}

impl Tower {
    /// Where each of the seven cables is held.
    fn hook(&self, wire: usize) -> P3 {
        if wire == 6 {
            return [self.at[0], self.foot + TIP_M, self.at[1]];
        }
        let [y, reach] = ARMS[wire / 2];
        let hand = if wire.is_multiple_of(2) { 1.0 } else { -1.0 };
        let p = add(self.at, mul(right(self.way), hand * reach));
        [p[0], self.foot + y - CHAIN_M, p[1]]
    }

    fn emit(&self, near: bool, block: &mut BlockBuilder) {
        let n = right(self.way);
        let color = [BARE, Trim::Metal as u8, LATTICE, Kind::Public as u8];
        let point = |a: f64, b: f64, y: f64| -> P3 {
            let p = add(self.at, add(mul(n, a), mul(self.way, b)));
            [p[0], self.foot + y, p[1]]
        };
        let mut sheet = |v: [P3; 4], uv: [P2; 4], normal: P3| {
            let corner = |k: usize| Vertex {
                at: v[k],
                normal,
                uv: uv[k],
                color,
            };
            for t in quad([corner(0), corner(1), corner(2), corner(3)]) {
                block.draw(Surface::Bars, t);
            }
        };
        const SIDES: [(P2, P2); 4] = [
            ([1.0, 1.0], [-1.0, 1.0]),
            ([-1.0, 1.0], [-1.0, -1.0]),
            ([-1.0, -1.0], [1.0, -1.0]),
            ([1.0, -1.0], [1.0, 1.0]),
        ];
        let levels: Vec<P2> = BODY.to_vec();
        for (a, b) in SIDES {
            let out = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let flat = add(mul(n, out[0]), mul(self.way, out[1]));
            let normal = [flat[0], 0.0, flat[1]];
            let mut cell = 0.0;
            for w in levels.windows(2) {
                let mean = w[0][1] + w[1][1];
                let cells = ((w[1][0] - w[0][0]) / mean).round().max(1.0);
                sheet(
                    [
                        point(a[0] * w[0][1], a[1] * w[0][1], w[0][0]),
                        point(b[0] * w[0][1], b[1] * w[0][1], w[0][0]),
                        point(b[0] * w[1][1], b[1] * w[1][1], w[1][0]),
                        point(a[0] * w[1][1], a[1] * w[1][1], w[1][0]),
                    ],
                    [
                        [0.0, cell],
                        [1.0, cell],
                        [1.0, cell + cells],
                        [0.0, cell + cells],
                    ],
                    normal,
                );
                cell += cells;
            }
            // The point that holds the cable of the lightning.
            let top = levels[levels.len() - 1];
            let tip = point(0.0, 0.0, TIP_M);
            sheet(
                [
                    point(a[0] * top[1], a[1] * top[1], top[0]),
                    point(b[0] * top[1], b[1] * top[1], top[0]),
                    tip,
                    tip,
                ],
                [[0.0, 0.0], [1.0, 0.0], [0.5, 2.0], [0.5, 2.0]],
                normal,
            );
        }
        for [y, reach] in ARMS {
            for hand in [1.0, -1.0] {
                for b in [-1.0, 1.0] {
                    let half = half_at(y);
                    let end = point(hand * reach, 0.0, y);
                    let normal = [self.way[0] * b, 0.0, self.way[1] * b];
                    sheet(
                        [
                            point(hand * half, b * half, y),
                            end,
                            end,
                            point(hand * half, b * half, y + ARM_DEEP_M),
                        ],
                        [[0.0, 0.0], [0.0, 3.0], [1.0, 3.0], [1.0, 0.0]],
                        normal,
                    );
                }
            }
        }
        if !near {
            return;
        }
        for wire in 0..6 {
            let low = self.hook(wire);
            rod(
                block,
                [low[0], low[2]],
                self.way,
                [low[1], low[1] + CHAIN_M],
            );
        }
        // Something to crash into: the four feet as one.
        let half = BODY[0][1];
        for (a, b) in SIDES {
            let ends = [a, b].map(|c| {
                add(
                    self.at,
                    add(mul(n, c[0] * half), mul(self.way, c[1] * half)),
                )
            });
            let wall = Wall {
                a: ends[0],
                b: ends[1],
                bottom: [self.foot - 0.5; 2],
                top: [self.foot + 6.0; 2],
                normal: unit(sub(lerp(ends[0], ends[1], 0.5), self.at)),
                u: [0.0, 1.0],
                v0: [0.0; 2],
                color,
            };
            for t in wall.triangles() {
                block.collide(Surface::Concrete, t);
            }
        }
    }
}

/// A chain of glass discs, seen as a thin square rod.
fn rod(block: &mut BlockBuilder, at: P2, way: P2, y: [f64; 2]) {
    let n = right(way);
    for (d, w) in [(n, way), (way, n)] {
        for side in [1.0, -1.0] {
            let wall = Wall {
                a: add(at, mul(w, 0.07)),
                b: add(at, mul(w, -0.07)),
                bottom: [y[0]; 2],
                top: [y[1]; 2],
                normal: mul(d, side),
                u: [0.0, 0.14],
                v0: [y[0]; 2],
                color: paint(0, Trim::Glass, 0, Kind::Public),
            };
            for t in wall.triangles() {
                block.draw(Surface::Trim, t);
            }
        }
    }
}

fn cable(block: &mut BlockBuilder, ends: [P3; 2]) {
    let d: P3 = std::array::from_fn(|i| ends[1][i] - ends[0][i]);
    let long = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
    let corner = |k: usize, side: f64| Vertex {
        at: ends[k],
        normal: d.map(|v| v / long),
        uv: [k as f64, side * CABLE_M],
        color: WHITE,
    };
    for t in quad([
        corner(0, -1.0),
        corner(1, -1.0),
        corner(1, 1.0),
        corner(0, 1.0),
    ]) {
        block.draw_as_is(Surface::Wire, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tower_gets_thinner_all_the_way_up() {
        let halves: Vec<f64> = (0..35).map(|y| half_at(f64::from(y))).collect();
        assert!(halves.windows(2).all(|w| w[1] <= w[0]));
        assert!((halves[0] - BODY[0][1]).abs() < 1e-9);
    }
}
