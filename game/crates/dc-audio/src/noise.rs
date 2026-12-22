//! Seeded randomness. Nothing here reads a clock, so a seed always gives the
//! same sound.

use std::f32::consts::TAU;

/// Small PCG generator: 32 bits out, 64 bits of state.
pub struct Rng(u64);

impl Rng {
    /// `stream` separates the uses of one seed, so that adding a sound never
    /// changes the others.
    pub fn new(seed: u32, stream: u32) -> Self {
        let mut rng = Self((u64::from(seed) << 32) ^ u64::from(stream).wrapping_mul(0x9E37_79B9));
        rng.next();
        rng.next();
        rng
    }

    fn next(&mut self) -> u32 {
        let state = self.0;
        self.0 = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let mixed = (((state >> 18) ^ state) >> 27) as u32;
        mixed.rotate_right((state >> 59) as u32)
    }

    /// Uniform in `0..1`.
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }

    /// Uniform in `-1..1`: one sample of white noise.
    pub fn signed(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    /// Bell-shaped, standard deviation 1, limited to ±3.
    pub fn bell(&mut self) -> f32 {
        let radius = (-2.0 * (1.0 - self.unit()).ln()).sqrt();
        (radius * (TAU * self.unit()).cos()).clamp(-3.0, 3.0)
    }

    /// `len` samples of white noise, to be read as a ring.
    pub fn white(&mut self, len: usize) -> Vec<f32> {
        (0..len).map(|_| self.signed()).collect()
    }
}

/// Slow random curve over a loop: smooth, about ±1, and equal at both ends.
pub struct Wobble {
    /// The knots of one lap, plus the neighbours the curve needs past each end.
    knots: Vec<f32>,
    knots_per_sample: f32,
}

impl Wobble {
    /// `rate_hz` is how many new random values per second.
    pub fn new(rng: &mut Rng, len: usize, rate_hz: f32) -> Self {
        let count = ((len as f32 / crate::RATE * rate_hz).round() as usize).max(4);
        let lap = rng.white(count);
        let around = lap.iter().cycle().skip(count - 1).take(count + 4);
        Self {
            knots: around.copied().collect(),
            knots_per_sample: count as f32 / len as f32,
        }
    }

    /// Value at sample `index` of the loop (Catmull-Rom between knots).
    pub fn at(&self, index: usize) -> f32 {
        let position = index as f32 * self.knots_per_sample;
        let knot = position as usize;
        let t = position - knot as f32;
        let near = &self.knots[knot..knot + 4];
        let (a, b, c, d) = (near[0], near[1], near[2], near[3]);
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }
}
