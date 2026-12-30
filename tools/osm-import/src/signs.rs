//! The traffic signs, chosen by what each street is: where it gives way, how
//! fast it is, which way it runs. The right of way comes from
//! `dc_world::priority`, which the drivers obey as well.

use std::collections::{BTreeMap, HashSet};

use dc_world::{Face, PropKind, Right, StreetClass};

use crate::geo::{P2, Rect, add, draw, inside, mul, right};
use crate::markings::inside_junction;
use crate::osm::Osm;
use crate::props::{AWAY_FROM_ANYTHING, Placed, Scene, Site, block_of, in_crossing};
use crate::streets::{Edge, Network};

/// From the kerb to the post: the plate reaches 0.31 m from it.
const POST_M: f64 = 0.45;
/// Between two of them.
const APART_M: f64 = 6.0;
/// Most of them in a block; the first asked for stay.
const MOST: usize = 14;
const REPEAT_LIMIT_M: f64 = 300.0;
/// Share of the quiet streets that say how fast one may go.
const QUIET_LIMITS: f64 = 0.3;
/// A school slows down the streets that pass this close, m.
const SCHOOL_M: f64 = 30.0;

/// A sign and where it may stand.
#[derive(Debug, Clone, Copy)]
struct Ask {
    face: Face,
    edge: usize,
    /// Read by who drives from the start of the edge to its end.
    forward: bool,
    /// On the left of who reads it instead of the right.
    left: bool,
    /// Stations from the best to the last that will do.
    reach: [f64; 2],
}

/// The limit of each edge, km/h.
pub fn limits(net: &Network, osm: &Osm) -> Vec<u32> {
    let told: BTreeMap<i64, u32> = osm
        .ways
        .iter()
        .filter_map(|w| Some((w.id, w.tags.get("maxspeed")?.parse().ok()?)))
        .collect();
    let schools = schools(osm);
    let edges = net.edges.iter();
    edges
        .map(|e| match (told.get(&e.way), e.class) {
            (Some(kmh), _) => *kmh,
            (_, StreetClass::Trunk | StreetClass::Primary | StreetClass::Secondary) => 50,
            _ if by_a_school(e, &schools).is_some() => 30,
            _ => 40,
        })
        .collect()
}

type Outline<'a> = (Rect, &'a Vec<Vec<P2>>);

fn schools(osm: &Osm) -> Vec<Outline<'_>> {
    let areas = osm.areas.iter();
    areas
        .filter(|a| a.tags.is("amenity", "school"))
        .map(|a| {
            let all = Rect::around(a.rings.iter().flatten());
            (all.grown(SCHOOL_M), &a.rings)
        })
        .collect()
}

/// The stretch of an edge that passes by a school.
fn by_a_school(e: &Edge, schools: &[Outline]) -> Option<[f64; 2]> {
    let near = |p: P2| {
        schools.iter().any(|(all, rings)| {
            let beside = (0..8).any(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 8.0).sin_cos();
                inside(add(p, [c * SCHOOL_M, s * SCHOOL_M]), rings)
            });
            all.contains(p) && beside
        })
    };
    let steps = (e.length() / 5.0) as usize;
    let stations = (0..=steps).map(|k| k as f64 * 5.0);
    let mut by = stations.filter(|s| near(e.at(*s).0));
    let first = by.next()?;
    Some([first, by.next_back().unwrap_or(first)])
}

/// The part of an edge outside its junctions.
fn open(e: &Edge) -> [f64; 2] {
    [e.trim[0], e.length() - e.trim[1]]
}

/// Somewhere cars drive and signs are for them.
fn street(net: &Network, i: usize) -> bool {
    let e = &net.edges[i];
    e.class != StreetClass::Service && !e.link && !e.bridge && !inside_junction(net, e)
}

/// Where a stretch goes on past one of its ends, over the few metres between two
/// carriageways: the edge and whether it is driven from its start.
fn onward(net: &Network, i: usize, forward: bool) -> Option<(usize, bool)> {
    let mut at = beyond(net, i, forward)?;
    for _ in 0..4 {
        if !inside_junction(net, &net.edges[at.0]) {
            break;
        }
        at = beyond(net, at.0, at.1)?;
    }
    Some(at)
}

