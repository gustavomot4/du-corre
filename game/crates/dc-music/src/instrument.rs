//! What every instrument has in common: a stroke comes in, stereo frames go out.

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{PI, TAU};

use dc_audio::SAMPLE_RATE;
use dc_audio::noise::Rng;
use serde::Deserialize;

use crate::{baile, drums, effects, keys, tones};

pub(crate) const RATE: f32 = SAMPLE_RATE as f32;
/// The widest chord a riff can ask for.
pub(crate) const MOST_NOTES: usize = 5;

/// One stroke, already in seconds.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hit {
    pub at_s: f32,
    pub gate_s: f32,
    pub notes: [u8; MOST_NOTES],
    pub count: u8,
    pub strength: f32,
    pub slide: bool,
    /// The other sound of a drum: open hat, high skin.
    pub second: bool,
}

impl Hit {
    pub fn notes(&self) -> &[u8] {
        &self.notes[..usize::from(self.count)]
    }

    pub fn hz(&self) -> f32 {
        note_hz(self.notes[0])
    }

    pub fn gate(&self) -> usize {
        (self.gate_s * RATE) as usize
    }
}

pub(crate) trait Instrument {
    fn hit(&mut self, hit: &Hit);

    /// The next stereo frame.
    fn next(&mut self) -> [f32; 2];

    /// How hard it is pushing the others down right now, 0..1. Only the kick does.
    fn push(&self) -> f32 {
        0.0
    }
}

/// The instruments a song can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Voice {
    Kick,
    /// Atabaque of the tamborzão: low skin, and high with `H`/`h`.
    Skin,
    Agogo,
    Clap,
    Hat,
    /// Any tuned drum: tom, taiko, block, clave. `H`/`h` plays it higher.
    Drum,
    Shaker,
    /// Mouth percussion of funk: `x` "tum", `h` "tcha".
    Mouth,
    /// Tin can of brega funk: `x` low, `h` high.
    Tin,
    Bass,
    Cowbell,
    Brass,
    Bell,
    Stab,
    /// Plucked string: guitar, koto, shamisen.
    Pluck,
    /// Electric piano.
    Keys,
    /// Held chords: strings, or a choir with `choir = 1`.
    Pad,
    /// One voice with glide: the whistle of g-funk, the scream of the automotivo.
    Lead,
    Flute,
    Berimbau,
    /// Drops that climb while they fade.
    Bubble,
    /// From a referee's whistle to the piercing "tuim".
    Whistle,
    Crash,
    /// Noise that climbs for as long as the note lasts.
    Riser,
    Boom,
    Siren,
    Horn,
    /// Dust of an old record.
    Dust,
}

impl Voice {
    pub fn is_drum(self) -> bool {
        use Voice::*;
        matches!(
            self,
            Kick | Skin | Agogo | Clap | Hat | Drum | Shaker | Mouth | Tin | Crash | Boom
        )
    }

    pub fn build(self, knobs: &mut Knobs, rng: &mut Rng) -> Box<dyn Instrument> {
        match self {
            Voice::Kick => Box::new(drums::Kick::new(knobs)),
            Voice::Skin => Box::new(drums::Skin::new(knobs, rng)),
            Voice::Agogo => Box::new(drums::Agogo::new(knobs)),
            Voice::Clap => Box::new(drums::Clap::new(knobs, rng)),
            Voice::Hat => Box::new(drums::Hat::new(knobs, rng)),
            Voice::Drum => Box::new(drums::Drum::new(knobs, rng)),
            Voice::Shaker => Box::new(drums::Shaker::new(knobs, rng)),
            Voice::Mouth => Box::new(drums::Mouth::new(knobs, rng)),
            Voice::Tin => Box::new(baile::Tin::new(knobs, rng)),
            Voice::Berimbau => Box::new(baile::Berimbau::new(knobs, rng)),
            Voice::Bubble => Box::new(baile::Bubble::new(knobs)),
            Voice::Whistle => Box::new(baile::Whistle::new(knobs, rng)),
            Voice::Bass => Box::new(tones::Bass::new(knobs)),
            Voice::Cowbell => Box::new(tones::Cowbell::new(knobs)),
            Voice::Brass => Box::new(tones::Brass::new(knobs)),
            Voice::Bell => Box::new(tones::Bell::new(knobs)),
            Voice::Stab => Box::new(tones::Stab::new(knobs)),
            Voice::Lead => Box::new(tones::Lead::new(knobs)),
            Voice::Pluck => Box::new(keys::Pluck::new(knobs, rng)),
            Voice::Keys => Box::new(keys::Keys::new(knobs)),
            Voice::Pad => Box::new(keys::Pad::new(knobs)),
            Voice::Flute => Box::new(keys::Flute::new(knobs, rng)),
            Voice::Crash => Box::new(effects::Crash::new(knobs, rng)),
            Voice::Riser => Box::new(effects::Riser::new(knobs, rng)),
            Voice::Boom => Box::new(effects::Boom::new(knobs, rng)),
            Voice::Siren => Box::new(effects::Siren::new(knobs)),
            Voice::Horn => Box::new(effects::Horn::new(knobs)),
            Voice::Dust => Box::new(effects::Dust::new(knobs, rng)),
        }
    }

    /// Refuses a shape with something this instrument does not have.
    pub fn check(self, shape: &BTreeMap<String, f32>) -> Result<(), String> {
        let mut knobs = Knobs::new(shape);
        self.build(&mut knobs, &mut Rng::new(0, 0));
        match shape.keys().find(|key| !knobs.asked.contains(key.as_str())) {
            Some(key) => Err(format!("{self:?} has no {key}")),
            None => Ok(()),
        }
    }
}

