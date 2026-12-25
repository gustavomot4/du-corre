//! How each surface is made, point by point. `u` and `v` go from 0 to 1 across
//! and up the sheet; heights are metres.

use crate::noise::{cell, hash, mix, noise, smoothstep};

/// One point of a surface.
pub struct Point {
    pub height_m: f32,
    /// How light it is, around 1.
    pub tone: f32,
    /// 1 on the material itself; 0 in its joints, its cracks and its holes.
    pub body: f32,
}

const MM: f32 = 0.001;

/// Around zero, for heights and tones that go both ways.
fn wave(u: f32, v: f32, cells: i32, seed: u32) -> f32 {
    noise(u, v, [cells, cells], seed) * 2.0 - 1.0
}

/// Cracks as thin as a hair, here and there: 1 on the crack.
fn hairs(u: f32, v: f32, cells: i32, width: f32, seed: u32) -> f32 {
    let (wide, fine) = (0.045 / cells as f32, 0.012 / cells as f32);
    let (a, b) = (
        u + wide * wave(u, v, cells * 5, seed + 10) + fine * wave(u, v, cells * 26, seed + 12),
        v + wide * wave(u, v, cells * 5, seed + 11) + fine * wave(u, v, cells * 26, seed + 13),
    );
    let there = smoothstep(0.50, 0.66, noise(u, v, [cells * 2, cells * 2], seed + 14));
    there * (1.0 - smoothstep(width * 0.4, width, cell(a, b, cells, 0.9, seed).border))
}

/// Holes left by bubbles of air, of every size up to `size` of a cell: 1 inside.
fn bubbles(u: f32, v: f32, cells: i32, size: f32, share: f32, seed: u32) -> f32 {
    let c = cell(u, v, cells, 1.0, seed);
    // The lucky ones are many and small; few are big.
    let luck = (c.luck / share).min(1.0);
    let r = size * (0.22 + 0.78 * (1.0 - luck).powi(3));
    (1.0 - smoothstep(r * 0.55, r, c.middle)) * smoothstep(share, share * 0.98, c.luck)
}

/// Smooth render under many coats of paint.
pub fn paint(u: f32, v: f32) -> Point {
    let peel = wave(u, v, 210, 1);
    let trowel = wave(u, v, 9, 2) + 0.6 * wave(u, v, 21, 3) + 0.25 * wave(u, v, 55, 7);
    let hair = hairs(u, v, 2, 0.0024, 4);
    // Where a bubble of paint fell off.
    let blot = noise(u, v, [19, 19], 5) + 0.10 * wave(u, v, 70, 6) + 0.05 * wave(u, v, 190, 9);
    let chip = smoothstep(0.80, 0.815, blot);
    Point {
        height_m: MM * (0.25 * peel + 1.6 * trowel - 0.9 * hair - 0.5 * chip),
        tone: (1.0 + 0.04 * peel + 0.05 * wave(u, v, 34, 8))
            * (1.0 - 0.34 * hair)
            * (1.0 - 0.14 * chip),
        body: 1.0 - hair.max(chip),
    }
}

/// Render scratched downwards with a float, the finish of half of the city: sand
/// all over, and the marks of the stones that the float dragged.
pub fn scratched(u: f32, v: f32) -> Point {
    let lean = u + 0.0016 * wave(u, v, 20, 20) + 0.0008 * wave(u, v, 90, 25);
    let drag = noise(lean, v, [210, 38], 21);
    let deep = smoothstep(0.66, 0.84, noise(lean, v, [150, 30], 22));
    let grit = noise(u, v, [330, 330], 23) * 0.6 + noise(u, v, [170, 170], 26) * 0.4;
    Point {
        height_m: MM * (1.0 * drag + 1.5 * grit - 1.5 * deep + 1.1 * wave(u, v, 9, 24)),
        tone: (0.80 + 0.14 * drag + 0.26 * grit) * (1.0 - 0.20 * deep),
        body: 1.0 - deep,
    }
}

/// What a wall of pieces laid in courses has in common.
struct Course {
    /// Distance to the edge of the piece, m, negative inside it.
    edge_m: f32,
    /// From the middle of the piece, m.
    from: [f32; 2],
    luck: [f32; 3],
}