fn beyond(net: &Network, i: usize, forward: bool) -> Option<(usize, bool)> {
    let e = &net.edges[i];
    let (slot, node) = if forward { (1, e.end) } else { (0, e.start) };
    let next = e.onward[slot]?;
    let from_start = net.edges[next].start == node;
    Some((next, from_start))
}

/// The stretch whose traffic goes on into this one.
fn came_from(net: &Network, i: usize, forward: bool) -> Option<usize> {
    let (before, away) = onward(net, i, !forward)?;
    // Seen from here one drives away along it; its traffic comes the other way.
    (!away || !net.edges[before].one_way).then_some(before)
}

fn stops(scene: &Scene, asks: &mut Vec<Ask>) {
    for halt in &scene.plan.halts {
        // A little before the line, or further back where something stands.
        let back = if halt.forward { -1.0 } else { 1.0 };
        asks.push(Ask {
            face: match halt.right {
                Right::Stop => Face::Stop,
                _ => Face::GiveWay,
            },
            edge: halt.edge,
            forward: halt.forward,
            left: false,
            reach: [halt.at + back * 1.0, halt.at + back * 13.0],
        });
    }
}

/// At the end of a one-way street, against whoever would turn into it.
fn no_entry(net: &Network, asks: &mut Vec<Ask>) {
    for (i, e) in net.edges.iter().enumerate() {
        if !street(net, i) || !e.one_way || e.class > StreetClass::Tertiary {
            continue;
        }
        // Where it goes on as another one-way street only some have it.
        let share = if e.onward[1].is_some() { 0.25 } else { 1.0 };
        let arms = net.nodes[e.end].ends.len();
        if arms < 3 || draw(e.way as u64 ^ (i as u64) << 32, 41) > share {
            continue;
        }
        let end = open(e)[1];
        for left in [false, true] {
            // The second only where the street is wide.
            if !left || e.width() > 9.0 {
                asks.push(Ask {
                    face: Face::NoEntry,
                    edge: i,
                    forward: false,
                    left,
                    reach: [end - 1.0, end - 12.0],
                });
            }
        }
    }
}

/// After the junction where the limit changes, and again every so often.
fn speed(net: &Network, limits: &[u32], asks: &mut Vec<Ask>) {
    let same =
        |a: usize, b: usize| limits[a] == limits[b] && net.edges[a].name == net.edges[b].name;
    for (i, e) in net
        .edges
        .iter()
        .enumerate()
        .filter(|(i, _)| street(net, *i))
    {
        for forward in [true, false] {
            // The street seen the other way tells what came before.
            let before = came_from(net, i, forward).filter(|j| same(i, *j));
            let Some(face) = Face::of_limit(limits[i]) else {
                continue;
            };
            // Quiet streets rarely say it: there are too many of them.
            let quiet = e.class >= StreetClass::Tertiary && limits[i] == 40;
            let seed = e.way as u64 ^ ((i * 2 + usize::from(forward)) as u64) << 32;
            let told = !quiet || draw(seed, 44) < QUIET_LIMITS;
            if before.is_some() || !told || (e.one_way && !forward) {
                continue;
            }
            let mut owed = 12.0;
            let mut seen = HashSet::new();
            let mut at = Some((i, forward));
            while let Some((j, forward)) = at.filter(|(j, _)| same(i, *j)) {
                if !seen.insert(j) {
                    break;
                }
                let e = &net.edges[j];
                let [from, to] = open(e);
                while street(net, j) && owed + 4.0 < to - from {
                    let last = (owed + 14.0).min(to - from - 2.0);
                    let station = |s: f64| if forward { from + s } else { to - s };
                    asks.push(Ask {
                        face,
                        edge: j,
                        forward,
                        left: false,
                        reach: [station(owed), station(last)],
                    });
                    owed += REPEAT_LIMIT_M;
                }
                owed = (owed - e.length()).max(6.0);
                at = onward(net, j, forward)
                    .filter(|(k, from_start)| *from_start || !net.edges[*k].one_way);
            }
        }
    }
}

