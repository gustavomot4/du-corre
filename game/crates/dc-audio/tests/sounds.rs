//! What can be measured of a sound nobody has listened to in the test run.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use std::time::Instant;

use dc_audio::{
    Bank, EngineLayer, EngineVoice, Loop, SAMPLE_RATE, Shot, Track, engine_layers, limiter_loop,
    mix_engine,
};

/// -3 dBFS in 16 bits.
const PEAK: u16 = 23_197;

fn hatch() -> EngineVoice {
    EngineVoice {
        idle_rpm: 850.0,
        redline_rpm: 6_400.0,
        cylinders: 4,
        character: 0.35,
        seed: 3,
        ..EngineVoice::default()
    }
}

fn engine() -> &'static [EngineLayer] {
    static LAYERS: OnceLock<Vec<EngineLayer>> = OnceLock::new();
    LAYERS.get_or_init(|| engine_layers(&hatch()))
}

fn surfaces() -> &'static [(&'static str, Loop)] {
    static LOOPS: OnceLock<Vec<(&'static str, Loop)>> = OnceLock::new();
    LOOPS.get_or_init(|| {
        vec![
            ("howl", dc_audio::tyre_howl(1)),
            ("lock", dc_audio::tyre_lock(1)),
            ("spin", dc_audio::tyre_spin(1)),
            ("hiss", dc_audio::tyre_hiss(1)),
            ("limiter", limiter_loop(&hatch())),
            ("pads", dc_audio::brake_rub(1)),
            ("ABS", dc_audio::abs_hammer(1)),
            ("scrub", dc_audio::tyre_scrub(1)),
            ("road", dc_audio::road_roll(1)),
            ("cobble", dc_audio::cobble_roll(1)),
            ("wind", dc_audio::wind(1)),
            ("rain in the street", dc_audio::rain_street(1)),
            ("rain on the roof", dc_audio::rain_roof(1)),
            ("people talking", dc_audio::chatter(1)),
        ]
    })
}

fn surface(name: &str) -> &'static Loop {
    let found = surfaces().iter().find(|(known, _)| *known == name);
    &found.unwrap_or_else(|| panic!("no loop called {name}")).1
}

fn every_loop() -> Vec<(String, &'static Loop)> {
    let engine = engine().iter().flat_map(|layer| {
        [
            (format!("{:.0} rpm on", layer.rpm), &layer.on),
            (format!("{:.0} rpm off", layer.rpm), &layer.off),
        ]
    });
    let surfaces = surfaces()
        .iter()
        .map(|(name, sound)| ((*name).to_owned(), sound));
    engine.chain(surfaces).collect()
}

fn rms(samples: &[i16]) -> f32 {
    let power: f64 = samples.iter().map(|&s| f64::from(s).powi(2)).sum();
    (power / samples.len() as f64).sqrt() as f32
}

fn db(ratio: f32) -> f32 {
    20.0 * ratio.log10()
}

/// Amplitude of one frequency (Goertzel over the whole loop).
fn tone(samples: &[i16], freq_hz: f64) -> f32 {
    let turn = std::f64::consts::TAU * freq_hz / f64::from(SAMPLE_RATE);
    let (mut one, mut two) = (0.0_f64, 0.0_f64);
    for &sample in samples {
        let next = f64::from(sample) + 2.0 * turn.cos() * one - two;
        two = one;
        one = next;
    }
    let power = one * one + two * two - 2.0 * turn.cos() * one * two;
    (power.max(0.0).sqrt() * 2.0 / samples.len() as f64) as f32
}

const FFT: usize = 8_192;

/// Mean power spectrum, `FFT / 2` bins of `SAMPLE_RATE / FFT` hertz.
fn spectrum(samples: &[i16]) -> Vec<f32> {
    let mut mean = vec![0.0_f32; FFT / 2];
    let blocks = 24;
    for block in 0..blocks {
        let start = block * samples.len() / blocks;
        let mut re: Vec<f32> = (0..FFT)
            .map(|i| {
                let window = 0.5 - 0.5 * (TAU * i as f32 / FFT as f32).cos();
                f32::from(samples[(start + i) % samples.len()]) * window
            })
            .collect();
        let mut im = vec![0.0; FFT];
        fft(&mut re, &mut im);
        for (bin, total) in mean.iter_mut().enumerate() {
            *total += re[bin] * re[bin] + im[bin] * im[bin];
        }
    }
    mean
}

