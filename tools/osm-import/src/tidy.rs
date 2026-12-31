//! Last look at the finished blocks: opens what stands across a carriageway
//! and takes away what and who was put too close to a wall or a kerb.
//!
//! Where ramps, decks and streets share a few metres, each part is right by
//! itself and the wall of one may close the other. The map is searched the way
//! `verify` does, so the two agree on what is wrong.

use std::collections::BTreeSet;

use dc_world::{Block, Company, Gathering, LifeMap, PropKind, StreetGraph};
use rayon::prelude::*;

use crate::geo::{P2, add, mul, right, sub, unit};
use crate::verify::{Probe, Solid, samples};

/// Half of the opening, enough for a car, m.
const OPEN_M: f64 = 1.2;

#[derive(Debug, Default)]
pub struct Tidied {
    pub triangles: usize,
    pub props: usize,
    pub people: usize,
}

/// The corners of a triangle in an order that does not depend on the winding.
type Key = [[u64; 3]; 3];

fn key(t: Solid) -> Key {
    let mut k = t.map(|p| p.map(f64::to_bits));
    k.sort_unstable();
    k
}

/// The longest side, which two halves of a rectangle share.
fn diagonal(t: Solid) -> [[u64; 3]; 2] {
    let long = |a: [f64; 3], b: [f64; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>();
    let sides = [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]];
    let side = sides
        .into_iter()
        .max_by(|a, b| long(a[0], a[1]).total_cmp(&long(b[0], b[1])));
    let mut side = side.unwrap_or(sides[0]).map(|p| p.map(f64::to_bits));
    side.sort_unstable();
    side
}

fn across(probe: &Probe, streets: &StreetGraph) -> Vec<Solid> {
    let found = streets.streets.par_iter().flat_map_iter(|street| {
        let points = samples(probe, std::slice::from_ref(&street.points), 0.0);
        let mut out: Vec<Solid> = Vec::new();
        for w in points.windows(2) {
            let [(a, y0), (b, y1)] = [w[0], w[1]];
            let (Some(h0), Some(h1)) = (probe.floor(a, y0), probe.floor(b, y1)) else {
                continue;
            };
            let ends = [(a, h0.0), (b, h1.0)];
            let shut = probe.wall_between(a, b, h1.0) || probe.kerb_between(ends[0], ends[1]);
            if !shut {
                continue;
            }
            let aside: P2 = right(unit(sub(b, a)));
            for step in -2..=2 {
                let by = mul(aside, f64::from(step) * OPEN_M / 2.0);
                out.extend(probe.solids(ends.map(|(p, h)| (add(p, by), h))));
            }
        }
        out
    });
    found.collect()
}

fn open(block: &mut Block, keys: &BTreeSet<Key>, sides: &BTreeSet<[[u64; 3]; 2]>) -> usize {
    let (ox, oz) = block.id.origin();
    let mut gone = 0;
    let mut sift = |positions: &[[f32; 3]], indices: &mut Vec<u32>, count: bool| {
        let before = indices.len();
        let kept = indices.as_chunks::<3>().0.iter().filter(|t| {
            let solid = t.map(|i| {
                let p = positions[i as usize];
                [f64::from(p[0] + ox), f64::from(p[1]), f64::from(p[2] + oz)]
            });
            !keys.contains(&key(solid)) && !(upright(solid) && sides.contains(&diagonal(solid)))
        });
        *indices = kept.flatten().copied().collect();
        gone += if count {
            (before - indices.len()) / 3
        } else {
            0
        };
    };
    for c in &mut block.colliders {
        sift(&c.positions, &mut c.indices, true);
    }
    for m in &mut block.meshes {
        sift(&m.positions, &mut m.indices, false);
    }
    gone
}

fn upright(t: Solid) -> bool {
    let side = |k: usize| [t[k][0] - t[0][0], t[k][2] - t[0][2]];
    crate::geo::cross(side(1), side(2)).abs() < 1e-6
}

/// Takes away whoever ended up in a wall or in the air. The others at a table
/// stay; any other company needs all of its people.
fn make_room(probe: &Probe, gatherings: &mut Vec<Gathering>) -> usize {
    let everyone = |list: &[Gathering]| list.iter().map(|g| g.spots.len()).sum::<usize>();
    let before = everyone(gatherings);
    gatherings.retain_mut(|g| {
        // The first of a queue is the door itself.
        let door = usize::from(g.company == Company::Queue);
        let mut fits = g.spots.iter().enumerate().map(|(n, spot)| {
            let p = [f64::from(spot.at[0]), f64::from(spot.at[2])];
            n < door || probe.footing(p, f64::from(spot.at[1])) == (true, false)
        });
        if g.company != Company::Table {
            return fits.all(|fits| fits);
        }
        let fits: Vec<bool> = fits.collect();
        let mut each = fits.into_iter();
        g.spots.retain(|_| each.next().unwrap_or(true));
        !g.spots.is_empty()
    });
    before - everyone(gatherings)
}

