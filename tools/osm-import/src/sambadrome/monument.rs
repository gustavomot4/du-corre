//! The Monumental, the tall stand by the river: two tiers one over the other,
//! the upper one on ten curved ribs, and behind them the walks and the flights
//! of steps of beige concrete that everybody sees from the expressway.

use super::shapes::Site;
use super::stands::Tier;
use crate::autodrome::kit::{Part, Tone, look};
use crate::geo::P2;

/// Heights of the walks.
const LOW_M: f64 = 4.9;
const HIGH_M: f64 = 9.4;
const RAIL_M: f64 = 1.15;
/// The upper tier over its ribs.
const TIER: P2 = [318.0, 402.0];
const BAYS: u32 = 9;
const MIDDLE: f64 = 360.0;

const LOWER: Tier = Tier {
    u: [300.0, 420.0],
    side: 1.0,
    front: 14.9,
    depth: 8.0,
    first: 3.0,
    riser: 0.28,
    chairs: true,
};

fn beige() -> [u8; 4] {
    look(Part::Concrete, 0, Tone::Beige)
}

fn grey() -> [u8; 4] {
    look(Part::Concrete, 0, Tone::Grey)
}

pub fn build(site: &mut Site) {
    lower(site);
    upper(site);
    walks(site);
    steps(site);
    tower(site);
    masts(site);
    // Closed below: a car finds the front, the ends and the walls of the back.
    let stops: [[P2; 2]; 9] = [
        [[296.0, 13.3], [424.0, 13.3]],
        [[300.0, 13.3], [300.0, 23.0]],
        [[420.0, 13.3], [420.0, 23.0]],
        [[306.0, 23.0], [306.0, 34.0]],
        [[414.0, 23.0], [414.0, 34.0]],
        [[300.0, 23.0], [306.0, 23.0]],
        [[414.0, 23.0], [420.0, 23.0]],
        [[306.0, 34.0], [414.0, 34.0]],
        [[354.0, 58.8], [366.0, 58.8]],
    ];
    for [a, b] in stops {
        site.stop(a, b, 6.0);
    }
}

fn lower(site: &mut Site) {
    let behind = Tier {
        u: [306.0, 414.0],
        front: LOWER.front + LOWER.depth,
        first: LOWER.top(),
        depth: 10.4,
        ..LOWER
    };
    site.kit.far = true;
    // The long box before the first row, with its white edge.
    site.block([296.0, 424.0], [13.3, 14.9], [0.0, 3.0], beige());
    let edge = look(Part::Paint, 0, Tone::White);
    site.block([296.0, 424.0], [13.24, 13.3], [2.55, 3.95], edge);
    for tier in [LOWER, behind] {
        tier.seat(site);
        let [a, b] = tier.u;
        for (end, inner) in [(a, a + 4.0), (b, b - 4.0)] {
            let back = tier.front + tier.depth;
            let q = [
                [end, tier.front, 0.0],
                [end, back, 0.0],
                [end, back, tier.top() + 1.0],
                [end, tier.front, tier.first + 1.0],
            ];
            site.panel(q, [inner, tier.front, 1.0], beige(), [0.0, 0.0]);
        }
    }
    let back = behind.front + behind.depth;
    site.block([306.0, 414.0], [back, back + 0.25], [0.0, HIGH_M], beige());
    for (a, b) in [(300.0, 306.0), (414.0, 420.0)] {
        let v = LOWER.front + LOWER.depth;
        site.block([a, b], [v, v + 0.25], [0.0, LOWER.top() + 1.0], beige());
    }
    site.kit.far = false;
}

