//! The pits: the wall between them and the track, the garages and what is over
//! them. Places are given by the distance along the track and to its right, so
//! everything here is on the left, with negative sides.

use super::kit::{Kit, P3, Part, Spot, Tone, between, look};
use super::survey::{Line, Survey};
use crate::geo::{draw, hash};

/// The garages begin before the finish line and end by the S do Senna.
pub const FIRST_M: f64 = 4266.0;
pub const LAST_M: f64 = 290.0;
/// The doors of the garages and the middle of the pit wall.
pub const FRONT_LAT: f64 = -24.0;
pub const WALL_LAT: f64 = -10.6;
const GARAGES: usize = 23;

const BACK_LAT: f64 = -47.5;
const DOOR_HIGH_M: f64 = 3.6;
const DOOR_WIDE_M: f64 = 5.5;
const SLAB_M: [f64; 2] = [4.55, 5.0];
const SLAB_LAT: f64 = -20.6;
const FLOOR_TWO_M: f64 = 8.5;
const EAVE_M: f64 = 9.3;
/// The block of the race control, over the first garages.
const TOWER_M: f64 = 12.9;
const TOWER_LONG_M: f64 = 42.0;
const CANOPY_BAY_M: f64 = 11.72;

/// Distances of the two ends, the second one after the first.
pub fn garages(track: &Line) -> [f64; 2] {
    [FIRST_M, track.length + LAST_M]
}

/// The middle of every garage.
pub fn doors(track: &Line) -> impl Iterator<Item = f64> + use<> {
    let [from, to] = garages(track);
    let room = (to - from) / GARAGES as f64;
    (0..GARAGES).map(move |k| from + (k as f64 + 0.5) * room)
}

struct Pits<'a> {
    track: &'a Line,
    /// Height of the lane every metre, from the first garage on.
    floor: Vec<f64>,
}

impl Pits<'_> {
    fn y(&self, s: f64) -> f64 {
        let u = (s - FIRST_M).max(0.0);
        let k = (u as usize).min(self.floor.len() - 2);
        let t = (u - k as f64).min(1.0);
        self.floor[k] + (self.floor[k + 1] - self.floor[k]) * t
    }

    fn p(&self, s: f64, lat: f64, up: f64) -> P3 {
        let q = self.track.point(s, lat);
        [q[0], self.y(s) + up, q[1]]
    }

    /// An upright wall along the building.
    #[allow(clippy::too_many_arguments)]
    fn wall(&self, kit: &mut Kit, s: [f64; 2], lat: f64, up: [f64; 2], from: f64, color: [u8; 4]) {
        let q = [
            self.p(s[0], lat, up[0]),
            self.p(s[1], lat, up[0]),
            self.p(s[1], lat, up[1]),
            self.p(s[0], lat, up[1]),
        ];
        let behind = self.p((s[0] + s[1]) / 2.0, from, (up[0] + up[1]) / 2.0);
        kit.panel(q, Some(behind), color, [s[0] - FIRST_M, up[0]]);
    }

    /// A level sheet between two sides, seen from above when `top`.
    fn deck(&self, kit: &mut Kit, s: [f64; 2], lat: [f64; 2], up: f64, top: bool, color: [u8; 4]) {
        let q = [
            self.p(s[0], lat[0], up),
            self.p(s[1], lat[0], up),
            self.p(s[1], lat[1], up),
            self.p(s[0], lat[1], up),
        ];
        let away = self.p(s[0], lat[0], if top { up - 50.0 } else { up + 50.0 });
        kit.panel(q, Some(away), color, [s[0] - FIRST_M, 0.0]);
    }

    /// A wall across the building.
    fn end(&self, kit: &mut Kit, s: f64, lat: [f64; 2], up: [f64; 2], from: f64, color: [u8; 4]) {
        let q = [
            self.p(s, lat[0], up[0]),
            self.p(s, lat[1], up[0]),
            self.p(s, lat[1], up[1]),
            self.p(s, lat[0], up[1]),
        ];
        let behind = self.p(from, (lat[0] + lat[1]) / 2.0, (up[0] + up[1]) / 2.0);
        kit.panel(q, Some(behind), color, [0.0, up[0]]);
    }

    fn spot(&self, s: f64, lat: f64) -> Spot {
        let p = self.p(s, lat, 0.0);
        Spot {
            at: [p[0], p[2]],
            y: p[1],
            ahead: self.track.at(s).ahead,
        }
    }
}

