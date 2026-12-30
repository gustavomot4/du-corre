//! Ponte Governador Orestes Quércia, the small cable-stayed bridge of the
//! Marginal Tietê: one curved carriageway from Avenida do Estado over the
//! expressway and the river, hung from a mast of two legs that lean towards each
//! other. Its measures are in docs/marginal-tiete.md, with what is estimated.

use dc_world::BlockId;

use crate::autodrome::kit::{Built, Floor, Kit, Part, Spot, Tone, look};
use crate::decks::Decks;
use crate::geo::{P2, add, dist, mul, right, unit};
use crate::mesh::BlockBuilder;
use crate::sambadrome::shapes::Site;
use crate::stayed::{Line, Stay};
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// In the order of the traffic.
const WAYS: [i64; 2] = [228_166_986, 1_189_678_817];
/// Between the expressway and Avenida do Estado.
const MAST: P2 = [1924.0, -4646.0];
/// Of the deck there, towards the south.
const AHEAD: P2 = [0.6026, 0.798];
/// The road over the foot of the mast.
const ROAD_M: f64 = 9.6;
const TALL_M: f64 = 66.0;
/// From the middle of the road to the outer face of a leg: foot and top.
const OUTER_M: P2 = [13.0, 5.4];
/// How thick a leg is across the road, and how deep along it: foot and top.
const THICK_M: P2 = [2.5, 1.8];
const DEEP_M: P2 = [4.2, 2.8];
/// No pillars under the deck this near the mast, against the traffic and with it.
const SPAN_M: P2 = [112.0, 152.0];
const STAYS: usize = 20;
/// Along the deck, the first stay and from one to the next, on the same two sides.
const FIRST_M: P2 = [17.0, 18.0];
const EVERY_M: P2 = [4.7, 6.6];
const ANCHORS_M: P2 = [47.5, 64.0];

fn mix(v: P2, w: f64) -> f64 {
    v[0] + (v[1] - v[0]) * (w / TALL_M).clamp(0.0, 1.0)
}

/// What the profile of the deck has to pass through at the mast.
pub fn wanted(e: &Edge) -> Option<(f64, f64)> {
    if !WAYS.contains(&e.way) {
        return None;
    }
    let (s, d) = e.nearest(MAST);
    (d < 12.0).then_some((s, ROAD_M))
}

pub fn hangs(e: &Edge, p: P2) -> bool {
    let south = dist(p, add(MAST, mul(AHEAD, 60.0))) < dist(p, add(MAST, mul(AHEAD, -60.0)));
    WAYS.contains(&e.way) && dist(p, MAST) < SPAN_M[usize::from(!south)]
}

pub fn foot(terrain: &Terrain) -> f64 {
    terrain.height(MAST)
}

/// Whether a point of the plan is inside one of the feet.
pub fn stands_on(p: P2) -> bool {
    [-1.0, 1.0].iter().any(|side| {
        let leg = add(MAST, mul(right(unit(AHEAD)), side * (OUTER_M[0] - 1.2)));
        dist(p, leg) < 3.2
    })
}

/// No fence around it, and nothing is raised.
pub struct Open;

impl Floor for Open {
    fn holds(&self, _: P2) -> bool {
        true
    }

    fn is_driven(&self, _: P2) -> bool {
        false
    }

    fn step(&self, _: P2) -> f64 {
        0.0
    }
}

pub struct Quercia {
    mast: Built,
    stays: Vec<Stay>,
}