fn fft(re: &mut [f32], im: &mut [f32]) {
    let len = re.len();
    let bits = len.trailing_zeros();
    for i in 0..len {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
        }
    }
    let mut half = 1;
    while half < len {
        for k in 0..half {
            let (sin, cos) = (-PI * k as f32 / half as f32).sin_cos();
            for a in (k..len).step_by(half * 2) {
                let b = a + half;
                let (x, y) = (re[b] * cos - im[b] * sin, re[b] * sin + im[b] * cos);
                (re[b], im[b]) = (re[a] - x, im[a] - y);
                re[a] += x;
                im[a] += y;
            }
        }
        half *= 2;
    }
}

fn bin_hz(bin: usize) -> f32 {
    bin as f32 * SAMPLE_RATE as f32 / FFT as f32
}

/// Share of the energy between two frequencies, `0..1`.
fn share(samples: &[i16], from_hz: f32, to_hz: f32) -> f32 {
    let spectrum = spectrum(samples);
    let inside: f32 = (0..spectrum.len())
        .filter(|&bin| (from_hz..to_hz).contains(&bin_hz(bin)))
        .map(|bin| spectrum[bin])
        .sum();
    inside / spectrum.iter().sum::<f32>()
}

fn centroid(samples: &[i16]) -> f32 {
    let spectrum = spectrum(samples);
    let moment: f32 = (0..spectrum.len())
        .map(|bin| bin_hz(bin) * spectrum[bin])
        .sum();
    moment / spectrum.iter().sum::<f32>()
}

#[test]
fn loops_have_no_seam() {
    for (name, sound) in every_loop() {
        let samples: Vec<f32> = sound.samples.iter().map(|&s| f32::from(s)).collect();
        let len = samples.len();
        let step = |i: usize| samples[(i + 1) % len] - samples[i % len];
        let bend = |i: usize| step(i + 1) - step(i);
        let typical = |of: &dyn Fn(usize) -> f32| {
            ((0..len - 2).map(|i| of(i).powi(2)).sum::<f32>() / len as f32).sqrt()
        };
        let jump = step(len - 1).abs() / typical(&step);
        let kink = bend(len - 2).abs().max(bend(len - 1).abs()) / typical(&bend);
        assert!(
            jump < 4.0,
            "{name}: jumps {jump:.1}x its usual step at the seam"
        );
        assert!(
            kink < 5.0,
            "{name}: bends {kink:.1}x its usual slope change at the seam"
        );
    }
}

#[test]
fn sounds_leave_headroom_and_carry_no_offset() {
    let shots = [
        dc_audio::shift_clunk(1),
        dc_audio::impact(1),
        dc_audio::driveline_shove(1),
    ];
    let shots = shots
        .iter()
        .map(|shot| ("one shot".to_owned(), shot.as_slice()));
    let loops = every_loop();
    let loops = loops
        .iter()
        .map(|(name, sound)| (name.clone(), sound.samples.as_slice()));
    for (name, samples) in loops.chain(shots) {
        let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        let mean = samples.iter().map(|&s| f64::from(s)).sum::<f64>() / samples.len() as f64;
        assert!((3_000..=PEAK).contains(&peak), "{name}: peak {peak}");
        assert!(mean.abs() < 2.0, "{name}: offset {mean:.2}");
    }
}

