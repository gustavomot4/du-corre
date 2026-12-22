//! The player's life: money, respect, what they own and what time it is.

use std::collections::BTreeSet;
use std::fmt;

use dc_tuning::{Paint, Part, Setup};
use dc_vehicle::Damage;
use serde::{Deserialize, Serialize};

use crate::chance::{draw, pick};
use crate::delivery::{Cargo, DeliveryOffer, Receipt, Trip};
use crate::dispatch::Course;
use crate::money::round_to_real;
use crate::race::{RaceOffer, Rival};
use crate::track_day::{Medal, TrackDay};

/// Goes up when the save file changes shape. Add the step that brings the
/// previous one along to `UPGRADES`.
const VERSION: u32 = 1;
/// `UPGRADES[n]` turns a file of version `n + 1` into `n + 2`.
const UPGRADES: &[fn(&mut toml::Table)] = &[];

const START_CENTS: i64 = 12_000;
const START_MIN: u32 = 13 * 60;
const DAY_MIN: u32 = 24 * 60;
/// Daylight, minutes since midnight.
const DAWN_MIN: u32 = 6 * 60;
const DUSK_MIN: u32 = 18 * 60 + 30;
/// When waiting for the other half of the day, it is this time.
const MORNING_MIN: u32 = 7 * 60;
const EVENING_MIN: u32 = 20 * 60;

/// How long things take, in game minutes.
const DELIVERY_MIN: u32 = 70;
const RACE_MIN: u32 = 60;
const TRACK_DAY_MIN: u32 = 180;

/// Customers pay 5 % more every five deliveries, up to half as much again.
const STANDING_EVERY: u32 = 5;
const STANDING_STEP: f64 = 0.05;
const STANDING_MOST: f64 = 0.5;

const PAINT_CENTS: i64 = 25_000;
const LOSS_RESPECT: u32 = 4;

/// A ticket never takes more than this share of what the player has.
const FINE_MOST: f64 = 0.5;
/// Getting away from the police is talked about, per level of the pursuit.
const ESCAPE_RESPECT: u32 = 4;
/// How often somebody calls the police on a race, from this race on.
const TOLD_ON: f32 = 0.4;
const TOLD_FROM: u32 = 2;

