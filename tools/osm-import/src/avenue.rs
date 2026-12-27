//! Avenida Paulista as it is: two carriageways of four lanes with the cycle track
//! on the median between them, and what stands and is painted on that track.
//!
//! The measures are those of the city hall (track of 4 m, 30/06/2015) and of the
//! traffic company (27.6 m from kerb to kerb, `BT 48`); docs/mapa.md has the list.

use std::collections::HashMap;

use dc_world::StreetClass;

use crate::geo::{P2, add, cross, dist, dot, lerp, mul, project, right, sub, unit};
use crate::lettering::{self, Strokes, Ways};
use crate::markings::{Approach, Plan};
use crate::osm::{Osm, Way};
use crate::poly::{self, Shape};
use crate::streets::{Edge, Network};

pub const NAME: &str = "Avenida Paulista";
/// From the avenue down to the Jardins; the centre is the other way.
const TO_THE_JARDINS: P2 = [-0.692, 0.722];

/// Whether a place is on the side of the Jardins, where the Rua Augusta lives by day.
pub fn beyond(net: &Network, p: P2) -> bool {
    net.edges
        .iter()
        .filter(|e| e.name == NAME)
        .map(|e| {
            let (s, d) = e.nearest(p);
            (d, e.at(s).0)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .is_some_and(|(_, at)| dot(sub(p, at), TO_THE_JARDINS) > 0.0)
}
/// From kerb to kerb of each carriageway, four lanes, m.
pub const CARRIAGEWAY_M: f64 = 11.8;
/// The median, all of it cycle track.
pub const TRACK_M: f64 = 4.0;
/// From the middle of the track to the middle of a carriageway.
const ASIDE_M: f64 = (CARRIAGEWAY_M + TRACK_M) / 2.0;
/// The map is drawn by hand: a carriageway this far from its place goes there.
/// More than that and the median is really wider.
const DRAWN_M: f64 = 1.6;

/// From one mast to the next, m.
const MAST_EVERY_M: f64 = 40.0;
/// Between a mast and a crossing, at least.
const MAST_ROOM_M: f64 = 7.0;
/// What a piece of railing covers, from the middle of the track to it and how
/// far it goes to each side of a mast, m.
pub const RAIL_M: f64 = 2.0;
const RAIL_ASIDE_M: f64 = 1.86;
const RAIL_BY_MAST: f64 = 2.0;
/// Pieces of railing after each crossing.
const RAILS_BY_CROSSING: usize = 7;
const EDGE_ASIDE_M: f64 = 1.62;
const EDGE_LINE_M: f64 = 0.1;
/// The yellow diamond around a mast: half of its length and of its width, m.
const DIAMOND_M: [f64; 2] = [4.2, 0.62];
/// One bicycle and its arrow each way every so often, m.
const BICYCLE_EVERY_M: f64 = 34.0;
/// How far ahead the name on a column may be.
const AHEAD: usize = 12;

pub fn is_avenue(e: &Edge) -> bool {
    e.name == NAME
}

/// A stretch with a carriageway to itself, one lane of it for buses.
pub fn has_bus_lane(e: &Edge) -> bool {
    is_avenue(e) && e.one_way && !e.link && e.lanes >= 4
}

fn is_track(w: &Way) -> bool {
    w.tags.is("highway", "cycleway") && w.tags.is("name", "Ciclovia da Avenida Paulista")
}

/// Half of the raised part of a cycle lane, with a little to spare: the kerbs of
/// the median cut it.
pub fn track_half(w: &Way) -> Option<f64> {
    is_track(w).then_some(TRACK_M / 2.0 + 0.1)
}

/// Puts the two carriageways where they are, on each side of the track.
pub fn straighten(osm: &mut Osm) {
    let tracks: Vec<Line> = osm
        .ways
        .iter()
        .filter(|w| is_track(w))
        .map(|w| Line::new(osm.points(w)))
        .collect();
    let mut moved: HashMap<i64, P2> = HashMap::new();
    let ways = osm.ways.iter().filter(|w| {
        w.tags.is("name", NAME) && w.tags.is("lanes", "4") && !w.tags.is("oneway", "no")
    });
    for id in ways.flat_map(|w| &w.nodes) {
        let Some(node) = osm.node(*id) else { continue };
        let near = tracks.iter().filter_map(|t| t.beside(node.at));
        let Some((_, across, foot)) = near.min_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) else {
            continue;
        };
        if (across.abs() - ASIDE_M).abs() < DRAWN_M {
            let out = unit(sub(node.at, foot));
            moved.insert(*id, add(foot, mul(out, ASIDE_M)));
        }
    }
    for node in &mut osm.nodes {
        if let Some(at) = moved.get(&node.id) {
            node.at = *at;
        }
    }
}

struct Line {
    points: Vec<P2>,
    along: Vec<f64>,
}

impl Line {
    fn new(points: Vec<P2>) -> Self {
        let along = std::iter::once(0.0)
            .chain(points.windows(2).scan(0.0, |s, w| {
                *s += dist(w[0], w[1]);
                Some(*s)
            }))
            .collect();
        Self { points, along }
    }

    fn length(&self) -> f64 {
        self.along.last().copied().unwrap_or(0.0)
    }

    fn at(&self, s: f64) -> (P2, P2) {
        let last = self.points.len() - 1;
        let i = self.along.partition_point(|a| *a <= s).clamp(1, last) - 1;
        let (a, b) = (self.points[i], self.points[i + 1]);
        let span = self.along[i + 1] - self.along[i];
        let t = ((s - self.along[i]) / span.max(1e-9)).clamp(0.0, 1.0);
        (lerp(a, b, t), unit(sub(b, a)))
    }

    /// Station, metres to the right and foot of a point beside the line; none
    /// past its ends.
    fn beside(&self, p: P2) -> Option<(f64, f64, P2)> {
        let pieces = self.points.windows(2).zip(&self.along).map(|(w, from)| {
            let (t, d) = project(p, w[0], w[1]);
            let side = cross(sub(w[1], w[0]), sub(p, w[0]));
            let s = from + t * dist(w[0], w[1]);
            (s, d.copysign(side), lerp(w[0], w[1], t))
        });
        let best = pieces.min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))?;
        (best.0 > 0.0 && best.0 < self.length()).then_some(best)
    }
}

