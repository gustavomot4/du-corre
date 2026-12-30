//! Divides the plane into carriageways, sidewalks, grass, water and lots, and
//! turns each block of it into triangles on the terrain.

use dc_world::{BlockId, StreetClass, Surface};
use rayon::prelude::*;

use crate::avenue;
use crate::buildings::Kind;
use crate::dressing::{Trim, paint};
use crate::geo::{
    Buckets, P2, Rect, Region, add, cross, dist, dot, lerp, mul, project, right, sub, unit,
};
use crate::mesh::{BlockBuilder, Vertex, WHITE, Wall};
use crate::old_town;
use crate::osm::{Area, Osm};
use crate::paving::{CycleLanes, LITTER, Laid, PLAIN, Pavement, Paving};
use crate::poly::{self, Pt, Shape, Shapes, pt};
use crate::river::River;
use crate::streets::{Edge, Network};
use crate::terrain::{CELL_M, Terrain};
use crate::{madalena, marginal};

/// Everything but the carriageway sits this much above it.
pub const KERB_M: f64 = 0.15;
/// Kerb radius at the corners of a junction.
const CORNER_M: f64 = 4.5;
/// Islands and gaps narrower than this become carriageway.
const GAP_M: f64 = 1.2;
/// The concrete channel along the kerb, on the side of the carriageway.
const GUTTER_M: f64 = 0.38;
/// Width of a kerb stone.
const STONE_M: f64 = 0.14;
/// In `g` of the kerb surface: the top of the stone and the gutter. Its face
/// has the pavement behind it instead.
const TOP_OF_KERB: u8 = 200;
const GUTTER: u8 = 201;

/// Polygons that cover the map without overlaps.
#[derive(Debug, Default, Clone)]
pub struct Partition {
    pub asphalt: Shapes,
    pub cobble: Shapes,
    /// Between the kerb and the carriageway.
    pub gutter: Shapes,
    /// Tops of the kerb stones.
    pub stones: Shapes,
    pub sidewalk: Shapes,
    /// Medians and refuges.
    pub island: Shapes,
    /// Cycle lanes off the carriageway, and what they cover of it.
    pub cycle: Shapes,
    pub cycle_road: Shapes,
    pub grass: Shapes,
    /// The floor of a forest, and the paths through parks; see woods.rs.
    pub wood: Shapes,
    pub path: Shapes,
    pub water: Shapes,
    pub lot: Shapes,
    /// The ballast of the railways, see tracks.rs.
    pub bed: Shapes,
    /// The slabs on the banks of a canal, see river.rs.
    pub lining: Shapes,
    /// Asphalt, cobble and gutter together, whose outline is the kerb.
    pub road: Shapes,
    /// The sidewalks along the city blocks: medians and refuges left out.
    pub pavement: Shapes,
}

impl Partition {
    /// Everything that covers the ground, without gaps or overlaps.
    pub fn layers(&self) -> [(Layer, &Shapes); 14] {
        [
            (Layer::Road(Surface::Asphalt), &self.asphalt),
            (Layer::Road(Surface::Cobble), &self.cobble),
            (Layer::Kerb(GUTTER), &self.gutter),
            (Layer::Kerb(TOP_OF_KERB), &self.stones),
            (Layer::Walk(None), &self.sidewalk),
            (Layer::Walk(Some(Pavement::Island)), &self.island),
            (Layer::Walk(Some(Pavement::Cycle)), &self.cycle),
            (Layer::Bare(Surface::Grass), &self.grass),
            (Layer::Litter, &self.wood),
            (Layer::Walk(Some(Pavement::Path)), &self.path),
            (Layer::Bare(Surface::Water), &self.water),
            (Layer::Bare(Surface::Lot), &self.lot),
            (Layer::Ballast, &self.bed),
            (Layer::Lining, &self.lining),
        ]
    }

