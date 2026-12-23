//! Kick, skins, claps, hats and the rest of the percussion.

use dc_audio::dsp::Biquad;
use dc_audio::noise::Rng;

use crate::instrument::{Hiss, Hit, Instrument, Knobs, Phase, RATE, fade, warm};

/// The six squares inside the hats of a TR-808, Hz.
const HAT_MODES_HZ: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];
const SILENCE: f32 = 1.0e-5;

/// A sine that falls into place, with a click on top. It also says how much the
/// rest of the song has to make room.
pub(crate) struct Kick {
    body: Phase,
    snap: Phase,
    level: f32,
    fall: f32,
    click: f32,
    push: f32,
    tune_hz: f32,
    sweep_hz: f32,
    click_gain: f32,
    drive: f32,
    level_fade: f32,
    fall_fade: f32,
    click_fade: f32,
    push_fade: f32,
}

impl Kick {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            body: Phase::default(),
            snap: Phase::default(),
            level: 0.0,
            fall: 0.0,
            click: 0.0,
            push: 0.0,
            tune_hz: knobs.get("tune_hz", 45.0),
            sweep_hz: knobs.get("sweep_hz", 170.0),
            click_gain: knobs.get("click", 0.32),
            drive: knobs.get("drive", 1.85),
            level_fade: fade(knobs.get("body_s", 0.17)),
            fall_fade: fade(knobs.get("fall_s", 0.017)),
            click_fade: fade(0.003),
            push_fade: fade(knobs.get("push_s", 0.12)),
        }
    }
}

impl Instrument for Kick {
    fn hit(&mut self, hit: &Hit) {
        self.body = Phase::default();
        self.snap = Phase::default();
        self.level = hit.strength;
        self.fall = 1.0;
        self.click = hit.strength;
        self.push = self.push.max(hit.strength.min(1.0));
    }

    fn next(&mut self) -> [f32; 2] {
        self.push *= self.push_fade;
        if self.level < SILENCE {
            return [0.0; 2];
        }
        let body = self.body.sine(self.tune_hz + self.sweep_hz * self.fall) * self.level;
        let click = self.snap.sine(980.0) * self.click * self.click_gain;
        self.level *= self.level_fade;
        self.fall *= self.fall_fade;
        self.click *= self.click_fade;
        [warm((body + click) * self.drive); 2]
    }

    fn push(&self) -> f32 {
        self.push
    }
}

/// Atabaque of the tamborzão: a skin with two tones and a slap.
pub(crate) struct Skin {
    skin: Phase,
    overtone: Phase,
    hz: f32,
    level: f32,
    fall: f32,
    slap: f32,
    low_hz: f32,
    high_hz: f32,
    slap_gain: f32,
    level_fade: f32,
    fall_fade: f32,
    slap_fade: f32,
    hiss: Hiss,
    palm: Biquad,
}

impl Skin {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            skin: Phase::default(),
            overtone: Phase::default(),
            hz: 0.0,
            level: 0.0,
            fall: 0.0,
            slap: 0.0,
            low_hz: knobs.get("low_hz", 112.0),
            high_hz: knobs.get("high_hz", 148.0),
            slap_gain: knobs.get("slap", 0.65),
            level_fade: fade(knobs.get("ring_s", 0.115)),
            fall_fade: fade(0.018),
            slap_fade: fade(0.011),
            hiss: Hiss::new(rng),
            palm: Biquad::bandpass(880.0, 1.8),
        }
    }
}

impl Instrument for Skin {
    fn hit(&mut self, hit: &Hit) {
        self.skin = Phase::default();
        self.overtone = Phase::default();
        self.hz = if hit.second {
            self.high_hz
        } else {
            self.low_hz
        };
        self.level = hit.strength;
        self.fall = 1.0;
        self.slap = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < SILENCE {
            return [0.0; 2];
        }
        let hz = self.hz + 64.0 * self.fall;
        let slap = self.palm.run(self.hiss.next()) * self.slap * self.slap_gain;
        let drum = (self.skin.sine(hz) * 0.84 + self.overtone.sine(hz * 1.54) * 0.22) * self.level;
        self.level *= self.level_fade;
        self.fall *= self.fall_fade;
        self.slap *= self.slap_fade;
        let sound = warm((drum + slap) * 1.65);
        [sound * 0.94, sound * 0.86]
    }
}

