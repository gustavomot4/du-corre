//! The wall that holds the entry of the pits above the run-off of Laranjinha,
//! seven metres of it, and the concrete between its top and the lane.

use super::barriers::lift;
use super::kit::{Kit, Part, Tone, between, look};
use super::relief::on_track;
use super::survey::Survey;
use crate::geo::dist;

/// Along the track, and to its left.
const FROM_M: f64 = 2176.0;
const TO_M: f64 = 2344.0;
const STEP_M: f64 = 4.0;
/// How far to the left of the middle of the track the wall stands.
const WALL_M: f64 = 26.0;
/// The most that the terrace on top reaches back.
const TERRACE_M: f64 = 9.0;
/// Lower than this it is not worth a wall.
const LEAST_M: f64 = 0.4;

pub fn build(kit: &mut Kit, survey: &Survey) {
    let track = &survey.track;
    let concrete = look(Part::Concrete, 0, Tone::White);
    let terrace = look(Part::Concrete, 0, Tone::Grey);
    let count = ((TO_M - FROM_M) / STEP_M).round() as usize;
    let row = |k: usize| {
        let s = FROM_M + STEP_M * k as f64;
        let foot = track.point(s, -WALL_M);
        // As far as the edge of the lane, where there is one.
        let lane = |d: f64| {
            let p = track.point(s, -d);
            let b = survey.pit.beside(p);
            b.is_some_and(|b| b.lat.abs() < survey.pit.at(b.s).half + 0.3)
        };
        let mut back = WALL_M;
        while back < WALL_M + TERRACE_M && !lane(back) {
            back += 0.25;
        }
        let back = track.point(s, -back);
        let level = on_track(track, s, -(track.at(s).half + 3.0));
        let low = kit.ground(foot).min(level) - 0.5;
        let high = kit.ground(back) + 0.03;
        (
            lift(foot, low),
            lift(foot, high - 0.06),
            lift(back, high),
            high - level,
        )
    };
    let mut rows: Vec<_> = (0..=count).map(row).collect();
    // One line along the top, whatever the ground behind does.
    for _ in 0..3 {
        let tops: Vec<f64> = rows.iter().map(|r| r.1[1]).collect();
        for k in 1..count {
            rows[k].1[1] = (tops[k - 1] + 2.0 * tops[k] + tops[k + 1]) / 4.0;
        }
    }
    let solid = std::mem::replace(&mut kit.solid, true);
    // Its end, towards the marshals.
    let (foot, top, back, _) = rows[0];
    let from = track.point(FROM_M + STEP_M, -WALL_M - 1.0);
    kit.panel(
        [foot, [back[0], foot[1], back[2]], back, top],
        Some([from[0], foot[1] + 1.0, from[1]]),
        concrete,
        [0.0, 0.0],
    );
    for w in rows.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a.3.max(b.3) < LEAST_M {
            continue;
        }
        let middle = between(a.1, b.1, 0.5);
        let inside = [middle[0], middle[1] - 3.0, middle[2]];
        let back = between(a.2, b.2, 0.5);
        kit.panel(
            [a.0, b.0, b.1, a.1],
            Some([back[0], middle[1], back[2]]),
            concrete,
            [0.0, 0.0],
        );
        kit.panel([a.1, b.1, b.2, a.2], Some(inside), terrace, [0.0, 0.0]);
        debug_assert!(dist([a.0[0], a.0[2]], [b.0[0], b.0[2]]) < 3.0 * STEP_M);
    }
    kit.solid = solid;
    // Boards along it, all of one height.
    const BOARD_M: f64 = 8.0;
    const FOOT_M: f64 = 1.8;
    for (k, brand) in (0..).zip([3u8, 7, 11, 5, 9]) {
        let s = 2206.0 + 24.0 * f64::from(k);
        let at = |s: f64| {
            let y = on_track(track, s, -(track.at(s).half + 3.0));
            lift(track.point(s, -(WALL_M - 0.12)), y + FOOT_M)
        };
        // Read from left to right by who looks at the wall.
        let (a, b) = (at(s), at(s + BOARD_M));
        let y = a[1].max(b[1]);
        kit.advert([a[0], y, a[2]], [b[0], y, b[2]], brand);
    }
}
