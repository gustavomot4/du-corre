//! What closes the lots along the sidewalks: walls with gates before the
//! houses, railings with hedges and gardens before the apartments, hoardings
//! round what is empty. Shops and offices stay open. Walls are solid.

use std::collections::{BTreeMap, HashMap};

use dc_world::{BlockId, StreetClass, Surface};
use rayon::prelude::*;

use crate::buildings::{Body, Buildings, Kind};
use crate::decks::Decks;
use crate::dressing::{self, Trim};
use crate::geo::{
    Buckets, P2, Rect, Region, add, dist, draw, hash, inside, lerp, mul, project, right, sub, unit,
};
use crate::ground::{KERB_M, Partition, ROSE_GARDEN, is_paved_square};
use crate::madalena;
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::old_town;
use crate::osm::Osm;
use crate::poly::{self, Shapes};
use crate::shrink::Greens;
use crate::station::Station;
use crate::streets::Network;
use crate::terrain::Terrain;
use crate::woods::Woods;

/// Pieces the front of a lot is decided in.
const PIECE_M: f64 = 1.6;
/// How far back the building of a lot may stand.
const LOT_M: f64 = 28.0;
/// From the edge of the sidewalk to the middle of the wall.
const INSET_M: f64 = 0.1;
const THICK_M: f64 = 0.15;
/// Walls are cut this short to follow the ground.
const STEP_M: f64 = 5.0;
/// Below the ground, where it falls between two points.
const FOOT_M: f64 = 0.35;
/// Less wall than this, touching no house, is left out.
const LONELY_M: f64 = 6.0;
const RETURN_M: f64 = 13.0;

/// Style of `Surface::Bars`, in its `b`.
const PLAIN_BARS: u8 = 0;
const POINTED_BARS: u8 = 1;
const WIRE_MESH: u8 = 2;
const ELECTRIC: u8 = 3;