fn upper(site: &mut Site) {
    let foot = Tier {
        u: [312.0, 408.0],
        side: 1.0,
        front: 35.2,
        depth: 5.6,
        first: 10.6,
        riser: 0.42,
        chairs: false,
    };
    let head = Tier {
        u: TIER,
        front: foot.front + foot.depth,
        first: foot.top(),
        depth: 12.0,
        ..foot
    };
    let white = look(Part::Paint, 0, Tone::White);
    site.kit.far = true;
    let front = [
        [foot.u[0], foot.front, HIGH_M],
        [foot.u[1], foot.front, HIGH_M],
        [foot.u[1], foot.front, foot.first + 0.9],
        [foot.u[0], foot.front, foot.first + 0.9],
    ];
    site.panel(front, [MIDDLE, 45.0, 10.0], beige(), [0.0, 0.0]);
    for tier in [foot, head] {
        tier.seat(site);
        tier.soffit(site, 0.0);
    }
    site.kit.far = true;
    head.parapet(site);
    // The wings, lower than the middle.
    for u in [[foot.u[0], TIER[0]], [TIER[1], foot.u[1]]] {
        let back = foot.front + foot.depth;
        let w = [foot.top() - 0.75, foot.top() + 1.0];
        site.block(u, [back, back + 0.22], w, beige());
    }
    // The white profile of the ends.
    let over = |tier: &Tier, v: f64| tier.height(v - tier.front);
    let (a, m, z) = (foot.front, head.front, head.front + head.depth);
    for (end, out) in [(TIER[0], -1.0), (TIER[1], 1.0)] {
        let u = [end, end + out * 0.35];
        let u = [u[0].min(u[1]), u[0].max(u[1])];
        let outer = [
            [a, over(&foot, a) + 1.0],
            [m, over(&foot, m) + 1.0],
            [m + 6.0, over(&head, m + 6.0) + 1.0],
            [z + 0.25, head.top() + 1.1],
        ];
        let inner = [
            [a, over(&foot, a) - 0.7],
            [m, over(&foot, m) - 0.7],
            [m + 6.0, over(&head, m + 6.0) - 0.7],
            [z + 0.25, head.top() - 0.8],
        ];
        site.rib(u, &inner, &outer, white);
    }
    // Ribs: a leg that opens under the steps, forward as an arch and back as a
    // bracket.
    let sof = |v: f64| over(&head, v) - 0.45;
    let front_in = [[43.6, HIGH_M], [43.6, 10.9], [43.0, 12.1], [41.4, 12.9]];
    let front_out = [
        [44.9, HIGH_M],
        [44.9, 11.4],
        [44.4, sof(44.4)],
        [41.4, sof(41.4)],
    ];
    let back_in = [
        [43.6, HIGH_M],
        [43.7, 12.0],
        [44.8, sof(44.8)],
        [47.0, sof(47.0)],
        [52.3, sof(52.3)],
    ];
    let back_out = [
        [44.9, HIGH_M],
        [45.3, 12.0],
        [46.7, 14.2],
        [49.0, 16.0],
        [53.0, head.top() - 0.7],
    ];
    let mut at = Vec::new();
    for k in 0..=BAYS {
        let u = TIER[0] + (TIER[1] - TIER[0]) * f64::from(k) / f64::from(BAYS);
        at.push(u);
        let thick = [u - 0.32, u + 0.32];
        let tone = if k == 0 || k == BAYS { white } else { grey() };
        site.rib(thick, &front_in, &front_out, tone);
        site.rib(thick, &back_in, &back_out, tone);
    }
    site.kit.far = false;
    // Thin crosses of steel in two of the bays.
    let steel = look(Part::Steel, 0, Tone::Silver);
    for k in [1usize, 4, 7] {
        let (a, b) = (at[k], at[k + 1]);
        for (low, high) in [(a, b), (b, a)] {
            site.tube([low, 44.3, HIGH_M], [high, 45.6, 13.4], 0.07, 4, steel);
        }
    }
}

/// A walk with a rail of concrete around, on round columns.
fn walks(site: &mut Site) {
    let floor = look(Part::Floor, 0, Tone::Grey);
    site.kit.far = true;
    let decks: [(P2, P2, f64); 2] = [
        ([306.0, 414.0], [33.4, 52.2], HIGH_M),
        ([312.0, 408.0], [40.0, 56.6], LOW_M),
    ];
    for (u, v, w) in decks {
        site.block(u, v, [w - 0.55, w], floor);
        site.block(u, [v[1], v[1] + 0.2], [w - 0.75, w + RAIL_M], beige());
        for end in u {
            let out = if end < MIDDLE {
                [end - 0.2, end]
            } else {
                [end, end + 0.2]
            };
            site.block(out, [v[0], v[1] + 0.2], [w - 0.75, w + RAIL_M], beige());
        }
    }
    // Shops and toilets on the ground and over it, half in the dark.
    let room = look(Part::Concrete, 0, Tone::Charcoal);
    for (u, v, w) in [
        ([318.0, 402.0], 46.0, [0.0, LOW_M - 0.5]),
        ([318.0, 402.0], 47.0, [LOW_M, HIGH_M - 0.5]),
    ] {
        site.block(u, [v - 0.2, v], w, room);
    }
    site.kit.far = false;
    let lit = look(Part::Paint, 1, Tone::Bright);
    for k in 0..12 {
        let u = 316.0 + f64::from(k) * 8.0;
        for v in [41.0, 50.6] {
            site.tube([u, v, 0.0], [u, v, HIGH_M - 0.5], 0.34, 8, grey());
            site.stop([u - 0.4, v], [u + 0.4, v], 3.0);
        }
        for w in [LOW_M, HIGH_M] {
            site.block([u + 3.2, u + 4.8], [48.6, 48.8], [w - 0.68, w - 0.56], lit);
        }
        if k % 2 == 1 {
            let shut = look(
                Part::Shutter,
                0,
                [Tone::Green, Tone::Yellow, Tone::Navy][k as usize / 2 % 3],
            );
            site.block([u + 2.0, u + 6.0], [46.0, 46.08], [0.1, 2.7], shut);
        }
    }
}

