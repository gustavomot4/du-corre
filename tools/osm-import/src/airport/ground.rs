//! What covers the ground of the airport: asphalt, slabs of concrete, paint and
//! grass, without gaps or overlaps.

use dc_world::Surface;

use super::markings::{self, Paints};
use super::survey::{RUNWAY_HALF_M, Survey, TAXIWAY_HALF_M, Use};
use crate::autodrome::kit::Floor;
use crate::geo::{P2, Rect, add, dist, mul, right, sub, unit};
use crate::ground::{disc, drape, vertex};
use crate::mesh::{BlockBuilder, Vertex};
use crate::paving::PLAIN;
use crate::poly::{self, Shapes};
use crate::terrain::{CELL_M, Terrain};

/// `g` of the asphalt of a runway and of what only taxies. See
/// `track_looks.gdshaderinc`.
const RUNWAY: u8 = 124;
const TAXIWAY: u8 = 125;
/// `g` of slabs of concrete, for the cement of `ground.gdshader`, and of the grass
/// between the runways.
const SLABS: u8 = 253;
const AIRFIELD: u8 = 253;

/// The asphalt beside the paint of the edge of a runway.
const EDGE_M: f64 = 3.5;
const ROAD_HALF_M: f64 = 3.0;
/// Around a building nothing grows.
const YARD_M: f64 = 16.0;
/// The step up to the sidewalks of the streets around, and how far in it starts.
const STREET_STEP_M: f64 = 0.15;
const STREET_REACH_M: f64 = 9.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Look {
    /// The runway of this number.
    Runway(usize),
    Taxiway,
    Road,
    Paint([u8; 4]),
    Slabs,
    Yard,
    Grass,
}

impl Look {
    fn surfaces(self) -> (Surface, Surface) {
        match self {
            Self::Runway(_) | Self::Taxiway | Self::Road => (Surface::Asphalt, Surface::Asphalt),
            Self::Paint(_) => (Surface::Marking, Surface::Asphalt),
            Self::Slabs | Self::Yard => (Surface::Lot, Surface::Lot),
            Self::Grass => (Surface::Grass, Surface::Grass),
        }
    }
}

pub struct Ground {
    layers: Vec<(Look, Shapes)>,
    /// Where planes roll: it is even.
    pub paved: Shapes,
    site: Vec<Vec<P2>>,
}

pub fn pieces(rings: &[Vec<P2>]) -> Shapes {
    let shapes: Shapes = rings
        .iter()
        .filter(|r| r.len() > 2 && crate::geo::area2(r).abs() > 1e-6)
        .map(|r| poly::piece(r))
        .collect();
    poly::union(&shapes)
}

/// A band along a line, `half` metres to each side, round at its corners.
pub fn band(points: &[P2], half: f64, out: &mut Shapes) {
    for w in points.windows(2) {
        if dist(w[0], w[1]) > 0.05 {
            let side = mul(right(unit(sub(w[1], w[0]))), half);
            let back = mul(side, -1.0);
            out.push(poly::piece(&[
                add(w[0], side),
                add(w[1], side),
                add(w[1], back),
                add(w[0], back),
            ]));
        }
    }
    if half > 1.0 {
        out.extend(points.iter().map(|p| disc(*p, half)));
    }
}

