//! What a car sounds like while it does something, without any sound card.

use dc_audio::{EngineVoice, Moment, Performance, Shot, Track, Tread};

const DT_S: f32 = 1.0 / 60.0;
const HOWLS: [Track; 4] = [Track::HowlFront, Track::HowlRear, Track::Lock, Track::Spin];

fn rolling(speed_mps: f32) -> Moment {
    let tread = Tread {
        touching: true,
        load: 1.0,
        roll_mps: speed_mps,
        along_mps: speed_mps,
        ..Tread::default()
    };
    Moment {
        rpm: 3_000.0,
        idle_rpm: 850.0,
        redline_rpm: 6_400.0,
        throttle: 0.5,
        abs: 1.0,
        gear: 2,
        speed_mps,
        treads: [tread; 4],
        ..Moment::default()
    }
}

/// The rear end hanging out.
fn sideways(speed_mps: f32, across_mps: f32) -> Moment {
    let mut car = rolling(speed_mps);
    for tread in &mut car.treads[2..] {
        tread.across_mps = across_mps;
        tread.slide_mps = across_mps;
    }
    car
}

fn settled(car: &Moment) -> Performance {
    let mut now = Performance::new(&EngineVoice::default());
    for _ in 0..90 {
        now.update(car, DT_S);
    }
    now
}

fn gain(now: &Performance, track: Track) -> f32 {
    now.voice(track).gain
}

/// The highest level over a second: some voices come in bursts.
fn most(now: &mut Performance, car: &Moment, track: Track) -> f32 {
    (0..60)
        .map(|_| {
            now.update(car, DT_S);
            gain(now, track)
        })
        .fold(0.0, f32::max)
}

#[test]
fn a_parked_car_only_idles() {
    let now = settled(&Moment {
        rpm: 850.0,
        throttle: 0.0,
        gear: 0,
        ..rolling(0.0)
    });
    assert!(Track::ALL.iter().all(|&track| gain(&now, track) < 1e-3));
    assert!(now.engine > 0.4);
}

#[test]
fn a_gentle_corner_and_a_gentle_stop_are_silent() {
    let mut car = rolling(15.0);
    car.brake = 0.4;
    for tread in &mut car.treads {
        tread.across_mps = 0.9;
        tread.roll_mps = 14.6;
    }
    let now = settled(&car);
    for track in HOWLS {
        assert!(gain(&now, track) < 0.01, "{track:?}");
    }
    assert!(gain(&now, Track::Abs) < 0.01);
}

#[test]
fn sliding_howls_on_dry_and_hisses_on_wet() {
    let mut car = sideways(15.0, 8.0);
    let dry = settled(&car);
    assert!(gain(&dry, Track::HowlRear) > 0.3);
    assert!(gain(&dry, Track::HowlFront) < 1e-3);
    assert!(gain(&dry, Track::Scrub) < 1e-3 && gain(&dry, Track::Hiss) < 1e-3);
    for tread in &mut car.treads {
        tread.wet = 1.0;
    }
    let wet = settled(&car);
    assert!(HOWLS.iter().all(|&track| gain(&wet, track) < 1e-3));
    assert!(gain(&wet, Track::Hiss) > 0.2);
    for tread in &mut car.treads {
        (tread.wet, tread.loose) = (0.0, 1.0);
    }
    let dirt = settled(&car);
    assert!(HOWLS.iter().all(|&track| gain(&dirt, track) < 1e-3));
    assert!(gain(&dirt, Track::Scrub) > 0.2);
}

#[test]
fn each_way_of_dragging_a_tyre_has_its_own_voice() {
    let loudest = |now: &Performance| {
        HOWLS
            .into_iter()
            .max_by(|&a, &b| gain(now, a).total_cmp(&gain(now, b)))
    };
    let mut locked = rolling(20.0);
    for tread in &mut locked.treads[2..] {
        (tread.roll_mps, tread.slide_mps) = (0.0, 20.0);
    }
    assert_eq!(loudest(&settled(&locked)), Some(Track::Lock));
    let mut spinning = rolling(3.0);
    for tread in &mut spinning.treads[..2] {
        (tread.roll_mps, tread.slide_mps) = (12.0, 9.0);
    }
    assert_eq!(loudest(&settled(&spinning)), Some(Track::Spin));
    assert_eq!(
        loudest(&settled(&sideways(15.0, 7.0))),
        Some(Track::HowlRear)
    );
}