/// How a lot meets the sidewalk.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fence {
    Masonry {
        trim: Trim,
        detail: u8,
        height: f64,
    },
    /// Bars over a low wall.
    Rail {
        base: f64,
        height: f64,
        bars: u8,
    },
    Glass {
        height: f64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Front {
    fence: Fence,
    seed: u8,
    kind: Kind,
    /// Width of the car gate and what it is made of.
    gate: Option<(f64, Trim)>,
    wicket: bool,
    /// Depth of the garden behind it, if there is room.
    garden: f64,
    hedge: bool,
    electric: bool,
    guardhouse: bool,
    /// Has a painting from end to end, over its gates too.
    art: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Edge {
    /// Not on a sidewalk, or closed by a building.
    Closed,
    /// Paved like the sidewalk up to the building, this deep.
    Open(f64),
    Fenced(u64, Front),
}

/// One stretch of wall, straight on the plan.
#[derive(Debug, Clone)]
struct Run {
    /// Points with the distance along the front.
    line: Vec<(P2, f64)>,
    outward: P2,
    front: Front,
    luck: u64,
    /// Walls between this lot and the next, from the ends inwards.
    returns: Vec<[P2; 2]>,
    /// Where the paths of a park go through, with their gates always open.
    openings: Vec<[f64; 2]>,
}

pub struct Yards {
    runs: BTreeMap<(i32, i32), Vec<Run>>,
    /// Every wall on the plan, to keep trees out of them.
    walls: Vec<[P2; 2]>,
    /// Where nothing may stand, though it is open: its box and its outline.
    kept_clear: Option<(Rect, Vec<Vec<P2>>)>,
    index: Buckets,
    gardens: Vec<Shapes>,
    forecourts: Vec<Shapes>,
}

/// What the lots lie between.
pub struct Around<'a> {
    pub net: &'a Network,
    pub houses: &'a Buildings,
    pub decks: &'a Decks,
    pub woods: &'a Woods,
    pub station: Option<&'a Station>,
    pub greens: Option<Greens>,
}

struct Place<'a> {
    net: &'a Network,
    houses: &'a Buildings,
    decks: &'a Decks,
    woods: &'a Woods,
    pavement: HashMap<(i32, i32), Vec<Vec<P2>>>,
    station: Option<&'a Station>,
    cemeteries: Vec<(Rect, &'a Vec<Vec<P2>>)>,
    parks: Vec<(Rect, &'a Vec<Vec<P2>>)>,
    /// Every wood has its railing.
    wild: bool,
    /// Squares to walk across.
    squares: Vec<(Rect, &'a Vec<Vec<P2>>)>,
    /// The garden whose fence comes with its house.
    fenced: Vec<Vec<P2>>,
    /// Fuel stations, which cars go through.
    pumps: Vec<Rect>,
}

/// Bare ground this close to a paved square belongs to it.
const SQUARE_M: f64 = 22.0;
/// Unless a house stands this close behind it.
const NEXT_DOOR_M: f64 = 4.0;

fn block_of(p: P2) -> (i32, i32) {
    let id = BlockId::containing(p[0] as f32, p[1] as f32);
    (id.x, id.z)
}

impl Place<'_> {
    fn on_pavement(&self, p: P2) -> bool {
        self.pavement
            .get(&block_of(p))
            .is_some_and(|rings| inside(p, rings))
    }

    /// The street a piece looks at: its way and whether it is the avenue.
    fn street(&self, p: P2, outward: P2) -> Option<(u64, bool, StreetClass)> {
        let ahead = add(p, mul(outward, 1.0));
        self.net
            .near(ahead, 18.0)
            .into_iter()
            .map(|i| &self.net.edges[i])
            .filter(|e| !e.bridge)
            .map(|e| (e.nearest(ahead).1 - e.width() / 2.0, e))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            // Nobody opens a gate to an expressway.
            .filter(|(_, e)| !e.express)
            .map(|(_, e)| (hash(e.way as u64), e.name == "Avenida Paulista", e.class))
    }

    fn by_a_square(&self, p: P2) -> bool {
        self.squares.iter().any(|(b, rings)| {
            let sides = rings.iter().flat_map(|r| r.windows(2));
            b.grown(SQUARE_M).contains(p)
                && (inside(p, rings)
                    || sides
                        .into_iter()
                        .any(|s| project(p, s[0], s[1]).1 < SQUARE_M))
        })
    }

    /// Lawns have nothing around them; parks do.
    fn judge_green(&self, middle: P2, outward: P2) -> Edge {
        if inside(add(middle, mul(outward, -0.6)), &self.fenced) || old_town::is_open_lawn(middle) {
            return Edge::Closed;
        }
        let deep = add(middle, mul(outward, -3.0));
        let park = self
            .parks
            .iter()
            .position(|(b, rings)| b.contains(deep) && inside(deep, rings))
            .or_else(|| (self.wild && self.woods.holds(deep)).then_some(self.parks.len()));
        match (park, self.street(middle, outward)) {
            (Some(i), Some(_)) if !self.decks.covers(middle, 2.0) => {
                Edge::Fenced(i as u64, park_front())
            }
            _ => Edge::Closed,
        }
    }

    fn judge(&self, middle: P2, outward: P2) -> Edge {
        let inward = mul(outward, -1.0);
        let inside_garden = |by: f64| inside(add(middle, mul(outward, by)), &self.fenced);
        let open = old_town::is_open_ground(middle);
        if open || self.decks.covers(middle, 2.0) || inside_garden(0.6) || inside_garden(-0.6) {
            return Edge::Closed;
        }
        let Some((street, avenue, class)) = self.street(middle, outward) else {
            return Edge::Closed;
        };
        if class == StreetClass::Service {
            return Edge::Open(0.0);
        }
        // Cars come and go.
        if self
            .station
            .is_some_and(|s| s.holds(add(middle, inward), 0.6))
        {
            return Edge::Open(0.0);
        }
        if self.pumps.iter().any(|b| b.contains(middle)) {
            return Edge::Open(0.0);
        }
        if self.houses.blocked(add(middle, mul(inward, 0.35)), 0.45) {
            return Edge::Closed;
        }
        if madalena::is_painted(self.net, None, middle, outward) {
            return Edge::Fenced(street, painted_wall(street));
        }
        // Nobody rents a shop behind a wall.
        if let Some(away) = self.houses.door_ahead(middle, inward) {
            return Edge::Open(away + 0.5);
        }
        // What is left between a square and the street is not the garden of the
        // house on the other side of it.
        let square = self.by_a_square(middle);
        let owner = self.houses.ahead(middle, inward, LOT_M);
        let Some(owner) = owner.filter(|o| !square || o.away < NEXT_DOOR_M) else {
            let grave = self.cemeteries.iter().any(|(b, rings)| {
                b.contains(middle) && inside(add(middle, mul(inward, 4.0)), rings)
            });
            if (avenue || square) && !grave {
                return Edge::Open(12.0);
            }
            return Edge::Fenced(street, empty_lot(street, grave));
        };
        let body = &self.houses.bodies[owner.body];
        let id = hash(body.seed);
        match before(body, id, &owner, avenue) {
            Some(front) => Edge::Fenced(id, front),
            None => Edge::Open((owner.away + 0.5).min(14.0)),
        }
    }
}

/// The railing round a park, painted green.
fn park_front() -> Front {
    Front {
        fence: Fence::Rail {
            base: 0.35,
            height: 2.2,
            bars: POINTED_BARS,
        },
        seed: 5,
        kind: Kind::Public,
        gate: Some((3.0, Trim::Slats)),
        wicket: false,
        garden: 0.0,
        hedge: false,
        electric: false,
        guardhouse: false,
        art: false,
    }
}

/// Of the alley of paintings, taller than others.
fn painted_wall(luck: u64) -> Front {
    Front {
        fence: Fence::Masonry {
            trim: Trim::Plaster,
            detail: 15,
            height: 2.7 + 1.2 * draw(luck, 62),
        },
        kind: Kind::House,
        gate: None,
        art: true,
        ..empty_lot(luck, true)
    }
}

fn empty_lot(luck: u64, grave: bool) -> Front {
    let seed = luck as u8;
    let pick = draw(luck, 61);
    let fence = if grave {
        Fence::Masonry {
            trim: Trim::Plaster,
            detail: 15,
            height: 2.7,
        }
    } else if pick < 0.34 {
        Fence::Masonry {
            trim: Trim::Hoarding,
            detail: 0,
            height: 2.2,
        }
    } else if pick < 0.70 {
        Fence::Masonry {
            trim: Trim::Blocks,
            detail: 0,
            height: 2.4,
        }
    } else {
        Fence::Rail {
            base: 0.4,
            height: 2.3,
            bars: WIRE_MESH,
        }
    };
    Front {
        fence,
        seed,
        kind: Kind::Industrial,
        gate: (!grave).then_some((4.0, Trim::Sheet)),
        wicket: false,
        garden: 0.0,
        hedge: false,
        electric: false,
        guardhouse: false,
        art: false,
    }
}

/// The building a lot belongs to, as seen from the sidewalk.
#[derive(Debug, Clone, Copy)]
pub struct Owner {
    pub body: usize,
    pub away: f64,
    /// Right behind the piece, and not beside it.
    pub ahead: bool,
}

/// What a building has between itself and the sidewalk. `None` when open.
fn before(body: &Body, id: u64, owner: &Owner, avenue: bool) -> Option<Front> {
    let (style, floors) = (body.style(), body.floors);
    let luck = |n: u64| draw(id, 70 + n);
    let base = Front {
        fence: Fence::Masonry {
            trim: Trim::Blocks,
            detail: 0,
            height: 2.4,
        },
        seed: style.seed,
        kind: style.kind,
        gate: None,
        wicket: false,
        garden: 0.0,
        hedge: false,
        electric: false,
        guardhouse: false,
        art: false,
    };
    let garden = |deepest: f64| (owner.away - 1.0).clamp(0.0, deepest);
    let bars = if luck(9) < 0.4 {
        POINTED_BARS
    } else {
        PLAIN_BARS
    };
    match body.kind {
        // The old houses bring the fence of their garden: landmarks/houses.rs.
        Kind::Painted | Kind::Gallery | Kind::Landmark => None,
        Kind::TypeA | Kind::TypeB | Kind::TypeC => None,
        Kind::Shop => (!owner.ahead).then_some(base),
        Kind::Office if avenue || owner.ahead && luck(1) < 0.65 => None,
        Kind::House => {
            let height = 2.05 + 0.75 * luck(2);
            let plaster = style.family() != 1 && luck(3) < 0.5;
            let wall = |trim, detail| Fence::Masonry {
                trim,
                detail,
                height,
            };
            let fence = match (luck(4) * 6.0) as u32 {
                0 | 1 if plaster => wall(Trim::Wall, 0),
                0 | 1 => wall(Trim::Plaster, (luck(5) * 16.0) as u8),
                2 => wall(Trim::Stone, 0),
                3 => wall(Trim::Brick, 0),
                _ => Fence::Rail {
                    base: 0.35 + 0.5 * luck(6),
                    height,
                    bars,
                },
            };
            let gates = [Trim::Slats, Trim::Sheet, Trim::Slats, Trim::Wood];
            Some(Front {
                fence,
                gate: Some((2.9, gates[(luck(7) * 4.0) as usize % 4])),
                wicket: true,
                garden: if luck(8) < 0.6 { garden(3.0) } else { 0.0 },
                electric: luck(10) < 0.35,
                ..base
            })
        }
        Kind::Apartments if avenue && luck(1) < 0.6 => None,
        Kind::Apartments => Some(Front {
            fence: if style.family() == 4 && luck(1) < 0.7 {
                Fence::Glass { height: 2.3 }
            } else if luck(4) < 0.2 {
                Fence::Masonry {
                    trim: Trim::Wall,
                    detail: 0,
                    height: 2.5,
                }
            } else {
                Fence::Rail {
                    base: 0.45,
                    height: 2.35,
                    bars,
                }
            },
            gate: Some((3.4, Trim::Slats)),
            wicket: true,
            garden: garden(4.5),
            hedge: luck(5) < 0.65,
            electric: luck(10) < 0.3,
            guardhouse: floors > 6 && owner.away > 4.0,
            ..base
        }),
        Kind::Office | Kind::Public => Some(Front {
            fence: Fence::Rail {
                base: 0.5,
                height: 2.2,
                bars,
            },
            gate: Some((3.8, Trim::Slats)),
            garden: garden(5.0),
            hedge: luck(5) < 0.4,
            ..base
        }),
        Kind::Industrial => Some(Front {
            gate: Some((4.2, Trim::Sheet)),
            electric: luck(10) < 0.5,
            ..base
        }),
    }
}

impl Yards {
    pub fn build(
        parts: &[Partition],
        region: Region,
        osm: &Osm,
        &Around {
            net,
            houses,
            decks,
            woods,
            station,
            greens,
        }: &Around,
    ) -> Self {
        let rings = |s: &Shapes| s.iter().flat_map(poly::to_rings).collect::<Vec<_>>();
        let place = Place {
            net,
            houses,
            decks,
            woods,
            station,
            pavement: region
                .blocks()
                .zip(parts)
                .map(|(id, p)| ((id.x, id.z), rings(&p.pavement)))
                .collect(),
            cemeteries: osm
                .areas
                .iter()
                .filter(|a| crate::graves::is_cemetery(a))
                .map(|a| (Rect::around(a.rings.iter().flatten()), &a.rings))
                .collect(),
            parks: osm
                .areas
                .iter()
                .filter(|a| match greens {
                    Some(greens) => greens.railed.contains(&a.id),
                    None => a.tags.is("leisure", "park"),
                })
                .map(|a| (Rect::around(a.rings.iter().flatten()), &a.rings))
                .filter(|(b, _)| (b.max[0] - b.min[0]) * (b.max[1] - b.min[1]) > 6000.0)
                .collect(),
            wild: greens.is_none(),
            squares: osm
                .areas
                .iter()
                .filter(|a| is_paved_square(a))
                .map(|a| (Rect::around(a.rings.iter().flatten()), &a.rings))
                .collect(),
            fenced: osm
                .areas
                .iter()
                .filter(|a| a.id == ROSE_GARDEN)
                .flat_map(|a| a.rings.clone())
                .collect(),
            pumps: osm
                .areas
                .iter()
                .filter(|a| woods.stairs && a.tags.is("amenity", "fuel"))
                .map(|a| {
                    // The roof alone, or all of the station.
                    let room = if a.tags.has("building") { 11.0 } else { 1.5 };
                    Rect::around(a.rings.iter().flatten()).grown(room)
                })
                .collect(),
        };
        let blocks: Vec<((i32, i32), &Partition)> =
            region.blocks().map(|id| (id.x, id.z)).zip(parts).collect();
        let made: Vec<(Vec<Run>, Shapes, Shapes)> = blocks
            .par_iter()
            .map(|(_, part)| {
                let mut runs = Vec::new();
                let mut open = Shapes::new();
                for (shapes, green) in [(&part.lot, false), (&part.grass, true)] {
                    for ring in rings(shapes) {
                        runs.extend(fronts_of(&ring, &place, green, &mut open));
                    }
                }
                let forecourt = poly::intersect(&poly::union(&open), &part.lot);
                let beds: Shapes = runs.iter().flat_map(Run::beds).collect();
                let garden = if beds.is_empty() {
                    beds
                } else {
                    poly::keep_larger_than(poly::intersect(&poly::union(&beds), &part.lot), 1.5)
                };
                (runs, garden, poly::keep_larger_than(forecourt, 0.5))
            })
            .collect();
        let mut runs = Vec::new();
        let (mut gardens, mut forecourts) = (Vec::new(), Vec::new());
        for (r, g, f) in made {
            runs.push(r);
            gardens.push(g);
            forecourts.push(f);
        }
        let mut walls: Vec<[P2; 2]> = Vec::new();
        for run in runs.iter().flatten() {
            walls.extend(run.line.windows(2).map(|w| [w[0].0, w[1].0]));
            walls.extend(&run.returns);
        }
        let mut index = Buckets::default();
        for (i, wall) in walls.iter().enumerate() {
            index.insert(i, &Rect::around(wall));
        }
        Self {
            runs: blocks.iter().map(|b| b.0).zip(runs).collect(),
            walls,
            kept_clear: station.map(Station::outline),
            index,
            gardens,
            forecourts,
        }
    }

    /// Turns the gardens from lot into grass and paves what is open.
    pub fn plant(&self, parts: &mut [Partition]) {
        parts
            .par_iter_mut()
            .zip(self.gardens.par_iter().zip(&self.forecourts))
            .for_each(|(part, (garden, forecourt))| {
                if !forecourt.is_empty() {
                    part.lot = poly::subtract(&part.lot, forecourt);
                    part.sidewalk = poly::join(&part.sidewalk, forecourt);
                }
                if !garden.is_empty() {
                    let garden = poly::intersect(garden, &part.lot);
                    part.lot = poly::subtract(&part.lot, &garden);
                    part.grass = poly::join(&part.grass, &garden);
                }
            });
    }

    /// Whether something this wide would stand in a wall, or where cars come
    /// and go.
    pub fn blocked(&self, p: P2, margin: f64) -> bool {
        let clear = self.kept_clear.as_ref();
        if clear.is_some_and(|(bounds, lot)| bounds.contains(p) && inside(p, lot)) {
            return true;
        }
        self.index.near(p, margin).into_iter().any(|i| {
            let [a, b] = self.walls[i];
            project(p, a, b).1 < margin
        })
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        for run in self.runs.get(&(id.x, id.z)).into_iter().flatten() {
            run.emit(terrain, block);
        }
    }

    /// The walls with a painting: their ends, where they look, how tall they are and
    /// their luck.
    pub fn canvases(&self) -> Vec<([P2; 2], P2, f64, u64)> {
        let painted = self.runs.values().flatten().filter(|r| r.front.art);
        painted
            .flat_map(|r| {
                let face = mul(r.outward, THICK_M / 2.0);
                r.line.windows(2).enumerate().map(move |(k, w)| {
                    let ends = [w[0].0, w[1].0].map(|p| add(p, face));
                    let luck = hash(r.luck ^ (w[0].0[0] * 8.0) as i64 as u64 ^ (k as u64) << 40);
                    (ends, r.outward, r.front.height(), luck)
                })
            })
            .collect()
    }

    /// Length of all fronts, for the summary.
    pub fn length(&self) -> f64 {
        self.runs.values().flatten().map(Run::length).sum()
    }
}

/// Follows the outline of a lot and splits it by who stands behind.
fn fronts_of(ring: &[P2], place: &Place, green: bool, open: &mut Shapes) -> Vec<Run> {
    let mut pieces: Vec<(P2, P2, P2, Edge)> = Vec::new();
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let length = dist(a, b);
        if length < 0.02 {
            continue;
        }
        let side = right(unit(sub(b, a)));
        let n = (length / PIECE_M).ceil() as usize;
        for m in 0..n {
            let (p, q) = (
                lerp(a, b, m as f64 / n as f64),
                lerp(a, b, (m + 1) as f64 / n as f64),
            );
            let middle = lerp(p, q, 0.5);
            let outward = [1.0, -1.0]
                .map(|s| mul(side, s))
                .into_iter()
                .find(|o| place.on_pavement(add(middle, mul(*o, 0.25))));
            let (outward, edge) = match outward {
                Some(o) if green => (o, place.judge_green(middle, o)),
                Some(o) => (o, place.judge(middle, o)),
                None => (side, Edge::Closed),
            };
            if let Edge::Open(deep) = edge
                && deep > 0.6
            {
                let deep = mul(outward, -deep);
                open.push(poly::piece(&[p, q, add(q, deep), add(p, deep)]));
            }
            pieces.push((p, q, outward, edge));
        }
    }
    // Start where something changes, so that no front is cut in two.
    let same = |x: &Edge, y: &Edge| match (x, y) {
        (Edge::Fenced(i, _), Edge::Fenced(j, _)) => i == j,
        (Edge::Open(_), Edge::Open(_)) => true,
        _ => x == y,
    };
    let n = pieces.len();
    let start = (0..n)
        .find(|k| !same(&pieces[(k + n - 1) % n].3, &pieces[*k].3))
        .unwrap_or(0);
    pieces.rotate_left(start);
    let mut out = Vec::new();
    let mut k = 0;
    while k < n {
        let mut end = k + 1;
        while end < n && same(&pieces[k].3, &pieces[end].3) {
            end += 1;
        }
        if let Edge::Fenced(luck, front) = pieces[k].3 {
            let first = out.len();
            let next = &pieces[end % n].3;
            let before = &pieces[(k + n - 1) % n].3;
            out.extend(runs_along(
                &pieces[k..end],
                luck,
                front,
                [
                    !green && matches!(before, Edge::Open(_)),
                    !green && *next != Edge::Closed,
                ],
                place,
            ));
            if green || place.woods.stairs {
                for run in &mut out[first..] {
                    run.open_for(place.woods);
                }
            }
        }
        k = end;
    }
    out
}

/// One run for each straight part of a front.
fn runs_along(
    pieces: &[(P2, P2, P2, Edge)],
    luck: u64,
    front: Front,
    ends: [bool; 2],
    place: &Place,
) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for (p, q, outward, _) in pieces {
        let shift = mul(*outward, -INSET_M);
        let (p, q) = (add(*p, shift), add(*q, shift));
        match out.last_mut() {
            Some(run) if crate::geo::dot(run.outward, *outward) > 0.97 => {
                if let Some((last, s)) = run.line.last().copied() {
                    let s = s + dist(last, q);
                    // Points in the middle of a straight line say nothing.
                    let straight = run.line.len() > 1 && {
                        let (before, _) = run.line[run.line.len() - 2];
                        crate::geo::dot(unit(sub(last, before)), unit(sub(q, last))) > 0.9995
                    };
                    if straight {
                        run.line.pop();
                    }
                    run.line.push((q, s));
                }
            }
            _ => out.push(Run {
                line: vec![(p, 0.0), (q, dist(p, q))],
                outward: *outward,
                front,
                luck,
                returns: Vec::new(),
                openings: Vec::new(),
            }),
        }
    }
    out.retain(|r| r.length() > 0.5);
    // Only the longest part has the gates.
    let longest = (0..out.len()).max_by(|a, b| out[*a].length().total_cmp(&out[*b].length()));
    for (k, run) in out.iter_mut().enumerate() {
        if Some(k) != longest || run.length() < 2.4 {
            run.front.gate = None;
            run.front.wicket = false;
            run.front.guardhouse = false;
        }
    }
    let last = out.len();
    for (k, run) in out.iter_mut().enumerate() {
        let inward = mul(run.outward, -1.0);
        let corners = [
            (k == 0 && ends[0]).then(|| run.line[0].0),
            (k + 1 == last && ends[1])
                .then(|| run.line.last().map(|l| l.0))
                .flatten(),
        ];
        for from in corners.into_iter().flatten() {
            let mut deep = 0.0;
            while deep < RETURN_M {
                let p = add(from, mul(inward, deep + 0.5));
                if place.houses.blocked(p, 0.05) || place.on_pavement(p) {
                    break;
                }
                deep += 0.5;
            }
            // Without a building at its end it would close nothing.
            if (1.0..RETURN_M).contains(&deep) {
                run.returns.push([from, add(from, mul(inward, deep + 0.4))]);
            }
        }
    }
    // A few metres between two empty lots, with no house at either end, would be a
    // gate alone in the middle of the pavement.
    let long: f64 = out.iter().map(Run::length).sum();
    let ends = [
        out.first().map(|r| r.line[0].0),
        out.last().and_then(|r| r.line.last()).map(|l| l.0),
    ];
    let held = ends
        .into_iter()
        .flatten()
        .any(|p| place.houses.blocked(p, 0.8));
    if long < LONELY_M && !held && out.iter().all(|r| r.returns.is_empty()) {
        out.clear();
    }
    out
}

