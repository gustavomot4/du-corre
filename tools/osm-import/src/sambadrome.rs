//! The Sambódromo do Anhembi: the runway where the samba schools go by, the
//! stands of Oscar Niemeyer on both its sides and the yard around them, up to
//! the fence. `docs/marginal-tiete.md` has the measures and where they come from.

mod around;
mod monument;
pub mod shapes;
mod stands;

use std::collections::HashSet;

use dc_world::{BlockId, Place, PlaceKind, PlaceMap, PropKind, Surface};

use crate::autodrome::kit::{Built, Floor, Kit, Part, Spot, Tone, look};
use crate::geo::{P2, Rect, Region, add, dist, dot, inside, mul, project, right, sub, unit};
use crate::ground::{KERB_M, Partition, drape, vertex};
use crate::mesh::BlockBuilder;
use crate::osm::Osm;
use crate::poly::{self, Shapes};
use crate::terrain::{CELL_M, Terrain};
use around::{Gate, RUNWAY_HALF_M};
use shapes::Site;

const NAME: &str = "Sambódromo do Anhembi";
/// The western end of the stands, on the middle of the runway, and the way of it.
const START: P2 = [730.0, -4986.45];
const WAY: P2 = [1.0, -0.0229];
/// `a` of paint that is done again every year.
const FRESH: u8 = 254;

/// The fence, from the corner by Avenida Olavo Fontoura and the bridge of Casa
/// Verde, clockwise as the map is seen.
const SITE: [P2; 11] = [
    [640.0, -5047.0],
    [800.0, -5048.5],
    [1040.0, -5052.0],
    [1180.0, -5055.5],
    [1290.0, -5074.0],
    [1400.0, -5094.0],
    [1452.0, -5078.0],
    [1449.0, -4882.0],
    [1200.0, -4897.5],
    [1000.0, -4929.0],
    [640.0, -4965.0],
];
/// The gates: near what point of the fence, the sector it leads to and whether a
/// car goes through.
const GATES: [(P2, &str, bool); 19] = [
    ([690.0, -5047.5], "", true),
    ([752.0, -5048.0], "F 17", false),
    ([796.0, -5048.5], "F 18", false),
    ([862.0, -5049.0], "G 21", false),
    ([930.0, -5050.0], "H 23", false),
    ([968.0, -5051.0], "H 24", false),
    ([1064.0, -5052.6], "I 26", false),
    ([1112.0, -5053.8], "I 27", false),
    ([1192.0, -5057.0], "J 28", false),
    ([1236.0, -5065.0], "J 29", false),
    ([1451.0, -5002.8], "", true),
    ([1236.0, -4895.3], "A 2", false),
    ([1184.0, -4900.0], "A 3", false),
    ([1126.0, -4909.0], "B 5", false),
    ([1052.0, -4920.8], "B 7", false),
    ([946.0, -4934.5], "C 10", false),
    ([862.0, -4942.8], "D 12", false),
    ([768.0, -4952.2], "E 15", false),
    ([640.0, -4984.4], "", true),
];
/// The strip of grass and trees inside the fence.
const LAWN_M: f64 = 7.5;
/// The runway, with the yards where a school gathers and where it leaves.
const RUNWAY: P2 = [-92.0, 724.0];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    Runway,
    Yard,
    Lawn,
    Paint([u8; 4]),
}

pub struct Sambadrome {
    layers: Vec<(Look, Shapes)>,
    site: Vec<Vec<P2>>,
    blocks: HashSet<(i32, i32)>,
}

fn way() -> P2 {
    unit(WAY)
}

fn place(p: P2) -> P2 {
    add(START, add(mul(way(), p[0]), mul(right(way()), p[1])))
}

/// Metres along the runway and across it.
fn measure(p: P2) -> P2 {
    let d = sub(p, START);
    [dot(d, way()), dot(d, right(way()))]
}

fn band(u: P2, v: P2) -> Shapes {
    let corners = [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]];
    vec![poly::piece(&corners.map(place))]
}

