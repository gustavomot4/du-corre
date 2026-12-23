//! Plays a song from start to end and brings it to the right level.

use std::f32::consts::FRAC_PI_4;

use dc_audio::dsp::{Biquad, loudness_db};
use dc_audio::noise::Rng;

use crate::instrument::{Hit, Instrument, Knobs, RATE, warm};
use crate::score::Song;
use crate::space::{Echo, Room};

/// The song rings on for this long after its last bar, s.
const TAIL_S: f32 = 2.5;
/// Loudness of a finished song, as the ear weighs it.
const LOUDNESS_DB: f32 = -13.5;
const CEILING: f32 = 0.86;
const KNEE: f32 = 0.6;
/// How far a loose hand strays, s and share of the strength.
const LOOSE_S: f32 = 0.011;
const LOOSE_STRENGTH: f32 = 0.22;

/// A mix as it leaves the instruments, before any levelling. Stereo frames.
pub struct Tape {
    pub frames: Vec<[f32; 2]>,
}

/// A finished song: interleaved stereo at [`dc_audio::SAMPLE_RATE`].
pub struct Recording {
    pub samples: Vec<i16>,
}

struct Strip {
    instrument: Box<dyn Instrument>,
    /// Frame and stroke, in order.
    line: Vec<(usize, Hit)>,
    next: usize,
    gains: [f32; 2],
    duck: f32,
    echo: f32,
    room: f32,
}

/// Plays every track of the song together.
pub fn play(song: &Song) -> Tape {
    let mut strips: Vec<Strip> = song
        .tracks
        .iter()
        .enumerate()
        .map(|(order, (_, track, line))| {
            let mut rng = Rng::new(song.seed, order as u32 + 1);
            let instrument = track.voice.build(&mut Knobs::new(&track.shape), &mut rng);
            let mut line: Vec<(usize, Hit)> = line
                .iter()
                .map(|hit| {
                    let mut hit = *hit;
                    hit.strength *= 1.0 + LOOSE_STRENGTH * track.loose * rng.bell() / 3.0;
                    let late = track.late_ms * 0.001 + LOOSE_S * track.loose * rng.bell() / 3.0;
                    (((hit.at_s + late).max(0.0) * RATE) as usize, hit)
                })
                .collect();
            line.sort_by_key(|(frame, _)| *frame);
            // Equal power, with the middle at full gain.
            let angle = FRAC_PI_4 * (1.0 + track.pan.clamp(-1.0, 1.0));
            let gains =
                [angle.cos(), angle.sin()].map(|side| side * std::f32::consts::SQRT_2 * track.gain);
            Strip {
                instrument,
                line,
                next: 0,
                gains,
                duck: track.duck,
                echo: track.echo,
                room: track.room,
            }
        })
        .collect();

    let step_s = 15.0 / song.bpm;
    let mut echo = Echo::new(song.finish.echo_steps * step_s, song.finish.echo_back);
    let mut room = Room::new(song.finish.room_s);
    let desk = [
        Biquad::highpass(28.0, 0.707),
        Biquad::high_shelf(85.0, song.finish.lean),
        Biquad::high_shelf(1_800.0, song.finish.bright),
    ];
    let mut desk = [desk.clone(), desk];
    let length = ((song.length_s() + TAIL_S) * RATE) as usize;
    let mut frames = Vec::with_capacity(length);
    let mut push = 0.0;
    for frame in 0..length {
        let (mut dry, mut to_echo, mut to_room) = ([0.0; 2], [0.0; 2], [0.0; 2]);
        let mut pushed = 0.0_f32;
        for strip in &mut strips {
            while let Some((_, hit)) = strip.line.get(strip.next).filter(|(at, _)| *at <= frame) {
                strip.instrument.hit(hit);
                strip.next += 1;
            }
            let sound = strip.instrument.next();
            pushed = pushed.max(strip.instrument.push());
            let level = 1.0 - strip.duck * push;
            for side in 0..2 {
                let heard = sound[side] * strip.gains[side] * level;
                dry[side] += heard;
                to_echo[side] += heard * strip.echo;
                to_room[side] += heard * strip.room;
            }
        }
        push = pushed;
        let (echo, room) = (echo.run(to_echo), room.run(to_room));
        frames.push([0, 1].map(|side| {
            let mixed = dry[side] + echo[side] + room[side];
            let drive = song.finish.drive;
            let glued = warm(mixed * 0.5 * drive) * 2.0 / drive;
            desk[side]
                .iter_mut()
                .fold(glued, |sound, band| band.run(sound))
        }));
    }
    Tape { frames }
}

/// Loudness of a tape while something is sounding, dB: the louder half of its
/// slices, so that a track that rests is not taken for a quiet one.
pub fn level_db(tape: &Tape) -> f32 {
    let mid: Vec<f32> = tape.frames.iter().map(|[l, r]| 0.5 * (l + r)).collect();
    let mut slices: Vec<f32> = mid
        .chunks(RATE as usize)
        .map(|slice| loudness_db(slice, false))
        .filter(|db| *db > -60.0)
        .collect();
    slices.sort_by(f32::total_cmp);
    let loud = &slices[slices.len() / 2..];
    loud.iter().sum::<f32>() / loud.len().max(1) as f32
}

/// Levels a tape and keeps its peaks under the ceiling.
pub fn master(tape: &Tape) -> Recording {
    let mid: Vec<f32> = tape.frames.iter().map(|[l, r]| 0.5 * (l + r)).collect();
    let gain = 10.0_f32.powf((LOUDNESS_DB - loudness_db(&mid, false)) / 20.0);
    let mut samples = Vec::with_capacity(2 * tape.frames.len());
    for frame in &tape.frames {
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
    Recording { samples }
}