/// What fills an interval of a front.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fill {
    Fence,
    Gate(Trim),
    Wicket,
    /// Between two pillars, its leaves pushed inwards.
    Opening,
}

impl Run {
    fn length(&self) -> f64 {
        self.line.last().map_or(0.0, |l| l.1)
    }

    fn at(&self, s: f64) -> P2 {
        for w in self.line.windows(2) {
            if s <= w[1].1 {
                return lerp(w[0].0, w[1].0, (s - w[0].1) / (w[1].1 - w[0].1).max(1e-9));
            }
        }
        self.line.last().map_or([0.0; 2], |l| l.0)
    }

    /// Leaves room for every path that crosses it.
    fn open_for(&mut self, woods: &Woods) {
        for w in self.line.windows(2) {
            let gates = woods.gates(w[0].0, w[1].0);
            self.openings
                .extend(gates.into_iter().map(|g| g.map(|s| w[0].1 + s)));
        }
        if !self.openings.is_empty() {
            self.front.gate = None;
        }
    }

    /// Fence, gates and fence again, along the front.
    fn fills(&self) -> Vec<(f64, f64, Fill)> {
        let length = self.length();
        if !self.openings.is_empty() {
            let mut out = Vec::new();
            let mut s = 0.0;
            for [from, to] in &self.openings {
                out.push((s, *from, Fill::Fence));
                out.push((*from, *to, Fill::Opening));
                s = *to;
            }
            out.push((s, length, Fill::Fence));
            return out;
        }
        let Some((wide, trim)) = self.front.gate else {
            return vec![(0.0, length, Fill::Fence)];
        };
        if length < wide + 0.8 {
            return vec![(0.0, length, Fill::Gate(trim))];
        }
        let wicket = if self.front.wicket && length > wide + 3.0 {
            1.0
        } else {
            0.0
        };
        let taken = wide + if wicket > 0.0 { wicket + 0.5 } else { 0.0 };
        let from = 0.3 + (length - taken - 0.6) * draw(self.luck, 81);
        let mut out = vec![
            (0.0, from, Fill::Fence),
            (from, from + wide, Fill::Gate(trim)),
        ];
        let mut s = from + wide;
        if wicket > 0.0 {
            out.push((s, s + 0.5, Fill::Fence));
            out.push((s + 0.5, s + 0.5 + wicket, Fill::Wicket));
            s += 0.5 + wicket;
        }
        out.push((s, length, Fill::Fence));
        out
    }

