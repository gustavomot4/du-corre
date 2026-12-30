//! The paint of the airport: white on the runways, yellow where planes taxi.

use super::ground::{band, pieces};
use super::survey::{RUNWAY_HALF_M, Runway, Survey, TAXIWAY_HALF_M};
use crate::autodrome::letters;
use crate::geo::{P2, add, dist, dot, lerp, mul, right, sub, unit};
use crate::poly::{self, Shapes};

/// `a` of paint that is done again every year.
const FRESH: u8 = 254;
const WHITE: [u8; 4] = [232, 232, 226, FRESH];
const YELLOW: [u8; 4] = [226, 158, 14, FRESH];
const BLACK: [u8; 4] = [22, 22, 24, FRESH];
const RED: [u8; 4] = [150, 14, 12, FRESH];

const SIDE_LINE_M: f64 = 0.9;
/// A dash of the middle of a runway and what it takes with its gap.
const DASH_M: f64 = 30.0;
const DASHES_M: f64 = 50.0;
/// The bars of a threshold start here and are this long.
const BARS_M: [f64; 2] = [6.0, 36.0];
const BAR_WIDE_M: f64 = 1.75;
const LETTER_M: f64 = 9.0;
/// Where a pilot aims, from the threshold, and the marks of the zone around it.
const AIM_M: f64 = 300.0;
const ZONE_M: [f64; 3] = [150.0, 450.0, 600.0];
const TAXI_LINE_M: f64 = 0.14;

pub struct Paints {
    pub list: Vec<([u8; 4], Shapes)>,
}

/// Text on the ground, centred: `way` is where it is read to.
fn written(text: &str, middle: P2, way: P2, tall: f64) -> Vec<Vec<P2>> {
    let up = mul(right(way), -1.0);
    let parts = letters::line(text);
    let wide = parts.iter().flatten().map(|p| p[0]).fold(0.0, f64::max);
    parts
        .into_iter()
        .map(|piece| {
            let place = |p: &P2| {
                let along = mul(way, (p[0] - wide / 2.0) * tall);
                add(middle, add(along, mul(up, (p[1] - 0.5) * tall)))
            };
            piece.iter().map(place).collect()
        })
        .collect()
}

/// A runway seen from one of its ends: metres from there and to the right.
struct End<'a> {
    runway: &'a Runway,
    south: bool,
}

impl End<'_> {
    fn at(&self, s: f64, lat: f64) -> P2 {
        if self.south {
            self.runway.at(self.runway.long - s, -lat)
        } else {
            self.runway.at(s, lat)
        }
    }

    fn slab(&self, s: [f64; 2], lat: [f64; 2]) -> Vec<P2> {
        vec![
            self.at(s[0], lat[0]),
            self.at(s[1], lat[0]),
            self.at(s[1], lat[1]),
            self.at(s[0], lat[1]),
        ]
    }

    fn paint(&self, out: &mut Vec<Vec<P2>>) {
        let k = usize::from(self.south);
        let zero = self.runway.displaced[k];
        let h = RUNWAY_HALF_M;
        // Arrows up to the line, on asphalt where nobody lands.
        let mut s = zero - 16.0;
        while s > 14.0 && zero > 1.0 {
            out.push(self.slab([s - 14.0, s - 5.0], [-0.45, 0.45]));
            for side in [-1.0, 1.0] {
                out.push(vec![
                    self.at(s, 0.0),
                    self.at(s - 9.0, side * 3.0),
                    self.at(s - 6.4, 0.0),
                ]);
            }
            s -= 30.0;
        }
        if zero > 1.0 {
            out.push(self.slab([zero, zero + 1.8], [-h, h]));
        }
        for i in 0..6 {
            for side in [-1.0, 1.0] {
                let lat = side * (1.8 + 3.45 * f64::from(i));
                let far = lat + side * BAR_WIDE_M;
                let bar = [zero + BARS_M[0], zero + BARS_M[1]];
                out.push(self.slab(bar, [lat, far]));
            }
        }
        let name = &self.runway.names[k];
        let way = right(sub(self.at(1.0, 0.0), self.at(0.0, 0.0)));
        let split = name.find(|c: char| c.is_alphabetic()).unwrap_or(name.len());
        let (number, side) = name.split_at(split);
        let first = zero + BARS_M[1] + 12.0 + LETTER_M / 2.0;
        out.extend(written(side, self.at(first, 0.0), way, LETTER_M));
        let next = first + LETTER_M + 8.0;
        out.extend(written(number, self.at(next, 0.0), way, LETTER_M));
        for lat in [-1.0, 1.0] {
            let aim = [zero + AIM_M, zero + AIM_M + 45.0];
            out.push(self.slab(aim, [lat * 9.0, lat * 16.0]));
            for (i, from) in ZONE_M.iter().enumerate() {
                for bar in 0..(3 - i) {
                    let near = 9.0 + 4.5 * bar as f64;
                    let mark = [zero + from, zero + from + 22.5];
                    out.push(self.slab(mark, [lat * near, lat * (near + 3.0)]));
                }
            }
        }
    }
}

/// A line whose bends are round.
pub fn rounded(points: &[P2], rounds: usize) -> Vec<P2> {
    let mut line = points.to_vec();
    for _ in 0..rounds {
        let mut next = vec![line[0]];
        for w in line.windows(2) {
            next.push(lerp(w[0], w[1], 0.25));
            next.push(lerp(w[0], w[1], 0.75));
        }
        next.push(line[line.len() - 1]);
        line = next;
    }
    line
}

