//! What the gas goes through between the valves and the street: pipes, a
//! resonator and a muffler, as a chain of digital waveguides. The approach (delay
//! lines both ways, scattering where the section changes) is the one of Baldan et
//! al., "Physically informed car engine sound synthesis" (IEEE SIVE 2015).

use crate::RATE;
use crate::dsp::OnePole;

/// One stretch of pipe: a wave going out and one coming back.
struct Duct {
    out: Vec<f32>,
    back: Vec<f32>,
    head: usize,
    loss: [OnePole; 2],
    keep: f32,
}

impl Duct {
    /// `loss_hz` and `keep` are what one trip through it leaves of the wave.
    fn new(trip_s: f32, loss_hz: f32, keep: f32) -> Self {
        let len = ((trip_s * RATE).round() as usize).max(1);
        Self {
            out: vec![0.0; len],
            back: vec![0.0; len],
            head: 0,
            loss: [OnePole::new(loss_hz), OnePole::new(loss_hz)],
            keep,
        }
    }

    /// The waves arriving at the far end and at the near one.
    fn arrivals(&mut self) -> (f32, f32) {
        let [out, back] = &mut self.loss;
        (
            self.keep * out.run(self.out[self.head]),
            self.keep * back.run(self.back[self.head]),
        )
    }

    /// The waves setting off from the near end and from the far one.
    fn send(&mut self, out: f32, back: f32) {
        self.out[self.head] = out;
        self.back[self.head] = back;
        self.head = (self.head + 1) % self.out.len();
    }
}

/// How the system is built.
pub struct Plumbing {
    /// Length of everything over a usual car's.
    pub size: f32,
    /// 0 is a quiet stock muffler, 1 a pipe with next to nothing in it.
    pub open: f32,
}

pub struct Exhaust {
    ducts: [Duct; 5],
    /// How much of a wave each change of section sends back.
    steps: [f32; 4],
    valves: OnePole,
    mouth: OnePole,
}

/// Mean speed of sound in the hot gas along each stretch, m/s.
const SOUND_MPS: [f32; 5] = [500.0, 470.0, 440.0, 410.0, 400.0];
/// Downpipe, resonator, middle pipe, muffler and tailpipe, m.
const LENGTHS_M: [f32; 5] = [1.35, 0.32, 1.25, 0.46, 0.42];
/// Share of the wave that valves and manifold send back.
const VALVES: f32 = 0.34;
/// An open end sends the low part back upside down.
const MOUTH: f32 = 0.52;

impl Exhaust {
    pub fn new(build: &Plumbing) -> Self {
        let open = build.open;
        let mix = |stock: f32, loud: f32| stock + (loud - stock) * open;
        let sections = [1.0, mix(1.9, 1.3), 1.0, mix(3.6, 1.6), 1.0];
        let losses = [
            5_200.0,
            mix(2_600.0, 5_500.0),
            4_800.0,
            mix(1_150.0, 5_000.0),
            7_000.0,
        ];
        let keeps = [0.93, mix(0.85, 0.94), 0.94, mix(0.72, 0.92), 0.98];
        let duct = |index: usize| {
            let trip_s = build.size * LENGTHS_M[index] / SOUND_MPS[index];
            Duct::new(trip_s, losses[index], keeps[index])
        };
        Self {
            ducts: [duct(0), duct(1), duct(2), duct(3), duct(4)],
            steps: [0, 1, 2, 3].map(|index| {
                let (near, far) = (sections[index], sections[index + 1]);
                (near - far) / (near + far)
            }),
            valves: OnePole::new(1_800.0),
            mouth: OnePole::new(2_600.0),
        }
    }

    /// One sample: `gas` comes in at the valves, `blast` is what burns in the
    /// pipe before the muffler. Returns what leaves the tailpipe.
    pub fn run(&mut self, gas: f32, blast: f32) -> f32 {
        let [a, b, c, d, e] = &mut self.ducts;
        let waves = [
            a.arrivals(),
            b.arrivals(),
            c.arrivals(),
            d.arrivals(),
            e.arrivals(),
        ];
        let mut out = [0.0; 5];
        let mut back = [0.0; 5];
        out[0] = gas + VALVES * self.valves.run(waves[0].1);
        for (index, step) in self.steps.iter().enumerate() {
            let (here, there) = (waves[index].0, waves[index + 1].1);
            back[index] = step * here + (1.0 - step) * there;
            out[index + 1] = (1.0 + step) * here - step * there;
        }
        out[2] += blast;
        let mouth = waves[4].0;
        let returned = -MOUTH * self.mouth.run(mouth);
        back[4] = returned;
        for (duct, (out, back)) in self.ducts.iter_mut().zip(out.into_iter().zip(back)) {
            duct.send(out, back);
        }
        mouth + returned
    }
}