impl Sambadrome {
    /// The place, if this part of the city has all of it.
    pub fn within(region: Region) -> Option<Self> {
        let site = vec![SITE.to_vec()];
        let whole = poly::from_rings(&site);
        let near = Rect::around(site[0].iter());
        let [a, b] = [near.min, near.max].map(|p| BlockId::containing(p[0] as f32, p[1] as f32));
        let blocks: HashSet<(i32, i32)> = (a.x..=b.x)
            .flat_map(|x| (a.z..=b.z).map(move |z| (x, z)))
            .collect();
        if !blocks.iter().all(|&(x, z)| region.has(BlockId { x, z })) {
            return None;
        }
        let half = RUNWAY_HALF_M;
        let mut paint = Vec::new();
        let white = [225, 225, 218, FRESH];
        let yellow = [226, 148, 10, FRESH];
        for v in [[-half, 0.12 - half], [half - 0.12, half]] {
            paint.push((Look::Paint(white), band([0.0, 519.7], v)));
        }
        for u in [0.0, 519.7] {
            paint.push((Look::Paint(yellow), band([u - 0.4, u + 0.4], [-half, half])));
        }
        let mut lawns = poly::subtract(&whole, &poly::offset(&whole, -LAWN_M));
        for (at, _, wide) in GATES {
            let [u, v] = measure(at);
            let half = if wide { 6.4 } else { 3.2 };
            let reach = LAWN_M + 4.0;
            lawns = poly::subtract(&lawns, &band([u - half, u + half], [v - reach, v + reach]));
        }
        let mut layers = paint;
        layers.push((Look::Runway, band(RUNWAY, [-half, half])));
        layers.push((Look::Lawn, lawns));
        layers.push((Look::Yard, whole.clone()));
        // What comes first is on top; none lies under another.
        let mut above: Shapes = Vec::new();
        for (_, shapes) in &mut layers {
            let mine = poly::intersect(&poly::subtract(shapes, &above), &whole);
            above = poly::join(&above, &mine);
            *shapes = mine;
        }
        Some(Self {
            layers,
            site,
            blocks,
        })
    }

    pub fn has(&self, id: BlockId) -> bool {
        self.blocks.contains(&(id.x, id.z))
    }

    /// Takes away the stands and the streets the map draws inside the fence.
    pub fn clear(&self, osm: &mut Osm) {
        osm.areas.retain(|a| {
            let Some(ring) = a.rings.first() else {
                return true;
            };
            let within = ring.iter().filter(|p| self.holds(**p)).count();
            within * 2 < ring.len()
        });
        let gone: HashSet<i64> = osm
            .nodes
            .iter()
            .filter(|n| self.holds(n.at))
            .map(|n| n.id)
            .collect();
        let mut kept = Vec::with_capacity(osm.ways.len());
        for way in std::mem::take(&mut osm.ways) {
            if way.tags.has("power") || !way.nodes.iter().any(|n| gone.contains(n)) {
                kept.push(way);
                continue;
            }
            for run in way.nodes.split(|n| gone.contains(n)) {
                if run.len() > 1 {
                    kept.push(crate::osm::Way {
                        nodes: run.to_vec(),
                        ..way.clone()
                    });
                }
            }
        }
        osm.ways = kept;
    }

    /// The ground of the city stops at the fence.
    pub fn cut(&self, part: &Partition) -> Partition {
        part.without(&poly::from_rings(&self.site))
    }

    /// Level inside, and as the city has it at the fence.
    pub fn shape(&self, terrain: &mut Terrain) {
        const EDGE_M: f64 = 14.0;
        let level = self.level(terrain);
        let nodes: Vec<_> = terrain
            .nodes_in(&Rect::around(self.site[0].iter()))
            .collect();
        for (i, j) in nodes {
            let p = terrain.node(i, j);
            if !self.holds(p) {
                continue;
            }
            let share = smooth(self.inside_by(p) / EDGE_M);
            let k = j * terrain.nx + i;
            terrain.heights[k] += (level - terrain.heights[k]) * share;
        }
    }

    fn level(&self, terrain: &Terrain) -> f64 {
        let mut all: Vec<f64> = (0..=40)
            .map(|k| terrain.height(place([f64::from(k) * 13.0, 0.0])))
            .collect();
        all.sort_by(f64::total_cmp);
        all[all.len() / 2]
    }

    fn inside_by(&self, p: P2) -> f64 {
        let ring = &self.site[0];
        (0..ring.len())
            .map(|k| project(p, ring[k], ring[(k + 1) % ring.len()]).1)
            .fold(f64::MAX, f64::min)
    }