#[test]
fn loudest_exhaust_still_leaves_headroom() {
    let usual = [(3, 1.0, 0.0), (4, 0.0, 0.0), (4, 1.0, 0.0), (8, 1.0, 0.0)];
    let extremes = [(4, 1.0, -1.0), (4, 1.0, 1.0), (6, 1.0, 1.0), (8, 0.0, 1.0)];
    for (cylinders, character, depth) in usual.into_iter().chain(extremes) {
        let voice = EngineVoice {
            cylinders,
            character,
            depth,
            ticks: 3.0,
            ..hatch()
        };
        for layer in engine_layers(&voice) {
            for samples in [&layer.on.samples, &layer.off.samples] {
                let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
                assert!(
                    peak <= PEAK,
                    "{cylinders} cylinders at {:.0}: {peak}",
                    layer.rpm
                );
            }
        }
    }
}

/// Words live above 1.5 kHz, in the gaps between syllables, and in a voice louder
/// than the rest. A crowd heard from the street has none of the three.
#[test]
fn nobody_in_the_crowd_can_be_understood() {
    let crowd = &surface("people talking").samples;
    let clear = share(crowd, 1_500.0, 20_000.0);
    assert!(clear < 0.03, "{:.1} % of it is clear", clear * 100.0);
    let levels: Vec<f32> = crowd
        .chunks(SAMPLE_RATE as usize / 8)
        .filter(|chunk| chunk.len() == SAMPLE_RATE as usize / 8)
        .map(|chunk| db(rms(chunk)))
        .collect();
    let mean = levels.iter().sum::<f32>() / levels.len() as f32;
    let loudest = levels.iter().copied().fold(f32::MIN, f32::max) - mean;
    let quietest = mean - levels.iter().copied().fold(f32::MAX, f32::min);
    assert!(
        loudest < 3.5,
        "somebody shouts, {loudest:.1} dB over the rest"
    );
    assert!(quietest < 4.0, "all go silent, {quietest:.1} dB down");
    // And yet it is people: the weight is where chests and throats are.
    assert!(share(crowd, 150.0, 1_000.0) > 0.8);
}

#[test]
fn the_horn_has_two_notes_and_cuts_through_the_street() {
    let horn = dc_audio::horn();
    assert_eq!(horn.samples.len() as u32, SAMPLE_RATE / 2);
    let notes = share(&horn.samples, 390.0, 415.0) + share(&horn.samples, 495.0, 515.0);
    assert!(notes > 0.15, "{notes}");
    // The ear hears best from 1.5 to 5 kHz, where an engine has little.
    assert!(share(&horn.samples, 1_500.0, 5_000.0) > 0.2);
}

#[test]
fn one_shots_start_and_end_in_silence() {
    for shot in [
        dc_audio::shift_clunk(1),
        dc_audio::impact(1),
        dc_audio::driveline_shove(1),
        dc_audio::exhaust_pop(1, 0.0),
        dc_audio::exhaust_pop(1, 1.0),
        dc_audio::blow_off(1),
        dc_audio::wiper_stroke(1),
    ] {
        let peak = f32::from(shot.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0) as i16);
        assert!(f32::from(shot[0]).abs() < 0.05 * peak);
        assert!(
            shot[shot.len() - 50..]
                .iter()
                .all(|&s| f32::from(s).abs() < 0.01 * peak)
        );
        assert!(shot.len() < SAMPLE_RATE as usize * 7 / 10);
    }
}

#[test]
fn what_flies_makes_its_own_noise() {
    use dc_audio::{Knock, knock};
    let all = [
        Knock::Bin,
        Knock::Bags,
        Knock::Sign,
        Knock::Phone,
        Knock::Cone,
    ];
    let shots = all.map(|what| knock(what, 1));
    for (what, shot) in all.iter().zip(&shots) {
        let peak = shot.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!((3_000..=PEAK).contains(&peak), "{what:?}: peak {peak}");
        assert!(shot[0].unsigned_abs() < peak / 20, "{what:?} clicks");
        let tail = &shot[shot.len() - 50..];
        assert!(
            tail.iter().all(|s| s.unsigned_abs() < peak / 50),
            "{what:?} is cut short"
        );
        assert_eq!(&knock(*what, 1), shot);
    }
    assert!((1..5).all(|i| shots[i] != shots[0]));
}

