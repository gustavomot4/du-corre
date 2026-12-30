//! The grandstands of Niemeyer: bare concrete on curved ribs, with a white arch
//! at each end.

use super::shapes::{Side, Site};
use crate::autodrome::kit::{Part, Tone, look};
use crate::geo::{P2, lerp};

const TREAD_M: f64 = 0.8;
const RISER_M: f64 = 0.42;
/// From one rib to the next, about.
const BAY_M: f64 = 6.5;
/// Rows are cut here, so that each piece stays in its block.
const PIECE_M: f64 = 26.0;
const PARAPET_M: f64 = 1.1;

/// The stands of one tier, straight along the runway.
#[derive(Debug, Clone, Copy)]
pub struct Tier {
    pub u: P2,
    pub side: Side,
    /// Metres from the middle of the runway to the first row.
    pub front: f64,
    pub depth: f64,
    /// Of the first row.
    pub first: f64,
    pub riser: f64,
    /// White chairs, instead of the concrete itself.
    pub chairs: bool,
}

impl Tier {
    pub fn rows(&self) -> usize {
        (self.depth / TREAD_M).round() as usize
    }

    pub fn top(&self) -> f64 {
        self.first + self.rows() as f64 * self.riser
    }

    /// Height of the steps so far behind the first row.
    pub fn height(&self, back: f64) -> f64 {
        self.first + back / TREAD_M * self.riser
    }

    /// The rows themselves, without what holds them.
    pub fn seat(&self, site: &mut Site) {
        let count = ((self.u[1] - self.u[0]) / PIECE_M).ceil().max(1.0);
        let bare = look(Part::Steps, 1, Tone::Grey);
        let seats = look(Part::Seats, 1, Tone::White);
        for k in 0..count as usize {
            let u =
                [k, k + 1].map(|k| lerp([self.u[0], 0.0], [self.u[1], 0.0], k as f64 / count)[0]);
            let strip = |site: &mut Site, low: P2, high: P2, m: P2, color| {
                let at = |u: f64, p: P2| site.p([u, self.side * (self.front + p[0]), p[1]]);
                let q = [at(u[0], low), at(u[1], low), at(u[1], high), at(u[0], high)];
                let uv = [[u[0], m[0]], [u[1], m[0]], [u[1], m[1]], [u[0], m[1]]];
                let below = site.p([u[0], self.side * (self.front + 90.0), -60.0]);
                site.kit.face(&q, &uv, Some(below), color);
            };
            site.kit.far = true;
            site.kit.near = false;
            let slope = if self.chairs { seats } else { bare };
            strip(
                site,
                [0.0, self.first],
                [self.depth, self.top()],
                [0.0, self.depth],
                slope,
            );
            site.kit.near = true;
            site.kit.far = false;
            for n in 0..self.rows() {
                let (v, w) = (n as f64 * TREAD_M, self.first + n as f64 * self.riser);
                strip(site, [v, w], [v + TREAD_M, w], [v, v + 0.4], bare);
                let up = [v + TREAD_M, w + self.riser];
                strip(site, [v + TREAD_M, w], up, [v + 0.4, v + TREAD_M], bare);
                if self.chairs {
                    let low = [v + 0.16, w + 0.42];
                    strip(site, low, [v + 0.62, w + 0.80], [v + 0.2, v + 0.76], seats);
                }
            }
        }
    }

    /// The dark side of the steps, seen from behind and from below.
    pub fn soffit(&self, site: &mut Site, from: f64) {
        let dark = look(Part::Concrete, 1, Tone::Grey);
        let at = |u: f64, back: f64| [u, self.side * (self.front + back), self.height(back) - 0.55];
        let q = [
            at(self.u[0], from),
            at(self.u[1], from),
            at(self.u[1], self.depth),
            at(self.u[0], self.depth),
        ];
        let above = [self.u[0], self.side * self.front, 90.0];
        site.panel(q, above, dark, [0.0, 0.0]);
    }

    /// The band of concrete behind the last row, pale and streaked.
    pub fn parapet(&self, site: &mut Site) {
        let back = self.front + self.depth;
        let v = [self.side * back, self.side * (back + 0.22)];
        let v = [v[0].min(v[1]), v[0].max(v[1])];
        let w = [self.top() - 0.75, self.top() + PARAPET_M];
        site.block(self.u, v, w, look(Part::Concrete, 0, Tone::Beige));
    }
}