pub fn build(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let [from, to] = garages(track);
    let floor = (0..=(to - from) as usize + 1)
        .map(|k| kit.ground(track.point(from + k as f64, -16.0)))
        .collect();
    let pits = Pits { track, floor };
    for (k, middle) in doors(track).enumerate() {
        garage(kit, &pits, k, middle, (to - from) / GARAGES as f64);
    }
    upstairs(kit, &pits, from, to);
    tower(kit, &pits, from);
    podium(kit, &pits, track.length + 47.0);
    canopies(kit, &pits, from + TOWER_LONG_M + 1.0, to + 2.5);
    paddock(kit, &pits, from + 46.0, to - 2.0);
    for (k, middle) in doors(track).enumerate() {
        perch(kit, &pits, k, middle);
    }
    // A car finds the front of the garages, their back and both ends.
    let s: Vec<f64> = (0..=40)
        .map(|k| from + (to - from) * f64::from(k) / 40.0)
        .collect();
    for w in s.windows(2) {
        for lat in [FRONT_LAT - 8.0, BACK_LAT] {
            kit.stop([
                pits.p(w[0], lat, -0.5),
                pits.p(w[1], lat, -0.5),
                pits.p(w[1], lat, 4.5),
                pits.p(w[0], lat, 4.5),
            ]);
        }
    }
    for s in [from, to] {
        kit.stop([
            pits.p(s, FRONT_LAT, -0.5),
            pits.p(s, BACK_LAT, -0.5),
            pits.p(s, BACK_LAT, 4.5),
            pits.p(s, FRONT_LAT, 4.5),
        ]);
    }
}

const TEAMS: [Tone; 11] = [
    Tone::Teal,
    Tone::Red,
    Tone::Orange,
    Tone::Navy,
    Tone::Green,
    Tone::White,
    Tone::Night,
    Tone::Yellow,
    Tone::Ice,
    Tone::Charcoal,
    Tone::Silver,
];