/// Four flights on each side, up along the back, with rails as thick as walls.
fn steps(site: &mut Site) {
    let tread = look(Part::Steps, 0, Tone::Grey);
    for side in [-1.0, 1.0] {
        let u = |m: f64| MIDDLE + side * m;
        // From the ground to the first landing, and from there to the walk.
        let flights: [(P2, P2, P2); 2] = [
            ([36.0, 25.5], [0.0, LOW_M], [59.8, 63.2]),
            ([25.5, 37.5], [LOW_M, HIGH_M], [52.6, 56.2]),
        ];
        for (us, ws, v) in flights {
            let (a, b) = (u(us[0]), u(us[1]));
            let line = |up: f64| [[a, ws[0] + up], [b, ws[1] + up]];
            site.kit.far = true;
            site.flight(v, &line(-0.45), &line(0.0), tread);
            for edge in [v[0], v[1]] {
                let thick = [edge - 0.12, edge + 0.12];
                site.flight(thick, &line(-0.6), &line(RAIL_M), beige());
            }
            site.kit.far = false;
        }
        // The landing.
        let u = [u(18.0), u(30.0)];
        let u = [u[0].min(u[1]), u[0].max(u[1])];
        site.kit.far = true;
        site.block(
            u,
            [56.6, 63.4],
            [LOW_M - 0.55, LOW_M],
            look(Part::Floor, 0, Tone::Grey),
        );
        site.block(u, [63.4, 63.6], [LOW_M - 0.75, LOW_M + RAIL_M], beige());
        for end in u {
            let near = (end - MIDDLE).abs() < 20.0;
            if near {
                let edge = [end - 0.1, end + 0.1];
                site.block(edge, [56.6, 63.6], [LOW_M - 0.75, LOW_M + RAIL_M], beige());
            }
            site.block(
                [end.min(end + side * 0.0) - 0.4, end + 0.4],
                [61.6, 62.4],
                [0.0, LOW_M - 0.5],
                beige(),
            );
        }
        site.kit.far = false;
        site.stop([u[0], 59.5], [u[1], 59.5], 3.0);
        site.stop([u[0], 63.4], [u[1], 63.4], 3.0);
    }
}

/// The lifts, in the middle.
fn tower(site: &mut Site) {
    site.kit.far = true;
    site.block([354.0, 366.0], [52.4, 58.8], [0.0, 7.2], beige());
    site.block([356.5, 363.5], [52.4, 58.4], [7.2, 14.4], beige());
    let dark = look(Part::Concrete, 0, Tone::Grey);
    // Its roof leans.
    let roof = [
        [356.1, 52.0, 15.6],
        [363.9, 52.0, 15.6],
        [363.9, 58.8, 14.4],
        [356.1, 58.8, 14.4],
    ];
    site.panel(roof, [360.0, 55.0, 2.0], dark, [0.0, 1.0]);
    site.rib(
        [356.5, 363.5],
        &[[52.4, 14.4], [58.4, 14.4]],
        &[[52.4, 15.5], [58.4, 14.5]],
        beige(),
    );
    site.kit.far = false;
}

/// Nine masts over the last row, three lamps wide.
fn masts(site: &mut Site) {
    let steel = look(Part::Steel, 0, Tone::Silver);
    let lamp = look(Part::Paint, 1, Tone::Bright);
    let shell = look(Part::Steel, 0, Tone::Charcoal);
    let bay = (TIER[1] - TIER[0]) / f64::from(BAYS);
    site.kit.far = true;
    for k in 0..BAYS {
        let u = TIER[0] + bay * (f64::from(k) + 0.5);
        let v = 53.3;
        site.tube([u, v, 17.6], [u, v, 23.2], 0.1, 6, steel);
        for end in [-1.7, 1.7] {
            site.tube([u, v, 21.6], [u + end, v, 23.4], 0.06, 4, steel);
        }
        site.tube([u - 2.0, v, 23.4], [u + 2.0, v, 23.4], 0.06, 4, steel);
        for m in [-1.5, -0.5, 0.5, 1.5] {
            let u = [u + m - 0.3, u + m + 0.3];
            site.block(u, [v - 0.35, v + 0.1], [23.45, 23.95], shell);
            site.block(u, [v - 0.42, v - 0.36], [23.5, 23.9], lamp);
        }
    }
    site.kit.far = false;
}
