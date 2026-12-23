//! Basses, brass, bells and leads.

use dc_audio::dsp::OnePole;

use crate::instrument::{
    Glide, Hit, Instrument, Knobs, Phase, Sweep, Swell, chase, fade, note_hz, warm,
};

/// The bass of the paredão: an 808 that slides between notes.
///
/// `grit = 0` is a clean sub, 1 the automotivo with saws in the low mids, and
/// `dirt` adds the overdriven 808 of phonk.
pub(crate) struct Bass {
    sub: Phase,
    saws: [Phase; 2],
    pitch: Glide,
    swell: Swell,
    punch: f32,
    ring: f32,
    grit: f32,
    dirt: f32,
    bend: f32,
    punch_fade: f32,
    ring_fade: f32,
    filters: [Sweep; 2],
    soft: OnePole,
    edge: OnePole,
}

impl Bass {
    pub fn new(knobs: &mut Knobs) -> Self {
        let ring_s = knobs.get("ring_s", 0.0);
        Self {
            sub: Phase::default(),
            saws: [Phase(0.17), Phase(0.63)],
            pitch: Glide::new(knobs.get("slide_s", 0.048)),
            swell: Swell::new(0.007, knobs.get("fall_s", 0.105)),
            punch: 0.0,
            ring: 1.0,
            grit: knobs.get("grit", 0.0),
            dirt: knobs.get("dirt", 0.0),
            bend: knobs.get("bend", 0.36),
            punch_fade: fade(knobs.get("punch_s", 0.055)),
            ring_fade: if ring_s > 0.0 { fade(ring_s) } else { 1.0 },
            filters: [Sweep::default(), Sweep::default()],
            // Enough of the overtones to hear the note on a small speaker.
            soft: OnePole::new(knobs.get("tone_hz", 520.0)),
            edge: OnePole::new(knobs.get("edge_hz", 1_900.0)),
        }
    }
}

impl Instrument for Bass {
    fn hit(&mut self, hit: &Hit) {
        let slide = hit.slide && self.swell.level > 0.05;
        self.pitch.go(hit.hz(), slide);
        if !slide {
            self.punch = 1.0;
            self.ring = 1.0;
        }
        self.swell.open(hit.gate(), hit.strength);
    }

    fn next(&mut self) -> [f32; 2] {
        let base = self.pitch.next();
        let level = self.swell.next() * self.ring;
        self.punch *= self.punch_fade;
        self.ring *= self.ring_fade;
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        let hz = base * (1.0 + self.bend * self.punch * self.punch);
        let sub = self.sub.sine(hz);
        let octave = (std::f32::consts::TAU * 2.0 * self.sub.0).sin();

        let mut out = if self.grit > 0.0 {
            let one = self.saws[0].saw(hz * 1.993);
            let two = self.saws[1].saw(hz * 2.007);
            let cutoff = 180.0 + 360.0 * self.punch;
            let low = warm(sub * 1.35) * 0.86;
            let left = self.filters[0].low(one * 0.7 + two * 0.3, cutoff, 0.52);
            let right = self.filters[1].low(two * 0.7 + one * 0.3, cutoff, 0.52);
            [left, right].map(|mid| low + warm(mid * 1.85) * 0.36 * self.grit)
        } else {
            let driven = warm((sub * 1.65 + octave * 0.48) * (1.25 + 0.55 * self.punch));
            [self.soft.run(driven); 2]
        };
        if self.dirt > 0.0 {
            let burnt = self
                .edge
                .run(warm((sub + 0.3 * octave) * (2.0 + 5.0 * self.dirt)));
            for side in &mut out {
                *side = *side * (1.0 - 0.45 * self.dirt) + burnt * 0.62 * self.dirt;
            }
        }
        out.map(|side| side * level)
    }
}

/// Hollow metal strike of the 808 cowbell, the lead of drift phonk.
pub(crate) struct Cowbell {
    low: Phase,
    high: Phase,
    pitch: Glide,
    level: f32,
    strike: f32,
    level_fade: f32,
    strike_fade: f32,
    drive: f32,
    body: Sweep,
    warmth: OnePole,
}

impl Cowbell {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            low: Phase::default(),
            high: Phase(0.25),
            pitch: Glide::new(0.020),
            level: 0.0,
            strike: 0.0,
            level_fade: fade(knobs.get("ring_s", 0.082)),
            strike_fade: fade(0.006),
            drive: knobs.get("drive", 1.9),
            body: Sweep::default(),
            warmth: OnePole::new(knobs.get("tone_hz", 2_350.0)),
        }
    }
}