#[test]
fn a_seed_always_gives_the_same_sound() {
    assert_eq!(engine_layers(&hatch()), engine());
    assert_eq!(&dc_audio::tyre_howl(1), surface("howl"));
    assert_eq!(&limiter_loop(&hatch()), surface("limiter"));
    assert_eq!(dc_audio::impact(7), dc_audio::impact(7));
    assert_ne!(dc_audio::impact(7), dc_audio::impact(8));
    assert_ne!(&dc_audio::wind(2), surface("wind"));
    let other = EngineVoice { seed: 4, ..hatch() };
    assert_ne!(engine_layers(&other)[5].on, engine()[5].on);
}

#[test]
fn layers_cover_idle_to_redline_in_small_steps() {
    let layers = engine();
    assert!((layers[0].rpm - 850.0).abs() < 1.0);
    assert!((layers[layers.len() - 1].rpm - 6_400.0).abs() < 1.0);
    for pair in layers.windows(2) {
        let ratio = pair[1].rpm / pair[0].rpm;
        assert!(ratio > 1.05 && ratio < 1.205, "{ratio}");
    }
    for layer in layers {
        assert_eq!(layer.on.samples.len(), layer.off.samples.len());
        let seconds = layer.on.samples.len() as f32 / SAMPLE_RATE as f32;
        assert!(seconds >= 1.0);
        let cycles =
            f64::from(layer.rpm) / 120.0 * layer.on.samples.len() as f64 / f64::from(SAMPLE_RATE);
        assert!((cycles - cycles.round()).abs() < 1e-3, "{cycles} cycles");
    }
}

/// The strongest line is always a multiple of the firing frequency, and from the
/// middle of the range up it is the firing frequency itself, or within 3 dB.
#[test]
fn the_note_is_the_firing_frequency() {
    for layer in engine() {
        let half_order = f64::from(layer.rpm) / 120.0;
        let lines: Vec<f32> = (1..=64)
            .map(|line| tone(&layer.on.samples, f64::from(line) * half_order))
            .collect();
        let strongest = (0..lines.len()).fold(0, |a, b| if lines[b] > lines[a] { b } else { a });
        assert_eq!(
            (strongest + 1) % 4,
            0,
            "{:.0} rpm: line {strongest}",
            layer.rpm
        );
        if layer.rpm > 2_500.0 {
            let behind = db(lines[strongest] / lines[3]);
            assert!(
                behind < 3.0,
                "{:.0} rpm: firing is {behind:.1} dB down",
                layer.rpm
            );
        }
    }
}

#[test]
fn load_is_louder_and_brighter_than_overrun() {
    for layer in engine() {
        let drop = db(rms(&layer.on.samples) / rms(&layer.off.samples));
        assert!(
            (4.5..10.0).contains(&drop),
            "{:.0} rpm: {drop:.1} dB",
            layer.rpm
        );
        let (on, off) = (centroid(&layer.on.samples), centroid(&layer.off.samples));
        assert!(
            on > off,
            "{:.0} rpm: {on:.0} Hz on, {off:.0} Hz off",
            layer.rpm
        );
    }
}

/// At the same instant both loops push much the same way, so half throttle is
/// never quieter than overrun.
#[test]
fn load_and_overrun_never_cancel() {
    for layer in engine() {
        let half: Vec<i16> = layer
            .on
            .samples
            .iter()
            .zip(&layer.off.samples)
            .map(|(&on, &off)| ((f32::from(on) + f32::from(off)) * 0.707) as i16)
            .collect();
        let (on, off) = (rms(&layer.on.samples), rms(&layer.off.samples));
        let expected = (0.5 * (on * on + off * off)).sqrt();
        let gain = db(rms(&half) / expected);
        assert!(gain > -1.0, "{:.0} rpm: {gain:.1} dB", layer.rpm);
    }
}

