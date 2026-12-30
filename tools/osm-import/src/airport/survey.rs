//! What the map of the city knows of the airport, in the frame of the world:
//! runways from north to south, taxiways, aprons, hangars and the terminal.

use std::collections::BTreeMap;

use crate::geo::{P2, Region, add, cross, dist, dot, inside, lerp, mul, project, right, sub, unit};
use crate::osm::{Area, Osm};

/// Half of a runway and of a taxiway, m.
pub const RUNWAY_HALF_M: f64 = 22.5;
pub const TAXIWAY_HALF_M: f64 = 10.5;

pub struct Runway {
    /// Its northern end, where the paint starts and the asphalt does too.
    pub from: P2,
    pub ahead: P2,
    pub long: f64,
    /// Asphalt before each threshold where nobody may land, m.
    pub displaced: [f64; 2],
    /// What is written at each end.
    pub names: [String; 2],
}

impl Runway {
    pub fn at(&self, s: f64, lat: f64) -> P2 {
        let along = add(self.from, mul(self.ahead, s));
        add(along, mul(right(self.ahead), lat))
    }

    /// Metres along it and to the right of its middle.
    pub fn place(&self, p: P2) -> P2 {
        let d = sub(p, self.from);
        [dot(d, self.ahead), dot(d, right(self.ahead))]
    }