fn course(u: f32, v: f32, count: [i32; 2], piece_m: [f32; 2], joint_m: f32, seed: u32) -> Course {
    let y = v * count[1] as f32;
    let row = y.floor() as i32;
    let x = u * count[0] as f32 + 0.5 * row.rem_euclid(2) as f32;
    let column = (x.floor() as i32).rem_euclid(count[0]);
    let row = row.rem_euclid(count[1]);
    let from = [
        (x.fract() - 0.5) * piece_m[0],
        (y.fract() - 0.5) * piece_m[1],
    ];
    let luck = [1, 2, 3].map(|s| hash(column, row, seed + s));
    // Nobody lays them quite straight, and the corners are round.
    let half = [
        (piece_m[0] - joint_m) * 0.5 - 0.0015 * luck[0],
        (piece_m[1] - joint_m) * 0.5 - 0.0012 * luck[1],
    ];
    const ROUND_M: f32 = 0.004;
    let out = [
        from[0].abs() - half[0] + ROUND_M,
        from[1].abs() - half[1] + ROUND_M,
    ];
    let edge_m = out[0].max(0.0).hypot(out[1].max(0.0)) + out[0].max(out[1]).min(0.0) - ROUND_M;
    Course { edge_m, from, luck }
}

/// Solid clay bricks of 23 by 7.5 cm with the mortar raked.
pub fn brick(u: f32, v: f32) -> Point {
    let c = course(u, v, [8, 24], [0.23, 0.075], 0.011, 30);
    let rough = wave(u, v, 420, 34);
    let lump = wave(u, v, 95, 35);
    let bite = smoothstep(0.72, 0.9, noise(u, v, [70, 70], 36));
    let d = c.edge_m + 0.0014 * lump + 0.0045 * bite;
    let face = 1.0 - smoothstep(-0.0022, 0.0014, d);
    let sand = noise(u, v, [500, 500], 37);
    let tilt = (c.luck[1] - 0.5) * 0.022 * c.from[0] + (c.luck[2] - 0.5) * 0.04 * c.from[1];
    let burnt = smoothstep(0.90, 0.94, c.luck[2]);
    let pit = smoothstep(0.80, 0.90, noise(u, v, [230, 230], 38));
    let clay = (0.80 + 0.40 * c.luck[0])
        * (1.0 + 0.09 * rough + 0.10 * lump)
        * (1.0 - 0.38 * burnt)
        * (1.0 - 0.25 * pit);
    Point {
        height_m: mix(
            MM * (1.4 * sand + 0.8 * lump),
            MM * (6.5 + 0.35 * rough + 0.7 * lump - 1.2 * pit) + tilt,
            face,
        ),
        tone: mix(0.86 + 0.26 * sand, clay, face) * (1.0 - 0.30 * smoothstep(0.004, 0.0, d.abs())),
        body: face,
    }
}

/// Hollow concrete blocks of 40 by 20 cm, never rendered.
pub fn block(u: f32, v: f32) -> Point {
    let c = course(u, v, [4, 8], [0.40, 0.20], 0.011, 50);
    let d = c.edge_m + 0.0012 * wave(u, v, 90, 54);
    let face = 1.0 - smoothstep(-0.003, 0.0018, d);
    let grit = noise(u, v, [330, 330], 55);
    let open = bubbles(u, v, 170, 0.62, 0.62, 56).max(0.8 * bubbles(u, v, 330, 0.6, 0.4, 58));
    // The mortar was squeezed out and never cleaned off here and there.
    let squeezed = smoothstep(0.55, 0.75, noise(u, v, [15, 31], 57))
        * (1.0 - smoothstep(0.004, 0.016, d.abs()));
    Point {
        height_m: MM * (mix(1.2, 5.0, face) + 0.9 * grit - 2.0 * open * face + 2.6 * squeezed),
        tone: mix(0.98, 0.90 + 0.20 * c.luck[0], face)
            * (0.90 + 0.18 * grit)
            * (1.0 - 0.42 * open * face)
            * (1.0 - 0.18 * smoothstep(0.004, 0.0, d.abs())),
        body: face * (1.0 - 0.5 * open),
    }
}

