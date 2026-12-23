//! Plucked strings.

use dc_audio::dsp::Biquad;
use dc_audio::noise::Rng;
use serde::Deserialize;

use crate::player::{RATE, warm};
use crate::sheet::Stroke;

/// More than a hand can hold, so that a new note does not cut the last ones.
const STRINGS: usize = 8;
/// Longest wave of a string, in frames: down to about 22 Hz.
const LONGEST: usize = 2_048;

/// How the guitar is played on one track.
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Shape {
    /// From a muted string, 0, to a new one, 1.
    pub bright: f32,
    /// How long the A below the middle of the neck rings.
    pub ring_s: f32,
    /// From the flesh of the finger, 0, to the nail, 1.
    pub nail: f32,
    /// How far a hard pluck pulls the note up.
    pub bend: f32,
    /// What the wooden box answers to.
    pub body_hz: f32,
    /// Between one string of a chord and the next.
    pub strum_s: f32,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            bright: 0.5,
            ring_s: 1.2,
            nail: 0.5,
            bend: 0.0,
            body_hz: 210.0,
            strum_s: 0.012,
        }
    }
}

/// Karplus and Strong: a burst of noise goes round a line as long as one wave and
/// loses its shine a little on each lap.
pub(crate) struct Guitar {
    shape: Shape,
    strings: Vec<Wire>,
    turn: usize,
    /// White noise, read as a ring.
    hiss: Vec<f32>,
    hiss_at: usize,
    body: Biquad,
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

impl Guitar {
    pub fn new(shape: &Shape, rng: &mut Rng) -> Self {
        let wire = Wire {
            line: vec![0.0; LONGEST],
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
            hiss: rng.white(1 << 15),
            hiss_at: 0,
            body: Biquad::bandpass(shape.body_hz, 1.1),
            shape: shape.clone(),
        }
    }

    pub fn pluck(&mut self, stroke: &Stroke) {
        for (order, &note) in stroke.notes.iter().enumerate() {
            self.turn = (self.turn + 1) % STRINGS;
            let hz = 440.0 * 2.0_f32.powf((f32::from(note) - 69.0) / 12.0);
            let wire = &mut self.strings[self.turn];
            wire.delay = RATE / hz - 0.5;
            // Loss per lap that makes the string last `ring_s`, shorter up high.
            let ring_s = self.shape.ring_s * (220.0 / hz).powf(0.4);
            wire.kept = (-1.0 / (ring_s * hz)).exp();
            wire.level = stroke.strength;
            wire.pull = self.shape.bend * stroke.strength;
            wire.pan = if self.turn.is_multiple_of(2) {
                -0.18
            } else {
                0.18
            };
            wire.wait = (order as f32 * self.shape.strum_s * RATE) as usize;
            wire.last = 0.0;
            // The burst: softer hands and duller strings lose the top.
            let lap = wire.delay.ceil() as usize + 2;
            let dull = 0.15 + 0.85 * self.shape.nail * (0.5 + 0.5 * stroke.strength);
            let mut smooth = 0.0;
            let mut burst: Vec<f32> = (0..lap)
                .map(|_| {
                    self.hiss_at = (self.hiss_at + 1) % self.hiss.len();
                    smooth += (self.hiss[self.hiss_at] - smooth) * dull;
                    smooth
                })
                .collect();
            // Struck a fifth of the way along, some harmonics never sound.
            let near = lap / 5;
            for at in (near..lap).rev() {
                burst[at] -= 0.7 * burst[at - near];
            }
            let mean = burst.iter().sum::<f32>() / lap as f32;
            for (at, sample) in burst.iter().enumerate() {
                wire.line[(wire.head + LONGEST - lap + at) % LONGEST] =
                    (sample - mean) * stroke.strength;
            }
        }
    }

    /// The next stereo frame.
    pub fn next(&mut self) -> [f32; 2] {
        let blend = 0.5 + 0.5 * self.shape.bright;
        let mut out = [0.0; 2];
        for wire in self.strings.iter_mut().filter(|wire| wire.level > 1.0e-4) {
            if wire.wait > 0 {
                wire.wait -= 1;
                continue;
            }
            let delay = wire.delay * (1.0 - wire.pull);
            wire.pull *= 0.999_6;
            let whole = delay as usize;
            let part = delay - whole as f32;
            let near = wire.line[(wire.head + LONGEST - whole) % LONGEST];
            let far = wire.line[(wire.head + LONGEST - whole - 1) % LONGEST];
            let heard = near + (far - near) * part;
            let next = (heard * blend + wire.last * (1.0 - blend)) * wire.kept;
            wire.last = heard;
            wire.line[wire.head] = next;
            wire.head = (wire.head + 1) % LONGEST;
            wire.level = wire.level * 0.999_9 + next.abs() * 0.000_1;
            out[0] += heard * (1.0 - wire.pan);
            out[1] += heard * (1.0 + wire.pan);
        }
        let mid = (out[0] + out[1]) * 0.5;
        let body = self.body.run(mid) * 0.9;
        out.map(|side| warm((side + body) * 1.3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_string_rings_at_the_note_it_was_asked() {
        // A3 repeats every 200.45 frames.
        let mut guitar = Guitar::new(&Shape::default(), &mut Rng::new(1, 1));
        guitar.pluck(&Stroke {
            at_s: 0.0,
            notes: vec![57],
            strength: 0.9,
        });
        let sound: Vec<f32> = (0..12_000).map(|_| guitar.next()[0]).collect();
        let alike = |lag: usize| -> f32 {
            sound[4_000..10_000]
                .iter()
                .zip(&sound[4_000 + lag..])
                .map(|(one, other)| one * other)
                .sum()
        };
        let best = (150..260).max_by(|a, b| alike(*a).total_cmp(&alike(*b)));
        assert!(matches!(best, Some(200 | 201)), "{best:?}");
    }
}