    fn map(&self, f: impl Fn(&Shapes) -> Shapes) -> Self {
        Self {
            asphalt: f(&self.asphalt),
            cobble: f(&self.cobble),
            gutter: f(&self.gutter),
            stones: f(&self.stones),
            sidewalk: f(&self.sidewalk),
            island: f(&self.island),
            cycle: f(&self.cycle),
            cycle_road: f(&self.cycle_road),
            grass: f(&self.grass),
            wood: f(&self.wood),
            path: f(&self.path),
            water: f(&self.water),
            lot: f(&self.lot),
            bed: f(&self.bed),
            lining: f(&self.lining),
            road: f(&self.road),
            pavement: f(&self.pavement),
        }
    }

    /// The same with a hole in it.
    pub fn without(&self, hole: &Shapes) -> Self {
        self.map(|s| poly::subtract(s, hole))
    }

    /// The part inside each block, in the order of `region.blocks()`.
    pub fn by_block(&self, region: Region) -> Vec<Partition> {
        let whole = region.rect();
        let rows: Vec<Self> = (region.z0..=region.z1)
            .into_par_iter()
            .map(|z| {
                let row = Region {
                    z0: z,
                    z1: z,
                    ..region
                }
                .rect();
                self.map(|s| poly::intersect(s, &poly::rect(&row)))
            })
            .collect();
        debug_assert!(whole.min[0] < whole.max[0]);
        let blocks: Vec<BlockId> = region.blocks().collect();
        blocks
            .par_iter()
            .map(|id| {
                let r = Region::one(*id).rect();
                rows[(id.z - region.z0) as usize].map(|s| poly::intersect(s, &poly::rect(&r)))
            })
            .collect()
    }
}

/// What a polygon of the ground is, and so what its vertices carry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layer {
    Road(Surface),
    Walk(Option<Pavement>),
    Kerb(u8),
    Bare(Surface),
    Litter,
    Ballast,
    Lining,
}

impl Layer {
    pub fn surface(self) -> Surface {
        match self {
            Self::Road(s) | Self::Bare(s) => s,
            Self::Walk(_) => Surface::Sidewalk,
            Self::Kerb(_) => Surface::Kerb,
            Self::Litter => Surface::Grass,
            Self::Ballast | Self::Lining => Surface::Trim,
        }
    }

    /// What it is to a wheel.
    pub fn solid(self) -> Surface {
        match self {
            Self::Kerb(GUTTER) => Surface::Asphalt,
            Self::Kerb(_) => Surface::Sidewalk,
            Self::Ballast => Surface::Lot,
            Self::Lining => Surface::Lot,
            other => other.surface(),
        }
    }

    pub fn raise(self) -> f64 {
        match self {
            Self::Road(_) | Self::Kerb(GUTTER) => 0.0,
            _ => KERB_M,
        }
    }

    fn lay(self, paving: &Paving, t: [P2; 3]) -> [Laid; 3] {
        match self {
            Self::Road(_) => paving.road(t, false),
            // Paths follow no street: their stones lie along the axes of the map.
            Self::Walk(Some(Pavement::Path)) => t.map(|p| (p, [0, Pavement::Path as u8, 0, 0])),
            Self::Walk(kind) => paving.walk(t, kind, false),
            Self::Kerb(part) => paving.walk(t, None, false).map(|(uv, mut data)| {
                data[1] = part;
                (uv, data)
            }),
            Self::Bare(Surface::Water) => t.map(|p| (p, paving.water(p))),
            Self::Bare(_) => t.map(|p| (p, PLAIN)),
            Self::Litter => t.map(|p| (p, LITTER)),
            Self::Ballast => t.map(|p| (p, paint(0, Trim::Ballast, 0, Kind::Industrial))),
            Self::Lining => {
                let color = paint(0, Trim::Lining, 0, Kind::Public);
                t.map(|p| (paving.bank(p), color))
            }
        }
    }
}

/// The widest ground between two carriageways that counts as a median, and the
/// stone left round its grass, m.
const MEDIAN_M: f64 = 26.0;
const KERBSIDE_M: f64 = 0.35;
/// This far from the nearest building an empty lot is a lawn, m.
const FAR_M: f64 = 25.0;