pub(crate) struct Agogo {
    mouth: Phase,
    rim: Phase,
    hz: f32,
    level: f32,
    low_hz: f32,
    high_hz: f32,
    level_fade: f32,
}

impl Agogo {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            mouth: Phase::default(),
            rim: Phase::default(),
            hz: 0.0,
            level: 0.0,
            low_hz: knobs.get("low_hz", 620.0),
            high_hz: knobs.get("high_hz", 840.0),
            level_fade: fade(knobs.get("ring_s", 0.055)),
        }
    }
}

impl Instrument for Agogo {
    fn hit(&mut self, hit: &Hit) {
        self.hz = if hit.second {
            self.high_hz
        } else {
            self.low_hz
        };
        self.level = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < SILENCE {
            return [0.0; 2];
        }
        let sound =
            (self.mouth.sine(self.hz) * 0.78 + self.rim.sine(self.hz * 2.38) * 0.25) * self.level;
        self.level *= self.level_fade;
        [sound * 0.42, sound * 0.58]
    }
}

/// Snare and hand clap in one stroke. `clap` runs from a dry snare, 0, to only hands, 1.
pub(crate) struct Clap {
    hiss: Hiss,
    age: usize,
    ringing: bool,
    strength: f32,
    tone: [Phase; 2],
    tone_level: f32,
    wire: f32,
    tail: f32,
    clap: f32,
    snare: f32,
    tone_hz: f32,
    tone_fade: f32,
    wire_fade: f32,
    tail_fade: f32,
    hands: [Biquad; 2],
    air: [Biquad; 2],
}

impl Clap {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        let clap = knobs.get("clap", 0.7);
        Self {
            hiss: Hiss::new(rng),
            age: 0,
            ringing: false,
            strength: 0.0,
            tone: [Phase::default(); 2],
            tone_level: 0.0,
            wire: 0.0,
            tail: 0.0,
            clap,
            snare: knobs.get("snare", 1.0),
            tone_hz: knobs.get("tone_hz", 182.0),
            tone_fade: fade(0.030),
            wire_fade: fade(knobs.get("wire_s", 0.082)),
            tail_fade: fade(knobs.get("tail_s", 0.135)),
            hands: [1_180.0, 1_310.0].map(|hz| Biquad::bandpass(hz, 1.75)),
            air: [2_200.0, 2_450.0].map(|hz| Biquad::highpass(hz, 0.75)),
        }
    }
}

impl Instrument for Clap {
    fn hit(&mut self, hit: &Hit) {
        self.age = 0;
        self.ringing = true;
        self.strength = hit.strength;
        self.tone = [Phase::default(); 2];
        self.tone_level = hit.strength;
        self.wire = hit.strength;
        self.tail = 0.0;
    }

    fn next(&mut self) -> [f32; 2] {
        if !self.ringing {
            return [0.0; 2];
        }
        let hiss = self.hiss.pair();
        let ms = self.age as f32 * 1_000.0 / RATE;
        // Several hands never meet at the same instant.
        let burst = |from: f32, every: f32| {
            let since = ms - from;
            if (0.0..33.0).contains(&since) {
                1.0 / (1.0 + since % every * 0.55)
            } else {
                0.0
            }
        };
        let hands = [burst(0.0, 10.5), burst(2.0, 10.8)];
        if self.age == (0.031 * RATE) as usize {
            self.tail = self.strength * 0.58;
        }
        self.tail *= self.tail_fade;
        self.age += 1;

        let body = (self.tone[0].sine(self.tone_hz + 75.0 * self.tone_level) * 0.72
            + self.tone[1].sine(self.tone_hz * 1.846) * 0.28)
            * self.tone_level;
        self.tone_level *= self.tone_fade;

        let mut out = [0.0; 2];
        for (side, out) in out.iter_mut().enumerate() {
            let wire = self.air[side].run(hiss[side]) * self.wire;
            let clap = self.hands[side].run(hiss[side])
                * (hands[side] * self.strength + self.tail)
                * 1.4
                * self.clap;
            *out = warm((body * 0.68 + wire * 0.52) * self.snare + clap);
        }
        self.wire *= self.wire_fade;
        if self.wire < SILENCE && self.tail < SILENCE && ms > 40.0 {
            self.ringing = false;
        }
        out
    }
}

