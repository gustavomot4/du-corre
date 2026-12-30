//! The tall ones round the Copan, on the Avenida Ipiranga: the round hotel of 1971
//! on its triangular foot, and the white slab of upright blades on a rounded one.
//! Outlines and heights of the map; how many lobes, blades and floors, from
//! photographs that were only looked at (docs/mapa.md). Their glass and concrete
//! are in `tower_looks.gdshaderinc`: change both together.

use std::f64::consts::TAU;

use dc_world::Surface;

use super::walls::{Lace, Place};
use super::{Model, P3};
use crate::buildings::Body;
use crate::geo::{P2, add, dist, dot, mul, sub, unit};
use crate::mesh::quad;

/// `detail` of `Trim::Ashlar`, from where `tower_looks.gdshaderinc` begins.
pub(super) const GLASS: u8 = 28;
const LOUVRES: u8 = 29;
pub(super) const CREAM: u8 = 30;
pub(super) const WHITE: u8 = 31;
pub(super) const CONCRETE: u8 = 32;
pub(super) const DARK: u8 = 33;
/// Of the Edifício Itália: bays between ribs, and squares cast in relief.
pub(super) const RIBBED_BAYS: u8 = 34;
pub(super) const SQUARES: u8 = 35;

/// The middle of the round hotel, and its walls: twenty lobes, 32 m across.
const HOTEL: P2 = [1053.2, -1675.4];
const LOBES: usize = 20;
const HOTEL_R: f64 = 16.05;
/// Half the angle a lobe takes; the rest is its column of windows.
const LOBE_HALF: f64 = 0.0925;
const WINDOW_R: f64 = 15.55;
const HOTEL_FOOT: f64 = 32.4;
const HOTEL_WINDOWS: f64 = 103.2;
const HOTEL_TOP: f64 = 110.4;

/// Where the band of blades of its foot begins.
const BAND: f64 = 12.6;
/// How far the ground floors stand back.
const BACK: f64 = 1.6;

/// Floors of the slab.
const SLAB_COPING: f64 = 1.3;

