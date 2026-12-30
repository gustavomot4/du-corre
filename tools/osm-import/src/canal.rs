//! A river between walls of concrete, like the Tamanduateí: the water runs far
//! below the streets on its two banks, which have a parapet.
//!
//! Unlike `river`, it leaves the ground beside it alone: the walls stand on the
//! outline of the water itself.

use dc_world::Surface;
use serde::Deserialize;

use crate::decks::Decks;
use crate::geo::{P2, Rect, add, dist, lerp, mul, right, sub, unit};
use crate::ground::{KERB_M, Partition, drape};
use crate::mesh::{BlockBuilder, Vertex, WHITE, quad};
use crate::osm::Osm;
use crate::poly::{self, Pt, Shapes};
use crate::river::River;
use crate::terrain::{CELL_M, Terrain};

/// Between two places where the banks are measured, and how far on each side, m.
const EVERY_M: f64 = 30.0;
const BANK_M: f64 = 18.0;
/// The water is as smooth as the mean of the banks over this distance, m.
const CALM_M: f64 = 160.0;
/// It comes down to the river it runs into over the last of these metres.
const FALL_M: f64 = 38.0;
/// Its walls end where they meet the water of that river.
const MOUTH_M: f64 = 1.5;
/// The parapet, m.
const PARAPET_M: f64 = 0.85;
const THICK_M: f64 = 0.22;

/// What ground.gdshader tells a muddy bed by.
const SHALLOW: [u8; 4] = [255, 0, 0, 0];

/// One of them, as `area.toml` asks for it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// As OpenStreetMap calls it.
    pub name: String,
    /// From the street to the water, m.
    pub deep: f64,
}

#[derive(Default)]
pub struct Canals {
    shapes: Shapes,
    /// Where the banks were measured, and how high the water is there.
    levels: Vec<(P2, f64)>,
    /// The river it runs into, if it is of this area, and the height of y = 0.
    into: Option<(River, f64)>,
    /// How high the water is, on the grid of the ground, so that two blocks agree on
    /// it whatever triangles they have.
    water: Option<Terrain>,
}

impl Canals {
    pub fn find(osm: &Osm, asked: &[Ask], terrain: &Terrain, into: Option<(&River, f64)>) -> Self {
        let mut out = Self {
            into: into.map(|(river, base)| (river.clone(), base)),
            ..Self::default()
        };
        for ask in asked {
            let named = |t: &crate::osm::Tags| t.is("name", &ask.name);
            for area in osm.areas.iter().filter(|a| named(&a.tags)) {
                if area.tags.is("natural", "water") {
                    out.shapes.extend(poly::from_rings(&area.rings));
                }
            }
            for way in osm.ways.iter().filter(|w| named(&w.tags)) {
                if !way.tags.is("waterway", "river") {
                    continue;
                }
                for w in osm.points(way).windows(2) {
                    let side = mul(right(unit(sub(w[1], w[0]))), BANK_M);
                    let n = (dist(w[0], w[1]) / EVERY_M).ceil().max(1.0);
                    for k in 0..n as usize {
                        let p = lerp(w[0], w[1], (k as f64 + 0.5) / n);
                        let banks = [add(p, side), sub(p, side)].map(|q| terrain.height(q));
                        out.levels.push((p, banks[0].min(banks[1]) - ask.deep));
                    }
                }
            }
        }
        out.shapes = poly::simplify(&poly::union(&out.shapes), 0.2);
        if out.levels.is_empty() {
            out.shapes.clear();
            return out;
        }
        let mut water = terrain.clone();
        for shape in &out.shapes {
            let around = poly::bounds(shape).grown(2.0 * CELL_M);
            for (i, j) in terrain.nodes_in(&around).collect::<Vec<_>>() {
                water.heights[j * water.nx + i] = out.surface(terrain.node(i, j));
            }
        }
        out.water = Some(water);
        out
    }

    /// Whether a thing of the street would stand in the water.
    pub fn holds(&self, p: P2) -> bool {
        let ring = |r: &Vec<Pt>| crate::geo::inside(p, &[r.iter().map(|q| poly::p2(*q)).collect()]);
        self.shapes
            .iter()
            .any(|s| poly::bounds(s).contains(p) && ring(&s[0]) && !s[1..].iter().any(ring))
    }

    fn is_mouth(&self, p: P2) -> bool {
        let river = self.into.as_ref();
        river.is_some_and(|(river, _)| river.away(p).is_some_and(|away| away < MOUTH_M))
    }

    fn level(&self, p: P2) -> f64 {
        self.water.as_ref().map_or(0.0, |w| w.height(p))
    }

    /// Height of the water, from the banks around.
    fn surface(&self, p: P2) -> f64 {
        let (mut sum, mut all) = (0.0, 0.0);
        for (q, h) in &self.levels {
            let share = (-(dist(p, *q) / CALM_M).powi(2)).exp() + 1e-12;
            sum += share * h;
            all += share;
        }
        let own = sum / all;
        let Some((river, base)) = &self.into else {
            return own;
        };
        // Down to the river, without a step.
        river.away(p).map_or(own, |away| {
            let share = (away / FALL_M).min(1.0);
            let level = River::level(p, *base);
            level + (own - level) * share * share
        })
    }

