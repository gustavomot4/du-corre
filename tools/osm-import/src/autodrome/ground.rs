//! What covers the ground of the autodrome: asphalt, paint, kerbs, grass and
//! water, without gaps or overlaps.

use dc_world::Surface;

use super::kit::Floor;
use super::letters;
use super::survey::{Line, Painted, Station, Survey};
use crate::geo::{P2, Rect, add, dist, mul, right};
use crate::ground::{drape, vertex};
use crate::mesh::{BlockBuilder, Vertex};
use crate::paving::PLAIN;
use crate::poly::{self, Shapes};
use crate::terrain::{CELL_M, Terrain};

/// `g` of the asphalt that follows a racing line, of the lane of the pits and
/// of what is beside the track. See `track_looks.gdshaderinc`.
const RACE: u8 = 127;
const PITS: u8 = 126;
const RUN_OFF: u8 = 125;
/// `g` of the gravel that stops who left the track.
const GRAVEL: u8 = 254;
/// `a` of the paint of a race track, which is done again every year.
const FRESH: u8 = 254;

const WHITE: [u8; 4] = [236, 236, 230, FRESH];
const GREEN: [u8; 4] = [3, 15, 8, FRESH];
const YELLOW: [u8; 4] = [230, 150, 10, FRESH];
const BLUE: [u8; 4] = [7, 38, 50, FRESH];
const PALE: [u8; 4] = [20, 38, 44, FRESH];
const GREY: [u8; 4] = [120, 120, 116, FRESH];

pub const EDGE_LINE_M: f64 = 0.14;
const KERB_WIDE_M: f64 = 1.55;
/// The dark foot under the teeth.
const KERB_FOOT_M: f64 = 0.35;
const KERB_HIGH_M: f64 = 0.05;
const STRIP_WIDE_M: f64 = 0.5;
const SAUSAGE_WIDE_M: f64 = 1.3;
const SAUSAGE_HIGH_M: f64 = 0.09;
/// The step up to the sidewalks of the streets around.
const STREET_STEP_M: f64 = 0.15;
/// Beside the track the asphalt is as good as on it, this far from its edges.
const FAST_M: f64 = 13.0;
/// Half of a road inside.
pub const ROAD_HALF_M: f64 = 3.0;
const STREET_REACH_M: f64 = 9.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Look {
    Race,
    Pits,
    RunOff,
    /// The same asphalt where nobody drives fast: lamps and trees may stand on it.
    Paved,
    Paint([u8; 4]),
    /// Paint that rises from the edge of the track: how wide and how high.
    Kerb([u8; 4], f64, f64),
    Yard,
    Grass,
    Wood,
    Gravel,
    Water,
}

impl Look {
    fn surfaces(self) -> (Surface, Surface) {
        match self {
            Self::Race | Self::Pits | Self::RunOff => (Surface::Asphalt, Surface::Asphalt),
            Self::Paved => (Surface::Asphalt, Surface::Lot),
            Self::Paint(_) => (Surface::Marking, Surface::Asphalt),
            // They shake the wheel and hold a little less than the asphalt.
            Self::Kerb(..) => (Surface::Marking, Surface::Sidewalk),
            Self::Yard => (Surface::Lot, Surface::Lot),
            Self::Grass | Self::Wood | Self::Gravel => (Surface::Grass, Surface::Grass),
            Self::Water => (Surface::Water, Surface::Water),
        }
    }
}

pub struct Ground {
    layers: Vec<(Look, Shapes)>,
    site: Vec<Vec<P2>>,
}

fn pieces(rings: Vec<Vec<P2>>) -> Shapes {
    let shapes: Shapes = rings
        .iter()
        .filter(|r| crate::geo::area2(r).abs() > 1e-6)
        .map(|r| poly::piece(r))
        .collect();
    poly::union(&shapes)
}

/// A band beside the track, measured from its edge.
fn beside(track: &Line, m: &Painted, inner: f64, outer: f64) -> Vec<Vec<P2>> {
    track.band(m.from, m.to, 3.0, |p| {
        [m.side * (p.half + inner), m.side * (p.half + outer)]
    })
}