pub fn sidewalk_width(e: &Edge) -> f64 {
    if let Some(wide) = marginal::sidewalk(e).or_else(|| madalena::sidewalk(e)) {
        return wide;
    }
    if e.rail {
        return 1.0;
    }
    if e.link {
        return 1.6;
    }
    if avenue::is_avenue(e) {
        return 10.0;
    }
    match e.class {
        StreetClass::Trunk => 1.6,
        StreetClass::Primary => 4.0,
        StreetClass::Secondary => 3.5,
        StreetClass::Tertiary => 3.0,
        StreetClass::Residential => 2.6,
        StreetClass::Service => 1.2,
    }
}

pub fn disc(at: P2, radius: f64) -> Shape {
    const SIDES: u32 = 48;
    let ring: Vec<P2> = (0..SIDES)
        .map(|k| {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / f64::from(SIDES)).sin_cos();
            add(at, [radius * c, radius * s])
        })
        .collect();
    poly::piece(&ring)
}

/// The band around a polyline between two distances along it.
pub fn ribbon(e: &Edge, from: f64, to: f64, extra: f64, out: &mut Shapes) {
    let mut line: Vec<(P2, f64)> = Vec::new();
    let mut push = |s: f64| {
        let (p, _, h) = e.at(s);
        if line.last().is_none_or(|(q, _)| dist(p, *q) > 0.01) {
            line.push((p, h + extra));
        }
    };
    push(from);
    for s in e.along.iter().filter(|s| **s > from && **s < to) {
        push(*s);
    }
    push(to);
    let side = |a: P2, b: P2| right(unit(sub(b, a)));
    for w in line.windows(2) {
        let ((a, ha), (b, hb)) = (w[0], w[1]);
        let n = side(a, b);
        out.push(poly::piece(&[
            add(a, mul(n, ha)),
            add(b, mul(n, hb)),
            sub(b, mul(n, hb)),
            sub(a, mul(n, ha)),
        ]));
    }
    // Close the outside of every bend with its miter, or a disc when sharp.
    for w in line.windows(3) {
        let (p, h) = w[1];
        let (n1, n2) = (side(w[0].0, p), side(p, w[2].0));
        let turn = dot(n1, n2);
        if turn > 0.999_998 {
            continue;
        }
        if turn < 0.5 {
            out.push(disc(p, h));
            continue;
        }
        let half_turn = ((1.0 + turn) / 2.0).sqrt();
        let outer = if cross(n1, n2) > 0.0 { -1.0 } else { 1.0 };
        let corner = |n: P2, k: f64| add(p, mul(n, outer * h * k));
        out.push(poly::piece(&[
            p,
            corner(n1, 1.0),
            corner(unit(add(n1, n2)), 1.0 / half_turn),
            corner(n2, 1.0),
        ]));
    }
}

/// Half of a street for people, under the walls on both sides.
const MALL_HALF_M: f64 = 6.0;

/// What people walk on where cars do not go.
fn malls(net: &Network) -> Shapes {
    let mut pieces = Shapes::new();
    for w in net.malls.iter().flat_map(|m| m.points.windows(2)) {
        if dist(w[0], w[1]) < 0.01 {
            continue;
        }
        // Longer by its own half, which fills the bends.
        let along = mul(unit(sub(w[1], w[0])), MALL_HALF_M);
        let across = right(along);
        let (a, b) = (sub(w[0], along), add(w[1], along));
        let ring = [
            add(a, across),
            add(b, across),
            sub(b, across),
            sub(a, across),
        ];
        pieces.push(poly::piece(&ring));
    }
    poly::union(&pieces)
}

/// A landing goes on this far under its deck. The mouth cuts it to size, so that
/// no sliver of pavement is left where the two meet.
const OVER_M: f64 = 0.3;

