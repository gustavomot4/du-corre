//! Where the map ends. Beyond the last block the city goes on for one more, only
//! as it looks from afar, and between the buildings of the edge every way out is
//! closed: hoardings and cones across the streets, walls across the lots.

use std::collections::BTreeMap;

use dc_world::{BLANK, BlockId, Prop, PropKind, Surface};

use crate::buildings::{Buildings, Kind};
use crate::decks::Decks;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, Rect, Region, add, dist, draw, hash, inside, lerp, mul, yaw_of};
use crate::ground::Partition;
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::poly;
use crate::terrain::Terrain;

/// The walls stand this far inside, so that they belong to a block of the map.
const INSIDE_M: f64 = 1.0;
const STEP_M: f64 = 2.0;
/// Pieces follow the ground, m.
const PIECE_M: f64 = 4.0;
const FOOT_M: f64 = 0.6;
/// What stops a car stops it from any height it may jump to.
const SOLID_M: f64 = 6.0;
const HOARDING_M: f64 = 2.3;
const CONES_BEFORE_M: f64 = 2.2;
const CONE_EVERY_M: f64 = 2.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum What {
    Building,
    Street,
    Lot,
}

struct Stretch {
    from: P2,
    to: P2,
    /// Towards the map.
    inward: P2,
    what: What,
    luck: u64,
    /// Where the cones before it stand.
    cones: Vec<P2>,
    /// The bridge it closes, instead of the ground.
    deck: Option<usize>,
}

pub struct Border {
    stretches: BTreeMap<(i32, i32), Vec<Stretch>>,
}

pub struct Around<'a> {
    pub region: Region,
    /// In the order of `region.blocks()`.
    pub parts: &'a [Partition],
    pub houses: &'a Buildings,
    pub decks: &'a Decks,
}

/// Buildings that stand across the edge belong to the map: whoever drives into
/// them finds a wall. Those of a neighbour come with the neighbour.
pub fn bring_in(
    by_block: &mut BTreeMap<(i32, i32), Vec<usize>>,
    houses: &Buildings,
    region: Region,
) {
    let mut moved: Vec<((i32, i32), usize)> = Vec::new();
    for (home, bodies) in by_block.iter_mut() {
        let home = BlockId {
            x: home.0,
            z: home.1,
        };
        if region.has(home) || region.is_open(home) {
            continue;
        }
        bodies.retain(|i| {
            let corners = houses.bodies[*i].rings.iter().flatten();
            let inner = corners
                .map(|p| BlockId::containing(p[0] as f32, p[1] as f32))
                .find(|id| region.has(*id) || region.is_open(*id))
                .filter(|id| region.has(*id));
            if let Some(id) = inner {
                moved.push(((id.x, id.z), *i));
            }
            inner.is_none()
        });
    }
    for (id, body) in moved {
        by_block.entry(id).or_default().push(body);
    }
}

impl Border {
    pub fn find(around: &Around) -> Self {
        let mut stretches = BTreeMap::new();
        for (id, part) in around.region.blocks().zip(around.parts) {
            let rect = Region::one(id).rect();
            let roads: Vec<(Rect, Vec<Vec<P2>>)> = [&part.road, &part.cycle_road]
                .into_iter()
                .flatten()
                .map(|s| (poly::bounds(s), poly::to_rings(s)))
                .collect();
            let judge = |p: P2| {
                if around.houses.blocked(p, 0.0) {
                    What::Building
                } else if roads
                    .iter()
                    .any(|(b, rings)| b.contains(p) && inside(p, rings))
                {
                    What::Street
                } else {
                    What::Lot
                }
            };
            let mut mine = Vec::new();
            for side in sides(id, &rect) {
                let open = around.region.is_open(side.beyond);
                if around.region.has(side.beyond) || open && around.region.shut.is_empty() {
                    continue;
                }
                let closed = |p: P2| !open || around.region.shut.iter().any(|r| r.contains(p));
                let length = dist(side.a, side.b);
                let n = (length / STEP_M).round() as usize;
                let at = |k: usize| lerp(side.a, side.b, k as f64 / n as f64);
                let middle = |k: usize| lerp(at(k), at(k + 1), 0.5);
                let seen: Vec<Option<What>> = (0..n)
                    .map(|k| closed(middle(k)).then(|| judge(middle(k))))
                    .collect();
                for (i, deck) in around.decks.list.iter().enumerate() {
                    let over: Vec<usize> = (0..n)
                        .filter(|k| closed(middle(*k)) && deck.near(middle(*k), 0.4))
                        .collect();
                    if let (Some(first), Some(last)) = (over.first(), over.last()) {
                        mine.push(Stretch {
                            from: at(*first),
                            to: at(last + 1),
                            inward: side.inward,
                            what: What::Street,
                            luck: hash(i as u64),
                            cones: Vec::new(),
                            deck: Some(i),
                        });
                    }
                }
                let mut k = 0;
                while k < n {
                    let run = seen[k..].iter().take_while(|w| **w == seen[k]).count();
                    if let Some(what) = seen[k].filter(|w| *w != What::Building) {
                        let (from, to) = (at(k), at(k + run));
                        let luck = hash(from[0].to_bits() ^ hash(from[1].to_bits()));
                        let mut cones = Vec::new();
                        if what == What::Street {
                            cones = cones_before(from, to, side.inward, luck);
                            // Each with the whole foot on the carriageway.
                            cones.retain(|p| {
                                [[0.0, 0.0], [0.3, 0.0], [-0.3, 0.0], [0.0, 0.3], [0.0, -0.3]]
                                    .iter()
                                    .all(|by| judge(add(*p, *by)) == What::Street)
                            });
                        }
                        mine.push(Stretch {
                            from,
                            to,
                            inward: side.inward,
                            what,
                            luck,
                            cones,
                            deck: None,
                        });
                    }
                    k += run;
                }
            }
            if !mine.is_empty() {
                stretches.insert((id.x, id.z), mine);
            }
        }
        Self { stretches }
    }

