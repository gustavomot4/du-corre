//! What a car sounds like from one frame to the next: which loops play, how loud
//! and at what pitch, and what is struck once. Pure numbers, so that the game
//! and the renderer of `examples/scenes` cannot disagree.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::bank::{POPS, Shot, Track};
use crate::brake::{ABS_HZ, BRAKE_RUB_MPS};
use crate::{COBBLE_ROLL_MPS, EngineVoice, Moment, Tread};

/// The pedal moves in one step; air and fuel take a moment to follow.
const LOAD_RISE_S: f32 = 0.040;
const LOAD_FALL_S: f32 = 0.075;
/// The clutch is quicker than a foot.
const SHIFT_CUT_S: f32 = 0.018;
/// Tyres and wind fade over these times, against clicks and chatter.
const BITE_S: f32 = 0.035;
const FADE_S: f32 = 0.075;
/// A horn starts and stops with its button.
const HORN_FADE_S: f32 = 0.012;
const HORN_GAIN: f32 = 0.55;
/// Together the loops may be this loud. Past it all of them step back, so that
/// a crash in the middle of everything still fits under full scale.
const ROOM: f32 = 1.0;
/// The limiter bites here, as a share of the redline, and lets go lower.
const LIMIT_ON: f32 = 0.992;
const LIMIT_OFF: f32 = 0.965;
/// How fast an engine without a car to push gains and loses speed, rpm/s.
const REV_UP: f32 = 9_500.0;
const REV_DOWN: f32 = 900.0;
/// Out of gear, the physics stops this far up the scale.
const FREE_TOP: f32 = 0.9;
/// No clutch pulls an engine up faster than this, rpm/s.
const GRAB: f32 = 16_000.0;
/// Horizontal jolt of a crash, m/s²: tyres alone cannot reach the first value.
const CRASH_FROM: f32 = 26.0;
const CRASH_FULL: f32 = 170.0;
/// Vertical jolt of a bump, a kerb or a landing, m/s².
const BUMP_FROM: f32 = 9.0;
const BUMP_FULL: f32 = 60.0;
const HIT_GAP_S: f32 = 0.14;
const POP_GAIN: f32 = 0.55;
const HISS_GAIN: f32 = 0.36;
/// Slip at which a tyre starts to sing, before it lets go, and at which it is
/// doing all it can: along the wheel and across it, as a share of the speed.
/// Every corner has some of the second, so it takes more.
const SING_LONG: [f32; 2] = [0.030, 0.085];
const SING_SIDE: [f32; 2] = [0.090, 0.190];
/// How loud singing is next to sliding.
const SINGING: f32 = 0.80;

/// Gain and pitch of one looping voice.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Voice {
    pub gain: f32,
    pub pitch: f32,
}

/// A sound to strike now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    pub shot: Shot,
    pub gain: f32,
    pub pitch: f32,
}

#[derive(Debug, Clone)]
pub struct Performance {
    /// Smoothed engine load, 0..=1.
    pub load: f32,
    /// Level of the engine, whatever it is doing.
    pub engine: f32,
    /// Speed of the engine as it is heard: it has a flywheel.
    rpm: f32,
    voices: [Voice; Track::ALL.len()],
    hits: Vec<Hit>,
    character: f32,
    limiting: bool,
    was_limiting: bool,
    /// The gulp of air of a throttle just opened, fading.
    gulp: f32,
    /// How close to idle, 0..=1.
    idling: f32,
    /// Speed of the turbine, which outlives its pressure.
    shaft: f32,
    pitches: [f32; 4],
    stroke: f32,
    /// What the ABS leaves of the singing right now, 0..=1.
    pulse: f32,
    /// How far everything steps back to fit, 0..=1.
    space: f32,
    clock_s: f32,
    since_hit_s: f32,
    gear: i32,
    was_shifting: bool,
    heard: [u32; 2],
}

/// How the four tyres complain, added up by the way each is dragged.
#[derive(Default)]
struct Slide {
    howl: [f32; 2],
    lock: f32,
    spin: f32,
    hiss: f32,
    scrub: f32,
    /// Fastest rubbing and heaviest load among those that count, for the pitch.
    speed: [f32; 2],
    load: [f32; 2],
    locked_mps: f32,
    spin_mps: f32,
}