fn bands(net: &Network, extra: impl Fn(&Edge) -> Option<f64>) -> Shapes {
    let mut pieces = Shapes::new();
    for e in &net.edges {
        let Some(extra) = extra(e) else { continue };
        if !e.bridge {
            ribbon(e, 0.0, e.length(), extra, &mut pieces);
            continue;
        }
        let (l, length) = ([e.landing(0), e.landing(1)], e.length());
        if l[0] > 0.0 {
            ribbon(e, 0.0, (l[0] + OVER_M).min(length), extra, &mut pieces);
        }
        if l[1] > 0.0 {
            let from = (length - l[1] - OVER_M).max(0.0);
            ribbon(e, from, length, extra, &mut pieces);
        }
    }
    for node in &net.nodes {
        // Wide enough to close the bends, never wider than the second street.
        let mut halves: Vec<f64> = node
            .ends
            .iter()
            .filter(|(i, _)| !net.edges[*i].bridge)
            .filter_map(|(i, starts)| {
                let e = &net.edges[*i];
                let h = if *starts {
                    e.half[0]
                } else {
                    e.half[e.half.len() - 1]
                };
                Some(h + extra(e)?)
            })
            .collect();
        halves.sort_by(f64::total_cmp);
        if halves.len() > 1 {
            pieces.push(disc(node.at, halves[halves.len() - 2]));
        }
    }
    poly::union(&pieces)
}

/// Rounds the corners at junctions and swallows slivers.
fn finish_kerbs(road: &Shapes) -> Shapes {
    let fill = poly::subtract(&poly::close(road, CORNER_M), road);
    // Real corners are small. Large pieces are medians that a disc this big
    // cannot enter, and those stay.
    let corners: Shapes = fill
        .into_iter()
        .filter(|s| poly::shape_area(s) < 30.0)
        .collect();
    let rounded = poly::join(road, &corners);
    let closed = poly::close(&rounded, GAP_M / 2.0);
    let mut clean = poly::simplify(&closed, 0.03);
    // Pinholes: islands too small to stand on.
    for shape in &mut clean {
        let mut first = true;
        shape.retain(|ring| {
            std::mem::take(&mut first) || poly::shape_area(&vec![ring.clone()]).abs() > 8.0
        });
    }
    clean
}

fn matching(osm: &Osm, test: impl Fn(&Area) -> bool) -> Shapes {
    let mut all = Shapes::new();
    for area in osm.areas.iter().filter(|a| test(a)) {
        all.extend(poly::from_rings(&area.rings));
    }
    poly::simplify(&poly::union(&all), 0.2)
}

/// The outlines of the buildings, by where they are.
#[derive(Clone, Copy)]
pub struct Built<'a> {
    pub outlines: &'a [Vec<Vec<P2>>],
    pub index: &'a Buckets,
    pub lawns: &'a [crate::shrink::Lawn],
    /// Where the ground is too steep for a yard, if it was measured.
    pub banks: &'a Shapes,
}

/// Steeper than this nobody paves the ground, and grass covers it.
const BANK: f64 = 0.30;
/// Up to this near to a building it is held by walls and steps instead, m.
const HELD_M: f64 = 4.5;

/// The steep ground of a map.
pub fn banks(map: &Rect, height: impl Fn(P2) -> f64) -> Shapes {
    const STEP_M: f64 = 8.0;
    let cells = |k: usize| ((map.max[k] - map.min[k]) / STEP_M).ceil() as usize;
    let at = |i: usize, k: usize| {
        let [i, k] = [i, k].map(|n| n as f64 * STEP_M);
        [map.min[0] + i, map.min[1] + k]
    };
    let steep = |i: usize, k: usize| {
        let c = [at(i, k), at(i + 1, k), at(i, k + 1), at(i + 1, k + 1)].map(&height);
        let along = (c[1] + c[3] - c[0] - c[2]) / (2.0 * STEP_M);
        let down = (c[2] + c[3] - c[0] - c[1]) / (2.0 * STEP_M);
        along.hypot(down) > BANK
    };
    let mut strips = Shapes::new();
    for k in 0..cells(1) {
        let mut from = None;
        for i in 0..=cells(0) {
            match (from, i < cells(0) && steep(i, k)) {
                (None, true) => from = Some(i),
                (Some(a), false) => {
                    let (min, max) = (at(a, k), at(i, k + 1));
                    strips.extend(poly::rect(&Rect { min, max }));
                    from = None;
                }
                _ => {}
            }
        }
    }
    poly::simplify(&poly::close(&poly::union(&strips), 4.0), 2.0)
}

