//! What the walls of the street give back.

use dc_audio::dsp::OnePole;

use crate::player::RATE;

const LINES: usize = 8;
/// Lengths with no common divisor, so the reflections never pile up, ms.
const LENGTHS_MS: [f32; LINES] = [23.9, 29.3, 34.7, 40.1, 47.3, 53.9, 61.3, 68.9];

/// Eight delay lines feeding each other (feedback delay network).
pub(crate) struct Room {
    lines: [Vec<f32>; LINES],
    heads: [usize; LINES],
    kept: [f32; LINES],
    walls: [OnePole; LINES],
    low_cut: [OnePole; 2],
}

impl Room {
    pub fn new(ring_s: f32) -> Self {
        let frames = LENGTHS_MS.map(|ms| (ms * 0.001 * RATE) as usize);
        Self {
            lines: frames.map(|frames| vec![0.0; frames]),
            heads: [0; LINES],
            // Each lap loses what makes 60 dB in `ring_s`.
            kept: LENGTHS_MS.map(|ms| 10.0_f32.powf(-3.0 * ms * 0.001 / ring_s.max(0.1))),
            walls: [(); LINES].map(|()| OnePole::new(4_200.0)),
            low_cut: [OnePole::new(220.0), OnePole::new(220.0)],
        }
    }

    pub fn run(&mut self, send: [f32; 2]) -> [f32; 2] {
        let send = [0, 1].map(|side| send[side] - self.low_cut[side].run(send[side]));
        let mut heard = [0.0; LINES];
        for (at, heard) in heard.iter_mut().enumerate() {
            let tap = self.lines[at][self.heads[at]];
            *heard = self.walls[at].run(tap) * self.kept[at];
        }
        // Householder: every line hears all the others at the same strength.
        let shared = heard.iter().sum::<f32>() * 2.0 / LINES as f32;
        for at in 0..LINES {
            self.lines[at][self.heads[at]] = send[at % 2] + heard[at] - shared;
            self.heads[at] = (self.heads[at] + 1) % self.lines[at].len();
        }
        let mut out = [0.0; 2];
        for (at, heard) in heard.iter().enumerate() {
            let sign = if at / 2 % 2 == 0 { 1.0 } else { -1.0 };
            out[at % 2] += heard * sign * 0.5;
        }
        out
    }
}