/// A rectangle on the road, `long` along it and centred across at `lat`.
fn box_on(line: &Line, s: f64, long: f64, lat: f64, wide: f64) -> Vec<P2> {
    let p = line.at(s);
    let across = right(p.ahead);
    [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]
        .iter()
        .map(|(u, v)| {
            let side = mul(across, lat + v * wide);
            add(p.at, add(mul(p.ahead, u * long), side))
        })
        .collect()
}

/// Text on the ground: `at` is where it starts, `way` where it is read to.
fn written(text: &str, at: P2, way: P2, tall: f64) -> Vec<Vec<P2>> {
    let up = mul(right(way), -1.0);
    letters::line(text)
        .into_iter()
        .map(|piece| {
            piece
                .iter()
                .map(|p| add(at, add(mul(way, p[0] * tall), mul(up, p[1] * tall))))
                .collect()
        })
        .collect()
}

/// Places of the starting grid: distance of the front line and side.
pub fn grid(survey: &Survey) -> Vec<(f64, f64)> {
    (0..22)
        .map(|k| {
            let s = survey.paint.start - 2.5 - 8.0 * f64::from(k);
            (s, if k % 2 == 0 { 2.4 } else { -2.4 })
        })
        .collect()
}

impl Ground {
    pub fn new(survey: &Survey) -> Self {
        let (track, paint) = (&survey.track, &survey.paint);
        let whole = |line: &Line, extra: f64| {
            pieces(line.band(0.0, line.length, 3.0, |p| {
                [-(p.half + extra), p.half + extra]
            }))
        };
        let road = whole(track, 0.0);
        let lane = lane_shape(survey);
        let mut layers: Vec<(Look, Shapes)> = Vec::new();
        let mut taken: Shapes = Vec::new();
        let mut put = |look: Look, shapes: Shapes, taken: &mut Shapes| {
            let free = poly::subtract(&shapes, taken);
            *taken = poly::join(taken, &free);
            layers.push((look, poly::keep_larger_than(free, 0.002)));
        };

        // On the road.
        let mut white = Vec::new();
        let edges = |line: &Line, inner: f64, outer: f64| -> Vec<Vec<P2>> {
            [-1.0, 1.0]
                .iter()
                .flat_map(|side| {
                    line.band(0.0, line.length, 3.0, |p| {
                        [side * (p.half + inner), side * (p.half + outer)]
                    })
                })
                .collect()
        };
        white.extend(edges(track, -EDGE_LINE_M, 0.0));
        for s in &paint.across {
            white.push(box_on(track, *s, 0.3, 0.0, 2.0 * track.at(*s).half));
        }
        white.push(box_on(
            track,
            paint.start,
            0.5,
            0.0,
            2.0 * track.at(paint.start).half,
        ));
        for (s, lat) in grid(survey) {
            white.push(box_on(track, s, 0.15, lat, 2.7));
            for side in [-1.0, 1.0] {
                white.push(box_on(track, s - 0.4, 0.8, lat + side * 1.28, 0.14));
            }
        }
        // The chequered line, two rows of half a metre.
        let half = track.at(paint.finish).half;
        let cells = (2.0 * half / 0.5).floor() as usize;
        let mut dark = Vec::new();
        for k in 0..cells {
            for row in 0..2 {
                let lat = -half + (k as f64 + 0.5) * 2.0 * half / cells as f64;
                let wide = 2.0 * half / cells as f64;
                let cell = box_on(track, paint.finish + 0.5 * row as f64, 0.5, lat, wide);
                if (k + row).is_multiple_of(2) {
                    white.push(cell);
                } else {
                    dark.push(cell);
                }
            }
        }
        let white = poly::intersect(&pieces(white), &poly::join(&road, &lane));
        put(Look::Paint(WHITE), white, &mut taken);
        put(Look::Paint([26, 26, 28, FRESH]), pieces(dark), &mut taken);
        put(Look::Race, road.clone(), &mut taken);
        lay_pits(survey, &lane, &mut |look, shapes| {
            put(look, shapes, &mut taken);
        });

        // Along its edges.
        let (mut blocks, mut base) = (Vec::new(), Vec::new());
        for m in &paint.kerbs {
            let count = ((m.to - m.from) / 2.0).floor() as usize;
            for k in 0..count {
                let from = m.from + 2.0 * k as f64;
                let block = Painted {
                    from,
                    to: from + 1.0,
                    ..*m
                };
                blocks.extend(beside(track, &block, 0.0, KERB_WIDE_M));
            }
            base.extend(beside(track, m, 0.0, KERB_WIDE_M + KERB_FOOT_M));
        }
        put(
            Look::Kerb(WHITE, KERB_WIDE_M, KERB_HIGH_M),
            pieces(blocks),
            &mut taken,
        );
        put(
            Look::Kerb(GREEN, KERB_WIDE_M, KERB_HIGH_M),
            pieces(base),
            &mut taken,
        );
        let bands = |list: &[Painted], wide: Option<f64>| {
            pieces(
                list.iter()
                    .flat_map(|m| {
                        let (inner, outer) = wide.map_or((m.inner, m.outer), |w| (0.0, w));
                        beside(track, m, inner, outer)
                    })
                    .collect(),
            )
        };
        put(
            Look::Kerb(YELLOW, STRIP_WIDE_M, 0.03),
            bands(&paint.strips, Some(STRIP_WIDE_M)),
            &mut taken,
        );
        put(
            Look::Kerb(YELLOW, SAUSAGE_WIDE_M / 2.0, SAUSAGE_HIGH_M),
            bands(&paint.sausages, Some(SAUSAGE_WIDE_M)),
            &mut taken,
        );

        // The run-off that carries names.
        let at = |s: f64, lat: f64| track.point(s, lat);
        let bay = vec![
            at(392.0, 6.6),
            at(384.0, 26.0),
            [-4344.6, 16115.2],
            [-4295.6, 16064.6],
            at(478.0, 7.2),
            at(460.0, 7.8),
            at(440.0, 7.0),
            at(420.0, 6.6),
        ];
        let line = crate::geo::unit(crate::geo::sub([-4295.6, 16064.6], [-4344.6, 16115.2]));
        let mut names = Vec::new();
        for (k, name) in ["DU CORRE", "DU CORRE", "DU CORRE"].iter().enumerate() {
            let from = add([-4344.6, 16115.2], mul(line, 9.0 + 20.0 * k as f64));
            let into = add(from, mul(right(line), -9.0));
            names.extend(written(name, into, mul(right(line), -1.0), 3.4));
        }
        let shoulder = track.at(3140.0);
        let away = right(shoulder.ahead);
        let from = add(shoulder.at, mul(away, shoulder.half + 7.0));
        names.extend(written("INTERLAGOS", from, shoulder.ahead, 5.2));
        let bay = pieces(vec![bay]);
        let blue = poly::join(&bands(&paint.blue, None), &bay);
        let site: Vec<Vec<P2>> = survey.of("site").map(|d| d.points.clone()).collect();
        let shape = poly::from_rings(&site);
        let areas = |kind: &str| {
            let rings: Vec<_> = survey.of(kind).map(|d| d.points.clone()).collect();
            poly::intersect(&pieces(rings), &shape)
        };
        let (white, green) = teeth(survey);
        put(Look::Paint(WHITE), white, &mut taken);
        put(Look::Paint(GREEN), green, &mut taken);
        let blue = poly::join(&blue, &areas("blue"));
        let pale = poly::join(&bands(&paint.pale, None), &areas("pale"));
        let names = poly::subtract(&pieces(names), &taken);
        put(Look::Paint(WHITE), names, &mut taken);
        put(
            Look::Paint(BLUE),
            poly::intersect(&blue, &shape),
            &mut taken,
        );
        put(
            Look::Paint(PALE),
            poly::intersect(&pale, &shape),
            &mut taken,
        );

        // The rest of the site.
        put(Look::Gravel, areas("gravel"), &mut taken);
        put(Look::Water, areas("lake"), &mut taken);
        let holes = areas("not-grass");
        let green = poly::subtract(&poly::join(&areas("grass"), &areas("marsh")), &holes);
        let wood = poly::join(&areas("wood"), &areas("scrub"));
        let mut driven = Vec::new();
        for d in survey.of("road") {
            for w in d.points.windows(2) {
                if dist(w[0], w[1]) > 0.05 {
                    let way = mul(
                        right(crate::geo::unit(crate::geo::sub(w[1], w[0]))),
                        ROAD_HALF_M,
                    );
                    let back = mul(way, -1.0);
                    let ring = [
                        add(w[0], way),
                        add(w[1], way),
                        add(w[1], back),
                        add(w[0], back),
                    ];
                    driven.push(poly::piece(&ring));
                }
                driven.push(crate::ground::disc(w[0], ROAD_HALF_M));
            }
        }
        put(
            Look::RunOff,
            poly::intersect(&poly::union(&driven), &shape),
            &mut taken,
        );
        put(Look::Wood, wood, &mut taken);
        put(Look::Paved, areas("paved"), &mut taken);
        put(Look::Grass, green, &mut taken);
        let mut paved = whole(track, 38.0);
        paved.push(poly::piece(&PADDOCK));
        for (look, all) in [(Look::RunOff, whole(track, FAST_M)), (Look::Paved, paved)] {
            put(
                look,
                poly::intersect(&poly::union(&all), &shape),
                &mut taken,
            );
        }
        put(Look::Yard, shape.clone(), &mut taken);
        Self { layers, site }
    }