    /// Metres of street and of anything else that were closed.
    pub fn length(&self) -> [f64; 2] {
        [What::Street, What::Lot].map(|what| {
            let of = |s: &&Stretch| s.what == what;
            let all = self.stretches.values().flatten().filter(of);
            all.map(|s| dist(s.from, s.to)).sum()
        })
    }

    /// The cones before each hoarding.
    pub fn warn(&self, terrain: &Terrain, props: &mut BTreeMap<(i32, i32), Vec<Prop>>) {
        for (id, stretches) in &self.stretches {
            let corner = Region::one(BlockId { x: id.0, z: id.1 }).rect().min;
            for s in stretches {
                for p in &s.cones {
                    props.entry(*id).or_default().push(Prop {
                        kind: PropKind::Cone,
                        position: [
                            (p[0] - corner[0]) as f32,
                            terrain.height(*p) as f32,
                            (p[1] - corner[1]) as f32,
                        ],
                        yaw: yaw_of(s.inward),
                        scale: 1.0,
                        labels: BLANK,
                        phase: None,
                    });
                }
            }
        }
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, decks: &Decks, block: &mut BlockBuilder) {
        for s in self.stretches.get(&(id.x, id.z)).into_iter().flatten() {
            s.emit(terrain, decks, block);
        }
    }
}

fn cones_before(from: P2, to: P2, inward: P2, luck: u64) -> Vec<P2> {
    let n = (dist(from, to) / CONE_EVERY_M).floor() as usize;
    (0..n)
        .map(|k| {
            let before = CONES_BEFORE_M + 0.5 * draw(luck, 20 + k as u64);
            let on_line = lerp(from, to, (k as f64 + 0.5) / n as f64);
            add(on_line, mul(inward, before))
        })
        .collect()
}

struct Side {
    a: P2,
    b: P2,
    inward: P2,
    beyond: BlockId,
}

/// The four sides of a block, a little inside of it.
fn sides(id: BlockId, rect: &Rect) -> [Side; 4] {
    let (min, max) = (
        rect.min.map(|v| v + INSIDE_M),
        rect.max.map(|v| v - INSIDE_M),
    );
    let side = |a: P2, b: P2, inward: P2| Side {
        a,
        b,
        inward,
        beyond: BlockId {
            x: id.x - inward[0] as i32,
            z: id.z - inward[1] as i32,
        },
    };
    // Up to the outline itself at both ends, or there would be a gap between
    // the wall of this block and that of the next.
    let (x, z) = ([rect.min[0], rect.max[0]], [rect.min[1], rect.max[1]]);
    [
        side([x[0], min[1]], [x[1], min[1]], [0.0, 1.0]),
        side([x[0], max[1]], [x[1], max[1]], [0.0, -1.0]),
        side([min[0], z[0]], [min[0], z[1]], [1.0, 0.0]),
        side([max[0], z[0]], [max[0], z[1]], [-1.0, 0.0]),
    ]
}

impl Stretch {
    fn emit(&self, terrain: &Terrain, decks: &Decks, block: &mut BlockBuilder) {
        let (trim, detail, tall, thick) = match self.what {
            What::Street => (Trim::Hoarding, 0, HOARDING_M, 0.05),
            _ => {
                let kinds = [Trim::Plaster, Trim::Blocks, Trim::Brick, Trim::Plaster];
                let trim = kinds[(self.luck % 4) as usize];
                let tall = 2.5 + 0.9 * draw(self.luck, 1);
                (trim, (self.luck >> 9) as u8, tall, 0.18)
            }
        };
        let color = paint((self.luck >> 17) as u8, trim, detail, Kind::Industrial);
        let length = dist(self.from, self.to);
        let n = (length / PIECE_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let along = [k, k + 1].map(|k| k as f64 / n as f64);
            let [a, b] = along.map(|t| lerp(self.from, self.to, t));
            let ground = [a, b].map(|p| match self.deck {
                Some(i) => decks.top(i, p),
                None => terrain.height(p),
            });
            let wall = |out: f64, facing: f64, from: f64, to: f64| Wall {
                a: add(a, mul(self.inward, out)),
                b: add(b, mul(self.inward, out)),
                bottom: ground.map(|g| g + from),
                top: ground.map(|g| g + to),
                normal: mul(self.inward, facing),
                u: along.map(|t| t * length),
                v0: ground,
                color,
            };
            let half = thick / 2.0;
            for facing in [1.0, -1.0] {
                for t in wall(half * facing, facing, -FOOT_M, tall).triangles() {
                    block.draw(Surface::Trim, t);
                }
                for t in wall(half * facing, facing, -FOOT_M, SOLID_M).triangles() {
                    block.collide(Surface::Concrete, t);
                }
            }
            let top = |p: P2, g: f64, side: f64, u: f64| {
                let q = add(p, mul(self.inward, half * side));
                Vertex {
                    at: [q[0], g + tall, q[1]],
                    normal: [0.0, 1.0, 0.0],
                    uv: [u, tall + half * (1.0 - side)],
                    color,
                }
            };
            let u = along.map(|t| t * length);
            for t in quad([
                top(a, ground[0], 1.0, u[0]),
                top(b, ground[1], 1.0, u[1]),
                top(b, ground[1], -1.0, u[1]),
                top(a, ground[0], -1.0, u[0]),
            ]) {
                block.draw(Surface::Trim, t);
            }
        }
    }
}
