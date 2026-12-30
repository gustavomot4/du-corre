//! What was measured of the autodrome, read from the text files in `data/`:
//! the centre line, the lane of the pits, what is painted and what stands
//! around it. `docs/interlagos.md` says where each number came from.

use crate::geo::{Buckets, P2, Rect, add, dist, dot, lerp, mul, right, sub, unit};

const TRACK: &str = include_str!("data/track.txt");
const PIT: &str = include_str!("data/pit.txt");
const PAINT: &str = include_str!("data/paint.txt");
const SITE: &str = include_str!("data/site.txt");
const DETAIL: &str = include_str!("data/detail.txt");

/// A point of a line followed by cars.
#[derive(Debug, Clone, Copy)]
pub struct Station {
    pub at: P2,
    /// Metres above y = 0; the pit lane takes it from the ground beside it.
    pub y: f64,
    pub half: f64,
    /// Slope across, downwards to the right.
    pub bank: f64,
    /// Where the racing cars go, to the right of the middle.
    pub racing: f64,
    /// Ahead, one metre long.
    pub ahead: P2,
    /// Metres from the start of the line.
    pub s: f64,
}

/// Where a point is, seen from a line.
#[derive(Debug, Clone, Copy)]
pub struct Beside {
    pub s: f64,
    /// To the right of the middle.
    pub lat: f64,
}

pub struct Line {
    pub stations: Vec<Station>,
    pub closed: bool,
    pub length: f64,
    near: Buckets,
}

/// Furthest from a line that `beside` still answers, m.
const REACH_M: f64 = 48.0;

impl Line {
    fn new(mut stations: Vec<Station>, closed: bool) -> Self {
        let n = stations.len();
        let mut s = 0.0;
        for k in 0..n {
            stations[k].s = s;
            let next = stations[(k + 1) % n].at;
            s += dist(stations[k].at, next);
            let before = if k == 0 && !closed {
                stations[0].at
            } else {
                stations[(k + n - 1) % n].at
            };
            let after = if k + 1 == n && !closed {
                stations[k].at
            } else {
                next
            };
            stations[k].ahead = unit(sub(after, before));
        }
        let length = if closed { s } else { stations[n - 1].s };
        let mut near = Buckets::default();
        for k in 0..if closed { n } else { n - 1 } {
            let ends = [stations[k].at, stations[(k + 1) % n].at];
            near.insert(k, &Rect::around(&ends));
        }
        Self {
            stations,
            closed,
            length,
            near,
        }
    }

    fn after(&self, k: usize) -> Station {
        self.stations[(k + 1) % self.stations.len()]
    }

    /// The nearest place of the line, up to `REACH_M` away.
    pub fn beside(&self, p: P2) -> Option<Beside> {
        for reach in [6.0, 16.0, REACH_M] {
            let mut best: Option<(f64, Beside)> = None;
            for k in self.near.near(p, reach) {
                let (a, b) = (self.stations[k], self.after(k));
                let (t, d) = crate::geo::project(p, a.at, b.at);
                if d > reach || best.is_some_and(|(least, _)| least <= d) {
                    continue;
                }
                // The way turns along the segment, so that `lat` has no steps.
                let foot = lerp(a.at, b.at, t);
                let side = dot(sub(p, foot), right(unit(lerp(a.ahead, b.ahead, t))));
                let lat = if side < 0.0 { -d } else { d };
                let s = a.s + t * dist(a.at, b.at);
                best = Some((d, Beside { s, lat }));
            }
            if let Some((_, found)) = best {
                return Some(found);
            }
        }
        None
    }

    /// Everything about the line at a distance along it.
    pub fn at(&self, s: f64) -> Station {
        let s = if self.closed {
            s.rem_euclid(self.length)
        } else {
            s.clamp(0.0, self.length)
        };
        let k = self
            .stations
            .partition_point(|p| p.s <= s)
            .clamp(1, self.stations.len())
            - 1;
        let (a, b) = (self.stations[k], self.after(k));
        if !self.closed && k + 1 == self.stations.len() {
            return a;
        }
        let t = ((s - a.s) / dist(a.at, b.at)).clamp(0.0, 1.0);
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Station {
            at: lerp(a.at, b.at, t),
            y: mix(a.y, b.y),
            half: mix(a.half, b.half),
            bank: mix(a.bank, b.bank),
            racing: mix(a.racing, b.racing),
            ahead: unit(lerp(a.ahead, b.ahead, t)),
            s,
        }
    }

    /// A point beside the line.
    pub fn point(&self, s: f64, lat: f64) -> P2 {
        let p = self.at(s);
        add(p.at, mul(right(p.ahead), lat))
    }

