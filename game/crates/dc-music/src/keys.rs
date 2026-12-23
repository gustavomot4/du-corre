//! Instruments that play chords: plucked strings, electric piano, held chords
//! and a flute.

use std::f32::consts::TAU;

use dc_audio::dsp::Biquad;
use dc_audio::noise::Rng;

use crate::instrument::{
    Glide, Hiss, Hit, Instrument, Knobs, MOST_NOTES, Phase, RATE, Sweep, Swell, chase, fade,
    note_hz, warm,
};

const STRINGS: usize = 8;

/// Plucked string (Karplus and Strong): a burst of noise goes round a line as
/// long as one wave and loses its shine a little on each lap.
///
/// `bright` and `ring_s` go from a muted guitar to a koto. `bend` is how far a
/// hard pluck pulls the note up.
pub(crate) struct Pluck {
    strings: Vec<Wire>,
    turn: usize,
    hiss: Hiss,
    bright: f32,
    ring_s: f32,
    bend: f32,
    nail: f32,
    body: Biquad,
    drive: f32,
    strum_s: f32,
}

#[derive(Clone)]
struct Wire {
    line: Vec<f32>,
    head: usize,
    delay: f32,
    kept: f32,
    last: f32,
    pull: f32,
    level: f32,
    pan: f32,
    wait: usize,
}

impl Pluck {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        let wire = Wire {
            line: vec![0.0; 2_048],
            head: 0,
            delay: 100.0,
            kept: 0.0,
            last: 0.0,
            pull: 0.0,
            level: 0.0,
            pan: 0.0,
            wait: 0,
        };
        Self {
            strings: vec![wire; STRINGS],
            turn: 0,
            hiss: Hiss::new(rng),
            bright: knobs.get("bright", 0.5),
            ring_s: knobs.get("ring_s", 1.2),
            bend: knobs.get("bend", 0.0),
            nail: knobs.get("nail", 0.5),
            body: Biquad::bandpass(knobs.get("body_hz", 210.0), 1.1),
            drive: knobs.get("drive", 1.0),
            strum_s: knobs.get("strum_s", 0.012),
        }
    }
}