/// Tiles a side in the sheet of `tile`.
pub const TILES: i32 = 16;

/// Glazed tile, `TILES` of them a side: the shader says how big they are. Heights
/// are for tiles of 5 cm.
pub fn tile(u: f32, v: f32) -> Point {
    const SIZE_M: f32 = 0.05;
    let (x, y) = (u * TILES as f32, v * TILES as f32);
    let (i, j) = (
        (x.floor() as i32).rem_euclid(TILES),
        (y.floor() as i32).rem_euclid(TILES),
    );
    let q = [x.fract() - 0.5, y.fract() - 0.5];
    let luck = [1, 2, 3, 4].map(|s| hash(i, j, 70 + s));
    let half = 0.458 - 0.012 * luck[0];
    const ROUND: f32 = 0.05;
    let out = [q[0].abs() - half + ROUND, q[1].abs() - half + ROUND];
    let d = out[0].max(0.0).hypot(out[1].max(0.0)) + out[0].max(out[1]).min(0.0) - ROUND;
    let face = 1.0 - smoothstep(-0.02, 0.012, d);
    let pillow = -0.018 * smoothstep(-0.11, 0.0, d);
    let tilt = (luck[1] - 0.5) * 0.030 * q[0] + (luck[2] - 0.5) * 0.030 * q[1];
    let glaze = 0.0022 * wave(u, v, 64, 75);
    let grout = noise(u, v, [300, 300], 76);
    // One in seventy lost its glaze.
    let bald = smoothstep(0.985, 0.987, luck[3]);
    Point {
        height_m: SIZE_M * mix(-0.055 + 0.012 * grout, pillow + tilt + glaze, face),
        tone: mix(
            0.80 + 0.30 * grout,
            (0.92 + 0.16 * luck[0]) * (1.0 - 0.28 * bald),
            face,
        ),
        body: face * (1.0 - 0.6 * bald),
    }
}

/// Concrete as the boards left it, 15 cm each, with the holes of the ties.
pub fn boards(u: f32, v: f32) -> Point {
    const BOARDS: i32 = 16;
    let y = v * BOARDS as f32;
    let row = (y.floor() as i32).rem_euclid(BOARDS);
    let luck = [1, 2, 3].map(|s| hash(row, 0, 90 + s));
    let from_edge_m = (0.5 - (y.fract() - 0.5).abs()) * 0.15;
    let run = (u + luck[1]).fract();
    let end_m = run.min(1.0 - run) * 2.4;
    let lean = v + 0.0016 * wave(u, v, 11, 94);
    let grain = noise(u + luck[2], lean, [15, 380], 95);
    let streak = noise(u + luck[2], lean, [6, 96], 96);
    // Grout ran into the gaps between the boards and stayed as a lip.
    let lip = (1.0 - smoothstep(0.0, 0.0035, from_edge_m)).max(1.0 - smoothstep(0.0, 0.003, end_m));
    let bubble = cell(u, v, 70, 1.0, 97);
    let hole = (1.0 - smoothstep(0.07, 0.16, bubble.middle / (0.4 + bubble.luck)))
        * smoothstep(0.78, 0.82, bubble.luck);
    let tie = [
        ((u * 2.0).fract() - 0.5) * 1.2,
        ((v * 2.0).fract() - 0.5) * 1.2,
    ];
    let tie = 1.0 - smoothstep(0.011, 0.014, tie[0].hypot(tie[1]));
    // Gravel shows where the mix did not fill the form.
    let nest = smoothstep(0.84, 0.94, noise(u, v, [7, 16], 98))
        * smoothstep(0.35, 0.6, noise(u, v, [130, 130], 99));
    let dark = hole.max(tie).max(0.35 * nest);
    Point {
        height_m: MM
            * (1.6 * (luck[0] - 0.5) + 0.7 * grain + 0.7 * streak + 1.5 * lip
                - 2.6 * hole
                - 9.0 * tie
                - 2.4 * nest),
        tone: (0.92 + 0.16 * luck[0])
            * (0.92 + 0.10 * grain + 0.08 * streak)
            * (1.0 + 0.05 * wave(u, v, 13, 100))
            * (1.0 - 0.10 * lip)
            * (1.0 - 0.52 * dark),
        body: 1.0 - dark,
    }
}

