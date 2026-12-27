//! Monumento às Bandeiras, by Victor Brecheret: two horses, two files of men
//! who pull and one who pushes the canoe, on a rock of granite. The measures
//! are those of the city (40 m of sculpture on 43.8 by 8.4 m of rock); how each
//! one stands comes from photographs. Sources in docs/mapa.md.
//!
//! Its frame: x from the horses to the stern, y up from the top of the rock and
//! z to the side of the plaza the sun sets on.

use rayon::prelude::*;

use super::Landmark;
use super::figures::{Man, Statue, Wear};
use super::park::{Finish, Stage};
use crate::buildings::Body;
use crate::geo::{P2, lerp};
use crate::mesh::BlockBuilder;
use crate::sculpt::{Axes, Cast, Clay, P3};
use crate::terrain::Terrain;

/// The rock, metres: long, wide and high.
const LONG: f64 = 43.8;
const WIDE: f64 = 8.4;
const HIGH: f64 = 2.54;
/// From its front edge to the first hoof.
const BEFORE: f64 = 2.3;
/// Outlines of the rock: how high, and how far in from the front, the sides and
/// the back.
const COURSES: [(f64, [f64; 3]); 5] = [
    (0.0, [0.0, 0.0, 0.0]),
    (1.05, [0.42, 0.42, 0.35]),
    (1.09, [0.50, 0.50, 0.42]),
    (2.02, [1.55, 1.62, 1.7]),
    (HIGH, [2.0, 2.15, 3.2]),
];

/// Towards the canoe: the horses go northwest.
const WAY: P2 = [
    std::f64::consts::FRAC_1_SQRT_2,
    std::f64::consts::FRAC_1_SQRT_2,
];

/// Along x: where the canoe begins and ends, and half its width.
const CANOE: [f64; 2] = [20.6, 35.4];
const BEAM: f64 = 1.3;