/// A sector of the ones along the runway, with everything below its rows.
fn sector(site: &mut Site, u: P2, side: Side, front: f64, depth: f64) {
    let tier = Tier {
        u,
        side,
        front,
        depth,
        first: 2.5,
        riser: RISER_M,
        chairs: false,
    };
    tier.seat(site);
    let top = tier.top();
    let beige = look(Part::Concrete, 0, Tone::Beige);
    let grey = look(Part::Concrete, 0, Tone::Grey);
    let white = look(Part::Paint, 0, Tone::White);
    let v = |back: f64| side * (front + back);
    let inside = [(u[0] + u[1]) / 2.0, v(depth / 2.0), 1.0];
    site.kit.far = true;
    let wall = [
        [u[0], v(0.0), 0.0],
        [u[1], v(0.0), 0.0],
        [u[1], v(0.0), 2.5],
        [u[0], v(0.0), 2.5],
    ];
    site.panel(wall, inside, beige, [0.0, 0.0]);
    tier.soffit(site, 0.0);
    tier.parapet(site);
    // What is below the rows: bars, stores and toilets behind a wall.
    let room = depth - 4.6;
    let high = tier.height(room) - 0.6;
    let back = [
        [u[0] + 1.0, v(room), 0.0],
        [u[1] - 1.0, v(room), 0.0],
        [u[1] - 1.0, v(room), high],
        [u[0] + 1.0, v(room), high],
    ];
    site.panel(back, inside, beige, [0.0, 0.0]);
    site.kit.far = false;
    let bays = ((u[1] - u[0]) / BAY_M).round();
    let step = (u[1] - u[0]) / bays;
    let sof = |b: f64| tier.height(b) - 0.5;
    let d = depth;
    let inner: [P2; 5] = [
        [d - 3.9, 0.0],
        [d - 3.9, 2.4],
        [d - 3.9, sof(d - 3.9)],
        [d - 2.7, sof(d - 2.7)],
        [d - 0.7, sof(d - 0.7)],
    ];
    let outer: [P2; 5] = [
        [d - 3.0, 0.0],
        [d - 3.0, 2.4],
        [d - 2.75, 3.7],
        [d - 1.9, 5.0],
        [d + 0.1, top - 0.6],
    ];
    let lines = |l: &[P2]| -> Vec<P2> { l.iter().map(|p| [v(p[0]), p[1]]).collect() };
    let (inner, outer) = (lines(&inner), lines(&outer));
    for k in 1..bays as usize {
        let at = u[0] + step * k as f64;
        site.rib([at - 0.22, at + 0.22], &inner, &outer, grey);
        if k % 3 == 1 {
            let door = [at + 1.6, at + 4.4];
            let v = [v(room), v(room + 0.06)];
            let v = [v[0].min(v[1]), v[0].max(v[1])];
            let tone = [Tone::Green, Tone::Navy, Tone::Silver][k / 3 % 3];
            site.block(door, v, [0.05, 2.35], look(Part::Shutter, 0, tone));
        }
    }
    site.kit.far = true;
    arch(site, &tier, white);
    site.kit.far = false;
    site.stop([u[0], v(0.0)], [u[1], v(0.0)], 5.0);
    site.stop([u[0], v(room)], [u[1], v(room)], 5.0);
    for end in u {
        site.stop([end, v(0.0)], [end, v(depth - 2.6)], 5.0);
    }
    for k in 1..bays as usize {
        let at = u[0] + step * k as f64;
        site.stop([at, v(room)], [at, v(depth - 3.0)], 4.0);
    }
}

/// The white frame of each end, open below: a leg by the runway, and an arch
/// that goes up with the rows and comes down behind them.
fn arch(site: &mut Site, tier: &Tier, white: [u8; 4]) {
    let d = tier.depth;
    let over = |b: f64| tier.height(b) + 0.75;
    let v = |l: &[P2]| -> Vec<P2> {
        l.iter()
            .map(|p| [tier.side * (tier.front + p[0]), p[1]])
            .collect()
    };
    let outer = v(&[
        [-0.15, 0.0],
        [-0.15, over(0.0)],
        [d * 0.35, over(d * 0.35)],
        [d * 0.7, over(d * 0.7)],
        [d + 0.25, tier.top() + PARAPET_M + 0.1],
        [d + 0.25, tier.top() - 0.9],
    ]);
    let inner = v(&[
        [1.5, 0.0],
        [1.7, tier.first * 0.72],
        [d * 0.36, over(d * 0.36) - 2.0],
        [d * 0.6, over(d * 0.6) - 2.3],
        [d * 0.84, over(d * 0.84) - 2.4],
        [d - 0.5, tier.top() - 1.3],
    ]);
    let leg_in = v(&[
        [d - 4.2, 0.0],
        [d - 4.2, 2.6],
        [d - 3.4, 4.2],
        [d - 2.2, over(d - 2.2) - 1.6],
    ]);
    let leg_out = v(&[
        [d - 2.9, 0.0],
        [d - 2.9, 2.6],
        [d - 2.2, 4.0],
        [d + 0.1, tier.top() - 0.9],
    ]);
    for (end, out) in [(tier.u[0], -1.0), (tier.u[1], 1.0)] {
        let u = [end, end + out * 0.35];
        let u = [u[0].min(u[1]), u[0].max(u[1])];
        site.rib(u, &inner, &outer, white);
        site.rib(u, &leg_in, &leg_out, white);
    }
}