/// Two doors and a pillar between them, and what one sees through the open ones.
fn garage(kit: &mut Kit, pits: &Pits, k: usize, middle: f64, room: f64) {
    let seed = hash(9000 + k as u64);
    let beige = look(Part::Concrete, 0, Tone::Beige);
    let white = look(Part::Paint, 0, Tone::White);
    let shutter = look(Part::Shutter, 0, Tone::Silver);
    let team = TEAMS[(k / 2) % TEAMS.len()];
    let deep = FRONT_LAT - 9.0;
    let ends = [middle - room / 2.0, middle + room / 2.0];
    let half = DOOR_WIDE_M / 2.0;
    let holes = [middle - half - 0.4, middle + half + 0.4];
    kit.far = true;
    pits.wall(
        kit,
        ends,
        FRONT_LAT,
        [DOOR_HIGH_M, SLAB_M[0]],
        BACK_LAT,
        beige,
    );
    let mut edge = ends[0];
    for hole in holes {
        pits.wall(
            kit,
            [edge, hole - half],
            FRONT_LAT,
            [0.0, DOOR_HIGH_M],
            BACK_LAT,
            beige,
        );
        edge = hole + half;
    }
    pits.wall(
        kit,
        [edge, ends[1]],
        FRONT_LAT,
        [0.0, DOOR_HIGH_M],
        BACK_LAT,
        beige,
    );
    for (n, hole) in holes.iter().enumerate() {
        let open = draw(seed, n as u64) < 0.55;
        let foot = if open {
            DOOR_HIGH_M - 0.35
        } else if draw(seed, 7 + n as u64) < 0.25 {
            0.9
        } else {
            0.0
        };
        let door = [hole - half, hole + half];
        pits.wall(
            kit,
            door,
            FRONT_LAT - 0.12,
            [foot, DOOR_HIGH_M],
            BACK_LAT,
            shutter,
        );
    }
    kit.far = false;
    // The room behind.
    pits.deck(
        kit,
        ends,
        [FRONT_LAT, deep],
        0.02,
        true,
        look(Part::Floor, 0, Tone::White),
    );
    pits.wall(kit, ends, deep, [0.0, DOOR_HIGH_M], deep - 5.0, white);
    pits.deck(
        kit,
        ends,
        [FRONT_LAT, deep],
        DOOR_HIGH_M + 0.2,
        false,
        look(Part::Paint, 1, Tone::Bright),
    );
    for (s, from) in [
        (ends[0] + 0.05, ends[0] - 5.0),
        (ends[1] - 0.05, ends[1] + 5.0),
    ] {
        pits.end(
            kit,
            s,
            [FRONT_LAT, deep],
            [0.0, DOOR_HIGH_M + 0.2],
            from,
            white,
        );
    }
    let panel = [middle - room * 0.36, middle + room * 0.36];
    pits.wall(
        kit,
        panel,
        deep + 0.06,
        [0.9, 2.9],
        deep - 5.0,
        look(Part::Paint, 0, team),
    );
    // Tool chests and the tyres of the car, ready in their blankets.
    for n in 0..3 {
        let s = ends[0] + 1.4 + 1.6 * f64::from(n);
        let chest = pits.spot(s, deep + 0.7);
        kit.block(
            &chest,
            [-0.6, 0.6],
            [-0.35, 0.35],
            [0.0, 1.0],
            look(Part::Paint, 0, team),
        );
    }
    for n in 0..4 {
        let spot = pits.spot(ends[1] - 1.0, FRONT_LAT - 1.6 - 0.8 * f64::from(n));
        let (a, b) = (spot.p(0.0, 0.0, 0.0), spot.p(0.0, 0.0, 1.4));
        kit.tube(a, b, 0.34, 8, look(Part::Tyres, 0, Tone::Black));
    }
    // The number over the doors.
    let blue = look(Part::Paint, 0, Tone::Navy);
    let board = [middle - 0.75, middle + 0.75];
    pits.wall(
        kit,
        board,
        FRONT_LAT + 0.07,
        [3.62, 4.5],
        FRONT_LAT - 5.0,
        blue,
    );
    let number = format!("{}", k + 1);
    let wide = super::letters::width(&number) * 0.62;
    let start = pits.p(middle - wide / 2.0, FRONT_LAT + 0.09, 3.75);
    let way = pits.track.at(middle).ahead;
    kit.write(&number, start, way, 0.62, look(Part::Paint, 0, Tone::White));
}