    /// Ground for the garden behind each closed interval.
    fn beds(&self) -> Shapes {
        if self.front.garden < 0.9 {
            return Shapes::new();
        }
        let deep = mul(self.outward, -self.front.garden);
        self.fills()
            .iter()
            .filter(|(a, b, f)| *f == Fill::Fence && b - a > 0.8)
            .map(|(a, b, _)| {
                let (p, q) = (self.at(*a), self.at(*b));
                poly::piece(&[p, q, add(q, deep), add(p, deep)])
            })
            .collect()
    }

    fn emit(&self, terrain: &Terrain, block: &mut BlockBuilder) {
        let front = &self.front;
        let paint = |trim: Trim, detail: u8| dressing::paint(front.seed, trim, detail, front.kind);
        for (from, to, fill) in self.fills() {
            if to - from < 0.03 {
                continue;
            }
            if fill == Fill::Opening {
                self.pillars(from, to, terrain, block);
                continue;
            }
            // Cut at the bends and where the ground asks for it.
            let n = ((to - from) / STEP_M).ceil().max(1.0) as usize;
            let mut cuts: Vec<f64> = (0..=n)
                .map(|k| from + (to - from) * k as f64 / n as f64)
                .chain(
                    self.line
                        .iter()
                        .map(|l| l.1)
                        .filter(|s| *s > from + 0.02 && *s < to - 0.02),
                )
                .collect();
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < 0.02);
            for (k, w) in cuts.windows(2).enumerate() {
                let ends = [k == 0, k + 2 == cuts.len()];
                let panel = Panel::new(self.at(w[0]), self.at(w[1]), w[0], self.outward, terrain);
                match fill {
                    Fill::Fence => {
                        panel.fence(front, ends, &paint, block);
                        if front.hedge && front.garden > 0.9 {
                            let tall = 0.9 + 0.5 * draw(self.luck, 82);
                            panel.shifted(-0.55).boxed(
                                [-0.05, tall],
                                0.6,
                                ends,
                                paint(Trim::Hedge, 0),
                                block,
                            );
                        }
                    }
                    Fill::Gate(trim) => {
                        let detail = (self.luck >> 9) as u8;
                        panel.sheet(
                            [0.04, front.height()],
                            Surface::Trim,
                            paint(trim, detail),
                            block,
                        );
                        panel.solid(front.height(), block);
                    }
                    Fill::Wicket => {
                        let color = paint(Trim::Slats, (self.luck >> 9) as u8);
                        panel.sheet(
                            [0.04, 2.15_f64.min(front.height())],
                            Surface::Trim,
                            color,
                            block,
                        );
                        panel.solid(front.height(), block);
                    }
                    Fill::Opening => {}
                }
            }
            if front.guardhouse && fill == Fill::Wicket {
                self.guardhouse(to + 1.1, terrain, block);
            }
        }
        for [a, b] in &self.returns {
            let d = unit(sub(*b, *a));
            let length = dist(*a, *b);
            let n = (length / STEP_M).ceil().max(1.0) as usize;
            for k in 0..n {
                let at = |k: usize| lerp(*a, *b, k as f64 / n as f64);
                let panel = Panel::new(
                    at(k),
                    at(k + 1),
                    length * k as f64 / n as f64,
                    right(d),
                    terrain,
                );
                let trim = if front.seed.is_multiple_of(3) {
                    Trim::Wall
                } else {
                    Trim::Blocks
                };
                panel.boxed([-FOOT_M, 2.1], THICK_M, [false; 2], paint(trim, 0), block);
                panel.solid(2.1, block);
            }
        }
    }

    /// The two pillars of an open gate, and its leaves along the path inside.
    fn pillars(&self, from: f64, to: f64, terrain: &Terrain, block: &mut BlockBuilder) {
        const SIDE_M: f64 = 0.52;
        let front = &self.front;
        let paint = |trim: Trim, detail: u8| dressing::paint(front.seed, trim, detail, front.kind);
        let inward = mul(self.outward, -1.0);
        let tall = front.height() + 0.35;
        let leaf = ((to - from) / 2.0).min(1.7);
        for (s, k) in [(from, -1.0), (to, 1.0)] {
            // A path along the end of the railing leaves room for one only.
            if (k < 0.0 && s < 0.01) || (k > 0.0 && s > self.length() - 0.01) {
                continue;
            }
            let (a, b) = (self.at(s), self.at(s + k * SIDE_M));
            let floor = terrain.height(a) + KERB_M;
            let around = dressing::FRONT | dressing::BACK | dressing::ENDS;
            let shelf = |grow: f64, y: [f64; 2]| {
                let d = mul(unit(sub(b, a)), grow);
                dressing::Shelf {
                    a: sub(a, d),
                    b: add(b, d),
                    outward: self.outward,
                    out: [-SIDE_M / 2.0 - grow, SIDE_M / 2.0 + grow],
                    y: y.map(|v| floor + v),
                    v0: floor,
                }
            };
            let body = shelf(0.0, [-FOOT_M, tall]);
            body.emit(block, Surface::Trim, around, paint(Trim::Stone, 0));
            for t in body.triangles(around, [0; 4]) {
                block.collide(Surface::Concrete, t);
            }
            shelf(0.07, [tall, tall + 0.14]).emit(
                block,
                Surface::Trim,
                around | dressing::TOP | dressing::BOTTOM,
                paint(Trim::Moulding, 0),
            );
            // Pushed all the way in, out of everybody's way.
            let hinge = add(a, mul(inward, SIDE_M / 2.0));
            let side = mul(unit(sub(b, a)), 0.12);
            let ends = [add(hinge, side), add(add(hinge, side), mul(inward, leaf))];
            Panel::new(ends[0], ends[1], 0.0, unit(side), terrain).sheet(
                [0.06, front.height()],
                Surface::Bars,
                paint(Trim::Metal, POINTED_BARS),
                block,
            );
        }
    }

    /// Where the doorman sits, right behind the gate.
    fn guardhouse(&self, s: f64, terrain: &Terrain, block: &mut BlockBuilder) {
        if s + 1.0 > self.length() {
            return;
        }
        let front = &self.front;
        let paint = |trim: Trim| dressing::paint(front.seed, trim, 0, front.kind);
        let inward = mul(self.outward, -1.0);
        let (a, b) = (self.at(s - 0.95), self.at(s + 0.95));
        let middle = add(lerp(a, b, 0.5), mul(inward, 1.3));
        let floor = terrain.height(middle) + KERB_M;
        let body = |grow: f64, y: [f64; 2]| {
            let d = mul(unit(sub(b, a)), grow);
            dressing::Shelf {
                a: sub(a, d),
                b: add(b, d),
                outward: self.outward,
                out: [-2.2 - grow, -0.25 + grow],
                y: y.map(|v| floor + v),
                v0: floor,
            }
        };
        let around = dressing::FRONT | dressing::BACK | dressing::ENDS;
        body(0.0, [-0.3, 1.05]).emit(block, Surface::Trim, around, paint(Trim::Wall));
        body(-0.02, [1.05, 2.1]).emit(block, Surface::Trim, around, paint(Trim::Window));
        body(0.18, [2.1, 2.4]).emit(
            block,
            Surface::Trim,
            around | dressing::TOP | dressing::BOTTOM,
            paint(Trim::Moulding),
        );
    }
}