    pub fn middle(&self) -> P2 {
        Rect::around(self.site.iter().flatten()).middle()
    }

    pub fn shape(&self) -> Shapes {
        pieces(self.site.clone())
    }

    pub fn emit(
        &self,
        survey: &Survey,
        terrain: &Terrain,
        bounds: &Rect,
        block: &mut BlockBuilder,
    ) {
        let square = poly::rect(bounds);
        for (look, shapes) in &self.layers {
            let mine = poly::intersect(shapes, &square);
            let (drawn, solid) = look.surfaces();
            drape(&mine, bounds, CELL_M, |t| {
                let t = self.corners(survey, terrain, *look, t);
                block.both(drawn, solid, t);
            });
        }
    }

    fn corners(&self, survey: &Survey, terrain: &Terrain, look: Look, t: [P2; 3]) -> [Vertex; 3] {
        let mut out = t.map(|p| {
            let mut v = vertex(terrain, p, 0.0);
            v.color = PLAIN;
            v
        });
        match look {
            Look::Race => follow(&survey.track, RACE, t, &mut out),
            Look::Pits => follow(&survey.pit, PITS, t, &mut out),
            Look::RunOff | Look::Paved => {
                for (v, p) in out.iter_mut().zip(t) {
                    v.color = [0, RUN_OFF, 0, 1];
                    v.at[1] += self.step(p);
                }
            }
            Look::Paint(color) => {
                for v in &mut out {
                    v.color = color;
                }
            }
            Look::Kerb(color, wide, high) => {
                for (v, p) in out.iter_mut().zip(t) {
                    v.color = color;
                    if let Some(b) = survey.track.beside(p) {
                        let d = b.lat.abs() - survey.track.at(b.s).half;
                        v.at[1] += rise(d, wide, high);
                    }
                }
            }
            Look::Yard | Look::Grass | Look::Wood | Look::Gravel | Look::Water => {
                for (v, p) in out.iter_mut().zip(t) {
                    if look == Look::Wood {
                        v.color = [0, 255, 0, 0];
                    } else if look == Look::Gravel {
                        v.color = [0, GRAVEL, 0, 0];
                    }
                    v.at[1] += self.step(p);
                }
            }
        }
        out
    }

