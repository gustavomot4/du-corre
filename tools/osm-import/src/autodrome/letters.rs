//! Block letters made of convex pieces, for what is written on the run-off and
//! on the walls of the autodrome. One unit tall, `x` to the right and `y` up.

use crate::geo::P2;

const WIDE: f64 = 0.62;
const STEM: f64 = 0.17;
const GAP: f64 = 0.16;

/// Convex pieces that may overlap.
pub type Pieces = Vec<Vec<P2>>;

fn bar(x: [f64; 2], y: [f64; 2]) -> Vec<P2> {
    vec![[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]]
}

/// From the foot at `x0` to the top at `x1`, a stem wide.
fn slant(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<P2> {
    let t = STEM * 1.05;
    vec![[x0, y0], [x0 + t, y0], [x1 + t, y1], [x1, y1]]
}

fn letter(c: char) -> Pieces {
    let (w, t) = (WIDE, STEM);
    let (l, r) = ([0.0, t], [w - t, w]);
    let (low, mid, top) = ([0.0, t], [0.5 - t / 2.0, 0.5 + t / 2.0], [1.0 - t, 1.0]);
    let all = [0.0, w];
    let (down, up) = ([0.0, 0.5], [0.5, 1.0]);
    let full = [0.0, 1.0];
    match c {
        'A' => vec![bar(l, full), bar(r, full), bar(all, top), bar(all, mid)],
        'B' => vec![
            bar(l, full),
            bar(r, [t * 0.4, 0.46]),
            bar(r, [0.54, 1.0 - t * 0.4]),
            bar([0.0, w - t * 0.4], top),
            bar([0.0, w - t * 0.4], mid),
            bar([0.0, w - t * 0.4], low),
        ],
        'C' => vec![bar(l, full), bar(all, top), bar(all, low)],
        'D' => vec![
            bar(l, full),
            bar(r, [t * 0.7, 1.0 - t * 0.7]),
            bar([0.0, w - t * 0.6], top),
            bar([0.0, w - t * 0.6], low),
        ],
        'E' => vec![
            bar(l, full),
            bar(all, top),
            bar([0.0, w * 0.85], mid),
            bar(all, low),
        ],
        'F' => vec![bar(l, full), bar(all, top), bar([0.0, w * 0.85], mid)],
        'G' => vec![
            bar(l, full),
            bar(all, top),
            bar(all, low),
            bar(r, down),
            bar([w * 0.5, w], mid),
        ],
        'H' => vec![bar(l, full), bar(r, full), bar(all, mid)],
        'I' => vec![bar([(w - t) / 2.0, (w + t) / 2.0], full)],
        'J' => vec![bar(r, full), bar(all, low), bar(l, [0.0, 0.35])],
        'K' => vec![
            bar(l, full),
            slant(w - t, 0.0, t, 0.5),
            slant(t, 0.5, w - t, 1.0),
        ],
        'L' => vec![bar(l, full), bar(all, low)],
        'M' => vec![
            bar(l, full),
            bar(r, full),
            slant(w / 2.0 - t / 2.0, 0.45, 0.0, 1.0),
            slant(w / 2.0 - t / 2.0, 0.45, w - t, 1.0),
        ],
        'N' => vec![bar(l, full), bar(r, full), slant(w - t, 0.0, 0.0, 1.0)],
        'O' | '0' => vec![bar(l, full), bar(r, full), bar(all, top), bar(all, low)],
        'P' => vec![bar(l, full), bar(all, top), bar(all, mid), bar(r, up)],
        'Q' => vec![
            bar(l, full),
            bar(r, full),
            bar(all, top),
            bar(all, low),
            slant(w - t * 0.6, -0.1, w * 0.45, 0.3),
        ],
        'R' => vec![
            bar(l, full),
            bar(all, top),
            bar(all, mid),
            bar(r, up),
            slant(w - t, 0.0, w * 0.35, 0.5),
        ],
        'S' | '5' => vec![
            bar(all, top),
            bar(all, mid),
            bar(all, low),
            bar(l, up),
            bar(r, down),
        ],
        'T' => vec![bar([(w - t) / 2.0, (w + t) / 2.0], full), bar(all, top)],
        'U' => vec![bar(l, full), bar(r, full), bar(all, low)],
        'V' => vec![
            slant(w / 2.0 - t / 2.0, 0.0, 0.0, 1.0),
            slant(w / 2.0 - t / 2.0, 0.0, w - t, 1.0),
        ],
        'W' => vec![
            bar(l, full),
            bar(r, full),
            slant(0.0, 0.0, w / 2.0 - t / 2.0, 0.55),
            slant(w - t, 0.0, w / 2.0 - t / 2.0, 0.55),
        ],
        'X' => vec![slant(0.0, 0.0, w - t, 1.0), slant(w - t, 0.0, 0.0, 1.0)],
        'Y' => vec![
            bar([(w - t) / 2.0, (w + t) / 2.0], [0.0, 0.5]),
            slant(w / 2.0 - t / 2.0, 0.45, 0.0, 1.0),
            slant(w / 2.0 - t / 2.0, 0.45, w - t, 1.0),
        ],
        'Z' => vec![bar(all, top), bar(all, low), slant(0.0, 0.0, w - t, 1.0)],
        '1' => vec![
            bar([(w - t) / 2.0, (w + t) / 2.0], full),
            bar([w * 0.1, w / 2.0], [1.0 - t * 1.3, 1.0 - t * 0.3]),
        ],
        '2' => vec![
            bar(all, top),
            bar(all, mid),
            bar(all, low),
            bar(r, up),
            bar(l, down),
        ],
        '3' => vec![bar(all, top), bar(all, mid), bar(all, low), bar(r, full)],
        '4' => vec![bar(r, full), bar(all, mid), bar(l, up)],
        '6' => vec![
            bar(l, full),
            bar(all, top),
            bar(all, mid),
            bar(all, low),
            bar(r, down),
        ],
        '7' => vec![bar(all, top), bar(r, full)],
        '8' => vec![
            bar(l, full),
            bar(r, full),
            bar(all, top),
            bar(all, mid),
            bar(all, low),
        ],
        '9' => vec![
            bar(r, full),
            bar(all, top),
            bar(all, mid),
            bar(all, low),
            bar(l, up),
        ],
        '-' => vec![bar([w * 0.15, w * 0.85], mid)],
        '.' => vec![bar([(w - t) / 2.0, (w + t) / 2.0], low)],
        _ => Vec::new(),
    }
}

/// The mark over a letter, on top of it.
fn accent(c: char) -> Vec<P2> {
    let m = WIDE / 2.0;
    match c {
        'Ã' | 'Õ' => bar([m - 0.22, m + 0.22], [1.07, 1.17]),
        'Ç' => bar([m - 0.05, m + 0.08], [-0.16, 0.0]),
        _ => vec![
            [m - 0.06, 1.05],
            [m + 0.08, 1.05],
            [m + 0.2, 1.24],
            [m + 0.04, 1.24],
        ],
    }
}

fn plain(c: char) -> char {
    match c {
        'Á' | 'Ã' | 'Â' => 'A',
        'É' | 'Ê' => 'E',
        'Í' => 'I',
        'Ó' | 'Õ' | 'Ô' => 'O',
        'Ú' => 'U',
        'Ç' => 'C',
        c => c,
    }
}

/// Of a line of text, in letter heights.
pub fn width(text: &str) -> f64 {
    text.chars().count() as f64 * (WIDE + GAP) - GAP
}

/// A line of text that starts at x = 0 and stands on y = 0.
pub fn line(text: &str) -> Pieces {
    let mut out = Pieces::new();
    for (k, c) in text.chars().enumerate() {
        let mut pieces = letter(plain(c));
        if plain(c) != c {
            pieces.push(accent(c));
        }
        let x = k as f64 * (WIDE + GAP);
        for piece in pieces {
            out.push(piece.iter().map(|p| [p[0] + x, p[1]]).collect());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_as_wide_as_it_says_and_every_letter_has_ink() {
        let text = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789ÃÉÇ";
        let ink = line(text);
        let right = ink.iter().flatten().map(|p| p[0]).fold(0.0, f64::max);
        assert!((right - width(text)).abs() < 0.06, "{right}");
        for k in 0..text.chars().count() {
            let from = k as f64 * (WIDE + GAP);
            let inside = |p: &P2| p[0] >= from - 0.02 && p[0] <= from + WIDE + 0.06;
            assert!(
                ink.iter().any(|piece| piece.iter().all(inside)),
                "letter {k}"
            );
        }
    }
}