    pub fn build(&self, terrain: &Terrain) -> Built {
        let mut kit = Kit::new(terrain, self);
        let spot = Spot {
            at: START,
            y: self.level(terrain) + KERB_M,
            ahead: way(),
        };
        let mut site = Site {
            kit: &mut kit,
            spot,
        };
        stands::build(&mut site);
        monument::build(&mut site);
        around::build(&mut site);
        let line: Vec<P2> = SITE.iter().chain(&SITE[..1]).map(|p| measure(*p)).collect();
        around::fence(&mut site, &line, &gates());
        Self::lamps(&mut site);
        kit.finish()
    }

    /// The masts that light the yard, behind the stands and at both ends.
    fn lamps(site: &mut Site) {
        const PLACES: [P2; 14] = [
            [-62.0, -36.0],
            [-62.0, -10.5],
            [40.0, -45.0],
            [130.0, -46.0],
            [215.0, -47.0],
            [430.0, -40.0],
            [500.0, -42.0],
            [40.0, 31.0],
            [130.0, 38.0],
            [215.0, 43.0],
            [480.0, 60.0],
            [560.0, 40.0],
            [640.0, -40.0],
            [640.0, 40.0],
        ];
        for p in PLACES {
            let at = place(p);
            let y = site.kit.ground(at);
            site.kit.prop(PropKind::Mast, at, y, 0.0, 1.0);
        }
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
        let bounds = Region::one(id).rect();
        let square = poly::rect(&bounds);
        let cell = if near { CELL_M } else { 8.0 * CELL_M };
        for (kind, shapes) in &self.layers {
            // Paint does not show from afar.
            if !near && matches!(kind, Look::Paint(_)) {
                continue;
            }
            let mine = poly::intersect(shapes, &square);
            let (drawn, solid) = match kind {
                Look::Runway => (Surface::Venue, Surface::Asphalt),
                Look::Yard => (Surface::Venue, Surface::Lot),
                Look::Lawn => (Surface::Grass, Surface::Grass),
                Look::Paint(_) => (Surface::Marking, Surface::Asphalt),
            };
            drape(&mine, &bounds, cell, |t| {
                let t = t.map(|p| {
                    let mut v = vertex(terrain, p, KERB_M);
                    match kind {
                        Look::Paint(color) => v.color = *color,
                        Look::Lawn => {}
                        Look::Runway | Look::Yard => {
                            let detail = if *kind == Look::Runway { 1 } else { 2 };
                            v.uv = measure(p);
                            v.color = look(Part::Floor, detail, Tone::Grey);
                        }
                    }
                    v
                });
                if near {
                    block.both(drawn, solid, t);
                } else {
                    block.draw(drawn, t);
                }
            });
        }
    }

    /// What the ground of the city leaves out from afar.
    pub fn hole(&self, id: BlockId, water: &Shapes) -> Shapes {
        let square = poly::rect(&Region::one(id).rect());
        poly::join(
            water,
            &poly::intersect(&poly::from_rings(&self.site), &square),
        )
    }

    pub fn mark(&self, map: &mut PlaceMap) {
        let [x, z] = place([260.0, 0.0]);
        map.places.retain(|p| {
            let at = p.at.map(f64::from);
            !(p.kind == PlaceKind::Landmark && self.holds(at)) || dist(at, [x, z]) < 1.0
        });
        map.places.push(Place {
            kind: PlaceKind::Landmark,
            name: NAME.to_owned(),
            at: [x.round() as f32, z.round() as f32],
        });
    }
}

impl Floor for Sambadrome {
    fn holds(&self, p: P2) -> bool {
        inside(p, &self.site)
    }

    fn is_driven(&self, p: P2) -> bool {
        measure(p)[1].abs() < RUNWAY_HALF_M + 0.6
    }

    fn step(&self, _: P2) -> f64 {
        KERB_M
    }
}

/// The gates by how far along the fence they are.
fn gates() -> Vec<Gate> {
    let near = |at: P2| {
        let mut best = (f64::MAX, 0.0);
        let mut from = 0.0;
        for k in 0..SITE.len() {
            let (a, b) = (SITE[k], SITE[(k + 1) % SITE.len()]);
            let (t, d) = project(at, a, b);
            if d < best.0 {
                best = (d, from + t * dist(a, b));
            }
            from += dist(a, b);
        }
        best.1
    };
    GATES
        .iter()
        .map(|&(at, label, wide)| Gate {
            at: near(at),
            label,
            wide,
        })
        .collect()
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
