//! Railways in the open: the commuter line along the river, on its bed of stones
//! with the fences and the wires, and the beams of the monorail on their pillars.
//! Lines in a tunnel are left to the imagination.

use dc_world::{BlockId, Surface};

use crate::buildings::Kind;
use crate::dressing::{Trim, paint};
use crate::geo::{Buckets, P2, Rect, add, dist, lerp, mul, project, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, WHITE, Wall, quad};
use crate::osm::Osm;
use crate::streets::Network;
use crate::terrain::Terrain;

type P3 = [f64; 3];

/// Pieces a line is drawn in, m.
const STEP_M: f64 = 8.0;
/// Trains do not climb what a street does: heights are the mean over this much,
/// to each side.
const LEVEL_M: f64 = 56.0;
/// The bed of a track across it: distance from the middle and height above the
/// ground around.
const BED: [P2; 4] = [[-3.1, -0.35], [-1.75, 0.42], [1.75, 0.42], [3.1, -0.35]];
/// Broad gauge of São Paulo: middle of each rail from the middle of the track.
const RAIL_M: f64 = 0.835;
const RAIL: [P2; 4] = [[-0.036, 0.42], [-0.036, 0.60], [0.036, 0.60], [0.036, 0.42]];
/// Ground flattened to each side of a track, and where it meets the rest.
const SHELF_M: [f64; 2] = [4.6, 10.0];

/// Between two poles of the overhead line, and from the track to them.
const POLES_M: f64 = 48.0;
const POLE_OUT_M: f64 = 3.0;
const POLE_TALL_M: f64 = 8.2;
/// Contact and carrying wires, above the rails, and the sag of the second.
const WIRES_M: [f64; 2] = [5.3, 6.9];
const SAG_M: f64 = 1.1;
const WIRE_M: f64 = 0.011;

/// From the track to the fence, and height of the fence.
const FENCE_OUT_M: f64 = 4.2;
const FENCE_M: f64 = 2.5;
/// Style of `Surface::Bars` of the wire mesh.
const MESH: u8 = 2;

/// Beam of the monorail across it, its top at 0.
const BEAM: [P2; 6] = [
    [-0.40, -1.90],
    [-0.40, -1.45],
    [-0.345, 0.0],
    [0.345, 0.0],
    [0.40, -1.45],
    [0.40, -1.90],
];
/// Top of the beams above the ground, by the layer of the map.
const BEAM_UP_M: [f64; 2] = [11.0, 15.0];
const PILLARS_M: f64 = 28.0;
/// Two beams share a pillar when they are this near.
const PAIR_M: f64 = 8.0;

/// Numbers of `Trim::Rail` in `rail_looks.gdshaderinc`.
const BALLAST: u8 = 0;
const STEEL: u8 = 1;
const GALVANISED: u8 = 2;

#[derive(Debug)]
struct Track {
    line: Vec<P2>,
    /// Of the ground under the bed.
    ground: Vec<f64>,
    along: Vec<f64>,
}

impl Track {
    fn new(line: &[P2], terrain: &Terrain) -> Option<Self> {
        let line = resample(line, STEP_M);
        if line.len() < 3 {
            return None;
        }
        let line = eased(line);
        let raw: Vec<f64> = line.iter().map(|p| terrain.height(*p)).collect();
        let reach = (LEVEL_M / STEP_M) as usize;
        let ground = (0..raw.len())
            .map(|k| {
                // The same to both sides, so that the ends stay where they are.
                let r = reach.min(k).min(raw.len() - 1 - k);
                let near = &raw[k - r..=k + r];
                near.iter().sum::<f64>() / near.len() as f64
            })
            .collect();
        let mut along = vec![0.0];
        for w in line.windows(2) {
            along.push(along[along.len() - 1] + dist(w[0], w[1]));
        }
        Some(Self {
            line,
            ground,
            along,
        })
    }

    /// Square to the bend at a point.
    fn side(&self, k: usize) -> P2 {
        let before = self.line[k.saturating_sub(1)];
        let after = self.line[(k + 1).min(self.line.len() - 1)];
        right(unit(sub(after, before)))
    }

