//! The exhibition hall of the Anhembi, beside the sambadrome: a white band all round
//! that hides a roof of steel tubes, over dark walls, and the same roof going on to
//! the north over an open walk, on white columns that branch. Then the thin copper
//! roofs that lead to it. The outlines are of the survey; heights and columns are
//! taken from pictures.

use dc_world::BlockId;

use crate::autodrome::kit::{Built, Kit, Part, Spot, Tone, look};
use crate::geo::{P2, Rect, Region, add, dist, mul, sub, unit};
use crate::mesh::BlockBuilder;
use crate::osm::Osm;
use crate::poly;
use crate::quercia::Open;
use crate::sambadrome::shapes::Site;
use crate::terrain::Terrain;

/// Outlines of the survey that are drawn here and nowhere else.
const HALL: i64 = 203_621_978;
const COPPER: [(i64, f64); 4] = [
    (1_298_216_400, 6.6),
    (1_448_306_545, 6.6),
    (1_448_306_546, 6.6),
    (1_448_306_547, 8.0),
];

/// The corner where the hall meets the walk, `u` east along it and `v` south.
const CORNER: P2 = [1907.5, -5083.0];
const EAST: P2 = [0.997_57, 0.069_7];
const RING: [P2; 6] = [
    [-66.6, 0.0],
    [250.8, 0.0],
    [250.8, 223.3],
    [-72.1, 223.3],
    [-72.1, 73.5],
    [-66.6, 73.5],
];
/// The open walk.
const WALK_U: P2 = [0.0, 259.0];
const WALK_V: P2 = [-28.7, 0.0];
/// Under the tubes, over them and the top of the white band, m.
const TUBES_M: P2 = [9.2, 12.9];
const BAND_M: P2 = [8.8, 14.0];
/// One hall after the other along the walk: where each door is.
const DOORS: [f64; 5] = [-34.0, 32.0, 94.0, 156.0, 218.0];
const COLUMNS: [f64; 4] = [32.0, 94.0, 156.0, 218.0];
/// Pieces no longer than this stay with their block, m.
const PIECE_M: f64 = 32.0;

pub fn is_drawn(id: i64) -> bool {
    id == HALL
}

pub struct Anhembi(Built);

impl Anhembi {
    pub fn build(osm: &Osm, region: Region, terrain: &Terrain) -> Option<Self> {
        if !region.has(BlockId::containing(CORNER[0] as f32, CORNER[1] as f32)) {
            return None;
        }
        let mut kit = Kit::new(terrain, &Open);
        let y = terrain.height(CORNER);
        let mut site = Site {
            kit: &mut kit,
            spot: Spot {
                at: CORNER,
                y,
                ahead: EAST,
            },
        };
        hall(&mut site);
        walk(&mut site);
        for (id, high) in COPPER {
            for area in osm.areas.iter().filter(|a| a.id == id) {
                copper(&mut kit, &area.rings, high);
            }
        }
        Some(Self(kit.finish()))
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        if near {
            self.0.emit(id, block);
        } else {
            self.0.emit_far(id, block);
        }
    }
}

/// Whether something of the street would stand in the hall or by a column.
pub fn stands_on(p: P2) -> bool {
    let d = sub(p, CORNER);
    let (u, v) = (
        d[0] * EAST[0] + d[1] * EAST[1],
        d[1] * EAST[0] - d[0] * EAST[1],
    );
    (-83.0..WALK_U[1] + 1.0).contains(&u) && (WALK_V[0] - 1.0..RING[2][1] + 1.0).contains(&v)
}

/// Where pieces of `PIECE_M` at most begin and end between two measures.
fn pieces(from: f64, to: f64) -> impl Iterator<Item = P2> {
    let n = ((to - from).abs() / PIECE_M).ceil().max(1.0);
    let at = move |k: f64| from + (to - from) * k / n;
    (0..n as usize).map(move |k| [at(k as f64), at(k as f64 + 1.0)])
}

/// An upright face from `a` to `b`, looking away from the middle of the hall.
fn wall(site: &mut Site, a: P2, b: P2, w: P2, color: [u8; 4], heart: P2) {
    let long = dist(a, b);
    let way = unit(sub(b, a));
    for [s, t] in pieces(0.0, long) {
        let (p, q) = (add(a, mul(way, s)), add(a, mul(way, t)));
        let q = [
            [p[0], p[1], w[0]],
            [q[0], q[1], w[0]],
            [q[0], q[1], w[1]],
            [p[0], p[1], w[1]],
        ];
        site.panel(q, [heart[0], heart[1], w[0]], color, [s, 0.0]);
    }
}