impl Ground {
    pub fn new(survey: &Survey, routes: &[Vec<P2>]) -> Self {
        let site = vec![survey.site.clone()];
        let shape = pieces(&site);
        let mine = |s: Shapes| poly::intersect(&poly::union(&s), &shape);
        let strips: Vec<Shapes> = survey
            .runways
            .iter()
            .map(|r| {
                let half = RUNWAY_HALF_M + EDGE_M;
                pieces(&[r.strip([-6.0, r.long + 6.0], [-half, half])])
            })
            .collect();
        let mut taxi = Vec::new();
        for t in &survey.taxiways {
            band(&t.points, TAXIWAY_HALF_M, &mut taxi);
        }
        for s in &strips {
            taxi.extend(s.iter().cloned());
        }
        // The corners between two of them are wide.
        let taxi = poly::intersect(&poly::close(&poly::union(&taxi), 9.0), &shape);
        let mut aprons = pieces(&survey.aprons);
        // The planes stand right before the building.
        aprons = poly::join(&aprons, &poly::offset(&pieces(&[strip_of(survey)]), 9.0));
        let aprons = poly::intersect(&poly::close(&aprons, 6.0), &shape);
        let sheds: Vec<Vec<P2>> = survey
            .sheds
            .iter()
            .filter(|s| s.used != Use::Roof || s.high > 3.0)
            .map(|s| s.ring.clone())
            .chain([survey.terminal.clone()])
            .collect();
        let yards = poly::close(&poly::offset(&pieces(&sheds), YARD_M), 10.0);
        let yards = poly::intersect(&yards, &shape);
        let mut roads = Vec::new();
        for r in &survey.roads {
            band(r, ROAD_HALF_M, &mut roads);
        }
        let roads = mine(roads);
        let paved = poly::join(&poly::join(&taxi, &aprons), &yards);

        let mut layers: Vec<(Look, Shapes)> = Vec::new();
        let mut taken: Shapes = Vec::new();
        let mut put = |look: Look, shapes: &Shapes| {
            let free = poly::subtract(shapes, &taken);
            taken = poly::join(&taken, &free);
            layers.push((look, poly::keep_larger_than(free, 0.002)));
        };
        let on = poly::join(&taxi, &aprons);
        let Paints { list } = markings::all(survey, routes);
        for (color, shapes) in list {
            put(Look::Paint(color), &poly::intersect(&shapes, &on));
        }
        for (i, s) in strips.iter().enumerate() {
            put(Look::Runway(i), &poly::intersect(s, &shape));
        }
        put(Look::Taxiway, &taxi);
        put(Look::Slabs, &aprons);
        put(Look::Road, &roads);
        put(Look::Yard, &yards);
        put(Look::Grass, &shape);
        Self {
            layers,
            paved,
            site,
        }
    }

    pub fn shape(&self) -> Shapes {
        pieces(&self.site)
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
        t.map(|p| {
            let mut v = vertex(terrain, p, 0.0);
            v.color = PLAIN;
            match look {
                Look::Runway(i) => {
                    let r = &survey.runways[i];
                    v.uv = r.place(p);
                    // b: how long it is, by 10 m, for the rubber of the landings.
                    let long = (r.long / 10.0).round().min(255.0) as u8;
                    v.color = [i as u8, RUNWAY, long, 180];
                }
                Look::Taxiway | Look::Road => v.color = [0, TAXIWAY, 0, 1],
                Look::Slabs => {
                    v.uv = survey.runways[0].place(p);
                    v.color = [0, SLABS, 0, 1];
                }
                Look::Grass => v.color = [0, AIRFIELD, 0, 1],
                Look::Paint(color) => v.color = color,
                Look::Yard => {}
            }
            if matches!(look, Look::Yard | Look::Grass | Look::Road) {
                v.at[1] += self.step(p);
            }
            v
        })
    }

    /// Asphalt and grass, for who sees the place from another block.
    pub fn seen_from_afar(&self) -> (Shapes, Shapes) {
        let of = |wanted: &dyn Fn(Look) -> bool| {
            let mut all: Shapes = Vec::new();
            for (_, shapes) in self.layers.iter().filter(|(l, _)| wanted(*l)) {
                all.extend(shapes.iter().cloned());
            }
            poly::union(&all)
        };
        let road = |l| matches!(l, Look::Runway(_) | Look::Taxiway | Look::Paint(_));
        (of(&road), of(&|l| l == Look::Grass))
    }
}

impl Floor for Ground {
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

    fn holds(&self, p: P2) -> bool {
        crate::geo::inside(p, &self.site)
    }

    fn is_driven(&self, p: P2) -> bool {
        self.layers.iter().any(|(look, shapes)| {
            !matches!(look, Look::Grass | Look::Yard)
                && shapes.iter().any(|s| {
                    poly::bounds(s).contains(p) && crate::geo::inside(p, &poly::to_rings(s))
                })
        })
    }
}

/// The long side of the terminal, where the bridges are, as a thin strip.
fn strip_of(survey: &Survey) -> Vec<P2> {
    let ends: Vec<P2> = survey
        .bridges
        .iter()
        .filter_map(|b| b.first())
        .copied()
        .collect();
    let north = ends.iter().min_by(|a, b| a[1].total_cmp(&b[1]));
    let south = ends.iter().max_by(|a, b| a[1].total_cmp(&b[1]));
    let (Some(a), Some(b)) = (north, south) else {
        return Vec::new();
    };
    let side = mul(right(unit(sub(*b, *a))), 0.5);
    let back = mul(side, -1.0);
    vec![add(*a, side), add(*b, side), add(*b, back), add(*a, back)]
}