fn horse(side: f64, into: &mut Statue) {
    // Those of the inside lift the leg between them.
    let z = |inner: f64| side * (0.98 - inner);
    let mut c = Clay::new(0.35);
    c.chain(&[
        ([1.75, 2.85, z(0.0)], 0.80),
        ([3.2, 2.86, z(0.0)], 0.76),
        ([4.5, 2.72, z(0.0)], 0.80),
    ]);
    c.egg([1.35, 2.75, z(0.0)], Axes::STRAIGHT, [0.62, 0.78, 0.74]);
    c.melt(0.25);
    c.egg([4.75, 2.62, z(0.0)], Axes::STRAIGHT, [0.72, 0.84, 0.76]);
    // The neck is one thick arch from the withers to the poll.
    c.chain(&[
        ([2.25, 3.45, z(0.0)], 0.66),
        ([1.75, 4.05, z(-0.03)], 0.56),
        ([1.25, 4.48, z(-0.10)], 0.42),
    ]);
    c.melt(0.12);
    let mane = [
        ([2.5, 4.28, z(0.0)], 0.13),
        ([2.0, 4.66, z(-0.02)], 0.14),
        ([1.4, 4.92, z(-0.08)], 0.13),
        ([0.88, 4.93, z(-0.13)], 0.10),
    ];
    c.chain(&mane);
    // The leg it stands on in front, on the outside.
    c.melt(0.2);
    c.chain(&[
        ([1.75, 2.30, z(-0.38)], 0.46),
        ([1.80, 1.55, z(-0.42)], 0.27),
        ([1.88, 1.25, z(-0.42)], 0.23),
        ([2.02, 0.45, z(-0.42)], 0.16),
        ([1.98, 0.22, z(-0.42)], 0.19),
    ]);
    c.melt(0.06);
    c.limb([1.93, 0.16, z(-0.42)], [1.75, 0.12, z(-0.42)], 0.25, 0.22);
    // The other one bends in the air.
    c.melt(0.2);
    c.chain(&[
        ([1.35, 2.70, z(0.42)], 0.46),
        ([0.42, 2.62, z(0.60)], 0.32),
        ([0.50, 2.25, z(0.62)], 0.27),
        ([0.98, 1.60, z(0.62)], 0.21),
    ]);
    c.melt(0.06);
    c.limb([1.02, 1.56, z(0.62)], [1.12, 1.36, z(0.62)], 0.24, 0.24);
    // Behind, the outer leg back and the inner one ahead.
    for (inner, dx) in [(-0.40, 0.0), (0.40, -0.55)] {
        c.melt(0.22);
        c.chain(&[
            ([4.75 + dx * 0.4, 2.25, z(inner)], 0.60),
            ([4.95 + dx, 1.50, z(inner)], 0.36),
            ([5.30 + dx, 1.12, z(inner)], 0.25),
            ([5.18 + dx, 0.42, z(inner)], 0.17),
            ([5.10 + dx, 0.22, z(inner)], 0.20),
        ]);
        c.melt(0.06);
        c.limb(
            [5.02 + dx, 0.17, z(inner)],
            [4.78 + dx, 0.12, z(inner)],
            0.25,
            0.22,
        );
    }
    // A tail like a thick lock.
    c.melt(0.12);
    c.chain(&[
        ([5.25, 3.10, z(0.0)], 0.24),
        ([5.62, 2.98, z(-0.05)], 0.27),
        ([5.72, 2.55, z(-0.05)], 0.27),
        ([5.55, 2.15, z(-0.05)], 0.17),
    ]);
    into.bodies.push(c);

    let mut head = Clay::new(0.16);
    head.chain(&[
        ([1.10, 4.55, z(-0.10)], 0.37),
        ([0.80, 4.36, z(-0.15)], 0.35),
        ([0.78, 3.90, z(-0.20)], 0.235),
        ([0.84, 3.62, z(-0.22)], 0.20),
    ]);
    head.egg([1.05, 4.20, z(-0.14)], Axes::STRAIGHT, [0.30, 0.36, 0.25]);
    head.melt(0.05);
    for ear in [-1.0, 1.0] {
        head.limb(
            [0.92, 4.75, z(-0.13 + 0.17 * ear)],
            [0.80, 5.02, z(-0.13 + 0.19 * ear)],
            0.10,
            0.035,
        );
        head.egg(
            [0.60, 4.36, z(-0.17 + 0.25 * ear)],
            Axes::STRAIGHT,
            [0.09, 0.055, 0.05],
        );
        head.egg(
            [0.72, 3.60, z(-0.22 + 0.12 * ear)],
            Axes::STRAIGHT,
            [0.06, 0.07, 0.05],
        );
    }
    into.heads.push(head);
}

fn rider(side: f64, into: &mut Statue) {
    let mut m = Man::standing(3.05, side * 1.0, if side > 0.0 { 176.0 } else { 184.0 });
    m.tall = 4.1;
    m.at[1] = 3.62 - 0.505 * m.tall;
    // The knee before him and the foot under it, outside of the horse; the right
    // or the left hand rests on the croup.
    let leg = [0.115, 0.045, 0.205];
    m.feet = [leg, leg];
    m.leans = [-3.0, 0.0];
    m.wears = if side > 0.0 {
        Wear::Cloak
    } else {
        Wear::Nothing
    };
    m.beard = side > 0.0;
    m.cap = side > 0.0;
    let (rein, croup) = ([0.12, -0.20, -0.04], [-0.17, -0.27, 0.04]);
    m.hands = if side > 0.0 {
        [croup, rein]
    } else {
        [rein, croup]
    };
    m.turns = [0.0, 0.0, 4.0];
    m.model(into);
}