/// A level face, seen from above or from below.
fn level(site: &mut Site, u: P2, v: P2, w: f64, up: bool, color: [u8; 4]) {
    for [a, b] in pieces(u[0], u[1]) {
        for [c, d] in pieces(v[0], v[1]) {
            let q = [[a, c, w], [b, c, w], [b, d, w], [a, d, w]];
            let from = [a, c, if up { w - 1.0 } else { w + 1.0 }];
            site.panel(q, from, color, [a, c]);
        }
    }
}

fn hall(site: &mut Site) {
    let white = look(Part::Sheet, 1, Tone::Bright);
    let dark = look(Part::Sheet, 0, Tone::Charcoal);
    let copper = look(Part::Sheet, 0, Tone::Copper);
    let roof = look(Part::Paint, 0, Tone::Silver);
    let heart = [90.0, 110.0];
    site.kit.far = true;
    for (k, a) in RING.iter().enumerate() {
        let b = RING[(k + 1) % RING.len()];
        wall(
            site,
            *a,
            b,
            [-1.0, BAND_M[0]],
            if k == 0 { copper } else { dark },
            heart,
        );
        // Under the walk the band moves out to its edge.
        if k == 0 {
            wall(site, *a, [WALK_U[0], 0.0], BAND_M, white, heart);
        } else {
            wall(site, *a, b, BAND_M, white, heart);
        }
        site.stop(*a, b, BAND_M[1]);
    }
    let (west, east) = (RING[3][0], RING[1][0]);
    level(site, [RING[0][0], east], [0.0, 73.5], BAND_M[1], true, roof);
    level(
        site,
        [west, east],
        [73.5, RING[2][1]],
        BAND_M[1],
        true,
        roof,
    );
    site.kit.far = false;
    // The doors for the lorries along the river and at both ends.
    let shutter = look(Part::Shutter, 0, Tone::Grey);
    for k in 0..11 {
        let u = -52.0 + f64::from(k) * 28.0;
        let v = RING[2][1];
        site.block([u, u + 5.0], [v, v + 0.08], [0.0, 5.0], shutter);
    }
    for k in 0..4 {
        let v = 100.0 + f64::from(k) * 30.0;
        site.block([east, east + 0.08], [v, v + 5.0], [0.0, 5.0], shutter);
        site.block([west - 0.08, west], [v, v + 5.0], [0.0, 5.0], shutter);
    }
    // The way in of each hall, in a frame of copper, with its number.
    let frame = look(Part::Paint, 0, Tone::Copper);
    let glass = look(Part::Glazing, 1, Tone::Black);
    let red = look(Part::Paint, 0, Tone::Red);
    for (k, u) in DOORS.into_iter().enumerate() {
        site.block([u - 8.5, u + 8.5], [-0.9, 0.0], [-0.5, 7.4], frame);
        site.block([u - 7.6, u + 2.4], [-0.96, -0.9], [0.1, 3.3], glass);
        let start = site.p([u + 7.0, -0.98, 2.4]);
        let west = mul(EAST, -1.0);
        site.kit.write(&(5 - k).to_string(), start, west, 3.4, red);
        site.stop([u - 8.5, -0.9], [u + 8.5, -0.9], 5.0);
    }
}