impl Front {
    fn height(&self) -> f64 {
        match self.fence {
            Fence::Masonry { height, .. }
            | Fence::Rail { height, .. }
            | Fence::Glass { height } => height,
        }
    }
}

/// A straight stretch that follows the ground from one end to the other.
struct Panel {
    a: P2,
    b: P2,
    /// Distance of `a` along the front.
    s: f64,
    outward: P2,
    ground: [f64; 2],
}

impl Panel {
    fn new(a: P2, b: P2, s: f64, outward: P2, terrain: &Terrain) -> Self {
        Self {
            a,
            b,
            s,
            outward,
            ground: [a, b].map(|p| terrain.height(p) + KERB_M),
        }
    }

    fn shifted(&self, out: f64) -> Self {
        let by = mul(self.outward, out);
        Self {
            a: add(self.a, by),
            b: add(self.b, by),
            ..*self
        }
    }

    fn wall(&self, y: [f64; 2], out: f64, normal: f64, color: [u8; 4]) -> Wall {
        let by = mul(self.outward, out);
        Wall {
            a: add(self.a, by),
            b: add(self.b, by),
            bottom: self.ground.map(|g| g + y[0]),
            top: self.ground.map(|g| g + y[1]),
            normal: mul(self.outward, normal),
            u: [self.s, self.s + dist(self.a, self.b)],
            v0: self.ground,
            color,
        }
    }

