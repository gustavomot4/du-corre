//! Where planes stop and the ways between there and the runway, for the paint of
//! the aprons and for whoever moves the planes (game/godot/world/flights.gd).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use super::markings::{long, rounded};
use super::survey::{Nodes, Runway, Survey};
use crate::geo::{P2, add, dist, dot, lerp, mul, project, right, sub, unit};
use crate::terrain::Terrain;

/// From the nose of a plane of two aisles of three to its door and to the wheels it
/// turns around, m.
const DOOR_M: f64 = 5.0;
const NOSE_M: f64 = 17.7;
/// From the middle of the plane to the front of a bridge at its door.
const BESIDE_M: f64 = 2.6;
/// How far a plane is pushed back along the taxiway, tail first.
const PUSH_M: f64 = 52.0;
/// Where a landing plane may leave the runway, from where the asphalt starts.
const EXIT_M: [f64; 2] = [1150.0, 1450.0];
/// And where one goes in to take off.
const ENTRY_M: f64 = 160.0;
/// The gates that planes leave and come back to; at the others one just stands.
const BUSY: [&str; 7] = ["2", "4", "6", "7", "9", "11", "14"];

pub struct Stand {
    pub name: String,
    /// The nose.
    pub nose: P2,
    pub way: P2,
    /// The bridge that reaches it.
    pub bridge: Option<usize>,
    /// From the taxiway to the nose.
    pub line: Vec<P2>,
}

pub struct Trip {
    pub name: String,
    pub arrive: Vec<P2>,
    pub push: Vec<P2>,
    pub leave: Vec<P2>,
}

/// The rows of stands: those with bridges, from north to south, and the others.
pub fn stands(survey: &Survey) -> Vec<Stand> {
    let mut out = Vec::new();
    for (i, bridge) in survey.bridges.iter().enumerate() {
        let (Some(foot), Some(door)) = (bridge.first(), bridge.last()) else {
            continue;
        };
        let Some((_, along, _)) = survey.taxi(*foot) else {
            continue;
        };
        let along = if along[1] < 0.0 {
            mul(along, -1.0)
        } else {
            along
        };
        // To the building, which is on the right of who goes south.
        let way = right(along);
        let nose = add(*door, add(mul(way, DOOR_M), mul(along, -BESIDE_M)));
        out.push(Stand {
            name: (i + 1).to_string(),
            nose,
            way,
            bridge: Some(i),
            line: Vec::new(),
        });
    }
    let named: BTreeSet<String> = out.iter().map(|s| s.name.clone()).collect();
    for g in survey.gates.iter().filter(|g| !named.contains(&g.name)) {
        let Some((from, along, _)) = survey.taxi(g.at) else {
            continue;
        };
        // Square to the taxiway, away from it.
        let mut way = right(along);
        if dot(way, sub(g.at, from)) < 0.0 {
            way = mul(way, -1.0);
        }
        out.push(Stand {
            name: g.name.clone(),
            nose: g.at,
            way,
            bridge: None,
            line: Vec::new(),
        });
    }
    for s in &mut out {
        if let Some(foot) = before(survey, s) {
            s.line = vec![foot, s.nose];
        }
    }
    out
}

/// Where the line of a stand meets the taxiway behind it.
fn before(survey: &Survey, stand: &Stand) -> Option<P2> {
    let back = mul(stand.way, -1.0);
    (4..60)
        .map(|k| add(stand.nose, mul(back, 2.0 * f64::from(k))))
        .find_map(|p| survey.taxi(p).filter(|t| t.2 < 1.2).map(|t| t.0))
}

struct Graph {
    at: Nodes,
    next: BTreeMap<i64, Vec<i64>>,
}

impl Graph {
    fn new(survey: &Survey) -> Self {
        let mut it = Self {
            at: Nodes::new(),
            next: BTreeMap::new(),
        };
        for t in &survey.taxiways {
            for (id, p) in t.nodes.iter().zip(&t.points) {
                it.at.insert(*id, *p);
            }
            for w in t.nodes.windows(2) {
                it.next.entry(w[0]).or_default().push(w[1]);
                it.next.entry(w[1]).or_default().push(w[0]);
            }
        }
        it
    }