/// What the workshop charges to open the bonnet, and for a car in ruins.
const MECHANIC_CENTS: (f64, f64) = (3_000.0, 45_000.0);
const PANEL_BEATER_CENTS: (f64, f64) = (2_000.0, 40_000.0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CareerError(pub(crate) String);

impl fmt::Display for CareerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CareerError {}

/// The two jobs a workshop does on a crashed car.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repair {
    /// Engine, steering and suspension.
    Mechanical,
    /// Panels, lamps and glass.
    Bodywork,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Period {
    Day,
    Night,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Dry,
    Damp,
    Rain,
}

/// What came of trying to buy something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purchase {
    AlreadyYours,
    Bought,
    /// This much is missing, in cents.
    Short(i64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Career {
    version: u32,
    balance_cents: i64,
    /// What the street thinks of the player.
    respect: u32,
    /// Counts from 1.
    day: u32,
    /// Since midnight.
    clock_min: u32,
    #[serde(default)]
    deliveries: u32,
    /// Street races finished, won or lost.
    #[serde(default)]
    races: u32,
    #[serde(default)]
    best_lap_s: Option<f32>,
    /// Day of the last track day, which is once a day. 0 for never.
    #[serde(default)]
    last_track_day: u32,
    /// Ids of rivals beaten at least once.
    #[serde(default)]
    beaten: BTreeSet<String>,
    #[serde(default)]
    parts: BTreeSet<String>,
    #[serde(default)]
    paints: BTreeSet<String>,
}

/// The whole save file: the life and the car in it.
#[derive(Serialize, Deserialize)]
struct Save {
    #[serde(flatten)]
    career: Career,
    car: Setup,
}

impl Default for Career {
    fn default() -> Self {
        Self {
            version: VERSION,
            balance_cents: START_CENTS,
            respect: 0,
            day: 1,
            clock_min: START_MIN,
            deliveries: 0,
            races: 0,
            best_lap_s: None,
            last_track_day: 0,
            beaten: BTreeSet::new(),
            parts: BTreeSet::new(),
            paints: BTreeSet::from([Paint::ALL[0].id.to_owned()]),
        }
    }
}

impl Career {
    pub fn balance_cents(&self) -> i64 {
        self.balance_cents
    }

    pub fn respect(&self) -> u32 {
        self.respect
    }

    pub fn deliveries(&self) -> u32 {
        self.deliveries
    }

    pub fn best_lap_s(&self) -> Option<f32> {
        self.best_lap_s
    }

    pub fn day(&self) -> u32 {
        self.day
    }

    /// Minutes since midnight.
    pub fn clock_min(&self) -> u32 {
        self.clock_min
    }

    pub fn period(&self) -> Period {
        if (DAWN_MIN..DUSK_MIN).contains(&self.clock_min) {
            Period::Day
        } else {
            Period::Night
        }
    }

    /// The same for the whole day or the whole night. Garoa likes the night.
    pub fn weather(&self) -> Weather {
        let night = self.period() == Period::Night;
        // The small hours belong to the night that started the day before.
        let of_day = self.day - u32::from(self.clock_min < DAWN_MIN && self.day > 1);
        let luck = draw(&[1, u64::from(of_day), u64::from(night)]);
        let (rain, damp) = if night { (0.45, 0.70) } else { (0.22, 0.42) };
        if luck < rain {
            Weather::Rain
        } else if luck < damp {
            Weather::Damp
        } else {
            Weather::Dry
        }
    }

    /// Sleeps until it is night, or morning.
    pub fn wait(&mut self) {
        let until = match self.period() {
            Period::Day => EVENING_MIN,
            Period::Night => MORNING_MIN,
        };
        let minutes = (until + DAY_MIN - self.clock_min) % DAY_MIN;
        self.advance(minutes);
    }

    fn advance(&mut self, minutes: u32) {
        let total = self.clock_min + minutes;
        self.day += total / DAY_MIN;
        self.clock_min = total % DAY_MIN;
    }

    // --- Shop

    pub fn owns_part(&self, id: &str) -> bool {
        self.parts.contains(id)
    }

    /// Pays for a part once; after that it is the player's for good.
    pub fn buy_part(&mut self, part: &Part) -> Purchase {
        if self.owns_part(&part.id) {
            return Purchase::AlreadyYours;
        }
        let done = self.pay(i64::from(part.price) * 100);
        if done == Purchase::Bought {
            self.parts.insert(part.id.clone());
        }
        done
    }

    pub fn owns_paint(&self, id: &str) -> bool {
        self.paints.contains(id)
    }

    pub fn paint_cents() -> i64 {
        PAINT_CENTS
    }

    pub fn buy_paint(&mut self, id: &str) -> Purchase {
        if self.owns_paint(id) {
            return Purchase::AlreadyYours;
        }
        let done = self.pay(PAINT_CENTS);
        if done == Purchase::Bought {
            self.paints.insert(id.to_owned());
        }
        done
    }

    /// The price of a repair, in whole reais; zero if there is nothing to do.
    pub fn repair_cents(damage: &Damage, repair: Repair) -> i64 {
        let (harm, (least, most)) = match repair {
            Repair::Mechanical => (damage.mechanical(), MECHANIC_CENTS),
            Repair::Bodywork => (damage.bodywork(), PANEL_BEATER_CENTS),
        };
        if harm <= 0.0 {
            return 0;
        }
        round_to_real(least + (most - least) * f64::from(harm))
    }

    /// Pays for a repair. Doing it is up to who has the car.
    pub fn pay_repair(&mut self, damage: &Damage, repair: Repair) -> Purchase {
        self.pay(Self::repair_cents(damage, repair))
    }

    fn pay(&mut self, cents: i64) -> Purchase {
        if cents > self.balance_cents {
            return Purchase::Short(cents - self.balance_cents);
        }
        self.balance_cents -= cents;
        Purchase::Bought
    }

    // --- Deliveries

    /// How much more than a stranger the player is paid, from 1.
    pub fn standing(&self) -> f64 {
        let steps = f64::from(self.deliveries / STANDING_EVERY);
        1.0 + (steps * STANDING_STEP).min(STANDING_MOST)
    }

    /// Finds something to carry on each drive, never the same thing twice.
    pub fn deliveries_for(&self, trips: Vec<Trip>, cargos: &[Cargo]) -> Vec<DeliveryOffer> {
        let mut left: Vec<&Cargo> = cargos.iter().collect();
        let mut out = Vec::new();
        for (index, trip) in trips.into_iter().enumerate() {
            if left.is_empty() {
                break;
            }
            let chosen = pick(&[2, self.luck_key(), index as u64], left.len());
            let cargo = left.swap_remove(chosen).clone();
            out.push(DeliveryOffer::new(cargo, trip, self.standing()));
        }
        out
    }

    /// Changes whenever something was finished, and only then: whoever draws
    /// jobs from it gets the same ones until then.
    pub fn luck_key(&self) -> u64 {
        u64::from(self.day) << 32 | u64::from(self.clock_min)
    }

    pub fn finish_delivery(&mut self, receipt: Option<&Receipt>) {
        if let Some(receipt) = receipt {
            self.balance_cents += receipt.pay_cents + receipt.tip_cents;
            self.deliveries += 1;
        }
        self.advance(DELIVERY_MIN);
    }

    // --- Street races

    /// Who wants to race tonight: the next one to beat, then a rematch.
    pub fn rivals<'a>(&self, all: &'a [Rival]) -> Vec<&'a Rival> {
        let next = all.iter().find(|r| !self.has_beaten(r));
        let ready = next.filter(|r| r.respect <= self.respect);
        let old: Vec<&Rival> = all.iter().filter(|r| self.has_beaten(r)).collect();
        let again = (!old.is_empty()).then(|| old[pick(&[3, u64::from(self.day)], old.len())]);
        ready.into_iter().chain(again).collect()
    }

    /// The next rival, if the player still lacks the respect.
    pub fn out_of_reach<'a>(&self, all: &'a [Rival]) -> Option<&'a Rival> {
        all.iter()
            .find(|r| !self.has_beaten(r))
            .filter(|r| r.respect > self.respect)
    }

    pub fn has_beaten(&self, rival: &Rival) -> bool {
        self.beaten.contains(&rival.id)
    }

    pub fn race_with(&self, rival: &Rival, course: Course) -> RaceOffer {
        RaceOffer {
            rival: rival.clone(),
            course,
            again: self.has_beaten(rival),
        }
    }

    /// Puts the money down. The bet is gone if the race never ends.
    pub fn enter_race(&mut self, offer: &RaceOffer) -> Purchase {
        self.pay(offer.rival.stake_cents())
    }

    /// Respect won or lost.
    pub fn finish_race(&mut self, offer: &RaceOffer, won: bool) -> i32 {
        self.advance(RACE_MIN);
        self.races += 1;
        if !won {
            let lost = LOSS_RESPECT.min(self.respect);
            self.respect -= lost;
            return -(lost as i32);
        }
        self.balance_cents += 2 * offer.rival.stake_cents();
        let first = 20 + offer.rival.respect * 3 / 10;
        let gained = if offer.again { first / 3 } else { first };
        self.respect += gained;
        self.beaten.insert(offer.rival.id.clone());
        gained as i32
    }

    // --- Police

    /// Whether the race that just finished woke somebody up. The first one
    /// never does: there is enough to learn already.
    pub fn told_on(&self) -> bool {
        self.races >= TOLD_FROM && draw(&[4, self.luck_key()]) < TOLD_ON
    }

    /// Takes a ticket out of the balance, never more than half of it. Returns
    /// what was paid, in whole reais.
    pub fn pay_fine(&mut self, cents: i64) -> i64 {
        let most = (self.balance_cents as f64 * FINE_MOST / 100.0).floor() as i64 * 100;
        let paid = cents.min(most).max(0);
        self.balance_cents -= paid;
        paid
    }

    /// Respect for leaving the police behind.
    pub fn escape(&mut self, level: u8) -> u32 {
        let gained = ESCAPE_RESPECT * u32::from(level);
        self.respect += gained;
        gained
    }

    // --- Track days

    /// By daylight and once a day.
    pub fn track_is_open(&self) -> bool {
        self.period() == Period::Day && self.last_track_day != self.day
    }

    pub fn enter_track(&mut self) -> Purchase {
        let done = self.pay(TrackDay::ENTRY_CENTS);
        if done == Purchase::Bought {
            self.last_track_day = self.day;
        }
        done
    }

    /// `best_s` is the best lap, or `None` for leaving early.
    pub fn finish_track(&mut self, best_s: Option<f32>) -> Option<Medal> {
        self.advance(TRACK_DAY_MIN);
        let lap = best_s?;
        if self.best_lap_s.is_none_or(|b| lap < b) {
            self.best_lap_s = Some(lap);
        }
        let medal = Medal::of(lap)?;
        self.balance_cents += medal.prize_cents();
        self.respect += medal.respect();
        Some(medal)
    }

    // --- Save file

    pub fn to_toml(&self, car: &Setup) -> Result<String, CareerError> {
        let save = Save {
            career: self.clone(),
            car: car.clone(),
        };
        toml::to_string(&save).map_err(|e| CareerError(e.to_string()))
    }

    /// Reads a save of this version or of any older one. Fails on text that is
    /// not a save and on files of a newer game.
    pub fn from_toml(text: &str) -> Result<(Self, Setup), CareerError> {
        let wrong = |e: toml::de::Error| CareerError(e.to_string());
        let mut table: toml::Table = toml::from_str(text).map_err(wrong)?;
        upgrade(&mut table, UPGRADES)?;
        let Save { mut career, car } = table.try_into().map_err(wrong)?;
        // Whatever is on the car is the player's, even if the list lost it.
        career.parts.extend(car.parts.values().cloned());
        career.paints.insert(car.paint.clone());
        career.balance_cents = career.balance_cents.max(0);
        career.clock_min %= DAY_MIN;
        career.day = career.day.max(1);
        Ok((career, car))
    }
}