impl Performance {
    pub fn new(voice: &EngineVoice) -> Self {
        Self {
            load: 0.0,
            engine: 0.0,
            rpm: voice.idle_rpm,
            voices: [Voice::default(); Track::ALL.len()],
            hits: Vec::with_capacity(4),
            character: voice.character,
            limiting: false,
            was_limiting: false,
            gulp: 0.0,
            idling: 1.0,
            shaft: 0.0,
            pitches: [1.0; 4],
            stroke: 0.0,
            pulse: 1.0,
            space: 1.0,
            clock_s: 0.0,
            since_hit_s: 0.0,
            gear: 0,
            was_shifting: false,
            heard: [0; 2],
        }
    }

    pub fn voice(&self, track: Track) -> Voice {
        let mut voice = self.voices[track as usize];
        // After the smoothing, which would iron the pulses out.
        if matches!(track, Track::HowlFront | Track::Hiss) {
            voice.gain *= self.pulse;
        }
        voice.gain *= self.space;
        voice
    }

    /// Whether the engine is bouncing off its limiter.
    pub fn limiting(&self) -> bool {
        self.limiting
    }

    /// Whether that began in the last update: its loop starts at a cut.
    pub fn limiter_starts(&self) -> bool {
        self.limiting && !self.was_limiting
    }

    /// What was struck in the last update.
    pub fn hits(&self) -> &[Hit] {
        &self.hits
    }

    pub fn update(&mut self, car: &Moment, dt_s: f32) {
        self.hits.clear();
        if self.clock_s == 0.0 {
            // It may appear in the middle of a run.
            self.rpm = car.rpm;
            self.gear = car.gear;
        }
        self.clock_s = (self.clock_s + dt_s) % 1_000.0;
        self.turn_engine(car, dt_s);
        let mut next = [Voice::default(); Track::ALL.len()];
        self.boost(car, &mut next, dt_s);
        self.tyres(car, &mut next, dt_s);
        roll(car, &mut next);
        next[Track::Horn as usize] = Voice {
            gain: if car.horn { HORN_GAIN } else { 0.0 },
            pitch: 1.0,
        };
        for (track, (now, next)) in Track::ALL.iter().zip(self.voices.iter_mut().zip(next)) {
            let time_s = match track {
                // Cut by its own pulses, or by the limiter's.
                Track::Limiter | Track::Abs => 0.0,
                Track::Horn => HORN_FADE_S,
                _ if next.gain > now.gain => BITE_S,
                _ => FADE_S,
            };
            now.gain += (next.gain - now.gain) * blend(dt_s, time_s);
            now.pitch = next.pitch;
        }
        // On the limiter its loop is the engine: count it once.
        let others = Track::ALL.iter().zip(&self.voices);
        let power: f32 = others
            .filter(|(track, _)| **track != Track::Limiter)
            .map(|(_, voice)| voice.gain * voice.gain)
            .sum();
        self.space = (ROOM / self.engine.hypot(power.sqrt()).max(1e-3)).min(1.0);
        self.strike(car, dt_s);
    }