/// Where a one-way street begins, or another one goes on as it.
fn one_way(net: &Network, asks: &mut Vec<Ask>) {
    for (i, e) in net.edges.iter().enumerate() {
        let before = came_from(net, i, true).map(|j| &net.edges[j]);
        let goes_on = before.is_some_and(|b| b.one_way && b.name == e.name);
        if !street(net, i) || !e.one_way || goes_on || net.nodes[e.start].ends.len() < 3 {
            continue;
        }
        let [from, to] = open(e);
        asks.push(Ask {
            face: Face::OneWay,
            edge: i,
            forward: true,
            left: false,
            reach: [from + 3.0, (from + 11.0).min(to)],
        });
    }
}

/// Before the streets that pass by a school.
fn school(net: &Network, osm: &Osm, asks: &mut Vec<Ask>) {
    let schools = schools(osm);
    for (i, e) in net
        .edges
        .iter()
        .enumerate()
        .filter(|(i, _)| street(net, *i))
    {
        let Some([first, last]) = by_a_school(e, &schools) else {
            continue;
        };
        let [from, to] = open(e);
        // Two corners so close that no stretch is left between them.
        if to < from {
            continue;
        }
        for forward in [true, false] {
            if !forward && e.one_way {
                continue;
            }
            let best = if forward {
                (first - 40.0).max(from + 4.0)
            } else {
                (last + 40.0).min(to - 4.0)
            };
            let back = if forward { 12.0 } else { -12.0 };
            asks.push(Ask {
                face: Face::School,
                edge: i,
                forward,
                left: false,
                reach: [best, (best + back).clamp(from, to)],
            });
        }
    }
}

/// Before a crossing that has no lights.
fn pedestrians(scene: &Scene, asks: &mut Vec<Ask>) {
    for z in scene.plan.zebras.iter().filter(|z| z.phase.is_none()) {
        let e = &scene.net.edges[z.edge];
        let [from, to] = open(e);
        for (forward, before) in [(true, z.at - from), (false, to - z.at)] {
            if !street(scene.net, z.edge) || before < 20.0 || (!forward && e.one_way) {
                continue;
            }
            let at = |away: f64| if forward { z.at - away } else { z.at + away };
            asks.push(Ask {
                face: Face::Pedestrians,
                edge: z.edge,
                forward,
                left: false,
                reach: [at(27.0f64.min(before - 2.0)), at(15.0)],
            });
        }
    }
}

/// On the sides where nobody parks, now and then.
fn no_parking(net: &Network, asks: &mut Vec<Ask>) {
    for (i, e) in net
        .edges
        .iter()
        .enumerate()
        .filter(|(i, _)| street(net, *i))
    {
        let share = match e.class {
            StreetClass::Trunk | StreetClass::Service => continue,
            StreetClass::Residential => 0.45,
            _ => 0.6,
        };
        let [from, to] = open(e);
        if to - from < 30.0 {
            continue;
        }
        // Cars are left on the right side first.
        let taken = dc_world::streets::parked_sides(e.class, e.width() as f32, e.one_way);
        for side in usize::from(taken)..2 {
            let seed = e.way as u64 ^ ((i * 2 + side) as u64) << 33;
            if draw(seed, 42) > share {
                continue;
            }
            let at = from + (to - from) * (0.35 + 0.3 * draw(seed, 43));
            asks.push(Ask {
                face: Face::NoParking,
                edge: i,
                // On a two-way street each side is read by its own traffic.
                forward: e.one_way || side == 0,
                left: e.one_way && side == 1,
                reach: [at, (at + 14.0).min(to)],
            });
        }
    }
}

/// How many were asked for and how many of those found a place.
pub type Count = BTreeMap<Face, [usize; 2]>;