impl Built<'_> {
    /// Ground between streets where nobody ever built: grass, not a yard.
    fn is_verge(&self, shape: &poly::Shape) -> bool {
        let near = self.index.query(&poly::bounds(shape));
        let over = near.into_iter().flat_map(|i| {
            let theirs = poly::from_rings(&self.outlines[i]);
            poly::intersect(&vec![shape.clone()], &theirs)
        });
        poly::area(&over.collect()) < 12.0
    }

    /// The buildings and what lies this near to one.
    fn within(&self, reach: f64) -> Shapes {
        let all: Shapes = self
            .outlines
            .iter()
            .flat_map(|rings| poly::from_rings(rings))
            .collect();
        poly::offset(&poly::union(&all), reach)
    }
}

pub fn is_green(a: &Area) -> bool {
    let t = &a.tags;
    !t.has("building")
        && (t.is_any(
            "leisure",
            &["park", "garden", "pitch", "golf_course", "dog_park"],
        ) || t.is_any(
            "landuse",
            &[
                "grass",
                "forest",
                "meadow",
                "recreation_ground",
                "village_green",
                "flowerbed",
            ],
        ) || t.is_any(
            "natural",
            &["wood", "scrub", "grassland", "tree_row", "heath"],
        ))
}

/// Squares of stone that the map calls parks: Praça da Sé, Pátio do Colégio, Largo
/// São Bento, Praça da Liberdade and Praça Roosevelt, this one in two pieces. And the
/// garden of roses, the paths of Praça Ramos de Azevedo and the Largo da Matriz of
/// the Freguesia do Ó.
const PAVED_SQUARES: [i64; 9] = [
    40_790_349,
    75_488_634,
    205_784_139,
    340_291_912,
    237_212_801,
    161_217_162,
    1_445_720_975,
    430_506_972,
    ROSE_GARDEN,
];

/// Round the Casa das Rosas: slabs between the beds, behind the fence of the house.
pub const ROSE_GARDEN: i64 = 405_578_978;

/// A square to walk across, with trees here and there.
pub fn is_paved_square(a: &Area) -> bool {
    PAVED_SQUARES.contains(&a.id) || crate::madalena::COURTS.contains(&a.id)
}