/// Never a fixed whistle: speed raises the note, weight lowers it, and it moves
/// even when nothing else does.
#[test]
fn the_howl_changes_its_note() {
    let note = |car: &Moment| {
        let mut now = settled(car);
        let notes: Vec<f32> = (0..240)
            .map(|_| {
                now.update(car, DT_S);
                now.voice(Track::HowlRear).pitch
            })
            .collect();
        let mean = notes.iter().sum::<f32>() / notes.len() as f32;
        let swing = notes.iter().map(|n| (n - mean).abs()).fold(0.0, f32::max);
        (mean, swing)
    };
    let (slow, swing) = note(&sideways(12.0, 3.0));
    let (fast, _) = note(&sideways(20.0, 12.0));
    let mut heavy = sideways(12.0, 3.0);
    for tread in &mut heavy.treads {
        tread.load = 1.7;
    }
    let (laden, _) = note(&heavy);
    assert!(fast > 1.1 * slow, "{fast:.2} against {slow:.2}");
    assert!(laden < 0.95 * slow, "{laden:.2} against {slow:.2}");
    assert!(swing > 0.02, "{swing:.3}");
}

/// The physics keeps the wheels turning under a full foot, so nothing slides,
/// and still a hard stop is heard.
#[test]
fn a_hard_stop_is_heard_and_the_abs_chatters() {
    let mut car = rolling(25.0);
    (car.brake, car.throttle) = (1.0, 0.0);
    for tread in &mut car.treads[..2] {
        (tread.roll_mps, tread.load) = (22.6, 1.4);
    }
    let mut now = settled(&car);
    let mut levels = Vec::new();
    for _ in 0..120 {
        now.update(&car, DT_S);
        levels.push(gain(&now, Track::HowlFront));
    }
    let top = levels.iter().copied().fold(0.0, f32::max);
    let low = levels.iter().copied().fold(1.0, f32::min);
    assert!(top > 0.12, "{top}");
    assert!(low < 0.75 * top, "no chatter: {low} to {top}");
    assert!(gain(&now, Track::Abs) > 0.2);
    car.abs = 0.0;
    assert!(gain(&settled(&car), Track::Abs) < 1e-3);
}

#[test]
fn pads_whisper_when_slow_and_stop_with_the_wheels() {
    let braking = |speed: f32| {
        let mut car = rolling(speed);
        (car.brake, car.throttle) = (0.4, 0.0);
        gain(&settled(&car), Track::BrakeRub)
    };
    assert!(braking(4.0) > 0.1);
    assert!(braking(28.0) < 0.3 * braking(4.0));
    assert!(braking(0.0) < 1e-3);
    assert!(gain(&settled(&rolling(4.0)), Track::BrakeRub) < 1e-3);
}

#[test]
fn the_limiter_takes_over_moving_and_parked() {
    let mut car = rolling(20.0);
    (car.throttle, car.rpm) = (1.0, 6_380.0);
    let mut now = settled(&car);
    assert!(now.limiting() && gain(&now, Track::Limiter) > 0.6);
    assert_eq!(now.engine_gains(), [0.0; 2]);
    // The physics hovers around the redline: that must not switch it on and off.
    let mut starts = 0;
    for step in 0..120 {
        car.rpm = 6_400.0 * (1.0 + 0.008 * (step as f32).sin());
        now.update(&car, DT_S);
        starts += u32::from(now.limiter_starts());
    }
    assert_eq!(starts, 0);
    car.throttle = 0.0;
    now.update(&car, DT_S);
    assert!(!now.limiting());

    // Out of gear the physics stops at nine tenths of the way.
    let parked = Moment {
        rpm: 850.0 + 0.9 * (6_400.0 - 850.0),
        throttle: 1.0,
        gear: 0,
        ..rolling(0.0)
    };
    assert!(settled(&parked).limiting());
    let half = Moment {
        rpm: 3_400.0,
        throttle: 0.5,
        ..parked
    };
    assert!(!settled(&half).limiting());
}

#[test]
fn an_engine_out_of_gear_has_a_flywheel() {
    let parked = Moment {
        rpm: 5_845.0,
        throttle: 1.0,
        gear: 0,
        ..rolling(0.0)
    };
    let mut now = settled(&parked);
    let idle = Moment {
        rpm: 850.0,
        throttle: 0.0,
        ..parked
    };
    now.update(&idle, DT_S);
    let first = now.engine_rpm();
    assert!(first > 6_000.0, "{first}");
    let mut last = first;
    for _ in 0..240 {
        now.update(&idle, DT_S);
        let rpm = now.engine_rpm();
        assert!(last - rpm < 220.0, "{last} to {rpm}");
        last = rpm;
    }
    assert!(last < 950.0, "{last}");
}