    /// The strip between two distances, `half` metres to each side.
    pub fn strip(&self, s: [f64; 2], lat: [f64; 2]) -> Vec<P2> {
        vec![
            self.at(s[0], lat[0]),
            self.at(s[1], lat[0]),
            self.at(s[1], lat[1]),
            self.at(s[0], lat[1]),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Hangar,
    Roof,
    House,
}

pub struct Shed {
    pub id: i64,
    pub ring: Vec<P2>,
    pub high: f64,
    pub used: Use,
}

/// Streets this near the terminal are its own, m.
pub const ACCESS_M: f64 = 150.0;

pub struct Taxiway {
    pub name: String,
    pub nodes: Vec<i64>,
    pub points: Vec<P2>,
}

pub struct Gate {
    pub name: String,
    /// Where the nose of a plane stops.
    pub at: P2,
}

pub struct Survey {
    pub site: Vec<P2>,
    /// The longest first.
    pub runways: Vec<Runway>,
    pub taxiways: Vec<Taxiway>,
    pub aprons: Vec<Vec<P2>>,
    pub sheds: Vec<Shed>,
    pub terminal: Vec<P2>,
    /// The cover of the pavement before the terminal.
    pub porch: Vec<P2>,
    /// Bridges to the planes, from the terminal on.
    pub bridges: Vec<Vec<P2>>,
    pub roads: Vec<Vec<P2>>,
    pub holds: Vec<P2>,
    pub gates: Vec<Gate>,
    pub trees: Vec<P2>,
    pub tower: Option<Vec<P2>>,
    /// Over the avenue, to the terminal.
    pub footbridge: Vec<P2>,
    /// Names of the streets that lead to the terminal, "" where they have none.
    pub access: Vec<String>,
}

fn ring(a: &Area) -> &[P2] {
    a.rings.first().map_or(&[], Vec::as_slice)
}

/// To the nearest wall of a building.
pub fn away_from(p: P2, ring: &[P2]) -> f64 {
    (0..ring.len())
        .map(|k| project(p, ring[k], ring[(k + 1) % ring.len()]).1)
        .fold(f64::MAX, f64::min)
}

pub fn middle(ring: &[P2]) -> P2 {
    let sum = ring.iter().fold([0.0; 2], |a, b| add(a, *b));
    mul(sum, 1.0 / ring.len().max(1) as f64)
}

/// Default height of what nobody measured, m.
const LOW_M: f64 = 5.0;

impl Survey {
    pub fn read(region: Region, osm: &Osm) -> Option<Self> {
        let of = |kind: &'static str| osm.areas.iter().filter(move |a| a.tags.is("aeroway", kind));
        let site = of("aerodrome")
            .find(|a| a.tags.has("icao") && ring(a).iter().all(|p| region.holds(*p, 4.0)))?;
        let site = ring(site).to_vec();
        let rings = [site.clone()];
        let here = |p: P2| inside(p, &rings);
        let runways = runways(osm);
        if runways.is_empty() {
            return None;
        }
        let lines = |keep: &dyn Fn(&crate::osm::Way) -> bool| -> Vec<Taxiway> {
            let ways = osm.ways.iter().filter(|w| w.nodes.len() > 1 && keep(w));
            ways.map(|w| Taxiway {
                name: w.tags.get("ref").unwrap_or_default().to_owned(),
                nodes: w.nodes.clone(),
                points: osm.points(w),
            })
            .collect()
        };
        let terminal = of("terminal").map(ring).next()?.to_vec();
        let mut porch = Vec::new();
        let mut sheds = Vec::new();
        let mut tower = None;
        for a in osm.areas.iter().filter(|a| a.tags.has("building")) {
            let r = ring(a);
            let m = middle(r);
            // It stands before the terminal, wall to wall.
            let beside = r.iter().filter(|p| terminal.contains(p)).count() > 8;
            if beside && !a.tags.is("aeroway", "terminal") {
                porch = r.to_vec();
                continue;
            }
            if a.tags.is("aeroway", "terminal") || !here(m) {
                continue;
            }
            if a.tags.get("name").is_some_and(|n| n.contains("Torre de C")) {
                tower = Some(r.to_vec());
            }
            sheds.push(Shed {
                id: a.id,
                ring: r.to_vec(),
                high: a.tags.metres("height").unwrap_or(LOW_M).clamp(2.6, 30.0),
                used: if a.tags.is("aeroway", "hangar") || a.tags.is("building", "hangar") {
                    Use::Hangar
                } else if a.tags.is("building", "roof") {
                    Use::Roof
                } else {
                    Use::House
                },
            });
        }
        let points = |kind: &'static str| {
            let nodes = osm.nodes.iter().filter(move |n| n.tags.is("aeroway", kind));
            nodes.filter(|n| here(n.at))
        };
        let mut gates: Vec<Gate> = points("gate")
            .map(|n| Gate {
                name: n.tags.get("ref").unwrap_or_default().to_owned(),
                at: n.at,
            })
            .collect();
        gates.sort_by(|a, b| a.name.cmp(&b.name));
        let mut bridges: Vec<Vec<P2>> = lines(&|w| w.tags.is("aeroway", "jet_bridge"))
            .into_iter()
            .map(|b| b.points)
            .filter(|b| b.len() > 1)
            .collect();
        for b in &mut bridges {
            let away = |p: P2| away_from(p, &terminal);
            if away(b[0]) > away(b[b.len() - 1]) {
                b.reverse();
            }
        }
        bridges.sort_by(|a, b| a[0][1].total_cmp(&b[0][1]));
        let access = osm
            .ways
            .iter()
            .filter(|w| {
                w.tags.is("highway", "unclassified")
                    && osm
                        .points(w)
                        .iter()
                        .any(|p| away_from(*p, &terminal) < ACCESS_M)
            })
            .map(|w| w.tags.get("name").unwrap_or_default().to_owned())
            .collect();
        Some(Self {
            access,
            runways,
            taxiways: lines(&|w| w.tags.is("aeroway", "taxiway")),
            aprons: of("apron")
                .map(|a| ring(a).to_vec())
                .filter(|r| r.iter().any(|p| here(*p)))
                .collect(),
            sheds,
            porch,
            bridges,
            roads: lines(&|w| {
                w.tags.is("highway", "service")
                    && w.tags.get("tunnel").is_none()
                    && w.tags.get("covered").is_none()
            })
            .into_iter()
            .map(|r| r.points)
            .filter(|r| r.iter().filter(|p| here(**p)).count() * 2 > r.len())
            .collect(),
            holds: points("holding_position").map(|n| n.at).collect(),
            gates,
            trees: osm
                .nodes
                .iter()
                .filter(|n| n.tags.is("natural", "tree") && here(n.at))
                .map(|n| n.at)
                .collect(),
            tower,
            footbridge: lines(&|w| {
                w.tags.is("highway", "footway") && w.tags.yes("bridge") && w.tags.has("name")
            })
            .into_iter()
            .map(|b| b.points)
            .find(|b| {
                let near = |p: &P2| terminal.iter().any(|t| dist(*t, *p) < 25.0);
                near(&b[0]) || near(&b[b.len() - 1])
            })
            .unwrap_or_default(),
            terminal,
            site,
        })
    }

    /// The nearest point of the middle of a taxiway, and the way it goes there.
    pub fn taxi(&self, p: P2) -> Option<(P2, P2, f64)> {
        self.taxiways
            .iter()
            .flat_map(|t| t.points.windows(2))
            .map(|w| {
                let (t, d) = project(p, w[0], w[1]);
                (lerp(w[0], w[1], t), unit(sub(w[1], w[0])), d)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }
}

/// Pieces of the same strip put together, each from north to south.
fn runways(osm: &Osm) -> Vec<Runway> {
    let pieces: Vec<(&crate::osm::Way, Vec<P2>)> = osm
        .ways
        .iter()
        .filter(|w| w.tags.is("aeroway", "runway") && w.nodes.len() > 1)
        .map(|w| (w, osm.points(w)))
        .filter(|(_, p)| p.len() > 1)
        .collect();
    let mut out = Vec::new();
    for (way, points) in &pieces {
        if way.tags.is("runway", "displaced_threshold") {
            continue;
        }
        let (mut a, mut b) = (points[0], points[points.len() - 1]);
        if a[1] > b[1] {
            (a, b) = (b, a);
        }
        let ahead = unit(sub(b, a));
        let mut displaced = [0.0; 2];
        let (mut from, mut to) = (a, b);
        for (other, line) in &pieces {
            let ends = [line[0], line[line.len() - 1]];
            if other.id == way.id || cross(ahead, unit(sub(ends[1], ends[0]))).abs() > 0.05 {
                continue;
            }
            for (near, far) in [(ends[0], ends[1]), (ends[1], ends[0])] {
                if dist(near, a) < 6.0 {
                    displaced[0] = dist(far, a);
                    from = add(a, mul(ahead, -displaced[0]));
                }
                if dist(near, b) < 6.0 {
                    displaced[1] = dist(far, b);
                    to = add(b, mul(ahead, displaced[1]));
                }
            }
        }
        let mut names = way.tags.get("ref").unwrap_or("17/35").split('/');
        let mut name = || names.next().unwrap_or_default().to_owned();
        out.push(Runway {
            from,
            ahead,
            long: dist(from, to),
            displaced,
            names: [name(), name()],
        });
    }
    out.sort_by(|a, b| b.long.total_cmp(&a.long));
    out
}

/// Kept in the order of the map, so that the same data gives the same routes.
pub type Nodes = BTreeMap<i64, P2>;