/// `mouths` is ground left out, where a bridge takes off, and `bed` the ground of
/// the railways, which gives way to the streets alone. `river` has slabs on its banks.
#[allow(clippy::too_many_arguments)]
pub fn partition(
    net: &Network,
    osm: &Osm,
    lanes: &CycleLanes,
    area: &Rect,
    mouths: &Shapes,
    bed: &Shapes,
    river: Option<&River>,
    verges: Option<Built<'_>>,
) -> Partition {
    let bounds = poly::subtract(&poly::rect(area), mouths);
    let (road, (cobble_band, asphalt_band)) = rayon::join(
        || finish_kerbs(&bands(net, |_| Some(0.0))),
        || {
            rayon::join(
                || bands(net, |e| e.cobble.then_some(0.0)),
                || bands(net, |e| (!e.cobble).then_some(0.0)),
            )
        },
    );
    let (green, (water, walks)) = rayon::join(
        || matching(osm, is_green),
        || {
            rayon::join(
                || {
                    let t = |a: &Area| a.tags.is("natural", "water") && !a.tags.has("tunnel");
                    matching(osm, t)
                },
                || {
                    let bands = bands(net, |e| Some(sidewalk_width(e)));
                    let squares = matching(osm, |a| {
                        (a.tags.is_any("highway", &["pedestrian", "footway"])
                            && a.tags.is("area", "yes"))
                            // Praça da República is one, and all garden.
                            || (a.tags.is("place", "square") && !is_green(a))
                            || is_paved_square(a)
                            || a.tags
                                .is_any("area:highway", &["footway", "traffic_island"])
                    });
                    let beds = matching(osm, |a| {
                        is_green(a) && !a.tags.is("leisure", "park") && !is_paved_square(a)
                    });
                    let ours = old_town::squares().iter().map(|r| poly::piece(r)).collect();
                    let squares = poly::join(&poly::subtract(&squares, &beds), &ours);
                    let walks = poly::join(&poly::join(&bands, &squares), &malls(net));
                    poly::close(&walks, 1.0)
                },
            )
        },
    );
    // Strips along the kerb. None across the road where a bridge takes off.
    let along_kerb = poly::subtract(&bounds, &poly::offset(mouths, 0.6));
    let channel = poly::intersect(
        &poly::subtract(&road, &poly::offset(&road, -GUTTER_M)),
        &along_kerb,
    );
    let stones = poly::intersect(
        &poly::subtract(&poly::offset(&road, STONE_M), &road),
        &along_kerb,
    );
    let road = poly::intersect(&road, &bounds);
    let cobble = poly::keep_larger_than(
        poly::intersect(&road, &poly::subtract(&cobble_band, &asphalt_band)),
        20.0,
    );
    let asphalt = poly::subtract(&poly::subtract(&road, &cobble), &channel);
    let cobble = poly::subtract(&cobble, &channel);
    let off_road = poly::subtract(&bounds, &road);
    // An island is ground that a 7 m disc cannot enter: medians and refuges.
    let blocks: Shapes = off_road
        .iter()
        .filter(|s| !poly::offset(&vec![(*s).clone()], -7.0).is_empty())
        .cloned()
        .collect();
    let islands = poly::subtract(&off_road, &blocks);
    let island_green = poly::keep_larger_than(poly::intersect(&islands, &green), 12.0);
    let mut pavement = poly::subtract(&poly::intersect(&blocks, &walks), &water);
    let mut island = poly::subtract(&islands, &island_green);
    let rest = poly::subtract(&off_road, &poly::join(&pavement, &island));
    let water = poly::intersect(&rest, &water);
    let rest = poly::subtract(&rest, &water);
    let grass = poly::intersect(&rest, &poly::join(&green, &island_green));
    let bed = poly::subtract(&poly::intersect(bed, &off_road), &stones);
    let mut lot = poly::subtract(&poly::subtract(&rest, &grass), &bed);
    let mut grass = grass;
    if let Some(built) = verges {
        // Between the tombs of a cemetery the ground is cement and bare earth.
        let graves = poly::intersect(&lot, &matching(osm, crate::graves::is_cemetery));
        lot = poly::subtract(&lot, &graves);
        let (verge, still): (Shapes, Shapes) = lot.into_iter().partition(|s| built.is_verge(s));
        lot = still;
        grass = poly::join(&grass, &verge);
        // Far from every house nobody left a lot empty either.
        let mut afar = poly::subtract(&lot, &built.within(FAR_M));
        if !built.banks.is_empty() {
            let bank = poly::subtract(built.banks, &built.within(HELD_M));
            afar = poly::join(&afar, &poly::intersect(&lot, &bank));
        }
        let afar = poly::keep_larger_than(afar, 40.0);
        lot = poly::subtract(&lot, &afar);
        let whole: Shapes = built
            .lawns
            .iter()
            .filter(|l| l.whole)
            .map(|l| disc(l.at, l.reach))
            .collect();
        let garden = poly::intersect(&lot, &poly::union(&whole));
        lot = poly::join(&poly::subtract(&lot, &garden), &graves);
        let afar = poly::join(&afar, &garden);
        // Between two carriageways of an avenue there is a lawn, not a pavement.
        let avenue = |e: &Edge| match e.class {
            StreetClass::Trunk => true,
            StreetClass::Primary => e.one_way,
            _ => e.link,
        };
        let fast = bands(net, |e| avenue(e).then_some(0.0));
        let slow = bands(net, |e| (!avenue(e)).then_some(sidewalk_width(e)));
        let between = poly::subtract(&poly::close(&fast, MEDIAN_M / 2.0), &slow);
        let between = poly::intersect(&between, &poly::offset(&off_road, -KERBSIDE_M));
        let median = poly::intersect(&between, &poly::join(&pavement, &island));
        let median = poly::keep_larger_than(median, 12.0);
        pavement = poly::subtract(&pavement, &median);
        island = poly::subtract(&island, &median);
        grass = poly::join(&poly::join(&grass, &afar), &median);
    }
    let cycle_road = poly::intersect(&road, &lanes.band(false));
    let raised = poly::intersect(&off_road, &lanes.band(true));
    let cycle = poly::subtract(&raised, &stones);
    let cycle = poly::subtract(&cycle, &bed);
    let taken = poly::join(&poly::join(&stones, &cycle), &bed);
    let lining = river.map_or_else(Shapes::new, |r| {
        poly::intersect(&poly::join(&grass, &lot), &r.lining(&road))
    });
    let lining = poly::keep_larger_than(poly::subtract(&lining, &taken), 6.0);
    let taken = poly::join(&taken, &lining);
    let left = |s: &Shapes| poly::subtract(s, &taken);
    Partition {
        asphalt,
        cobble,
        gutter: channel,
        sidewalk: left(&pavement),
        island: left(&island),
        grass: left(&grass),
        wood: Shapes::new(),
        path: Shapes::new(),
        water: left(&water),
        lot: left(&lot),
        pavement: poly::subtract(&pavement, &bed),
        bed,
        lining,
        stones,
        cycle,
        cycle_road,
        road,
    }
}

