//! Where the trains run: the main tracks of an area joined from end to end, which
//! way each goes and where it stops. `trains.json` beside the map, read by
//! game/godot/world/trains.gd.

use std::collections::BTreeMap;
use std::fmt::Write;

use dc_world::BlockId;

use crate::decks::Decks;
use crate::geo::{P2, Region, add, cross, dist, dot, sub, unit};
use crate::osm::Osm;
use crate::terrain::Terrain;
use crate::tracks::{Line, Tracks};

/// Between two points of the file, m.
const STEP_M: f64 = 6.0;
/// Shorter pieces are left empty.
const LEAST_M: f64 = 900.0;
/// How much a train turns from one track to the next at most, as a cosine.
const STRAIGHT: f64 = 0.94;
/// From a track to the middle of the platform beside it, and between the middles of
/// two platforms of one station.
const PLATFORM_M: f64 = 13.0;
const STATION_M: f64 = 160.0;
/// The other track of the pair.
const PAIR_M: f64 = 7.0;
/// From here on the map is of one mind about the way of a track.
const SURE: f64 = 0.7;

pub struct Run {
    pub line: Line,
    pub points: Vec<[f64; 3]>,
    /// Where the middle of the train stops, m from the first point.
    pub stops: Vec<f64>,
    /// How much of it whoever drew the map followed from its first point on, from
    /// -1 to 1.
    drawn: f64,
}

fn plan(p: [f64; 3]) -> P2 {
    [p[0], p[2]]
}

/// Every run of an area.
pub fn runs(
    tracks: &Tracks,
    osm: &Osm,
    region: Region,
    terrain: &Terrain,
    decks: &Decks,
) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for line in [Line::Metro, Line::Train] {
        for chain in chains(tracks, line) {
            let mut points: Vec<[f64; 3]> = Vec::new();
            let (mut along, mut whole) = (0.0, 0.0);
            for (e, forward) in chain {
                let long = tracks.land.edges[e].length();
                along += if forward { long } else { -long };
                whole += long;
                let n = (long / STEP_M).round().max(1.0) as usize;
                for k in usize::from(!points.is_empty())..=n {
                    let s = long * k as f64 / n as f64;
                    let s = if forward { s } else { long - s };
                    points.push(tracks.point(e, s, terrain, decks));
                }
            }
            out.extend(within(&points, region).map(|points| Run {
                line,
                points,
                stops: Vec::new(),
                drawn: along / whole.max(1.0),
            }));
        }
    }
    let middles = platforms(osm);
    for run in &mut out {
        smooth(&mut run.points);
        run.stops = stops(&run.points, &middles);
    }
    set_ways(&mut out);
    out
}

/// The tracks that go on into each other, as edges and whether they are followed
/// from their start.
fn chains(tracks: &Tracks, line: Line) -> Vec<Vec<(usize, bool)>> {
    let edges = &tracks.land.edges;
    let mine: Vec<usize> = tracks.main(line).collect();
    let mut at: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for e in &mine {
        at.entry(edges[*e].start).or_default().push(*e);
        at.entry(edges[*e].end).or_default().push(*e);
    }
    // Out of the edge at the node.
    let leaves = |e: usize, node: usize| {
        let p = &edges[e].points;
        let far = |s: f64| edges[e].at(s).0;
        if edges[e].start == node {
            unit(sub(far(edges[e].length().min(20.0)), p[0]))
        } else {
            unit(sub(
                far((edges[e].length() - 20.0).max(0.0)),
                p[p.len() - 1],
            ))
        }
    };
    let mut used = vec![false; edges.len()];
    let mut out = Vec::new();
    // First from where a track ends, then whatever is left.
    let mut from: Vec<(usize, usize)> = Vec::new();
    for (node, list) in &at {
        if list.len() == 1 {
            from.push((list[0], *node));
        }
    }
    from.extend(mine.iter().map(|e| (*e, edges[*e].start)));
    for (first, node) in from {
        if used[first] {
            continue;
        }
        let (mut e, mut node) = (first, node);
        let mut chain = Vec::new();
        loop {
            used[e] = true;
            let forward = edges[e].start == node;
            chain.push((e, forward));
            node = if forward {
                edges[e].end
            } else {
                edges[e].start
            };
            let way = leaves(e, node);
            let next = at[&node]
                .iter()
                .filter(|n| !used[**n])
                .map(|n| (-dot(way, leaves(*n, node)), *n))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            match next {
                Some((straight, n)) if straight > STRAIGHT => e = n,
                _ => break,
            }
        }
        out.push(chain);
    }
    out
}

