//! Lines to walk on: parallels of the kerb, wherever the pavement is clear, and
//! the crossings between them.

use std::collections::{BTreeMap, HashMap};

use dc_world::{Crossing, LifeMap, Prop, PropKind, Walk, WalkMap};
use rayon::prelude::*;

use crate::buildings::is_nightlife;
use crate::geo::{P2, add, dist, lerp, mul, project, right};
use crate::ground::KERB_M;
use crate::poly::{self, Shapes};
use crate::props::{Scene, Site};
use crate::terrain::Terrain;
use crate::woods;

/// From the kerb. The first clears the posts, and the trunks by half a metre.
const LANES_M: [f64; 5] = [2.05, 3.2, 4.6, 6.2, 7.9];
const STEP_M: f64 = 1.0;

/// Whether something that comes `reach` metres out of a wall is in nobody's way,
/// on a pavement this wide.
pub fn leaves_lanes(wide: f64, reach: f64) -> bool {
    let blocked = |lane: &f64| (wide - reach - BODY_M..wide - BODY_M).contains(lane);
    wide > LANES_M[0] + BODY_M + reach && !LANES_M.iter().any(blocked)
}

const LIVELY_EVERY_M: f64 = 10.0;
/// Shorter than this is not worth a walk.
const SHORTEST_M: f64 = 14.0;
/// Between points, so that the line follows the slope.
const LONGEST_GAP_M: f64 = 6.0;
/// Half the shoulders and some air.
const BODY_M: f64 = 0.34;
/// Where people wait to cross, from the kerb.
const WAIT_M: f64 = 0.9;
/// Round someone who stays in the same place.
const PERSON_M: f64 = 0.2;

/// What stands on the pavement, by cells of a few metres.
struct Clutter(HashMap<(i32, i32), Vec<(P2, f64)>>);

impl Clutter {
    const CELL: f64 = 4.0;

    fn cell(p: P2) -> (i32, i32) {
        (
            (p[0] / Self::CELL).floor() as i32,
            (p[1] / Self::CELL).floor() as i32,
        )
    }

    fn new(props: &BTreeMap<(i32, i32), Vec<Prop>>, life: &LifeMap) -> Self {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for ((x, z), list) in props {
            let (x, z) = dc_world::BlockId { x: *x, z: *z }.origin();
            // Leaves give way.
            let lights = [PropKind::Downlight, PropKind::Neon, PropKind::Bush];
            for prop in list.iter().filter(|p| !lights.contains(&p.kind)) {
                let p = [
                    f64::from(prop.position[0] + x),
                    f64::from(prop.position[2] + z),
                ];
                let radius = match prop.kind {
                    PropKind::BusStop => 1.7,
                    PropKind::Tree | PropKind::Grove => 0.3,
                    PropKind::Cloth => 1.0,
                    PropKind::Bench => 0.7,
                    kind => kind.loose().map_or(0.15, |l| f64::from(l.radius_m)),
                };
                cells.entry(Self::cell(p)).or_default().push((p, radius));
            }
        }
        for spot in life.gatherings.iter().flat_map(|g| &g.spots) {
            let p = [f64::from(spot.at[0]), f64::from(spot.at[2])];
            cells.entry(Self::cell(p)).or_default().push((p, PERSON_M));
        }
        for post in &life.posts {
            let look = post.heading.map(f64::from);
            for ahead in [-1.5, 0.0, 1.5] {
                let p = [
                    f64::from(post.at[0]) + look[0] * ahead,
                    f64::from(post.at[2]) + look[1] * ahead,
                ];
                cells.entry(Self::cell(p)).or_default().push((p, 0.95));
            }
        }
        Self(cells)
    }

    fn clear(&self, p: P2) -> bool {
        let (i, j) = Self::cell(p);
        (i - 1..=i + 1).all(|i| {
            (j - 1..=j + 1).all(|j| {
                self.0
                    .get(&(i, j))
                    .is_none_or(|list| list.iter().all(|(q, r)| dist(p, *q) > r + BODY_M))
            })
        })
    }
}

/// `taken` is where something large stands, like the legs of a pylon.
pub fn build(
    scene: &Scene,
    road: &Shapes,
    props: &BTreeMap<(i32, i32), Vec<Prop>>,
    life: &LifeMap,
    taken: &(impl Fn(P2) -> bool + Sync),
) -> WalkMap {
    let site = Site::new(scene);
    let clutter = Clutter::new(props, life);
    let region = scene.region;
    let ok = |p: P2| clutter.clear(p) && !taken(p) && site.walkable(region.on_this_side(p), BODY_M);
    // A line that goes on in the next area is cut on the border itself, where
    // the other half begins.
    let cut = |a: P2, b: P2| region.crossing(a, b);
    let mut walks: Vec<Walk> = LANES_M
        .par_iter()
        .flat_map(|kerb| {
            let rings: Vec<Vec<P2>> = poly::offset(road, *kerb)
                .iter()
                .flat_map(poly::to_rings)
                .collect();
            rings
                .into_par_iter()
                .flat_map_iter(|ring| clear_runs(&ring, &ok, &cut))
                .map(|line| Walk {
                    points: settle(&line, scene.terrain),
                    kerb_m: *kerb as f32,
                })
                .collect::<Vec<_>>()
        })
        .collect();
    let stroll =
        |p: P2| clutter.clear(p) && !taken(p) && site.strollable(region.on_this_side(p), BODY_M);
    walks.extend(
        woods::strolls(scene.woods, &stroll)
            .iter()
            .map(|line| Walk {
                points: settle(line, scene.terrain),
                kerb_m: woods::STROLL_KERB_M,
            }),
    );
    walks.extend(woods::over(scene.woods));
    WalkMap {
        walks,
        crossings: crossings(scene, &site),
        lively: lively(scene),
    }
}