impl Model<'_> {
    /// Glass or louvres whose UV goes on from `from`, and up from the foot of it.
    pub(super) fn glazed(&mut self, p: Place, u: P2, y: P2, out: f64, from: f64) {
        let color = self.stone();
        let v = [(u[0], y[0]), (u[1], y[0]), (u[1], y[1]), (u[0], y[1])].map(|(a, h)| {
            let uv = [from + a - u[0], h - y[0]];
            self.vertex(p.at(a, h, out), p.out(), uv, color)
        });
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
    }

    /// The outline of the map in this frame, the way `Place` goes round it.
    pub(super) fn rim(&self, body: &Body) -> Vec<P2> {
        let mut ring: Vec<P2> = body.rings[0].iter().map(|p| self.local(*p)).collect();
        if dist(ring[0], ring[ring.len() - 1]) < 0.01 {
            ring.pop();
        }
        let twice: f64 = (0..ring.len())
            .map(|k| {
                let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum();
        if twice < 0.0 {
            ring.reverse();
        }
        if !self.near {
            // Round corners lose some of their points.
            let mut kept: Vec<P2> = Vec::new();
            for q in ring {
                if kept.last().is_none_or(|l| dist(*l, q) > 8.0) {
                    kept.push(q);
                }
            }
            return kept;
        }
        ring
    }

    /// Ledges all round an outline, their edges joined at the corners.
    pub(super) fn hoops(&mut self, ring: &[P2], rows: &[(P2, f64)]) {
        let n = ring.len();
        let ways: Vec<P2> = (0..n)
            .map(|k| Place::between(ring[k], ring[(k + 1) % n]).0.n)
            .collect();
        for (y, out) in rows {
            if !self.near && y[1] - y[0] < 0.85 {
                continue;
            }
            let grown: Vec<P2> = (0..n)
                .map(|k| {
                    let (a, b) = (ways[(k + n - 1) % n], ways[k]);
                    let both = add(a, b);
                    add(ring[k], mul(both, out / (1.0 + dot(a, b)).max(0.5)))
                })
                .collect();
            let color = self.stone();
            for k in 0..n {
                let l = (k + 1) % n;
                let (p, long) = Place::between(grown[k], grown[l]);
                self.sheet(p, [0.0, long], *y, 0.0);
                if !self.near {
                    continue;
                }
                for (h, up) in [(y[0], -1.0), (y[1], 1.0)] {
                    let lid = [grown[k], grown[l], ring[l], ring[k]];
                    self.shell(&lid.map(|q| [q[0], h, q[1]]), [0.0, up, 0.0], color);
                }
            }
        }
    }

    /// The hotel: twenty upright lobes of cream concrete with a column of windows
    /// between each two, on columns over the terrace of its foot.
    pub(super) fn round_hotel(&mut self, body: &Body) {
        self.over_the_roof(body, HOTEL);
        let on = |a: f64, r: f64| [r * a.cos(), r * a.sin()];
        let step = TAU / LOBES as f64;
        for k in 0..LOBES {
            let a = step * k as f64;
            // The lobe: two leaves with an edge between them.
            self.of(CREAM);
            let edge = [
                on(a - LOBE_HALF, WINDOW_R),
                on(a - LOBE_HALF, HOTEL_R),
                on(a, HOTEL_R + 0.28),
                on(a + LOBE_HALF, HOTEL_R),
                on(a + LOBE_HALF, WINDOW_R),
            ];
            let sides = if self.near { 0..4 } else { 1..2 };
            for i in sides {
                let to = if self.near { i + 1 } else { 3 };
                let (p, long) = Place::between(edge[i], edge[to]);
                self.sheet(p, [0.0, long], [HOTEL_FOOT, HOTEL_TOP], 0.0);
            }
            let (p, wide) = Place::between(
                on(a + LOBE_HALF, WINDOW_R),
                on(a + step - LOBE_HALF, WINDOW_R),
            );
            let from = 8.0 * k as f64;
            let y = [HOTEL_FOOT, HOTEL_WINDOWS];
            self.of(LOUVRES).glazed(p, [0.0, wide], y, 0.0, from);
            if !self.near {
                self.of(CONCRETE);
                self.sheet(p, [0.0, wide], [HOTEL_WINDOWS, HOTEL_TOP], 0.0);
                continue;
            }
            self.of(CREAM);
            let round = [HOTEL_WINDOWS, HOTEL_WINDOWS + 2.0];
            self.sheet(p, [0.0, wide], round, 0.18);
            let eye = [wide / 2.0, HOTEL_WINDOWS + 1.0];
            self.disc(p, eye, 0.74, 0.21, Lace::Eye);
            self.of(CONCRETE);
            self.sheet(p, [0.0, wide], [round[1], HOTEL_TOP], 0.1);
            {
                self.of(CREAM);
                self.block_on(p, [0.0, wide], [round[0] - 0.15, round[0]], [0.0, 0.2]);
            }
        }
        // What one sees from the street below it, and the roof.
        self.of(CONCRETE);
        let grey = self.stone();
        let rim: Vec<P3> = (0..LOBES)
            .map(|k| on(step * k as f64, HOTEL_R))
            .map(|q| [q[0], HOTEL_FOOT, q[1]])
            .collect();
        self.shell(&rim, [0.0, -1.0, 0.0], grey);
        let roof: Vec<P3> = rim.iter().map(|q| [q[0], HOTEL_TOP - 0.7, q[2]]).collect();
        self.shell(&roof, [0.0, 1.0, 0.0], grey);
        let sides = if self.near { 28 } else { 10 };
        let pad = [
            [9.0, HOTEL_TOP + 0.6],
            [9.0, HOTEL_TOP + 1.1],
            [0.0, HOTEL_TOP + 1.1],
        ];
        if self.near {
            self.lathe([0.0; 2], &pad, sides, grey);
        }
        for (c, r, tall) in [([-6.0, 4.5], 2.6, 3.6), ([4.0, -8.0], 2.0, 2.8)] {
            let drum = [
                [r, HOTEL_TOP - 0.7],
                [r, HOTEL_TOP + tall],
                [0.0, HOTEL_TOP + tall],
            ];
            self.lathe(c, &drum, sides / 2, grey);
        }
        self.of(DARK);
        let neck = self.stone();
        let low = body.foot - body.street;
        self.lathe([0.0; 2], &[[10.5, low], [10.5, HOTEL_FOOT]], sides, neck);
        if self.near {
            self.of(CREAM);
            let cream = self.stone();
            for k in 0..LOBES {
                let c = on(step * k as f64, HOTEL_R - 1.2);
                self.column(c, 0.5, [28.0, HOTEL_FOOT], cream);
            }
        }
    }

    /// Its foot: a band of upright blades on piers, with smooth corners.
    pub(super) fn hotel_foot(&mut self, body: &Body) {
        let top = self.over_the_roof(body, HOTEL);
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            let smooth = long < 4.0;
            if smooth {
                self.of(WHITE);
                self.block_on(p, [-0.5, long + 0.5], [BAND, top + 0.9], [0.0, 0.62]);
            } else {
                self.of(DARK);
                self.sheet(p, [0.0, long], [BAND, top], 0.15);
                self.of(WHITE);
                for y in [[BAND - 0.35, BAND + 0.35], [top + 0.2, top + 0.9]] {
                    self.block_on(p, [0.0, long], y, [-0.2, 0.68]);
                }
                let blades = (long / 1.15).round().max(1.0);
                for i in 0..blades as usize {
                    let u = long * (i as f64 + 0.5) / blades;
                    let y = [BAND + 0.35, top + 0.2];
                    if self.near {
                        self.upright_blade(p, u, 0.36, y, [0.15, 0.62]);
                    } else if i == 0 {
                        self.sheet(p, [0.0, long], y, 0.4);
                    }
                }
            }
            // Below it, glass behind a row of piers.
            let trim = if smooth { 0.0 } else { BACK * 0.8 };
            let inner = [trim, (long - trim).max(trim)];
            self.of(GLASS);
            self.glazed(p, inner, [low, BAND], -BACK, from);
            from += long;
            self.of(CONCRETE);
            let color = self.stone();
            let under = [
                p.at(0.0, BAND - 0.3, 0.6),
                p.at(long, BAND - 0.3, 0.6),
                p.at(long, BAND - 0.3, -BACK - 0.1),
                p.at(0.0, BAND - 0.3, -BACK - 0.1),
            ];
            self.shell(&under, [0.0, -1.0, 0.0], color);
            let piers = (long / 5.2).floor() as usize;
            self.of(WHITE);
            for i in 0..=piers {
                if smooth {
                    break;
                }
                let u = 0.45 + (long - 0.9) * i as f64 / piers.max(1) as f64;
                self.block_on(p, [u - 0.42, u + 0.42], [low, BAND - 0.3], [-0.9, 0.3]);
            }
            if !smooth && self.near {
                self.of(CONCRETE);
                for y in [4.4, 8.5] {
                    self.block_on(p, [0.0, long], [y, y + 0.45], [-BACK, -0.5]);
                }
            }
        }
    }

    /// An upright blade with a sharp nose, so that each side takes its own light.
    fn upright_blade(&mut self, p: Place, u: f64, half: f64, y: P2, out: P2) {
        let color = self.stone();
        for way in [-1.0, 1.0] {
            let c = [(half, out[0]), (0.06, out[1])].map(|(u1, o)| (u + way * u1, o));
            let v = [(c[0], y[0]), (c[1], y[0]), (c[1], y[1]), (c[0], y[1])]
                .map(|((u, o), h)| p.at(u, h, o));
            let toward = [
                p.u[0] * way + p.n[0] * 0.5,
                0.0,
                p.u[1] * way + p.n[1] * 0.5,
            ];
            self.face(Surface::Trim, &v, toward, color);
        }
        let nose = [
            [u - 0.06, y[0]],
            [u + 0.06, y[0]],
            [u + 0.06, y[1]],
            [u - 0.06, y[1]],
        ];
        self.slabs(p, &nose, out[1]);
    }

    /// The white slab: blades from the foot to the roof along its two faces, and two
    /// blind ends.
    pub(super) fn bladed_slab(&mut self, body: &Body, foot: f64) {
        let top = self.over_the_roof(body, body.rings[0][0]);
        let along = body.longest_side();
        let along = [along[0], -along[1]];
        let ring = self.rim(body);
        let low = body.foot - body.street;
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let (p, long) = Place::between(a, b);
            let faces = dot(unit(sub(b, a)), along).abs() > 0.8 && long > 9.0;
            if !faces {
                self.of(WHITE);
                self.sheet(p, [0.0, long], [low, top + 0.6], 0.55);
                self.block_on(p, [0.0, long], [top - SLAB_COPING, top + 0.6], [-0.4, 0.75]);
                continue;
            }
            self.of(GLASS);
            self.glazed(p, [0.0, long], [low, top], 0.0, from);
            from += long + 2.0;
            self.of(WHITE);
            self.block_on(
                p,
                [-0.5, long + 0.5],
                [top - SLAB_COPING, top + 0.6],
                [-0.4, 0.8],
            );
            self.block_on(p, [-0.5, long + 0.5], [foot, foot + 0.7], [-0.4, 0.8]);
            self.block_on(p, [0.0, long], [4.6, 5.5], [-0.4, 1.7]);
            self.of(CONCRETE);
            self.block_on(p, [0.0, long], [low, 0.7], [-0.4, 0.05]);
            self.of(WHITE);
            let blades = (long / 3.1).round().max(1.0);
            for i in 0..=blades as usize {
                let u = long * i as f64 / blades;
                let y = [foot + 0.7, top - SLAB_COPING];
                if self.near {
                    self.block_on(p, [u - 0.62, u + 0.62], y, [0.0, 0.7]);
                } else if i % 2 == 0 {
                    self.sheet(p, [u - 1.2, u + 1.2], y, 0.6);
                }
            }
        }
    }

    /// Its foot, with round corners: bands of white concrete and dark glass.
    pub(super) fn banded_foot(&mut self, body: &Body) {
        let top = self.over_the_roof(body, body.rings[0][0]);
        let low = body.foot - body.street - 0.4;
        let ring = self.rim(body);
        let mut from = 0.0;
        for k in 0..ring.len() {
            let (p, long) = Place::between(ring[k], ring[(k + 1) % ring.len()]);
            self.of(GLASS);
            self.glazed(p, [0.0, long], [low, top], -0.3, from);
            from += long;
        }
        let rows = [
            ([4.6, 5.5], 1.7),
            ([8.9, 9.9], 0.35),
            ([13.0, 13.8], 0.35),
            ([top - 0.9, top + 0.9], 0.5),
        ];
        self.of(WHITE).hoops(&ring, &rows);
        self.of(CONCRETE).hoops(&ring, &[([low, 0.7], 0.05)]);
    }
}
