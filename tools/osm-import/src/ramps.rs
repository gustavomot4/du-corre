//! Room for the ramps of the tunnels. The map draws the street above a ramp a
//! line's width from it, where the real one has a wall and a kerb between them.
//! Here the two are pushed apart, and what runs beside them with them.

use std::collections::{HashMap, HashSet};

use crate::geo::{P2, Rect, add, dist, dot, len, lerp, mul, project, sub, unit};
use crate::osm::{Osm, Way};
use crate::streets::usual_width;

/// Beside a ramp down to its wall, m.
const STRIP_M: f64 = 0.95;
/// Of ground beside the street above, m.
const KERB_M: f64 = 1.05;
/// A single lane beside a ramp has no parked cars, m.
const LANE_M: f64 = 4.2;
/// Streets this near to a ramp make way, m.
const REACH_M: f64 = 30.0;
/// Between two points that can move, m.
const STEP_M: f64 = 10.0;
/// A ramp takes this long to leave the street it comes from, m.
const FORK_M: f64 = 40.0;
/// Nothing moves further than this, m.
const MOST_M: f64 = 7.0;
/// From the middle of one tube to the middle of the next, m.
const TUBES_M: f64 = 10.7;
/// What a ramp moves of the room that lacks. The rest is for the street above.
const SHARE: f64 = 0.4;
const ROUNDS: usize = 400;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Street,
    Ramp,
    Tube,
}

struct Line {
    nodes: Vec<i64>,
    kind: Kind,
    half: f64,
}

fn is_ramp(way: &Way) -> bool {
    way.tags.is("sunk", "open")
}

/// Cuts a way at these distances from its start, or from its end if negative.
/// Gives the places of the two nodes in it.
pub fn mark(osm: &mut Osm, at: usize, metres: [f64; 2]) -> [usize; 2] {
    let points = osm.points(&osm.ways[at]);
    let total: f64 = points.windows(2).map(|w| dist(w[0], w[1])).sum();
    let mut out = [0; 2];
    for (slot, metres) in metres.into_iter().enumerate() {
        let wanted = if metres < 0.0 { total + metres } else { metres };
        let points = osm.points(&osm.ways[at]);
        let mut done = 0.0;
        out[slot] = points.len() - 1;
        for (k, w) in points.windows(2).enumerate() {
            let long = dist(w[0], w[1]);
            if wanted <= done + 1.0 {
                out[slot] = k;
                break;
            }
            if wanted < done + long - 1.0 {
                let node = osm.put(lerp(w[0], w[1], (wanted - done) / long));
                osm.ways[at].nodes.insert(k + 1, node);
                out[slot] = k + 1;
                break;
            }
            done += long;
        }
    }
    out
}

