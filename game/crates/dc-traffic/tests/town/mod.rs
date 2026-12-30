//! A street with crossings and lights, for the tests that drive down one.
#![allow(dead_code)]

use dc_traffic::Light;
use dc_world::{Phase, Street, StreetClass, StreetGraph, Timing};

/// Between two crossings, m, and how many stretches there are.
pub const STRETCH_M: f32 = 170.0;
pub const STRETCHES: usize = 7;

pub struct Kind {
    pub name: &'static str,
    pub class: StreetClass,
    pub width_m: f32,
    pub one_way: bool,
    pub bus_lane: bool,
}

/// A carriageway of the Paulista, with its real width and its bus lane, a street
/// like the Augusta, and one with cars left along the kerb and a single lane between.
pub const AVENUE: Kind = Kind {
    name: "avenue",
    class: StreetClass::Primary,
    width_m: 11.8,
    one_way: true,
    bus_lane: true,
};
pub const TWO_LANES: Kind = Kind {
    name: "two lanes",
    class: StreetClass::Secondary,
    width_m: 7.0,
    one_way: true,
    bus_lane: false,
};
pub const TWO_WAY: Kind = Kind {
    name: "two-way",
    class: StreetClass::Secondary,
    width_m: 9.9,
    one_way: false,
    bus_lane: false,
};

pub const ONE_LANE: Kind = Kind {
    name: "one lane",
    class: StreetClass::Tertiary,
    width_m: 7.2,
    one_way: true,
    bus_lane: false,
};

pub fn town(kind: &Kind) -> (StreetGraph, Vec<Light>) {
    let street = |class, width_m, one_way, nodes: [u32; 2], ends: [[f32; 2]; 2]| Street {
        name: String::new(),
        class,
        width_m,
        one_way,
        bus_lane: false,
        start_node: nodes[0],
        end_node: nodes[1],
        points: ends.iter().map(|p| [p[0], 0.0, p[1]]).collect(),
    };
    let mut streets = Vec::new();
    let mut lights = Vec::new();
    for k in 0..STRETCHES as u32 {
        let x = k as f32 * STRETCH_M;
        let along = [[x, 0.0], [x + STRETCH_M, 0.0]];
        streets.push(Street {
            bus_lane: kind.bus_lane,
            ..street(kind.class, kind.width_m, kind.one_way, [k, k + 1], along)
        });
        if k == 0 {
            continue;
        }
        for (side, node) in [(-1.0, 100), (1.0, 200)] {
            let ends = [[x, 0.0], [x, side * 150.0]];
            let across = StreetClass::Secondary;
            streets.push(street(across, 7.0, false, [k, node + k], ends));
        }
        let phase = |second| Phase {
            timing: Timing {
                cycle_s: 52,
                lead_s: (k * 19 % 52) as u8,
                first_s: 27,
                seed: k as u8,
                sleeps: false,
            },
            second,
        };
        let kerb = kind.width_m * 0.5 + 0.5;
        let mut light = |at: [f32; 2], facing, second| {
            lights.push(Light {
                at: [at[0], 0.0, at[1]],
                facing,
                phase: phase(second),
            });
        };
        light([x - 8.0, kerb], [-1.0, 0.0], false);
        if kind.width_m > 9.0 && kind.one_way {
            light([x - 8.0, -kerb], [-1.0, 0.0], false);
        }
        if !kind.one_way {
            light([x + 8.0, -kerb], [1.0, 0.0], false);
        }
        light([x - 4.0, -kerb - 4.0], [0.0, -1.0], true);
        light([x + 4.0, kerb + 4.0], [0.0, 1.0], true);
    }
    (StreetGraph { streets }, lights)
}
