//! The day of the week and the hour, as the streets see them: who is at work, who is
//! out and who sleeps.

/// Monday first, like the calendar of the career.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Weekday {
    #[default]
    Monday = 0,
    Tuesday = 1,
    Wednesday = 2,
    Thursday = 3,
    Friday = 4,
    Saturday = 5,
    Sunday = 6,
}

impl Weekday {
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// The one `days` after a Monday.
    pub fn after(days: u32) -> Self {
        Self::ALL[days as usize % Self::ALL.len()]
    }

    pub fn is_rest(self) -> bool {
        matches!(self, Self::Saturday | Self::Sunday)
    }

    fn before(self) -> Self {
        Self::after(self as u32 + 6)
    }
}

/// Until when one is still out from the evening before, h.
const LAST_CALL_H: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Moment {
    pub day: Weekday,
    /// 0..24.
    pub hour: f32,
    /// Whether the lamps are on.
    pub night: bool,
}

impl Moment {
    pub fn new(day: Weekday, hour: f32, night: bool) -> Self {
        let hour = hour.rem_euclid(24.0);
        Self { day, hour, night }
    }

    /// The day this hour belongs to for who has not slept yet.
    pub fn evening_of(&self) -> Weekday {
        match self.hour < LAST_CALL_H {
            true => self.day.before(),
            false => self.day,
        }
    }

    /// Saturday and Sunday in the light: kites, washed cars, football.
    pub fn is_day_off(&self) -> bool {
        self.day.is_rest() && !self.night && (9.0..18.5).contains(&self.hour)
    }

    /// When the corner bars and the liquor stores are full: from Friday evening, and
    /// from after lunch on Saturday and Sunday. Sunday ends early.
    pub fn is_party(&self) -> bool {
        let late = self.hour < LAST_CALL_H;
        match self.evening_of() {
            Weekday::Friday => late || self.hour >= 18.0,
            Weekday::Saturday => late || self.hour >= 13.0,
            Weekday::Sunday => (12.0..23.0).contains(&self.hour),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_party_goes_from_friday_evening_to_sunday_night() {
        let party = |day, hour| Moment::new(day, hour, hour > 18.5 || hour < 6.0).is_party();
        assert!(!party(Weekday::Thursday, 21.0) && !party(Weekday::Friday, 2.0));
        assert!(party(Weekday::Friday, 21.0) && party(Weekday::Saturday, 2.0));
        assert!(!party(Weekday::Saturday, 9.0) && party(Weekday::Sunday, 2.0));
        assert!(party(Weekday::Sunday, 15.0) && !party(Weekday::Monday, 1.0));
    }

    #[test]
    fn a_day_off_is_in_the_light_of_a_weekend() {
        let off = |day, hour, night| Moment::new(day, hour, night).is_day_off();
        assert!(off(Weekday::Saturday, 14.0, false) && !off(Weekday::Friday, 14.0, false));
        assert!(!off(Weekday::Sunday, 20.0, true));
        assert_eq!(Weekday::after(13), Weekday::Sunday);
    }
}