fn walk(site: &mut Site) {
    let white = look(Part::Sheet, 1, Tone::Bright);
    let pale = look(Part::Paint, 0, Tone::White);
    let heart = [130.0, -14.0];
    let [north, south] = WALK_V;
    site.kit.far = true;
    wall(
        site,
        [WALK_U[0], north],
        [WALK_U[1], north],
        BAND_M,
        white,
        heart,
    );
    for u in WALK_U {
        wall(site, [u, north], [u, south], BAND_M, white, heart);
    }
    // Behind the band, as seen from under the roof.
    wall(
        site,
        [WALK_U[0], north + 0.1],
        [WALK_U[1], north + 0.1],
        BAND_M,
        white,
        [130.0, -400.0],
    );
    level(
        site,
        WALK_U,
        WALK_V,
        BAND_M[1],
        true,
        look(Part::Paint, 0, Tone::Silver),
    );
    level(site, WALK_U, WALK_V, TUBES_M[1] + 0.1, false, pale);
    site.kit.far = false;
    let tall = [0.0, TUBES_M[1] - TUBES_M[0], 0.0];
    let foot = TUBES_M[0];
    let across = 41;
    for k in 1..across {
        let u = WALK_U[0] + (WALK_U[1] - WALK_U[0]) * f64::from(k) / f64::from(across);
        let (a, b) = (site.p([u, north, foot]), site.p([u, south, foot]));
        site.kit.truss(a, b, tall, Tone::White);
    }
    for k in 1..5 {
        let v = north + (south - north) * f64::from(k) / 5.0;
        for [s, t] in pieces(WALK_U[0], WALK_U[1]) {
            let (a, b) = (site.p([s, v, foot]), site.p([t, v, foot]));
            site.kit.truss(a, b, tall, Tone::White);
        }
    }
    let lamp = look(Part::Led, 1, Tone::White);
    for k in 0..21 {
        let u = 6.0 + f64::from(k) * 12.3;
        for v in [-20.0, -8.0] {
            site.block(
                [u - 0.5, u + 0.5],
                [v - 0.15, v + 0.15],
                [foot - 0.12, foot],
                lamp,
            );
        }
    }
    // Two legs below, four branches above.
    for u in COLUMNS {
        let v = -13.0;
        let knot = [u, v, 4.6];
        for side in [-1.0, 1.0] {
            site.tube([u + side * 2.6, v, -0.5], knot, 0.34, 8, pale);
            for end in [-1.0, 1.0] {
                site.tube(
                    knot,
                    [u + side * 9.5, v + end * 9.0, foot + 0.1],
                    0.26,
                    6,
                    pale,
                );
            }
            let leg = u + side * 2.5;
            site.stop([leg - 0.4, v], [leg + 0.4, v], 3.0);
            site.stop([leg, v - 0.4], [leg, v + 0.4], 3.0);
        }
    }
}

/// A thin roof on slender posts.
fn copper(kit: &mut Kit, rings: &[Vec<P2>], high: f64) {
    let Some(ring) = rings.first() else {
        return;
    };
    let paint = look(Part::Paint, 0, Tone::Copper);
    let panel = look(Part::Sheet, 0, Tone::Copper);
    let shapes = poly::from_rings(rings);
    let y = kit.ground(ring[0]);
    kit.far = true;
    // In squares, so that each stays with its block.
    let whole = shapes
        .iter()
        .map(poly::bounds)
        .fold(Rect::EMPTY, |r, b| Rect {
            min: [r.min[0].min(b.min[0]), r.min[1].min(b.min[1])],
            max: [r.max[0].max(b.max[0]), r.max[1].max(b.max[1])],
        });
    for [x, x2] in pieces(whole.min[0], whole.max[0]) {
        for [z, z2] in pieces(whole.min[1], whole.max[1]) {
            let square = poly::rect(&Rect {
                min: [x, z],
                max: [x2, z2],
            });
            for shape in &poly::intersect(&shapes, &square) {
                poly::triangulate(shape, |t| {
                    let t = t.map(poly::p2);
                    for (w, from, color) in [(high + 0.7, high, paint), (high, high + 1.0, panel)] {
                        let at = t.map(|p| [p[0], y + w, p[1]]);
                        kit.face(&at, &t, Some([t[0][0], y + from, t[0][1]]), color);
                    }
                });
            }
        }
    }
    for w in ring.windows(2) {
        let [a, b] = [w[0], w[1]];
        let q = [
            [a[0], y + high, a[1]],
            [b[0], y + high, b[1]],
            [b[0], y + high + 0.7, b[1]],
            [a[0], y + high + 0.7, a[1]],
        ];
        // Seen from both sides: it is as thin as a sheet.
        let n = [-(b[1] - a[1]), b[0] - a[0]];
        for s in [1.0, -1.0] {
            let from = [a[0] + n[0] * s, y + high, a[1] + n[1] * s];
            kit.panel(q, Some(from), paint, [0.0, 0.0]);
        }
    }
    kit.far = false;
    for shape in &poly::offset(&shapes, -1.2) {
        for ring in poly::to_rings(shape) {
            let mut left = 0.0;
            for k in 0..ring.len() {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                let long = dist(a, b);
                let mut s = left;
                while s < long {
                    let p = add(a, mul(unit(sub(b, a)), s));
                    kit.tube(
                        [p[0], y - 0.3, p[1]],
                        [p[0], y + high, p[1]],
                        0.14,
                        6,
                        paint,
                    );
                    s += 8.5;
                }
                left = s - long;
            }
        }
    }
}