    /// What the ground is from afar: everything paved, and what is green.
    pub fn seen_from_afar(&self) -> (Shapes, Shapes) {
        let of = |wanted: &dyn Fn(Look) -> bool| {
            let mut all: Shapes = Vec::new();
            for (look, shapes) in &self.layers {
                if wanted(*look) {
                    all.extend(shapes.iter().cloned());
                }
            }
            poly::union(&all)
        };
        let road = of(&|l| matches!(l, Look::Race | Look::Pits | Look::Paint(_) | Look::Kerb(..)));
        (road, of(&|l| matches!(l, Look::Grass | Look::Wood)))
    }
}

impl Floor for Ground {
    /// Whether a place belongs to the autodrome.
    fn holds(&self, p: P2) -> bool {
        crate::geo::inside(p, &self.site)
    }

    /// Where cars drive, race or not.
    fn is_driven(&self, p: P2) -> bool {
        self.layers.iter().any(|(look, shapes)| {
            look.surfaces().1 == Surface::Asphalt
                && shapes.iter().any(|s| {
                    poly::bounds(s).contains(p) && crate::geo::inside(p, &poly::to_rings(s))
                })
        })
    }

    /// The ground comes up to the sidewalks of the streets around.
    fn step(&self, p: P2) -> f64 {
        let mut least = f64::MAX;
        for ring in &self.site {
            for k in 0..ring.len() {
                let (_, d) = crate::geo::project(p, ring[k], ring[(k + 1) % ring.len()]);
                least = least.min(d);
            }
        }
        STREET_STEP_M * (1.0 - least / STREET_REACH_M).max(0.0)
    }
}