    /// The shortest way from any of `from` to `to`.
    fn way(&self, from: &[i64], to: i64) -> Option<Vec<i64>> {
        let mut best: BTreeMap<i64, (f64, i64)> = BTreeMap::new();
        let mut open: Vec<(f64, i64)> = Vec::new();
        for id in from {
            best.insert(*id, (0.0, *id));
            open.push((0.0, *id));
        }
        while let Some(k) = (0..open.len()).min_by(|a, b| open[*a].0.total_cmp(&open[*b].0)) {
            let (so_far, id) = open.swap_remove(k);
            if id == to {
                let mut out = vec![id];
                let mut now = id;
                while best[&now].1 != now {
                    now = best[&now].1;
                    out.push(now);
                }
                out.reverse();
                return Some(out);
            }
            if best[&id].0 < so_far {
                continue;
            }
            for n in self.next.get(&id).into_iter().flatten() {
                let far = so_far + dist(self.at[&id], self.at[n]);
                if best.get(n).is_none_or(|b| far < b.0) {
                    best.insert(*n, (far, id));
                    open.push((far, *n));
                }
            }
        }
        None
    }

    /// The two ends of the piece of taxiway under a point.
    fn under(&self, p: P2) -> Option<[i64; 2]> {
        let pairs = self
            .next
            .iter()
            .flat_map(|(a, list)| list.iter().map(move |b| [*a, *b]));
        pairs
            .map(|[a, b]| (project(p, self.at[&a], self.at[&b]).1, [a, b]))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, pair)| pair)
    }

    fn points(&self, ids: &[i64]) -> Vec<P2> {
        ids.iter().map(|id| self.at[id]).collect()
    }
}

/// Nodes of the taxiways that lie on the runway between two distances, on the side
/// of the terminal.
fn on_runway(graph: &Graph, runway: &Runway, s: [f64; 2]) -> Vec<i64> {
    graph
        .at
        .iter()
        .filter(|(_, p)| {
            let q = runway.place(**p);
            q[0] > s[0] && q[0] < s[1] && q[1].abs() < 1.0
        })
        .map(|(id, _)| *id)
        .collect()
}

/// A line with a point every so often, its bends round.
fn even(points: &[P2], step: f64) -> Vec<P2> {
    let line = rounded(points, 4);
    let n = (long(&line) / step).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(n + 1);
    let (mut k, mut so_far) = (0, 0.0);
    for i in 0..=n {
        let s = long(&line) * i as f64 / n as f64;
        while k + 2 < line.len() && so_far + dist(line[k], line[k + 1]) < s {
            so_far += dist(line[k], line[k + 1]);
            k += 1;
        }
        let piece = dist(line[k], line[k + 1]).max(1e-9);
        out.push(lerp(
            line[k],
            line[k + 1],
            ((s - so_far) / piece).clamp(0.0, 1.0),
        ));
    }
    out
}

/// Bends of a plane are at least this wide: points nearer than that to a corner go.
fn eased(points: Vec<P2>, room: f64) -> Vec<P2> {
    let mut out: Vec<P2> = Vec::new();
    let last = points.len().saturating_sub(1);
    for (i, p) in points.into_iter().enumerate() {
        if i == 0 || i == last || out.last().is_none_or(|q| dist(*q, p) > room) {
            out.push(p);
        }
    }
    out
}