/// How far along the ramps each of their nodes is from a street.
fn from_the_street(osm: &Osm) -> HashMap<i64, f64> {
    let ramps: Vec<&Way> = osm.ways.iter().filter(|w| is_ramp(w)).collect();
    let on: HashSet<i64> = ramps.iter().flat_map(|w| w.nodes.iter().copied()).collect();
    let mut far: HashMap<i64, f64> = on.iter().map(|n| (*n, f64::MAX)).collect();
    let streets = osm
        .ways
        .iter()
        .filter(|w| !w.tags.has("sunk") && usual_width(&w.tags).is_some());
    for n in streets.flat_map(|w| &w.nodes) {
        if let Some(d) = far.get_mut(n) {
            *d = 0.0;
        }
    }
    loop {
        let mut changed = false;
        for way in &ramps {
            let points = osm.points(way);
            for (k, w) in points.windows(2).enumerate() {
                let long = dist(w[0], w[1]);
                for (a, b) in [(k, k + 1), (k + 1, k)] {
                    let there = far[&way.nodes[a]] + long;
                    let own = far.entry(way.nodes[b]).or_insert(f64::MAX);
                    if there < *own - 1e-9 {
                        *own = there;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            return far;
        }
    }
}

/// More points on what is near a ramp, so that it can bend.
fn divide(osm: &mut Osm, near: &dyn Fn(P2, P2) -> bool) {
    for i in 0..osm.ways.len() {
        let way = &osm.ways[i];
        if usual_width(&way.tags).is_none() {
            continue;
        }
        let tube = way.tags.is("sunk", "tube");
        let points = osm.points(way);
        let mut nodes = vec![way.nodes[0]];
        let old = way.nodes.clone();
        for (k, w) in points.windows(2).enumerate() {
            let long = dist(w[0], w[1]);
            let step = if tube { 2.0 * STEP_M } else { STEP_M };
            if long > 1.5 * step && (tube || near(w[0], w[1])) {
                let n = (long / step).ceil() as usize;
                for j in 1..n {
                    nodes.push(osm.put(lerp(w[0], w[1], j as f64 / n as f64)));
                }
            }
            nodes.push(old[k + 1]);
        }
        osm.ways[i].nodes = nodes;
    }
}

/// Whether a way runs beside a ramp for a while, and not across.
fn runs_along(points: &[P2], ramps: &[[P2; 2]]) -> bool {
    let beside: f64 = points
        .windows(2)
        .filter(|w| {
            let way = unit(sub(w[1], w[0]));
            let middle = lerp(w[0], w[1], 0.5);
            ramps.iter().any(|r| {
                let (_, d) = project(middle, r[0], r[1]);
                d < 12.0 && dot(way, unit(sub(r[1], r[0]))).abs() > 0.9
            })
        })
        .map(|w| dist(w[0], w[1]))
        .sum();
    beside > 25.0
}

/// Moves the ramps and the streets above them apart.
pub fn make_room(osm: &mut Osm) {
    let segments: Vec<[P2; 2]> = osm
        .ways
        .iter()
        .filter(|w| is_ramp(w))
        .flat_map(|w| {
            let points = osm.points(w);
            points.windows(2).map(|w| [w[0], w[1]]).collect::<Vec<_>>()
        })
        .collect();
    let boxes: Vec<Rect> = segments
        .iter()
        .map(|s| Rect::around(s).grown(REACH_M))
        .collect();
    divide(osm, &|a, b| {
        let own = Rect::around(&[a, b]);
        boxes.iter().any(|r| r.overlaps(&own))
    });
    for i in 0..osm.ways.len() {
        let way = &osm.ways[i];
        let single = way.tags.is("lanes", "1") && way.tags.is("oneway", "yes");
        if single && !way.tags.has("width") && runs_along(&osm.points(way), &segments) {
            osm.ways[i].tags.set("width", &LANE_M.to_string());
        }
    }
    let far = from_the_street(osm);
    let mut lines = Vec::new();
    for way in &osm.ways {
        let Some(width) = usual_width(&way.tags) else {
            continue;
        };
        let kind = match way.tags.get("sunk") {
            Some("open") => Kind::Ramp,
            Some("tube") => Kind::Tube,
            _ if way.tags.yes("bridge") => continue,
            _ => Kind::Street,
        };
        let points = osm.points(way);
        if points.len() == way.nodes.len()
            && (kind == Kind::Tube || boxes.iter().any(|r| r.overlaps(&Rect::around(&points))))
        {
            lines.push(Line {
                nodes: way.nodes.clone(),
                kind,
                half: width / 2.0,
            });
        }
    }
    let mut start: HashMap<i64, P2> = HashMap::new();
    for id in lines.iter().flat_map(|l| &l.nodes) {
        if let Some(node) = osm.node(*id) {
            start.insert(*id, node.at);
        }
    }
    let tubes: HashSet<i64> = lines
        .iter()
        .filter(|l| l.kind == Kind::Tube)
        .flat_map(|l| l.nodes.iter().copied())
        .collect();
    // Bridges stay where they are: they need every metre to land.
    let held: HashSet<i64> = osm
        .ways
        .iter()
        .filter(|w| w.tags.yes("bridge") && !w.tags.has("sunk"))
        .flat_map(|w| w.nodes.iter().copied())
        .collect();
    let near = |p: P2| segments.iter().any(|s| project(p, s[0], s[1]).1 < REACH_M);
    let loose: HashSet<i64> = start
        .iter()
        .filter(|(id, p)| !held.contains(id) && (tubes.contains(id) || near(**p)))
        .map(|(id, _)| *id)
        .collect();
    // A node, the stretch it has to stay away from, and how far.
    let mut pairs: Vec<(i64, [i64; 2], f64, f64)> = Vec::new();
    for (i, own) in lines.iter().enumerate() {
        for (j, other) in lines.iter().enumerate() {
            let below = [own.kind, other.kind].contains(&Kind::Tube);
            let above = [own.kind, other.kind].contains(&Kind::Street);
            if i == j || (below && above) {
                continue;
            }
            // Where one tube leaves the other they are one.
            let forks: Vec<P2> = own
                .nodes
                .iter()
                .filter(|n| other.nodes.contains(n))
                .map(|n| start[n])
                .collect();
            for n in own.nodes.iter().filter(|n| loose.contains(n)) {
                for w in other.nodes.windows(2).filter(|w| !w.contains(n)) {
                    let [a, b] = [start[&w[0]], start[&w[1]]];
                    let (_, d) = project(start[n], a, b);
                    if d > 20.0 || d < 0.05 {
                        continue;
                    }
                    let mut room = own.half + other.half;
                    if below {
                        let away = forks
                            .iter()
                            .map(|p| dist(*p, start[n]))
                            .fold(f64::MAX, f64::min);
                        room = TUBES_M * ((away - 5.0) / FORK_M).clamp(0.0, 1.0);
                    } else if own.kind == Kind::Ramp || other.kind == Kind::Ramp {
                        for l in [own, other] {
                            room += match l.kind {
                                Kind::Street => KERB_M,
                                _ => STRIP_M,
                            };
                        }
                        let away = [*n, w[0], w[1]]
                            .iter()
                            .filter_map(|n| far.get(n))
                            .copied()
                            .fold(f64::MAX, f64::min);
                        room *= ((away - 5.0) / FORK_M).clamp(0.0, 1.0);
                    } else {
                        // No nearer than they were.
                        room = room.min(d);
                    }
                    let share = match (own.kind, other.kind) {
                        (Kind::Ramp, Kind::Street) => SHARE,
                        (Kind::Street, Kind::Ramp) => 1.0 - SHARE,
                        _ => 0.5,
                    };
                    pairs.push((*n, [w[0], w[1]], room, share));
                }
            }
        }
    }
    let mut moved: HashMap<i64, P2> = loose.iter().map(|n| (*n, [0.0; 2])).collect();
    for _ in 0..ROUNDS {
        let now = |moved: &HashMap<i64, P2>, n: &i64| {
            add(start[n], moved.get(n).copied().unwrap_or_default())
        };
        let mut push: HashMap<i64, (P2, f64)> = HashMap::new();
        for (n, ends, room, share) in &pairs {
            let p = now(&moved, n);
            let [a, b] = [now(&moved, &ends[0]), now(&moved, &ends[1])];
            let (t, d) = project(p, a, b);
            if d >= *room || d < 1e-3 {
                continue;
            }
            let out = mul(sub(p, lerp(a, b, t)), (room - d) / d);
            for (id, by) in [
                (n, mul(out, *share)),
                (&ends[0], mul(out, (share - 1.0) * (1.0 - t))),
                (&ends[1], mul(out, (share - 1.0) * t)),
            ] {
                let sum = push.entry(*id).or_default();
                *sum = (add(sum.0, by), sum.1 + 1.0);
            }
        }
        for (id, (sum, count)) in push {
            if let Some(m) = moved.get_mut(&id) {
                *m = add(*m, mul(sum, 0.5 / count));
                let long = len(*m);
                if long > MOST_M {
                    *m = mul(*m, MOST_M / long);
                }
            }
        }
        // Without kinks: each point goes along with its neighbours.
        let mut mean: HashMap<i64, (P2, f64)> = HashMap::new();
        for w in lines.iter().flat_map(|l| l.nodes.windows(2)) {
            for (n, o) in [(w[0], w[1]), (w[1], w[0])] {
                let there = moved.get(&o).copied().unwrap_or_default();
                let sum = mean.entry(n).or_default();
                *sum = (add(sum.0, there), sum.1 + 1.0);
            }
        }
        for (id, m) in &mut moved {
            if let Some((sum, count)) = mean.get(id) {
                *m = lerp(*m, mul(*sum, 1.0 / count), 0.12);
            }
        }
    }
    for (id, by) in moved {
        osm.shift(id, by);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::geo::Projection;

    /// A street, a lane above and a ramp down that start at the same node.
    fn fork() -> Osm {
        let projection = Projection::new(0.0, 0.0);
        let mut xml = String::from("<osm>");
        let places = [
            [0.0, 0.0],
            [40.0, 4.0],
            [160.0, 4.0],
            [40.0, 0.0],
            [160.0, 0.0],
            [300.0, 0.0],
        ];
        for (i, p) in places.iter().enumerate() {
            let (lat, lon) = projection.to_geographic(*p);
            xml += &format!(r#"<node id="{}" lat="{lat:.9}" lon="{lon:.9}"/>"#, i + 1);
        }
        for (id, nodes, tags) in [
            (
                1,
                "1 2 3",
                [("lanes", "1"), ("oneway", "yes"), ("highway", "trunk")],
            ),
            (
                2,
                "1 4 5 6",
                [("lanes", "2"), ("oneway", "yes"), ("highway", "trunk")],
            ),
        ] {
            xml += &format!(r#"<way id="{id}">"#);
            for n in nodes.split(' ') {
                xml += &format!(r#"<nd ref="{n}"/>"#);
            }
            for (k, v) in tags {
                xml += &format!(r#"<tag k="{k}" v="{v}"/>"#);
            }
            xml += "</way>";
        }
        Osm::parse(&(xml + "</osm>"), projection).unwrap()
    }

    #[test]
    fn a_way_is_cut_at_metres_from_either_end() {
        let mut osm = fork();
        assert_eq!(mark(&mut osm, 1, [0.0, 100.0]), [0, 2]);
        assert_eq!(mark(&mut osm, 1, [-50.0, 9999.0]), [4, 5]);
        let at = osm.points(&osm.ways[1]);
        assert!(dist(at[2], [100.0, 0.0]) < 0.1 && dist(at[4], [250.0, 0.0]) < 0.1);
    }

    #[test]
    fn a_ramp_gets_room_beside_the_lane_above() {
        let mut osm = fork();
        for (key, value) in [("bridge", "yes"), ("sunk", "open")] {
            osm.ways[1].tags.set(key, value);
        }
        make_room(&mut osm);
        let (lane, ramp) = (osm.points(&osm.ways[0]), osm.points(&osm.ways[1]));
        // They still start together.
        assert!(dist(lane[0], ramp[0]) < 1e-9 && dist(lane[0], [0.0; 2]) < 0.5);
        let wanted = 3.5 + LANE_M / 2.0 + STRIP_M + KERB_M;
        for p in lane.iter().filter(|p| p[0] > 60.0) {
            let d = ramp
                .windows(2)
                .map(|w| project(*p, w[0], w[1]).1)
                .fold(f64::MAX, f64::min);
            assert!(d > wanted - 0.6, "{d} at {p:?}");
        }
        // Without a kink in either of them.
        for w in lane.windows(3).chain(ramp.windows(3)) {
            let turn = dot(unit(sub(w[1], w[0])), unit(sub(w[2], w[1])));
            assert!(turn > 0.95, "{turn} at {:?}", w[1]);
        }
    }
}
