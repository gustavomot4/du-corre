//! Echo and room, shared by every track of a song.

use dc_audio::dsp::OnePole;

use crate::instrument::RATE;

/// Echo that bounces from one side to the other, with no bass in it.
pub(crate) struct Echo {
    lines: [Vec<f32>; 2],
    head: usize,
    back: f32,
    low_cut: [OnePole; 2],
    dull: [OnePole; 2],
}

impl Echo {
    pub fn new(delay_s: f32, back: f32) -> Self {
        let frames = ((delay_s * RATE) as usize).max(1);
        Self {
            lines: [vec![0.0; frames], vec![0.0; frames]],
            head: 0,
            back,
            low_cut: [OnePole::new(280.0), OnePole::new(280.0)],
            dull: [OnePole::new(2_500.0), OnePole::new(2_500.0)],
        }
    }

    pub fn run(&mut self, send: [f32; 2]) -> [f32; 2] {
        let heard = [0, 1].map(|side| {
            let tap = self.lines[side][self.head];
            let high = tap - self.low_cut[side].run(tap);
            self.dull[side].run(high)
        });
        for side in 0..2 {
            self.lines[side][self.head] = send[side] + heard[1 - side] * self.back;
        }
        self.head = (self.head + 1) % self.lines[0].len();
        heard
    }
}

const LINES: usize = 8;
/// Lengths with no common divisor, so the reflections never pile up, ms.
const LENGTHS_MS: [f32; LINES] = [23.9, 29.3, 34.7, 40.1, 47.3, 53.9, 61.3, 68.9];

/// A room: eight delay lines feeding each other (feedback delay network).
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