    fn turn_engine(&mut self, car: &Moment, dt_s: f32) {
        let redline = car.redline_rpm.max(1.0);
        let free = car.gear == 0 && !car.shifting;
        if free {
            let wanted = car.idle_rpm + (car.rpm - car.idle_rpm) / FREE_TOP;
            let slowing = REV_DOWN + 1.1 * (self.rpm - car.idle_rpm).max(0.0);
            self.rpm = wanted
                .min(redline)
                .clamp(self.rpm - slowing * dt_s, self.rpm + REV_UP * dt_s);
        } else {
            self.rpm = car.rpm.min(self.rpm.max(car.idle_rpm) + GRAB * dt_s);
        }
        let revs = (self.rpm / redline).clamp(0.0, 1.0);
        let pushing = car.throttle > 0.4 && !car.shifting;
        let bites = if self.limiting { LIMIT_OFF } else { LIMIT_ON };
        self.was_limiting = self.limiting;
        self.limiting = pushing && revs >= bites;

        let load = if car.shifting { 0.0 } else { car.throttle };
        let time = match (load > self.load, car.shifting) {
            (true, _) => LOAD_RISE_S,
            (false, true) => SHIFT_CUT_S,
            (false, false) => LOAD_FALL_S,
        };
        let before = self.load;
        self.load += (load - self.load) * blend(dt_s, time);
        self.gulp =
            (self.gulp + 0.8 * (self.load - before).max(0.0)).min(1.0) * (1.0 - blend(dt_s, 0.20));
        self.idling = (1.0 - (self.rpm - car.idle_rpm) / 400.0).clamp(0.0, 1.0);
        let exhaust = 0.92 + 0.26 * self.character;
        let pushed = 1.0 + 0.16 * self.gulp + 0.10 * car.boost * self.load;
        let clutch = if car.shifting { 0.75 } else { 1.0 };
        self.engine = (0.46 + 0.38 * revs) * exhaust * pushed * clutch;
    }

    fn boost(&mut self, car: &Moment, next: &mut [Voice], dt_s: f32) {
        let time_s = if car.boost > self.shaft { 0.12 } else { 0.8 };
        self.shaft += (car.boost - self.shaft) * blend(dt_s, time_s);
        next[Track::Limiter as usize] = Voice {
            gain: if self.limiting { self.engine } else { 0.0 },
            pitch: (self.rpm / car.redline_rpm.max(1.0)).clamp(0.98, 1.02),
        };
        next[Track::Turbo as usize] = Voice {
            gain: 0.42 * self.shaft.powf(1.4) * (0.22 + 0.78 * self.load),
            pitch: 0.46 + 0.54 * self.shaft,
        };
        next[Track::Nitro as usize] = Voice {
            gain: 0.6 * car.nitro,
            pitch: 1.0,
        };
    }

    fn tyres(&mut self, car: &Moment, next: &mut [Voice], dt_s: f32) {
        let mut slide = Slide::default();
        for (index, tread) in car.treads.iter().enumerate() {
            slide.add(tread, index / 2);
        }
        // Under a hard foot the ABS lets go and bites again, and the tyres sing
        // in the same bursts.
        let speed = car.speed_mps.abs();
        let strain = car.treads[..2]
            .iter()
            .map(|tread| (tread.along_mps - tread.roll_mps) / tread.along_mps.abs().max(3.0))
            .fold(0.0, f32::max);
        let chasing = car.abs
            * ((car.brake - 0.55) / 0.25).clamp(0.0, 1.0)
            * ((strain - 0.028) / 0.020).clamp(0.0, 1.0)
            * ((speed - 1.5) / 2.0).clamp(0.0, 1.0);
        self.stroke = (self.stroke + ABS_HZ * dt_s).fract();
        let bite = 0.5 + 0.5 * (TAU * self.stroke).sin();
        self.pulse = 1.0 - 0.72 * chasing * (1.0 - bite);

        // No tyre holds a note.
        let t = self.clock_s;
        let sway = [
            0.024 * (2.1 * t).sin() + 0.016 * (5.3 * t + 1.0).sin(),
            0.026 * (1.7 * t + 2.0).sin() + 0.014 * (6.1 * t).sin(),
        ];
        let note = |axle: usize| {
            // Faster rubbing raises it, weight on the tyre lowers it.
            0.80 + 0.36 * (slide.speed[axle] / 15.0).min(1.0).sqrt()
                - 0.16 * (slide.load[axle] - 1.0).clamp(-0.6, 1.0)
                + sway[axle]
        };
        let wanted = [
            note(0) + 0.05 * chasing * bite,
            0.95 * note(1),
            0.66 + 0.44 * (slide.locked_mps / 30.0).min(1.0).sqrt() + 0.6 * sway[0],
            0.82 + 0.34 * (slide.spin_mps / 12.0).min(1.0) + sway[1],
        ];
        for (now, wanted) in self.pitches.iter_mut().zip(wanted) {
            *now += (wanted - *now) * blend(dt_s, 0.05);
        }
        let voices = [
            (Track::HowlFront, 0.40 * slide.howl[0].sqrt()),
            (Track::HowlRear, 0.40 * slide.howl[1].sqrt()),
            (Track::Lock, 0.46 * slide.lock.sqrt().min(1.15)),
            (Track::Spin, 0.44 * slide.spin.sqrt().min(1.15)),
        ];
        for ((track, gain), pitch) in voices.into_iter().zip(self.pitches) {
            next[track as usize] = Voice { gain, pitch };
        }
        let mean = |of: fn(&Tread) -> f32| car.treads.iter().map(of).sum::<f32>() / 4.0;
        next[Track::Hiss as usize] = Voice {
            gain: 0.52 * slide.hiss.sqrt(),
            pitch: 0.82 + 0.35 * (speed / 30.0).min(1.0),
        };
        next[Track::Scrub as usize] = Voice {
            gain: 0.5 * slide.scrub.sqrt() + 0.22 * mean(|t| t.loose) * (speed / 20.0).min(1.0),
            pitch: 0.85 + 0.25 * (speed / 30.0).min(1.0),
        };
        next[Track::Abs as usize] = Voice {
            gain: 0.30 * chasing,
            pitch: 1.0,
        };
        // Pads are heard when the rest is quiet: at walking pace, and they give
        // up when the disc no longer turns.
        let turning = mean(|t| t.roll_mps.abs());
        let near = (turning / 1.2).min(1.0) * (1.0 - turning / 17.0).clamp(0.10, 1.0);
        next[Track::BrakeRub as usize] = Voice {
            gain: 0.30 * car.brake.clamp(0.0, 1.0).sqrt() * near,
            pitch: (0.62 + 0.38 * turning / BRAKE_RUB_MPS).clamp(0.62, 1.7),
        };
    }