    fn length(&self) -> f64 {
        self.along[self.along.len() - 1]
    }

    /// Place, way and ground at a distance along the track.
    fn at(&self, s: f64) -> (P2, P2, f64) {
        let k = self
            .along
            .partition_point(|a| *a <= s)
            .clamp(1, self.line.len() - 1);
        let t = ((s - self.along[k - 1]) / (self.along[k] - self.along[k - 1]).max(1e-9))
            .clamp(0.0, 1.0);
        let (a, b) = (self.line[k - 1], self.line[k]);
        (
            lerp(a, b, t),
            unit(sub(b, a)),
            self.ground[k - 1] + (self.ground[k] - self.ground[k - 1]) * t,
        )
    }
}

/// Draws a profile along two points of a line.
struct Sweep<'a> {
    block: &'a mut BlockBuilder,
    surface: Surface,
    color: [u8; 4],
    solid: bool,
}

impl Sweep<'_> {
    /// `ends`: place, side, height and distance along the line.
    fn run(&mut self, ends: [(P2, P2, f64, f64); 2], rim: &[P2], aside: f64) {
        for w in rim.windows(2) {
            let d = unit(sub(w[1], w[0]));
            let n = [-d[1], d[0]];
            let corner = |(p, side, y, s): (P2, P2, f64, f64), q: P2, v: f64| {
                let at = add(p, mul(side, q[0] + aside));
                Vertex {
                    at: [at[0], y + q[1], at[1]],
                    normal: [side[0] * n[0], n[1], side[1] * n[0]],
                    uv: [v, s],
                    color: self.color,
                }
            };
            let v = [w[0][0], w[1][0]];
            for t in quad([
                corner(ends[0], w[0], v[0]),
                corner(ends[1], w[0], v[0]),
                corner(ends[1], w[1], v[1]),
                corner(ends[0], w[1], v[1]),
            ]) {
                if self.solid {
                    self.block.both(self.surface, Surface::Concrete, t);
                } else {
                    self.block.draw(self.surface, t);
                }
            }
        }
    }
}

/// The same line in even steps. The ends stay.
fn resample(line: &[P2], step: f64) -> Vec<P2> {
    let long: f64 = line.windows(2).map(|w| dist(w[0], w[1])).sum();
    let count = (long / step).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(count + 1);
    let (mut k, mut before) = (0, 0.0);
    for i in 0..=count {
        let s = long * i as f64 / count as f64;
        while k + 2 < line.len() && before + dist(line[k], line[k + 1]) < s {
            before += dist(line[k], line[k + 1]);
            k += 1;
        }
        let piece = dist(line[k], line[k + 1]).max(1e-9);
        out.push(lerp(
            line[k],
            line[k + 1],
            ((s - before) / piece).clamp(0.0, 1.0),
        ));
    }
    out
}

/// Takes the corners of the drawing out of a line. The ends stay.
fn eased(mut line: Vec<P2>) -> Vec<P2> {
    for _ in 0..4 {
        line = (0..line.len())
            .map(|k| {
                if k == 0 || k + 1 == line.len() {
                    line[k]
                } else {
                    lerp(lerp(line[k - 1], line[k + 1], 0.5), line[k], 0.5)
                }
            })
            .collect();
    }
    line
}

/// Ways of the map that go on from each other, end to end.
fn chains(osm: &Osm, wanted: impl Fn(&crate::osm::Way) -> bool) -> Vec<Vec<P2>> {
    let mut left: Vec<Vec<i64>> = osm
        .ways
        .iter()
        .filter(|w| w.nodes.len() > 1 && wanted(w))
        .map(|w| w.nodes.clone())
        .collect();
    let mut out = Vec::new();
    while let Some(mut chain) = left.pop() {
        while let Some(i) = left.iter().position(|w| w.first() == chain.last()) {
            let more = left.remove(i);
            chain.extend(&more[1..]);
        }
        while let Some(i) = left.iter().position(|w| w.last() == chain.first()) {
            let mut more = left.remove(i);
            more.extend(&chain[1..]);
            chain = more;
        }
        let mut line: Vec<P2> = chain
            .iter()
            .filter_map(|id| osm.node(*id).map(|n| n.at))
            .collect();
        line.dedup();
        if line.len() > 1 {
            out.push(line);
        }
    }
    out
}

