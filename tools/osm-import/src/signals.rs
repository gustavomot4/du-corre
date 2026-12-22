//! When the lights of each junction turn. Along an avenue the lights share a
//! cycle and open one after the other, as if somebody drove by at the speed of
//! the traffic: for a few junctions that somebody comes one way, for the next
//! few the other way. Everywhere else each junction minds its own business.

use std::collections::BTreeMap;

use dc_world::StreetClass;
use dc_world::signals::Timing;

use crate::geo::{P2, dist, dot, hash, sub, unit};
use crate::streets::Network;

/// Lights of a street this close to each other are one junction, m.
const SAME_M: f64 = 32.0;
/// Further apart than this, a street's lights know nothing of each other, m.
const APART_M: f64 = 650.0;
/// This many in a row make a street one with a wave.
const IN_A_ROW: usize = 3;
/// How fast the wave goes, m/s.
const WAVE_MPS: [f64; 2] = [14.5, 12.0];

/// A junction with lights, or a crossing with lights of its own.
#[derive(Debug, Clone, Copy)]
pub struct Site {
    /// An edge of the street that goes first.
    pub main: usize,
    pub at: P2,
    /// The busiest street across it.
    pub across: Option<StreetClass>,
}

fn seed_of(p: P2) -> u64 {
    let cell = |v: f64| (v / 8.0).round() as i64 as u64;
    hash(cell(p[0]) ^ hash(cell(p[1])))
}

/// The cycle and the first way's part of it.
fn turns(class: StreetClass, across: Option<StreetClass>, seed: u64) -> (u8, u8) {
    let (short, steps) = match class {
        StreetClass::Trunk | StreetClass::Primary => (54, 3),
        StreetClass::Secondary => (48, 3),
        StreetClass::Tertiary => (42, 3),
        _ => (36, 4),
    };
    let cycle = short + 2 * (seed % steps) as u8;
    (cycle, share(cycle, class, across))
}

fn share(cycle: u8, class: StreetClass, across: Option<StreetClass>) -> u8 {
    let part = match across {
        // Only people cross here.
        None => 0.64,
        Some(other) => match other as i32 - class as i32 {
            ..=0 => 0.50,
            1 => 0.55,
            _ => 0.61,
        },
    };
    let room = f64::from(cycle) - 17.0;
    (f64::from(cycle) * part).round().clamp(17.0, room) as u8
}

/// One plan for each site, in their order.
pub fn timings(net: &Network, sites: &[Site]) -> Vec<Timing> {
    let mut out: Vec<Timing> = sites
        .iter()
        .map(|site| {
            let class = net.edges[site.main].class;
            let seed = seed_of(site.at);
            let (cycle_s, first_s) = turns(class, site.across, seed);
            Timing {
                cycle_s,
                lead_s: (seed >> 8) as u8 % cycle_s,
                first_s,
                seed: (seed >> 16) as u8,
                sleeps: class >= StreetClass::Tertiary,
            }
        })
        .collect();
    let mut streets: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, site) in sites.iter().enumerate() {
        let name = net.edges[site.main].name.as_str();
        if !name.is_empty() {
            streets.entry(name).or_default().push(i);
        }
    }
    for (name, members) in &streets {
        wave(net, sites, name, members, &mut out);
    }
    out
}

/// The two members furthest apart give the direction of the street.
fn axis(sites: &[Site], members: &[usize]) -> Option<P2> {
    let far = |from: P2| {
        members
            .iter()
            .map(|i| sites[*i].at)
            .max_by(|a, b| dist(*a, from).total_cmp(&dist(*b, from)))
    };
    let a = far(sites[*members.first()?].at)?;
    let b = far(a)?;
    (dist(a, b) > SAME_M).then(|| unit(sub(b, a)))
}

/// 1 or -1 when the whole street goes one way along `axis`, 0 when both do.
fn flow(net: &Network, name: &str, axis: P2) -> f64 {
    let (mut with, mut against) = (0.0, 0.0);
    for e in net.edges.iter().filter(|e| e.name == name) {
        let along = dot(e.at(e.length() * 0.5).1, axis);
        if along > 0.3 || !e.one_way {
            with += e.length();
        }
        if along < -0.3 || !e.one_way {
            against += e.length();
        }
    }
    if against < with * 0.1 {
        1.0
    } else if with < against * 0.1 {
        -1.0
    } else {
        0.0
    }
}

