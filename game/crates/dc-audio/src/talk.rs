//! The murmur of people talking on a pavement: a dozen and a half voices, none
//! of them saying a word that can be made out, with laughter and glasses.

use std::f32::consts::{PI, TAU};

use crate::dsp::{Biquad, OnePole, finish_loop};
use crate::noise::Rng;
use crate::{Loop, RATE};

const LOOP_S: f32 = 11.0;
const LEVEL_DB: f32 = -20.0;
const SPEAKERS: u32 = 17;
/// First three resonances of a, e, i, o and u in a man's throat, Hz.
const VOWELS: [[f32; 3]; 5] = [
    [730.0, 1_200.0, 2_500.0],
    [470.0, 1_800.0, 2_550.0],
    [300.0, 2_200.0, 2_950.0],
    [480.0, 860.0, 2_450.0],
    [330.0, 740.0, 2_300.0],
];
const SHARES: [f32; 3] = [1.0, 0.5, 0.22];
/// A syllable and the air between two sentences, s.
const SYLLABLE_S: [f32; 2] = [0.11, 0.23];
const BREATH_S: [f32; 2] = [0.4, 2.6];

struct Speaker {
    pitch_hz: f32,
    /// How much shorter than a man's the throat is.
    throat: f32,
    gain: f32,
    dull: OnePole,
}

fn between(rng: &mut Rng, [low, high]: [f32; 2]) -> f32 {
    low + (high - low) * rng.unit()
}

impl Speaker {
    fn draw(rng: &mut Rng) -> Self {
        let woman = rng.unit() < 0.5;
        // Some stand close by and most further away, where the highs are lost.
        let near = rng.unit().powi(2);
        Self {
            pitch_hz: between(rng, if woman { [185.0, 250.0] } else { [98.0, 150.0] }),
            throat: between(rng, if woman { [1.12, 1.2] } else { [0.96, 1.05] }),
            gain: 0.35 + 0.65 * near,
            dull: OnePole::new(1_500.0 + 3_200.0 * near),
        }
    }

    /// One syllable from `at`, on a ring.
    fn say(&mut self, ring: &mut [f32], rng: &mut Rng, at: usize, long_s: f32, pitch: f32) {
        let vowel = VOWELS[(rng.unit() * 4.99) as usize];
        let mut throat = vowel.map(|hz| Biquad::bandpass(hz * self.throat, 5.5));
        let mut hiss = Biquad::bandpass(between(rng, [2_600.0, 5_200.0]), 0.9);
        let len = (long_s * RATE) as usize;
        let hard = rng.unit() < 0.45;
        let mut phase = rng.unit();
        for k in 0..len {
            let along = k as f32 / len as f32;
            let hz = self.pitch_hz * pitch * (1.0 - 0.06 * along);
            phase += hz / RATE;
            // The cords snap shut once per turn: that is where the sound is.
            let mut source = if phase >= 1.0 {
                phase -= 1.0;
                6.0
            } else {
                -6.0 * hz / RATE
            };
            source += 0.05 * rng.signed();
            let open = (PI * along).sin().powf(0.7);
            let mut out = 0.0;
            for (part, share) in throat.iter_mut().zip(SHARES) {
                out += share * part.run(source);
            }
            // What comes before the vowel: an s, a t, a ch.
            let onset = (1.0 - along * 5.0).max(0.0);
            let consonant = if hard {
                0.16 * onset * hiss.run(rng.signed())
            } else {
                0.0
            };
            let at = (at + k) % ring.len();
            ring[at] += self.gain * self.dull.run(out * open + consonant);
        }
    }

    /// Goes on for a sentence. Returns how long it took, s.
    fn sentence(&mut self, ring: &mut [f32], rng: &mut Rng, at_s: f32) -> f32 {
        let count = 4 + (rng.unit() * 13.0) as usize;
        let mut clock = 0.0;
        let excited = between(rng, [0.96, 1.22]);
        for k in 0..count {
            let long = between(rng, SYLLABLE_S);
            // Starts high, comes down, and moves around on the way.
            let fall = 1.12 - 0.24 * k as f32 / count as f32;
            let pitch = fall * excited * between(rng, [0.93, 1.09]);
            self.say(ring, rng, ((at_s + clock) * RATE) as usize, long, pitch);
            clock += long * between(rng, [0.82, 1.06]);
        }
        clock
    }

    fn laugh(&mut self, ring: &mut [f32], rng: &mut Rng, at_s: f32) {
        let count = 5 + (rng.unit() * 5.0) as usize;
        self.gain *= 1.5;
        for k in 0..count {
            let pitch = 1.75 - 0.6 * k as f32 / count as f32;
            let at = at_s + k as f32 * 0.165;
            self.say(ring, rng, (at * RATE) as usize, 0.095, pitch);
        }
        self.gain /= 1.5;
    }
}

/// Two glasses that meet.
fn clink(ring: &mut [f32], rng: &mut Rng, at_s: f32) {
    let pitch = between(rng, [0.9, 1.25]);
    let gain = between(rng, [0.10, 0.22]);
    for k in 0..(0.35 * RATE) as usize {
        let t = k as f32 / RATE;
        let ring_of = |hz: f32, decay: f32| (TAU * hz * pitch * t).sin() * (-t * decay).exp();
        let out =
            ring_of(2_350.0, 26.0) + 0.6 * ring_of(4_120.0, 34.0) + 0.3 * ring_of(6_900.0, 60.0);
        let at = ((at_s * RATE) as usize + k) % ring.len();
        ring[at] += gain * out;
    }
}

/// People at their tables and at the door, heard from among them.
pub fn chatter(seed: u32) -> Loop {
    let mut ring = vec![0.0; (LOOP_S * RATE) as usize];
    let mut rng = Rng::new(seed, 70);
    for who in 0..SPEAKERS {
        let mut speaker = Speaker::draw(&mut rng);
        let begins = rng.unit() * LOOP_S;
        let mut clock = 0.0;
        // Room for the last sentence, so nobody talks over themselves.
        while clock < LOOP_S - 3.2 {
            clock += speaker.sentence(&mut ring, &mut rng, begins + clock);
            clock += between(&mut rng, BREATH_S);
        }
        if who % 5 == 0 {
            speaker.laugh(&mut ring, &mut rng, begins + LOOP_S - 1.7);
        }
    }
    for _ in 0..4 {
        let at = rng.unit() * LOOP_S;
        clink(&mut ring, &mut rng, at);
    }
    finish_loop(ring, LEVEL_DB)
}