struct Beam {
    track: Track,
    up: f64,
}

struct Pillar {
    at: P2,
    way: P2,
    ground: f64,
    top: f64,
    /// Half of the arms that hold the beams.
    arm: f64,
}

#[derive(Default)]
pub struct Rails {
    tracks: Vec<Track>,
    beams: Vec<Beam>,
    pillars: Vec<Pillar>,
    /// Pieces of the tracks: which one and where along it.
    pieces: Vec<(usize, usize)>,
    index: Buckets,
}

impl Rails {
    pub fn find(osm: &Osm, terrain: &Terrain) -> Self {
        let map = terrain.bounds();
        let inside = |l: &Vec<P2>| Rect::around(l).overlaps(&map);
        let tracks = chains(osm, |w| {
            w.tags.is("railway", "rail") && !w.tags.yes("tunnel") && !w.tags.yes("bridge")
        });
        let mut beams = Vec::new();
        for high in [false, true] {
            let lines = chains(osm, |w| {
                w.tags.is("railway", "monorail")
                    && !w.tags.is("service", "yard")
                    && (w.tags.layer() > 1) == high
            });
            beams.extend(lines.iter().filter(|l| inside(l)).filter_map(|l| {
                Some(Beam {
                    track: Track::new(l, terrain)?,
                    up: BEAM_UP_M[usize::from(high)],
                })
            }));
        }
        let tracks: Vec<Track> = tracks
            .iter()
            .filter(|l| inside(l))
            .filter_map(|l| Track::new(l, terrain))
            .collect();
        let mut pieces = Vec::new();
        let mut index = Buckets::default();
        for (i, track) in tracks.iter().enumerate() {
            for (k, ends) in track.line.windows(2).enumerate() {
                index.insert(pieces.len(), &Rect::around(ends));
                pieces.push((i, k));
            }
        }
        Self {
            tracks,
            beams,
            pillars: Vec::new(),
            pieces,
            index,
        }
    }

    /// Whether the middle of a track passes this near, leaving one track out.
    fn passes(&self, p: P2, reach: f64, but: Option<usize>) -> bool {
        self.index.near(p, reach).into_iter().any(|n| {
            let (i, k) = self.pieces[n];
            let line = &self.tracks[i].line;
            Some(i) != but && project(p, line[k], line[k + 1]).1 < reach
        })
    }

    /// Makes the ground level under the tracks.
    pub fn level(&self, net: &Network, terrain: &mut Terrain) {
        for track in &self.tracks {
            for k in 0..track.line.len() - 1 {
                let ends = [track.line[k], track.line[k + 1]];
                let around = Rect::around(&ends).grown(SHELF_M[1]);
                let cells: Vec<(usize, usize)> = terrain.nodes_in(&around).collect();
                for (i, j) in cells {
                    let p = terrain.node(i, j);
                    let (t, away) = project(p, ends[0], ends[1]);
                    let ahead = track.line[k.saturating_sub(3)..(k + 5).min(track.line.len())]
                        .windows(2)
                        .any(|w| project(p, w[0], w[1]).1 < away - 1e-6);
                    if away > SHELF_M[1] || ahead {
                        continue;
                    }
                    if net.on_carriageway(p, 3.0, false) {
                        continue;
                    }
                    let level = track.ground[k] + (track.ground[k + 1] - track.ground[k]) * t;
                    let mix = ((SHELF_M[1] - away) / (SHELF_M[1] - SHELF_M[0])).clamp(0.0, 1.0);
                    let height = &mut terrain.heights[j * terrain.nx + i];
                    *height += (level - *height) * mix;
                }
            }
        }
    }