/// One who pulls: the hips go ahead of the feet, and the trunk ahead of them.
fn pulls(x: f64, z: f64, back: f64, lean: f64) -> Man {
    let mut m = Man::standing(x, z, 180.0);
    m.hips = 0.47;
    m.leans = [lean, 0.0];
    m.feet = [[0.02 - back * 0.4, 0.0, 0.01], [-0.06 - back, 0.0, 0.02]];
    m.hands = [[0.10, -0.29, 0.0], [0.02, -0.33, 0.02]];
    m.wears = Wear::Band;
    m
}

/// The men, from the front to the canoe, on the side of the plaza and then on
/// the other.
fn men() -> Vec<Man> {
    let mut all = Vec::new();
    let mut add = |m: Man, how: &dyn Fn(&mut Man)| {
        let mut m = m;
        how(&mut m);
        all.push(m);
    };
    // The first group, as it is seen from the plaza.
    add(pulls(6.95, 0.85, -0.16, 8.0), &|m| {
        m.hips = 0.44;
        m.turns = [0.0, 0.0, -4.0];
    });
    add(pulls(7.75, 1.20, -0.06, 6.0), &|m| {
        m.hips = 0.45;
        m.wears = Wear::Roll;
    });
    add(pulls(8.75, 1.25, 0.20, 10.0), &|m| {
        m.wears = Wear::Roll;
        m.turns = [6.0, 0.0, -6.0];
    });
    add(pulls(9.70, 1.10, 0.14, 4.0), &|m| {
        m.hands = [[0.08, -0.28, 0.04], [-0.02, -0.32, 0.05]];
        m.turns = [-10.0, 0.0, -4.0];
    });
    add(Man::standing(10.65, 0.95, 105.0), &|m| {
        // Arms folded low.
        m.hands = [[0.13, -0.17, -0.14], [0.14, -0.19, -0.13]];
        m.feet = [[0.02, 0.0, 0.10], [0.0, 0.0, 0.02]];
        m.leans = [-3.0, 0.0];
    });
    add(Man::standing(11.95, 1.15, 100.0), &|m| {
        // The one with the musket before him.
        m.hips = 0.46;
        m.feet = [[0.0, 0.0, 0.22], [0.02, 0.0, 0.24]];
        m.hands = [[0.15, -0.08, -0.10], [0.17, -0.16, -0.10]];
        m.cap = true;
        m.beard = true;
    });
    add(pulls(13.05, 1.25, 0.10, -6.0), &|m| {
        m.faces = 150.0;
        m.feet = [[-0.02, 0.0, 0.02], [-0.20, 0.0, 0.03]];
        m.turns = [10.0, 30.0, 38.0];
        m.hands = [[0.04, -0.33, 0.0], [0.05, -0.32, 0.0]];
        m.wears = Wear::Nothing;
    });
    // The second one.
    add(Man::standing(17.15, 1.15, 140.0), &|m| {
        m.hips = 0.45;
        m.leans = [-6.0, 0.0];
        m.feet = [[0.12, 0.0, 0.05], [-0.10, 0.0, 0.08]];
        m.hands = [[0.13, -0.27, 0.05], [0.12, -0.29, -0.02]];
        m.beard = true;
        m.cap = true;
        m.wears = Wear::Roll;
    });
    add(pulls(18.10, 0.80, -0.02, -14.0), &|m| {
        m.faces = 165.0;
        m.turns = [0.0, 25.0, -24.0];
        m.cap = true;
    });
    add(pulls(18.95, 1.25, 0.0, -4.0), &|m| {
        m.hips = 0.44;
        m.feet = [[0.12, 0.0, 0.02], [-0.12, 0.0, 0.03]];
        m.turns = [0.0, -8.0, -10.0];
        m.hands = [[0.05, -0.32, 0.02], [-0.06, -0.32, 0.0]];
    });
    add(pulls(20.20, 1.30, 0.05, -10.0), &|m| {
        m.hips = 0.44;
        m.feet = [[0.10, 0.0, 0.02], [-0.33, 0.0, 0.04]];
        m.turns = [0.0, 150.0, -4.0];
        m.hands = [[-0.05, -0.31, -0.02], [-0.03, -0.32, 0.0]];
    });
    // The other side.
    for (n, (x, z, back, lean)) in [
        (7.15, -0.90, -0.10, 9.0),
        (8.20, -1.20, 0.16, 12.0),
        (9.20, -1.05, 0.20, 9.0),
        (10.30, -1.20, 0.08, 5.0),
        (11.35, -0.95, 0.20, 10.0),
        (12.50, -1.20, 0.12, 6.0),
        (17.40, -1.10, 0.12, 6.0),
        (18.50, -1.20, 0.18, 10.0),
        (19.60, -1.10, 0.10, 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        add(pulls(x, z, back, lean), &|m| {
            m.wears = [Wear::Band, Wear::Roll, Wear::Nothing][n % 3];
            m.cap = n % 4 == 1;
            m.beard = n % 5 == 2;
            m.turns = [0.0, [0.0, -12.0, 9.0][n % 3], [-5.0, 6.0, 0.0][n % 3]];
        });
    }
    // Two seen from behind, and one in a long cloak, over the one who is carried.
    add(Man::standing(14.10, -0.85, -96.0), &|m| m.hips = 0.47);
    add(Man::standing(15.05, -0.95, -84.0), &|m| m.cap = true);
    add(Man::standing(16.10, -0.85, -120.0), &|m| {
        m.wears = Wear::Cloak;
        m.cap = true;
        m.beard = true;
    });
    all
}

/// Whoever fell and is carried between the groups, his head and one arm down.
fn carried(into: &mut Statue) {
    let mut c = Clay::new(0.20);
    c.chain(&[
        ([13.35, 3.35, 0.95], 0.17),
        ([13.75, 3.10, 1.00], 0.24),
        ([14.25, 2.45, 1.05], 0.31),
        ([14.85, 1.95, 1.10], 0.30),
        ([15.45, 1.80, 1.12], 0.32),
        ([16.10, 2.10, 1.10], 0.40),
        ([16.55, 2.30, 1.02], 0.36),
    ]);
    c.melt(0.12);
    c.chain(&[
        ([14.05, 2.55, 1.32], 0.26),
        ([13.75, 1.75, 1.45], 0.18),
        ([13.80, 1.05, 1.42], 0.12),
    ]);
    c.chain(&[
        ([16.10, 2.25, 1.38], 0.19),
        ([16.02, 1.45, 1.42], 0.14),
        ([16.10, 0.75, 1.40], 0.10),
    ]);
    c.limb([16.10, 0.72, 1.40], [16.14, 0.42, 1.38], 0.11, 0.10);
    into.bodies.push(c);
    let mut head = Clay::new(0.07);
    head.limb([16.52, 2.15, 1.22], [16.46, 1.90, 1.34], 0.17, 0.16);
    head.egg(
        [16.42, 1.60, 1.38],
        Axes::new([0.25, 1.0, 0.0], [0.0, 0.0, 1.0]),
        [0.21, 0.29, 0.20],
    );
    head.limb([16.42, 1.62, 1.56], [16.44, 1.50, 1.63], 0.03, 0.045);
    into.heads.push(head);
}

/// The head and shoulders of the one who goes in the canoe.
fn passenger(into: &mut Statue) {
    let mut m = Man::standing(28.3, 0.0, 180.0);
    m.at[1] = 1.55 - 0.505 * m.tall;
    m.hips = 0.505;
    m.wears = Wear::Cloak;
    m.cap = true;
    m.hands = [[0.12, -0.20, -0.06], [0.12, -0.20, -0.06]];
    m.model(into);
}

/// He bends over the stern, with the rope in coils beside him.
fn pushes(into: &mut Statue) {
    let mut m = Man::standing(36.75, 0.45, 172.0);
    m.hips = 0.33;
    m.leans = [38.0, 0.0];
    m.feet = [[0.02, 0.0, 0.02], [-0.42, 0.0, 0.05]];
    m.turns = [-6.0, 18.0, -30.0];
    m.hands = [[0.16, -0.12, 0.04], [0.02, -0.30, 0.06]];
    m.model(into);
    let mut other = Man::standing(36.9, -0.75, 184.0);
    other.hips = 0.35;
    other.leans = [34.0, 0.0];
    other.feet = [[-0.40, 0.0, 0.04], [0.03, 0.0, 0.02]];
    other.turns = [4.0, 0.0, -18.0];
    other.hands = [[0.15, -0.14, 0.03], [0.17, -0.10, 0.02]];
    other.wears = Wear::Band;
    other.model(into);
    let mut rope = Clay::new(0.05);
    for (n, drop) in [0.55, 0.72, 0.88, 1.02].into_iter().enumerate() {
        let out = 1.34 + 0.02 * n as f64;
        let x = 35.05 - 0.05 * n as f64;
        rope.chain(&[
            ([x, 2.05, out - 0.15], 0.055),
            ([x + 0.02, 1.95 - drop * 0.6, out], 0.055),
            ([x + 0.42, 1.95 - drop, out + 0.02], 0.055),
            ([x + 0.82, 1.95 - drop * 0.6, out], 0.055),
            ([x + 0.88, 2.10, out - 0.2], 0.055),
        ]);
    }
    rope.chain(&[
        ([35.5, 1.0, 1.36], 0.06),
        ([34.8, 0.35, 1.32], 0.06),
        ([33.9, 0.09, 1.30], 0.06),
    ]);
    into.bodies.push(rope);
}

/// The rope from the hands of the last ones to the foot of the canoe.
fn tow() -> Clay {
    let mut c = Clay::new(0.04);
    for z in [1.0, -1.0] {
        c.chain(&[
            ([18.6, 2.05, 1.58 * z], 0.06),
            ([20.3, 1.92, 1.62 * z], 0.06),
            ([21.1, 1.55, 1.50 * z], 0.065),
            ([21.9, 0.80, 1.42 * z], 0.065),
            ([22.8, 0.28, 1.36 * z], 0.065),
            ([24.0, 0.09, 1.32 * z], 0.065),
            ([27.5, 0.06, 1.28 * z], 0.06),
        ]);
    }
    c
}

/// What the groups lean on: the rock left between the two files.
fn cores() -> Vec<Clay> {
    let block = |x: [f64; 2], high: [f64; 2], half: f64| {
        let mut c = Clay::new(0.1);
        let long = x[1] - x[0];
        let up = unit2(high[0] - high[1], long);
        let axes = Axes::new([up[0], up[1], 0.0], [1.0, 0.0, 0.0]);
        let mid = (high[0] + high[1]) / 2.0;
        c.block(
            [(x[0] + x[1]) / 2.0, mid - 1.5, 0.0],
            axes,
            [long / 2.0, 1.5, half],
            0.12,
        );
        c
    };
    vec![
        block([6.9, 9.0], [2.3, 2.7], 0.62),
        block([8.8, 13.4], [2.75, 2.35], 0.62),
        block([13.2, 16.9], [2.0, 1.65], 0.75),
        block([16.7, 20.9], [2.1, 2.45], 0.62),
    ]
}

fn unit2(a: f64, b: f64) -> P2 {
    let l = a.hypot(b);
    [a / l, b / l]
}

/// The canoe: how high its edge is and how wide it is at `t` from the bow to the
/// stern.
fn canoe_at(t: f64) -> (f64, f64) {
    let high = 2.42 - 0.75 * (t / 0.45).min(1.0) * (2.0 - (t / 0.45).min(1.0)) * 0.62
        + 0.10 * ((t - 0.7).max(0.0) / 0.3).powi(2);
    let ends = (1.0 - (2.0 * t - 1.0).abs().powi(6)).max(0.0);
    (high, BEAM * (0.72 + 0.28 * ends))
}

/// The statue without the canoe.
fn statue() -> Statue {
    let mut s = Statue::default();
    for side in [-1.0, 1.0] {
        horse(side, &mut s);
        rider(side, &mut s);
    }
    for m in men() {
        m.model(&mut s);
    }
    carried(&mut s);
    passenger(&mut s);
    pushes(&mut s);
    s
}

/// Every part, without what is hidden inside of another: the bodies and the
/// heads, each in cells of so many metres and so near to the clay.
fn cast(body: P2, head: P2) -> Vec<Cast> {
    let s = statue();
    let (cores, tow) = (cores(), tow());
    let all: Vec<&Clay> = s.bodies.iter().chain(&s.heads).chain(&cores).collect();
    let parts = s
        .bodies
        .iter()
        .map(|c| (c, body))
        .chain(s.heads.iter().map(|c| (c, head)))
        .chain(cores.iter().map(|c| (c, [0.2, body[1]])))
        .chain([(&tow, [0.05, body[1]])]);
    parts
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|(own, [cell, off])| {
            let others = all.iter().copied().filter(|c| !std::ptr::eq(*c, own));
            own.cast(cell).simple(own, off).outside(others, 0.02)
        })
        .collect()
}