impl Instrument for Cowbell {
    fn hit(&mut self, hit: &Hit) {
        self.pitch.go(hit.hz(), hit.slide && self.level > 0.06);
        self.level = hit.strength;
        self.strike = hit.strength;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < 1.0e-5 {
            return [0.0; 2];
        }
        let hz = self.pitch.next();
        let raw = self.low.square(hz) * 0.64 + self.high.square(hz * 1.4815) * 0.44;
        let hollow = self.body.band(raw, (hz * 1.45).clamp(380.0, 2_400.0), 0.34);
        let metal = hollow * 1.35 + raw * self.strike * 0.35;
        let sound = self.warmth.run(warm(metal * self.drive)) * self.level;
        self.level *= self.level_fade;
        self.strike *= self.strike_fade;
        [sound * 1.04, sound * 0.92]
    }
}

/// Low horns of the dirty south: five saws that scoop into the note.
pub(crate) struct Brass {
    saws: [Phase; 5],
    pitch: Glide,
    swell: Swell,
    scoop: f32,
    bite: f32,
    bright: f32,
    scoop_fade: f32,
    bite_fade: f32,
    filters: [Sweep; 2],
}

impl Brass {
    /// Ratio to the note, left gain, right gain.
    const STACK: [(f32, f32, f32); 5] = [
        (0.5, 0.55, 0.55),
        (0.994, 0.88, 0.25),
        (1.0, 0.65, 0.65),
        (1.006, 0.25, 0.88),
        (2.0, 0.28, 0.28),
    ];

    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            saws: [0.0, 0.21, 0.43, 0.67, 0.84].map(Phase),
            pitch: Glide::new(0.030),
            swell: Swell::new(0.008, knobs.get("fall_s", 0.055)),
            scoop: 0.0,
            bite: 0.0,
            bright: knobs.get("bright", 0.92),
            scoop_fade: fade(0.020),
            bite_fade: fade(knobs.get("bite_s", 0.11)),
            filters: [Sweep::default(), Sweep::default()],
        }
    }
}

impl Instrument for Brass {
    fn hit(&mut self, hit: &Hit) {
        let slide = hit.slide && self.swell.level > 0.08;
        self.pitch.go(hit.hz(), slide);
        if !slide {
            self.scoop = 1.0;
        }
        self.bite = 1.0;
        self.swell.open(hit.gate(), hit.strength);
    }

    fn next(&mut self) -> [f32; 2] {
        let base = self.pitch.next();
        let level = self.swell.next();
        self.scoop *= self.scoop_fade;
        self.bite *= self.bite_fade;
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        let hz = base * (1.0 - 0.055 * self.scoop);
        let mut sides = [0.0; 2];
        for (saw, (ratio, left, right)) in self.saws.iter_mut().zip(Self::STACK) {
            let sound = saw.saw(hz * ratio);
            sides[0] += sound * left;
            sides[1] += sound * right;
        }
        let cutoff = (420.0 + 1_450.0 * self.bite * self.bright).clamp(280.0, 2_800.0);
        let mut out = [0.0; 2];
        for ((out, side), filter) in out.iter_mut().zip(sides).zip(&mut self.filters) {
            *out = warm(filter.low(side * 0.36, cutoff, 0.52) * 1.55) * level;
        }
        out
    }
}

/// Dark bell, struck: one sine bending another.
pub(crate) struct Bell {
    strikes: [Strike; 4],
    turn: usize,
    ratio: f32,
    bend: f32,
    level_fade: f32,
    bend_fade: f32,
}

#[derive(Default, Clone, Copy)]
struct Strike {
    hz: f32,
    tone: Phase,
    metal: Phase,
    level: f32,
    bend: f32,
}

impl Bell {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            strikes: [Strike::default(); 4],
            turn: 0,
            ratio: knobs.get("ratio", 2.0),
            bend: knobs.get("metal", 1.15),
            level_fade: fade(knobs.get("ring_s", 0.34)),
            bend_fade: fade(knobs.get("metal_s", 0.075)),
        }
    }
}

impl Instrument for Bell {
    fn hit(&mut self, hit: &Hit) {
        for &note in hit.notes() {
            self.turn = (self.turn + 1) % self.strikes.len();
            self.strikes[self.turn] = Strike {
                hz: note_hz(note),
                level: hit.strength,
                bend: hit.strength,
                ..Strike::default()
            };
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let mut sound = 0.0;
        for strike in self.strikes.iter_mut().filter(|s| s.level > 1.0e-5) {
            let metal = strike.metal.sine(strike.hz * self.ratio) * self.bend * strike.bend;
            let phase = strike.tone.step(strike.hz);
            sound += (std::f32::consts::TAU * phase + metal).sin() * strike.level;
            strike.level *= self.level_fade;
            strike.bend *= self.bend_fade;
        }
        [sound * 0.92, sound * 1.05]
    }
}

/// A whole orchestra hitting one chord.
pub(crate) struct Stab {
    saws: [[Phase; 2]; 5],
    hz: [f32; 5],
    count: usize,
    level: f32,
    bite: f32,
    bright: f32,
    level_fade: f32,
    bite_fade: f32,
    filters: [Sweep; 2],
}

impl Stab {
    pub fn new(knobs: &mut Knobs) -> Self {
        let start = |n: f32| [Phase(0.17 * n), Phase((0.37 + 0.23 * n).fract())];
        Self {
            saws: [0.0, 1.0, 2.0, 3.0, 4.0].map(start),
            hz: [0.0; 5],
            count: 0,
            level: 0.0,
            bite: 0.0,
            bright: knobs.get("bright", 1.0),
            level_fade: fade(knobs.get("ring_s", 0.22)),
            bite_fade: fade(knobs.get("bite_s", 0.11)),
            filters: [Sweep::default(), Sweep::default()],
        }
    }
}

impl Instrument for Stab {
    fn hit(&mut self, hit: &Hit) {
        self.count = hit.notes().len();
        for (hz, &note) in self.hz.iter_mut().zip(hit.notes()) {
            *hz = note_hz(note);
        }
        self.level = hit.strength;
        self.bite = 1.0;
    }