/// What goes on the median.
#[derive(Debug, Default)]
pub struct Median {
    /// Where the tall masts stand and which way the track goes there.
    pub masts: Vec<(P2, P2)>,
    /// The middle of each piece of railing and the way out of the track.
    pub rails: Vec<(P2, P2)>,
}

impl Median {
    /// Finds the pieces of track between one crossing and the next, paints them
    /// and says what stands there.
    pub fn build(net: &Network, osm: &Osm, plan: &mut Plan) -> Self {
        let mut out = Self::default();
        for way in osm.ways.iter().filter(|w| is_track(w)) {
            let line = Line::new(osm.points(way));
            for (a, b) in pieces(net, plan, &line) {
                out.furnish(plan, &line, a, b);
            }
        }
        out
    }

    fn furnish(&mut self, plan: &mut Plan, line: &Line, a: f64, b: f64) {
        let room = b - a - 2.0 * MAST_ROOM_M;
        let count = if room < 0.0 {
            0
        } else {
            (room / MAST_EVERY_M).round().max(1.0) as usize
        };
        let step = (b - a) / count.max(1) as f64;
        let masts: Vec<f64> = (0..count).map(|k| a + (k as f64 + 0.5) * step).collect();
        self.masts.extend(masts.iter().map(|s| line.at(*s)));

        // The pieces keep one grid, so that no two of them overlap.
        let cells = ((b - a - 0.6) / RAIL_M).floor().max(0.0) as usize;
        let from = a + (b - a - cells as f64 * RAIL_M) / 2.0;
        let railed = |k: usize| {
            let s = from + (k as f64 + 0.5) * RAIL_M;
            let ends = k.min(cells - 1 - k) < RAILS_BY_CROSSING.min(cells / 3);
            let by_mast = |m: &f64| (m - s).abs() < RAIL_BY_MAST * RAIL_M + 0.01;
            ends || masts.iter().any(by_mast)
        };
        for k in 0..cells {
            // An opening of a piece or two between two stretches is none.
            let near =
                |r: std::ops::RangeInclusive<usize>| r.into_iter().any(|j| j < cells && railed(j));
            if railed(k) || near(k.saturating_sub(2)..=k) && near(k..=k + 2) {
                let (p, d) = line.at(from + (k as f64 + 0.5) * RAIL_M);
                for side in [1.0, -1.0] {
                    let out = mul(right(d), side);
                    self.rails.push((add(p, mul(out, RAIL_ASIDE_M)), out));
                }
            }
        }
        paint(plan, line, (a, b), &masts);
    }
}