pub fn place(
    scene: &Scene,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
) -> Count {
    let net = scene.net;
    let mut asks = Vec::new();
    // Whoever comes first gets the place.
    stops(scene, &mut asks);
    no_entry(net, &mut asks);
    speed(net, &limits(net, scene.osm), &mut asks);
    one_way(net, &mut asks);
    school(net, scene.osm, &mut asks);
    pedestrians(scene, &mut asks);
    no_parking(net, &mut asks);

    let mut away = AWAY_FROM_ANYTHING.to_vec();
    away.retain(|(kind, _)| *kind != PropKind::Sign);
    away.push((PropKind::Sign, APART_M));
    let mut by_block: BTreeMap<(i32, i32), usize> = BTreeMap::new();
    let mut count = Count::new();
    for ask in asks {
        // Outside the map nobody asked.
        let e = &net.edges[ask.edge];
        if !scene.region.holds(e.at(ask.reach[0]).0, 6.0) {
            continue;
        }
        let tally = count.entry(ask.face).or_default();
        tally[0] += 1;
        let Some((q, facing)) = spot(scene, site, placed, &ask, &away) else {
            continue;
        };
        let here = by_block.entry(block_of(q)).or_default();
        if *here >= MOST {
            continue;
        }
        *here += 1;
        tally[1] += 1;
        placed.put(PropKind::Sign, q, ground(q), facing, 1.0);
        placed.label(ask.face.labels());
    }
    count
}

/// The first place that will do, and where the sign looks from there.
fn spot(
    scene: &Scene,
    site: &Site,
    placed: &Placed,
    ask: &Ask,
    away: &[(PropKind, f64)],
) -> Option<(P2, P2)> {
    let e = &scene.net.edges[ask.edge];
    let [first, last] = ask.reach;
    let steps = (last - first).abs().ceil().max(1.0);
    (0..=steps as u32).find_map(|k| {
        let s = first + (last - first) * f64::from(k) / steps;
        let (p, d, half) = e.at(s);
        if s < 0.0 || s > e.length() || in_crossing(scene.plan, ask.edge, s, 0.2) {
            return None;
        }
        let travel = if ask.forward { d } else { mul(d, -1.0) };
        let outward = mul(right(travel), if ask.left { -1.0 } else { 1.0 });
        let q = add(p, mul(outward, site.kerb(p, outward, half)? + POST_M));
        let free = site.free(q, 0.3, 0.35) && site.walkable(q, 0.12) && !placed.crowded(q, away);
        free.then(|| (q, mul(travel, -1.0)))
    })
}

