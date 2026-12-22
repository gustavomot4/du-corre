//! Carrying something from one street to another: what is offered, how it goes
//! on the way and what it pays.

use dc_world::Stop;
use serde::Deserialize;

use crate::career::CareerError;
use crate::money::round_to_real;

const SHEET: &str = include_str!("../../../data/career/deliveries.toml");

/// Close enough to load or unload, m, and slow enough to open the door.
const REACH_M: f32 = 9.0;
const STOPPED_MPS: f32 = 0.8;
/// Loading, unloading and shaking hands take this long, s.
const HANDLING_S: f32 = 1.1;

const FLAT_PAY: f64 = 1_600.0;
const PAY_PER_KM: f64 = 3_000.0;
/// The best tip, as a share of the pay.
const BEST_TIP: f64 = 0.5;
/// Late, the pay shrinks down to this share of it.
const LATE_FLOOR: f32 = 0.4;
/// Cargo worse than this is refused.
const WORTHLESS: f32 = 0.2;

/// Push that starts to hurt fragile cargo, g, and how fast it does.
const PUSH_FROM_G: f32 = 0.42;
const PUSH_HARM: f32 = 0.34;
/// Kerbs and potholes, m/s².
const SHAKE_FROM: f32 = 9.0;
const SHAKE_HARM: f32 = 0.010;
/// Falling hard on the wheels hurts any cargo, m/s².
const HIT_FROM: f32 = 45.0;
const HIT_HARM: f32 = 0.0022;
const HIT_GAP_S: f32 = 0.5;
/// And so does a crash, for each m/s it takes from the car.
const CRASH_HARM: f32 = 0.085;
/// What cargo that nobody would call fragile feels of both.
const STURDY: f32 = 0.3;
const G: f32 = 9.81;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CargoKind {
    Plain,
    Hot,
    Fragile,
    Heavy,
}

impl CargoKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Hot => "hot",
            Self::Fragile => "fragile",
            Self::Heavy => "heavy",
        }
    }

    /// What it pays compared with a plain job.
    fn worth(self) -> f64 {
        match self {
            Self::Plain => 1.0,
            Self::Hot => 1.15,
            Self::Fragile => 1.35,
            Self::Heavy => 1.3,
        }
    }

    /// Average speed the deadline asks for, m/s, and the slack on top, s.
    fn pace(self) -> (f32, f32) {
        match self {
            Self::Plain => (9.0, 35.0),
            Self::Hot => (12.0, 20.0),
            Self::Fragile => (8.0, 40.0),
            Self::Heavy => (8.0, 40.0),
        }
    }

    fn fragility(self) -> f32 {
        match self {
            Self::Plain | Self::Heavy => 0.0,
            Self::Hot => 0.25,
            Self::Fragile => 1.0,
        }
    }
}

/// A line of `game/data/career/deliveries.toml`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cargo {
    #[serde(rename = "cargo")]
    pub name: String,
    pub from: String,
    pub kind: CargoKind,
    #[serde(default)]
    pub kg: f32,
    pub about: String,
}

impl Cargo {
    pub fn shipped() -> Result<Vec<Self>, CareerError> {
        #[derive(Deserialize)]
        struct Sheet {
            delivery: Vec<Cargo>,
        }
        let sheet: Sheet =
            toml::from_str(SHEET).map_err(|e| CareerError(format!("deliveries.toml: {e}")))?;
        Ok(sheet.delivery)
    }
}

/// A drive the map offers: from a pickup to a drop.
#[derive(Debug, Clone, PartialEq)]
pub struct Trip {
    pub pickup: Stop,
    pub drop: Stop,
    pub length_m: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeliveryOffer {
    pub cargo: Cargo,
    pub trip: Trip,
    pub pay_cents: i64,
    /// Tip for arriving early with everything whole.
    pub tip_cents: i64,
    pub deadline_s: f32,
}

impl DeliveryOffer {
    /// `standing` raises the pay as customers get to know the driver, from 1.
    pub fn new(cargo: Cargo, trip: Trip, standing: f64) -> Self {
        let km = f64::from(trip.length_m) / 1_000.0;
        let pay = (FLAT_PAY + PAY_PER_KM * km) * cargo.kind.worth() * standing;
        let (pace, slack) = cargo.kind.pace();
        Self {
            deadline_s: trip.length_m / pace + slack,
            pay_cents: round_to_real(pay),
            tip_cents: round_to_real(pay * BEST_TIP),
            cargo,
            trip,
        }
    }
}

/// What the run needs to know about the car, each step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CarState {
    pub at: [f32; 3],
    pub speed_mps: f32,
    /// Smoothed horizontal acceleration, m/s².
    pub push_mps2: f32,
    /// How rough the ride is right now, m/s² (`DcCar.jolt`).
    pub shake_mps2: f32,
    /// Speed crashes took from the car since it was made, m/s
    /// (`DcCar.crashed_mps`).
    pub crashed_mps: f32,
}