/// Everything painted, what lies on top first. `routes` are the lines to the
/// places where planes stop.
pub fn all(survey: &Survey, routes: &[Vec<P2>]) -> Paints {
    let mut white = Vec::new();
    let mut strips = Vec::new();
    for r in &survey.runways {
        for south in [false, true] {
            End { runway: r, south }.paint(&mut white);
        }
        let (from, to) = (r.displaced[0], r.long - r.displaced[1]);
        let mut s = from + 75.0;
        while s + DASH_M < to - 70.0 {
            white.push(r.strip([s, s + DASH_M], [-0.45, 0.45]));
            s += DASHES_M;
        }
        for side in [-1.0, 1.0] {
            let lat = side * (RUNWAY_HALF_M - SIDE_LINE_M);
            white.push(r.strip([0.0, r.long], [lat, side * RUNWAY_HALF_M]));
        }
        strips.push(r.strip([-6.0, r.long + 6.0], [-RUNWAY_HALF_M, RUNWAY_HALF_M]));
    }
    let strips = pieces(&strips);
    let (mut yellow, mut black) = (Vec::new(), Vec::new());
    for t in &survey.taxiways {
        band(&t.points, TAXI_LINE_M, &mut yellow);
        band(&t.points, TAXI_LINE_M + 0.12, &mut black);
    }
    for r in routes {
        band(r, TAXI_LINE_M, &mut yellow);
    }
    let mut red = Vec::new();
    let (mut bars, mut words) = (Vec::new(), Vec::new());
    for p in &survey.holds {
        hold(survey, *p, &mut bars, &mut red, &mut words);
    }
    let yellow = poly::join(
        &poly::subtract(&poly::union(&yellow), &strips),
        &pieces(&bars),
    );
    let black = poly::subtract(&poly::union(&black), &strips);
    let mut boxes = Vec::new();
    let mut numbers = Vec::new();
    for (gate, route) in survey.gates.iter().zip(routes) {
        let n = route.len();
        if n < 2 {
            continue;
        }
        let way = unit(sub(route[n - 1], route[n - 2]));
        let tip = route[n - 1];
        // The bar where the front wheel stops, and the number beside the line.
        let across = mul(right(way), 1.6);
        let stop = add(tip, mul(way, -5.0));
        boxes.push(vec![
            add(stop, across),
            add(add(stop, across), mul(way, 0.3)),
            add(sub(stop, across), mul(way, 0.3)),
            sub(stop, across),
        ]);
        let digits = gate.name.trim_start_matches(|c: char| !c.is_ascii_digit());
        let beside = add(tip, add(mul(way, -24.0), mul(right(way), 4.0)));
        numbers.extend(written(digits, beside, right(way), 2.4));
    }
    Paints {
        list: vec![
            (WHITE, pieces(&words)),
            (RED, pieces(&red)),
            (YELLOW, poly::join(&yellow, &pieces(&boxes))),
            (YELLOW, pieces(&numbers)),
            (WHITE, pieces(&white)),
            (BLACK, black),
        ],
    }
}

/// Where a plane waits before a runway: two lines and two rows of dashes, the
/// dashes on the side of the runway, and the names of the runway on red.
fn hold(
    survey: &Survey,
    p: P2,
    yellow: &mut Vec<Vec<P2>>,
    red: &mut Vec<Vec<P2>>,
    white: &mut Vec<Vec<P2>>,
) {
    let Some((at, mut way, _)) = survey.taxi(p) else {
        return;
    };
    let near = survey.runways.iter().map(|r| (r, r.place(at)));
    let near = near.filter(|(r, q)| q[0] > -80.0 && q[0] < r.long + 80.0);
    let Some((runway, _)) = near.min_by(|a, b| a.1[1].abs().total_cmp(&b.1[1].abs())) else {
        return;
    };
    let [s, _] = runway.place(at);
    if dot(way, sub(runway.at(s, 0.0), at)) < 0.0 {
        way = mul(way, -1.0);
    }
    let side = right(way);
    let place = |u: f64, v: f64| add(at, add(mul(way, u), mul(side, v)));
    let slab = |u: [f64; 2], v: [f64; 2]| {
        vec![
            place(u[0], v[0]),
            place(u[1], v[0]),
            place(u[1], v[1]),
            place(u[0], v[1]),
        ]
    };
    let h = TAXIWAY_HALF_M;
    for row in [0.0, 0.6] {
        yellow.push(slab([row, row + 0.3], [-h, h]));
    }
    for row in [1.2, 1.8] {
        let mut v = -h;
        while v + 0.9 < h {
            yellow.push(slab([row, row + 0.3], [v, v + 0.9]));
            v += 1.8;
        }
    }
    let text = runway.names.join("-");
    for v in [-1.0, 1.0] {
        let middle = v * h * 0.52;
        red.push(slab([-5.6, -2.2], [middle - 4.4, middle + 4.4]));
        let (tall, foot) = (1.9, place(-3.9, middle));
        white.extend(written(&text, foot, side, tall));
    }
}

/// The length of a line.
pub fn long(points: &[P2]) -> f64 {
    points.windows(2).map(|w| dist(w[0], w[1])).sum()
}