/// The one that bends away from the runway, around the place where the drums
/// wait for their school to go by.
fn bend(site: &mut Site) {
    const FRONT: [P2; 9] = [
        [316.6, -26.6],
        [329.6, -26.6],
        [338.0, -31.4],
        [346.6, -34.3],
        [358.1, -35.7],
        [370.1, -34.2],
        [381.2, -30.2],
        [387.2, -26.6],
        [402.6, -26.5],
    ];
    const BACK: f64 = -52.2;
    const ROWS: usize = 22;
    let grey = look(Part::Steps, 1, Tone::Grey);
    let beige = look(Part::Concrete, 0, Tone::Beige);
    let first = 2.4;
    let top = first + ROWS as f64 * 0.38;
    let row = |k: usize, t: f64| lerp(FRONT[k], [FRONT[k][0], BACK], t);
    for k in 0..FRONT.len() - 1 {
        let strip = |site: &mut Site, a: (f64, f64), b: (f64, f64)| {
            let at = |k: usize, (t, w): (f64, f64)| {
                let p = row(k, t);
                [p[0], p[1], w]
            };
            let q = [at(k, a), at(k + 1, a), at(k + 1, b), at(k, b)].map(|p| site.p(p));
            // Up the risers as well, or the grain has no direction to lean in.
            let m = |(t, w): (f64, f64)| 24.0 * t + w;
            let (x, y) = (FRONT[k][0], FRONT[k + 1][0]);
            let uv = [[x, m(a)], [y, m(a)], [y, m(b)], [x, m(b)]];
            let below = site.p([x, -140.0, -60.0]);
            site.kit.face(&q, &uv, Some(below), grey);
        };
        site.kit.near = false;
        site.kit.far = true;
        strip(site, (0.0, first), (1.0, top));
        site.kit.near = true;
        site.kit.far = false;
        for n in 0..ROWS {
            let (a, b) = (n as f64 / ROWS as f64, (n + 1) as f64 / ROWS as f64);
            let w = first + n as f64 * 0.38;
            strip(site, (a, w), (b, w));
            strip(site, (b, w), (b, w + 0.38));
        }
        site.kit.far = true;
        let (a, b) = (FRONT[k], FRONT[k + 1]);
        let wall = [
            [a[0], a[1], 0.0],
            [b[0], b[1], 0.0],
            [b[0], b[1], first],
            [a[0], a[1], first],
        ];
        site.panel(wall, [360.0, -45.0, 1.0], beige, [a[0], 0.0]);
        site.stop(a, b, 5.0);
        site.kit.far = false;
    }
    site.kit.far = true;
    let ends = [FRONT[0], FRONT[FRONT.len() - 1]];
    for end in ends {
        let q = [
            [end[0], end[1], 0.0],
            [end[0], BACK, 0.0],
            [end[0], BACK, top],
            [end[0], end[1], first],
        ];
        site.panel(
            q,
            [360.0, -40.0, 1.0],
            look(Part::Paint, 0, Tone::White),
            [0.0, 0.0],
        );
        site.stop(end, [end[0], BACK], 5.0);
    }
    let u = [ends[0][0], ends[1][0]];
    site.block(u, [BACK - 0.25, BACK], [0.0, top + PARAPET_M], beige);
    site.stop([u[0], BACK], [u[1], BACK], 5.0);
    site.kit.far = false;
    let bays = 13;
    for k in 0..=bays {
        let at = u[0] + (u[1] - u[0]) * f64::from(k) / f64::from(bays);
        let inner: [P2; 4] = [
            [BACK - 0.2, 0.0],
            [BACK - 0.2, 4.0],
            [BACK - 0.2, 7.6],
            [BACK - 0.2, top],
        ];
        let outer: [P2; 4] = [
            [BACK - 0.7, 0.0],
            [BACK - 0.8, 4.0],
            [BACK - 1.2, 7.6],
            [BACK - 2.0, top],
        ];
        let grey = look(Part::Concrete, 0, Tone::Grey);
        site.rib([at - 0.22, at + 0.22], &inner, &outer, grey);
    }
}

pub const SECTORS: [P2; 4] = [[0.1, 77.8], [99.1, 165.0], [176.8, 254.9], [441.8, 519.7]];

pub fn build(site: &mut Site) {
    for u in SECTORS {
        sector(site, u, 1.0, 14.3, 9.9);
        sector(site, u, -1.0, 14.2, 12.6);
    }
    bend(site);
}
