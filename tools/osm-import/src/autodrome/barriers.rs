//! What stops a car: guard rails, concrete, tyres and fences.

use super::gates::{at_gate, steps};
use super::kit::{Kit, P3, Part, Tone, look, ways};
use super::pits;
use super::survey::Survey;
use crate::geo::{P2, add, dist, lerp, mul, right};

const RAIL_HIGH_M: f64 = 0.93;
const FENCE_TOP_M: f64 = 3.7;
/// The fence leans over the track at its top, this far.
const LEAN_M: f64 = 0.55;
const POST_M: f64 = 4.0;
const TYRES_HIGH_M: f64 = 1.05;
const TYRES_DEEP_M: f64 = 0.66;

pub fn lift(p: P2, y: f64) -> P3 {
    [p[0], y, p[1]]
}

impl Kit<'_> {
    /// A sheet that follows the ground between two heights above it, moved
    /// `aside` metres to the right of the line.
    fn sheet(&mut self, points: &[P2], aside: f64, y: [f64; 2], color: [u8; 4]) {
        let way = ways(points);
        let mut along = 0.0;
        for k in 0..points.len().saturating_sub(1) {
            let at = |k: usize| add(points[k], mul(right(way[k]), aside));
            let (a, b) = (at(k), at(k + 1));
            let (ya, yb) = (self.ground(points[k]), self.ground(points[k + 1]));
            let long = dist(a, b);
            let q = [
                lift(a, ya + y[0]),
                lift(b, yb + y[0]),
                lift(b, yb + y[1]),
                lift(a, ya + y[1]),
            ];
            let uv = [
                [along, y[0]],
                [along + long, y[0]],
                [along + long, y[1]],
                [along, y[1]],
            ];
            self.face(&q, &uv, None, color);
            along += long;
        }
    }

    /// Nothing to see, only to be hit: both faces and no top, so that no wheel
    /// climbs on it.
    fn stops(&mut self, points: &[P2], half: f64, high: f64) {
        let way = ways(points);
        for k in 0..points.len().saturating_sub(1) {
            for side in [-half, half] {
                let at = |k: usize| add(points[k], mul(right(way[k]), side));
                let (ya, yb) = (self.ground(points[k]), self.ground(points[k + 1]));
                let (a, b) = (at(k), at(k + 1));
                self.stop([
                    lift(a, ya - 0.3),
                    lift(b, yb - 0.3),
                    lift(b, yb + high),
                    lift(a, ya + high),
                ]);
            }
        }
    }

    fn posts(&mut self, points: &[P2], every: f64, mut one: impl FnMut(&mut Self, P2, P2)) {
        let way = ways(points);
        let mut left = 0.0;
        for k in 0..points.len().saturating_sub(1) {
            let long = dist(points[k], points[k + 1]);
            while left < long {
                one(self, lerp(points[k], points[k + 1], left / long), way[k]);
                left += every;
            }
            left -= long;
        }
    }

    /// The tall mesh behind a rail or a wall, from `foot` up.
    pub fn catch_fence(&mut self, points: &[P2], toward: f64, foot: f64) {
        let mesh = look(Part::Fence, 0, Tone::Silver);
        self.sheet(points, 0.0, [foot, FENCE_TOP_M - 0.6], mesh);
        let way = ways(points);
        let mut along = 0.0;
        for k in 0..points.len().saturating_sub(1) {
            let top = |k: usize, out: f64, up: f64| {
                let p = add(points[k], mul(right(way[k]), toward * out));
                lift(p, self.ground(points[k]) + up)
            };
            let q = [
                top(k, 0.0, FENCE_TOP_M - 0.6),
                top(k + 1, 0.0, FENCE_TOP_M - 0.6),
                top(k + 1, LEAN_M, FENCE_TOP_M),
                top(k, LEAN_M, FENCE_TOP_M),
            ];
            let long = dist(points[k], points[k + 1]);
            let uv = [
                [along, 3.1],
                [along + long, 3.1],
                [along + long, 3.9],
                [along, 3.9],
            ];
            self.face(&q, &uv, None, mesh);
            along += long;
        }
        let steel = look(Part::Steel, 0, Tone::Silver);
        self.posts(points, POST_M, |kit, p, way| {
            let y = kit.ground(p);
            let back = add(p, mul(right(way), -toward * 0.06));
            let tip = add(p, mul(right(way), toward * LEAN_M));
            kit.tube(
                lift(back, y),
                lift(back, y + FENCE_TOP_M - 0.6),
                0.045,
                4,
                steel,
            );
            kit.tube(
                lift(back, y + FENCE_TOP_M - 0.6),
                lift(tip, y + FENCE_TOP_M),
                0.04,
                3,
                steel,
            );
        });
    }

    /// Three beams on posts.
    pub fn guard_rail(&mut self, points: &[P2], toward: f64) {
        let beam = look(Part::Rail, 0, Tone::Silver);
        self.far = true;
        self.sheet(points, toward * 0.06, [0.0, RAIL_HIGH_M], beam);
        self.far = false;
        let steel = look(Part::Steel, 0, Tone::Grey);
        self.posts(points, 2.0, |kit, p, way| {
            let y = kit.ground(p);
            let at = add(p, mul(right(way), -toward * 0.03));
            kit.tube(lift(at, y), lift(at, y + RAIL_HIGH_M), 0.06, 3, steel);
        });
        self.stops(points, 0.10, 1.25);
    }

    pub fn concrete_wall(&mut self, points: &[P2], half: f64, high: f64, tone: Tone) {
        let wall = look(Part::Concrete, 0, tone);
        self.far = true;
        self.sheet(points, -half, [0.0, high], wall);
        self.sheet(points, half, [0.0, high], wall);
        let way = ways(points);
        for k in 0..points.len().saturating_sub(1) {
            let at = |k: usize, side: f64| {
                let p = add(points[k], mul(right(way[k]), side));
                lift(p, self.ground(points[k]) + high)
            };
            let q = [at(k, -half), at(k + 1, -half), at(k + 1, half), at(k, half)];
            let below = lift(points[k], self.ground(points[k]) - 5.0);
            self.panel(q, Some(below), wall, [0.0, 0.5]);
        }
        self.far = false;
        self.stops(points, half, high.max(1.2));
    }

    /// Stacks of five, two deep, on the side of the track.
    pub fn tyres(&mut self, points: &[P2], toward: f64, tone: Tone) {
        let rubber = look(Part::Tyres, 1, tone);
        let front = toward * (TYRES_DEEP_M + 0.12);
        self.far = true;
        self.sheet(points, front, [0.0, TYRES_HIGH_M], rubber);
        self.far = false;
        let way = ways(points);
        let top = look(Part::Tyres, 0, Tone::Black);
        for k in 0..points.len().saturating_sub(1) {
            let at = |k: usize, side: f64| {
                let p = add(points[k], mul(right(way[k]), side));
                lift(p, self.ground(points[k]) + TYRES_HIGH_M)
            };
            let q = [
                at(k, toward * 0.1),
                at(k + 1, toward * 0.1),
                at(k + 1, front),
                at(k, front),
            ];
            let below = lift(points[k], self.ground(points[k]) - 5.0);
            self.panel(q, Some(below), top, [0.0, 0.0]);
        }
        let moved: Vec<P2> = points
            .iter()
            .zip(&way)
            .map(|(p, w)| add(*p, mul(right(*w), front * 0.5)))
            .collect();
        self.stops(&moved, TYRES_DEEP_M / 2.0 + 0.05, 1.25);
    }

    /// The wire around any yard.
    fn wire(&mut self, points: &[P2], high: f64) {
        self.sheet(
            points,
            0.0,
            [0.05, high],
            look(Part::Fence, 1, Tone::Silver),
        );
        let steel = look(Part::Steel, 0, Tone::Grey);
        self.posts(points, 3.0, |kit, p, _| {
            let y = kit.ground(p);
            kit.tube(lift(p, y), lift(p, y + high), 0.035, 3, steel);
        });
        self.stops(points, 0.06, high);
    }
}

