//! Two big streets cross and only one of them has lights: nobody may wait there for
//! ever for somebody who waits for them.

use std::collections::HashMap;

use dc_traffic::{Body, Light, Settings, Traffic};
use dc_world::{Phase, Street, StreetClass, StreetGraph, Timing};

const TICK_S: f32 = 1.0 / 60.0;
const ARM_M: f32 = 450.0;
const WIDTH_M: f32 = 13.0;
const LINE_M: f32 = 8.5;
/// Three turns of the lights, near enough. Whoever still stands there is locked in.
const PATIENCE_S: f32 = 130.0;

fn crossing() -> (StreetGraph, Vec<Light>) {
    let arm = |node, end: [f32; 2]| Street {
        name: String::new(),
        class: StreetClass::Primary,
        width_m: WIDTH_M,
        one_way: false,
        bus_lane: false,
        start_node: node,
        end_node: 0,
        points: vec![[end[0], 0.0, end[1]], [0.0; 3]],
    };
    let streets = vec![
        arm(1, [-ARM_M, 0.0]),
        arm(2, [ARM_M, 0.0]),
        arm(3, [0.0, -ARM_M]),
        arm(4, [0.0, ARM_M]),
    ];
    let light = |at: [f32; 2], facing| Light {
        at: [at[0], 0.0, at[1]],
        facing,
        phase: Phase {
            timing: Timing {
                cycle_s: 44,
                lead_s: 0,
                first_s: 22,
                seed: 1,
                sleeps: false,
            },
            second: false,
        },
    };
    let kerb = WIDTH_M * 0.5 + 0.5;
    let lights = vec![
        light([kerb, LINE_M], [0.0, 1.0]),
        light([-kerb, -LINE_M], [0.0, -1.0]),
    ];
    (StreetGraph { streets }, lights)
}

#[test]
fn nobody_waits_for_ever_at_a_crossing() {
    let (graph, lights) = crossing();
    let body = Body {
        at: [60.0, 40.0, 60.0],
        heading: [1.0, 0.0],
        speed: 0.0,
        slide: 0.0,
        turn: 0.0,
    };
    let mut longest = (0.0f32, 0);
    for seed in 1..9 {
        let settings = Settings {
            seed,
            ..Settings::default()
        };
        let mut traffic = Traffic::new(&graph, &lights, settings);
        let mut still: HashMap<u32, f32> = HashMap::new();
        for _ in 0..60 * 60 * 5 {
            traffic.update(TICK_S, &body);
            for car in traffic.cars() {
                let waits = still.entry(car.id).or_default();
                *waits = if car.speed < 0.2 {
                    *waits + TICK_S
                } else {
                    0.0
                };
                if *waits > longest.0 {
                    longest = (*waits, seed);
                }
            }
        }
    }
    let (waited, seed) = longest;
    assert!(
        waited < PATIENCE_S,
        "somebody waited {waited:.0} s, seed {seed}"
    );
}