    /// Where the pillars of the monorail stand, once the streets are known.
    pub fn stand(&mut self, net: &Network) {
        let mut pillars: Vec<Pillar> = Vec::new();
        for (i, beam) in self.beams.iter().enumerate() {
            let mut s = PILLARS_M / 2.0;
            while s < beam.track.length() {
                // Out of the carriageways, as far as the span allows.
                let spot = (0..=8)
                    .flat_map(|k| [f64::from(k) * 1.5, f64::from(k) * -1.5])
                    .map(|d| beam.track.at(s + d))
                    .map(|(p, way, ground)| {
                        let other = self
                            .beams
                            .iter()
                            .enumerate()
                            .filter(|(j, _)| *j != i)
                            .filter_map(|(_, b)| nearest_point(&b.track.line, p))
                            .filter(|q| dist(*q, p) < PAIR_M)
                            .min_by(|a, b| dist(*a, p).total_cmp(&dist(*b, p)));
                        let at = other.map_or(p, |q| lerp(p, q, 0.5));
                        let arm = other.map_or(0.7, |q| dist(p, q) / 2.0 + 0.7);
                        (at, way, ground, arm)
                    })
                    .find(|(at, ..)| {
                        !net.on_carriageway(*at, 1.3, false) && !net.on_carriageway(*at, 1.3, true)
                    });
                s += PILLARS_M;
                let Some((at, way, ground, arm)) = spot else {
                    continue;
                };
                let near = |p: &Pillar| dist(p.at, at) < PILLARS_M * 0.55;
                let on_rails = self.passes(at, 2.6, None);
                if pillars.iter().any(near) || on_rails {
                    continue;
                }
                pillars.push(Pillar {
                    at,
                    way,
                    ground,
                    top: ground + beam.up + BEAM[0][1],
                    arm,
                });
            }
        }
        self.pillars = pillars;
    }

    pub fn emit(&self, id: BlockId, net: &Network, near: bool, block: &mut BlockBuilder) {
        let here = |p: P2| BlockId::containing(p[0] as f32, p[1] as f32) == id;
        for (i, track) in self.tracks.iter().enumerate() {
            for k in 0..track.line.len() - 1 {
                if !here(lerp(track.line[k], track.line[k + 1], 0.5)) {
                    continue;
                }
                let ends = [k, k + 1].map(|k| {
                    (
                        track.line[k],
                        track.side(k),
                        track.ground[k],
                        track.along[k],
                    )
                });
                Sweep {
                    block,
                    surface: Surface::Trim,
                    color: look(BALLAST),
                    solid: near,
                }
                .run(ends, &BED, 0.0);
                if near {
                    for hand in [-1.0, 1.0] {
                        Sweep {
                            block,
                            surface: Surface::Trim,
                            color: look(STEEL),
                            solid: false,
                        }
                        .run(ends, &RAIL, hand * RAIL_M);
                        self.fence(i, k, hand, net, block);
                    }
                }
            }
            if near {
                self.overhead(i, &here, block);
            }
        }
        for beam in &self.beams {
            let t = &beam.track;
            for k in 0..t.line.len() - 1 {
                if !here(lerp(t.line[k], t.line[k + 1], 0.5)) {
                    continue;
                }
                let ends =
                    [k, k + 1].map(|k| (t.line[k], t.side(k), t.ground[k] + beam.up, t.along[k]));
                let mut rim = BEAM.to_vec();
                if near {
                    rim.push(BEAM[0]);
                }
                Sweep {
                    block,
                    surface: Surface::Concrete,
                    color: WHITE,
                    solid: false,
                }
                .run(ends, &rim, 0.0);
            }
        }
        for pillar in self.pillars.iter().filter(|p| here(p.at)) {
            pillar.emit(near, block);
        }
    }

    /// Between the line and whoever could walk onto it.
    fn fence(&self, own: usize, k: usize, hand: f64, net: &Network, block: &mut BlockBuilder) {
        let track = &self.tracks[own];
        let spot = |k: usize| add(track.line[k], mul(track.side(k), hand * FENCE_OUT_M));
        let (a, b) = (spot(k), spot(k + 1));
        let middle = lerp(a, b, 0.5);
        if self.passes(middle, FENCE_OUT_M + 1.5, Some(own))
            || net.on_carriageway(middle, 0.4, false)
        {
            return;
        }
        let ground = [track.ground[k], track.ground[k + 1]];
        for normal in [1.0, -1.0] {
            let wall = Wall {
                a,
                b,
                bottom: ground,
                top: ground.map(|g| g + FENCE_M),
                normal: mul(right(unit(sub(b, a))), normal),
                u: [track.along[k], track.along[k + 1]],
                v0: ground,
                color: [7, Trim::Metal as u8, MESH, Kind::Public as u8],
            };
            for t in wall.triangles() {
                if normal > 0.0 {
                    block.both(Surface::Bars, Surface::Concrete, t);
                } else {
                    block.draw(Surface::Bars, t);
                }
            }
        }
    }