    /// Takes the water out of the ground of each block, and what the bridges had
    /// taken out of it before.
    pub fn take(&self, parts: &mut [(Rect, &mut Partition)], mouths: &Shapes) -> Vec<Shapes> {
        let mut out = Vec::new();
        for (bounds, part) in parts {
            let here = poly::intersect(&self.shapes, &poly::rect(bounds));
            if here.is_empty() {
                out.push(Shapes::new());
                continue;
            }
            let below = poly::intersect(&here, mouths);
            let water = poly::join(&poly::intersect(&part.water, &here), &below);
            let water = poly::subtract(&water, &part.road);
            part.water = poly::subtract(&part.water, &here);
            out.push(water);
        }
        out
    }

    pub fn emit(
        &self,
        water: &Shapes,
        bounds: &Rect,
        terrain: &Terrain,
        decks: &Decks,
        near: bool,
        block: &mut BlockBuilder,
    ) {
        if water.is_empty() {
            return;
        }
        drape(
            water,
            bounds,
            if near { CELL_M } else { 8.0 * CELL_M },
            |t| {
                let t = t.map(|p| Vertex {
                    at: [p[0], self.level(p), p[1]],
                    normal: [0.0, 1.0, 0.0],
                    uv: p,
                    color: SHALLOW,
                });
                if near {
                    block.both(Surface::Water, Surface::Water, t);
                } else {
                    block.draw(Surface::Water, t);
                }
            },
        );
        for ring in water.iter().flatten() {
            let points: Vec<P2> = ring.iter().map(|p| poly::p2(*p)).collect();
            self.wall(&points, bounds, terrain, decks, near, block);
        }
    }

    /// The wall along one outline, whose water is on the left in (x, z) axes, which
    /// is where `right` points.
    fn wall(
        &self,
        ring: &[P2],
        bounds: &Rect,
        terrain: &Terrain,
        decks: &Decks,
        near: bool,
        block: &mut BlockBuilder,
    ) {
        let n = ring.len();
        let on_border = |a: P2, b: P2| {
            (0..2).any(|k| {
                let on = |v: f64| (a[k] - v).abs() < 1e-3 && (b[k] - v).abs() < 1e-3;
                on(bounds.min[k]) || on(bounds.max[k])
            })
        };
        // Away from the water, square to the bend.
        let out_of = |k: usize| {
            let side = |a: P2, b: P2| right(unit(sub(a, b)));
            let (before, here, after) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
            match (on_border(before, here), on_border(here, after)) {
                (true, _) => side(here, after),
                (_, true) => side(before, here),
                _ => {
                    let (a, b) = (side(before, here), side(here, after));
                    let half = add(a, b);
                    let long = (half[0] * a[0] + half[1] * a[1]).max(0.5);
                    mul(half, 1.0 / long)
                }
            }
        };
        let mut along = 0.0;
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let long = dist(a, b);
            if on_border(a, b) || long < 1e-6 || self.is_mouth(lerp(a, b, 0.5)) {
                continue;
            }
            let face = right(unit(sub(a, b)));
            let outs = [out_of(i), out_of((i + 1) % n)];
            let cuts = if near {
                terrain.crossings(a, b)
            } else {
                vec![0.0, 1.0]
            };
            for w in cuts.windows(2) {
                let p = [w[0], w[1]].map(|t| lerp(a, b, t));
                let back = [0, 1].map(|k| add(p[k], mul(lerp(outs[0], outs[1], w[k]), THICK_M)));
                let u = [w[0], w[1]].map(|t| along + t * long);
                let bank = p.map(|q| terrain.height(q) + KERB_M);
                let low = p.map(|q| self.level(q) - 0.3);
                // A bridge has its own.
                let bare = !near || decks.covers(lerp(p[0], p[1], 0.5), 0.4);
                let top = bank.map(|h| if bare { h } else { h + PARAPET_M });
                let mut sheet = |at: [[f64; 3]; 4], normal: [f64; 3], v: [f64; 4]| {
                    let corner = |k: usize| Vertex {
                        at: at[k],
                        normal,
                        uv: [u[usize::from(k == 1 || k == 2)], v[k]],
                        color: WHITE,
                    };
                    for t in quad([corner(0), corner(1), corner(2), corner(3)]) {
                        if near {
                            block.both(Surface::Concrete, Surface::Concrete, t);
                        } else {
                            block.draw(Surface::Concrete, t);
                        }
                    }
                };
                let up = |q: P2, h: f64| [q[0], h, q[1]];
                sheet(
                    [
                        up(p[0], low[0]),
                        up(p[1], low[1]),
                        up(p[1], top[1]),
                        up(p[0], top[0]),
                    ],
                    [-face[0], 0.0, -face[1]],
                    [low[0] - top[0], low[1] - top[1], 0.0, 0.0],
                );
                if !bare {
                    sheet(
                        [
                            up(p[0], top[0]),
                            up(p[1], top[1]),
                            up(back[1], top[1]),
                            up(back[0], top[0]),
                        ],
                        [0.0, 1.0, 0.0],
                        [0.0, 0.0, THICK_M, THICK_M],
                    );
                    let foot = [0, 1].map(|k| bank[k] - 0.3);
                    sheet(
                        [
                            up(back[0], foot[0]),
                            up(back[1], foot[1]),
                            up(back[1], top[1]),
                            up(back[0], top[0]),
                        ],
                        [face[0], 0.0, face[1]],
                        [-1.15, -1.15, 0.0, 0.0],
                    );
                }
            }
            along += long;
        }
    }
}