/// A neighbourhood without traffic lights, of four streets that cross, a
/// crossing in the middle of one and a school beside another.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::LazyLock;

    use dc_world::{Block, NamePlates, NameTable, Prop, Street, Surface};

    use super::*;
    use crate::build::{self, World};
    use crate::dem::Raster;
    use crate::geo::{Projection, Region, dist, dot, sub, unit};
    use crate::plates::{askew, short};
    use crate::props::facing;
    use crate::shrink::Plan;
    use crate::typology::Quarters;

    const AVENUE: &str = "Avenida Paulista";
    const LONG: &str = "Rua Haddock Lobo";
    const ONE_WAY: &str = "Rua Doutor Prova";

    type Tags<'a> = &'a [(&'a str, &'a str)];

    fn build(lights: bool) -> World {
        let projection = Projection::new(build::ORIGIN.0, build::ORIGIN.1);
        let signal = r#"<tag k="highway" v="traffic_signals"/>"#;
        let zebra = r#"<tag k="highway" v="crossing"/><tag k="crossing" v="uncontrolled"/>"#;
        let mut xml = String::from("<osm>");
        for (id, p, tags) in [
            (1, [-250.0, 0.0], ""),
            (2, [-100.0, 0.0], if lights { signal } else { "" }),
            (3, [120.0, 0.0], ""),
            (4, [250.0, 0.0], ""),
            (5, [-100.0, -240.0], ""),
            (6, [-100.0, 120.0], ""),
            (7, [-100.0, 240.0], ""),
            (8, [-250.0, 120.0], ""),
            (9, [120.0, 120.0], ""),
            (10, [250.0, 120.0], ""),
            (11, [120.0, 240.0], ""),
            (12, [120.0, 40.0], ""),
            (13, [120.0, -250.0], ""),
            (14, [-100.0, -130.0], zebra),
            (20, [0.0, 133.0], ""),
            (21, [40.0, 133.0], ""),
            (22, [40.0, 170.0], ""),
            (23, [0.0, 170.0], ""),
        ] {
            let (lat, lon) = projection.to_geographic(p);
            xml += &format!(r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}">{tags}</node>"#);
        }
        let prova = [
            ("name", ONE_WAY),
            ("highway", "tertiary"),
            ("oneway", "yes"),
            ("lanes", "2"),
        ];
        let mut told = prova.to_vec();
        told.push(("turn:lanes", "left|through;right"));
        let ways: [(i64, &[i64], Tags); 6] = [
            (
                100,
                &[1, 2, 3, 4],
                &[
                    ("name", AVENUE),
                    ("highway", "secondary"),
                    ("maxspeed", "60"),
                ],
            ),
            (
                101,
                &[5, 14, 2, 6, 7],
                &[("name", "Rua Augusta"), ("highway", "residential")],
            ),
            (
                102,
                &[8, 6, 9, 10],
                &[("name", LONG), ("highway", "residential"), ("oneway", "-1")],
            ),
            (103, &[11, 9, 12], &prova),
            (104, &[12, 3, 13], &told),
            (105, &[20, 21, 22, 23, 20], &[("amenity", "school")]),
        ];
        for (id, nodes, tags) in ways {
            xml += &format!(r#"<way id="{id}">"#);
            for n in nodes {
                xml += &format!(r#"<nd ref="{n}"/>"#);
            }
            for (k, v) in tags {
                xml += &format!(r#"<tag k="{k}" v="{v}"/>"#);
            }
            xml += "</way>";
        }
        xml += "</osm>";
        let osm = Osm::parse(&xml, projection).unwrap();
        let flat = Raster {
            origin: [-600.0, -600.0],
            step: [400.0, 400.0],
            nx: 4,
            nz: 4,
            values: vec![700.0; 16],
        };
        let nothing_moves = Plan {
            places: &[],
            streets: &[],
            gone: &[],
            works: false,
            raised: &[],
            sunk: &[],
            tunnels: &[],
            paved: &[],
            room: false,
            slide: None,
            lined: false,
            greens: None,
        };
        let region = Region::new(-1, 0, -1, 0);
        build::assemble_for_tests(
            osm,
            &flat,
            projection,
            region,
            &nothing_moves,
            &Quarters::default(),
        )
        .unwrap()
    }

    static TOWN: LazyLock<World> = LazyLock::new(|| build(false));
    static LIT: LazyLock<World> = LazyLock::new(|| build(true));

    fn all(world: &World, kind: PropKind) -> Vec<(P2, Prop)> {
        let blocks: &[Block] = &world.full;
        let mut out = Vec::new();
        for b in blocks {
            let (x, z) = b.id.origin();
            for p in b.props.iter().filter(|p| p.kind == kind) {
                let at = [p.position[0] + x, p.position[2] + z].map(f64::from);
                out.push((at, *p));
            }
        }
        out
    }

    fn signs(world: &World, face: Face) -> Vec<(P2, P2)> {
        let all = all(world, PropKind::Sign).into_iter();
        all.filter(|(_, p)| Face::from_labels(p.labels) == Some(face))
            .map(|(at, p)| (at, facing(p.yaw)))
            .collect()
    }

    /// The street a thing on the sidewalk belongs to, the way it runs there and
    /// how far to the right of its centreline the thing is.
    fn beside(world: &World, p: P2) -> (&Street, P2, f64) {
        let ground = |q: [f32; 3]| [f64::from(q[0]), f64::from(q[2])];
        let mut best = (f64::MAX, &world.streets.streets[0], [0.0; 2], 0.0);
        for s in &world.streets.streets {
            for w in s.points.windows(2) {
                let (a, b) = (ground(w[0]), ground(w[1]));
                let (t, d) = crate::geo::project(p, a, b);
                let way = unit(sub(b, a));
                let away = d - f64::from(s.width_m) / 2.0;
                if away < best.0 {
                    let on = crate::geo::lerp(a, b, t);
                    best = (away, s, way, dot(sub(p, on), right(way)));
                }
            }
        }
        (best.1, best.2, best.3)
    }

    #[test]
    fn whoever_must_give_way_reads_it_and_nobody_else_does() {
        let right_of_way = dc_world::RightOfWay::new(&TOWN.streets);
        let stops = signs(&TOWN, Face::Stop);
        let mut expected = 0;
        for (i, s) in TOWN.streets.streets.iter().enumerate() {
            for at_end in [false, true] {
                let k = if at_end { s.points.len() - 1 } else { 0 };
                let end = [f64::from(s.points[k][0]), f64::from(s.points[k][2])];
                let near = |(p, look): &&(P2, P2)| {
                    let (street, way, _) = beside(&TOWN, *p);
                    let against = if at_end { -1.0 } else { 1.0 };
                    std::ptr::eq(street, s)
                        && dist(*p, end) < 25.0
                        && dot(*look, way) * against > 0.9
                };
                let told = stops.iter().filter(near).count();
                let must = right_of_way.at(i, at_end) == Right::Stop;
                assert_eq!(told, usize::from(must), "{} at {end:?}", s.name);
                expected += told;
            }
        }
        // Twice before the avenue, once at each side of the longer street, and
        // the one-way streets where they arrive.
        assert_eq!((expected, stops.len()), (6, 6));
    }

    #[test]
    fn where_there_are_lights_nothing_says_stop() {
        let near = |world: &World| {
            let stops = signs(world, Face::Stop).into_iter();
            stops
                .filter(|(p, _)| dist(*p, [-100.0, 0.0]) < 40.0)
                .count()
        };
        assert_eq!((near(&TOWN), near(&LIT)), (2, 0));
        assert!(LIT.notes.painted[0] < TOWN.notes.painted[0]);
    }

    #[test]
    fn a_limit_is_the_one_of_its_street() {
        let mut seen = 0;
        for face in [Face::Limit30, Face::Limit40, Face::Limit50, Face::Limit60] {
            for (p, _) in signs(&TOWN, face) {
                let (street, _, _) = beside(&TOWN, p);
                let expected = match street.name.as_str() {
                    AVENUE => Face::Limit60,
                    // Beside the school, and only there.
                    LONG if (-100.0..120.0).contains(&p[0]) => Face::Limit30,
                    _ => Face::Limit40,
                };
                assert_eq!(face, expected, "{} at {p:?}", street.name);
                seen += 1;
            }
        }
        assert!(
            signs(&TOWN, Face::Limit60).len() >= 2 && seen >= 3,
            "{seen}"
        );
        assert!(!signs(&TOWN, Face::School).is_empty());
    }

    #[test]
    fn signs_agree_with_the_way_the_street_runs() {
        let one_way = signs(&TOWN, Face::OneWay);
        let no_entry = signs(&TOWN, Face::NoEntry);
        for (list, towards) in [(&one_way, -1.0), (&no_entry, 1.0)] {
            for (p, look) in list {
                let (street, way, _) = beside(&TOWN, *p);
                assert!(street.one_way && dot(*look, way) * towards > 0.9, "{p:?}");
            }
        }
        // Whoever reads any of the others drives with the traffic, by the kerb
        // on the right unless the street has only one way.
        for (p, prop) in all(&TOWN, PropKind::Sign) {
            let face = Face::from_labels(prop.labels).unwrap();
            let (street, way, aside) = beside(&TOWN, p);
            let with = -dot(facing(prop.yaw), way);
            assert!(with.abs() > 0.9, "{face:?} at {p:?}");
            if face != Face::NoEntry {
                assert!(with > 0.0 || !street.one_way, "{face:?} at {p:?}");
                assert!(aside * with > 0.0 || street.one_way, "{face:?} at {p:?}");
            }
        }
    }

    #[test]
    fn nobody_parks_where_a_sign_forbids_it() {
        let list = signs(&TOWN, Face::NoParking);
        assert!(!list.is_empty());
        for (p, _) in list {
            let (street, _, aside) = beside(&TOWN, p);
            let taken = match street.parked_sides() {
                0 => false,
                1 => aside > 0.0,
                _ => true,
            };
            assert!(!taken, "{} at {p:?}", street.name);
        }
    }

    #[test]
    fn a_crossing_without_lights_is_announced_both_ways() {
        let list = signs(&TOWN, Face::Pedestrians);
        let near = list
            .iter()
            .filter(|(p, _)| dist(*p, [-100.0, -130.0]) < 32.0);
        let ways: Vec<f64> = near.map(|(_, look)| look[1].signum()).collect();
        assert_eq!(ways.len(), 2);
        assert_eq!(ways.iter().sum::<f64>(), 0.0);
    }

    #[test]
    fn signs_keep_their_distance_and_a_block_is_not_a_forest_of_them() {
        let list = all(&TOWN, PropKind::Sign);
        for (i, (p, _)) in list.iter().enumerate() {
            for (q, _) in &list[i + 1..] {
                assert!(dist(*p, *q) > APART_M - 0.01, "{p:?} {q:?}");
            }
        }
        for block in &TOWN.full {
            let signs = block.props.iter().filter(|p| p.kind == PropKind::Sign);
            assert!(signs.count() <= MOST);
        }
    }

    #[test]
    fn every_corner_names_its_streets_and_each_plate_lies_along_its_own() {
        let posts = all(&TOWN, PropKind::NamePost);
        let table = NameTable::decode(&TOWN.names.encode()).unwrap();
        assert_eq!(posts.len(), 8);
        let count = TOWN.notes.plates;
        assert_eq!((count.junctions, count.complete, count.posts), (4, 4, 8));
        for (p, prop) in posts {
            let plates = NamePlates::from_labels(prop.labels);
            // Rotated around +Y from the X of the post, as in the shader.
            let along = |turn: f32| {
                let yaw = f64::from(prop.yaw + turn);
                [yaw.cos(), -yaw.sin()]
            };
            for (name, turn) in plates.names.into_iter().zip([0.0, plates.turn]) {
                let shown = table.get(name).unwrap();
                let mut near = TOWN.streets.streets.iter().filter(|s| {
                    let (a, b) = (s.points[0], s.points[s.points.len() - 1]);
                    let ends = [a, b].map(|q| [f64::from(q[0]), f64::from(q[2])]);
                    let way = sub(ends[1], ends[0]);
                    // Less than five degrees.
                    short(&s.name) == shown
                        && ends.iter().any(|e| dist(*e, p) < 15.0)
                        && askew(along(turn), way) < 0.087
                });
                assert!(near.next().is_some(), "{shown} at {p:?}");
            }
            assert!(plates.names[0] != plates.names[1]);
        }
        let expected = [
            "Av. Paulista",
            "R. Augusta",
            "R. Dr. Prova",
            "R. Haddock Lobo",
        ];
        assert_eq!(table.texts(), expected);
    }

    #[test]
    fn the_word_is_painted_before_the_line_inside_its_lane() {
        // Rua Augusta at the avenue has one lane each way: the word of those who
        // come from the north lies to the west of the middle.
        let mut paint: Vec<P2> = Vec::new();
        for b in &TOWN.full {
            let (x, z) = b.id.origin();
            for m in b.meshes.iter().filter(|m| m.surface == Surface::Marking) {
                paint.extend(
                    m.positions
                        .iter()
                        .map(|p| [p[0] + x, p[2] + z].map(f64::from)),
                );
            }
        }
        let word: Vec<P2> = paint
            .iter()
            .copied()
            .filter(|p| p[0] < -100.4 && p[0] > -104.5 && p[1] < -7.5 && p[1] > -12.0)
            .collect();
        assert!(word.len() > 30, "{}", word.len());
        // From the kerb and from the middle, m.
        assert!(
            word.iter().all(|p| p[0] > -103.7 && p[0] < -100.1),
            "{word:?}"
        );
        // Six arms have to stop. In the two lanes of one there is room to drive
        // only between the parked cars, and both say it.
        assert_eq!(TOWN.notes.painted[0], 7);
        // Two lanes before the avenue, and the second row 25 m from the line.
        assert_eq!(TOWN.notes.painted[1], 4);
    }
}
