//! The standard scenes: what the driver does in each one.

use dc_audio::Moment;
use dc_vehicle::Controls;

use crate::drive::{Ride, Start, View, drive};

pub struct Scene {
    pub name: &'static str,
    pub play: fn(&Ride) -> Vec<Moment>,
}

pub const SCENES: [Scene; 10] = [
    Scene {
        name: "marcha-lenta",
        play: idle_and_blips,
    },
    Scene {
        name: "puxada",
        play: pull,
    },
    Scene {
        name: "alivio",
        play: lift,
    },
    Scene {
        name: "corte",
        play: limiter,
    },
    Scene {
        name: "corte-andando",
        play: limiter_rolling,
    },
    Scene {
        name: "freada",
        play: brake,
    },
    Scene {
        name: "arrancada",
        play: burnout,
    },
    Scene {
        name: "drift",
        play: drift,
    },
    Scene {
        name: "molhado",
        play: wet,
    },
    Scene {
        name: "tudo-junto",
        play: everything,
    },
];

fn pedal(throttle: f32) -> Controls {
    Controls {
        throttle,
        ..Controls::default()
    }
}

/// Idling, then the throttle in quick stabs and one long one.
fn idle_and_blips(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        parked: true,
        ..Start::default()
    };
    drive(ride, &start, 9.0, |view| {
        let on = |from: f32, to: f32| (from..to).contains(&view.time_s);
        pedal(if on(3.0, 3.25) || on(4.2, 4.4) || on(4.7, 5.0) {
            0.8
        } else if on(6.0, 6.7) {
            0.9
        } else {
            0.0
        })
    })
}

/// Foot down from a standstill, up through the gears.
fn pull(ride: &Ride) -> Vec<Moment> {
    drive(ride, &Start::default(), 14.0, |view| {
        pedal(if view.time_s < 0.7 { 0.0 } else { 1.0 })
    })
}

/// Third gear, pulled and let go twice.
fn lift(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        speed_mps: 24.0,
        manual: true,
        ..Start::default()
    };
    let mut pulling = true;
    let mut lifts = 0;
    drive(ride, &start, 14.0, move |view| {
        let revs = view.rpm / view.redline;
        if pulling && revs > 0.93 {
            pulling = false;
            lifts += 1;
        } else if !pulling && revs < 0.62 && lifts < 2 {
            pulling = true;
        }
        Controls {
            shift_down: view.time_s < 0.6 && view.gear > 2 && revs < 0.6,
            ..pedal(if pulling { 1.0 } else { 0.0 })
        }
    })
}

/// Parked, against the limiter for three seconds.
fn limiter(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        parked: true,
        ..Start::default()
    };
    drive(ride, &start, 7.0, |view| {
        pedal(if (1.0..4.6).contains(&view.time_s) {
            1.0
        } else {
            0.0
        })
    })
}

/// Second gear, by hand, and nobody changes up.
fn limiter_rolling(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        speed_mps: 12.0,
        manual: true,
        ..Start::default()
    };
    drive(ride, &start, 9.0, |view| Controls {
        shift_down: view.gear > 2,
        ..pedal(if view.time_s < 7.0 { 1.0 } else { 0.0 })
    })
}

/// From 120 km/h to a stop, with the wheels kept turning, and again with the
/// handbrake pulled as well, which locks the back ones.
fn brake(ride: &Ride) -> Vec<Moment> {
    let stop = |assists: bool, seconds: f32| {
        let start = Start {
            speed_mps: 33.0,
            assists,
            ..Start::default()
        };
        drive(ride, &start, seconds, |view| {
            let foot = if view.time_s > 0.5 && view.speed_mps > 0.3 {
                1.0
            } else {
                0.0
            };
            Controls {
                brake: foot,
                handbrake: if assists { 0.0 } else { foot },
                ..Controls::default()
            }
        })
    };
    let mut moments = stop(true, 5.0);
    let (pops, hisses) = moments
        .last()
        .map_or(((0, 0.0), (0, 0.0)), |m| (m.pops, m.hisses));
    moments.extend(stop(false, 6.0).into_iter().map(|mut moment| {
        moment.pops.0 += pops.0;
        moment.hisses.0 += hisses.0;
        moment
    }));
    moments
}

/// Nothing holds the wheels back at the start.
fn burnout(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        assists: false,
        ..Start::default()
    };
    drive(ride, &start, 7.0, |view| {
        pedal(if view.time_s < 0.5 { 0.0 } else { 1.0 })
    })
}

/// Handbrake, foot down and the wheel into it, over and over.
fn drift(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        speed_mps: 26.0,
        ..Start::default()
    };
    drive(ride, &start, 11.0, turns)
}

fn turns(view: &View) -> Controls {
    let turn = ((view.time_s - 0.6) / 3.4).max(0.0);
    let (side, at) = (
        if turn as i32 % 2 == 0 { 1.0 } else { -1.0 },
        turn.fract() * 3.4,
    );
    if view.time_s < 0.6 {
        return pedal(0.5);
    }
    Controls {
        steer: side * if at < 2.4 { 1.0 } else { 0.0 },
        handbrake: if at < 0.5 { 1.0 } else { 0.0 },
        ..pedal(if at < 0.4 { 0.2 } else { 0.95 })
    }
}

/// A wet road: rolling along, then a slide and a hard stop.
fn wet(ride: &Ride) -> Vec<Moment> {
    let start = Start {
        speed_mps: 22.0,
        wet: true,
        ..Start::default()
    };
    drive(ride, &start, 9.0, |view| match view.time_s {
        t if t < 2.5 => pedal(0.35),
        t if t < 3.1 => Controls {
            steer: 1.0,
            handbrake: 1.0,
            ..Controls::default()
        },
        t if t < 5.5 => Controls {
            steer: 0.8,
            ..pedal(0.8)
        },
        _ => Controls {
            brake: if view.speed_mps > 0.3 { 1.0 } else { 0.0 },
            ..Controls::default()
        },
    })
}

/// The drift with the horn held, the nitrous open, cobbles under one side and a
/// crash every second: not for listening, but for the peak.
fn everything(ride: &Ride) -> Vec<Moment> {
    let mut moments = drift(ride);
    for (index, moment) in moments.iter_mut().enumerate() {
        (moment.horn, moment.nitro) = (true, 1.0);
        moment.boost = moment.boost.max(0.9);
        moment.speed_mps = moment.speed_mps.max(40.0);
        moment.crash = if index % 60 == 30 { 170.0 } else { 0.0 };
        moment.treads[0].rough = 1.0;
        moment.treads[2].rough = 1.0;
    }
    moments
}
