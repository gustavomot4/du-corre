//! Track days: pay to get in, set a time, get paid by the medal.

/// Timed laps of a track day.
const LAPS: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Medal {
    Bronze,
    Silver,
    Gold,
}

impl Medal {
    pub const ALL: [Self; 3] = [Self::Gold, Self::Silver, Self::Bronze];

    pub fn key(self) -> &'static str {
        match self {
            Self::Bronze => "bronze",
            Self::Silver => "silver",
            Self::Gold => "gold",
        }
    }

    /// Lap time that earns it, s. The factory car at the autopilot's calm pace
    /// does the circuit in 73.8 s.
    pub fn time_s(self) -> f32 {
        match self {
            Self::Bronze => 74.0,
            Self::Silver => 67.0,
            Self::Gold => 61.0,
        }
    }

    pub fn prize_cents(self) -> i64 {
        match self {
            Self::Bronze => 22_000,
            Self::Silver => 45_000,
            Self::Gold => 90_000,
        }
    }

    pub fn respect(self) -> u32 {
        match self {
            Self::Bronze => 6,
            Self::Silver => 14,
            Self::Gold => 30,
        }
    }

    pub fn of(lap_s: f32) -> Option<Self> {
        Self::ALL.into_iter().find(|m| lap_s <= m.time_s())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrackEvent {
    /// Crossed the line for the first time: the clock starts.
    Started,
    Lap {
        time_s: f32,
        best: bool,
    },
    /// The last lap, with the best time of the day.
    Over {
        best_s: f32,
    },
}

/// Times laps from the distance along the circuit's centre line.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackDay {
    length_m: f32,
    last_m: Option<f32>,
    /// Distance driven forwards since the last crossing, to tell a lap from
    /// going back and forth over the line.
    driven_m: f32,
    lap_s: f32,
    laps: Vec<f32>,
    running: bool,
}

impl TrackDay {
    /// What it costs to get in.
    pub const ENTRY_CENTS: i64 = 9_000;

    pub fn new(length_m: f32) -> Self {
        Self {
            length_m,
            last_m: None,
            driven_m: 0.0,
            lap_s: 0.0,
            laps: Vec::new(),
            running: false,
        }
    }

    /// Lap under way, from 1; 0 before the first crossing.
    pub fn lap(&self) -> u32 {
        if self.running {
            self.laps.len() as u32 + 1
        } else {
            0
        }
    }

    pub fn laps() -> u32 {
        LAPS
    }

    pub fn lap_s(&self) -> f32 {
        self.lap_s
    }

    pub fn best_s(&self) -> Option<f32> {
        self.laps.iter().copied().min_by(f32::total_cmp)
    }

    /// `at_m` is where the car is along the centre line, from the start line.
    pub fn update(&mut self, at_m: f32, dt_s: f32) -> Option<TrackEvent> {
        self.lap_s += dt_s;
        let last = self.last_m.replace(at_m)?;
        let half = 0.5 * self.length_m;
        let step = (at_m - last + half).rem_euclid(self.length_m) - half;
        self.driven_m += step;
        // Forwards over the line: the distance starts again from zero.
        let crossed = step > 0.0 && at_m < last;
        if !crossed {
            return None;
        }
        // The part of this step after the line belongs to the next lap.
        let after_s = dt_s * (at_m / step).clamp(0.0, 1.0);
        let lap_s = self.lap_s - after_s;
        if !self.running {
            self.running = true;
            self.restart(after_s, at_m);
            return Some(TrackEvent::Started);
        }
        if self.driven_m < 0.9 * self.length_m {
            return None;
        }
        let best = self.best_s().is_none_or(|b| lap_s < b);
        self.laps.push(lap_s);
        self.restart(after_s, at_m);
        if self.laps.len() as u32 >= LAPS {
            self.running = false;
            let best_s = self.best_s().unwrap_or(lap_s);
            return Some(TrackEvent::Over { best_s });
        }
        Some(TrackEvent::Lap {
            time_s: lap_s,
            best,
        })
    }

    fn restart(&mut self, lap_s: f32, driven_m: f32) {
        self.lap_s = lap_s;
        self.driven_m = driven_m;
    }
}