#[test]
fn the_engine_brightens_with_rpm_and_stays_soft_on_top() {
    let centroids: Vec<f32> = engine().iter().map(|l| centroid(&l.on.samples)).collect();
    let mean = |part: &[f32]| part.iter().sum::<f32>() / part.len() as f32;
    let third = centroids.len() / 3;
    let (low, middle, high) = (
        mean(&centroids[..third]),
        mean(&centroids[third..2 * third]),
        mean(&centroids[2 * third..]),
    );
    assert!(
        low < middle && middle < high,
        "{low:.0} {middle:.0} {high:.0} Hz"
    );
    for layer in engine() {
        let harsh = share(&layer.on.samples, 4_000.0, 22_050.0);
        assert!(
            harsh < 0.015,
            "{:.0} rpm: {harsh:.4} above 4 kHz",
            layer.rpm
        );
    }
}

#[test]
fn rain_is_a_hiss_outside_and_a_drumming_inside() {
    let street = &surface("rain in the street").samples;
    let roof = &surface("rain on the roof").samples;
    assert!(centroid(street) > 2.0 * centroid(roof));
    assert!(share(roof, 100.0, 700.0) > 0.6);
    // Loudness over 20 ms pieces: rain on metal comes in knocks, never even.
    let unevenness = |samples: &[i16]| {
        let pieces: Vec<f32> = samples.chunks(882).map(rms).collect();
        let mean = pieces.iter().sum::<f32>() / pieces.len() as f32;
        let spread = pieces.iter().map(|p| (p - mean).powi(2)).sum::<f32>();
        (spread / pieces.len() as f32).sqrt() / mean
    };
    assert!(unevenness(roof) > 2.0 * unevenness(street));
}

#[test]
fn a_crowd_breathes_without_going_quiet() {
    let crowd = &surface("people talking").samples;
    // Voices, neither a rumble nor a hiss.
    let voices = share(crowd, 150.0, 3_500.0);
    assert!(voices > 0.85, "{voices}");
    let pieces: Vec<f32> = crowd.chunks(SAMPLE_RATE as usize / 10).map(rms).collect();
    let mean = pieces.iter().sum::<f32>() / pieces.len() as f32;
    let least = pieces.iter().copied().fold(f32::INFINITY, f32::min);
    let most = pieces.iter().copied().fold(0.0, f32::max);
    assert!(
        least > mean * 0.6 && most > mean * 1.15,
        "{least} {mean} {most}"
    );
}

#[test]
fn loops_of_a_family_are_equally_loud() {
    // Plain effective value: the crate levels by perceived loudness, so allow
    // for the difference between the two.
    let spread = |levels: Vec<f32>| {
        let top = levels.iter().copied().fold(f32::MIN, f32::max);
        top - levels.iter().copied().fold(f32::MAX, f32::min)
    };
    let of = |sound: &Loop| db(rms(&sound.samples));
    let engine: Vec<f32> = engine().iter().map(|l| of(&l.on)).collect();
    // The low end needs more of it to sound as loud, and changes little by little.
    assert!(
        engine
            .windows(2)
            .all(|pair| (pair[1] - pair[0]).abs() < 0.8)
    );
    assert!(spread(engine) < 3.5);
    // The hiss sits where the ear is keenest, so it needs far less.
    let tyres = ["howl", "lock", "spin", "scrub"].map(|n| of(surface(n)));
    assert!(spread(tyres.to_vec()) < 2.5, "{tyres:.1?}");
    assert!(spread(["road", "cobble", "wind"].map(|n| of(surface(n))).to_vec()) < 2.0);
}