    /// The outline of a band beside the line, between two distances from it that
    /// may change along it. Cut in pieces, so that no ring crosses itself.
    pub fn band(
        &self,
        from: f64,
        to: f64,
        step: f64,
        edges: impl Fn(Station) -> [f64; 2],
    ) -> Vec<Vec<P2>> {
        let count = ((to - from) / step).ceil().max(1.0) as usize;
        let rim: Vec<[P2; 2]> = (0..=count)
            .map(|k| {
                let p = self.at(from + (to - from) * k as f64 / count as f64);
                edges(p).map(|lat| add(p.at, mul(right(p.ahead), lat)))
            })
            .collect();
        rim.windows(2)
            .map(|w| vec![w[0][0], w[0][1], w[1][1], w[1][0]])
            .collect()
    }
}

/// `-1` on the left of who drives and `1` on the right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Painted {
    pub side: f64,
    pub from: f64,
    pub to: f64,
    /// From the edge of the track.
    pub inner: f64,
    pub outer: f64,
}

#[derive(Debug, Default)]
pub struct Paint {
    /// White blocks on dark green, with teeth on the outside.
    pub kerbs: Vec<Painted>,
    /// The narrow yellow ones.
    pub strips: Vec<Painted>,
    /// The yellow hump at the second leg of the S do Senna.
    pub sausages: Vec<Painted>,
    pub blue: Vec<Painted>,
    pub pale: Vec<Painted>,
    /// White lines across the road, by distance.
    pub across: Vec<f64>,
    pub start: f64,
    pub finish: f64,
}

#[derive(Debug, Clone)]
pub struct Drawn {
    pub kind: &'static str,
    /// The number of a marshal post.
    pub name: &'static str,
    pub points: Vec<P2>,
}

pub struct Survey {
    pub track: Line,
    pub pit: Line,
    pub paint: Paint,
    pub drawn: Vec<Drawn>,
}

fn rows(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

fn numbers(row: &str) -> Vec<f64> {
    row.split_whitespace()
        .filter_map(|v| v.parse().ok())
        .collect()
}

fn station(v: &[f64]) -> Station {
    let get = |k: usize| v.get(k).copied().unwrap_or(0.0);
    Station {
        at: [get(0), get(1)],
        y: get(2),
        half: get(3),
        bank: get(4) / 100.0,
        racing: get(5),
        ahead: [0.0, 0.0],
        s: 0.0,
    }
}

fn paint() -> Paint {
    let mut out = Paint::default();
    for row in rows(PAINT) {
        let v = numbers(row);
        let mut words = row.split_whitespace();
        let (kind, side) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
        let get = |k: usize| v.get(k).copied().unwrap_or(0.0);
        let mark = Painted {
            side: if side == "left" { -1.0 } else { 1.0 },
            from: get(0),
            to: get(1),
            inner: get(2),
            outer: get(3),
        };
        match kind {
            "kerb" => out.kerbs.push(mark),
            "strip" => out.strips.push(mark),
            "sausage" => out.sausages.push(mark),
            "blue" => out.blue.push(mark),
            "pale" => out.pale.push(mark),
            "across" => out.across.push(mark.from),
            "start" => out.start = mark.from,
            "finish" => out.finish = mark.from,
            _ => {}
        }
    }
    out
}

impl Survey {
    pub fn shipped() -> Self {
        let track = rows(TRACK).map(|r| station(&numbers(r))).collect();
        let pit = rows(PIT)
            .map(|r| {
                let v = numbers(r);
                station(&[v[0], v[1], 0.0, v[2]])
            })
            .collect();
        let drawn = rows(SITE)
            .chain(rows(DETAIL))
            .filter_map(|row| {
                let (head, points) = row.split_once('|')?;
                let mut words = head.split_whitespace();
                Some(Drawn {
                    kind: words.next()?,
                    name: words.next().unwrap_or(""),
                    points: points
                        .split_whitespace()
                        .filter_map(|p| {
                            let (x, z) = p.split_once(',')?;
                            Some([x.parse().ok()?, z.parse().ok()?])
                        })
                        .collect(),
                })
            })
            .collect();
        Self {
            track: Line::new(track, true),
            pit: Line::new(pit, false),
            paint: paint(),
            drawn,
        }
    }

    /// Whether a road inside passes nearer than this to a place.
    pub fn by_a_road(&self, p: P2, room: f64) -> bool {
        self.of("road").any(|d| {
            d.points
                .windows(2)
                .any(|w| crate::geo::project(p, w[0], w[1]).1 < room)
        })
    }

    pub fn of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Drawn> + 'a {
        self.drawn.iter().filter(move |d| d.kind == kind)
    }
}