/// Polished granite: grains of three stones.
pub fn granite(u: f32, v: f32) -> Point {
    let bend = 0.0012;
    let c = cell(
        u + bend * wave(u, v, 300, 110),
        v + bend * wave(u, v, 300, 111),
        190,
        1.0,
        112,
    );
    let small = cell(u, v, 330, 1.0, 113);
    let mica = smoothstep(0.80, 0.84, c.luck).max(0.7 * smoothstep(0.90, 0.92, small.luck));
    let pale = smoothstep(0.42, 0.38, c.luck);
    Point {
        height_m: MM * (0.03 * wave(u, v, 210, 114) + 0.25 * wave(u, v, 6, 115) - 0.05 * mica),
        tone: (0.90 + 0.34 * pale + 0.12 * (small.luck - 0.5)) * (1.0 - 0.58 * mica),
        body: 1.0 - 0.5 * mica,
    }
}

/// Moves a point so that round pebbles come out broken by the crusher.
fn crushed(u: f32, v: f32, by: f32, seed: u32) -> (f32, f32) {
    (
        u + by * (wave(u, v, 260, seed) + 0.5 * wave(u, v, 480, seed + 2)),
        v + by * (wave(u, v, 260, seed + 1) + 0.5 * wave(u, v, 480, seed + 3)),
    )
}

/// Dome of a pebble that sticks out, 0..1.
fn dome(middle: f32, size: f32) -> f32 {
    (1.0 - (middle / size).powi(2)).max(0.0).sqrt()
}

/// Dust, rubber and drops of oil, from a hand to a finger across.
fn mottled(u: f32, v: f32, seed: u32) -> f32 {
    1.0 + 0.09 * wave(u, v, 13, seed)
        + 0.08 * wave(u, v, 34, seed + 1)
        + 0.07 * wave(u, v, 90, seed + 2)
}

/// Asphalt with its binder: small stones, most of them still under the tar.
pub fn asphalt(u: f32, v: f32) -> Point {
    let (a, b) = crushed(u, v, 0.0011, 125);
    let c = cell(a, b, 190, 1.0, 120);
    let small = cell(a, b, 420, 1.0, 121);
    let own = |s: u32| hash((c.luck * 65536.0) as i32, 7, s);
    let stone = dome(c.middle, 0.24 + 0.42 * own(126));
    let fill = dome(small.middle, 0.30 + 0.35 * small.luck);
    let tar = noise(u, v, [70, 70], 122);
    let bare = smoothstep(0.50, 0.80, own(123) + 0.6 * (tar - 0.5));
    let shown = smoothstep(0.10, 0.55, stone);
    Point {
        height_m: MM * (1.5 * stone.min(0.85) + 0.8 * fill * (1.0 - stone) + 0.7 * tar),
        tone: mix(
            0.66 + 0.30 * fill * small.luck,
            0.86 + 0.95 * bare * (0.25 + 0.75 * own(124)),
            shown,
        ) * mottled(u, v, 127),
        body: shown,
    }
}

/// The same after twenty years of tyres: the tar is gone from the top, the stones
/// stand out and some of them left.
pub fn worn(u: f32, v: f32) -> Point {
    let (a, b) = crushed(u, v, 0.0018, 135);
    let c = cell(a, b, 125, 1.0, 130);
    let small = cell(a, b, 330, 1.0, 131);
    let own = |s: u32| hash((c.luck * 65536.0) as i32, 11, s);
    let gone = smoothstep(0.93, 0.94, own(136));
    let stone = dome(c.middle, 0.22 + 0.46 * own(134)) * (1.0 - gone);
    let fill = dome(small.middle, 0.28 + 0.38 * small.luck);
    let shown = smoothstep(0.10, 0.50, stone);
    let kind = own(132);
    let grey = 0.88 + 1.05 * kind.powi(4) + 0.10 * wave(u, v, 420, 133);
    let between = 0.60 + 0.52 * fill * small.luck;
    Point {
        // Tyres cut the tops flat.
        height_m: MM
            * (2.6 * stone.min(0.70) + 1.2 * fill * (1.0 - stone)
                - 2.0 * gone * dome(c.middle, 0.5)),
        tone: mix(between, grey, shown)
            * (1.0 - 0.35 * gone * dome(c.middle, 0.6))
            * mottled(u, v, 137),
        body: shown,
    }
}

