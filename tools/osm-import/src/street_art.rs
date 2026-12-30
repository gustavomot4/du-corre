//! Paintings on the walls along a pavement, from the ground to the top: original ones,
//! drawn in `street_art.gdshaderinc`. Which streets have them is in `madalena.rs`.

use std::collections::BTreeMap;

use dc_world::{BlockId, Surface};

use crate::buildings::Buildings;
use crate::dressing::Trim;
use crate::geo::{P2, add, dist, dot, draw, hash, lerp, mul, right, sub, unit};
use crate::ground::KERB_M;
use crate::madalena;
use crate::mesh::{BlockBuilder, Wall};
use crate::streets::Network;
use crate::terrain::Terrain;
use crate::yards::Yards;

/// How many there are: `STREET_ART` of street_art.gdshaderinc.
const PICTURES: usize = 10;
/// The one with nothing but street tags.
const TAGS: usize = 2;
/// The least width of each beside its height; the narrow walls get the others.
const LEAST: [f64; PICTURES] = [1.7, 0.95, 0.0, 1.6, 1.8, 1.0, 1.9, 0.0, 1.2, 0.8];
/// The same one is not seen twice from one place, m.
const APART_M: f64 = 34.0;
/// Width aimed at, m, and the least that is painted.
const WIDE_M: f64 = 8.5;
const LEAST_M: f64 = 0.9;
/// Off the wall, and below the ground.
const OFF_M: f64 = 0.03;
const FOOT_M: f64 = 0.12;
/// Of a tall building only the foot is painted, m.
const WHOLE_M: f64 = 8.0;
const REACH_M: f64 = 5.5;
/// Over the pavement, what a shop takes with its sign.
const SHOP_M: f64 = 4.15;
/// Cut this short to follow the ground.
const STEP_M: f64 = 3.0;

/// A wall to paint, from left to right as it is seen.
struct Canvas {
    ends: [P2; 2],
    outward: P2,
    top: Top,
    /// Over the ground: the shops below stay as they are.
    low: f64,
    luck: u64,
}

#[derive(Clone, Copy)]
enum Top {
    /// The same height all along, in the world.
    Flat(f64),
    /// Over the ground, as a garden wall.
    Above(f64),
}

struct Painting {
    ends: [P2; 2],
    outward: P2,
    top: Top,
    low: f64,
    tall: f64,
    which: usize,
    luck: u64,
}

pub struct StreetArt(BTreeMap<(i32, i32), Vec<Painting>>);

