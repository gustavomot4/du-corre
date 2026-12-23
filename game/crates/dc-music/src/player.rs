//! Plays a song from start to end and brings it to the right level.

use std::f32::consts::{FRAC_PI_4, SQRT_2};

use dc_audio::SAMPLE_RATE;
use dc_audio::dsp::{Biquad, loudness_db};
use dc_audio::noise::Rng;

use crate::guitar::Guitar;
use crate::room::Room;
use crate::sheet::{Song, Stroke};

pub(crate) const RATE: f32 = SAMPLE_RATE as f32;
/// The song rings on for this long after its last bar, s.
const TAIL_S: f32 = 2.5;
/// Loudness of a finished song, as the ear weighs it.
const LOUDNESS_DB: f32 = -13.5;
const CEILING: f32 = 0.86;
const KNEE: f32 = 0.6;
/// How far a loose hand strays, s and share of the strength.
const LOOSE_S: f32 = 0.011;
const LOOSE_STRENGTH: f32 = 0.22;

/// Bends peaks like an overdriven amplifier. Passes 1 at about 2.
pub(crate) fn warm(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    let square = x * x;
    x * (27.0 + square) / (27.0 + 9.0 * square)
}

struct Hand {
    guitar: Guitar,
    /// Frame and stroke, in order.
    line: Vec<(usize, Stroke)>,
    next: usize,
    gains: [f32; 2],
    room: f32,
}

/// The whole song: interleaved stereo at [`SAMPLE_RATE`].
pub fn play(song: &Song) -> Vec<i16> {
    let mut hands: Vec<Hand> = song
        .tracks
        .iter()
        .enumerate()
        .map(|(order, (track, line))| {
            let mut rng = Rng::new(song.seed, order as u32 + 1);
            let guitar = Guitar::new(&track.shape, &mut rng);
            let mut line: Vec<(usize, Stroke)> = line
                .iter()
                .cloned()
                .map(|mut stroke| {
                    stroke.strength *= 1.0 + LOOSE_STRENGTH * track.loose * rng.bell() / 3.0;
                    let late = LOOSE_S * track.loose * rng.bell() / 3.0;
                    (((stroke.at_s + late).max(0.0) * RATE) as usize, stroke)
                })
                .collect();
            line.sort_by_key(|(frame, _)| *frame);
            // Equal power, with the middle at full gain.
            let angle = FRAC_PI_4 * (1.0 + track.pan.clamp(-1.0, 1.0));
            Hand {
                guitar,
                line,
                next: 0,
                gains: [angle.cos(), angle.sin()].map(|side| side * SQRT_2 * track.gain),
                room: track.room,
            }
        })
        .collect();

    let mut room = Room::new(song.room_s);
    let mut desk = [(); 2].map(|()| Biquad::highpass(28.0, 0.707));
    let length = ((song.length_s + TAIL_S) * RATE) as usize;
    let mut frames = Vec::with_capacity(length);
    for frame in 0..length {
        let (mut dry, mut to_room) = ([0.0; 2], [0.0; 2]);
        for hand in &mut hands {
            while let Some((_, stroke)) = hand.line.get(hand.next).filter(|(at, _)| *at <= frame) {
                hand.guitar.pluck(stroke);
                hand.next += 1;
            }
            let sound = hand.guitar.next();
            for side in 0..2 {
                let heard = sound[side] * hand.gains[side];
                dry[side] += heard;
                to_room[side] += heard * hand.room;
            }
        }
        let room = room.run(to_room);
        frames.push([0, 1].map(|side| desk[side].run(warm((dry[side] + room[side]) * 0.5) * 2.0)));
    }
    level(&frames)
}

/// Brings the frames to the usual loudness and keeps their peaks under the ceiling.
fn level(frames: &[[f32; 2]]) -> Vec<i16> {
    let mid: Vec<f32> = frames.iter().map(|[l, r]| 0.5 * (l + r)).collect();
    let gain = 10.0_f32.powf((LOUDNESS_DB - loudness_db(&mid, false)) / 20.0);
    let mut samples = Vec::with_capacity(2 * frames.len());
    for frame in frames {
        let loud = frame.map(|side| side * gain);
        let peak = loud[0].abs().max(loud[1].abs());
        let held = if peak > KNEE {
            let room = CEILING - KNEE;
            (KNEE + room * ((peak - KNEE) / room).tanh()) / peak
        } else {
            1.0
        };
        samples.extend(loud.map(|side| (side * held * f32::from(i16::MAX)) as i16));
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SHEETS, SheetError};

    #[test]
    fn every_busker_has_a_song_that_is_heard_to_its_end() -> Result<(), SheetError> {
        for (id, text) in SHEETS {
            let song = Song::from_toml(text)?;
            let samples = play(&song);
            let seconds = samples.len() as f32 / 2.0 / RATE;
            assert!((seconds - song.length_s - TAIL_S).abs() < 0.01, "{id}");
            let peak = |part: &[i16]| part.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
            assert!(peak(&samples) <= (CEILING * f32::from(i16::MAX)) as u16 + 1);
            let bar = samples.len() / 40;
            for (at, part) in samples.chunks(bar).take(37).enumerate() {
                assert!(peak(part) > 2_000, "{id} goes quiet at slice {at}");
            }
            // It goes round: the end must have faded before the start comes back.
            assert!(peak(&samples[samples.len() - 400..]) < 400, "{id}");
        }
        Ok(())
    }
}