/// The kerbs of the older layouts, away from the track: flat paint, white and
/// green by turns.
fn teeth(survey: &Survey) -> (Shapes, Shapes) {
    let mut out = [Vec::new(), Vec::new()];
    for d in survey.of("teeth") {
        let points = super::kit::walked(&d.points, 1.0);
        for (k, w) in points.windows(2).enumerate() {
            let way = crate::geo::unit(crate::geo::sub(w[1], w[0]));
            let side = mul(right(way), KERB_WIDE_M / 2.0);
            let back = mul(side, -1.0);
            out[k % 2].push(vec![
                add(w[0], side),
                add(w[1], side),
                add(w[1], back),
                add(w[0], back),
            ]);
        }
    }
    let [white, green] = out;
    (pieces(white), pieces(green))
}

/// Up over the width of a kerb, and down again at once.
fn rise(d: f64, wide: f64, high: f64) -> f64 {
    if d <= wide {
        high * (d / wide).max(0.0)
    } else {
        high * (1.0 - (d - wide) / KERB_FOOT_M).max(0.0)
    }
}

/// Distance along and across in UV, the racing line in `b` and half the width,
/// in eighths of a metre, in `a`.
fn follow(line: &Line, code: u8, t: [P2; 3], out: &mut [Vertex; 3]) {
    let mut first: Option<f64> = None;
    for (v, p) in out.iter_mut().zip(t) {
        let Some(b) = line.beside(p) else { continue };
        let from = *first.get_or_insert(b.s);
        // Where the lap begins again the measure goes on.
        let s = if !line.closed || (b.s - from).abs() < line.length / 2.0 {
            b.s
        } else if b.s < from {
            b.s + line.length
        } else {
            b.s - line.length
        };
        let p: Station = line.at(b.s);
        v.uv = [s, b.lat];
        let racing = ((p.racing + 10.0) / 20.0 * 255.0).round().clamp(0.0, 255.0);
        v.color = [17, code, racing as u8, (p.half * 8.0).round() as u8];
    }
}

/// The yard behind the pits, for the lorries.
const PADDOCK: [P2; 16] = [
    [-4163.1, 15433.8],
    [-4051.2, 15463.8],
    [-4100.3, 15540.3],
    [-4138.5, 15638.6],
    [-4124.9, 15701.3],
    [-4122.1, 15775.1],
    [-4152.2, 15847.7],
    [-4180.0, 15930.0],
    [-4240.0, 15990.0],
    [-4330.0, 15960.0],
    [-4360.0, 15990.0],
    [-4440.0, 15690.0],
    [-4400.0, 15640.0],
    [-4288.7, 15608.5],
    [-4255.9, 15562.1],
    [-4206.8, 15474.8],
];

/// The lane for its whole length and the apron before the garages.
fn lane_shape(survey: &Survey) -> Shapes {
    let (track, pit) = (&survey.track, &survey.pit);
    let mut all = pit.band(0.0, pit.length, 3.0, |p| [-p.half, p.half]);
    let [from, to] = super::pits::garages(track);
    all.extend(track.band(from, to, 3.0, |_| {
        [super::pits::FRONT_LAT, super::pits::WALL_LAT - 0.6]
    }));
    pieces(all)
}