/// Stretches of the track with a carriageway of the avenue on each side, no
/// street across and no crossing.
fn pieces(net: &Network, plan: &Plan, line: &Line) -> Vec<(f64, f64)> {
    const STEP_M: f64 = 0.5;
    const LEAST_M: f64 = 8.0;
    // Before Rua da Consolação the median is wider, with the track along one side.
    const WIDE_M: f64 = 9.5;
    let crossings: Vec<(f64, f64)> = plan
        .zebras
        .iter()
        .filter(|z| is_avenue(&net.edges[z.edge]))
        .filter_map(|z| {
            let (s, across, _) = line.beside(net.edges[z.edge].at(z.at).0)?;
            let half = z.long / 2.0 + 0.6;
            (across.abs() < ASIDE_M + 4.0).then_some((s - half, s + half))
        })
        .collect();
    let clear = |s: f64| {
        if crossings.iter().any(|(a, b)| s > *a && s < *b) {
            return false;
        }
        let (p, d) = line.at(s);
        let n = right(d);
        let mut beside = [false; 2];
        for i in net.near(p, 20.0) {
            let e = &net.edges[i];
            let (at, away) = e.nearest(p);
            let (q, _, half) = e.at(at);
            let side = dot(sub(q, p), n);
            // The avenue itself may come as near as the edge of its track.
            if away - half < if is_avenue(e) { 1.6 } else { 2.6 } {
                return false;
            }
            if is_avenue(e) && away - half < WIDE_M {
                beside[usize::from(side > 0.0)] = true;
            }
        }
        beside == [true; 2]
    };
    let mut out = Vec::new();
    let mut from: Option<f64> = None;
    for k in 0..=(line.length() / STEP_M) as usize {
        let s = k as f64 * STEP_M;
        match (clear(s), from) {
            (true, None) => from = Some(s),
            (false, Some(a)) => {
                out.push((a, s - STEP_M));
                from = None;
            }
            _ => {}
        }
    }
    out.extend(from.map(|a| (a, line.length())));
    out.retain(|(a, b)| b - a > LEAST_M);
    out
}

/// The lines of the track, its bicycles and the diamonds that part the two ways
/// around the masts.
fn paint(plan: &mut Plan, line: &Line, (a, b): (f64, f64), masts: &[f64]) {
    let strip = |from: f64, to: f64, across: f64, width: f64| -> Vec<Shape> {
        let bends = line.along.iter().copied();
        let stations: Vec<f64> = std::iter::once(from)
            .chain(bends.filter(|s| *s > from + 0.05 && *s < to - 0.05))
            .chain([to])
            .collect();
        let rim = |s: f64| {
            let (p, _) = line.at(s);
            let n = right(unit(add(line.at(s - 0.02).1, line.at(s + 0.02).1)));
            [-0.5, 0.5].map(|k| add(p, mul(n, across + k * width)))
        };
        stations
            .windows(2)
            .map(|w| {
                let (f, t) = (rim(w[0]), rim(w[1]));
                poly::piece(&[f[0], t[0], t[1], f[1]])
            })
            .collect()
    };
    for side in [-1.0, 1.0] {
        for shape in strip(a, b, side * EDGE_ASIDE_M, EDGE_LINE_M) {
            plan.raised(shape, false);
        }
    }
    let by_mast = |s: f64, room: f64| masts.iter().any(|m| (m - s).abs() < DIAMOND_M[0] + room);
    let dashes = ((b - a) / 2.0) as usize;
    for k in 0..dashes {
        let s = a + (k as f64 + 0.25) * 2.0;
        if !by_mast(s + 0.5, 0.5) {
            for shape in strip(s, s + 1.0, 0.0, 0.1) {
                plan.raised(shape, true);
            }
        }
    }
    for m in masts {
        let (p, d) = line.at(*m);
        for shape in lettering::lay(&diamond(), p, d) {
            plan.raised(poly::piece(&shape), true);
        }
    }
    let every = ((b - a) / BICYCLE_EVERY_M).round().max(1.0);
    let step = (b - a) / every;
    for k in 0..every as usize {
        for way in [1.0, -1.0] {
            // Each side has its own, a few metres after the other.
            let s = a + (k as f64 + 0.5) * step - way * 5.0;
            if s - 3.0 < a || s + 3.0 > b || by_mast(s, 2.5) {
                continue;
            }
            let (p, d) = line.at(s);
            let travel = mul(d, way);
            let at = add(p, mul(right(travel), 0.86));
            for shape in lettering::lay(&bicycle(), at, travel) {
                plan.raised(poly::piece(&shape), false);
            }
        }
    }
}

/// A thin rectangle between two points.
fn stroke(a: P2, b: P2, width: f64) -> Vec<P2> {
    let n = mul(right(unit(sub(b, a))), width / 2.0);
    vec![add(a, n), add(b, n), sub(b, n), sub(a, n)]
}

