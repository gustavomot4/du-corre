//! What the police can hold against the player, and what it costs.

/// Each kind is charged at most this many times in one pursuit.
pub const MOST_TIMES: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Offence {
    Speeding,
    RedLight,
    WrongWay,
    /// Sliding about: handbrake turns and doughnuts.
    Reckless,
    Crash,
    Racing,
    /// Not pulling over.
    Fleeing,
    /// Running into the police.
    Ramming,
}

impl Offence {
    pub const ALL: [Self; 8] = [
        Self::Speeding,
        Self::RedLight,
        Self::WrongWay,
        Self::Reckless,
        Self::Crash,
        Self::Racing,
        Self::Fleeing,
        Self::Ramming,
    ];

    /// For the scene to look up its own words.
    pub fn key(self) -> &'static str {
        match self {
            Self::Speeding => "speeding",
            Self::RedLight => "red_light",
            Self::WrongWay => "wrong_way",
            Self::Reckless => "reckless",
            Self::Crash => "crash",
            Self::Racing => "racing",
            Self::Fleeing => "fleeing",
            Self::Ramming => "ramming",
        }
    }

    pub fn fine_cents(self) -> i64 {
        match self {
            Self::Speeding => 3_500,
            Self::RedLight | Self::Crash => 2_500,
            Self::WrongWay | Self::Reckless => 3_000,
            Self::Racing => 9_000,
            Self::Fleeing => 4_000,
            Self::Ramming => 5_000,
        }
    }

    /// On the player's licence.
    pub fn points(self) -> u32 {
        match self {
            Self::Speeding | Self::Crash | Self::Fleeing => 3,
            Self::RedLight | Self::WrongWay | Self::Reckless => 4,
            Self::Ramming => 5,
            Self::Racing => 7,
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

/// How many times each thing was done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally([u32; Offence::ALL.len()]);

impl Tally {
    /// Writes it down, unless it already is there often enough.
    pub fn add(&mut self, offence: Offence) -> bool {
        let count = &mut self.0[offence.index()];
        let counts = *count < MOST_TIMES;
        *count += u32::from(counts);
        counts
    }

    pub fn count(&self, offence: Offence) -> u32 {
        self.0[offence.index()]
    }

    /// The ticket, dearest line first: `(offence, times, cents)`.
    pub fn lines(&self) -> Vec<(Offence, u32, i64)> {
        let mut lines: Vec<_> = Offence::ALL
            .into_iter()
            .map(|o| (o, self.count(o), o.fine_cents() * i64::from(self.count(o))))
            .filter(|(_, times, _)| *times > 0)
            .collect();
        lines.sort_by_key(|(_, _, cents)| -cents);
        lines
    }

    /// Each kind counts once: the same evening is the same madness.
    pub fn points(&self) -> u32 {
        self.lines().iter().map(|(o, _, _)| o.points()).sum()
    }

    pub fn total_cents(&self) -> i64 {
        self.lines().iter().map(|(_, _, cents)| cents).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ticket_adds_up_and_stops_counting() {
        let mut tally = Tally::default();
        assert_eq!(tally.total_cents(), 0);
        for times in 0..10 {
            assert_eq!(tally.add(Offence::Speeding), times < MOST_TIMES);
        }
        tally.add(Offence::Racing);
        let lines = tally.lines();
        assert_eq!(lines[0].0, Offence::Speeding);
        assert_eq!(lines[0].1, MOST_TIMES);
        assert_eq!(tally.total_cents(), 3 * 3_500 + 9_000);
        assert_eq!(tally.points(), 3 + 7);
    }
}