/// How far from the sidewalk of the avenue the ground is paved, m: nobody there has
/// bare earth at the door.
const FRONTS_M: f64 = 24.0;
/// The mansion of 1905, abandoned in the middle of its lot, does.
const BARE_LOT: (i64, f64) = (406_888_708, 24.0);

/// Lays slabs on what is left of the lots along the avenue.
pub fn pave_fronts(net: &Network, osm: &Osm, parts: &mut [Partition]) {
    let along = bands(net, |e| {
        (e.name == crate::avenue::NAME).then(|| sidewalk_width(e) + FRONTS_M)
    });
    let bare = poly::offset(&matching(osm, |a| a.id == BARE_LOT.0), BARE_LOT.1);
    let along = poly::subtract(&along, &bare);
    parts.par_iter_mut().for_each(|part| {
        let front = poly::intersect(&part.lot, &along);
        if !front.is_empty() {
            part.lot = poly::subtract(&part.lot, &front);
            part.island = poly::join(&part.island, &front);
        }
    });
}

/// The lines of the terrain grid that cut a rectangle, borders left out.
pub fn grid_lines(r: &Rect, cell: f64) -> Vec<[Pt; 2]> {
    let mut lines = Vec::new();
    let cells = |k: usize| ((r.max[k] - r.min[k]) / cell).round() as i32;
    let (nx, nz) = (cells(0), cells(1));
    let at = |i: i32, j: i32| {
        pt([
            r.min[0] + f64::from(i) * cell,
            r.min[1] + f64::from(j) * cell,
        ])
    };
    lines.extend((1..nx).map(|i| [at(i, 0), at(i, nz)]));
    lines.extend((1..nz).map(|j| [at(0, j), at(nx, j)]));
    // Diagonals x - z = constant.
    for k in 1 - nz..nx {
        let (i0, i1) = (k.max(0), nx.min(k + nz));
        lines.push([at(i0, i0 - k), at(i1, i1 - k)]);
    }
    lines
}

pub fn vertex(terrain: &Terrain, p: P2, raise: f64) -> Vertex {
    Vertex {
        at: [p[0], terrain.height(p) + raise, p[1]],
        normal: terrain.normal(p),
        uv: p,
        color: PLAIN,
    }
}

/// Lays polygons on the terrain: cut along its grid, then triangulated.
pub fn drape(shapes: &Shapes, bounds: &Rect, cell: f64, mut emit: impl FnMut([P2; 3])) {
    if shapes.is_empty() {
        return;
    }
    for piece in poly::slice(shapes, &grid_lines(&around(shapes, bounds, cell), cell)) {
        poly::triangulate(&piece, |t| emit(t.map(poly::p2)));
    }
}

/// The cells of `bounds` that some shape touches: a long bridge has a few small
/// ones in a very large square.
fn around(shapes: &Shapes, bounds: &Rect, cell: f64) -> Rect {
    let mut near = Rect::EMPTY;
    for p in shapes.iter().flatten().flatten() {
        near.grow_to(poly::p2(*p));
    }
    let snap = |k: usize, v: f64| {
        let steps = (v - bounds.min[k]) / cell;
        let last = ((bounds.max[k] - bounds.min[k]) / cell).round();
        (steps, last)
    };
    let low = |k: usize| {
        let (steps, last) = snap(k, near.min[k]);
        bounds.min[k] + cell * (steps.floor() - 1.0).clamp(0.0, last)
    };
    let high = |k: usize| {
        let (steps, last) = snap(k, near.max[k]);
        bounds.min[k] + cell * (steps.ceil() + 1.0).clamp(0.0, last)
    };
    Rect {
        min: [low(0), low(1)],
        max: [high(0), high(1)],
    }
}

