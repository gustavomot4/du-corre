//! What makes each beat of the funk parties its own: berimbau, bubbles, the
//! piercing whistle and the tin of brega funk.

use std::f32::consts::TAU;

use dc_audio::dsp::Biquad;
use dc_audio::noise::Rng;

use crate::instrument::{
    Glide, Hiss, Hit, Instrument, Knobs, Phase, RATE, Sweep, Swell, chase, fade, note_hz, warm,
};

const OVERTONES: usize = 12;
/// Softer than this, the coin rests on the wire and it only buzzes.
const MUTED_UNDER: f32 = 0.7;

/// A steel wire on a bow, with a gourd that opens and closes on the belly and a
/// rattle in the hand that strikes. `~` presses the coin without striking again,
/// and a soft note is the buzz of the coin half way.
pub(crate) struct Berimbau {
    wire: Phase,
    pitch: Glide,
    levels: [f32; OVERTONES],
    fades: [f32; OVERTONES],
    muted_fade: f32,
    muted: bool,
    age_s: f32,
    strike: f32,
    buzz: f32,
    rattle: f32,
    strike_fade: f32,
    buzz_fade: f32,
    rattle_fade: f32,
    hiss: Hiss,
    stick: Biquad,
    seeds: Biquad,
    gourd: Sweep,
    wah: f32,
    caxixi: f32,
    drive: f32,
}

impl Berimbau {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        let ring_s = knobs.get("ring_s", 0.55);
        let mut fades = [0.0; OVERTONES];
        for (order, slot) in fades.iter_mut().enumerate() {
            *slot = fade(ring_s / (1.0 + 0.32 * order as f32));
        }
        Self {
            wire: Phase::default(),
            pitch: Glide::new(knobs.get("slide_s", 0.022)),
            levels: [0.0; OVERTONES],
            fades,
            muted_fade: fade(0.035),
            muted: false,
            age_s: 0.0,
            strike: 0.0,
            buzz: 0.0,
            rattle: 0.0,
            strike_fade: fade(0.004),
            buzz_fade: fade(0.05),
            rattle_fade: fade(0.045),
            hiss: Hiss::new(rng),
            stick: Biquad::bandpass(2_300.0, 1.2),
            seeds: Biquad::bandpass(5_200.0, 1.1),
            gourd: Sweep::default(),
            wah: knobs.get("wah", 1.0),
            caxixi: knobs.get("caxixi", 0.5),
            drive: knobs.get("drive", 1.5),
        }
    }
}

impl Instrument for Berimbau {
    fn hit(&mut self, hit: &Hit) {
        let ringing = self.levels[0] > 0.02;
        self.pitch.go(hit.hz(), hit.slide && ringing);
        if hit.slide && ringing {
            return;
        }
        self.muted = hit.strength < MUTED_UNDER;
        self.age_s = 0.0;
        self.strike = hit.strength;
        self.rattle = hit.strength * self.caxixi;
        self.buzz = if self.muted { 0.9 } else { 0.18 };
        for (order, level) in self.levels.iter_mut().enumerate() {
            // Struck near the end of the wire: hardly any overtone is missing.
            let place = (std::f32::consts::PI * (order + 1) as f32 * 0.13)
                .sin()
                .abs();
            *level = hit.strength * place / (1.0 + 0.35 * order as f32) * 1.9;
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let hiss = self.hiss.next();
        let rattle = self.seeds.run(hiss) * self.rattle;
        self.rattle *= self.rattle_fade;
        if self.levels[0] < 1.0e-5 {
            return [rattle * 0.9, rattle];
        }
        self.age_s += 1.0 / RATE;
        let phase = TAU * self.wire.step(self.pitch.next());
        let mut wire = 0.0;
        for (order, (level, fade)) in self.levels.iter_mut().zip(self.fades).enumerate() {
            wire += (phase * (order + 1) as f32).sin() * *level;
            *level *= if self.muted { self.muted_fade } else { fade };
        }
        // The coin chatters against the wire once on each turn.
        let chatter = if self.wire.0 < 0.22 { 1.0 } else { -0.28 };
        let buzz = chatter * self.buzz * 0.5;
        self.buzz *= self.buzz_fade;
        let stick = self.stick.run(hiss) * self.strike * 1.4;
        self.strike *= self.strike_fade;
        // The gourd leaves the belly and comes back.
        let open = (self.age_s / 0.07).min(1.0) * (-self.age_s / 0.32).exp() * 1.6;
        let mouth = 330.0 + 1_150.0 * open * self.wah;
        let raw = wire + buzz;
        let sound =
            warm((raw * 0.42 + self.gourd.band(raw, mouth, 0.42) * 0.85 + stick) * self.drive);
        [sound + rattle * 0.9, sound + rattle]
    }
}

/// Drops falling in a deep glass: each note climbs while it fades.
pub(crate) struct Bubble {
    drops: [Drop; 6],
    turn: usize,
    /// Octaves that a drop climbs.
    rise: f32,
    climb: f32,
    level_fade: f32,
    drive: f32,
    wide: f32,
}

#[derive(Clone, Copy, Default)]
struct Drop {
    phase: Phase,
    hz: f32,
    level: f32,
    swell: f32,
    climbed: f32,
    side: f32,
}

impl Bubble {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            drops: [Drop::default(); 6],
            turn: 0,
            rise: knobs.get("rise", 1.3),
            climb: chase(knobs.get("climb_s", 0.05)),
            level_fade: fade(knobs.get("ring_s", 0.06)),
            drive: knobs.get("drive", 1.3),
            wide: knobs.get("wide", 0.35),
        }
    }
}