/// The floodlights in their cages, along both sides.
fn lamps(s: &mut Stage<'_>) {
    for k in 0..6 {
        let x = -LONG / 2.0 + 3.6 + 7.3 * f64::from(k);
        for side in [-1.0, 1.0] {
            let z = side * (WIDE / 2.0 + 1.5);
            s.cube(
                [x - 0.05, 0.0, z - 0.05],
                [x + 0.05, 0.42, z + 0.05],
                Finish::Dark,
            );
            s.cube(
                [x - 0.30, 0.40, z - 0.22],
                [x + 0.30, 0.92, z + 0.22],
                Finish::Dark,
            );
        }
    }
}

pub fn emit(body: &Body, terrain: &Terrain, near: bool, block: &mut BlockBuilder) {
    let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
    let mut s = Stage::new(Landmark::Bandeiras, (middle, WAY), body.street, near, block);
    if near {
        s.floor(&vec![body.shape.clone()], terrain, Finish::Slabs);
        lamps(&mut s);
    }
    rock(&mut s);
    s.shift([-LONG / 2.0 + BEFORE, HIGH - 0.03]);
    let pieces = if near {
        cast([0.07, 0.036], [0.036, 0.016])
    } else {
        let s = statue();
        let mut all = Clay::default();
        for clay in s.bodies.iter().chain(&s.heads).chain(&cores()) {
            all.with(clay);
        }
        vec![all.cast(0.30).simple(&all, 0.7)]
    };
    for piece in &pieces {
        s.cast(piece, Finish::Figure);
    }
    support(&mut s);
    canoe(&mut s);
    if near {
        // What a car runs into, if it ever gets up there.
        s.solid(
            [[0.3, 0.0, -1.6], [5.6, 0.0, 1.6]],
            [[0.3, 4.6, -1.6], [5.6, 4.6, 1.6]],
        );
        s.solid(
            [[6.6, 0.0, -1.6], [20.6, 0.0, 1.6]],
            [[6.6, 3.9, -1.6], [20.6, 3.9, 1.6]],
        );
        s.solid(
            [[20.6, 0.0, -1.3], [36.5, 0.0, 1.3]],
            [[20.6, 1.9, -1.3], [36.5, 1.9, 1.3]],
        );
    }
}