    fn next(&mut self) -> [f32; 2] {
        if self.level < 1.0e-5 {
            return [0.0; 2];
        }
        let mut sides = [0.0; 2];
        for (pair, hz) in self.saws.iter_mut().zip(self.hz).take(self.count) {
            sides[0] += pair[0].saw(hz * 0.996);
            sides[1] += pair[1].saw(hz * 1.004);
        }
        let share = 1.14 / (self.count.max(1) as f32);
        let cutoff = 420.0 + 1_650.0 * self.bite * self.bright;
        let mut out = [0.0; 2];
        for ((out, side), filter) in out.iter_mut().zip(sides).zip(&mut self.filters) {
            *out = warm(filter.low(side * share, cutoff, 0.54) * 1.35) * self.level;
        }
        self.level *= self.level_fade;
        self.bite *= self.bite_fade;
        out
    }
}

/// One voice that sings with glide and vibrato.
///
/// `square` mixes from saw to square, `wide` detunes the sides, `scream` drives it
/// into the whistle of the automotivo.
pub(crate) struct Lead {
    oscillators: [Phase; 4],
    pitch: Glide,
    swell: Swell,
    age: f32,
    shake: Phase,
    square: f32,
    wide: f32,
    cutoff_hz: f32,
    bite: f32,
    open: f32,
    bite_fade: f32,
    damp: f32,
    vibrato: f32,
    scream: f32,
    filters: [Sweep; 2],
}

impl Lead {
    pub fn new(knobs: &mut Knobs) -> Self {
        Self {
            oscillators: [0.0, 0.31, 0.57, 0.79].map(Phase),
            pitch: Glide::new(knobs.get("slide_s", 0.035)),
            swell: Swell::new(knobs.get("rise_s", 0.006), knobs.get("fall_s", 0.06)),
            age: 0.0,
            shake: Phase::default(),
            square: knobs.get("square", 0.0),
            wide: knobs.get("wide", 0.006),
            cutoff_hz: knobs.get("cutoff_hz", 2_600.0),
            bite: knobs.get("bite", 0.8),
            open: 0.0,
            bite_fade: fade(knobs.get("bite_s", 0.12)),
            damp: knobs.get("damp", 0.6),
            vibrato: knobs.get("vibrato", 0.006),
            scream: knobs.get("scream", 0.0),
            filters: [Sweep::default(), Sweep::default()],
        }
    }
}

impl Instrument for Lead {
    fn hit(&mut self, hit: &Hit) {
        self.pitch
            .go(hit.hz(), hit.slide && self.swell.level > 0.05);
        self.swell.open(hit.gate(), hit.strength);
        self.open = 1.0;
        self.age = 0.0;
    }

    fn next(&mut self) -> [f32; 2] {
        let base = self.pitch.next();
        let level = self.swell.next();
        if self.swell.is_silent() {
            return [0.0; 2];
        }
        // Nobody starts a note already shaking it.
        self.age += (1.0 - self.age) * chase(0.35);
        let hz = base * (1.0 + self.vibrato * self.age * self.shake.sine(5.6));
        let spread = [-self.wide, self.wide, -0.45 * self.wide, 0.45 * self.wide];
        let mut heard = [0.0; 4];
        for ((heard, phase), detune) in heard.iter_mut().zip(&mut self.oscillators).zip(spread) {
            let hz = hz * (1.0 + detune);
            let saw = phase.saw(hz);
            let square = if phase.0 < 0.5 { 0.8 } else { -0.8 };
            *heard = saw + (square - saw) * self.square;
        }
        let cutoff = self.cutoff_hz * (1.0 + self.bite * self.open);
        self.open *= self.bite_fade;
        let sides = [
            heard[0] * 0.6 + heard[2] * 0.4 + heard[1] * 0.15,
            heard[1] * 0.6 + heard[3] * 0.4 + heard[0] * 0.15,
        ];
        let mut out = [0.0; 2];
        for ((out, side), filter) in out.iter_mut().zip(sides).zip(&mut self.filters) {
            let sung = filter.low(side * 0.6, cutoff, self.damp);
            *out = warm(sung * (1.0 + 4.0 * self.scream)) * level;
        }
        out
    }
}