fn wave(net: &Network, sites: &[Site], name: &str, members: &[usize], out: &mut [Timing]) {
    let Some(axis) = axis(sites, members) else {
        return;
    };
    let mut row: Vec<(f64, usize)> = members
        .iter()
        .map(|i| (dot(sites[*i].at, axis), *i))
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // Whatever stands side by side turns as one.
    let mut spots: Vec<(f64, Vec<usize>)> = Vec::new();
    for (s, i) in row {
        match spots.last_mut() {
            Some((at, same)) if s - *at < SAME_M => same.push(i),
            _ => spots.push((s, vec![i])),
        }
    }
    let one_way = flow(net, name, axis);
    let whole = hash(name.bytes().fold(7, |h, b| hash(h ^ u64::from(b))));
    for run in spots.chunk_by(|a, b| b.0 - a.0 < APART_M) {
        if run.len() < IN_A_ROW {
            for (_, same) in run {
                let first = out[same[0]];
                for i in same {
                    out[*i] = first;
                }
            }
            continue;
        }
        let class = run
            .iter()
            .flat_map(|(_, same)| same)
            .map(|i| net.edges[sites[*i].main].class)
            .min()
            .unwrap_or(StreetClass::Tertiary);
        let (cycle, _) = turns(class, None, whole);
        let speed = WAVE_MPS[usize::from(class > StreetClass::Primary)];
        let mut way = if whole >> 9 & 1 == 0 { 1.0 } else { -1.0 };
        let mut left = 0;
        // When the green of the first way begins, s.
        let mut begins = (whole >> 20) as f64 % f64::from(cycle);
        let mut before = run[0].0;
        for (k, (s, same)) in run.iter().enumerate() {
            let seed = hash(whole ^ k as u64);
            if left == 0 {
                (way, left) = (-way, 3 + seed % 3);
            }
            left -= 1;
            let way = if one_way == 0.0 { way } else { one_way };
            begins += way * (s - before) / speed;
            before = *s;
            let across = same.iter().filter_map(|i| sites[*i].across).min();
            let lead = (-begins).rem_euclid(f64::from(cycle)) as u8;
            for i in same {
                out[*i] = Timing {
                    cycle_s: cycle,
                    lead_s: lead.min(cycle - 1),
                    first_s: share(cycle, class, across),
                    seed: (seed >> 16) as u8,
                    sleeps: class >= StreetClass::Tertiary,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{Buckets, Projection};
    use crate::osm::Osm;
    use dc_world::{Phase, Signal};
    use std::fmt::Write as _;

    /// An avenue heading east with a side street every 200 m.
    fn avenue(one_way: &str) -> (Network, Vec<Site>) {
        let (mut nodes, mut ways) = (Vec::new(), String::new());
        let mut line = String::new();
        for k in 0..12_i64 {
            let x = k as f64 * 200.0;
            nodes.push((k, [x, 0.0]));
            nodes.push((100 + k, [x, -80.0]));
            let _ = write!(line, r#"<nd ref="{k}"/>"#);
            let _ = write!(
                ways,
                r#"<way id="{}"><nd ref="{}"/><nd ref="{k}"/><tag k="highway" v="residential"/><tag k="name" v="S{k}"/></way>"#,
                200 + k,
                100 + k
            );
        }
        let _ = write!(
            ways,
            r#"<way id="1">{line}<tag k="highway" v="primary"/><tag k="name" v="A"/>{one_way}</way>"#
        );
        let projection = Projection::new(0.0, 0.0);
        let mut xml = String::from("<osm>");
        for (id, at) in nodes {
            let (lat, lon) = projection.to_geographic(at);
            let _ = write!(xml, r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}"/>"#);
        }
        xml += &ways;
        xml += "</osm>";
        let osm = Osm::parse(&xml, projection).unwrap_or_default();
        let net = Network::build(&osm, &[], &Buckets::default());
        let main = |at: P2| {
            let own = |i: &usize| net.edges[*i].name == "A";
            net.near(at, 5.0).into_iter().find(own).unwrap_or(0)
        };
        let sites = (0..12)
            .map(|k| {
                let at = [f64::from(k) * 200.0, 0.0];
                Site {
                    main: main(at),
                    at,
                    across: Some(StreetClass::Residential),
                }
            })
            .collect();
        (net, sites)
    }

    /// How many lights in a row somebody finds open at the pace of the wave.
    fn green(timings: &[Timing], start: f64, eastwards: bool) -> usize {
        let n = timings.len();
        (0..n)
            .filter(|k| {
                let i = if eastwards { *k } else { n - 1 - k };
                let phase = Phase {
                    timing: timings[i],
                    second: false,
                };
                let clock = start + *k as f64 * 200.0 / WAVE_MPS[0];
                phase.signal(clock, false) == Signal::Go
            })
            .count()
    }

    #[test]
    fn a_one_way_avenue_is_a_green_wave() {
        let (net, sites) = avenue(r#"<tag k="oneway" v="yes"/>"#);
        let timings = timings(&net, &sites);
        assert!(timings.iter().all(Timing::is_fair));
        let best = (0..60).map(|t| green(&timings, f64::from(t), true)).max();
        assert_eq!(best, Some(12));
    }

    #[test]
    fn on_a_two_way_avenue_the_wave_turns_and_nobody_gets_it_all() {
        let (net, sites) = avenue("");
        let timings = timings(&net, &sites);
        for eastwards in [true, false] {
            let runs: Vec<usize> = (0..60)
                .map(|t| green(&timings, f64::from(t), eastwards))
                .collect();
            let (best, worst) = (runs.iter().max(), runs.iter().min());
            assert!(best >= Some(&6) && best < Some(&12), "{runs:?}");
            assert!(worst < Some(&5), "{runs:?}");
        }
        // They do not open together.
        let leads: std::collections::BTreeSet<u8> = timings.iter().map(|t| t.lead_s).collect();
        assert!(leads.len() > 3, "{leads:?}");
    }
}
