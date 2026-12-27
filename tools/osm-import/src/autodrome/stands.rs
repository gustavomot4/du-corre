//! The grandstands, from the bare concrete of the Arquibancadas to the covered
//! ones before the pits.

use super::kit::{Kit, P3, Part, Spot, Tone, between, look, walked, ways};
use super::survey::Survey;
use crate::geo::{P2, add, dist, mul, right, sub, unit};

const TREAD_M: f64 = 0.8;
const BAY_M: f64 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Seat {
    Chairs(Tone),
    /// To sit on the concrete itself.
    Bare,
}

#[derive(Debug, Clone, Copy)]
struct Shape {
    depth: f64,
    /// Of the first row above the ground in front.
    first: f64,
    riser: f64,
    seat: Seat,
    /// Metres from the last row to the roof.
    roof: Option<f64>,
}

/// A stand behind a line walked with the track on the left.
struct Rows {
    front: Vec<P2>,
    out: Vec<P2>,
    /// Height of the foot of the front wall at each point.
    foot: Vec<f64>,
    /// Metres along the front.
    along: Vec<f64>,
}

impl Rows {
    fn new(kit: &Kit, front: &[P2]) -> Self {
        let front = walked(front, BAY_M);
        let out: Vec<P2> = ways(&front).into_iter().map(right).collect();
        let mut foot: Vec<f64> = front.iter().map(|p| kit.ground(*p)).collect();
        for _ in 0..6 {
            let old = foot.clone();
            for k in 1..old.len().saturating_sub(1) {
                foot[k] = (old[k - 1] + 2.0 * old[k] + old[k + 1]) / 4.0;
            }
        }
        let mut along = vec![0.0];
        for w in front.windows(2) {
            along.push(along[along.len() - 1] + dist(w[0], w[1]));
        }
        Self {
            front,
            out,
            foot,
            along,
        }
    }

    /// `v` metres back from the front and `w` above its foot.
    fn p(&self, k: usize, v: f64, w: f64) -> P3 {
        let q = add(self.front[k], mul(self.out[k], v));
        [q[0], self.foot[k] + w, q[1]]
    }
}

