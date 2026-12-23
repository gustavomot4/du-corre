//! What it costs to be caught: the ticket, the points on the licence, the night
//! behind bars and the yard where the car waits.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::money::round_to_real;

/// With this many points the licence is suspended.
pub const LICENCE_LIMIT: u32 = 40;
/// From this many points on, a ticket costs this many times as much.
const RECORDS: [(u32, f64); 3] = [(30, 3.0), (20, 2.0), (10, 1.5)];
/// The course that gives a suspended licence back, clean.
const COURSE_CENTS: i64 = 40_000;

/// Levels of a pursuit: from the first, the cargo goes too; from the second, so
/// does the player.
const CARGO_FROM: u8 = 3;
const JAIL_FROM: u8 = 4;
const BAIL_CENTS: i64 = 20_000;
/// For every level past the first that ends in jail.
const BAIL_STEP_CENTS: i64 = 20_000;

/// The most of the player's money that goes at once.
const MOST_OUTSIDE: f64 = 0.5;
const MOST_IN_JAIL: f64 = 0.75;

const TOW_CENTS: i64 = 15_000;
const YARD_DAY_CENTS: i64 = 4_000;
/// After this the yard stops counting: no car is lost for good.
const YARD_DAYS: u32 = 10;

/// Being pulled over: how bad it got and what is on the ticket.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrest<'a> {
    /// Of the pursuit, from 1.
    pub level: u8,
    pub cents: i64,
    pub points: u32,
    /// The car being driven, and how many the player has.
    pub car: &'a str,
    pub cars: usize,
}

/// What came of it, for whoever tells the player.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sentence {
    /// How many times dearer the record made the ticket.
    pub factor: f64,
    pub fine_cents: i64,
    /// Zero while the licence stands.
    pub course_cents: i64,
    /// Zero outside jail.
    pub bail_cents: i64,
    /// What could be taken of all that.
    pub paid_cents: i64,
    pub points: u32,
    /// What the licence has now.
    pub licence: u32,
    pub cargo_seized: bool,
    /// Nights spent inside.
    pub nights: u32,
    pub impounded: bool,
}

impl Sentence {
    pub fn total_cents(&self) -> i64 {
        self.fine_cents + self.course_cents + self.bail_cents
    }
}

/// The player's file at the police, saved with the career.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Record {
    pub points: u32,
    /// Cars in the yard and the day each one got there.
    pub yard: BTreeMap<String, u32>,
}

impl Record {
    fn factor(&self) -> f64 {
        RECORDS
            .iter()
            .find(|(from, _)| self.points >= *from)
            .map_or(1.0, |(_, factor)| *factor)
    }

    /// Writes it all down. Taking the money and the time is up to the career.
    pub fn sentence(&mut self, arrest: &Arrest, balance_cents: i64, day: u32) -> Sentence {
        let factor = self.factor();
        let nights = u32::from((arrest.level + 1).saturating_sub(JAIL_FROM));
        let fine_cents = round_to_real(arrest.cents as f64 * factor);
        let bail_cents = match nights {
            0 => 0,
            n => BAIL_CENTS + BAIL_STEP_CENTS * i64::from(n - 1),
        };
        self.points += arrest.points;
        let suspended = self.points >= LICENCE_LIMIT;
        if suspended {
            self.points = 0;
        }
        // Nobody is left on foot: the only car goes home with its owner.
        let impounded = nights > 0 && arrest.cars > 1;
        if impounded {
            self.yard.insert(arrest.car.to_owned(), day);
        }
        let mut out = Sentence {
            factor,
            fine_cents,
            course_cents: if suspended { COURSE_CENTS } else { 0 },
            bail_cents,
            paid_cents: 0,
            points: arrest.points,
            licence: self.points,
            cargo_seized: arrest.level >= CARGO_FROM,
            nights,
            impounded,
        };
        let share = if nights > 0 {
            MOST_IN_JAIL
        } else {
            MOST_OUTSIDE
        };
        // Whole reais, to the player's side.
        let most = (balance_cents as f64 * share / 100.0).floor() as i64 * 100;
        out.paid_cents = out.total_cents().min(most).max(0);
        out
    }

    /// What the yard asks for a car today, or `None` if it is not there.
    pub fn yard_cents(&self, car: &str, day: u32) -> Option<i64> {
        let since = *self.yard.get(car)?;
        let days = day.saturating_sub(since).min(YARD_DAYS);
        Some(TOW_CENTS + YARD_DAY_CENTS * i64::from(days))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RICH: i64 = 100_000_000;

    fn caught(level: u8) -> Arrest<'static> {
        Arrest {
            level,
            cents: 10_000,
            points: 7,
            car: "hatch",
            cars: 1,
        }
    }

    #[test]
    fn the_same_ticket_gets_dearer_until_the_licence_is_gone() {
        let mut record = Record::default();
        let mut fines = Vec::new();
        let mut last = Sentence::default();
        while last.course_cents == 0 {
            last = record.sentence(&caught(1), RICH, 1);
            fines.push(last.fine_cents / 100);
        }
        // 0, 7, 14, 21, 28 and 35 points before each one.
        assert_eq!(fines, [100, 100, 150, 200, 200, 300]);
        assert_eq!((last.licence, record.points), (0, 0));
        // A clean start.
        assert_eq!(record.sentence(&caught(1), RICH, 1).fine_cents, 10_000);
    }

    #[test]
    fn worse_chases_end_worse() {
        let of = |level| Record::default().sentence(&caught(level), RICH, 1);
        let all: Vec<_> = (1..=5).map(of).collect();
        assert_eq!(
            all.iter().map(|s| s.nights).collect::<Vec<_>>(),
            [0, 0, 0, 1, 2]
        );
        assert_eq!(
            all.iter().map(|s| s.cargo_seized).collect::<Vec<_>>(),
            [false, false, true, true, true]
        );
        assert!(all.is_sorted_by_key(|s| s.paid_cents));
        assert!(all[4].bail_cents > all[3].bail_cents && all[2].bail_cents == 0);
    }

    #[test]
    fn something_is_always_left() {
        let mut record = Record::default();
        assert_eq!(record.sentence(&caught(1), 9_000, 1).paid_cents, 4_500);
        assert_eq!(record.sentence(&caught(1), 4_500, 1).paid_cents, 2_200);
        assert_eq!(record.sentence(&caught(5), 12_000, 1).paid_cents, 9_000);
        assert_eq!(record.sentence(&caught(5), 100, 1).paid_cents, 0);
    }

    #[test]
    fn only_a_spare_car_goes_to_the_yard() {
        let mut record = Record::default();
        assert!(!record.sentence(&caught(5), RICH, 3).impounded);
        assert_eq!(record.yard_cents("hatch", 3), None);
        let spare = |level| Arrest {
            cars: 2,
            ..caught(level)
        };
        assert!(!record.sentence(&spare(3), RICH, 3).impounded);
        assert!(record.sentence(&spare(4), RICH, 3).impounded);
        let bill = |day| record.yard_cents("hatch", day).unwrap_or_default();
        assert_eq!(bill(3), TOW_CENTS);
        assert_eq!(bill(5), TOW_CENTS + 2 * YARD_DAY_CENTS);
        assert_eq!(bill(400), bill(13));
    }
}
