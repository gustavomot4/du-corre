//! Divides the plane into carriageways, sidewalks, grass, water and lots, and
//! turns each block of it into triangles on the terrain.

use dc_world::{BlockId, StreetClass, Surface};
use rayon::prelude::*;

use crate::geo::{P2, Rect, Region, add, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, WHITE, Wall};
use crate::osm::{Area, Osm};
use crate::poly::{self, Pt, Shape, Shapes, pt};
use crate::streets::{Edge, Network};
use crate::terrain::{CELL_M, Terrain};

/// Everything but the carriageway sits this much above it.
pub const KERB_M: f64 = 0.15;
/// Kerb radius at the corners of a junction.
const CORNER_M: f64 = 4.5;
/// Islands and gaps narrower than this become carriageway.
const GAP_M: f64 = 1.2;

/// Polygons that cover the map without overlaps.
#[derive(Debug, Default, Clone)]
pub struct Partition {
    pub asphalt: Shapes,
    pub cobble: Shapes,
    pub sidewalk: Shapes,
    pub grass: Shapes,
    pub water: Shapes,
    pub lot: Shapes,
    /// Asphalt and cobble together, whose outline is the kerb.
    pub road: Shapes,
    /// The sidewalks along the city blocks: medians and refuges left out.
    pub pavement: Shapes,
}

impl Partition {
    pub fn layers(&self) -> [(Surface, &Shapes); 6] {
        [
            (Surface::Asphalt, &self.asphalt),
            (Surface::Cobble, &self.cobble),
            (Surface::Sidewalk, &self.sidewalk),
            (Surface::Grass, &self.grass),
            (Surface::Water, &self.water),
            (Surface::Lot, &self.lot),
        ]
    }

    fn map(&self, f: impl Fn(&Shapes) -> Shapes) -> Self {
        Self {
            asphalt: f(&self.asphalt),
            cobble: f(&self.cobble),
            sidewalk: f(&self.sidewalk),
            grass: f(&self.grass),
            water: f(&self.water),
            lot: f(&self.lot),
            road: f(&self.road),
            pavement: f(&self.pavement),
        }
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
                let r = Region {
                    x0: id.x,
                    x1: id.x,
                    z0: id.z,
                    z1: id.z,
                }
                .rect();
                rows[(id.z - region.z0) as usize].map(|s| poly::intersect(s, &poly::rect(&r)))
            })
            .collect()
    }
}

pub fn sidewalk_width(e: &Edge) -> f64 {
    if e.link {
        return 1.6;
    }
    if e.name == "Avenida Paulista" {
        return 9.0;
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

fn disc(at: P2, radius: f64) -> Shape {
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
            ribbon(e, 0.0, l[0], extra, &mut pieces);
        }
        if l[1] > 0.0 {
            ribbon(e, length - l[1], length, extra, &mut pieces);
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

/// `mouths` is ground left out, where a bridge takes off.
pub fn partition(net: &Network, osm: &Osm, area: &Rect, mouths: &Shapes) -> Partition {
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
                            || a.tags.is("place", "square")
                            || a.tags
                                .is_any("area:highway", &["footway", "traffic_island"])
                    });
                    poly::close(&poly::join(&bands, &squares), 1.0)
                },
            )
        },
    );
    let road = poly::intersect(&road, &bounds);
    let cobble = poly::keep_larger_than(
        poly::intersect(&road, &poly::subtract(&cobble_band, &asphalt_band)),
        20.0,
    );
    let asphalt = poly::subtract(&road, &cobble);
    let off_road = poly::subtract(&bounds, &road);
    // An island is ground that a 7 m disc cannot enter: medians and refuges.
    let blocks: Shapes = off_road
        .iter()
        .filter(|s| !poly::offset(&vec![(*s).clone()], -7.0).is_empty())
        .cloned()
        .collect();
    let islands = poly::subtract(&off_road, &blocks);
    let island_green = poly::keep_larger_than(poly::intersect(&islands, &green), 12.0);
    let pavement = poly::subtract(&poly::intersect(&blocks, &walks), &water);
    let sidewalk = poly::join(&pavement, &poly::subtract(&islands, &island_green));
    let rest = poly::subtract(&off_road, &sidewalk);
    let water = poly::intersect(&rest, &water);
    let rest = poly::subtract(&rest, &water);
    let grass = poly::intersect(&rest, &poly::join(&green, &island_green));
    let lot = poly::subtract(&rest, &grass);
    Partition {
        asphalt,
        cobble,
        sidewalk,
        grass,
        water,
        lot,
        road,
        pavement,
    }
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
        color: WHITE,
    }
}

/// Lays polygons on the terrain: cut along its grid, then triangulated.
pub fn drape(shapes: &Shapes, bounds: &Rect, cell: f64, mut emit: impl FnMut([P2; 3])) {
    if shapes.is_empty() {
        return;
    }
    for piece in poly::slice(shapes, &grid_lines(bounds, cell)) {
        poly::triangulate(&piece, |t| emit(t.map(poly::p2)));
    }
}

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

pub fn build(block: &mut BlockBuilder, part: &Partition, bounds: &Rect, terrain: &Terrain) {
    for (surface, shapes) in part.layers() {
        let raise = match surface {
            Surface::Asphalt | Surface::Cobble => 0.0,
            _ => KERB_M,
        };
        drape(shapes, bounds, CELL_M, |t| {
            block.both(surface, surface, t.map(|p| vertex(terrain, p, raise)));
        });
    }
    kerbs(&part.road, bounds, terrain, true, |wall| {
        for t in wall.triangles() {
            block.both(Surface::Kerb, Surface::Sidewalk, t);
        }
    });
}