/// The rock, in two courses of rough blocks.
fn rock(s: &mut Stage<'_>) {
    let ring = |(y, [front, side, back]): (f64, [f64; 3])| -> [P3; 4] {
        let (x0, x1, z) = (-LONG / 2.0 + front, LONG / 2.0 - back, WIDE / 2.0 - side);
        [[x0, y, -z], [x1, y, -z], [x1, y, z], [x0, y, z]]
    };
    for (n, pair) in COURSES.windows(2).enumerate() {
        let (low, high) = (ring(pair[0]), ring(pair[1]));
        for k in 0..4 {
            let j = (k + 1) % 4;
            let out = [
                [0.0, 0.3, -1.0],
                [1.0, 0.3, 0.0],
                [0.0, 0.3, 1.0],
                [-1.0, 0.3, 0.0],
            ][k];
            let finish = if n == 0 { Finish::Rough } else { Finish::Hewn };
            s.quad([low[k], low[j], high[j], high[k]], out, finish);
        }
    }
    let top = ring(COURSES[COURSES.len() - 1]);
    s.quad(top, [0.0, 1.0, 0.0], Finish::Hewn);
    // The plates of polished stone: before the horses and on the two sides.
    let on = |t: f64, z: f64, out: f64| -> P3 {
        let (a, b) = (COURSES[2], COURSES[3]);
        let x = -LONG / 2.0 + a.1[0] + (b.1[0] - a.1[0]) * t;
        [x - out * 0.66, a.0 + (b.0 - a.0) * t + out * 0.75, z]
    };
    let front = [
        on(0.12, -1.35, 0.03),
        on(0.12, 1.35, 0.03),
        on(0.90, 1.35, 0.03),
        on(0.90, -1.35, 0.03),
    ];
    s.quad(front, [-1.0, 0.5, 0.0], Finish::Plate);
    for side in [-1.0, 1.0] {
        let on = |t: f64, x: f64| -> P3 {
            let (a, b) = (COURSES[2], COURSES[3]);
            let z = WIDE / 2.0 - a.1[1] - (b.1[1] - a.1[1]) * t + 0.02;
            [-LONG / 2.0 + x, a.0 + (b.0 - a.0) * t + 0.022, z * side]
        };
        let plate = [on(0.25, 4.3), on(0.25, 6.6), on(0.80, 6.6), on(0.80, 4.3)];
        s.quad(plate, [0.0, 0.5, side], Finish::Hewn);
    }
    for (n, (y, inset)) in COURSES.iter().enumerate().skip(1) {
        if s.near && n != 2 {
            let below = COURSES[n - 1];
            let half = |i: &[f64; 3]| (WIDE / 2.0 - i[1], LONG / 2.0 - i[0].min(i[2]));
            let ((z0, x0), (z1, x1)) = (half(&below.1), half(inset));
            s.solid(
                [[-x0, below.0, -z0], [x0, below.0, z0]],
                [[-x1, *y, -z1], [x1, *y, z1]],
            );
        }
    }
}