fn stand(kit: &mut Kit, front: &[P2], s: Shape) {
    let r = Rows::new(kit, front);
    let rows = (s.depth / TREAD_M).floor() as usize;
    let last = r.front.len() - 1;
    let top = s.first + rows as f64 * s.riser;
    let bare = look(Part::Steps, 0, Tone::Grey);
    let wall = look(Part::Concrete, 0, Tone::Beige);
    let (chairs, tone) = match s.seat {
        Seat::Chairs(tone) => (true, tone),
        Seat::Bare => (false, Tone::Grey),
    };
    let seats = look(Part::Seats, 0, tone);
    for k in 0..last {
        let (a, b) = (r.along[k], r.along[k + 1]);
        let middle = between(r.p(k, 0.0, 0.0), r.p(k + 1, 0.0, 0.0), 0.5);
        let strip = |kit: &mut Kit, low: [f64; 2], high: [f64; 2], v: [f64; 2], color| {
            let q = [
                r.p(k, low[0], low[1]),
                r.p(k + 1, low[0], low[1]),
                r.p(k + 1, high[0], high[1]),
                r.p(k, high[0], high[1]),
            ];
            let uv = [[a, v[0]], [b, v[0]], [b, v[1]], [a, v[1]]];
            // Seen from the track and from above.
            let behind = [
                middle[0] + r.out[k][0] * 90.0,
                middle[1] - 60.0,
                middle[2] + r.out[k][1] * 90.0,
            ];
            kit.face(&q, &uv, Some(behind), color);
        };
        kit.far = true;
        strip(kit, [0.0, -1.5], [0.0, s.first], [0.0, s.first], wall);
        kit.near = false;
        let slope = if chairs { seats } else { bare };
        strip(kit, [0.0, s.first], [s.depth, top], [0.0, s.depth], slope);
        kit.near = true;
        kit.far = false;
        for n in 0..rows {
            let (v, w) = (n as f64 * TREAD_M, s.first + n as f64 * s.riser);
            let m = n as f64 * TREAD_M;
            strip(kit, [v, w], [v + TREAD_M, w], [m, m + 0.4], bare);
            strip(
                kit,
                [v + TREAD_M, w],
                [v + TREAD_M, w + s.riser],
                [m + 0.4, m + TREAD_M],
                bare,
            );
            if chairs {
                strip(
                    kit,
                    [v + 0.16, w + 0.42],
                    [v + 0.62, w + 0.80],
                    [m + 0.2, m + 0.76],
                    seats,
                );
            }
        }
        // The back, down to the ground, and what holds the roof.
        kit.far = true;
        let back = look(Part::Sheet, 0, Tone::White);
        let foot = |kit: &Kit, j: usize| {
            let p = r.p(j, s.depth, 0.0);
            kit.ground([p[0], p[2]]) - 0.5
        };
        if chairs {
            let (ya, yb) = (foot(kit, k), foot(kit, k + 1));
            let (mut c, mut d) = (r.p(k, s.depth, 0.0), r.p(k + 1, s.depth, 0.0));
            (c[1], d[1]) = (ya, yb);
            let q = [
                c,
                d,
                r.p(k + 1, s.depth, top + 1.1),
                r.p(k, s.depth, top + 1.1),
            ];
            kit.panel(q, Some(middle), back, [a, 0.0]);
        }
        if let Some(up) = s.roof {
            roof(kit, &r, k, &s, top + up);
        }
        kit.far = false;
    }
    // Both ends.
    kit.far = true;
    for (k, inner) in [(0, 1), (last, last - 1)] {
        let mut low = r.p(k, s.depth, 0.0);
        low[1] = kit.ground([low[0], low[2]]) - 0.5;
        let points = [
            r.p(k, 0.0, -1.5),
            low,
            r.p(k, s.depth, top),
            r.p(k, 0.0, s.first),
        ];
        let uv = [[0.0, 0.0], [s.depth, 0.0], [s.depth, top], [0.0, s.first]];
        kit.face(&points, &uv, Some(r.p(inner, 0.0, 0.0)), wall);
    }
    kit.far = false;
    // A car only finds the front wall and the ends.
    for k in 0..last {
        kit.stop([
            r.p(k, 0.0, -1.0),
            r.p(k + 1, 0.0, -1.0),
            r.p(k + 1, 0.0, s.first + 1.0),
            r.p(k, 0.0, s.first + 1.0),
        ]);
    }
    for k in [0, last] {
        kit.stop([
            r.p(k, 0.0, -1.0),
            r.p(k, s.depth, -1.0),
            r.p(k, s.depth, 4.0),
            r.p(k, 0.0, 4.0),
        ]);
    }
}

/// A flat roof of steel sheet that rises towards the track, on lattice beams.
fn roof(kit: &mut Kit, r: &Rows, k: usize, s: &Shape, high: f64) {
    const THICK_M: f64 = 0.3;
    let (front, back) = (-1.5, s.depth + 1.0);
    let at = |v: f64| high + 1.6 * (1.0 - (v - front) / (back - front));
    let sheet = look(Part::Sheet, 0, Tone::White);
    let q = |up: f64| {
        [
            r.p(k, front, at(front) + up),
            r.p(k + 1, front, at(front) + up),
            r.p(k + 1, back, at(back) + up),
            r.p(k, back, at(back) + up),
        ]
    };
    let low = r.p(k, s.depth / 2.0, 0.0);
    let high_up = r.p(k, s.depth / 2.0, 90.0);
    kit.panel(q(THICK_M), Some(low), sheet, [r.along[k], 0.0]);
    kit.panel(q(0.0), Some(high_up), sheet, [r.along[k], 0.0]);
    let (a, b) = (q(0.0), q(THICK_M));
    let edge = look(Part::Steel, 0, Tone::White);
    kit.panel([a[0], a[1], b[1], b[0]], Some(low), edge, [0.0, 0.0]);
    kit.far = false;
    if k.is_multiple_of(2) {
        let tall = [0.0, -1.25, 0.0];
        let over = |v: f64| r.p(k, v, at(v));
        kit.truss(over(front), over(back), tall, Tone::White);
        let steel = look(Part::Steel, 0, Tone::White);
        for v in [s.depth * 0.45, s.depth - 0.3] {
            let foot = r.p(k, v, s.first + v / TREAD_M * s.riser);
            kit.tube(foot, r.p(k, v, at(v) - 0.9), 0.16, 6, steel);
        }
    }
    kit.far = true;
}