    /// Poles and wires over a track.
    fn overhead(&self, own: usize, here: &impl Fn(P2) -> bool, block: &mut BlockBuilder) {
        let track = &self.tracks[own];
        let count = (track.length() / POLES_M).round().max(1.0) as usize;
        let every = track.length() / count as f64;
        for i in 0..=count {
            let s = every * i as f64;
            let (p, way, ground) = track.at(s);
            // Outside the pair of tracks.
            if here(p) {
                let beside = |hand: f64| add(p, mul(right(way), hand * POLE_OUT_M));
                let hand = if self.passes(beside(1.0), 4.5, Some(own)) {
                    -1.0
                } else {
                    1.0
                };
                let foot = add(p, mul(right(way), hand * POLE_OUT_M));
                post(
                    block,
                    foot,
                    way,
                    [ground - 0.4, ground + POLE_TALL_M],
                    [0.13, 0.13],
                    true,
                );
                let bracket = lerp(foot, p, 0.5);
                let half = POLE_OUT_M / 2.0;
                let y = ground + 0.6 + WIRES_M[1];
                post(block, bracket, way, [y, y + 0.09], [half, 0.045], false);
                let y = ground + 0.6 + WIRES_M[0] + 0.25;
                post(block, bracket, way, [y, y + 0.06], [half, 0.03], false);
            }
            if i == count {
                continue;
            }
            const PIECES: usize = 6;
            let point = |t: f64, wire: usize| -> P3 {
                let (q, _, ground) = track.at(s + every * t);
                let sag = if wire == 1 {
                    4.0 * SAG_M * t * (1.0 - t)
                } else {
                    0.0
                };
                [q[0], ground + 0.6 + WIRES_M[wire] - sag, q[1]]
            };
            for k in 0..PIECES {
                let t = [k, k + 1].map(|k| k as f64 / PIECES as f64);
                let middle = point((t[0] + t[1]) / 2.0, 0);
                if !here([middle[0], middle[2]]) {
                    continue;
                }
                for wire in 0..2 {
                    ribbon(block, [point(t[0], wire), point(t[1], wire)]);
                }
                ribbon(block, [point(t[1], 0), point(t[1], 1)]);
            }
        }
    }

    /// Whether something would stand on the tracks.
    pub fn on_bed(&self, p: P2, margin: f64) -> bool {
        self.passes(p, BED[3][0] + margin, None)
    }
}

fn nearest_point(line: &[P2], p: P2) -> Option<P2> {
    line.windows(2)
        .map(|w| {
            let (t, away) = project(p, w[0], w[1]);
            (away, lerp(w[0], w[1], t.clamp(0.0, 1.0)))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, q)| q)
}

fn look(detail: u8) -> [u8; 4] {
    paint(0, Trim::Rail, detail, Kind::Public)
}

fn ribbon(block: &mut BlockBuilder, ends: [P3; 2]) {
    let d: P3 = std::array::from_fn(|i| ends[1][i] - ends[0][i]);
    let long = d.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
    let corner = |k: usize, side: f64| Vertex {
        at: ends[k],
        normal: d.map(|v| v / long),
        uv: [k as f64, side * WIRE_M],
        color: WHITE,
    };
    for t in quad([
        corner(0, -1.0),
        corner(1, -1.0),
        corner(1, 1.0),
        corner(0, 1.0),
    ]) {
        block.draw_as_is(Surface::Wire, t);
    }
}