/// The slab over the doors, the rooms on it and their balcony.
fn upstairs(kit: &mut Kit, pits: &Pits, from: f64, to: f64) {
    let beige = look(Part::Concrete, 0, Tone::Beige);
    let bays = ((to - from) / 6.0).ceil() as usize;
    let at = |k: usize| from + (to - from) * k as f64 / bays as f64;
    kit.far = true;
    for k in 0..bays {
        let s = [at(k), at(k + 1)];
        pits.deck(
            kit,
            s,
            [SLAB_LAT, FRONT_LAT - 1.6],
            SLAB_M[1],
            true,
            look(Part::Floor, 0, Tone::Grey),
        );
        pits.deck(kit, s, [SLAB_LAT, FRONT_LAT], SLAB_M[0], false, beige);
        // The balcony: white sheet with a yellow rail over it.
        pits.wall(
            kit,
            s,
            SLAB_LAT,
            [SLAB_M[0], SLAB_M[1] + 1.0],
            FRONT_LAT,
            look(Part::Sheet, 0, Tone::White),
        );
        pits.wall(
            kit,
            s,
            FRONT_LAT - 1.6,
            [SLAB_M[1], FLOOR_TWO_M],
            BACK_LAT,
            look(Part::Glazing, 0, Tone::White),
        );
        pits.wall(
            kit,
            s,
            BACK_LAT,
            [0.0, FLOOR_TWO_M],
            FRONT_LAT,
            look(Part::Glazing, 0, Tone::White),
        );
        pits.deck(
            kit,
            s,
            [FRONT_LAT - 0.6, BACK_LAT],
            FLOOR_TWO_M,
            true,
            look(Part::Floor, 0, Tone::Grey),
        );
        pits.wall(
            kit,
            s,
            FRONT_LAT - 0.6,
            [FLOOR_TWO_M - 0.5, FLOOR_TWO_M],
            BACK_LAT,
            look(Part::Steel, 0, Tone::White),
        );
        kit.far = false;
        let rail = SLAB_M[1] + 1.12;
        kit.tube(
            pits.p(s[0], SLAB_LAT, rail),
            pits.p(s[1], SLAB_LAT, rail),
            0.045,
            5,
            look(Part::Steel, 0, Tone::Yellow),
        );
        // Ribs under the slab.
        let rib = [
            pits.p(s[0], FRONT_LAT, SLAB_M[0] - 0.7),
            pits.p(s[0], FRONT_LAT, SLAB_M[0]),
            pits.p(s[0], SLAB_LAT + 0.1, SLAB_M[0]),
        ];
        kit.face(&rib, &[[0.0, 0.0], [0.0, 0.7], [3.4, 0.7]], None, beige);
        kit.far = true;
    }
    for (s, behind) in [(from, from + 5.0), (to, to - 5.0)] {
        pits.end(
            kit,
            s,
            [FRONT_LAT, BACK_LAT],
            [0.0, FLOOR_TWO_M],
            behind,
            look(Part::Concrete, 0, Tone::Beige),
        );
        pits.end(
            kit,
            s,
            [SLAB_LAT, FRONT_LAT],
            [SLAB_M[0], SLAB_M[1] + 1.0],
            behind,
            look(Part::Sheet, 0, Tone::White),
        );
    }
    kit.far = false;
}

/// Race control, over the first garages: three storeys of concrete and glass.
fn tower(kit: &mut Kit, pits: &Pits, from: f64) {
    let to = from + TOWER_LONG_M;
    let s = [from, to];
    let (front, back) = (FRONT_LAT + 0.5, BACK_LAT - 1.0);
    let beige = look(Part::Concrete, 0, Tone::Beige);
    let glass = look(Part::Glazing, 0, Tone::White);
    kit.far = true;
    for lat in [front, back] {
        let behind = (front + back) / 2.0;
        pits.wall(kit, s, lat, [FLOOR_TWO_M, FLOOR_TWO_M + 0.8], behind, beige);
        pits.wall(
            kit,
            s,
            lat,
            [FLOOR_TWO_M + 0.8, TOWER_M - 0.9],
            behind,
            glass,
        );
        pits.wall(kit, s, lat, [TOWER_M - 0.9, TOWER_M + 0.7], behind, beige);
    }
    for (e, behind) in [(from, from + 5.0), (to, to - 5.0)] {
        pits.end(
            kit,
            e,
            [front, back],
            [FLOOR_TWO_M, TOWER_M + 0.7],
            behind,
            beige,
        );
    }
    pits.end(
        kit,
        from - 0.05,
        [front - 1.0, front - 9.0],
        [5.2, 11.6],
        from + 5.0,
        look(Part::Paint, 0, Tone::Teal),
    );
    pits.deck(
        kit,
        s,
        [front, back],
        TOWER_M,
        true,
        look(Part::Floor, 0, Tone::Grey),
    );
    kit.far = false;
    // The stairs outside, black, in four flights.
    let steel = look(Part::Steel, 0, Tone::Black);
    for flight in 0..4 {
        let (low, high) = (f64::from(flight) * 2.9, f64::from(flight + 1) * 2.9);
        let (a, b) = if flight % 2 == 0 {
            (-34.0, -41.0)
        } else {
            (-41.0, -34.0)
        };
        for side in [1.2, 2.5] {
            let (p, q) = (pits.p(from - side, a, low), pits.p(from - side, b, high));
            kit.tube(p, q, 0.09, 4, steel);
            kit.tube(
                [p[0], p[1] + 1.0, p[2]],
                [q[0], q[1] + 1.0, q[2]],
                0.04,
                4,
                steel,
            );
        }
        let step = [
            pits.p(from - 1.2, a, low),
            pits.p(from - 2.5, a, low),
            pits.p(from - 2.5, b, high),
            pits.p(from - 1.2, b, high),
        ];
        kit.panel(step, None, look(Part::Shutter, 0, Tone::Black), [0.0, 0.0]);
    }
    for lat in [-34.0, -41.0] {
        for side in [1.2, 2.5] {
            kit.tube(
                pits.p(from - side, lat, 0.0),
                pits.p(from - side, lat, 12.6),
                0.08,
                4,
                steel,
            );
        }
    }
    let name = "TORRE DE CONTROLE";
    let tall = 1.0;
    let wide = super::letters::width(name) * tall;
    let start = pits.p(
        from + TOWER_LONG_M / 2.0 - wide / 2.0,
        front + 0.05,
        TOWER_M - 0.7,
    );
    let way = pits.track.at(from + 20.0).ahead;
    kit.write(name, start, way, tall, look(Part::Paint, 0, Tone::Charcoal));
}

