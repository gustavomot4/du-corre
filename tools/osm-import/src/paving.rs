//! Tells the ground shader where on its street every piece of ground lies: how
//! far along, how far from the kerb, how far from the next corner. Lanes, worn
//! tracks, gutters and the patchwork of the sidewalks follow the street and not
//! the axes of the map.

use dc_world::StreetClass;

use crate::avenue;
use crate::geo::{P2, add, dist, dot, hash, inside, mul, right, sub};
use crate::ground::{ROSE_GARDEN, sidewalk_width};
use crate::old_town;
use crate::osm::{Area, Osm};
use crate::poly::{self, Shapes};
use crate::river::River;
use crate::streets::{Edge, Network};

/// Ground that belongs to no street: the shader falls back to the map's axes.
pub const PLAIN: [u8; 4] = [0; 4];
/// The water of a river, by `g`: brown, and never clear.
pub const MURKY: [u8; 4] = [0, 255, 0, 0];
/// Added to the lanes of an expressway, which ground.gdshader keeps smooth.
const EXPRESS: u8 = 16;
/// In `g` of the grass surface: leaves on bare soil instead of a lawn.
pub const LITTER: [u8; 4] = [0, 1, 0, 0];
/// Streets further than this say nothing about the ground.
const REACH_M: f64 = 16.0;
/// Around the node between two stretches of the same street.
const JOINT_M: f64 = 3.0;

/// How the sidewalk of a street is paved, `g` of its vertices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Pavement {
    Homes = 0,
    Shops = 1,
    Avenue = 2,
    /// Medians and refuges.
    Island = 3,
    Cycle = 4,
    /// Between the trees of a park.
    Path = 5,
}

/// What a vertex of the ground carries besides its place.
pub type Laid = ([f64; 2], [u8; 4]);

pub struct Paving<'a> {
    net: &'a Network,
    /// Ground laid with large slabs, whatever street is near.
    slabs: Vec<Vec<P2>>,
    river: Option<&'a River>,
    /// Length at each end of each street that belongs to the corner.
    corner: Vec<[f64; 2]>,
}

fn byte(v: f64) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// Distance along and across a street, to the right positive. It goes on in a
/// straight line past both ends.
fn frame(e: &Edge, p: P2) -> (f64, f64) {
    let (s, _) = e.nearest(p);
    let (at, d, _) = e.at(s);
    let away = sub(p, at);
    let length = e.length();
    let beyond = if s <= 0.0 {
        dot(away, d).min(0.0)
    } else if s >= length {
        dot(away, d).max(0.0)
    } else {
        0.0
    };
    let side = dot(away, right(d));
    // Outside a bend the nearest point is the bend itself.
    let across = if beyond == 0.0 {
        dist(p, at).copysign(side)
    } else {
        side
    };
    (s + beyond, across)
}

impl<'a> Paving<'a> {
    pub fn new(net: &'a Network, osm: &Osm, river: Option<&'a River>) -> Self {
        let laid = |a: &&Area| a.id == ROSE_GARDEN || a.tags.is("paving", "slabs");
        let gardens = osm.areas.iter().filter(laid);
        let slabs = gardens.flat_map(|a| a.rings.clone()).collect();
        let corner = net
            .edges
            .iter()
            .enumerate()
            .map(|(i, e)| {
                [e.start, e.end].map(|node| {
                    let ends = &net.nodes[node].ends;
                    let others = ends.iter().filter(|(j, _)| *j != i);
                    match ends.len() {
                        0 | 1 => 0.0,
                        2 => JOINT_M,
                        _ => others
                            .map(|(j, starts)| {
                                let o = &net.edges[*j];
                                let half = if *starts {
                                    o.half[0]
                                } else {
                                    o.half[o.half.len() - 1]
                                };
                                half + sidewalk_width(o) + 1.0
                            })
                            .fold(JOINT_M, f64::max),
                    }
                })
            })
            .collect();
        Self {
            net,
            slabs,
            river,
            corner,
        }
    }