/// Brings an older table along, one version at a time.
fn upgrade(table: &mut toml::Table, steps: &[fn(&mut toml::Table)]) -> Result<(), CareerError> {
    let newest = steps.len() as i64 + 1;
    let version = table
        .get("version")
        .and_then(toml::Value::as_integer)
        .ok_or_else(|| CareerError("the save has no version".to_owned()))?;
    if !(1..=newest).contains(&version) {
        return Err(CareerError(format!(
            "saved by another version of the game ({version}, this one reads up to {newest})"
        )));
    }
    for step in &steps[version as usize - 1..] {
        step(table);
    }
    table.insert("version".to_owned(), toml::Value::Integer(newest));
    Ok(())
}

#[cfg(test)]
mod tests {
    use dc_vehicle::Hit;
    use dc_vehicle::frame::Vec3;

    use super::*;

    #[test]
    fn repairs_cost_what_was_broken() {
        let mut damage = Damage::default();
        assert_eq!(Career::repair_cents(&damage, Repair::Bodywork), 0);
        let mut bump = |speed_mps: f32| {
            damage.take(
                &Hit {
                    point: Vec3::new(0.0, 0.5, -2.05),
                    half: Vec3::ZERO,
                    push: Vec3::new(0.0, 0.0, 1.0),
                    speed_mps,
                    scrape_mps: 0.0,
                },
                false,
            );
            [Repair::Mechanical, Repair::Bodywork].map(|r| Career::repair_cents(&damage, r))
        };
        let knock = bump(3.0);
        let crash = bump(14.0);
        // A knock in the traffic costs less than a delivery pays.
        assert!(
            knock.iter().all(|c| (2_000..6_000).contains(c)),
            "{knock:?}"
        );
        assert!(
            crash[0] > knock[0] * 2 && crash[1] > knock[1] * 2,
            "{crash:?}"
        );
        assert!(crash.iter().all(|c| c % 100 == 0 && *c <= 45_000));

        let mut life = Career::default();
        assert_eq!(life.balance_cents(), START_CENTS);
        assert_eq!(
            life.pay_repair(&damage, Repair::Bodywork),
            life_after(crash[1])
        );
    }