impl CarState {
    /// Standing by a stop, with the engine running or not.
    pub fn stands_at(&self, stop: &Stop) -> bool {
        let away = (self.at[0] - stop.at[0]).hypot(self.at[2] - stop.at[2]);
        away <= REACH_M && self.speed_mps.abs() <= STOPPED_MPS
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeliveryEvent {
    /// The cargo is in and the clock is running.
    Loaded,
    Delivered(Receipt),
    /// Nothing left worth delivering.
    Ruined,
    /// Too late: the customer gave up.
    GaveUp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Receipt {
    pub pay_cents: i64,
    pub tip_cents: i64,
    pub late: bool,
}

/// One delivery under way.
#[derive(Debug, Clone, PartialEq)]
pub struct DeliveryRun {
    pub offer: DeliveryOffer,
    loaded: bool,
    /// Negative once late.
    left_s: f32,
    condition: f32,
    handling_s: f32,
    since_hit_s: f32,
    /// The crashes already taken from the cargo.
    crashed_mps: f32,
}

impl DeliveryRun {
    pub fn new(offer: DeliveryOffer) -> Self {
        Self {
            left_s: offer.deadline_s,
            offer,
            loaded: false,
            condition: 1.0,
            handling_s: 0.0,
            since_hit_s: HIT_GAP_S,
            crashed_mps: 0.0,
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// Where to go now.
    pub fn target(&self) -> &Stop {
        if self.loaded {
            &self.offer.trip.drop
        } else {
            &self.offer.trip.pickup
        }
    }

    pub fn left_s(&self) -> f32 {
        self.left_s
    }

    /// State of the cargo, 1 whole to 0 ruined.
    pub fn condition(&self) -> f32 {
        self.condition
    }

    /// Whether this cargo cares about how the car is driven.
    pub fn is_delicate(&self) -> bool {
        self.offer.cargo.kind.fragility() > 0.5
    }

    /// Share of the loading or unloading done, 0..1.
    pub fn handling(&self) -> f32 {
        (self.handling_s / HANDLING_S).clamp(0.0, 1.0)
    }

    pub fn update(&mut self, car: &CarState, dt_s: f32) -> Option<DeliveryEvent> {
        if self.loaded {
            self.left_s -= dt_s;
            self.wear(car, dt_s);
            if self.condition <= 0.0 {
                return Some(DeliveryEvent::Ruined);
            }
            if self.left_s < -self.offer.deadline_s {
                return Some(DeliveryEvent::GaveUp);
            }
        }
        if !car.stands_at(self.target()) {
            self.handling_s = 0.0;
            return None;
        }
        self.handling_s += dt_s;
        if self.handling_s < HANDLING_S {
            return None;
        }
        self.handling_s = 0.0;
        if !self.loaded {
            self.crashed_mps = car.crashed_mps;
            self.loaded = true;
            return Some(DeliveryEvent::Loaded);
        }
        if self.condition < WORTHLESS {
            return Some(DeliveryEvent::Ruined);
        }
        Some(DeliveryEvent::Delivered(self.receipt()))
    }

    fn wear(&mut self, car: &CarState, dt_s: f32) {
        self.since_hit_s += dt_s;
        let fragility = self.offer.cargo.kind.fragility();
        let push = (car.push_mps2 / G - PUSH_FROM_G).max(0.0) * PUSH_HARM;
        let shake = (car.shake_mps2 - SHAKE_FROM).clamp(0.0, 40.0) * SHAKE_HARM;
        self.condition -= (push + shake) * fragility * dt_s;
        let feels = STURDY + (1.0 - STURDY) * fragility;
        // Repaired cars start counting again.
        let crash = (car.crashed_mps - self.crashed_mps).max(0.0);
        self.crashed_mps = car.crashed_mps;
        if crash > 0.0 {
            self.since_hit_s = 0.0;
            self.condition -= crash * CRASH_HARM * feels;
        } else if car.shake_mps2 > HIT_FROM && self.since_hit_s >= HIT_GAP_S {
            self.since_hit_s = 0.0;
            let hit = ((car.shake_mps2 - HIT_FROM) * HIT_HARM).min(0.6);
            self.condition -= hit * feels;
        }
        self.condition = self.condition.max(0.0);
    }

    fn receipt(&self) -> Receipt {
        let deadline = self.offer.deadline_s;
        let late = self.left_s < 0.0;
        let on_time = if late {
            (1.0 + self.left_s / deadline).max(LATE_FLOOR)
        } else {
            1.0
        };
        // Damage is only taken from the pay when it shows.
        let whole = (0.4 + 0.75 * self.condition).min(1.0);
        let pay = self.offer.pay_cents as f64 * f64::from(on_time * whole);
        let early = (self.left_s / (0.3 * deadline)).clamp(0.0, 1.0);
        let tip = if late {
            0.0
        } else {
            (0.4 + 0.6 * early) * self.condition.powi(3)
        };
        Receipt {
            pay_cents: round_to_real(pay),
            tip_cents: round_to_real(self.offer.tip_cents as f64 * f64::from(tip)),
            late,
        }
    }
}