/// The way in, the push back and the way out of the busy stands.
pub fn trips(survey: &Survey, stands: &[Stand]) -> Vec<Trip> {
    let graph = Graph::new(survey);
    let Some(runway) = survey.runways.first() else {
        return Vec::new();
    };
    let exits = on_runway(&graph, runway, EXIT_M);
    let entries = on_runway(&graph, runway, [runway.displaced[0] * 0.2, ENTRY_M]);
    let mut out = Vec::new();
    for name in BUSY {
        let Some(stand) = stands.iter().find(|s| s.name == name && s.line.len() > 1) else {
            continue;
        };
        let foot = stand.line[0];
        // Where its wheels are when it stands.
        let stop = add(stand.nose, mul(stand.way, -NOSE_M));
        let Some(pair) = graph.under(foot) else {
            continue;
        };
        let to_foot = |ends: &[i64], backwards: bool| {
            let mut ways: Vec<Vec<P2>> = pair
                .iter()
                .filter_map(|id| graph.way(ends, *id))
                // Not past the stand and back.
                .filter(|ids| !(ids.contains(&pair[0]) && ids.contains(&pair[1])))
                .map(|ids| graph.points(&ids))
                .collect();
            ways.sort_by(|a, b| long(a).total_cmp(&long(b)));
            let mut way = ways.into_iter().next()?;
            way.push(foot);
            if backwards {
                way.reverse();
            }
            Some(way)
        };
        let (Some(mut arrive), Some(leave)) = (to_foot(&exits, false), to_foot(&entries, true))
        else {
            continue;
        };
        // It leaves the runway along it.
        let q = runway.place(arrive[0]);
        arrive.insert(0, runway.at(q[0] - 60.0, 0.0));
        arrive.push(stop);
        let north = unit(sub(leave[1], leave[0]));
        let pushed = add(foot, mul(north, -PUSH_M));
        let mut out_way = vec![pushed];
        out_way.extend(leave);
        let q = runway.place(out_way[out_way.len() - 1]);
        out_way.push(runway.at(q[0] + 70.0, 0.0));
        out.push(Trip {
            name: name.to_owned(),
            arrive: even(&eased(arrive, 9.0), 5.0),
            push: even(&[stop, foot, pushed], 4.0),
            leave: even(&eased(out_way, 9.0), 5.0),
        });
    }
    out
}

/// A plane that just stands there.
pub struct Parked {
    pub at: P2,
    pub way: P2,
    /// 0: the plane of the airlines, 1: a turboprop, 2: a small jet.
    pub kind: u8,
}

fn list(text: &mut String, name: &str, points: &[P2], terrain: &Terrain) {
    let _ = write!(text, "\"{name}\":[");
    for (k, p) in points.iter().enumerate() {
        let comma = if k > 0 { "," } else { "" };
        let _ = write!(
            text,
            "{comma}{:.2},{:.3},{:.2}",
            p[0],
            terrain.height(*p),
            p[1]
        );
    }
    text.push(']');
}

/// `flights.json`: the runway from where planes touch it, the trips and the planes
/// that stand.
pub fn file(
    survey: &Survey,
    trips: &[Trip],
    parked: &[Parked],
    terrain: &Terrain,
) -> (String, Vec<u8>) {
    let mut text = String::from("{");
    if let Some(r) = survey.runways.first() {
        let n = (r.long / 20.0) as usize;
        let line: Vec<P2> = (0..=n)
            .map(|k| r.at(r.long * k as f64 / n as f64, 0.0))
            .collect();
        list(&mut text, "runway", &line, terrain);
        let _ = write!(text, ",\"threshold\":{:.1},", r.displaced[0]);
    }
    text.push_str("\"trips\":[");
    for (i, t) in trips.iter().enumerate() {
        let comma = if i > 0 { "," } else { "" };
        let _ = write!(text, "{comma}\n{{\"gate\":\"{}\",", t.name);
        list(&mut text, "arrive", &t.arrive, terrain);
        text.push(',');
        list(&mut text, "push", &t.push, terrain);
        text.push(',');
        list(&mut text, "leave", &t.leave, terrain);
        text.push('}');
    }
    text.push_str("],\n\"parked\":[");
    for (i, p) in parked.iter().enumerate() {
        let comma = if i > 0 { "," } else { "" };
        let _ = write!(
            text,
            "{comma}[{:.2},{:.3},{:.2},{:.4},{}]",
            p.at[0],
            terrain.height(p.at),
            p.at[1],
            crate::geo::yaw_of(p.way),
            p.kind
        );
    }
    text.push_str("]}\n");
    ("flights.json".to_owned(), text.into_bytes())
}

/// Whether two stands with planes on them would touch.
pub fn free(taken: &[Parked], at: P2, room: f64) -> bool {
    taken.iter().all(|p| dist(p.at, at) > room)
}

/// The busy stands, whose planes come and go.
pub fn is_busy(stand: &Stand) -> bool {
    BUSY.contains(&stand.name.as_str())
}

pub const WHEELS_M: f64 = NOSE_M;