/// The parts of a closed ring where every step passes `ok`. A ring that is
/// clear all around comes back closed.
fn clear_runs(
    ring: &[P2],
    ok: &impl Fn(P2) -> bool,
    cut: &impl Fn(P2, P2) -> Option<f64>,
) -> Vec<Vec<P2>> {
    let mut steps: Vec<P2> = Vec::new();
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let n = (dist(a, b) / STEP_M).ceil().max(1.0);
        for k in 0..n as usize {
            let [p, q] = [k, k + 1].map(|k| lerp(a, b, k as f64 / n));
            steps.push(p);
            steps.extend(cut(p, q).map(|t| lerp(p, q, t)));
        }
    }
    let clear: Vec<bool> = steps.iter().map(|p| ok(*p)).collect();
    let Some(gap) = clear.iter().position(|c| !c) else {
        steps.extend(steps.first().copied());
        return if length(&steps) > SHORTEST_M {
            vec![steps]
        } else {
            Vec::new()
        };
    };
    let n = steps.len();
    let mut runs = vec![Vec::new()];
    for k in 1..=n {
        let i = (gap + k) % n;
        if clear[i] {
            if let Some(run) = runs.last_mut() {
                run.push(steps[i]);
            }
        } else {
            runs.push(Vec::new());
        }
    }
    runs.retain(|run| length(run) > SHORTEST_M);
    runs
}

fn length(line: &[P2]) -> f64 {
    line.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// Fewer points, none far from the next, at the height of the pavement.
fn settle(line: &[P2], terrain: &Terrain) -> Vec<[f32; 3]> {
    let mut keep = vec![false; line.len()];
    let last = line.len() - 1;
    // The farthest from the start splits a closed line in two.
    let middle = (0..=last)
        .max_by(|a, b| dist(line[*a], line[0]).total_cmp(&dist(line[*b], line[0])))
        .unwrap_or(last);
    for i in [0, middle, last] {
        keep[i] = true;
    }
    let mut stack = vec![(0, middle), (middle, last)];
    while let Some((a, b)) = stack.pop() {
        let far = (a + 1..b)
            .map(|i| (i, project(line[i], line[a], line[b]).1))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((i, _)) = far.filter(|(_, d)| *d > 0.05) {
            keep[i] = true;
            stack.extend([(a, i), (i, b)]);
        }
    }
    let corners: Vec<P2> = (0..=last).filter(|i| keep[*i]).map(|i| line[i]).collect();
    let mut out = Vec::new();
    for w in corners.windows(2) {
        let n = (dist(w[0], w[1]) / LONGEST_GAP_M).ceil().max(1.0);
        out.extend((0..n as usize).map(|k| lerp(w[0], w[1], k as f64 / n)));
    }
    out.extend(corners.last().copied());
    out.into_iter().map(|p| stand(p, terrain)).collect()
}

fn stand(p: P2, terrain: &Terrain) -> [f32; 3] {
    [
        p[0] as f32,
        (terrain.height(p) + KERB_M) as f32,
        p[1] as f32,
    ]
}

/// Points along the streets that fill up at night.
fn lively(scene: &Scene) -> Vec<[f32; 2]> {
    let edges = scene.net.edges.iter().filter(|e| !e.bridge);
    edges
        .filter(|e| is_nightlife(scene.net, e))
        .flat_map(|e| {
            let n = (e.length() / LIVELY_EVERY_M).ceil().max(1.0);
            (0..n as usize).map(move |k| e.at((k as f64 + 0.5) * e.length() / n).0)
        })
        .map(|p| p.map(|v| v as f32))
        .collect()
}

fn crossings(scene: &Scene, site: &Site) -> Vec<Crossing> {
    scene
        .plan
        .zebras
        .iter()
        .filter_map(|z| {
            let e = &scene.net.edges[z.edge];
            if e.bridge {
                return None;
            }
            let (p, d, half) = e.at(z.at);
            let end = |side: f64| {
                let outward = mul(right(d), side);
                let kerb = site.kerb(p, outward, half)?;
                Some(stand(add(p, mul(outward, kerb + WAIT_M)), scene.terrain))
            };
            Some(Crossing {
                ends: [end(-1.0)?, end(1.0)?],
                half_width_m: (z.long / 2.0) as f32,
                cars: z.phase,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_stop_at_obstacles_and_close_around_free_blocks() {
        let ring = [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]];
        let whole = clear_runs(&ring, &|_| true, &|_, _| None);
        assert_eq!(whole.len(), 1);
        assert_eq!(whole[0].first(), whole[0].last());
        assert!((length(&whole[0]) - 200.0).abs() < 1e-6);
        // Two gaps leave two pieces; the one through the corner is not cut
        // where the ring starts.
        let cut = clear_runs(
            &ring,
            &|p| dist(p, [30.0, 0.0]) > 2.0 && dist(p, [30.0, 40.0]) > 2.0,
            &|_, _| None,
        );
        assert_eq!(cut.len(), 2);
        assert!(cut.iter().all(|run| length(run) > 90.0));
        assert!(clear_runs(&ring, &|p| p[0] < 5.0 && p[1] < 5.0, &|_, _| None).is_empty());
    }
}