/// Between the legs of the horses, narrower to the top.
fn support(s: &mut Stage<'_>) {
    let ring = |y: f64, x: [f64; 2], z: f64| -> [P3; 4] {
        [[x[0], y, -z], [x[1], y, -z], [x[1], y, z], [x[0], y, z]]
    };
    let (low, high) = (ring(-0.1, [0.75, 4.7], 1.28), ring(2.25, [1.35, 4.5], 0.92));
    for k in 0..4 {
        let j = (k + 1) % 4;
        let out = [
            [0.0, 0.2, -1.0],
            [1.0, 0.2, 0.0],
            [0.0, 0.2, 1.0],
            [-1.0, 0.2, 0.0],
        ][k];
        s.quad([low[k], low[j], high[j], high[k]], out, Finish::Hewn);
    }
    s.quad(high, [0.0, 1.0, 0.0], Finish::Hewn);
}

/// The hull, in courses of stone that follow it, and the hollow inside.
fn canoe(s: &mut Stage<'_>) {
    const ALONG: usize = 30;
    const ROUND: usize = 7;
    let at = |i: usize, j: usize, side: f64| -> P3 {
        let t = i as f64 / ALONG as f64;
        let (high, wide) = canoe_at(t);
        let v = j as f64 / ROUND as f64;
        // Fullest at two thirds of its height, and drawn in at the foot.
        let bulge =
            1.0 - 0.30 * (1.0 - v / 0.66).max(0.0).powi(2) - 0.05 * ((v - 0.66).max(0.0) / 0.34);
        let x = CANOE[0] + (CANOE[1] - CANOE[0]) * t;
        [x, high * v, side * wide * bulge]
    };
    let rim = 0.20;
    for i in 0..ALONG {
        for side in [-1.0, 1.0] {
            for j in 0..ROUND {
                let corners = [
                    at(i, j, side),
                    at(i + 1, j, side),
                    at(i + 1, j + 1, side),
                    at(i, j + 1, side),
                ];
                s.quad(corners, [0.0, 0.1, side], Finish::Hull);
            }
            let (a, b) = (at(i, ROUND, side), at(i + 1, ROUND, side));
            let inner = |p: P3, down: f64| [p[0], p[1] - down, p[2] - side * rim];
            s.quad(
                [a, b, inner(b, 0.0), inner(a, 0.0)],
                [0.0, 1.0, 0.0],
                Finish::Hull,
            );
            s.quad(
                [inner(a, 0.0), inner(b, 0.0), inner(b, 0.8), inner(a, 0.8)],
                [0.0, 0.0, -side],
                Finish::Hull,
            );
        }
        let floor = |i: usize, side: f64| {
            let p = at(i, ROUND, side);
            [p[0], p[1] - 0.6, p[2]]
        };
        s.quad(
            [
                floor(i, -1.0),
                floor(i + 1, -1.0),
                floor(i + 1, 1.0),
                floor(i, 1.0),
            ],
            [0.0, 1.0, 0.0],
            Finish::Hull,
        );
    }
    for (i, out) in [(0, -1.0), (ALONG, 1.0)] {
        for j in 0..ROUND {
            let (a, b, c, d) = (
                at(i, j, -1.0),
                at(i, j, 1.0),
                at(i, j + 1, 1.0),
                at(i, j + 1, -1.0),
            );
            s.quad([a, b, c, d], [out, 0.0, 0.0], Finish::Hull);
        }
    }
    // The chain that holds it, cut in relief on both sides.
    for side in [-1.0, 1.0] {
        let mut links = Clay::new(0.02);
        let x = CANOE[0] + 2.95;
        for k in 0..11 {
            let t = (x - CANOE[0]) / (CANOE[1] - CANOE[0]);
            let (high, wide) = canoe_at(t);
            let v = (k as f64 + 0.5) / 11.0;
            let bulge = 1.0 - 0.30 * (1.0 - v / 0.66).max(0.0).powi(2);
            let axes = Axes::STRAIGHT;
            let half = if k % 2 == 0 {
                [0.075, 0.115, 0.05]
            } else {
                [0.035, 0.12, 0.075]
            };
            links.block([x, high * v, side * wide * bulge], axes, half, 0.03);
        }
        if s.near {
            s.cast(&links.cast(0.05), Finish::Dark);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_statue_is_as_large_as_the_real_one() {
        let s = statue();
        let casts: Vec<Cast> = s
            .bodies
            .iter()
            .chain(&s.heads)
            .map(|c| c.cast(0.2))
            .collect();
        let span = |axis: usize| {
            let all = casts
                .iter()
                .flat_map(|c| c.points.iter().map(move |p| p[axis]));
            let (low, high) = all.fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
            high - low
        };
        // 40 by 7 by 8 m with the rock, which adds two and a half to the height.
        assert!((38.0..42.0).contains(&span(0)), "{}", span(0));
        assert!((5.0..6.2).contains(&(span(1) - 0.4)), "{}", span(1));
        assert!(span(2) < WIDE - 2.0, "{}", span(2));
    }
}