/// Three steps on the balcony, in front of a tall board.
fn podium(kit: &mut Kit, pits: &Pits, middle: f64) {
    let teal = look(Part::Paint, 1, Tone::Teal);
    let (left, right) = (middle - 8.0, middle + 8.0);
    kit.far = true;
    pits.deck(
        kit,
        [left, right],
        [SLAB_LAT + 2.6, SLAB_LAT],
        SLAB_M[1],
        true,
        look(Part::Floor, 0, Tone::Grey),
    );
    pits.deck(
        kit,
        [left, right],
        [SLAB_LAT + 2.6, SLAB_LAT],
        SLAB_M[0],
        false,
        look(Part::Paint, 0, Tone::White),
    );
    pits.wall(
        kit,
        [left, right],
        SLAB_LAT + 2.6,
        [SLAB_M[0], SLAB_M[1] + 1.0],
        SLAB_LAT,
        look(Part::Paint, 0, Tone::Teal),
    );
    pits.wall(
        kit,
        [left, right],
        FRONT_LAT - 1.45,
        [SLAB_M[1], SLAB_M[1] + 3.4],
        BACK_LAT,
        teal,
    );
    kit.far = false;
    let way = pits.track.at(middle).ahead;
    let white = look(Part::Paint, 1, Tone::White);
    for (text, tall, up) in [("INTERLAGOS", 1.3, 2.4), ("SÃO PAULO", 0.75, 1.35)] {
        let wide = super::letters::width(text) * tall;
        let start = pits.p(middle - wide / 2.0, FRONT_LAT - 1.4, SLAB_M[1] + up - 0.7);
        kit.write(text, start, way, tall, white);
    }
    for (place, side, high) in [("1", 0.0, 0.75), ("2", 1.9, 0.5), ("3", -1.9, 0.3)] {
        let mut spot = pits.spot(middle + side, FRONT_LAT + 1.4);
        spot.y += SLAB_M[1];
        kit.block(
            &spot,
            [-0.9, 0.9],
            [-0.7, 0.7],
            [0.0, high],
            look(Part::Paint, 0, Tone::White),
        );
        let tall = high * 0.7;
        let wide = super::letters::width(place) * tall;
        let a = spot.p(-wide / 2.0, 0.72, high * 0.15);
        kit.write(place, a, way, tall, look(Part::Paint, 0, Tone::Navy));
    }
}

