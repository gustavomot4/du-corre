//! What a turbo and a bottle of nitrous add: the whistle of the wheel, the
//! relief valve, the gas rushing and the exhaust popping.

use std::f32::consts::TAU;

use crate::dsp::{Biquad, OnePole, finish_loop, finish_shot, render_ring};
use crate::exhaust::{Exhaust, Plumbing};
use crate::noise::Rng;
use crate::{Loop, RATE};

const LOOP_S: f32 = 1.5;
const SETTLE_S: f32 = 0.05;
/// Pitch of the whistle at full pressure, Hz.
const WHISTLE_HZ: f32 = 5_200.0;

fn ring(seed: u32, stream: u32) -> (usize, Vec<f32>) {
    let len = (LOOP_S * RATE) as usize;
    (len, Rng::new(seed, stream).white(len))
}

/// The turbine at full pressure: a thin tone that breathes, inside the rush of
/// the air it moves. Play it lower and softer for less.
pub fn turbo_whistle(seed: u32) -> Loop {
    let (len, white) = ring(seed, 60);
    // Whole turns in the loop, so that the tone meets itself at the seam.
    let turns = |hz: f32| (hz * LOOP_S).round() / len as f32 * TAU;
    let (tone, blade, sway) = (turns(WHISTLE_HZ), turns(WHISTLE_HZ * 1.007), turns(4.0));
    let mut air = Biquad::bandpass(3_400.0, 0.8);
    let mut dull = OnePole::new(7_000.0);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, &mut |index| {
        let at = index as f32;
        let breath = 0.8 + 0.2 * (sway * at).sin();
        let whistle = 0.16 * breath * ((tone * at).sin() + 0.6 * (blade * at).sin());
        dull.run(whistle + 0.5 * air.run(white[index]))
    });
    finish_loop(samples, -26.0)
}

/// Nitrous going down the pipe.
pub fn nitro_rush(seed: u32) -> Loop {
    let (len, white) = ring(seed, 61);
    let mut body = Biquad::bandpass(1_900.0, 0.5);
    let mut edge = Biquad::highpass(4_500.0, 0.7);
    let samples = render_ring(len, (SETTLE_S * RATE) as usize, &mut |index| {
        body.run(white[index]) + 0.25 * edge.run(white[index])
    });
    finish_loop(samples, -24.0)
}

/// The valve letting the pressure go when the driver lifts: a burst of air that
/// falls in pitch, and chops as the wheel stalls against what is left of it.
pub fn blow_off(seed: u32) -> Vec<i16> {
    let mut rng = Rng::new(seed, 62);
    let mut high = Biquad::bandpass(3_900.0, 0.8);
    let mut low = Biquad::bandpass(1_350.0, 0.9);
    let mut dull = OnePole::new(7_000.0);
    let mut chop = 0.0_f32;
    let samples: Vec<f32> = (0..(0.55 * RATE) as usize)
        .map(|index| {
            let time_s = index as f32 / RATE;
            let rise = 1.0 - (-time_s / 0.003).exp();
            // The chopping slows down as the pressure goes.
            chop += TAU * (31.0 - 22.0 * time_s) / RATE;
            let deep = 0.75 * (time_s / 0.10).min(1.0);
            let flutter = 1.0 - deep * (0.5 - 0.5 * chop.cos()).powf(1.5);
            let level = rise * (-time_s / 0.125).exp() * flutter;
            let falling = (time_s / 0.20).min(1.0);
            let noise = rng.signed();
            let hiss = (1.0 - falling) * high.run(noise) + (0.45 + falling) * low.run(noise);
            dull.run(level * hiss)
        })
        .collect();
    finish_shot(&samples, 0.5)
}

/// Fuel burning in the pipe. It is heard through what is left of the exhaust:
/// `loud` 0 is a thud behind a stock muffler, 1 a crack in an open pipe.
pub fn exhaust_pop(seed: u32, loud: f32) -> Vec<i16> {
    let loud = loud.clamp(0.0, 1.0);
    let mut rng = Rng::new(seed, 63);
    let mut pipes = Exhaust::new(&Plumbing {
        size: 1.0 + 0.12 * rng.signed(),
        open: loud,
    });
    let mut flame = Biquad::bandpass(1_300.0 + 500.0 * rng.unit(), 0.5);
    let mut boom = Biquad::lowpass(170.0, 1.1);
    let mut dull = OnePole::new(2_600.0 + 3_600.0 * loud);
    let mut cut = Biquad::highpass(48.0, 0.7);
    // Often what is left of the fuel burns a moment later.
    let second_s = 0.016 + 0.024 * rng.unit();
    let second = 0.55 * rng.unit();
    let bang = |since: f32| {
        if since < 0.0 {
            return 0.0;
        }
        let rise = 1.0 - (-since / 0.000_12).exp();
        rise * ((-since / 0.001_1).exp() - 0.22 * (-since / 0.004_5).exp())
    };
    let samples: Vec<f32> = (0..(0.26 * RATE) as usize)
        .map(|index| {
            let time_s = index as f32 / RATE;
            let blast = bang(time_s) + second * bang(time_s - second_s);
            let wave = pipes.run(0.0, blast);
            let burning = (-time_s / (0.007 + 0.009 * loud)).exp();
            let noise = flame.run(rng.signed() * burning * (1.0 - (-time_s / 0.000_6).exp()));
            let sum = 2.2 * wave + (0.5 + 1.3 * loud) * noise + 1.6 * boom.run(blast);
            cut.run(dull.run((1.7 * sum).tanh()))
        })
        .collect();
    finish_shot(&samples, 0.65)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn power(samples: &[i16]) -> f32 {
        samples.iter().map(|s| f32::from(*s).powi(2)).sum::<f32>() / samples.len() as f32
    }

    #[test]
    fn the_shots_start_at_once_and_die_away() {
        for shot in [blow_off(3), exhaust_pop(3, 0.3), exhaust_pop(4, 1.0)] {
            let sixth = shot.len() / 6;
            let (head, tail) = (&shot[..2 * sixth], &shot[5 * sixth..]);
            assert!(power(head) > 30.0 * power(tail));
            assert_eq!(shot.last().copied().unwrap_or(1).abs() / 300, 0);
        }
    }

    #[test]
    fn the_loops_meet_without_a_click() {
        for sound in [turbo_whistle(3), nitro_rush(3)] {
            let s = &sound.samples;
            let jump = |a: i16, b: i16| (i32::from(a) - i32::from(b)).abs();
            let usual = s.windows(2).map(|w| jump(w[0], w[1])).max().unwrap_or(0);
            let seam = jump(s[s.len() - 1], s[0]);
            assert!(seam <= usual, "{seam} over {usual}");
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_sound() {
        assert_eq!(turbo_whistle(7), turbo_whistle(7));
        assert_eq!(exhaust_pop(7, 0.5), exhaust_pop(7, 0.5));
        assert_ne!(blow_off(7), blow_off(8));
    }
}