impl Quercia {
    pub fn build(net: &Network, decks: &Decks, terrain: &Terrain) -> Option<Self> {
        let line = Line::of(net, &WAYS)?;
        let y = foot(terrain);
        let spot = Spot {
            at: MAST,
            y,
            ahead: unit(AHEAD),
        };
        let mut stays = Vec::new();
        for forwards in [false, true] {
            let way = usize::from(forwards);
            for k in 0..STAYS {
                let far = FIRST_M[way] + EVERY_M[way] * k as f64;
                let Some((p, dir, edge, s)) = line.walk(MAST, far, forwards) else {
                    continue;
                };
                let half = net.edges[edge].at(s).2 + 0.55;
                let road = decks.height(net, terrain, edge, s);
                let up =
                    ANCHORS_M[0] + (ANCHORS_M[1] - ANCHORS_M[0]) * k as f64 / (STAYS - 1) as f64;
                // The traffic comes from the south.
                let u = if forwards { -1.0 } else { 1.0 } * mix(DEEP_M, up) / 2.0;
                for hand in [-1.0, 1.0] {
                    let q = add(p, mul(right(dir), hand * half));
                    // Looking along the traffic the right is the left of the frame.
                    let v = -hand * (mix(OUTER_M, up) - mix(THICK_M, up) / 2.0);
                    stays.push(Stay {
                        deck: [q[0], road + 0.35, q[1]],
                        mast: spot.p(u, v, up),
                    });
                }
            }
        }
        let mut kit = Kit::new(terrain, &Open);
        let mut site = Site {
            kit: &mut kit,
            spot,
        };
        mast(&mut site);
        Some(Self {
            mast: kit.finish(),
            stays,
        })
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        if near {
            self.mast.emit(id, block);
        } else {
            self.mast.emit_far(id, block);
        }
        if id == BlockId::containing(MAST[0] as f32, MAST[1] as f32) {
            for stay in &self.stays {
                stay.emit(near, block);
            }
        }
    }
}

fn mast(site: &mut Site) {
    let concrete = look(Part::Concrete, 0, Tone::White);
    site.kit.far = true;
    let outer = |w: f64| mix(OUTER_M, w);
    let inner = |w: f64| outer(w) - mix(THICK_M, w);
    let cuts = [-2.0, 6.0, 14.0, 26.0, 38.0, 50.0, 58.0, TALL_M];
    for side in [-1.0, 1.0] {
        for w in cuts.windows(2) {
            let deep = mix(DEEP_M, (w[0] + w[1]) / 2.0) / 2.0;
            let line = |f: &dyn Fn(f64) -> f64| [[side * f(w[0]), w[0]], [side * f(w[1]), w[1]]];
            site.rib([-deep, deep], &line(&inner), &line(&outer), concrete);
        }
        let v = [side * inner(TALL_M), side * outer(TALL_M)];
        let v = [v[0].min(v[1]), v[0].max(v[1])];
        let deep = DEEP_M[1] / 2.0;
        site.block([-deep, deep], v, [TALL_M - 0.1, TALL_M], concrete);
        // Its base, and what a car finds.
        let (a, b) = (side * (inner(0.0) - 0.7), side * (outer(0.0) + 0.7));
        let v = [a.min(b), a.max(b)];
        site.block(
            [-3.0, 3.0],
            v,
            [-1.0, 0.7],
            look(Part::Concrete, 0, Tone::Grey),
        );
        for u in [-3.0, 3.0] {
            site.stop([u, a], [u, b], 6.0);
        }
        for v in v {
            site.stop([-3.0, v], [3.0, v], 6.0);
        }
    }
    // Under the road, straight.
    let reach = inner(ROAD_M - 2.5) + 0.3;
    site.block(
        [-1.6, 1.6],
        [-reach, reach],
        [ROAD_M - 3.4, ROAD_M - 1.5],
        concrete,
    );
    // The piece that ties the legs: an arch below and a bowl above.
    const PARTS: i32 = 10;
    let mut low = Vec::new();
    let mut high = Vec::new();
    for k in -PARTS..=PARTS {
        let t = f64::from(k) / f64::from(PARTS);
        let round = 1.0 - (1.0 - t * t).max(0.0).sqrt();
        let (down, up) = (43.0 - 8.0 * round, 46.6 + 7.4 * round);
        low.push([t * (inner(down) + 0.2), down]);
        high.push([t * (inner(up) + 0.2), up]);
    }
    site.rib([-1.25, 1.25], &low, &high, concrete);
    site.kit.far = false;
}