/// A road that water got into: pieces the size of a hand, each settled its way.
pub fn cracks(u: f32, v: f32) -> Point {
    let bend = |s: u32| 0.0042 * wave(u, v, 60, 140 + s) + 0.0014 * wave(u, v, 260, 142 + s);
    let (a, b) = (u + bend(0), v + bend(1));
    let big = cell(a, b, 23, 0.95, 146);
    let small = cell(a, b, 52, 0.95, 147);
    let edge_m = big.border * 4.0 / 23.0;
    let inner_m = small.border * 4.0 / 52.0;
    let broken = smoothstep(0.45, 0.65, noise(u, v, [12, 12], 148));
    let wide = 0.005 + 0.006 * noise(u, v, [40, 40], 149);
    let main = 1.0 - smoothstep(wide * 0.35, wide, edge_m);
    let fine = broken * (1.0 - smoothstep(0.0015, 0.0055, inner_m));
    let open = main.max(0.8 * fine);
    // The rims crumble.
    let crumb = (1.0 - smoothstep(0.0, 0.022, edge_m)) * noise(u, v, [330, 330], 150);
    let tilt = (big.luck - 0.5) * 0.05 * big.from[0] + (small.luck - 0.5) * 0.02 * big.from[1];
    Point {
        height_m: MM * (-6.0 * open - 2.2 * crumb) + tilt * 4.0 / 23.0,
        tone: (1.04 - 0.16 * big.luck + 0.10 * crumb) * (1.0 - 0.72 * open),
        body: 1.0 - open,
    }
}

/// Cement floated by hand and swept with a broom.
pub fn cement(u: f32, v: f32) -> Point {
    let broom = noise(u + 0.003 * wave(u, v, 12, 160), v, [340, 11], 161);
    let sand = noise(u, v, [420, 420], 162);
    let pit = bubbles(u, v, 90, 0.26, 0.30, 163);
    let hair = hairs(u, v, 2, 0.0026, 164);
    // Stones show where the skin of the cement wore off.
    let bare = smoothstep(
        0.56,
        0.74,
        noise(u, v, [17, 17], 165) + 0.10 * wave(u, v, 90, 166),
    );
    let gravel = cell(u, v, 150, 0.95, 167);
    let stone = bare * smoothstep(0.1, 0.5, dome(gravel.middle, 0.55));
    Point {
        height_m: MM
            * (0.45 * broom * (1.0 - bare) + 0.35 * sand + 0.9 * stone - 1.6 * pit - 1.8 * hair
                + 0.8 * wave(u, v, 10, 168)),
        tone: (0.90 + 0.09 * broom + 0.09 * sand + 0.20 * stone * (gravel.luck - 0.4))
            * (1.0 - 0.32 * pit)
            * (1.0 - 0.45 * hair),
        body: 1.0 - pit.max(hair),
    }
}

/// Where a road split into slabs of a few metres. `height_m` is how far the nearest
/// crack is, `tone` how wide it opened there and `body` how thick its tar is.
pub fn splits(u: f32, v: f32) -> Point {
    const SLABS: i32 = 3;
    // Bent by the metre, by the hand and by the stones, m.
    let bend = |s: u32| {
        0.30 * wave(u, v, 11, 170 + s)
            + 0.065 * wave(u, v, 60, 172 + s)
            + 0.018 * wave(u, v, 270, 174 + s)
    };
    let slab = cell(u + bend(0) / 12.0, v + bend(1) / 12.0, SLABS, 0.95, 176);
    Point {
        height_m: slab.border * 12.0 / SLABS as f32,
        tone: noise(u, v, [16, 16], 177),
        body: noise(u, v, [24, 24], 178),
    }
}
