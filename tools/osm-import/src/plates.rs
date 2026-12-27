//! The blue plates with the names of the streets, on posts at the corners.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use dc_world::{NamePlates, NameTable, PropKind, StreetClass};

use crate::geo::{P2, add, cross, dist, mul, right, sub, unit, yaw_of};
use crate::props::{AWAY_FROM_ANYTHING, Placed, Scene, Site};
use crate::streets::{Edge, Network};

/// Half of a plate, which may hang over nothing but the sidewalk.
const PLATE_M: f64 = 0.6;
/// Two posts of a junction, no more: one on each side of whoever arrives.
const POSTS: usize = 2;

/// How a street is called on its plate.
pub fn short(name: &str) -> String {
    const KINDS: [(&str, &str); 8] = [
        ("Rua", "R."),
        ("Avenida", "Av."),
        ("Alameda", "Al."),
        ("Praça", "Pça."),
        ("Largo", "Lgo."),
        ("Viaduto", "Vd."),
        ("Travessa", "Tv."),
        ("Ladeira", "Ld."),
    ];
    const TITLES: [(&str, &str); 14] = [
        ("Doutor", "Dr."),
        ("Doutora", "Dra."),
        ("Professor", "Prof."),
        ("Professora", "Profa."),
        ("General", "Gal."),
        ("Coronel", "Cel."),
        ("Conselheiro", "Cons."),
        ("Brigadeiro", "Brig."),
        ("Marechal", "Mal."),
        ("Capitão", "Cap."),
        ("Presidente", "Pres."),
        ("Senador", "Sen."),
        ("Engenheiro", "Eng."),
        ("Comendador", "Com."),
    ];
    let find = |list: &[(&str, &str)], word: &str| {
        let found = list.iter().find(|(long, _)| *long == word);
        found.map(|(_, short)| (*short).to_owned())
    };
    let words: Vec<&str> = name.split_whitespace().collect();
    let last = words.len().saturating_sub(1);
    let shorter = words.iter().enumerate().map(|(i, word)| {
        // "Rua da Consolação" but "Alameda" alone, and a title needs a name.
        let list: &[(&str, &str)] = match i {
            _ if i == last => &[],
            0 => &KINDS,
            _ => &TITLES,
        };
        find(list, word).unwrap_or_else(|| (*word).to_owned())
    });
    shorter.collect::<Vec<_>>().join(" ")
}

/// A street where it leaves a junction.
struct Arm {
    edge: usize,
    /// The junction is at the start of the edge.
    starts: bool,
    /// Out of the junction.
    away: P2,
}

impl Arm {
    fn station(&self, e: &Edge, from_junction: f64) -> f64 {
        if self.starts {
            from_junction
        } else {
            e.length() - from_junction
        }
    }

    /// A point of its kerb on one side, 1 being the right as one leaves, just
    /// outside the junction.
    fn kerb(&self, e: &Edge, side: f64) -> P2 {
        let slot = usize::from(!self.starts);
        let (p, _, half) = e.at(self.station(e, e.trim[slot].min(e.length() / 2.0)));
        add(p, mul(right(self.away), side * half))
    }
}

/// The named streets that leave each junction, around it. Nodes a few metres
/// apart are one junction, as they are for the lights.
fn junctions(net: &Network) -> Vec<Vec<Arm>> {
    let group = crate::markings::groups(net);
    let mut out: BTreeMap<usize, Vec<Arm>> = BTreeMap::new();
    for (i, e) in net.edges.iter().enumerate() {
        let street = e.class != StreetClass::Service && !e.link && !e.name.is_empty();
        if !street || e.bridge || group[e.start] == group[e.end] {
            continue;
        }
        for (node, starts) in [(e.start, true), (e.end, false)] {
            let reach = 12.0f64.min(e.length() / 2.0);
            let arm = |a: f64, b: f64| unit(sub(e.at(b).0, e.at(a).0));
            let length = e.length();
            let away = if starts {
                arm(0.0, reach)
            } else {
                arm(length, length - reach)
            };
            out.entry(group[node]).or_default().push(Arm {
                edge: i,
                starts,
                away,
            });
        }
    }
    let mut out: Vec<Vec<Arm>> = out.into_values().collect();
    for arms in &mut out {
        arms.sort_by(|a, b| {
            let angle = |v: P2| v[1].atan2(v[0]);
            angle(a.away)
                .total_cmp(&angle(b.away))
                .then(a.edge.cmp(&b.edge))
        });
    }
    out.retain(|arms| arms.len() > 1);
    out
}

