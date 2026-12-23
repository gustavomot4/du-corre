//! What sits between the parts of a song: crashes, risers, sirens and dust.

use std::f32::consts::FRAC_PI_2;

use dc_audio::dsp::{Biquad, OnePole};
use dc_audio::noise::Rng;

use crate::instrument::{Hiss, Hit, Instrument, Knobs, Phase, RATE, Sweep, Swell, fade, warm};

/// Cymbal: bright noise that rings out.
pub(crate) struct Crash {
    hiss: Hiss,
    shine: [Biquad; 2],
    level: f32,
    level_fade: f32,
}

impl Crash {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        let tone_hz = knobs.get("tone_hz", 4_200.0);
        Self {
            hiss: Hiss::new(rng),
            shine: [
                Biquad::highpass(tone_hz, 0.7),
                Biquad::highpass(tone_hz, 0.7),
            ],
            level: 0.0,
            level_fade: fade(knobs.get("ring_s", 0.7)),
        }
    }
}

impl Instrument for Crash {
    fn hit(&mut self, hit: &Hit) {
        self.level = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < 1.0e-5 {
            return [0.0; 2];
        }
        let hiss = self.hiss.pair();
        self.level *= self.level_fade;
        [0, 1].map(|side| self.shine[side].run(hiss[side]) * self.level * 0.6)
    }
}

/// Noise and a tone that climb together until the note ends.
pub(crate) struct Riser {
    hiss: Hiss,
    band: [Sweep; 2],
    tone: Phase,
    hz: f32,
    done: usize,
    length: usize,
    strength: f32,
    tone_gain: f32,
}

impl Riser {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            hiss: Hiss::new(rng),
            band: [Sweep::default(), Sweep::default()],
            tone: Phase::default(),
            hz: 0.0,
            done: 0,
            length: 0,
            strength: 0.0,
            tone_gain: knobs.get("tone", 0.3),
        }
    }
}

impl Instrument for Riser {
    fn hit(&mut self, hit: &Hit) {
        self.hz = hit.hz();
        self.done = 0;
        self.length = hit.gate();
        self.strength = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.done >= self.length {
            return [0.0; 2];
        }
        let way = self.done as f32 / self.length as f32;
        self.done += 1;
        let hiss = self.hiss.pair();
        let cutoff = 300.0 * 18.0_f32.powf(way);
        let tone = self.tone.saw(self.hz * 2.0_f32.powf(way)) * self.tone_gain;
        let level = way * way * self.strength;
        [0, 1].map(|side| warm(self.band[side].band(hiss[side] + tone, cutoff, 0.5)) * level)
    }
}

/// The hit under a drop: a very low sine that keeps falling.
pub(crate) struct Boom {
    sub: Phase,
    level: f32,
    fall: f32,
    hiss: Hiss,
    dust: OnePole,
    tune_hz: f32,
    level_fade: f32,
}

impl Boom {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            sub: Phase::default(),
            level: 0.0,
            fall: 0.0,
            hiss: Hiss::new(rng),
            dust: OnePole::new(420.0),
            tune_hz: knobs.get("tune_hz", 34.0),
            level_fade: fade(knobs.get("ring_s", 0.7)),
        }
    }
}

impl Instrument for Boom {
    fn hit(&mut self, hit: &Hit) {
        self.sub = Phase::default();
        self.level = hit.strength;
        self.fall = 1.0;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < 1.0e-5 {
            return [0.0; 2];
        }
        let low = self.sub.sine(self.tune_hz * (1.0 + 1.6 * self.fall));
        let dust = self.dust.run(self.hiss.next()) * self.fall * 2.0;
        self.fall *= 0.999_9;
        let sound = warm((low + dust) * 1.6) * self.level;
        self.level *= self.level_fade;
        [sound; 2]
    }
}

/// Siren of a sound system. The note is its middle.
pub(crate) struct Siren {
    tone: Phase,
    turn: Phase,
    hz: f32,
    swell: Swell,
    rate_hz: f32,
    reach: f32,
    two_tone: f32,
    soft: OnePole,
}

