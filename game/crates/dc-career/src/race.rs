//! Street races: who takes the bet and who got to the end first.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::career::CareerError;
use crate::dispatch::Course;

const SHEET: &str = include_str!("../../../data/career/rivals.toml");
const STREET: &str = include_str!("../../../data/career/racers.toml");

/// What beating a street racer is worth goes up this much with each level, as if so
/// much respect had been needed.
const LEVEL_RESPECT: u32 = 40;

/// From "ready" to "go", s.
pub(crate) const COUNTDOWN_S: f32 = 3.0;
/// The finish counts from this far before the end of the way, m.
const LINE_M: f32 = 6.0;
/// Further from the way than this, m, is another street.
const LOST_M: f32 = 32.0;
/// Time to come back to the way before losing, s.
const LOST_S: f32 = 8.0;
/// A driver this far behind, s of head start, has lost.
const TOO_LATE_S: f32 = 25.0;

/// A line of `game/data/career/rivals.toml`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rival {
    pub id: String,
    pub name: String,
    /// Respect the player needs before this one accepts a race.
    pub respect: u32,
    /// The bet, whole reais. The winner takes both.
    pub stake: u32,
    /// Share of the autopilot's usual pace.
    pub pace: f32,
    /// Id of a `dc_tuning::CarModel`.
    pub car: String,
    /// Id of a `dc_tuning::Paint`.
    pub paint: String,
    /// Ids of parts, as in the catalogue.
    pub parts: Vec<String>,
    /// Other colours, by the key of a `dc_tuning::Tint`.
    #[serde(default)]
    pub tints: BTreeMap<String, String>,
    pub talk: String,
    pub lost: String,
    /// The one everybody else answers to.
    #[serde(default)]
    pub boss: bool,
}

/// A line of `game/data/career/racers.toml`: who drives around the city and takes a
/// race right there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StreetRacer {
    pub id: String,
    pub name: String,
    /// How much car it is, 1..=5.
    pub level: u32,
    /// The bet, whole reais.
    pub stake: u32,
    pub pace: f32,
    /// What the style of the car is called.
    pub look: String,
    pub car: String,
    pub paint: String,
    pub parts: Vec<String>,
    #[serde(default)]
    pub tints: BTreeMap<String, String>,
    pub talk: String,
    pub lost: String,
}

impl StreetRacer {
    pub const LEVELS: u32 = 5;
    /// The most rating of the garage (`dc_tuning::Figures::rating`) of each level but
    /// the last.
    const MOST_RATING: [u32; 4] = [270, 420, 560, 700];

    pub fn shipped() -> Result<Vec<Self>, CareerError> {
        #[derive(Deserialize)]
        struct Sheet {
            racer: Vec<StreetRacer>,
        }
        let sheet: Sheet =
            toml::from_str(STREET).map_err(|e| CareerError(format!("racers.toml: {e}")))?;
        Ok(sheet.racer)
    }

    /// The level of a car with this rating.
    pub fn level_of(rating: u32) -> u32 {
        1 + Self::MOST_RATING.iter().filter(|m| rating > **m).count() as u32
    }

    /// The same as somebody to bet against. They ask for no respect: it only says how
    /// much there is to win. For nothing but the fun without a `bet`.
    pub fn as_rival(&self, bet: bool) -> Rival {
        Rival {
            id: self.id.clone(),
            name: self.name.clone(),
            respect: (self.level - 1) * LEVEL_RESPECT,
            stake: if bet { self.stake } else { 0 },
            pace: self.pace,
            car: self.car.clone(),
            paint: self.paint.clone(),
            parts: self.parts.clone(),
            tints: self.tints.clone(),
            talk: self.talk.clone(),
            lost: self.lost.clone(),
            boss: false,
        }
    }
}

impl Rival {
    pub fn shipped() -> Result<Vec<Self>, CareerError> {
        #[derive(Deserialize)]
        struct Sheet {
            rival: Vec<Rival>,
        }
        let sheet: Sheet =
            toml::from_str(SHEET).map_err(|e| CareerError(format!("rivals.toml: {e}")))?;
        Ok(sheet.rival)
    }

    pub fn stake_cents(&self) -> i64 {
        i64::from(self.stake) * 100
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RaceOffer {
    pub rival: Rival,
    pub course: Course,
    /// Whether the player beat this one before.
    pub again: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RaceEvent {
    /// Another whole second of the countdown: 3, 2, 1.
    Count(u8),
    Go,
    Won,
    Lost,
    /// Left the way for too long.
    Strayed,
}

/// Where each car is along the way, m.
#[derive(Debug, Clone, PartialEq)]
pub struct RaceRun {
    length_m: f32,
    clock_s: f32,
    counted: u8,
    lost_s: f32,
    rival_done_s: Option<f32>,
}

impl RaceRun {
    pub fn new(length_m: f32) -> Self {
        Self {
            length_m,
            clock_s: -COUNTDOWN_S,
            counted: 0,
            lost_s: 0.0,
            rival_done_s: None,
        }
    }

    pub fn is_running(&self) -> bool {
        self.clock_s >= 0.0
    }

    /// Race time, s; negative while counting down.
    pub fn clock_s(&self) -> f32 {
        self.clock_s
    }

    /// Time left to come back to the way, s, while off it.
    pub fn stray_left_s(&self) -> Option<f32> {
        (self.lost_s > 0.0).then_some((LOST_S - self.lost_s).max(0.0))
    }

    /// `off_m` is how far the player is from the way.
    pub fn update(
        &mut self,
        player_m: f32,
        off_m: f32,
        rival_m: f32,
        dt_s: f32,
    ) -> Option<RaceEvent> {
        let was_running = self.is_running();
        self.clock_s += dt_s;
        if !self.is_running() {
            let left = (-self.clock_s).ceil() as u8;
            if left != self.counted {
                self.counted = left;
                return Some(RaceEvent::Count(left));
            }
            return None;
        }
        if !was_running {
            return Some(RaceEvent::Go);
        }
        let line = self.length_m - LINE_M;
        // A tie goes to the player.
        if player_m >= line && off_m <= LOST_M {
            return Some(if self.rival_done_s.is_some() {
                RaceEvent::Lost
            } else {
                RaceEvent::Won
            });
        }
        if rival_m >= line {
            let since = self.clock_s - *self.rival_done_s.get_or_insert(self.clock_s);
            if since > TOO_LATE_S {
                return Some(RaceEvent::Lost);
            }
        }
        if off_m > LOST_M {
            self.lost_s += dt_s;
            if self.lost_s >= LOST_S {
                return Some(RaceEvent::Strayed);
            }
        } else {
            self.lost_s = 0.0;
        }
        None
    }

    /// Whether the rival is already home.
    pub fn is_lost(&self) -> bool {
        self.rival_done_s.is_some()
    }
}