    fn strike(&mut self, car: &Moment, dt_s: f32) {
        // Two of the same are never quite alike.
        let vary = 0.04 * (7.3 * self.clock_s).sin();
        if car.gear != self.gear {
            self.gear = car.gear;
            self.hits.push(Hit {
                shot: Shot::Clunk,
                gain: 0.34,
                pitch: 1.0 + vary,
            });
        }
        if self.was_shifting && !car.shifting && car.gear > 0 && car.throttle > 0.35 {
            self.gulp = 1.0;
            self.hits.push(Hit {
                shot: Shot::Shove,
                gain: 0.42 * car.throttle * (1.15 - 0.13 * car.gear as f32).max(0.5),
                pitch: 1.0 + vary,
            });
        }
        self.was_shifting = car.shifting;

        for (kind, (count, force)) in [car.pops, car.hisses].into_iter().enumerate() {
            if count == self.heard[kind] {
                continue;
            }
            self.heard[kind] = count;
            // A weaker one is thinner.
            let pitch = 1.18 - 0.24 * force + 0.025 * (count % 5) as f32;
            self.hits.push(if kind == 0 {
                Hit {
                    shot: Shot::Pop((count % POPS as u32) as u8),
                    gain: POP_GAIN * (0.6 + 0.4 * self.character) * force,
                    pitch,
                }
            } else {
                Hit {
                    shot: Shot::Hiss,
                    gain: HISS_GAIN * force,
                    pitch,
                }
            });
        }

        self.since_hit_s += dt_s;
        let crash = share(car.crash, CRASH_FROM, CRASH_FULL);
        let bump = share(car.bump, BUMP_FROM, BUMP_FULL);
        if self.since_hit_s < HIT_GAP_S || crash.max(bump) <= 0.0 {
            return;
        }
        self.since_hit_s = 0.0;
        // A bump is the suspension bottoming: lower and softer than metal.
        let (gain, pitch) = if crash > 0.0 {
            (0.35 + 0.35 * crash.sqrt(), 1.08 - 0.2 * crash)
        } else {
            (0.12 + 0.4 * bump, 0.62)
        };
        self.hits.push(Hit {
            shot: Shot::Impact,
            gain,
            pitch,
        });
    }