/// Metal hat. `H` and `h` leave it open, and the next stroke closes it.
pub(crate) struct Hat {
    metal: [Phase; 6],
    hiss: Hiss,
    level: f32,
    level_fade: f32,
    side: f32,
    closed_fade: f32,
    open_fade: f32,
    spread: f32,
    band: Biquad,
    high: Biquad,
}

impl Hat {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        let closed_fade = fade(knobs.get("closed_s", 0.034));
        Self {
            metal: [Phase::default(); 6],
            hiss: Hiss::new(rng),
            level: 0.0,
            level_fade: closed_fade,
            side: 1.0,
            closed_fade,
            open_fade: fade(knobs.get("open_s", 0.195)),
            spread: knobs.get("spread", 0.22),
            band: Biquad::bandpass(knobs.get("tone_hz", 8_200.0), 1.1),
            high: Biquad::highpass(6_400.0, 0.8),
        }
    }
}

impl Instrument for Hat {
    fn hit(&mut self, hit: &Hit) {
        self.level = hit.strength;
        self.level_fade = if hit.second {
            self.open_fade
        } else {
            self.closed_fade
        };
        self.side = -self.side;
    }

    fn next(&mut self) -> [f32; 2] {
        let metal: f32 = self
            .metal
            .iter_mut()
            .zip(HAT_MODES_HZ)
            .map(|(phase, hz)| if phase.step(hz) < 0.5 { 1.0 } else { -1.0 })
            .sum();
        let raw = metal * 0.14 + self.hiss.next() * 0.45;
        let sound = self.high.run(self.band.run(raw)) * self.level;
        self.level *= self.level_fade;
        let pan = self.side * self.spread;
        [sound * (1.0 - pan).min(1.0), sound * (1.0 + pan).min(1.0)]
    }
}

/// A tuned drum: a falling sine, an overtone and a stick.
pub(crate) struct Drum {
    body: Phase,
    overtone: Phase,
    hz: f32,
    level: f32,
    fall: f32,
    stick: f32,
    tune_hz: f32,
    high: f32,
    sweep: f32,
    ring: f32,
    stick_gain: f32,
    drive: f32,
    level_fade: f32,
    fall_fade: f32,
    stick_fade: f32,
    hiss: Hiss,
    wood: Biquad,
}

impl Drum {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            body: Phase::default(),
            overtone: Phase::default(),
            hz: 0.0,
            level: 0.0,
            fall: 0.0,
            stick: 0.0,
            tune_hz: knobs.get("tune_hz", 90.0),
            high: knobs.get("high", 1.35),
            sweep: knobs.get("sweep", 0.6),
            ring: knobs.get("overtone", 0.25),
            stick_gain: knobs.get("stick", 0.4),
            drive: knobs.get("drive", 1.4),
            level_fade: fade(knobs.get("ring_s", 0.22)),
            fall_fade: fade(knobs.get("fall_s", 0.03)),
            stick_fade: fade(knobs.get("stick_s", 0.012)),
            hiss: Hiss::new(rng),
            wood: Biquad::bandpass(knobs.get("stick_hz", 1_400.0), 0.9),
        }
    }
}