/// Closer than this to the edge of a mouth is on it, m.
const CUT_M: f64 = 0.02;

/// Upright faces along the outline of `road`, whose inside is lower. Borders
/// of the block are cuts, not kerbs. `exact` follows every bend of the ground;
/// without it the faces are long and only good from afar.
pub fn kerbs(
    road: &Shapes,
    bounds: &Rect,
    terrain: &Terrain,
    exact: bool,
    mut emit: impl FnMut(Wall),
) {
    let on_border = |a: P2, b: P2| {
        (0..2).any(|k| {
            [bounds.min[k], bounds.max[k]]
                .iter()
                .any(|v| (a[k] - v).abs() < 1e-3 && (b[k] - v).abs() < 1e-3)
        })
    };
    for ring in road.iter().flatten() {
        let mut along = 0.0;
        for i in 0..ring.len() {
            let (a, b) = (poly::p2(ring[i]), poly::p2(ring[(i + 1) % ring.len()]));
            let length = dist(a, b);
            if !on_border(a, b) {
                let d = unit(sub(b, a));
                let cuts = if exact {
                    terrain.crossings(a, b)
                } else {
                    let n = (length / 24.0).ceil().max(1.0);
                    (0..=n as usize).map(|k| k as f64 / n).collect()
                };
                for w in cuts.windows(2) {
                    let (p, q) = (lerp(a, b, w[0]), lerp(a, b, w[1]));
                    let (hp, hq) = (terrain.height(p), terrain.height(q));
                    emit(Wall {
                        a: p,
                        b: q,
                        bottom: [hp, hq],
                        top: [hp + KERB_M, hq + KERB_M],
                        // The inside is on the left of the ring in (x, z) axes.
                        normal: right(d),
                        u: [along + w[0] * length, along + w[1] * length],
                        v0: [hp, hq],
                        color: WHITE,
                    });
                }
            }
            along += length;
        }
    }
}

/// Puts a wall beside the carriageway into the frame of its street.
pub fn along_street(mut wall: Wall, paving: &Paving, bridge: bool) -> Wall {
    let laid = paving.walk([wall.a, wall.b, wall.b], None, bridge);
    wall.u = [laid[0].0[0], laid[1].0[0]];
    wall.color = laid[0].1;
    wall
}

/// `mouths` is the ground left out where bridges take off.
pub fn build(
    block: &mut BlockBuilder,
    part: &Partition,
    paving: &Paving,
    mouths: &Shapes,
    bounds: &Rect,
    terrain: &Terrain,
) {
    for (layer, shapes) in part.layers() {
        drape(shapes, bounds, CELL_M, |t| {
            let laid = layer.lay(paving, t);
            let corner = |k: usize| Vertex {
                uv: laid[k].0,
                color: laid[k].1,
                ..vertex(terrain, t[k], layer.raise())
            };
            block.both(
                layer.surface(),
                layer.solid(),
                [corner(0), corner(1), corner(2)],
            );
        });
    }
    // The road ends at a mouth only to go on as a deck: a kerb there would lie
    // across the lanes.
    let cuts: Vec<[P2; 2]> = mouths
        .iter()
        .flatten()
        .flat_map(|ring| {
            (0..ring.len()).map(|i| [poly::p2(ring[i]), poly::p2(ring[(i + 1) % ring.len()])])
        })
        .filter(|cut| Rect::around(cut).overlaps(bounds))
        .collect();
    kerbs(&part.road, bounds, terrain, true, |wall| {
        let on_cut = |p: P2| cuts.iter().any(|[a, b]| project(p, *a, *b).1 < CUT_M);
        if on_cut(wall.a) && on_cut(wall.b) && on_cut(lerp(wall.a, wall.b, 0.5)) {
            return;
        }
        for t in along_street(wall, paving, false).triangles() {
            block.both(Surface::Kerb, Surface::Sidewalk, t);
        }
    });
}