/// Around a mast: the outline and the hatching inside, with the mast at 0, 0.
fn diamond() -> Strokes {
    const LINE_M: f64 = 0.1;
    const HATCH_M: f64 = 0.55;
    let [long, wide] = DIAMOND_M;
    let tips = [[0.0, long], [wide, 0.0], [0.0, -long], [-wide, 0.0]];
    let mut out: Strokes = (0..4)
        .map(|k| stroke(tips[k], tips[(k + 1) % 4], LINE_M))
        .collect();
    let lines = (long / HATCH_M) as i32;
    for k in -lines..=lines {
        let y = f64::from(k) * HATCH_M;
        let half = wide * (1.0 - (y.abs() + 0.3) / long);
        if half > 0.12 {
            out.push(stroke(
                [-half, y - half * 0.4],
                [half, y + half * 0.4],
                LINE_M,
            ));
        }
    }
    out
}

/// A bicycle seen from its side, longer than it is, and the arrow after it.
fn bicycle() -> Strokes {
    const LINE_M: f64 = 0.055;
    const SPOKES: u32 = 12;
    let mut out = Strokes::new();
    // Lying on its side, wheels to the reader's left and right.
    let wheel = [0.23, 0.42];
    for x in [-0.33, 0.33] {
        let rim = |k: u32| {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / f64::from(SPOKES)).sin_cos();
            [x + wheel[0] * c, -1.4 + wheel[1] * s]
        };
        out.extend((0..SPOKES).map(|k| stroke(rim(k), rim(k + 1), LINE_M)));
    }
    let (rear, front, pedal) = ([-0.33, -1.4], [0.33, -1.4], [-0.02, -1.4]);
    let (saddle, bar) = ([-0.14, -0.72], [0.22, -0.72]);
    for (a, b) in [
        (rear, pedal),
        (rear, saddle),
        (pedal, saddle),
        (pedal, bar),
        (saddle, bar),
        (front, [0.18, -0.5]),
        ([0.18, -0.5], [0.34, -0.5]),
        ([-0.26, -0.6], [-0.04, -0.6]),
    ] {
        out.push(stroke(a, b, LINE_M));
    }
    let ahead = Ways {
        ahead: true,
        ..Ways::default()
    };
    let arrow = lettering::arrow(ahead).into_iter().map(|piece| {
        let smaller = piece.into_iter().map(|p| [p[0] * 0.6, 0.2 + p[1] * 0.36]);
        smaller.collect()
    });
    out.extend(arrow);
    out
}

/// The street a driver who waits at a stop line comes to next: what the column
/// there has written on it.
pub fn next_street(net: &Network, from: &Approach) -> Option<String> {
    let (mut edge, mut forward) = (from.edge, from.forward);
    for _ in 0..AHEAD {
        let e = &net.edges[edge];
        let (node, travel) = if forward {
            (e.end, e.at(e.length()).1)
        } else {
            (e.start, mul(e.at(0.0).1, -1.0))
        };
        let away = |(i, starts): (usize, bool)| {
            let o = &net.edges[i];
            let reach = 8.0f64.min(o.length());
            let (a, b) = if starts {
                (o.at(0.0).0, o.at(reach).0)
            } else {
                (o.at(o.length()).0, o.at(o.length() - reach).0)
            };
            unit(sub(b, a))
        };
        let ends = &net.nodes[node].ends;
        let across = ends.iter().copied().filter(|(i, _)| {
            let o = &net.edges[*i];
            let street = o.class != StreetClass::Service && !o.name.starts_with("Túnel");
            *i != edge && !is_avenue(o) && !o.name.is_empty() && street
        });
        // The one to the right before the one across the median.
        let found = across.max_by(|a, b| {
            let turn = |x: (usize, bool)| dot(away(x), right(travel));
            turn(*a).total_cmp(&turn(*b))
        });
        if let Some((i, _)) = found {
            return Some(net.edges[i].name.clone());
        }
        let on = ends
            .iter()
            .copied()
            .find(|x| x.0 != edge && is_avenue(&net.edges[x.0]) && dot(away(*x), travel) > 0.7)?;
        (edge, forward) = on;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_beside_the_track_knows_its_side() {
        let line = Line::new(vec![[0.0, 0.0], [100.0, 0.0]]);
        assert_eq!(line.beside([30.0, 7.0]), Some((30.0, 7.0, [30.0, 0.0])));
        assert!(line.beside([-5.0, 3.0]).is_none());
        let (p, d) = line.at(40.0);
        assert_eq!((p, d), ([40.0, 0.0], [1.0, 0.0]));
    }

    #[test]
    fn the_paint_of_the_track_stays_on_its_half() {
        let glyph = bicycle();
        let x = glyph
            .iter()
            .flatten()
            .map(|p| p[0].abs())
            .fold(0.0, f64::max);
        assert!(0.86 + x < EDGE_ASIDE_M && x < 0.86, "{x}");
        let far = diamond()
            .iter()
            .flatten()
            .map(|p| p[0].abs())
            .fold(0.0, f64::max);
        assert!(far < 0.75, "{far}");
    }
}
