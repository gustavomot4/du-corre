//! What is painted flat on the asphalt to be read from behind a wheel: the word
//! PARE, ÔNIBUS and the arrows of the lanes. Long along the road and narrow across it,
//! as they look right from a low and slanted view.
//!
//! Everything is in metres: x to the right of who reads it and y ahead.

use crate::geo::{P2, add, mul, right};

/// One letter.
const LONG_M: f64 = 1.60;
const WIDE_M: f64 = 0.42;
const STROKE_M: f64 = 0.13;
const GAP_M: f64 = 0.14;
pub const ARROW_M: f64 = 5.0;
/// To the tips of an arrow that turns, from its shaft.
const REACH_M: f64 = 0.75;

/// Convex pieces that may overlap each other.
pub type Strokes = Vec<Vec<P2>>;

/// Across a letter 0 to 1 and along it 0 to 1, from the foot to the top. Bars
/// lie across, stems along; the thickness is added to the inside.
fn letter(c: char) -> Option<Strokes> {
    let (w, h, t) = (WIDE_M, LONG_M, STROKE_M);
    // Seen flat from a car the bars look thinner than the stems.
    let bar = t * 1.7;
    let area =
        |x: [f64; 2], y: [f64; 2]| vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
    let left = area([0.0, t], [0.0, h]);
    let top = area([0.0, w], [h - bar, h]);
    let foot = area([0.0, w], [0.0, bar]);
    let middle = area([0.0, w], [h * 0.46, h * 0.46 + bar]);
    let bowl = area([w - t, w], [h * 0.46, h]);
    Some(match c {
        'P' => vec![left, top, middle, bowl],
        'A' => vec![left, top, middle, area([w - t, w], [0.0, h])],
        'R' => {
            let leg = vec![
                [w - t * 1.1, 0.0],
                [w + t * 0.1, 0.0],
                [w * 0.45 + t * 1.2, h * 0.5],
                [w * 0.45, h * 0.5],
            ];
            vec![left, top, middle, bowl, leg]
        }
        'E' => vec![
            left,
            top,
            area([0.0, w * 0.85], [h * 0.46, h * 0.46 + bar]),
            foot,
        ],
        'O' | 'Ô' | 'U' => {
            let mut out = vec![left, area([w - t, w], [0.0, h]), foot];
            if c != 'U' {
                out.push(top);
            }
            if c == 'Ô' {
                // The hat, half a stem above.
                let (low, high) = (h + bar * 0.6, h + bar * 1.9);
                for side in [0.0, w] {
                    out.push(vec![
                        [side, low],
                        [w / 2.0, high - bar * 0.7],
                        [w / 2.0, high],
                        [side, low + bar * 0.7],
                    ]);
                }
            }
            out
        }
        'N' => {
            let slant = vec![[w - t, 0.0], [w, 0.0], [t, h], [0.0, h]];
            vec![left, area([w - t, w], [0.0, h]), slant]
        }
        'I' => vec![area([(w - t) / 2.0, (w + t) / 2.0], [0.0, h])],
        'B' => {
            let belly = |y: [f64; 2]| area([w - t, w], y);
            // The waist is what tells it from an 8.
            let bellies = [
                belly([bar * 0.5, h * 0.46]),
                belly([h * 0.54, h - bar * 0.5]),
            ];
            let mut out = vec![left, area([0.0, w - t * 0.5], [h - bar, h]), foot, middle];
            out.extend(bellies);
            out
        }
        'S' => vec![
            top,
            middle,
            foot,
            area([0.0, t], [h * 0.46, h]),
            area([w - t, w], [0.0, h * 0.46 + bar]),
        ],
        _ => return None,
    })
}

/// Of a word as wide as it is long to read, m.
pub fn width(word: &str) -> f64 {
    let n = word.chars().count() as f64;
    n * WIDE_M + (n - 1.0) * GAP_M
}

/// A word with its middle at x = 0 and its feet at y = 0, no wider than `room`.
pub fn word(text: &str, room: f64) -> Strokes {
    let scale = (room / width(text)).min(1.0);
    let mut x = -width(text) / 2.0;
    let mut out = Strokes::new();
    for c in text.chars() {
        for mut stroke in letter(c).unwrap_or_default() {
            for p in &mut stroke {
                *p = [(p[0] + x) * scale, p[1]];
            }
            out.push(stroke);
        }
        x += WIDE_M + GAP_M;
    }
    out
}

/// Which ways a lane may be left by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ways {
    pub left: bool,
    pub ahead: bool,
    pub right: bool,
}

impl Ways {
    /// One lane of a `turn:lanes` tag. Merging says nothing about the junction.
    pub fn parse(lane: &str) -> Self {
        let mut out = Self::default();
        for way in lane.split(';') {
            match way.trim() {
                "through" => out.ahead = true,
                "left" | "slight_left" | "sharp_left" => out.left = true,
                "right" | "slight_right" | "sharp_right" => out.right = true,
                _ => {}
            }
        }
        out
    }