pub fn build(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let lap = track.length;
    let front = |from: f64, to: f64, lat: f64| -> Vec<P2> {
        let n = ((to - from) / BAY_M).ceil() as usize;
        (0..=n)
            .map(|k| {
                let s = from + (to - from) * k as f64 / n as f64;
                track.point(s, track.at(s).half + lat)
            })
            .collect()
    };
    // Bare concrete along the whole climb to the pits.
    let bare = Shape {
        depth: 9.6,
        first: 1.3,
        riser: 0.42,
        seat: Seat::Bare,
        roof: None,
    };
    for (from, to) in [(3706.0, 3930.0), (3936.0, 4090.0), (4096.0, 4224.0)] {
        stand(kit, &front(from, to, 5.6), bare);
    }
    let chairs = |tone: Tone, depth: f64, roof: Option<f64>| Shape {
        depth,
        first: 2.0,
        riser: 0.43,
        seat: Seat::Chairs(tone),
        roof,
    };
    // The covered ones, from the finish line to the end of the straight.
    stand(
        kit,
        &front(4231.0, lap + 36.0, 6.6),
        chairs(Tone::Navy, 15.2, Some(3.4)),
    );
    stand(
        kit,
        &front(lap + 58.0, lap + 115.0, 6.4),
        chairs(Tone::Yellow, 20.0, Some(3.4)),
    );
    let last = front(lap + 129.0, lap + 288.0, 9.0);
    stand(kit, &last, chairs(Tone::Navy, 20.0, Some(3.4)));
    // Around the outside of the S do Senna.
    let bend: Vec<P2> = [
        (311.0, 21.0),
        (324.0, 21.2),
        (336.0, 22.6),
        (344.0, 24.9),
        (353.0, 29.9),
        (359.0, 35.6),
        (366.0, 42.6),
        (370.0, 48.9),
        (373.0, 55.3),
        (376.0, 60.2),
        (380.0, 65.6),
    ]
    .iter()
    .map(|(s, lat)| track.point(*s, *lat))
    .collect();
    stand(kit, &bend, chairs(Tone::Navy, 16.8, None));
    // By the Reta Oposta, looking down on it.
    stand(
        kit,
        &front(1000.0, 1120.0, 34.0),
        chairs(Tone::Green, 12.0, None),
    );
    // Over the roof of the longest one, to be read from the sky.
    let n = last.len() - 1;
    let way = unit(sub(last[n], last[0]));
    let out = right(way);
    let roof_y = |kit: &Kit, p: P2| kit.ground(p);
    let start = add(add(last[0], mul(way, 12.0)), mul(out, 17.0));
    let (ya, yb) = (roof_y(kit, last[0]), roof_y(kit, last[n]));
    let slope = (yb - ya) / dist(last[0], last[n]);
    let rows = (20.0f64 / TREAD_M).floor();
    let y = ya + 2.0 + rows * 0.43 + 3.4 + 0.45;
    kit.far = true;
    kit.write_flat(
        "CIDADE DE SÃO PAULO",
        [start[0], y + slope * 12.0, start[1]],
        [way[0], slope, way[1]],
        [-out[0], 0.071, -out[1]],
        9.0,
        look(Part::Paint, 0, Tone::Charcoal),
    );
    kit.far = false;
}

/// Where a line of seats would be behind a point, for the marshals.
pub fn facing(track: &super::survey::Line, at: P2, y: f64) -> Spot {
    let ahead = track
        .beside(at)
        .map_or([0.0, -1.0], |b| track.at(b.s).ahead);
    Spot { at, y, ahead }
}