/// The `shape` of a track, read by the instrument that knows what each part means.
pub(crate) struct Knobs<'a> {
    set: &'a BTreeMap<String, f32>,
    asked: BTreeSet<&'static str>,
}

impl<'a> Knobs<'a> {
    pub fn new(set: &'a BTreeMap<String, f32>) -> Self {
        Self {
            set,
            asked: BTreeSet::new(),
        }
    }

    pub fn get(&mut self, name: &'static str, usual: f32) -> f32 {
        self.asked.insert(name);
        self.set.get(name).copied().unwrap_or(usual)
    }
}

pub(crate) fn note_hz(note: u8) -> f32 {
    440.0 * 2.0_f32.powf((f32::from(note) - 69.0) / 12.0)
}

/// Factor per frame that fades to 1/e in `tau_s`.
pub(crate) fn fade(tau_s: f32) -> f32 {
    (-1.0 / (tau_s.max(1.0e-4) * RATE)).exp()
}

/// Share of the way to a target covered per frame, for a time constant `tau_s`.
pub(crate) fn chase(tau_s: f32) -> f32 {
    1.0 - fade(tau_s)
}

/// Bends peaks like an overdriven amplifier. Passes 1 at about 2.
pub(crate) fn warm(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    let square = x * x;
    x * (27.0 + square) / (27.0 + 9.0 * square)
}

/// An oscillator phase, 0..1.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Phase(pub f32);

impl Phase {
    pub fn step(&mut self, hz: f32) -> f32 {
        self.0 = (self.0 + hz / RATE).fract();
        self.0
    }

    pub fn sine(&mut self, hz: f32) -> f32 {
        (TAU * self.step(hz)).sin()
    }

    pub fn saw(&mut self, hz: f32) -> f32 {
        let phase = self.step(hz);
        2.0 * phase - 1.0 - corner(phase, hz / RATE)
    }

    pub fn square(&mut self, hz: f32) -> f32 {
        let phase = self.step(hz);
        let raw = if phase < 0.5 { 1.0 } else { -1.0 };
        raw + corner(phase, hz / RATE) - corner((phase + 0.5).fract(), hz / RATE)
    }
}

/// Rounds the jump of a saw or a square so it does not alias (PolyBLEP).
fn corner(phase: f32, step: f32) -> f32 {
    if step <= 0.0 {
        0.0
    } else if phase < step {
        let x = phase / step;
        x + x - x * x - 1.0
    } else if phase > 1.0 - step {
        let x = (phase - 1.0) / step;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// State-variable filter whose cutoff can move on every frame.
#[derive(Debug, Clone, Default)]
pub(crate) struct Sweep {
    low: f32,
    band: f32,
}

impl Sweep {
    /// Low-pass. `damp` runs from 0.22, ringing, to 1.4, flat.
    pub fn low(&mut self, input: f32, cutoff_hz: f32, damp: f32) -> f32 {
        let w = PI * cutoff_hz.clamp(30.0, 9_500.0) / RATE;
        let open = (2.0 * w * (1.0 - w * w / 6.0)).clamp(0.002, 0.85);
        let high = input - self.low - damp.clamp(0.22, 1.4) * self.band;
        self.band = (self.band + open * high).clamp(-4.0, 4.0);
        self.low = (self.low + open * self.band).clamp(-4.0, 4.0);
        self.low
    }

    pub fn band(&mut self, input: f32, cutoff_hz: f32, damp: f32) -> f32 {
        self.low(input, cutoff_hz, damp);
        self.band
    }
}

/// White noise read as a ring, so that it costs one lookup.
pub(crate) struct Hiss {
    ring: Vec<f32>,
    at: usize,
}

impl Hiss {
    pub fn new(rng: &mut Rng) -> Self {
        Self {
            ring: rng.white(1 << 15),
            at: 0,
        }
    }

    pub fn next(&mut self) -> f32 {
        self.at = (self.at + 1) % self.ring.len();
        self.ring[self.at]
    }

    /// Two readings far apart, for the left and the right.
    pub fn pair(&mut self) -> [f32; 2] {
        let left = self.next();
        [left, self.ring[(self.at + 7_919) % self.ring.len()]]
    }
}

/// Loudness of a held note: rises, stays while the gate is open, falls.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Swell {
    pub level: f32,
    left: usize,
    strength: f32,
    rise: f32,
    fall: f32,
}

impl Swell {
    pub fn new(rise_s: f32, fall_s: f32) -> Self {
        Self {
            level: 0.0,
            left: 0,
            strength: 0.0,
            rise: chase(rise_s),
            fall: chase(fall_s),
        }
    }

    pub fn open(&mut self, frames: usize, strength: f32) {
        self.left = frames.max(1);
        self.strength = strength;
    }

    pub fn is_silent(&self) -> bool {
        self.left == 0 && self.level < 1.0e-5
    }

    pub fn next(&mut self) -> f32 {
        let target = if self.left > 0 {
            self.left -= 1;
            self.strength
        } else {
            0.0
        };
        let rate = if target > self.level {
            self.rise
        } else {
            self.fall
        };
        self.level += (target - self.level) * rate;
        self.level
    }
}

/// Pitch that jumps to a new note or slides to it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Glide {
    hz: f32,
    target_hz: f32,
    rate: f32,
}

impl Glide {
    pub fn new(slide_s: f32) -> Self {
        Self {
            hz: 0.0,
            target_hz: 0.0,
            rate: chase(slide_s),
        }
    }

    pub fn go(&mut self, hz: f32, slide: bool) {
        self.target_hz = hz;
        if !slide || self.hz == 0.0 {
            self.hz = hz;
        }
    }

    pub fn next(&mut self) -> f32 {
        self.hz += (self.target_hz - self.hz) * self.rate;
        self.hz
    }
}