    /// Speed to turn the engine loops at. No engine holds its speed exactly,
    /// least of all at idle. It also hides that the loops repeat.
    pub fn engine_rpm(&self) -> f32 {
        let t = self.clock_s;
        let drift = (1.9 * t).sin() + 0.7 * (4.3 * t + 1.0).sin() + 0.4 * (9.7 * t).sin();
        self.rpm * (1.0 + (0.002 + 0.008 * self.idling) * drift)
    }

    /// Gains of the loaded and the overrun loops, equal in power. On the limiter
    /// its own loop has the whole engine in it.
    pub fn engine_gains(&self) -> [f32; 2] {
        if self.limiting {
            return [0.0; 2];
        }
        let angle = self.load.clamp(0.0, 1.0) * FRAC_PI_2;
        let engine = self.engine * self.space;
        [engine * angle.sin(), engine * angle.cos()]
    }
}

impl Slide {
    fn add(&mut self, tread: &Tread, axle: usize) {
        if !tread.touching {
            return;
        }
        let long = tread.along_mps - tread.roll_mps;
        let slip = long.hypot(tread.across_mps);
        let pace = tread.along_mps.abs().max(tread.roll_mps.abs()).max(3.0);
        // Singing at the edge of the grip, and rubbing once past it.
        let edge = |slip: f32, [from, full]: [f32; 2]| share(slip.abs() / pace, from, full);
        let sings = edge(long, SING_LONG)
            .hypot(edge(tread.across_mps, SING_SIDE))
            .min(1.0)
            .sqrt()
            * share(slip, 0.15, 0.7);
        let rubs = share(tread.slide_mps, 0.8, 7.0).sqrt();
        let loud = (SINGING * sings).max(rubs) * tread.load.clamp(0.0, 1.3);
        if loud <= 0.0 {
            return;
        }
        let power = 0.5 * loud * loud;
        let dry = power * (1.0 - tread.wet) * (1.0 - tread.loose) * (1.0 - 0.7 * tread.rough);
        self.hiss += power * tread.wet * (1.0 - tread.loose);
        self.scrub += power * tread.loose.max(0.7 * tread.rough);

        // Which way it is dragged decides which voice it has.
        let along = (long / slip.max(0.1)).powi(2);
        let stuck = share(long / tread.along_mps.abs().max(1.0), 0.45, 0.85);
        let lock = dry * along * stuck;
        let spin = dry * along * share(-long, 1.2, 3.5);
        let howl = (dry - lock - spin).max(0.0);
        self.lock += lock;
        self.spin += spin;
        self.howl[axle] += howl;
        self.speed[axle] = self.speed[axle].max(slip);
        self.load[axle] = self.load[axle].max(tread.load);
        if lock > 0.0 {
            self.locked_mps = self.locked_mps.max(tread.along_mps.abs());
        }
        if spin > 0.0 {
            self.spin_mps = self.spin_mps.max(-long);
        }
    }
}

/// What the car sounds like just by moving.
fn roll(car: &Moment, next: &mut [Voice]) {
    let speed = car.speed_mps.abs();
    let mean = |of: fn(&Tread) -> f32| car.treads.iter().map(of).sum::<f32>() / 4.0;
    let ground = mean(|tread| if tread.touching { 1.0 } else { 0.0 });
    let stones = mean(|tread| tread.rough * (1.0 - tread.loose));
    let water = mean(|tread| tread.wet);
    next[Track::Road as usize] = Voice {
        gain: ground * (0.17 + 0.12 * water) * (speed / 25.0).min(1.2),
        pitch: 0.75 + speed / 64.0 + 0.25 * water,
    };
    next[Track::Cobble as usize] = Voice {
        gain: 0.75 * stones * (speed / 9.0).min(1.0),
        pitch: (speed / COBBLE_ROLL_MPS).clamp(0.3, 2.2),
    };
    next[Track::Wind as usize] = Voice {
        gain: 0.45 * (speed / 50.0).min(1.3).powi(2),
        pitch: 0.8 + speed / 150.0,
    };
}

fn blend(dt_s: f32, time_s: f32) -> f32 {
    1.0 - (-dt_s / time_s.max(1e-6)).exp()
}

/// Where `value` is between two others, 0..=1.
fn share(value: f32, from: f32, full: f32) -> f32 {
    ((value - from) / (full - from)).clamp(0.0, 1.0)
}