/// Opens the streets and sorts out the props and the people; the far blocks
/// keep the lights of the full ones.
pub fn tidy(
    streets: &StreetGraph,
    full: &mut [Block],
    far: &mut [Block],
    life: &mut LifeMap,
) -> Tidied {
    let probe = Probe::new(full);
    let solids = across(&probe, streets);
    let keys: BTreeSet<Key> = solids.iter().map(|t| key(*t)).collect();
    let sides: BTreeSet<_> = solids.iter().map(|t| diagonal(*t)).collect();
    let mut out = Tidied {
        people: make_room(&probe, &mut life.gatherings),
        ..Tidied::default()
    };
    for (block, distant) in full.iter_mut().zip(far) {
        if !keys.is_empty() {
            out.triangles += open(block, &keys, &sides);
        }
        let before = block.props.len();
        let (ox, oz) = block.id.origin();
        block.props.retain(|prop| {
            let p = [
                f64::from(prop.position[0] + ox),
                f64::from(prop.position[2] + oz),
            ];
            let y = f64::from(prop.position[1]);
            !probe.against_wall(p, y)
                && !(matches!(prop.kind, PropKind::Tree | PropKind::Grove)
                    && probe.by_the_road(p, y))
                // A cone of the works that hangs over a ramp.
                && !(prop.kind == PropKind::Cone
                    && probe.floor(p, y).is_none_or(|f| (f.0 - y).abs() > 0.03))
        });
        if block.props.len() < before {
            out.props += before - block.props.len();
            distant.props = block
                .props
                .iter()
                .filter(|p| p.kind.is_light())
                .copied()
                .collect();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{BlockBuilder, Vertex, WHITE, quad};
    use dc_world::{BlockId, Spot, Street, StreetClass, Surface, When};

    /// A street along x through the block with a long wall over it.
    #[test]
    fn a_wall_over_a_street_is_opened_and_only_there() {
        let mut block = BlockBuilder::new(BlockId { x: 0, z: 0 });
        let v = |at: [f64; 3]| Vertex {
            at,
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            color: WHITE,
        };
        let flat = |x: [f64; 2], z: [f64; 2]| {
            quad([
                v([x[0], 0.0, z[0]]),
                v([x[1], 0.0, z[0]]),
                v([x[1], 0.0, z[1]]),
                v([x[0], 0.0, z[1]]),
            ])
        };
        for t in flat([10.0, 110.0], [40.0, 60.0]) {
            block.both(Surface::Asphalt, Surface::Asphalt, t);
        }
        for k in 0..10 {
            let (a, b) = (f64::from(k) * 4.0 + 30.0, f64::from(k) * 4.0 + 34.0);
            let wall = quad([
                v([60.0, 0.0, a]),
                v([60.0, 0.0, b]),
                v([60.0, 3.0, b]),
                v([60.0, 3.0, a]),
            ]);
            for t in wall {
                block.both(Surface::Concrete, Surface::Concrete, t);
            }
        }
        let streets = StreetGraph {
            streets: vec![Street {
                name: String::new(),
                class: StreetClass::Secondary,
                width_m: 9.0,
                one_way: true,
                bus_lane: false,
                start_node: 0,
                end_node: 1,
                points: vec![[20.0, 0.0, 52.0], [100.0, 0.0, 52.0]],
            }],
        };
        let mut full = [block.finish()];
        let mut far = full.clone();
        let mut life = LifeMap::default();
        let out = tidy(&streets, &mut full, &mut far, &mut life);
        assert_eq!(out.triangles, 2, "one piece of the wall, both halves");
        let probe = Probe::new(&full);
        assert!(!probe.wall_between([59.5, 52.0], [60.5, 52.0], 0.0));
        assert!(probe.wall_between([59.5, 32.0], [60.5, 32.0], 0.0));
    }

    /// A wall over a pavement, and people on both sides of it.
    #[test]
    fn nobody_is_left_in_a_wall_and_the_rest_of_the_table_stays() {
        let mut block = BlockBuilder::new(BlockId { x: 0, z: 0 });
        let v = |at: [f64; 3]| Vertex {
            at,
            normal: [0.0, 1.0, 0.0],
            uv: [0.0; 2],
            color: WHITE,
        };
        let floor = [[10.0, 40.0], [90.0, 40.0], [90.0, 60.0], [10.0, 60.0]];
        for t in quad(floor.map(|p| v([p[0], 0.0, p[1]]))) {
            block.both(Surface::Sidewalk, Surface::Sidewalk, t);
        }
        let wall = [[40.0, 0.0], [60.0, 0.0], [60.0, 3.0], [40.0, 3.0]];
        for t in quad(wall.map(|p| v([60.0, p[1], p[0]]))) {
            block.both(Surface::Concrete, Surface::Concrete, t);
        }
        let party = |company: Company, along: &[f32]| Gathering {
            company,
            when: When::Night,
            spots: along
                .iter()
                .map(|x| Spot {
                    at: [*x, 0.0, 50.0],
                    heading: [1.0, 0.0],
                })
                .collect(),
        };
        let mut life = LifeMap {
            gatherings: vec![
                party(Company::Table, &[59.0, 60.1]),
                party(Company::Table, &[59.9]),
                party(Company::Talk, &[30.0, 60.1]),
                // The door of a queue is in the wall.
                party(Company::Queue, &[60.0, 58.0, 57.0]),
                party(Company::Talk, &[30.0, 31.0]),
            ],
            ..LifeMap::default()
        };
        let mut full = [block.finish()];
        let mut far = full.clone();
        let streets = StreetGraph { streets: vec![] };
        let out = tidy(&streets, &mut full, &mut far, &mut life);
        let left: Vec<_> = life.gatherings.iter().map(|g| g.spots.len()).collect();
        assert_eq!((left, out.people), (vec![1, 3, 2], 4));
    }
}