impl Instrument for Bubble {
    fn hit(&mut self, hit: &Hit) {
        for &note in hit.notes() {
            self.turn = (self.turn + 1) % self.drops.len();
            let side = if self.turn.is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            self.drops[self.turn] = Drop {
                hz: note_hz(note),
                level: hit.strength,
                side: side * self.wide,
                ..Drop::default()
            };
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let mut out = [0.0; 2];
        for drop in self.drops.iter_mut().filter(|drop| drop.level > 1.0e-5) {
            drop.climbed += (1.0 - drop.climbed) * self.climb;
            drop.swell += (1.0 - drop.swell) * 0.012;
            let hz = drop.hz * 2.0_f32.powf(self.rise * drop.climbed * drop.climbed);
            let round = drop.phase.sine(hz);
            let sound = warm((round + 0.18 * round * round) * self.drive) * drop.level * drop.swell;
            drop.level *= self.level_fade;
            out[0] += sound * (1.0 - drop.side);
            out[1] += sound * (1.0 + drop.side);
        }
        out
    }
}

/// A whistle that goes through the wall. `drive` takes it from a referee's
/// whistle to the "tuim" of the bruxaria, and `pea` rolls inside it.
pub(crate) struct Whistle {
    tone: Phase,
    pea_phase: Phase,
    pitch: Glide,
    swell: Swell,
    hiss: Hiss,
    air: Sweep,
    pea: f32,
    breath: f32,
    drive: f32,
    fall: f32,
    dive: f32,
    dive_fade: f32,
}

impl Whistle {
    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            tone: Phase::default(),
            pea_phase: Phase::default(),
            pitch: Glide::new(knobs.get("slide_s", 0.018)),
            swell: Swell::new(0.003, knobs.get("fall_s", 0.03)),
            hiss: Hiss::new(rng),
            air: Sweep::default(),
            pea: knobs.get("pea", 0.0),
            breath: knobs.get("breath", 0.12),
            drive: knobs.get("drive", 1.0),
            fall: 0.0,
            dive: knobs.get("dive", 0.0),
            dive_fade: fade(knobs.get("dive_s", 0.03)),
        }
    }
}

impl Instrument for Whistle {
    fn hit(&mut self, hit: &Hit) {
        let slide = hit.slide && self.swell.level > 0.05;
        self.pitch.go(hit.hz(), slide);
        self.swell.open(hit.gate(), hit.strength);
        if !slide {
            self.fall = 1.0;
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let base = self.pitch.next();
        let level = self.swell.next();
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        self.fall *= self.dive_fade;
        let roll = self.pea_phase.sine(31.0) * self.pea;
        let hz = base * (1.0 + 0.045 * roll + self.dive * self.fall);
        let tone = self.tone.sine(hz.min(9_000.0));
        let air = self.air.band(self.hiss.next(), hz, 0.3) * self.breath;
        let loud = level * (1.0 - 0.35 * self.pea * (0.5 + 0.5 * roll));
        let sound = warm((tone + air) * self.drive) / warm(self.drive).max(0.3) * loud * 0.7;
        [sound; 2]
    }
}

/// A tin can with a stick: `x` low, `h` high.
pub(crate) struct Tin {
    modes: [Phase; 4],
    hz: f32,
    level: f32,
    click: f32,
    low_hz: f32,
    high_hz: f32,
    level_fade: f32,
    click_fade: f32,
    hiss: Hiss,
    rim: Biquad,
}

impl Tin {
    /// How a small metal shell rings, over its lowest note.
    const RATIOS: [f32; 4] = [1.0, 1.52, 2.27, 3.41];

    pub fn new(knobs: &mut Knobs, rng: &mut Rng) -> Self {
        Self {
            modes: [Phase::default(); 4],
            hz: 0.0,
            level: 0.0,
            click: 0.0,
            low_hz: knobs.get("low_hz", 760.0),
            high_hz: knobs.get("high_hz", 1_140.0),
            level_fade: fade(knobs.get("ring_s", 0.045)),
            click_fade: fade(0.005),
            hiss: Hiss::new(rng),
            rim: Biquad::bandpass(3_900.0, 1.0),
        }
    }
}

impl Instrument for Tin {
    fn hit(&mut self, hit: &Hit) {
        self.hz = if hit.second {
            self.high_hz
        } else {
            self.low_hz
        };
        self.level = hit.strength;
        self.click = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < 1.0e-5 {
            return [0.0; 2];
        }
        let shell: f32 = self
            .modes
            .iter_mut()
            .zip(Self::RATIOS)
            .enumerate()
            .map(|(order, (phase, ratio))| phase.sine(self.hz * ratio) / (1.0 + 0.5 * order as f32))
            .sum();
        let click = self.rim.run(self.hiss.next()) * self.click;
        let sound = warm((shell * 0.6 * self.level + click) * 1.6);
        self.level *= self.level_fade;
        self.click *= self.click_fade;
        [sound, sound * 0.9]
    }
}