/// White cloth on masts and arches over the garages and over the yard behind
/// them.
fn canopies(kit: &mut Kit, pits: &Pits, from: f64, to: f64) {
    let bays = ((to - from) / CANOPY_BAY_M).round() as usize;
    let at = |k: f64| from + (to - from) * k / bays as f64;
    let cloth = look(Part::Cloth, 1, Tone::White);
    const ACROSS: usize = 10;
    const ALONG: usize = 6;
    let (front, back) = (-20.2, -46.6);
    // Between two arches the cloth sags, and a mast lifts its middle.
    let height = |u: f64, v: f64| {
        let arch = (std::f64::consts::PI * v).sin().max(0.0).powf(0.8) * 2.7;
        let sag = (std::f64::consts::PI * u).sin();
        let lift = (1.0 - ((u - 0.5) * 2.4).hypot((v - 0.45) * 2.6)).max(0.0);
        EAVE_M + arch - 1.0 * sag + 2.3 * lift.powf(1.6)
    };
    for k in 0..bays {
        let point =
            |u: f64, v: f64| pits.p(at(k as f64 + u), front + (back - front) * v, height(u, v));
        sheet(kit, ALONG, ACROSS, &point, cloth, CANOPY_BAY_M, 26.4);
        // The arch that starts the bay, a lattice tube, and its four legs.
        let steel = look(Part::Steel, 0, Tone::White);
        for n in 0..ACROSS {
            let (a, b) = (n as f64 / ACROSS as f64, (n + 1) as f64 / ACROSS as f64);
            kit.truss(point(0.0, a), point(0.0, b), [0.0, -0.7, 0.0], Tone::White);
        }
        for v in [0.03, 0.97] {
            let top = point(0.0, v);
            let foot = pits.p(
                at(k as f64),
                front + (back - front) * v,
                if v < 0.5 { SLAB_M[1] } else { FLOOR_TWO_M },
            );
            kit.tube(foot, top, 0.14, 6, steel);
        }
        let mast = [
            point(0.5, 0.45),
            pits.p(
                at(k as f64 + 0.5),
                front + (back - front) * 0.45,
                FLOOR_TWO_M,
            ),
        ];
        kit.tube(mast[1], mast[0], 0.11, 6, steel);
    }
    // Behind, two square umbrellas a bay, turned upside down on four arms.
    let (front, back) = (-47.4, -70.0);
    let half = (back - front) / 2.0;
    for k in 0..bays {
        for side in 0..2 {
            let start = front + half * f64::from(side);
            let height = |u: f64, v: f64| {
                let r = ((u - 0.5) * 2.0).abs().max(((v - 0.5) * 2.0).abs());
                let edge = 1.0 - ((u - 0.5) * 2.0).powi(2).max(((v - 0.5) * 2.0).powi(2));
                7.6 + 2.2 * (1.0 - r).powf(1.35) + 0.15 * edge
            };
            let point = |u: f64, v: f64| pits.p(at(k as f64 + u), start + half * v, height(u, v));
            sheet(kit, 6, 6, &point, cloth, CANOPY_BAY_M, 11.3);
            let steel = look(Part::Steel, 0, Tone::White);
            let foot = pits.p(at(k as f64 + 0.5), start + half * 0.5, 0.0);
            let neck = pits.p(at(k as f64 + 0.5), start + half * 0.5, 5.0);
            kit.tube(foot, neck, 0.2, 7, steel);
            for (u, v) in [(0.12, 0.12), (0.88, 0.12), (0.88, 0.88), (0.12, 0.88)] {
                let tip = point(u, v);
                kit.tube(neck, [tip[0], tip[1] - 0.05, tip[2]], 0.08, 5, steel);
            }
        }
    }
}

