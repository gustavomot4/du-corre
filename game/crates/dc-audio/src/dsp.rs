//! Filters, delay lines and the ring rendering that makes loops seamless.

use std::f32::consts::{PI, TAU};

use crate::{Loop, RATE};

/// Just under -3 dBFS.
const PEAK_LIMIT: f32 = 0.7;
/// Where the soft limiter starts to bend a peak.
const PEAK_KNEE: f32 = 0.5;

/// Second-order filter (RBJ cookbook, transposed direct form II).
#[derive(Clone)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    state: [f32; 2],
}

impl Biquad {
    fn new(b: [f32; 3], a: [f32; 3]) -> Self {
        Self {
            b: b.map(|value| value / a[0]),
            a: [a[1] / a[0], a[2] / a[0]],
            state: [0.0; 2],
        }
    }

    fn angle(freq_hz: f32, q: f32) -> (f32, f32) {
        let w = TAU * freq_hz / RATE;
        (w.cos(), w.sin() / (2.0 * q))
    }

    pub fn lowpass(freq_hz: f32, q: f32) -> Self {
        let (cos, alpha) = Self::angle(freq_hz, q);
        let edge = (1.0 - cos) / 2.0;
        Self::new(
            [edge, 1.0 - cos, edge],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    pub fn highpass(freq_hz: f32, q: f32) -> Self {
        let (cos, alpha) = Self::angle(freq_hz, q);
        let edge = (1.0 + cos) / 2.0;
        Self::new(
            [edge, -1.0 - cos, edge],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    /// Band-pass with unit gain at the centre.
    pub fn bandpass(freq_hz: f32, q: f32) -> Self {
        let (cos, alpha) = Self::angle(freq_hz, q);
        Self::new([alpha, 0.0, -alpha], [1.0 + alpha, -2.0 * cos, 1.0 - alpha])
    }

    /// Raises or lowers everything above `freq_hz` by `gain_db`.
    pub fn high_shelf(freq_hz: f32, gain_db: f32) -> Self {
        let gain = 10_f32.powf(gain_db / 40.0);
        let (cos, alpha) = Self::angle(freq_hz, std::f32::consts::FRAC_1_SQRT_2);
        let root = 2.0 * gain.sqrt() * alpha;
        let (up, down) = (gain + 1.0, gain - 1.0);
        Self::new(
            [
                gain * (up + down * cos + root),
                -2.0 * gain * (down + up * cos),
                gain * (up + down * cos - root),
            ],
            [
                up - down * cos + root,
                2.0 * (down - up * cos),
                up - down * cos - root,
            ],
        )
    }

    pub fn run(&mut self, input: f32) -> f32 {
        let output = self.b[0] * input + self.state[0];
        self.state[0] = self.b[1] * input - self.a[0] * output + self.state[1];
        self.state[1] = self.b[2] * input - self.a[1] * output;
        output
    }
}

/// First-order low-pass.
#[derive(Clone)]
pub struct OnePole {
    blend: f32,
    state: f32,
}

impl OnePole {
    pub fn new(freq_hz: f32) -> Self {
        Self {
            blend: 1.0 - (-TAU * freq_hz / RATE).exp(),
            state: 0.0,
        }
    }

    pub fn run(&mut self, input: f32) -> f32 {
        self.state += self.blend * (input - self.state);
        self.state
    }
}

/// A pipe: what goes in comes back after a round trip, weaker, duller and, at an
/// open end, inverted (negative `reflection`).
pub struct Pipe {
    line: Vec<f32>,
    head: usize,
    reflection: f32,
    loss: OnePole,
}

impl Pipe {
    pub fn new(round_trip_s: f32, reflection: f32, loss_hz: f32) -> Self {
        Self {
            line: vec![0.0; ((round_trip_s * RATE).round() as usize).max(1)],
            head: 0,
            reflection,
            loss: OnePole::new(loss_hz),
        }
    }

    pub fn run(&mut self, input: f32) -> f32 {
        let returned = self.loss.run(self.line[self.head]);
        let output = input + self.reflection * returned;
        self.line[self.head] = output;
        self.head += 1;
        if self.head == self.line.len() {
            self.head = 0;
        }
        output
    }
}

/// Runs `voice` over a ring of `len` samples and keeps one lap. The `settle`
/// samples before the start are played first and thrown away, so filters and
/// delay lines enter the lap in the state they leave it: that closes the loop.
pub fn render_ring(len: usize, settle: usize, mut voice: impl FnMut(usize) -> f32) -> Vec<f32> {
    let settle = settle.min(len);
    for index in len - settle..len {
        voice(index);
    }
    (0..len).map(voice).collect()
}

/// Mean level as the ear weighs it, in dB (K weighting of ITU-R BS.1770, which
/// discounts deep bass and favours the presence band).
pub fn loudness_db(samples: &[f32], ring: bool) -> f32 {
    let mut shelf = Biquad::high_shelf(1_500.0, 4.0);
    let mut cut = Biquad::highpass(38.0, 0.5);
    let settle = if ring { samples.len().min(4_410) } else { 0 };
    for &sample in &samples[samples.len() - settle..] {
        cut.run(shelf.run(sample));
    }
    let power: f32 = samples
        .iter()
        .map(|&sample| cut.run(shelf.run(sample)).powi(2))
        .sum();
    10.0 * (power / samples.len().max(1) as f32 + 1e-12).log10()
}

/// Transparent up to the knee, then bends every peak under -3 dBFS.
fn limit(sample: f32) -> f32 {
    let size = sample.abs();
    if size <= PEAK_KNEE {
        return sample;
    }
    let room = PEAK_LIMIT - PEAK_KNEE;
    (PEAK_KNEE + room * ((size - PEAK_KNEE) / room).tanh()).copysign(sample)
}

fn to_pcm(sample: f32) -> i16 {
    (sample * f32::from(i16::MAX)) as i16
}

/// Levels a finished lap to `target_db` and converts it, without any offset.
pub fn finish_loop(mut samples: Vec<f32>, target_db: f32) -> Loop {
    let gain = 10_f32.powf((target_db - loudness_db(&samples, true)) / 20.0);
    for sample in &mut samples {
        *sample = limit(*sample * gain);
    }
    let mean = samples.iter().sum::<f32>() / samples.len().max(1) as f32;
    Loop {
        samples: samples.iter().map(|sample| to_pcm(sample - mean)).collect(),
    }
}

/// Scales a one-shot to `peak` and fades its last milliseconds to silence.
pub fn finish_shot(samples: &[f32], peak: f32) -> Vec<i16> {
    let top = samples.iter().fold(1e-9_f32, |top, s| top.max(s.abs()));
    let gain = peak.min(PEAK_LIMIT) / top;
    let fade = samples.len() / 5;
    samples
        .iter()
        .enumerate()
        .map(|(index, sample)| {
            let left = (samples.len() - 1 - index) as f32 / fade.max(1) as f32;
            to_pcm(sample * gain * 0.5 * (1.0 - (PI * left.min(1.0)).cos()))
        })
        .collect()
}