/// Asphalt and paint of the pits.
fn lay_pits(survey: &Survey, lane: &Shapes, put: &mut dyn FnMut(Look, Shapes)) {
    let (track, pit) = (&survey.track, &survey.pit);
    let [from, to] = super::pits::garages(track);
    let s_of = |s: f64| pit.beside(track.point(s, -15.0)).map_or(0.0, |b| b.s);
    let (first, last) = (s_of(from), s_of(to));
    let mut white = Vec::new();
    let mut blue = Vec::new();
    for (a, b) in [(14.0, first), (last, pit.length - 60.0)] {
        for side in [-1.0, 1.0] {
            white.extend(pit.band(a, b, 3.0, |p| [side * (p.half - 0.12), side * p.half]));
        }
    }
    for side in [-1.0, 1.0] {
        blue.extend(pit.band(150.0, first, 3.0, |p| {
            [side * p.half, side * (p.half + 1.9)]
        }));
    }
    // Between the fast lane and the one where they work.
    white.extend(track.band(from, to, 3.0, |_| [-16.95, -16.8]));
    white.extend(track.band(from, to, 3.0, |_| [-18.65, -18.5]));
    blue.extend(track.band(from, to, 3.0, |_| [-18.5, -16.95]));
    white.extend(track.band(from, to, 3.0, |_| [-12.75, -12.6]));
    // Where the limit of speed begins and ends.
    white.push(box_on(track, from - 66.0, 0.3, -14.6, 5.2));
    white.push(box_on(track, to + 4.0, 0.3, -16.3, 6.8));
    // The nose between the track and the lane: chevrons that point ahead.
    let nose = |s: f64| -> Option<[f64; 2]> {
        let p = pit.beside(track.point(s, -track.at(s).half))?;
        let gap = -p.lat - pit.at(p.s).half;
        let edge = track.at(s).half;
        (gap > 0.05).then_some([-(edge + gap), -edge])
    };
    let mut s = 3944.0;
    while s < 4012.0 {
        let tip = |s: f64| nose(s).map(|[a, b]| (track.point(s, a), track.point(s, b)));
        let mid = |s: f64| nose(s).map(|[a, b]| track.point(s, (a + b) / 2.0));
        if let (Some((a0, b0)), Some((a1, b1)), Some(m0), Some(m1)) =
            (tip(s), tip(s + 1.6), mid(s - 3.0), mid(s - 1.4))
        {
            white.push(vec![a0, m0, m1, a1]);
            white.push(vec![b0, b1, m1, m0]);
        }
        s += 5.6;
    }
    let island: Vec<Vec<P2>> = (0..48)
        .filter_map(|k| {
            let (a, b) = (3944.0 + 3.0 * f64::from(k), 3947.0 + 3.0 * f64::from(k));
            let (p, q) = (nose(a)?, nose(b)?);
            Some(vec![
                track.point(a, p[0]),
                track.point(a, p[1]),
                track.point(b, q[1]),
                track.point(b, q[0]),
            ])
        })
        .collect();
    // One box of work before each garage.
    let mut yellow = Vec::new();
    for g in super::pits::doors(track) {
        for lat in [-19.2, -22.6] {
            yellow.push(box_on(track, g, 6.2, lat, 0.12));
        }
        for end in [-3.1, 3.1] {
            yellow.push(box_on(track, g + end, 0.12, -20.9, 3.5));
        }
    }
    let on_lane = |rings: Vec<Vec<P2>>| poly::intersect(&pieces(rings), lane);
    put(Look::Paint(YELLOW), on_lane(yellow));
    let mut names = Vec::new();
    for k in 0..3 {
        let p = track.at(4026.0 + 16.0 * f64::from(k));
        let at = add(p.at, mul(right(p.ahead), -(p.half + 3.0)));
        names.extend(written("DU CORRE", at, p.ahead, 1.9));
    }
    put(Look::Paint(WHITE), pieces(names));
    put(Look::Paint(WHITE), pieces(white));
    put(Look::Paint(BLUE), pieces(blue));
    put(Look::Pits, lane.clone());
    put(Look::Paint(BLUE), pieces(island));
    put(Look::Paint(GREY), Vec::new());
}