/// The stretches inside the area that are long enough.
fn within(points: &[[f64; 3]], region: Region) -> impl Iterator<Item = Vec<[f64; 3]>> {
    let inside = move |p: &[f64; 3]| region.has(BlockId::containing(p[0] as f32, p[2] as f32));
    let long = |l: &[[f64; 3]]| {
        let steps = l.windows(2).map(|w| dist(plan(w[0]), plan(w[1])));
        steps.sum::<f64>()
    };
    points
        .chunk_by(move |a, b| inside(a) == inside(b))
        .filter(move |c| c.len() > 1 && inside(&c[0]) && long(c) > LEAST_M)
        .map(<[_]>::to_vec)
}

/// The rails follow every bend of the ground; a train does not.
fn smooth(points: &mut [[f64; 3]]) {
    let before: Vec<f64> = points.iter().map(|p| p[1]).collect();
    for (i, p) in points.iter_mut().enumerate() {
        let near = &before[i.saturating_sub(2)..(i + 3).min(before.len())];
        p[1] = near.iter().sum::<f64>() / near.len() as f64;
    }
}

/// The middles of the platforms of the map.
fn platforms(osm: &Osm) -> Vec<P2> {
    let is = |t: &crate::osm::Tags| t.is("railway", "platform") && t.layer() >= 0;
    let middle = |p: &[P2]| {
        let sum = p.iter().fold([0.0; 2], |a, b| add(a, *b));
        [sum[0] / p.len() as f64, sum[1] / p.len() as f64]
    };
    let areas = osm.areas.iter().filter(|a| is(&a.tags));
    let mut out: Vec<P2> = areas.map(|a| middle(&a.rings[0])).collect();
    for way in osm.ways.iter().filter(|w| is(&w.tags)) {
        let line = osm.points(way);
        if line.len() > 1 && way.nodes.first() != way.nodes.last() {
            out.push(middle(&line));
        }
    }
    out
}

fn stops(points: &[[f64; 3]], middles: &[P2]) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for m in middles {
        let mut so_far = 0.0;
        let mut best = (PLATFORM_M, 0.0);
        for (i, p) in points.iter().enumerate() {
            if i > 0 {
                so_far += dist(plan(points[i - 1]), plan(*p));
            }
            let away = dist(plan(*p), *m);
            if away < best.0 {
                best = (away, so_far);
            }
        }
        if best.0 < PLATFORM_M {
            out.push(best.1);
        }
    }
    out.sort_by(f64::total_cmp);
    out.dedup_by(|b, a| *b - *a < STATION_M);
    out
}

/// The survey draws a track the way its trains go: the metro keeps to the right and the
/// old railway to the left. Where it is not of one mind, the two tracks of a pair go
/// opposite ways, each with the other on its left.
fn set_ways(runs: &mut [Run]) {
    let turned: Vec<bool> = (0..runs.len())
        .map(|i| {
            if runs[i].drawn.abs() > SURE {
                return runs[i].drawn < 0.0;
            }
            let mut side = 0.0;
            for w in runs[i].points.windows(2).step_by(12) {
                let (p, way) = (plan(w[0]), sub(plan(w[1]), plan(w[0])));
                let others = runs.iter().enumerate();
                let near = others
                    .filter(|(j, r)| *j != i && r.line == runs[i].line)
                    .flat_map(|(_, r)| &r.points)
                    .map(|q| (dist(plan(*q), p), *q))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, q)) = near.filter(|(d, _)| *d < PAIR_M) {
                    // z grows to the south: a positive cross is on the right.
                    side += cross(way, sub(plan(q), p)).signum();
                }
            }
            side > 0.0
        })
        .collect();
    for (run, turn) in runs.iter_mut().zip(turned) {
        if turn {
            let long: f64 = run
                .points
                .windows(2)
                .map(|w| dist(plan(w[0]), plan(w[1])))
                .sum();
            run.points.reverse();
            run.stops.reverse();
            for s in &mut run.stops {
                *s = long - *s;
            }
        }
    }
}

/// The file.
pub fn file(runs: &[Run]) -> (String, Vec<u8>) {
    let mut text = String::from("{\"runs\":[");
    for (i, run) in runs.iter().enumerate() {
        let kind = match run.line {
            Line::Metro => "metro",
            Line::Train => "train",
        };
        let comma = if i > 0 { "," } else { "" };
        let _ = write!(text, "{comma}\n{{\"kind\":\"{kind}\",\"stops\":[");
        for (k, s) in run.stops.iter().enumerate() {
            let _ = write!(text, "{}{s:.1}", if k > 0 { "," } else { "" });
        }
        text.push_str("],\"points\":[");
        for (k, p) in run.points.iter().enumerate() {
            let comma = if k > 0 { "," } else { "" };
            let _ = write!(text, "{comma}{:.2},{:.2},{:.2}", p[0], p[1], p[2]);
        }
        text.push_str("]}");
    }
    text.push_str("\n]}\n");
    ("trains.json".to_owned(), text.into_bytes())
}