#[test]
fn mix_keeps_constant_power_and_never_jumps() {
    let rpms: Vec<f32> = engine().iter().map(|layer| layer.rpm).collect();
    let gain_of = |rpm: f32, index: usize| -> f32 {
        let mix = mix_engine(&rpms, rpm);
        mix.iter()
            .filter(|m| m.index == index)
            .map(|m| m.gain)
            .sum()
    };
    for step in 0..6_400 {
        let rpm = 700.0 + step as f32;
        let mix = mix_engine(&rpms, rpm);
        let power: f32 = mix.iter().map(|m| m.gain * m.gain).sum();
        assert!((power - 1.0).abs() < 1e-4, "{rpm} rpm: power {power}");
        for part in mix.iter().filter(|m| m.gain > 0.01) {
            assert!((part.pitch * rpms[part.index] - rpm).abs() < 0.05);
            if (850.0..=6_400.0).contains(&rpm) {
                assert!(
                    (0.8..1.21).contains(&part.pitch),
                    "{rpm} rpm: {}",
                    part.pitch
                );
            }
        }
        for index in 0..rpms.len() {
            let jump = (gain_of(rpm + 1.0, index) - gain_of(rpm, index)).abs();
            assert!(jump < 0.02, "{rpm} rpm, layer {index}: {jump}");
        }
    }
}

#[test]
fn mix_survives_the_edges() {
    let rpms = [1_000.0, 1_200.0, 1_400.0];
    let below = mix_engine(&rpms, 0.0);
    assert_eq!(
        (below[0].index, below[0].gain, below[0].pitch),
        (0, 1.0, 0.5)
    );
    assert_eq!(below[1].gain, 0.0);
    let above = mix_engine(&rpms, 9_000.0);
    assert_eq!(
        (above[1].index, above[1].gain, above[1].pitch),
        (2, 1.0, 1.5)
    );
    assert!(above[0].gain.abs() < 1e-6);
    let alone = mix_engine(&[2_000.0], 2_500.0);
    assert_eq!((alone[0].index, alone[0].gain), (0, 1.0));
    assert_eq!(alone[1].gain, 0.0);
    assert!(mix_engine(&[], 2_000.0).iter().all(|m| m.gain == 0.0));
    let lost = mix_engine(&rpms, f32::NAN);
    assert!(
        lost.iter()
            .all(|m| m.gain.is_finite() && m.pitch.is_finite())
    );
}

#[test]
fn a_big_engine_is_darker_than_a_small_one() {
    let sound = |depth: f32| {
        let layers = engine_layers(&EngineVoice { depth, ..hatch() });
        let hz: f32 = layers.iter().map(|l| centroid(&l.on.samples)).sum();
        hz / layers.len() as f32
    };
    let (small, usual, big) = (sound(-0.8), sound(0.0), sound(0.8));
    println!("centroids: {small:.0}, {usual:.0} and {big:.0} Hz");
    assert!(small > 1.12 * usual, "{small:.0} against {usual:.0} Hz");
    assert!(big < 0.88 * usual, "{big:.0} against {usual:.0} Hz");
}

#[test]
fn a_broken_car_sheet_still_makes_a_sound() {
    let voice = EngineVoice {
        idle_rpm: f32::NAN,
        redline_rpm: -5.0,
        cylinders: 0,
        character: f32::INFINITY,
        growl: f32::NAN,
        crackle: -3.0,
        ..EngineVoice::default()
    };
    let layers = engine_layers(&voice);
    assert!(layers.len() >= 2);
    assert!(layers.iter().all(|l| rms(&l.on.samples) > 500.0));
    assert!(rms(&limiter_loop(&voice).samples) > 500.0);
}

/// Loudness over pieces of 10 ms, dB.
fn envelope(samples: &[i16]) -> Vec<f32> {
    samples
        .chunks(SAMPLE_RATE as usize / 100)
        .map(|piece| db(rms(piece).max(1.0)))
        .collect()
}