/// Outsides where the cars arrive fast, by distance and side: tyres before the
/// rail.
const TYRES: [(f64, f64, f64, Tone); 11] = [
    (345.0, 395.0, 1.0, Tone::Navy),
    (440.0, 500.0, -1.0, Tone::Navy),
    (1360.0, 1480.0, 1.0, Tone::Navy),
    (1560.0, 1650.0, 1.0, Tone::Navy),
    (1990.0, 2130.0, -1.0, Tone::Navy),
    (2290.0, 2400.0, -1.0, Tone::Navy),
    (2440.0, 2560.0, 1.0, Tone::Navy),
    (2700.0, 2790.0, -1.0, Tone::Navy),
    (2960.0, 3080.0, 1.0, Tone::Navy),
    (3225.0, 3330.0, 1.0, Tone::Navy),
    (3650.0, 3700.0, -1.0, Tone::Navy),
];

/// Where the walls of the pit straight are drawn here and not from the map.
fn by_the_pits(s: f64, lat: f64) -> bool {
    (s > 4085.0 && (-11.5..12.5).contains(&lat))
        || (s > 4190.0 && (-23.5..12.5).contains(&lat))
        || (s < 306.0 && (-23.5..12.8).contains(&lat))
}

pub fn build(kit: &mut Kit, survey: &Survey) {
    let (track, pit) = (&survey.track, &survey.pit);
    let gates = super::gates::places(survey);
    // Of the map, piece by piece: what each one is depends on where it runs.
    for d in survey
        .drawn
        .iter()
        .filter(|d| matches!(d.kind, "fence" | "wall"))
    {
        let points = steps(&d.points, &gates);
        let place = |p: P2| track.beside(p);
        let mut runs: Vec<(u8, f64, Vec<P2>)> = Vec::new();
        for w in points.windows(2) {
            let middle = lerp(w[0], w[1], 0.5);
            let on_track = place(middle);
            let in_way = on_track.is_some_and(|b| b.lat.abs() < track.at(b.s).half + 0.4)
                || pit
                    .beside(middle)
                    .is_some_and(|b| b.lat.abs() < pit.at(b.s).half + 0.3);
            let kind = match on_track {
                _ if in_way || at_gate(&gates, middle) => 9,
                Some(b) if by_the_pits(b.s, b.lat) => 9,
                _ if d.kind == "wall" => 2,
                Some(b) if b.lat.abs() < 46.0 => u8::from(b.lat > 0.0),
                _ => 3,
            };
            // On which side of this piece the track is.
            let ahead = crate::geo::sub(w[1], w[0]);
            let toward = on_track.map_or(1.0, |b| {
                let to = crate::geo::sub(track.at(b.s).at, middle);
                if crate::geo::dot(to, right(ahead)) >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            });
            match runs.last_mut() {
                Some((k, t, points)) if *k == kind && *t == toward => points.push(w[1]),
                _ => runs.push((kind, toward, vec![w[0], w[1]])),
            }
        }
        for (kind, toward, points) in runs {
            match kind {
                0 => kit.guard_rail(&points, toward),
                1 => {
                    kit.guard_rail(&points, toward);
                    kit.catch_fence(&shifted(&points, -toward * 0.35), toward, 0.0);
                }
                2 => {
                    kit.concrete_wall(&points, 0.1, 2.6, Tone::Beige);
                }
                3 => kit.wire(&points, 2.2),
                _ => {}
            }
        }
    }
    // Inside, away from the track: a rail or tyres that stand alone.
    for d in survey.of("rail") {
        kit.guard_rail(&d.points, 1.0);
    }
    for d in survey.of("tyres") {
        let points = super::kit::walked(&d.points, 6.0);
        kit.tyres(&points, 1.0, Tone::Navy);
        kit.tyres(&points, -1.0, Tone::Navy);
    }
    // The straight of the pits: concrete under the rail and the fence.
    let lap = track.length;
    let right_side = line(track, 4085.0, lap + 306.0, |s| track.at(s).half + 2.75);
    kit.concrete_wall(&right_side.points, 0.16, 1.0, Tone::Beige);
    kit.catch_fence(&right_side.points, right_side.toward, 1.0);
    // Only a rail divides the track from the lane until the wall begins.
    let split = line(track, 4092.0, 4206.0, |s| {
        let half = track.at(s).half;
        -(half + if s < 4165.0 { 2.45 } else { 1.6 })
    });
    kit.concrete_wall(&split.points, 0.15, 1.0, Tone::Beige);
    kit.catch_fence(&split.points, split.toward, 1.0);
    let wall = line(track, 4206.0, lap + 300.0, |_| pits::WALL_LAT + 0.9);
    kit.concrete_wall(&wall.points, 0.15, 1.05, Tone::Beige);
    kit.catch_fence(&wall.points, wall.toward, 1.05);
    for (from, to, side, tone) in TYRES {
        tyre_run(kit, survey, from, to, side, tone);
    }
}