/// A place for a post between two arms and what it shows, busier street first.
struct Corner {
    at: Vec<P2>,
    edges: [usize; 2],
    ways: [P2; 2],
}

/// Between one arm and the next one clockwise, seen from above.
fn corner(net: &Network, a: &Arm, b: &Arm) -> Option<Corner> {
    let (ea, eb) = (&net.edges[a.edge], &net.edges[b.edge]);
    let sine = cross(a.away, b.away);
    // Straight on, or side by side, there is no corner between them.
    if ea.name == eb.name || sine < 0.3 {
        return None;
    }
    let (pa, pb) = (a.kerb(ea, 1.0), b.kerb(eb, -1.0));
    // Where the two kerbs would meet if the corner were not round.
    let t = cross(sub(pb, pa), b.away) / sine;
    let meet = add(pa, mul(a.away, t));
    if dist(meet, pa) > 25.0 || dist(meet, pb) > 25.0 {
        return None;
    }
    let out = unit(add(a.away, b.away));
    let mut at: Vec<P2> = (3..22)
        .map(|k| add(meet, mul(out, f64::from(k) * 0.25)))
        .collect();
    // Where the corner is taken, a few metres along one of the streets.
    for along in [2.0, 4.0, 6.0, 8.0, 11.0, 14.0] {
        for (way, other) in [(a.away, b.away), (b.away, a.away)] {
            let start = add(meet, mul(way, along + 1.5));
            at.extend([0.9, 1.3, 1.8].map(|o| add(start, mul(unit(other), o))));
        }
    }
    let first = (ea.class, a.edge) <= (eb.class, b.edge);
    let pair = |x, y| if first { [x, y] } else { [y, x] };
    let ways = if first {
        [a.away, b.away]
    } else {
        [b.away, a.away]
    };
    Some(Corner {
        at,
        edges: pair(a.edge, b.edge),
        ways,
    })
}

/// What the plates of a post hold: along which way each one lies.
struct Post {
    at: P2,
    names: [String; 2],
    ways: [P2; 2],
}

/// The corners in the order they are tried: each time the one that shows most
/// names nobody has shown yet, then the one furthest from the posts there are.
fn choose(
    net: &Network,
    corners: Vec<Corner>,
    mut fits: impl FnMut(&Corner) -> Option<P2>,
) -> Vec<Post> {
    let mut left = corners;
    let mut shown: BTreeSet<&str> = BTreeSet::new();
    let mut out: Vec<Post> = Vec::new();
    while !left.is_empty() && out.len() < POSTS {
        let score = |c: &Corner| {
            let new = c
                .edges
                .iter()
                .filter(|e| !shown.contains(&*net.edges[**e].name));
            let far = out.iter().map(|p| dist(p.at, c.at[0])).fold(1e3, f64::min);
            new.count() as f64 * 1e4 + far
        };
        let best = (0..left.len()).max_by(|a, b| score(&left[*a]).total_cmp(&score(&left[*b])));
        let Some(corner) = best.map(|k| left.swap_remove(k)) else {
            break;
        };
        let Some(at) = fits(&corner) else { continue };
        let names = corner.edges.map(|e| net.edges[e].name.as_str());
        shown.extend(names);
        out.push(Post {
            at,
            names: names.map(short),
            ways: corner.ways,
        });
    }
    out
}

/// Junctions where two names meet, and those where the posts show them all.
#[derive(Debug, Default, Clone, Copy)]
pub struct Count {
    pub junctions: usize,
    pub complete: usize,
    pub posts: usize,
}