impl Siren {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            tone: Phase::default(),
            turn: Phase::default(),
            hz: 0.0,
            swell: Swell::new(0.03, 0.12),
            rate_hz: knobs.get("rate_hz", 1.4),
            reach: knobs.get("reach", 0.3),
            two_tone: knobs.get("two_tone", 0.0),
            soft: OnePole::new(knobs.get("tone_hz", 2_400.0)),
        }
    }
}

impl Instrument for Siren {
    fn hit(&mut self, hit: &Hit) {
        self.hz = hit.hz();
        self.turn = Phase::default();
        self.swell.open(hit.gate(), hit.strength);
    }

    fn next(&mut self) -> [f32; 2] {
        let level = self.swell.next();
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        let wave = self.turn.sine(self.rate_hz);
        let jump = if wave > 0.0 { 1.0 } else { -1.0 };
        let bend = wave + (jump - wave) * self.two_tone;
        let hz = self.hz * (1.0 + self.reach * bend);
        let sound = self.soft.run(self.tone.square(hz)) * level * 0.7;
        [sound; 2]
    }
}

/// Air horn of the party: three reeds that sag as the can empties.
pub(crate) struct Horn {
    reeds: [Phase; 6],
    hz: f32,
    age: f32,
    swell: Swell,
    filters: [Sweep; 2],
}

impl Horn {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            reeds: [0.0, 0.2, 0.4, 0.6, 0.8, 0.9].map(Phase),
            hz: 0.0,
            age: 0.0,
            swell: Swell::new(0.006, knobs.get("fall_s", 0.09)),
            filters: [Sweep::default(), Sweep::default()],
        }
    }
}

impl Instrument for Horn {
    fn hit(&mut self, hit: &Hit) {
        self.hz = hit.hz();
        self.age = 0.0;
        self.swell.open(hit.gate(), hit.strength);
    }

    fn next(&mut self) -> [f32; 2] {
        let level = self.swell.next();
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        self.age += 1.0 / RATE;
        let sag = 1.0 - 0.03 * (self.age * 1.5).min(1.0) + 0.04 * (-self.age * 40.0).exp();
        let mut sides = [0.0; 2];
        for (at, reed) in self.reeds.iter_mut().enumerate() {
            let ratio = [1.0, 1.26, 1.5][at % 3] * if at < 3 { 0.997 } else { 1.003 };
            sides[at / 3] += reed.saw(self.hz * ratio * sag);
        }
        [0, 1].map(|side| {
            warm(self.filters[side].low(sides[side] * 0.7, 3_200.0, 0.7) * 2.2) * level * 0.7
        })
    }
}

/// Crackle and rumble of an old record, for as long as the note lasts.
pub(crate) struct Dust {
    rng: Rng,
    hiss: Hiss,
    swell: Swell,
    crack: [f32; 2],
    crack_fade: f32,
    per_frame: f32,
    needle: [Biquad; 2],
    bed: OnePole,
}

impl Dust {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            hiss: Hiss::new(rng),
            rng: Rng::new((rng.unit() * 1.0e6) as u32, 0x4455_5354),
            swell: Swell::new(0.2, 0.3),
            crack: [0.0; 2],
            crack_fade: fade(0.000_5),
            per_frame: knobs.get("per_s", 14.0) / RATE,
            needle: [
                Biquad::bandpass(2_600.0, 0.8),
                Biquad::bandpass(3_100.0, 0.8),
            ],
            bed: OnePole::new(900.0),
        }
    }
}

impl Instrument for Dust {
    fn hit(&mut self, hit: &Hit) {
        self.swell.open(hit.gate(), hit.strength);
    }

    fn next(&mut self) -> [f32; 2] {
        let level = self.swell.next();
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        if self.rng.unit() < self.per_frame {
            let side = (self.rng.unit() * FRAC_PI_2).sin();
            let size = self.rng.unit().powi(2);
            self.crack = [size * side, size * (1.0 - side * side).sqrt()];
        }
        let bed = self.bed.run(self.hiss.next()) * 0.05;
        let out = [0, 1].map(|side| (self.needle[side].run(self.crack[side]) * 4.0 + bed) * level);
        self.crack = self.crack.map(|crack| crack * self.crack_fade);
        out
    }
}