    fn life_after(price: i64) -> Purchase {
        if price > START_CENTS {
            Purchase::Short(price - START_CENTS)
        } else {
            Purchase::Bought
        }
    }

    #[test]
    fn older_saves_are_upgraded_one_step_at_a_time() {
        let rename = |table: &mut toml::Table| {
            if let Some(value) = table.remove("money") {
                table.insert("balance_cents".to_owned(), value);
            }
        };
        let fill = |table: &mut toml::Table| {
            table.insert("respect".to_owned(), toml::Value::Integer(3));
        };
        let steps: &[fn(&mut toml::Table)] = &[rename, fill];
        let mut old = toml::toml! { version = 1
        money = 500 };
        assert!(upgrade(&mut old, steps).is_ok());
        assert_eq!(
            old,
            toml::toml! { version = 3
            balance_cents = 500
            respect = 3 }
        );
        let mut newer = toml::toml! { version = 4 };
        assert!(upgrade(&mut newer, steps).is_err());
        // Every version so far has its step.
        assert_eq!(UPGRADES.len() as u32 + 1, VERSION);
    }

    #[test]
    fn a_ticket_never_takes_more_than_half() {
        let mut life = Career::default();
        assert_eq!(life.pay_fine(3_000), 3_000);
        assert_eq!(life.balance_cents(), 9_000);
        assert_eq!(life.pay_fine(50_000), 4_500);
        assert_eq!(life.balance_cents(), 4_500);
        // Half is 22,50: whole reais, to the player's side.
        assert_eq!(life.pay_fine(50_000), 2_200);
        life.balance_cents = 100;
        assert_eq!(life.pay_fine(50_000), 0);
        assert_eq!(life.escape(3), 12);
        assert_eq!(life.respect(), 12);
    }

    #[test]
    fn some_races_wake_somebody_up_but_not_the_first() {
        let mut life = Career::default();
        let mut told = 0;
        for day in 1..=400 {
            life.day = day;
            assert!(!life.told_on());
        }
        life.races = 2;
        for day in 1..=400 {
            life.day = day;
            told += u32::from(life.told_on());
        }
        assert!((120..200).contains(&told), "{told}");
    }
}