/// A square thing that stands or hangs: `half` across the line and along it.
fn post(block: &mut BlockBuilder, at: P2, way: P2, y: [f64; 2], half: P2, solid: bool) {
    let n = right(way);
    let corner = |a: f64, b: f64| add(at, add(mul(n, a * half[0]), mul(way, b * half[1])));
    let ring = [
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
    ];
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        let wall = Wall {
            a,
            b,
            bottom: [y[0]; 2],
            top: [y[1]; 2],
            normal: unit(sub(lerp(a, b, 0.5), at)),
            u: [0.0, dist(a, b)],
            v0: [y[0]; 2],
            color: look(GALVANISED),
        };
        for t in wall.triangles() {
            if solid {
                block.both(Surface::Trim, Surface::Concrete, t);
            } else {
                block.draw(Surface::Trim, t);
            }
        }
    }
}

impl Pillar {
    fn emit(&self, near: bool, block: &mut BlockBuilder) {
        const COLUMN_M: P2 = [0.95, 0.65];
        const HEAD_M: f64 = 1.5;
        let n = right(self.way);
        let ring = |half: P2, y: f64| {
            [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].map(|c| {
                let p = add(
                    self.at,
                    add(mul(n, c[0] * half[0]), mul(self.way, c[1] * half[1])),
                );
                [p[0], y, p[1]]
            })
        };
        let arm = [self.arm.max(COLUMN_M[0]), COLUMN_M[1] + 0.1];
        let rings = [
            ring(COLUMN_M, self.ground - 0.5),
            ring(COLUMN_M, self.top - HEAD_M),
            ring(arm, self.top - HEAD_M * 0.45),
            ring(arm, self.top),
        ];
        let mut face = |v: [P3; 4], solid: bool| {
            let normal = crate::mesh::face_normal([v[0], v[1], v[2]]);
            let out = [
                (v[0][0] + v[2][0]) / 2.0 - self.at[0],
                0.0,
                (v[0][2] + v[2][2]) / 2.0 - self.at[1],
            ];
            let flat = (out[0].powi(2) + out[2].powi(2)).sqrt() < 0.1;
            let same = normal[0] * out[0] + normal[2] * out[2] >= 0.0 || flat;
            let normal = if same { normal } else { normal.map(|c| -c) };
            let v = v.map(|at| Vertex {
                at,
                normal,
                uv: [
                    (at[0] - self.at[0]) + (at[2] - self.at[1]),
                    at[1] - self.ground,
                ],
                color: WHITE,
            });
            for t in quad(v) {
                if solid && near {
                    block.both(Surface::Concrete, Surface::Concrete, t);
                } else {
                    block.draw(Surface::Concrete, t);
                }
            }
        };
        for (level, w) in rings.windows(2).enumerate() {
            for k in 0..4 {
                let j = (k + 1) % 4;
                face([w[0][k], w[0][j], w[1][j], w[1][k]], level == 0);
            }
        }
        face(rings[3], false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_keeps_its_ends_and_its_length() {
        let line = resample(&[[0.0, 0.0], [30.0, 0.0], [30.0, 50.0]], 8.0);
        assert_eq!(line.len(), 11);
        assert_eq!(line[0], [0.0, 0.0]);
        assert!(dist(line[10], [30.0, 50.0]) < 1e-9);
        let long: f64 = line.windows(2).map(|w| dist(w[0], w[1])).sum();
        assert!(long > 77.0 && long < 80.1);
    }

    #[test]
    fn a_track_is_smoother_than_the_ground() {
        let bounds = Rect {
            min: [0.0, 0.0],
            max: [400.0, 40.0],
        };
        let ground = |p: P2| (p[0] / 12.0).sin() * 2.0;
        let terrain = Terrain::sample(&bounds, ground);
        let track = Track::new(&[[4.0, 20.0], [396.0, 20.0]], &terrain);
        let ground = track.map(|t| t.ground).unwrap_or_default();
        let slopes = ground.windows(2).map(|w| (w[1] - w[0]).abs() / STEP_M);
        let middle: Vec<f64> = slopes.skip(8).take(30).collect();
        assert_eq!(middle.len(), 30);
        assert!(middle.iter().all(|s| *s < 0.05), "{middle:?}");
    }
}