struct Beside {
    points: Vec<P2>,
    toward: f64,
}

fn line(track: &super::survey::Line, from: f64, to: f64, lat: impl Fn(f64) -> f64) -> Beside {
    let n = ((to - from) / 4.0).ceil() as usize;
    let at = |k: usize| from + (to - from) * k as f64 / n as f64;
    Beside {
        points: (0..=n).map(|k| track.point(at(k), lat(at(k)))).collect(),
        toward: if lat(from) > 0.0 { -1.0 } else { 1.0 },
    }
}

fn shifted(points: &[P2], by: f64) -> Vec<P2> {
    let way = ways(points);
    points
        .iter()
        .zip(way)
        .map(|(p, w)| add(*p, mul(right(w), by)))
        .collect()
}

/// Tyres before the first fence of the map on that side of the track, wherever it
/// runs.
fn tyre_run(kit: &mut Kit, survey: &Survey, from: f64, to: f64, side: f64, tone: Tone) {
    let track = &survey.track;
    let mut run: Vec<P2> = Vec::new();
    let flush = |kit: &mut Kit, run: &mut Vec<P2>| {
        if run.len() > 2 {
            kit.tyres(run, -side, tone);
        }
        run.clear();
    };
    let steps = ((to - from) / 4.0) as usize;
    for k in 0..=steps {
        let s = from + 4.0 * k as f64;
        let p = track.at(s);
        let out = mul(right(p.ahead), side);
        let hit = first_fence(survey, p.at, out, p.half + 3.0, 44.0);
        match hit {
            Some(d) => {
                let q = add(p.at, mul(out, d - 0.15));
                if run.last().is_some_and(|l| dist(*l, q) > 9.0) {
                    flush(kit, &mut run);
                }
                run.push(q);
            }
            None => flush(kit, &mut run),
        }
    }
    flush(kit, &mut run);
}

pub fn first_fence(survey: &Survey, from: P2, way: P2, least: f64, most: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for d in survey.of("fence") {
        for w in d.points.windows(2) {
            let e = crate::geo::sub(w[1], w[0]);
            let det = crate::geo::cross(way, e);
            if det.abs() < 1e-9 {
                continue;
            }
            let to = crate::geo::sub(w[0], from);
            let along = crate::geo::cross(to, e) / det;
            let share = crate::geo::cross(to, way) / det;
            if (0.0..=1.0).contains(&share)
                && (least..most).contains(&along)
                && best.is_none_or(|b| along < b)
            {
                best = Some(along);
            }
        }
    }
    best
}