    pub fn any(self) -> bool {
        self.left || self.ahead || self.right
    }
}

/// An arrow with its shaft at x = 0 and its foot at y = 0.
pub fn arrow(ways: Ways) -> Strokes {
    const SHAFT_M: f64 = 0.09;
    let mut out = Strokes::new();
    let turns = ways.left || ways.right;
    // The branches leave the shaft half way when it also goes on.
    let bend = if ways.ahead { 1.9 } else { 3.2 };
    let top = if ways.ahead { ARROW_M - 1.7 } else { bend };
    out.push(vec![
        [-SHAFT_M, 0.0],
        [SHAFT_M, 0.0],
        [SHAFT_M, top],
        [-SHAFT_M, top],
    ]);
    if ways.ahead {
        out.push(vec![
            [-0.38, ARROW_M - 1.75],
            [0.38, ARROW_M - 1.75],
            [0.0, ARROW_M],
        ]);
    }
    for (side, wanted) in [(-1.0, ways.left), (1.0, ways.right)] {
        if !(turns && wanted) {
            continue;
        }
        let at = |x: f64, y: f64| [side * x, bend + y];
        out.push(vec![
            at(-SHAFT_M, -0.2),
            at(SHAFT_M, -0.55),
            at(0.42, 0.45),
            at(0.42, 0.95),
        ]);
        out.push(vec![at(0.36, -0.15), at(REACH_M, 0.75), at(0.36, 1.6)]);
    }
    out
}

/// From the reader's metres to the map: `at` is where 0, 0 goes.
pub fn lay(strokes: &Strokes, at: P2, travel: P2) -> impl Iterator<Item = Vec<P2>> + '_ {
    let place = move |p: &P2| add(at, add(mul(right(travel), p[0]), mul(travel, p[1])));
    strokes.iter().map(move |s| s.iter().map(place).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::inside;

    fn painted(strokes: &Strokes, p: P2) -> bool {
        strokes.iter().any(|s| inside(p, std::slice::from_ref(s)))
    }

    #[test]
    fn stop_reads_from_left_to_right_and_from_the_feet_up() {
        let word = word("PARE", 3.0);
        let start = -width("PARE") / 2.0;
        // In the box of letter `n`, as shares of its width and length.
        let ink = |n: f64, x: f64, y: f64| {
            let left = start + n * (WIDE_M + GAP_M);
            painted(&word, [left + x * WIDE_M, y * LONG_M])
        };
        // P: closed above, open below on the right. E: open on the right.
        assert!(ink(0.0, 0.9, 0.7) && !ink(0.0, 0.9, 0.2) && ink(0.0, 0.1, 0.2));
        assert!(ink(3.0, 0.1, 0.3) && !ink(3.0, 0.9, 0.3) && ink(3.0, 0.9, 0.03));
        // A has both legs and no foot between them, R one that leans.
        assert!(ink(1.0, 0.1, 0.1) && ink(1.0, 0.9, 0.1) && !ink(1.0, 0.5, 0.1));
        assert!(ink(2.0, 0.95, 0.02) && !ink(2.0, 0.95, 0.3));
    }

    #[test]
    fn a_word_shrinks_to_its_lane_but_keeps_its_length() {
        let small = word("PARE", 1.5);
        let points = || small.iter().flatten();
        assert!(points().all(|p| p[0].abs() < 0.78), "{small:?}");
        assert!(points().any(|p| (p[1] - LONG_M).abs() < 1e-9));
    }

    #[test]
    fn arrows_point_where_the_lane_goes() {
        let left = arrow(Ways::parse("left"));
        assert!(left.iter().flatten().any(|p| p[0] < -0.7));
        assert!(left.iter().flatten().all(|p| p[0] < 0.2 && p[1] < ARROW_M));
        let both = arrow(Ways::parse("through;slight_right"));
        assert!(
            both.iter()
                .flatten()
                .any(|p| p[1] == ARROW_M && p[0] == 0.0)
        );
        assert!(both.iter().flatten().any(|p| p[0] > 0.7));
        assert!(both.iter().flatten().all(|p| p[0] > -0.4));
        assert!(!Ways::parse("merge_to_left").any() && !Ways::parse("").any());
    }

    #[test]
    fn laid_on_a_street_it_reads_from_behind() {
        // Driving west, the right hand is north.
        let laid: Vec<_> = lay(&vec![vec![[1.0, 2.0]]], [10.0, 10.0], [-1.0, 0.0]).collect();
        assert_eq!(laid, [vec![[8.0, 9.0]]]);
    }
}