/// A curved sheet over a grid of points.
fn sheet(
    kit: &mut Kit,
    along: usize,
    across: usize,
    point: &dyn Fn(f64, f64) -> P3,
    color: [u8; 4],
    long: f64,
    wide: f64,
) {
    let share = |k: usize, n: usize| k as f64 / n as f64;
    for (n, m, far) in [(along, across, false), (2, 2, true)] {
        kit.near = !far;
        kit.far = far;
        for i in 0..n {
            for j in 0..m {
                let (u0, u1) = (share(i, n), share(i + 1, n));
                let (v0, v1) = (share(j, m), share(j + 1, m));
                let q = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)];
                let points = q.map(|(u, v)| point(u, v));
                let uv = q.map(|(u, v)| [u * long, v * wide]);
                let below = between(points[0], points[2], 0.5);
                let below = [below[0], below[1] - 20.0, below[2]];
                kit.face(
                    &[points[0], points[1], points[2]],
                    &[uv[0], uv[1], uv[2]],
                    Some(below),
                    color,
                );
                kit.face(
                    &[points[0], points[2], points[3]],
                    &[uv[0], uv[2], uv[3]],
                    Some(below),
                    color,
                );
            }
        }
    }
    kit.near = true;
    kit.far = false;
}

/// The offices of the teams under the cloth behind the garages.
fn paddock(kit: &mut Kit, pits: &Pits, from: f64, to: f64) {
    let count = ((to - from) / 13.0).floor() as usize;
    for k in 0..count {
        let s = from + 13.0 * (k as f64 + 0.5);
        let team = TEAMS[k % TEAMS.len()];
        let spot = pits.spot(s, -63.5);
        kit.far = true;
        kit.block(
            &spot,
            [-5.6, 5.6],
            [-4.0, 4.0],
            [0.0, 3.3],
            look(Part::Sheet, 0, Tone::White),
        );
        kit.far = false;
        kit.block(
            &spot,
            [-5.0, 5.0],
            [4.0, 4.06],
            [0.3, 2.6],
            look(Part::Glazing, 0, Tone::White),
        );
        kit.block(
            &spot,
            [-5.6, 5.6],
            [4.0, 4.1],
            [2.75, 3.3],
            look(Part::Paint, 0, team),
        );
        let c = |u: f64, v: f64| spot.p(u, v, 0.0);
        for q in [[(-5.6, -4.0), (5.6, -4.0)], [(-5.6, 4.0), (5.6, 4.0)]] {
            let (a, b) = (c(q[0].0, q[0].1), c(q[1].0, q[1].1));
            kit.stop([a, b, [b[0], b[1] + 3.0, b[2]], [a[0], a[1] + 3.0, a[2]]]);
        }
    }
}

/// Where the engineers sit, on the wall across the lane from their garage.
fn perch(kit: &mut Kit, pits: &Pits, k: usize, middle: f64) {
    if k % 2 == 1 {
        return;
    }
    let team = look(Part::Paint, 0, TEAMS[(k / 2) % TEAMS.len()]);
    let spot = pits.spot(middle + 6.0, WALL_LAT - 0.35);
    let dark = look(Part::Steel, 0, Tone::Charcoal);
    kit.block(&spot, [-2.6, 2.6], [-0.75, 0.75], [0.0, 0.42], dark);
    kit.block(&spot, [-2.7, 2.7], [-0.95, 0.85], [2.55, 2.7], team);
    kit.block(&spot, [-2.6, 2.6], [0.55, 0.75], [0.42, 1.25], team);
    kit.block(
        &spot,
        [-2.4, 2.4],
        [0.45, 0.55],
        [1.35, 1.95],
        look(Part::Led, 1, Tone::Ice),
    );
    for u in [-2.5, 2.5] {
        kit.tube(spot.p(u, 0.7, 0.4), spot.p(u, 0.7, 2.6), 0.05, 4, dark);
    }
    for n in 0..5 {
        let stool = -2.0 + f64::from(n);
        kit.tube(
            spot.p(stool, -0.25, 0.42),
            spot.p(stool, -0.25, 1.0),
            0.14,
            6,
            dark,
        );
    }
}