impl Instrument for Drum {
    fn hit(&mut self, hit: &Hit) {
        self.body = Phase::default();
        self.overtone = Phase::default();
        self.hz = self.tune_hz * if hit.second { self.high } else { 1.0 };
        self.level = hit.strength;
        self.fall = 1.0;
        self.stick = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < SILENCE {
            return [0.0; 2];
        }
        let hz = self.hz * (1.0 + self.sweep * self.fall);
        let skin = self.body.sine(hz) + self.overtone.sine(hz * 1.59) * self.ring * self.level;
        let stick = self.wood.run(self.hiss.next()) * self.stick * self.stick_gain;
        let sound = warm((skin * self.level + stick) * self.drive);
        self.level *= self.level_fade;
        self.fall *= self.fall_fade;
        self.stick *= self.stick_fade;
        [sound; 2]
    }
}

pub(crate) struct Shaker {
    hiss: Hiss,
    grains: Biquad,
    level: f32,
    swell: f32,
    level_fade: f32,
}

impl Shaker {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            hiss: Hiss::new(rng),
            grains: Biquad::bandpass(knobs.get("tone_hz", 5_600.0), 1.2),
            level: 0.0,
            swell: 0.0,
            level_fade: fade(knobs.get("ring_s", 0.035)),
        }
    }
}

impl Instrument for Shaker {
    fn hit(&mut self, hit: &Hit) {
        self.level = hit.strength;
        self.swell = 0.0;
    }

    fn next(&mut self) -> [f32; 2] {
        // The grains take a moment to reach the other wall.
        self.swell += (1.0 - self.swell) * 0.004;
        let sound = self.grains.run(self.hiss.next()) * self.level * self.swell;
        self.level *= self.level_fade;
        [sound * 0.8, sound]
    }
}

/// A mouth playing drums: a low "tum", and with `H`/`h` a sharp "tcha".
pub(crate) struct Mouth {
    chest: Phase,
    chest_level: f32,
    fall: f32,
    throat: Phase,
    vowel: f32,
    hiss: Hiss,
    age: usize,
    breath: f32,
    teeth: Biquad,
    lips: Biquad,
    formants: [Biquad; 2],
    chest_fade: f32,
    vowel_fade: f32,
    breath_fade: f32,
}

impl Mouth {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            chest: Phase::default(),
            chest_level: 0.0,
            fall: 0.0,
            throat: Phase::default(),
            vowel: 0.0,
            hiss: Hiss::new(rng),
            age: usize::MAX,
            breath: 0.0,
            teeth: Biquad::bandpass(3_400.0, 1.3),
            lips: Biquad::bandpass(1_500.0, 1.0),
            formants: [Biquad::bandpass(760.0, 4.0), Biquad::bandpass(1_320.0, 5.0)],
            chest_fade: fade(knobs.get("tum_s", 0.09)),
            vowel_fade: fade(knobs.get("tcha_s", 0.05)),
            breath_fade: fade(0.028),
        }
    }
}

impl Instrument for Mouth {
    fn hit(&mut self, hit: &Hit) {
        self.age = 0;
        if hit.second {
            self.breath = hit.strength;
            self.vowel = hit.strength;
        } else {
            self.chest = Phase::default();
            self.chest_level = hit.strength;
            self.fall = 1.0;
            self.breath = hit.strength * 0.25;
        }
    }

    fn next(&mut self) -> [f32; 2] {
        self.age = self.age.saturating_add(1);
        let hiss = self.hiss.next();
        let chest = self.chest.sine(82.0 + 90.0 * self.fall) * self.chest_level;
        let air = (self.teeth.run(hiss) + self.lips.run(hiss) * 0.5) * self.breath * 1.3;
        // The vowel comes after the consonant.
        let voiced = if self.age > (0.022 * RATE) as usize {
            let pulse = self.throat.saw(150.0) * self.vowel;
            self.vowel *= self.vowel_fade;
            self.formants[0].run(pulse) + self.formants[1].run(pulse) * 0.7
        } else {
            0.0
        };
        self.chest_level *= self.chest_fade;
        self.fall *= 0.9985;
        self.breath *= self.breath_fade;
        let sound = warm((chest * 0.9 + air + voiced * 1.1) * 1.5);
        [sound; 2]
    }
}