    /// Both faces in the same plane.
    fn sheet(&self, y: [f64; 2], surface: Surface, color: [u8; 4], block: &mut BlockBuilder) {
        let sides: &[f64] = if surface == Surface::Bars {
            &[1.0]
        } else {
            &[1.0, -1.0]
        };
        for side in sides {
            let wall = self.wall(y, 0.02 * side, *side, color);
            wall.triangles()
                .into_iter()
                .for_each(|t| block.draw(surface, t));
        }
    }

    fn boxed(
        &self,
        y: [f64; 2],
        thick: f64,
        ends: [bool; 2],
        color: [u8; 4],
        block: &mut BlockBuilder,
    ) {
        let half = thick / 2.0;
        for side in [1.0, -1.0] {
            let wall = self.wall(y, half * side, side, color);
            wall.triangles()
                .into_iter()
                .for_each(|t| block.draw(Surface::Trim, t));
        }
        let by = mul(self.outward, half);
        let length = dist(self.a, self.b);
        let corner = |end: usize, side: f64, y: f64, normal: [f64; 3], uv: [f64; 2]| {
            let p = add([self.a, self.b][end], mul(by, side));
            Vertex {
                at: [p[0], self.ground[end] + y, p[1]],
                normal,
                uv,
                color,
            }
        };
        let up = [0.0, 1.0, 0.0];
        let (s0, s1) = (self.s, self.s + length);
        for t in quad([
            corner(0, 1.0, y[1], up, [s0, y[1]]),
            corner(1, 1.0, y[1], up, [s1, y[1]]),
            corner(1, -1.0, y[1], up, [s1, y[1] + thick]),
            corner(0, -1.0, y[1], up, [s0, y[1] + thick]),
        ]) {
            block.draw(Surface::Trim, t);
        }
        let d = unit(sub(self.b, self.a));
        for (end, k) in [(0, -1.0), (1, 1.0)] {
            if !ends[end] {
                continue;
            }
            let n = [d[0] * k, 0.0, d[1] * k];
            for t in quad([
                corner(end, -1.0, y[0], n, [0.0, y[0]]),
                corner(end, 1.0, y[0], n, [thick, y[0]]),
                corner(end, 1.0, y[1], n, [thick, y[1]]),
                corner(end, -1.0, y[1], n, [0.0, y[1]]),
            ]) {
                block.draw(Surface::Trim, t);
            }
        }
    }