impl Instrument for Pluck {
    fn hit(&mut self, hit: &Hit) {
        for (order, &note) in hit.notes().iter().enumerate() {
            self.turn = (self.turn + 1) % STRINGS;
            let hz = note_hz(note);
            let wire = &mut self.strings[self.turn];
            wire.delay = RATE / hz - 0.5;
            // Loss per lap that makes the string last `ring_s`, shorter up high.
            let ring_s = self.ring_s * (220.0 / hz).powf(0.4);
            wire.kept = (-1.0 / (ring_s * hz)).exp();
            wire.level = hit.strength;
            wire.pull = self.bend * hit.strength;
            wire.pan = if self.turn.is_multiple_of(2) {
                -0.18
            } else {
                0.18
            };
            wire.wait = (order as f32 * self.strum_s * RATE) as usize;
            wire.last = 0.0;
            // The burst: softer hands and duller strings lose the top.
            let lap = wire.delay.ceil() as usize + 2;
            let dull = 0.15 + 0.85 * self.nail * (0.5 + 0.5 * hit.strength);
            let mut smooth = 0.0;
            let mut burst: Vec<f32> = (0..lap)
                .map(|_| {
                    smooth += (self.hiss.next() - smooth) * dull;
                    smooth
                })
                .collect();
            // Struck a fifth of the way along, some harmonics never sound.
            let near = lap / 5;
            for at in (near..lap).rev() {
                burst[at] -= 0.7 * burst[at - near];
            }
            let mean = burst.iter().sum::<f32>() / lap as f32;
            let size = wire.line.len();
            for (at, sample) in burst.iter().enumerate() {
                wire.line[(wire.head + size - lap + at) % size] = (sample - mean) * hit.strength;
            }
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let mut out = [0.0; 2];
        for wire in self.strings.iter_mut().filter(|wire| wire.level > 1.0e-4) {
            if wire.wait > 0 {
                wire.wait -= 1;
                continue;
            }
            let size = wire.line.len();
            let delay = wire.delay * (1.0 - wire.pull);
            wire.pull *= 0.999_6;
            let whole = delay as usize;
            let part = delay - whole as f32;
            let near = wire.line[(wire.head + size - whole) % size];
            let far = wire.line[(wire.head + size - whole - 1) % size];
            let heard = near + (far - near) * part;
            let blend = 0.5 + 0.5 * self.bright;
            let next = (heard * blend + wire.last * (1.0 - blend)) * wire.kept;
            wire.last = heard;
            wire.line[wire.head] = next;
            wire.head = (wire.head + 1) % size;
            wire.level = wire.level * 0.999_9 + next.abs() * 0.000_1;
            out[0] += heard * (1.0 - wire.pan);
            out[1] += heard * (1.0 + wire.pan);
        }
        let mid = (out[0] + out[1]) * 0.5;
        let body = self.body.run(mid) * 0.9;
        out.map(|side| warm((side + body) * self.drive * 1.3))
    }
}

/// Electric piano: a soft tine with a bell on the attack, swaying left and right.
pub(crate) struct Keys {
    notes: [Tine; 10],
    turn: usize,
    sway: Phase,
    sway_depth: f32,
    bark: f32,
    ring_fade: f32,
    drive: f32,
}

#[derive(Clone, Copy)]
struct Tine {
    hz: f32,
    tone: Phase,
    bell: Phase,
    ring: f32,
    strike: f32,
    held: Swell,
}

impl Keys {
    pub fn new(knobs: &mut Knobs) -> Self {
        let tine = Tine {
            hz: 0.0,
            tone: Phase::default(),
            bell: Phase::default(),
            ring: 0.0,
            strike: 0.0,
            held: Swell::new(0.003, knobs.get("fall_s", 0.18)),
        };
        Self {
            notes: [tine; 10],
            turn: 0,
            sway: Phase::default(),
            sway_depth: knobs.get("sway", 0.35),
            bark: knobs.get("bark", 0.9),
            ring_fade: fade(knobs.get("ring_s", 1.6)),
            drive: knobs.get("drive", 1.1),
        }
    }
}

impl Instrument for Keys {
    fn hit(&mut self, hit: &Hit) {
        for &note in hit.notes() {
            self.turn = (self.turn + 1) % self.notes.len();
            let tine = &mut self.notes[self.turn];
            tine.hz = note_hz(note);
            tine.ring = 1.0;
            tine.strike = hit.strength;
            tine.held.open(hit.gate(), hit.strength);
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let mut sound = 0.0;
        for tine in self.notes.iter_mut().filter(|tine| !tine.held.is_silent()) {
            let bell = tine.bell.sine(tine.hz * 7.0) * tine.strike * tine.strike * 0.35;
            let phase = tine.tone.step(tine.hz);
            let body = (TAU * phase).sin() * self.bark * tine.strike;
            sound += (TAU * phase + body + bell).sin() * tine.ring * tine.held.next();
            tine.ring *= self.ring_fade;
            tine.strike *= 0.999_85;
        }
        let sway = self.sway.sine(4.6) * self.sway_depth;
        let sound = warm(sound * 0.42 * self.drive);
        [sound * (1.0 + sway), sound * (1.0 - sway)]
    }
}

/// Chords that are held: a string section, or with `choir` people singing "ah".
pub(crate) struct Pad {
    notes: [Section; 2 * MOST_NOTES],
    turn: usize,
    filters: [Sweep; 2],
    cutoff_hz: f32,
    choir: f32,
    wide: f32,
    shake: Phase,
    mouths: [[Biquad; 3]; 2],
}

#[derive(Clone, Copy)]
struct Section {
    hz: f32,
    bows: [Phase; 3],
    held: Swell,
}

impl Pad {
    pub fn new(knobs: &mut Knobs) -> Self {
        let section = Section {
            hz: 0.0,
            bows: [Phase(0.1), Phase(0.45), Phase(0.8)],
            held: Swell::new(knobs.get("rise_s", 0.18), knobs.get("fall_s", 0.35)),
        };
        // Formants of an open "ah", or of a closed "oo".
        let open = knobs.get("vowel", 1.0);
        let mouth = [
            Biquad::bandpass(330.0 + 400.0 * open, 5.0),
            Biquad::bandpass(800.0 + 330.0 * open, 6.0),
            Biquad::bandpass(2_500.0, 7.0),
        ];
        Self {
            notes: [section; 2 * MOST_NOTES],
            turn: 0,
            filters: [Sweep::default(), Sweep::default()],
            cutoff_hz: knobs.get("cutoff_hz", 1_400.0),
            choir: knobs.get("choir", 0.0),
            wide: knobs.get("wide", 0.007),
            shake: Phase::default(),
            mouths: [mouth.clone(), mouth],
        }
    }
}

impl Instrument for Pad {
    fn hit(&mut self, hit: &Hit) {
        for &note in hit.notes() {
            self.turn = (self.turn + 1) % self.notes.len();
            let section = &mut self.notes[self.turn];
            section.hz = note_hz(note);
            section.held.open(hit.gate(), hit.strength);
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let shake = 1.0 + 0.003 * self.shake.sine(5.1);
        let mut sides = [0.0; 2];
        for section in self.notes.iter_mut().filter(|s| !s.held.is_silent()) {
            let level = section.held.next();
            let hz = section.hz * shake;
            let [low, mid, high] = &mut section.bows;
            let middle = mid.saw(hz) * 0.7;
            sides[0] += (low.saw(hz * (1.0 - self.wide)) + middle) * level;
            sides[1] += (high.saw(hz * (1.0 + self.wide)) + middle) * level;
        }
        let mut out = [0.0; 2];
        for (side, out) in out.iter_mut().enumerate() {
            let raw = sides[side] * 0.3;
            let bowed = self.filters[side].low(raw, self.cutoff_hz, 1.1);
            let [one, two, three] = &mut self.mouths[side];
            let sung = one.run(raw) * 1.5 + two.run(raw) * 1.2 + three.run(raw) * 0.35;
            *out = bowed + (sung * 1.6 - bowed) * self.choir;
        }
        out
    }
}

/// A flute with more breath than technique.
pub(crate) struct Flute {
    tone: Phase,
    pitch: Glide,
    swell: Swell,
    hiss: Hiss,
    air: Biquad,
    breath: f32,
    puff: f32,
    shake: Phase,
    age: f32,
}

impl Flute {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            tone: Phase::default(),
            pitch: Glide::new(knobs.get("slide_s", 0.03)),
            swell: Swell::new(0.025, knobs.get("fall_s", 0.07)),
            hiss: Hiss::new(rng),
            air: Biquad::bandpass(2_100.0, 0.8),
            breath: knobs.get("breath", 0.3),
            puff: 0.0,
            shake: Phase::default(),
            age: 0.0,
        }
    }
}

impl Instrument for Flute {
    fn hit(&mut self, hit: &Hit) {
        self.pitch
            .go(hit.hz(), hit.slide && self.swell.level > 0.05);
        self.swell.open(hit.gate(), hit.strength);
        self.puff = 1.0;
        self.age = 0.0;
    }

    fn next(&mut self) -> [f32; 2] {
        let base = self.pitch.next();
        let level = self.swell.next();
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        self.age += (1.0 - self.age) * chase(0.3);
        self.puff *= 0.999_3;
        let shake = self.shake.sine(5.2) * self.age;
        let phase = TAU * self.tone.step(base * (1.0 + 0.005 * shake));
        let tone = phase.sin() + 0.28 * (2.0 * phase).sin() + 0.09 * (3.0 * phase).sin();
        let air = self.air.run(self.hiss.next()) * self.breath * (0.5 + self.puff);
        let sound = (tone * 0.7 + air) * level * (1.0 + 0.12 * shake);
        [sound; 2]
    }
}
