//! What the rules of the road say about somebody who is not traffic. Traffic
//! obeys them by itself; the player is judged from outside, by whoever watches.

use dc_world::Signal;

use crate::geometry::{Point, distance, dot};
use crate::lanes::LaneNet;

/// Within this of the middle of a lane a car is in it, m.
const IN_LANE_M: f32 = 2.0;
/// Lanes this close set the pace of the street, m.
const ON_STREET_M: f32 = 6.0;
const LEVEL_M: f32 = 3.0;
/// Cosines: along a lane, and against it.
const ALONG: f32 = 0.5;
const AGAINST: f32 = -0.6;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Verdict {
    /// What traffic does here, m/s. 0 off the streets.
    pub limit_mps: f32,
    pub wrong_way: bool,
    /// Drove over a stop line whose light was red.
    pub ran_light: bool,
}

/// Judges a car whose nose went from `was` to `now`, heading along `heading`
/// (x, z), at `clock` seconds of traffic light time; `late` in the small hours.
pub fn judge(
    net: &LaneNet,
    (clock, late): (f64, bool),
    was: Point,
    now: Point,
    heading: [f32; 2],
) -> Verdict {
    let mut verdict = Verdict::default();
    let (mut along, mut against, mut crossing) = (false, false, false);
    for lane in &net.lanes {
        let (low, high) = lane.line.bounds();
        let outside = now[0] < low[0] - ON_STREET_M
            || now[0] > high[0] + ON_STREET_M
            || now[2] < low[1] - ON_STREET_M
            || now[2] > high[1] + ON_STREET_M;
        if outside {
            continue;
        }
        let Some(near) = lane.line.nearest(now, 0.0) else {
            continue;
        };
        let level = (lane.line.at(near.along)[1] - now[1]).abs() < LEVEL_M;
        if !level || near.distance > ON_STREET_M {
            continue;
        }
        if lane.turn {
            // Inside a junction every way goes.
            crossing |= near.distance < IN_LANE_M;
            continue;
        }
        verdict.limit_mps = verdict.limit_mps.max(lane.speed);
        if near.distance > IN_LANE_M {
            continue;
        }
        let facing = dot(lane.line.heading(near.along), heading);
        along |= facing > ALONG;
        against |= facing < AGAINST;
        if facing < ALONG || distance(was, now) > 10.0 {
            continue;
        }
        let Some(before) = lane.line.nearest(was, 0.0) else {
            continue;
        };
        verdict.ran_light |= lane.stops.iter().any(|(at, phase)| {
            before.along < *at && near.along >= *at && phase.signal(clock, late) == Signal::Stop
        });
    }
    verdict.wrong_way = against && !along && !crossing;
    verdict
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::Light;
    use crate::lanes::tests::{cross, phase};

    const EAST: [f32; 2] = [1.0, 0.0];

    fn net() -> LaneNet {
        let light = Light {
            at: [-9.0, 0.0, 4.0],
            facing: [-1.0, 0.0],
            phase: phase(false),
        };
        LaneNet::build(&cross(), &[light])
    }

    /// A clock at which that light shows `wanted`.
    fn when(wanted: Signal) -> f64 {
        (0..600)
            .map(|i| f64::from(i) * 0.25)
            .find(|t| phase(false).signal(*t, false) == wanted)
            .unwrap_or(0.0)
    }

    /// The middle of the lane that heads east, and of the one coming back.
    fn sides(net: &LaneNet) -> (f32, f32) {
        let z = |way: f32| {
            net.lanes
                .iter()
                .find(|l| !l.turn && l.line.heading(1.0)[0] * way > 0.9)
                .map_or(0.0, |l| l.line.at(1.0)[2])
        };
        (z(1.0), z(-1.0))
    }

    #[test]
    fn only_red_counts_and_only_when_the_line_is_crossed() {
        let net = net();
        let (own, _) = sides(&net);
        let at = |x: f32| [x, 0.0, own];
        let ran = |clock, from, to| judge(&net, (clock, false), at(from), at(to), EAST).ran_light;
        let lane = net.lanes.iter().find(|l| !l.stops.is_empty());
        let line = lane.map_or(0.0, |l| l.line.at(l.stops[0].0)[0]);
        assert!(ran(when(Signal::Stop), line - 0.5, line + 0.5));
        assert!(!ran(when(Signal::Go), line - 0.5, line + 0.5));
        assert!(!ran(when(Signal::Hurry), line - 0.5, line + 0.5));
        assert!(!ran(when(Signal::Stop), line - 3.0, line - 1.0));
        assert!(!ran(when(Signal::Stop), line + 1.0, line + 2.0));
    }

    #[test]
    fn the_wrong_side_of_the_street_is_the_wrong_way() {
        let net = net();
        let (own, other) = sides(&net);
        let verdict = |z, heading| {
            judge(
                &net,
                (0.0, false),
                [-60.0, 0.0, z],
                [-59.5, 0.0, z],
                heading,
            )
        };
        assert!(!verdict(own, EAST).wrong_way);
        assert!(verdict(other, EAST).wrong_way);
        assert!(!verdict(other, [-1.0, 0.0]).wrong_way);
        assert!(
            !verdict(other, [0.0, 1.0]).wrong_way,
            "pulling out of a garage"
        );
        assert!(verdict(own, EAST).limit_mps > 5.0);
        assert_eq!(verdict(40.0, EAST), Verdict::default());
        // In the middle of the junction nobody can tell.
        let middle = judge(
            &net,
            (0.0, false),
            [-1.0, 0.0, other],
            [0.0, 0.0, other],
            EAST,
        );
        assert!(!middle.wrong_way);
    }
}