    fn fence(
        &self,
        front: &Front,
        ends: [bool; 2],
        paint: &impl Fn(Trim, u8) -> [u8; 4],
        block: &mut BlockBuilder,
    ) {
        match front.fence {
            Fence::Masonry {
                trim,
                detail,
                height,
            } => {
                let thick = if trim == Trim::Hoarding {
                    0.05
                } else {
                    THICK_M
                };
                self.boxed([-FOOT_M, height], thick, ends, paint(trim, detail), block);
            }
            Fence::Rail { base, height, bars } => {
                let trim = if front.kind == Kind::Industrial {
                    Trim::Blocks
                } else {
                    Trim::Wall
                };
                self.boxed([-FOOT_M, base], THICK_M, ends, paint(trim, 0), block);
                self.sheet(
                    [base, height],
                    Surface::Bars,
                    paint(Trim::Metal, bars),
                    block,
                );
            }
            Fence::Glass { height } => {
                self.boxed([-FOOT_M, 0.35], THICK_M, ends, paint(Trim::Wall, 0), block);
                self.sheet([0.35, height], Surface::Trim, paint(Trim::Glass, 1), block);
            }
        }
        if front.electric {
            let top = front.height();
            let wires = [top, top + 0.62];
            self.sheet(wires, Surface::Bars, paint(Trim::Metal, ELECTRIC), block);
        }
        self.solid(front.height(), block);
    }