/// `more` are texts that others write on what they put.
pub fn place(
    scene: &Scene,
    site: &Site,
    ground: &impl Fn(P2) -> f64,
    placed: &mut Placed,
    more: &[String],
) -> (NameTable, Count) {
    let net = scene.net;
    let mut posts: Vec<Post> = Vec::new();
    let mut count = Count::default();
    for arms in junctions(net) {
        let next = arms.iter().cycle().skip(1);
        let corners: Vec<Corner> = arms
            .iter()
            .zip(next)
            .filter_map(|(a, b)| corner(net, a, b))
            .filter(|c| scene.region.holds(c.at[0], 6.0))
            .collect();
        if corners.is_empty() {
            continue;
        }
        let wanted: BTreeSet<String> = corners
            .iter()
            .flat_map(|c| c.edges.map(|e| short(&net.edges[e].name)))
            .collect();
        let chosen = choose(net, corners, |corner| {
            let clear = |p: &&P2| {
                let ends = |way: P2| [add(**p, mul(way, PLATE_M)), sub(**p, mul(way, PLATE_M))];
                let held = |q: P2| !site.on_road(q) && !scene.houses.blocked(q, 0.05);
                site.free(**p, 0.35, 0.3)
                    && corner.ways.into_iter().flat_map(ends).all(held)
                    && !placed.crowded(**p, &AWAY_FROM_ANYTHING)
            };
            corner.at.iter().find(clear).copied()
        });
        count.junctions += 1;
        let shown: BTreeSet<&String> = chosen.iter().flat_map(|p| &p.names).collect();
        count.complete += usize::from(wanted.iter().all(|n| shown.contains(n)));
        // At once: the next junction may be a few metres away.
        for post in &chosen {
            // The first plate lies along the X of the post.
            let facing = mul(right(post.ways[0]), -1.0);
            placed.put(PropKind::NamePost, post.at, ground(post.at), facing, 1.0);
        }
        posts.extend(chosen);
    }
    count.posts = posts.len();
    let plates = posts.iter().flat_map(|p| p.names.iter().cloned());
    let table = NameTable::new(plates.chain(more.iter().cloned()));
    let stands = placed.of_kind(PropKind::NamePost);
    for (prop, post) in stands.zip(&posts) {
        let [a, b] = post.ways.map(yaw_of);
        let index = |k: usize| table.find(&post.names[k]).unwrap_or(u16::MAX);
        prop.labels = NamePlates {
            names: [index(0), index(1)],
            turn: (b - a).rem_euclid(PI as f32),
        }
        .labels();
    }
    (table, count)
}

/// How far a plate is from lying along a street, as a sine.
#[cfg(test)]
pub fn askew(plate: P2, street: P2) -> f64 {
    cross(unit(plate), unit(street)).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::dot;

    #[test]
    fn names_are_shortened_as_on_the_plates() {
        for (long, plate) in [
            ("Rua Augusta", "R. Augusta"),
            ("Avenida Brigadeiro Luís Antônio", "Av. Brig. Luís Antônio"),
            ("Alameda Santos", "Al. Santos"),
            ("Praça da Sé", "Pça. da Sé"),
            ("Largo General Osório", "Lgo. Gal. Osório"),
            ("Viaduto do Chá", "Vd. do Chá"),
            ("Rua Doutor", "R. Doutor"),
            ("Rua Brigadeiro", "R. Brigadeiro"),
            (
                "Elevado Presidente João Goulart",
                "Elevado Pres. João Goulart",
            ),
            ("Rua", "Rua"),
        ] {
            assert_eq!(short(long), plate);
        }
    }

    #[test]
    fn a_corner_lies_between_its_two_streets() {
        assert!(askew([1.0, 0.0], [-2.0, 0.0]) < 1e-9);
        // East and south leave their corner to the south-east.
        let (east, south) = ([1.0, 0.0], [0.0, 1.0]);
        assert!(cross(east, south) > 0.0 && dot(right(east), south) > 0.0);
    }
}
