//! Adds voices up the way Godot's mixer does: cubic between samples, and a gain
//! that slides to its new value instead of jumping.

use std::fs;
use std::io;
use std::path::Path;

pub const RATE: usize = 44_100;
/// Samples in one frame of the game.
pub const FRAME: usize = RATE / 60;

pub struct Player {
    samples: Vec<f32>,
    looping: bool,
    /// Where each playback is, and its own pitch and gain for the shots.
    heads: Vec<Head>,
    gain: f32,
    target: f32,
    pitch: f64,
}

struct Head {
    at: f64,
}

impl Player {
    pub fn looped(samples: &[i16], from_s: f32) -> Self {
        let mut player = Self::shot(samples);
        player.looping = true;
        player.heads.push(Head {
            at: f64::from(from_s) * RATE as f64,
        });
        player
    }

    pub fn shot(samples: &[i16]) -> Self {
        Self {
            samples: samples.iter().map(|&s| f32::from(s) / 32_768.0).collect(),
            looping: false,
            heads: Vec::new(),
            gain: 0.0,
            target: 0.0,
            pitch: 1.0,
        }
    }

    pub fn set(&mut self, gain: f32, pitch: f32) {
        self.target = gain;
        self.pitch = f64::from(pitch);
    }

    /// Plays from the start, over what may still be ringing.
    pub fn fire(&mut self, gain: f32, pitch: f32) {
        self.set(gain, pitch);
        if self.looping {
            // Godot's mixer brings a new playback up from nothing too.
            self.gain = 0.0;
            self.heads.clear();
        } else {
            self.gain = gain;
        }
        self.heads.push(Head { at: 0.0 });
    }

    pub fn mix(&mut self, out: &mut [f32]) {
        let len = self.samples.len();
        let step = (self.target - self.gain) / out.len() as f32;
        for head in &mut self.heads {
            let mut gain = self.gain;
            for sample in out.iter_mut() {
                let index = head.at as usize;
                if index >= len {
                    break;
                }
                let t = (head.at - index as f64) as f32;
                let near = |offset: usize| {
                    let at = index + offset;
                    if self.looping {
                        self.samples[(at + len - 1) % len]
                    } else if at == 0 || at > len {
                        0.0
                    } else {
                        self.samples[at - 1]
                    }
                };
                let (a, b, c, d) = (near(0), near(1), near(2), near(3));
                let curve = 2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a);
                gain += step;
                *sample += gain * (b + 0.5 * t * (c - a + t * curve));
                head.at += self.pitch;
                if self.looping && head.at >= len as f64 {
                    head.at -= len as f64;
                }
            }
        }
        self.heads.retain(|head| head.at < len as f64);
        self.gain = self.target;
    }
}

/// Mono, 16 bits.
pub fn save(path: &Path, samples: &[f32]) -> io::Result<()> {
    let size = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(size as usize + 44);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(size + 36).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16_u32.to_le_bytes());
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&(RATE as u32).to_le_bytes());
    file.extend_from_slice(&(RATE as u32 * 2).to_le_bytes());
    file.extend_from_slice(&2_u16.to_le_bytes());
    file.extend_from_slice(&16_u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&size.to_le_bytes());
    for &sample in samples {
        let pcm = (sample.clamp(-1.0, 1.0) * 32_767.0) as i16;
        file.extend_from_slice(&pcm.to_le_bytes());
    }
    fs::write(path, file)
}