    fn solid(&self, height: f64, block: &mut BlockBuilder) {
        for side in [1.0, -1.0] {
            let wall = self.wall([-FOOT_M, height], 0.5 * THICK_M * side, side, [0; 4]);
            wall.triangles()
                .into_iter()
                .for_each(|t| block.collide(Surface::Concrete, t));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(length: f64) -> Run {
        Run {
            line: vec![([0.0, 0.0], 0.0), ([length, 0.0], length)],
            outward: [0.0, 1.0],
            front: Front {
                gate: Some((2.9, Trim::Slats)),
                wicket: true,
                ..empty_lot(3, false)
            },
            luck: 77,
            returns: Vec::new(),
            openings: Vec::new(),
        }
    }

    #[test]
    fn a_path_through_a_railing_leaves_an_opening_between_two_fences() {
        let mut run = run(20.0);
        run.openings = vec![[4.0, 7.0], [12.0, 15.0]];
        run.front.gate = None;
        let fills = run.fills();
        assert_eq!(fills.len(), 5);
        assert!(fills.windows(2).all(|w| w[0].1 == w[1].0));
        assert_eq!(fills[1], (4.0, 7.0, Fill::Opening));
        assert_eq!(fills[4], (15.0, 20.0, Fill::Fence));
    }

    #[test]
    fn gates_and_fences_fill_the_front_without_gaps() {
        for length in [2.5, 3.6, 5.0, 8.0, 31.0] {
            let fills = run(length).fills();
            assert_eq!(fills[0].0, 0.0);
            assert!((fills[fills.len() - 1].1 - length).abs() < 1e-9);
            assert!(fills.windows(2).all(|w| (w[0].1 - w[1].0).abs() < 1e-9));
            assert!(fills.iter().all(|f| f.1 > f.0 - 1e-9), "{fills:?}");
            assert!(fills.iter().any(|f| matches!(f.2, Fill::Gate(_))));
        }
    }
}