#[test]
fn a_gear_change_cuts_the_load_and_shoves_after() {
    let mut car = rolling(15.0);
    car.throttle = 1.0;
    let mut now = settled(&car);
    assert!(now.load > 0.95);
    let before = now.engine;
    (car.shifting, car.gear) = (true, 3);
    now.update(&car, DT_S);
    assert!(now.hits().iter().any(|hit| hit.shot == Shot::Clunk));
    for _ in 0..6 {
        now.update(&car, DT_S);
    }
    assert!(now.load < 0.1, "{}", now.load);
    assert!(now.engine < 0.8 * before);
    (car.shifting, car.rpm) = (false, 2_100.0);
    now.update(&car, DT_S);
    assert!(now.hits().iter().any(|hit| hit.shot == Shot::Shove));
    // Letting it roll through a change shoves nothing.
    (car.shifting, car.throttle) = (true, 0.0);
    now.update(&car, DT_S);
    car.shifting = false;
    now.update(&car, DT_S);
    assert!(now.hits().is_empty());
}

#[test]
fn wind_and_road_grow_with_speed() {
    let (slow, fast) = (settled(&rolling(10.0)), settled(&rolling(40.0)));
    for track in [Track::Road, Track::Wind] {
        assert!(gain(&fast, track) > 1.8 * gain(&slow, track));
    }
}

#[test]
fn the_horn_starts_and_stops_with_the_button() {
    let mut car = rolling(0.0);
    let mut now = settled(&car);
    car.horn = true;
    for _ in 0..4 {
        now.update(&car, DT_S);
    }
    assert!(gain(&now, Track::Horn) > 0.5);
    car.horn = false;
    for _ in 0..4 {
        now.update(&car, DT_S);
    }
    assert!(gain(&now, Track::Horn) < 0.03);
}

#[test]
fn load_and_overrun_share_constant_power() {
    for step in 0..=10 {
        let mut now = settled(&rolling(10.0));
        now.load = step as f32 / 10.0;
        let [on, off] = now.engine_gains();
        assert!((on.hypot(off) - now.engine).abs() < 1e-5);
    }
}

#[test]
fn pops_and_hisses_play_once_each() {
    let mut car = rolling(20.0);
    let mut now = settled(&car);
    (car.pops, car.hisses) = ((1, 0.8), (1, 0.6));
    now.update(&car, DT_S);
    assert_eq!(now.hits().len(), 2);
    now.update(&car, DT_S);
    assert!(now.hits().is_empty());
}

/// No gain leaps between two frames, whatever the car does; those that do are
/// cut by pulses in their own loop, or stand in for the engine.
#[test]
fn nothing_jumps_from_one_frame_to_the_next() {
    let calm = rolling(25.0);
    let mut locked = calm;
    for tread in &mut locked.treads {
        (tread.roll_mps, tread.slide_mps) = (0.0, 25.0);
    }
    let wild = sideways(25.0, 12.0);
    let mut now = settled(&calm);
    for car in [locked, calm, wild, locked, wild, calm] {
        for _ in 0..20 {
            let before = Track::ALL.map(|track| now.voice(track));
            now.update(&car, DT_S);
            for (track, old) in Track::ALL.into_iter().zip(before) {
                let new = now.voice(track);
                let leap = (new.gain - old.gain).abs();
                assert!(leap < 0.22, "{track:?}: {leap:.2}");
                // What cannot be heard yet may start on any note.
                if HOWLS.contains(&track) && old.gain > 0.05 {
                    let bend = (new.pitch - old.pitch).abs();
                    assert!(bend < 0.2, "{track:?}: {bend:.2}");
                }
            }
        }
    }
    let mut now = settled(&locked);
    assert!(most(&mut now, &locked, Track::Lock) > 0.3);
}

/// Horn, nitrous, a slide and the engine at once: everything steps back, and
/// the engine keeps its place among the rest.
#[test]
fn a_crowd_of_sounds_makes_room() {
    let mut car = sideways(40.0, 12.0);
    (car.throttle, car.boost) = (1.0, 1.0);
    (car.horn, car.nitro) = (true, 1.0);
    let now = settled(&car);
    let [on, off] = now.engine_gains();
    let power: f32 = Track::ALL.iter().map(|&t| gain(&now, t).powi(2)).sum();
    let total = (on * on + off * off + power).sqrt();
    assert!(total < 1.01, "{total}");
    assert!(on > 0.4, "{on}");
}
