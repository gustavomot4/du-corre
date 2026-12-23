//! The murmur of people at their tables, heard from the street: one can tell that
//! there is a crowd, and not what anybody says. Nobody stands close, nobody laughs:
//! a made up voice that stands out from the others sounds like a ghost.

use std::f32::consts::{PI, TAU};

use crate::dsp::{Biquad, OnePole, finish_loop};
use crate::noise::Rng;
use crate::{Loop, RATE};

const LOOP_S: f32 = 13.0;
const LEVEL_DB: f32 = -22.0;
const SPEAKERS: u32 = 30;
/// First two resonances of a, e, i, o and u in a man's throat, Hz. The third is what
/// makes a vowel clear, and walls and distance take it away.
const VOWELS: [[f32; 2]; 5] = [
    [700.0, 1_150.0],
    [480.0, 1_300.0],
    [330.0, 1_250.0],
    [500.0, 860.0],
    [350.0, 740.0],
];
/// A syllable and the air between two sentences, s.
const SYLLABLE_S: [f32; 2] = [0.13, 0.27];
const BREATH_S: [f32; 2] = [0.3, 1.8];
/// Echoes between the front of the bar and the buildings across: how many, for how
/// long, s, and how fast they die, 1/s. They blur one word into the next.
const ECHOES: usize = 110;
const ECHO_S: f32 = 0.42;
const ECHO_FALL: f32 = 6.5;
/// What is left of a voice after the wall, the tables and the street, Hz.
const FAR_HZ: f32 = 850.0;
const CHEST_HZ: f32 = 150.0;

struct Speaker {
    pitch_hz: f32,
    /// How much shorter than a man's the throat is.
    throat: f32,
    gain: f32,
}

fn between(rng: &mut Rng, [low, high]: [f32; 2]) -> f32 {
    low + (high - low) * rng.unit()
}

impl Speaker {
    fn draw(rng: &mut Rng) -> Self {
        let woman = rng.unit() < 0.5;
        Self {
            pitch_hz: between(rng, if woman { [175.0, 225.0] } else { [98.0, 140.0] }),
            throat: between(rng, if woman { [1.1, 1.18] } else { [0.96, 1.05] }),
            gain: between(rng, [0.75, 1.0]),
        }
    }

    /// One syllable from `at`, on a ring.
    fn say(&self, ring: &mut [f32], rng: &mut Rng, at: usize, long_s: f32, pitch: f32) {
        let vowel = VOWELS[(rng.unit() * 4.99) as usize];
        let mut throat = vowel.map(|hz| Biquad::bandpass(hz * self.throat, 2.6));
        // Half voice and half breath, with the edge of the cords worn off.
        let mut worn = OnePole::new(700.0);
        let len = (long_s * RATE) as usize;
        let mut phase = rng.unit();
        for k in 0..len {
            let along = k as f32 / len as f32;
            let hz = self.pitch_hz * pitch * (1.0 - 0.03 * along);
            phase = (phase + hz / RATE).fract();
            let cords = 2.0 * phase - 1.0;
            let source = worn.run(cords + 1.1 * rng.signed());
            let open = (PI * along).sin();
            let [low, high] = &mut throat;
            let out = low.run(source) + 0.35 * high.run(source);
            let at = (at + k) % ring.len();
            ring[at] += self.gain * out * open;
        }
    }

    /// Goes on for a sentence. Returns how long it took, s.
    fn sentence(&self, ring: &mut [f32], rng: &mut Rng, at_s: f32) -> f32 {
        let count = 5 + (rng.unit() * 14.0) as usize;
        let mut clock = 0.0;
        for k in 0..count {
            let long = between(rng, SYLLABLE_S);
            let fall = 1.05 - 0.10 * k as f32 / count as f32;
            let pitch = fall * between(rng, [0.97, 1.03]);
            self.say(ring, rng, ((at_s + clock) * RATE) as usize, long, pitch);
            clock += long * between(rng, [0.72, 0.95]);
        }
        clock
    }
}

/// Two glasses that meet, some tables away.
fn clink(ring: &mut [f32], rng: &mut Rng, at_s: f32, gain: f32) {
    let pitch = between(rng, [0.9, 1.25]);
    for k in 0..(0.3 * RATE) as usize {
        let t = k as f32 / RATE;
        let ring_of = |hz: f32, decay: f32| (TAU * hz * pitch * t).sin() * (-t * decay).exp();
        let out = ring_of(2_350.0, 26.0) + 0.5 * ring_of(4_120.0, 34.0);
        let at = ((at_s * RATE) as usize + k) % ring.len();
        ring[at] += gain * out;
    }
}

/// Every sound comes back many times from everywhere, on a ring.
fn blur(ring: &[f32], rng: &mut Rng) -> Vec<f32> {
    let mut out = vec![0.0; ring.len()];
    for k in 0..ECHOES {
        let late_s = ECHO_S * (k as f32 + rng.unit()) / ECHOES as f32;
        let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let gain = sign * (-late_s * ECHO_FALL).exp();
        let late = (late_s * RATE) as usize % ring.len();
        let (end, start) = ring.split_at(ring.len() - late);
        for (o, i) in out.iter_mut().zip(start.iter().chain(end)) {
            *o += gain * i;
        }
    }
    out
}

/// People at their tables and at the door of a bar, heard from the street.
pub fn chatter(seed: u32) -> Loop {
    let mut ring = vec![0.0; (LOOP_S * RATE) as usize];
    let mut rng = Rng::new(seed, 70);
    for _ in 0..SPEAKERS {
        let speaker = Speaker::draw(&mut rng);
        let begins = rng.unit() * LOOP_S;
        let mut clock = 0.0;
        // Room for the last sentence, so nobody talks over themselves.
        while clock < LOOP_S - 4.0 {
            clock += speaker.sentence(&mut ring, &mut rng, begins + clock);
            clock += between(&mut rng, BREATH_S);
        }
    }
    let ring = blur(&ring, &mut rng);
    let mut far = [
        Biquad::lowpass(FAR_HZ, 0.6),
        Biquad::lowpass(FAR_HZ * 1.6, 0.6),
        Biquad::highpass(CHEST_HZ, 0.7),
    ];
    let len = ring.len();
    let mut lap = crate::dsp::render_ring(len, RATE as usize, |k| {
        far.iter_mut()
            .fold(ring[k], |sound, filter| filter.run(sound))
    });
    let level = (lap.iter().map(|s| s * s).sum::<f32>() / len as f32).sqrt();
    for _ in 0..3 {
        let at = rng.unit() * LOOP_S;
        clink(&mut lap, &mut rng, at, 0.35 * level);
    }
    finish_loop(lap, LEVEL_DB)
}