impl StreetArt {
    pub fn build(net: &Network, houses: &Buildings, yards: &Yards, terrain: &Terrain) -> Self {
        let mut walls: Vec<Canvas> = Vec::new();
        for (i, body) in houses.bodies.iter().enumerate() {
            let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
            if body.floating || body.landmark.is_some() || !madalena::is_near(middle) {
                continue;
            }
            for side in houses.sides(i, net) {
                let at = lerp(side.p, side.q, 0.5);
                if madalena::is_painted(net, Some(body.seed), at, side.outward) {
                    let ground = terrain.height(at) + KERB_M;
                    let whole = body.top - ground < WHOLE_M || side.shop.is_some();
                    walls.push(Canvas {
                        ends: [side.p, side.q],
                        outward: side.outward,
                        top: Top::Flat(if whole { body.top } else { ground + REACH_M }),
                        low: if side.shop.is_some() { SHOP_M } else { 0.0 },
                        luck: hash(body.seed ^ (at[0] * 8.0) as i64 as u64),
                    });
                }
            }
        }
        for (ends, outward, height, luck) in yards.canvases() {
            walls.push(Canvas {
                ends,
                outward,
                top: Top::Above(height),
                low: 0.0,
                luck,
            });
        }
        walls.sort_by(|a, b| {
            let at = |c: &Canvas| (c.ends[0][0], c.ends[0][1]);
            at(a)
                .partial_cmp(&at(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut out: BTreeMap<(i32, i32), Vec<Painting>> = BTreeMap::new();
        let mut done: Vec<(P2, usize)> = Vec::new();
        for wall in walls {
            let [a, b] = wall.ends;
            let ends = if dot(right(sub(b, a)), wall.outward) > 0.0 {
                [a, b]
            } else {
                [b, a]
            };
            let length = dist(a, b);
            if length < LEAST_M {
                continue;
            }
            let n = (length / WIDE_M).round().max(1.0) as usize;
            for k in 0..n {
                let part = [k, k + 1].map(|k| lerp(ends[0], ends[1], k as f64 / n as f64));
                let at = lerp(part[0], part[1], 0.5);
                let ground = terrain.height(at) + KERB_M;
                let tall = match wall.top {
                    Top::Flat(y) => y - ground - wall.low,
                    Top::Above(h) => h,
                };
                if tall < 1.2 || wall.low > 0.0 && tall > 9.0 {
                    continue;
                }
                let luck = hash(wall.luck ^ k as u64);
                let shape = length / n as f64 / tall;
                let which = choose(luck, shape, at, &done);
                done.push((at, which));
                let id = BlockId::containing(at[0] as f32, at[1] as f32);
                out.entry((id.x, id.z)).or_default().push(Painting {
                    ends: part,
                    outward: wall.outward,
                    top: wall.top,
                    low: wall.low,
                    tall,
                    which,
                    luck,
                });
            }
        }
        Self(out)
    }

    pub fn count(&self) -> usize {
        self.0.values().map(Vec::len).sum()
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        for p in self.0.get(&(id.x, id.z)).into_iter().flatten() {
            p.emit(terrain, block);
        }
    }
}

/// One that fits the wall and is not to be seen beside it yet.
fn choose(luck: u64, shape: f64, at: P2, done: &[(P2, usize)]) -> usize {
    let away = |which: usize| {
        let same = done.iter().filter(|(_, w)| *w == which);
        same.map(|(p, _)| dist(*p, at)).fold(f64::MAX, f64::min)
    };
    let fits = (0..PICTURES).filter(|w| LEAST[*w] <= shape);
    // The nearest twin counts first, up to a distance; then chance. Bare tags are
    // for where nothing else fits.
    let good = |w: usize| {
        let bare = if w == TAGS { APART_M * 0.7 } else { 0.0 };
        away(w).min(APART_M) + 8.0 * draw(luck, w as u64) - bare
    };
    fits.max_by(|a, b| good(*a).total_cmp(&good(*b)))
        .unwrap_or(TAGS)
}

impl Painting {
    fn emit(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        let [a, b] = self.ends.map(|p| add(p, mul(self.outward, OFF_M)));
        let across = dist(a, b);
        // Seed and picture share a number; the size takes the place of the rest.
        let luck = (draw(self.luck, 40) * 16.0) as u8;
        let color = [
            (self.tall * 16.0).round().clamp(1.0, 255.0) as u8,
            Trim::StreetArt as u8,
            self.which as u8 + luck * 16,
            (across * 16.0).round().clamp(1.0, 255.0) as u8,
        ];
        let ground = |p: P2| terrain.height(p) + KERB_M;
        let middle = ground(lerp(a, b, 0.5));
        let normal = right(unit(sub(b, a)));
        let n = (across / STEP_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let t = [k, k + 1].map(|k| k as f64 / n as f64);
            let ends = t.map(|t| lerp(a, b, t));
            let floor = ends.map(ground);
            let (top, v0) = match self.top {
                Top::Flat(y) => ([y; 2], [middle + self.low; 2]),
                Top::Above(h) => (floor.map(|f| f + h), floor),
            };
            let wall = Wall {
                a: ends[0],
                b: ends[1],
                bottom: if self.low > 0.0 {
                    [middle + self.low; 2]
                } else {
                    floor.map(|f| f - FOOT_M)
                },
                top,
                normal,
                u: t.map(|t| t * across),
                v0,
                color,
            };
            for t in wall.triangles() {
                block.draw(Surface::Trim, t);
            }
        }
    }
}