/// "Ta-ta-ta": silences and bangs about ten times a second, never evenly.
#[test]
fn the_limiter_stutters_and_bangs() {
    for character in [0.35, 1.0] {
        let voice = EngineVoice {
            character,
            crackle: 0.75 * character,
            ..hatch()
        };
        let sound = limiter_loop(&voice);
        let levels = envelope(&sound.samples);
        let mut sorted = levels.clone();
        sorted.sort_by(f32::total_cmp);
        let at = |share: f32| sorted[(share * (sorted.len() - 1) as f32) as usize];
        assert!(at(0.9) - at(0.1) > 8.0, "only {:.1} dB", at(0.9) - at(0.1));
        // Count the falls through the middle, with some slack against ripples.
        let middle = 0.5 * (at(0.9) + at(0.1));
        let mut loud = true;
        let mut falls = Vec::new();
        for (index, &level) in levels.iter().enumerate() {
            if loud && level < middle - 1.5 {
                loud = false;
                falls.push(index as f32 / 100.0);
            } else if level > middle + 1.5 {
                loud = true;
            }
        }
        let seconds = sound.samples.len() as f32 / SAMPLE_RATE as f32;
        let rate = falls.len() as f32 / seconds;
        assert!((7.0..15.0).contains(&rate), "{rate:.1} cuts a second");
        let gaps: Vec<f32> = falls.windows(2).map(|pair| pair[1] - pair[0]).collect();
        let shortest = gaps.iter().copied().fold(f32::MAX, f32::min);
        let longest = gaps.iter().copied().fold(0.0, f32::max);
        assert!(longest > 1.08 * shortest, "a metronome: {gaps:.3?}");
    }
}

#[test]
fn tyres_are_several_voices_not_a_whistle() {
    let bands: [(&str, f32, f32); 3] = [
        ("howl", 450.0, 3_200.0),
        ("lock", 250.0, 2_600.0),
        ("spin", 500.0, 3_800.0),
    ];
    for (name, from, to) in bands {
        let samples = &surface(name).samples;
        let inside = share(samples, from, to);
        assert!(inside > 0.85, "{name}: {inside:.2} in its band");
        // A whistle keeps most of its energy in one line.
        let spectrum = spectrum(samples);
        let top = spectrum.iter().copied().fold(0.0, f32::max);
        let line = top / spectrum.iter().sum::<f32>();
        assert!(line < 0.10, "{name}: {line:.2} in one line");
    }
    // Each way of sliding has a place of its own.
    let [lock, howl, spin, hiss] =
        ["lock", "howl", "spin", "hiss"].map(|name| centroid(&surface(name).samples));
    assert!(
        1.1 * lock < howl && 1.1 * howl < spin && 1.3 * spin < hiss,
        "{lock:.0} {howl:.0} {spin:.0} {hiss:.0} Hz"
    );
}

#[test]
fn scrub_and_cobble_sit_low() {
    assert!(share(&surface("scrub").samples, 80.0, 1_000.0) > 0.7);
    assert!(share(&surface("cobble").samples, 40.0, 500.0) > 0.7);
}

#[test]
fn road_and_wind_are_broad_and_fall_with_frequency() {
    for name in ["road", "wind"] {
        let samples = &surface(name).samples;
        let octaves: Vec<f32> = [125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0]
            .map(|low| 10.0 * share(samples, low, low * 2.0).log10())
            .to_vec();
        assert!(
            octaves[..4].iter().all(|&level| level > -14.0),
            "{name}: {octaves:.0?}"
        );
        for pair in octaves[3..].windows(2) {
            let slope = pair[1] - pair[0];
            assert!((-14.0..-2.0).contains(&slope), "{name}: {octaves:.0?}");
        }
    }
}

#[test]
fn everything_is_made_quickly_and_fits() {
    let start = Instant::now();
    let bank = Bank::new(&hatch());
    let total_s = start.elapsed().as_secs_f32();
    let engine: usize = bank.engine.iter().map(|l| 4 * l.on.samples.len()).sum();
    let loops: usize = Track::ALL.iter().map(|&t| 2 * bank.track(t).len()).sum();
    let shots: usize = Shot::ALL.iter().map(|&s| 2 * bank.shot(s).len()).sum();
    let bytes = engine + loops + shots;
    println!("everything in {total_s:.3} s, {bytes} bytes");
    assert!(bytes < 9_000_000, "{bytes}");
    // The target is 0.4 s; other tests share the processor and CI is slower.
    assert!(total_s < 4.0);
    for (index, shot) in Shot::ALL.into_iter().enumerate() {
        assert_eq!(shot.index(), index);
    }
}