    /// How the water looks there: a pond, or a river.
    pub fn water(&self, p: P2) -> [u8; 4] {
        let river = self.river.and_then(|r| r.away(p));
        if river.is_some_and(|away| away < 0.5) {
            MURKY
        } else {
            PLAIN
        }
    }

    /// Metres along the canal and away from its water.
    pub fn bank(&self, p: P2) -> P2 {
        self.river.map_or(p, |r| r.bank(p))
    }

    /// The street a point of the ground belongs to.
    fn owner(&self, p: P2, bridge: bool) -> Option<usize> {
        let candidates = self.net.near(p, REACH_M).into_iter().filter_map(|i| {
            let e = &self.net.edges[i];
            if e.bridge != bridge {
                return None;
            }
            let (s, d) = e.nearest(p);
            Some((i, d - e.at(s).2))
        });
        // Where carriageways overlap, the more important one goes through.
        let key = |(i, beyond): &(usize, f64)| {
            let e = &self.net.edges[*i];
            let rank = if *beyond < 0.0 { e.rank() } else { u8::MAX };
            (
                rank,
                beyond.max(0.0) + if *beyond < 0.0 { -e.width() } else { 0.0 },
            )
        };
        candidates
            .min_by(|a, b| {
                let (a, b) = (key(a), key(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            })
            .map(|(i, _)| i)
    }

    /// Metres to the nearest corner, 0 inside it.
    fn clearance(&self, i: usize, s: f64) -> f64 {
        let e = &self.net.edges[i];
        let [a, b] = self.corner[i];
        (s - a).min(e.length() - s - b).max(0.0)
    }

    /// A triangle of the carriageway: metres along and across the street;
    /// seed, lanes (and 128 on one-way streets, [`EXPRESS`] on expressways), distance to the corner in
    /// tenths and half of the width in eighths of a metre.
    pub fn road(&self, t: [P2; 3], bridge: bool) -> [Laid; 3] {
        let Some(i) = self.owner(middle(t), bridge) else {
            return t.map(|p| (p, PLAIN));
        };
        let e = &self.net.edges[i];
        let lanes = e.lanes.clamp(1, 15) as u8
            | if e.one_way { 128 } else { 0 }
            | if e.express { EXPRESS } else { 0 };
        t.map(|p| {
            let (s, across) = frame(e, p);
            let data = [
                hash(e.way as u64) as u8,
                lanes,
                byte(self.clearance(i, s) * 10.0),
                byte(e.at(s).2 * 8.0).max(1),
            ];
            ([s, across], data)
        })
    }

    /// A triangle beside the carriageway: metres along the street and from its
    /// kerb; seed of that side, `pavement`, distance to the corner in tenths
    /// and width in sixteenths of a metre.
    pub fn walk(&self, t: [P2; 3], pavement: Option<Pavement>, bridge: bool) -> [Laid; 3] {
        if let Some(code) = old_town::pavement(middle(t)) {
            return t.map(|p| (p, [0, code, 0, 0]));
        }
        let Some(i) = self.owner(middle(t), bridge) else {
            // Far from any street: along the axes of the map.
            let kind = pavement.map_or(0, |k| k as u8);
            return t.map(|p| (p, [0, kind, 0, 0]));
        };
        let e = &self.net.edges[i];
        let side = frame(e, middle(t)).1 > 0.0;
        let kind = if inside(middle(t), &self.slabs) {
            Pavement::Island
        } else {
            pavement.unwrap_or_else(|| pavement_of(e))
        };
        t.map(|p| {
            let (s, across) = frame(e, p);
            let data = [
                hash(e.way as u64 * 2 + u64::from(side)) as u8,
                kind as u8,
                byte(self.clearance(i, s) * 10.0),
                byte(sidewalk_width(e) * 16.0).max(1),
            ];
            ([s, across.abs() - e.at(s).2], data)
        })
    }
}

fn middle(t: [P2; 3]) -> P2 {
    mul(add(add(t[0], t[1]), t[2]), 1.0 / 3.0)
}

fn pavement_of(e: &Edge) -> Pavement {
    if avenue::is_avenue(e) {
        Pavement::Avenue
    } else if e.class == StreetClass::Trunk || e.sunk.is_some() {
        // Along an expressway or a tunnel nobody lays a mosaic.
        Pavement::Island
    } else if e.class <= StreetClass::Tertiary {
        Pavement::Shops
    } else {
        Pavement::Homes
    }
}

/// Half of a cycle lane.
const CYCLE_HALF_M: f64 = 1.25;

/// The mapped cycle lanes.
#[derive(Debug, Default)]
pub struct CycleLanes {
    pub lines: Vec<Vec<P2>>,
    /// Half of the width of each where it is raised above the road.
    halves: Vec<f64>,
}

impl CycleLanes {
    pub fn new(osm: &Osm) -> Self {
        let (lines, halves) = osm
            .ways
            .iter()
            .filter(|w| w.tags.is("highway", "cycleway") && !w.tags.yes("tunnel"))
            .map(|w| {
                let half = avenue::track_half(w).unwrap_or(CYCLE_HALF_M);
                (osm.points(w), half)
            })
            .filter(|(l, _)| l.len() > 1)
            .unzip();
        Self { lines, halves }
    }

    /// Everything the lanes cover, as wide as they are off the road or on it.
    pub fn band(&self, raised: bool) -> Shapes {
        let mut out = Shapes::new();
        for (line, half) in self.lines.iter().zip(&self.halves) {
            let half = if raised { *half } else { CYCLE_HALF_M };
            for w in line.windows(2) {
                let d = crate::geo::unit(sub(w[1], w[0]));
                let n = mul(right(d), half);
                out.push(poly::piece(&[
                    add(w[0], n),
                    add(w[1], n),
                    sub(w[1], n),
                    sub(w[0], n),
                ]));
            }
            for p in &line[1..line.len() - 1] {
                out.push(crate::ground::disc(*p, half));
            }
        }
        poly::union(&out)
    }

    /// Metres from the middle of the nearest lane.
    pub fn distance(&self, p: P2) -> f64 {
        self.frame(p).map_or(f64::MAX, |(_, d)| d.abs())
    }

    /// Whether nothing of a lane is within `room` of a point.
    pub fn clear(&self, p: P2, room: f64) -> bool {
        self.lines.iter().zip(&self.halves).all(|(line, half)| {
            line.windows(2)
                .all(|w| crate::geo::project(p, w[0], w[1]).1 > half + room)
        })
    }

    /// Metres along and across the nearest lane.
    pub fn frame(&self, p: P2) -> Option<(f64, f64)> {
        let mut best: Option<(f64, f64)> = None;
        for line in &self.lines {
            let mut along = 0.0;
            for w in line.windows(2) {
                let (t, d) = crate::geo::project(p, w[0], w[1]);
                let length = dist(w[0], w[1]);
                if best.is_none_or(|(_, b)| d < b.abs()) {
                    let side = crate::geo::cross(sub(w[1], w[0]), sub(p, w[0]));
                    best = Some((along + t * length, d.copysign(side)));
                }
                along += length;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn street(points: Vec<P2>) -> Edge {
        let mut e = Edge::sample();
        e.half = vec![4.0; points.len()];
        e.along = std::iter::once(0.0)
            .chain(points.windows(2).scan(0.0, |s, w| {
                *s += dist(w[0], w[1]);
                Some(*s)
            }))
            .collect();
        e.points = points;
        e
    }

    #[test]
    fn the_frame_runs_on_past_both_ends() {
        let e = street(vec![[0.0, 0.0], [20.0, 0.0]]);
        assert_eq!(frame(&e, [5.0, 3.0]), (5.0, 3.0));
        assert_eq!(frame(&e, [-4.0, -3.0]), (-4.0, -3.0));
        assert_eq!(frame(&e, [26.0, 1.0]), (26.0, 1.0));
    }

    #[test]
    fn a_bend_keeps_its_distance_to_the_kerb() {
        let e = street(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0]]);
        let (s, across) = frame(&e, [23.0, -4.0]);
        assert!((s - 20.0).abs() < 1e-9);
        assert!((across.abs() - 5.0).abs() < 1e-9);
    }
}
