//! A race of laps between the people at one computer, and rivals if they want some: who
//! is ahead, who left out a piece of the track and who got home. Nobody bets anything, so it knows nothing
//! about money.

use crate::race::COUNTDOWN_S;

/// The track is checked at this many places, the start line being the first. Each
/// counts only after the one before, so a short cut over the grass wins nothing.
const MIN_GATES: u32 = 12;
/// On long city laps a recovery should not send a driver several blocks back.
/// In Itaquera this also puts the checks either side of the wide stadium hairpin.
const MAX_GAP_M: f32 = 150.0;
/// A gate reaches this far to each side of the centre line, m.
const GATE_HALF_M: f32 = 11.0;
/// Further than this in one step, m, is a car put somewhere else, not driven there.
const JUMP_M: f32 = 25.0;
/// How far past a gate left out, or back from the last one, somebody is told, m.
const LOST_M: f32 = 30.0;
/// The others may still arrive this long after the first of the people, s.
const PATIENCE_S: f32 = 45.0;

/// Where a car is, from the start line.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spot {
    /// Along the centre line, m, from 0 to the length of the track.
    pub along_m: f32,
    /// To either side of it, m.
    pub aside_m: f32,
}

/// `who` counts from zero, in the order of the spots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CircuitEvent {
    /// Another whole second of the countdown: 3, 2, 1.
    Count(u8),
    Go,
    Lap {
        who: usize,
        time_s: f32,
        /// The fastest of everybody's so far.
        best: bool,
    },
    Home {
        who: usize,
        time_s: f32,
    },
    /// All the people are home, or waited for long enough. Rivals may still be out.
    Over,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Runner {
    last_m: Option<f32>,
    /// Gates passed in order since the start.
    gates: u32,
    /// From here to the next gate, forwards, m.
    to_gate_m: f32,
    lap_from_s: f32,
    best_s: Option<f32>,
    home_s: Option<f32>,
}

/// What one of them wants to know.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    /// 1 for who is ahead.
    pub place: usize,
    /// Lap under way, from 1; the last one after getting home.
    pub lap: u32,
    pub lap_s: f32,
    pub best_s: Option<f32>,
    pub home_s: Option<f32>,
    /// Went past a gate without it counting, or is going back.
    pub lost: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CircuitRace {
    length_m: f32,
    gates_per_lap: u32,
    laps: u32,
    clock_s: f32,
    counted: u8,
    first_home_s: Option<f32>,
    over: bool,
    /// The first runners are people, and the race waits for them alone.
    people: usize,
    runners: Vec<Runner>,
}

impl CircuitRace {
    /// The people come first among the runners, and then the rivals.
    pub fn new(length_m: f32, laps: u32, people: usize, rivals: usize) -> Self {
        Self {
            length_m: length_m.max(1.0),
            gates_per_lap: ((length_m / MAX_GAP_M).ceil() as u32).clamp(MIN_GATES, 256),
            laps: laps.max(1),
            clock_s: -COUNTDOWN_S,
            counted: 0,
            first_home_s: None,
            over: false,
            people,
            runners: vec![Runner::default(); people + rivals],
        }
    }

    pub fn laps(&self) -> u32 {
        self.laps
    }

    /// Race time, s; negative while counting down.
    pub fn clock_s(&self) -> f32 {
        self.clock_s
    }

    pub fn is_running(&self) -> bool {
        self.clock_s >= 0.0 && !self.over
    }

    pub fn is_over(&self) -> bool {
        self.over
    }

    pub fn update(&mut self, spots: &[Spot], dt_s: f32) -> Vec<CircuitEvent> {
        let mut news = Vec::new();
        if self.over {
            return news;
        }
        let waiting = self.clock_s < 0.0;
        self.clock_s += dt_s;
        if self.clock_s < 0.0 {
            let left = (-self.clock_s).ceil() as u8;
            if left != self.counted {
                self.counted = left;
                news.push(CircuitEvent::Count(left));
            }
        } else if waiting {
            news.push(CircuitEvent::Go);
        }
        for (who, spot) in spots.iter().enumerate().take(self.runners.len()) {
            self.follow(who, *spot, dt_s, &mut news);
        }
        let everybody = self.runners[..self.people]
            .iter()
            .all(|r| r.home_s.is_some());
        let waited = self
            .first_home_s
            .is_some_and(|first| self.clock_s - first > PATIENCE_S);
        if everybody || waited {
            self.over = true;
            news.push(CircuitEvent::Over);
        }
        news
    }

    /// Everybody, from the first to the last.
    pub fn order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.runners.len()).collect();
        // Stable: on the grid, and in a dead heat, the first seat goes first.
        order.sort_by(|&a, &b| {
            let (a, b) = (&self.runners[a], &self.runners[b]);
            match (a.home_s, b.home_s) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => self.progress_m(b).total_cmp(&self.progress_m(a)),
            }
        });
        order
    }

    pub fn standing(&self, who: usize) -> Option<Standing> {
        let runner = self.runners.get(who)?;
        let place = self.order().iter().position(|&w| w == who)? + 1;
        let done = runner.gates.saturating_sub(1) / self.gates_per_lap;
        Some(Standing {
            place,
            lap: (done + 1).min(self.laps),
            lap_s: match runner.home_s {
                Some(_) => 0.0,
                None => (self.clock_s - runner.lap_from_s).max(0.0),
            },
            best_s: runner.best_s,
            home_s: runner.home_s,
            lost: runner.home_s.is_none()
                && self.clock_s > 0.0
                && runner.gates > 0
                && runner.to_gate_m > self.gap_m() + LOST_M,
        })
    }

    /// How far along the centre line the last gate that counted for `who` is, m: where
    /// a car goes back to the track.
    pub fn last_gate_m(&self, who: usize) -> f32 {
        let gates = self.runners.get(who).map_or(0, |r| r.gates);
        (gates.saturating_sub(1) % self.gates_per_lap) as f32 * self.gap_m()
    }

    fn gap_m(&self) -> f32 {
        self.length_m / self.gates_per_lap as f32
    }

    fn progress_m(&self, runner: &Runner) -> f32 {
        runner.gates as f32 * self.gap_m() - runner.to_gate_m
    }

    fn follow(&mut self, who: usize, spot: Spot, dt_s: f32, news: &mut Vec<CircuitEvent>) {
        let (length, gap, clock) = (self.length_m, self.gap_m(), self.clock_s);
        let finish = self.laps * self.gates_per_lap + 1;
        let runner = &mut self.runners[who];
        if runner.home_s.is_some() {
            return;
        }
        let gate_m = |gates: u32| (gates % self.gates_per_lap) as f32 * gap;
        let ahead_m = |from: f32, gates: u32| (gate_m(gates) - from).rem_euclid(length);
        let was = runner.last_m.replace(spot.along_m);
        let step = was.map_or(0.0, |was| {
            (spot.along_m - was + 0.5 * length).rem_euclid(length) - 0.5 * length
        });
        let counts = clock >= 0.0 && step > 0.0 && step <= JUMP_M && spot.aside_m <= GATE_HALF_M;
        let mut lap = None;
        if let Some(was) = was.filter(|_| counts) {
            let to_gate = ahead_m(was, runner.gates);
            if to_gate <= step {
                // The part of this step after the line belongs to the next lap.
                let at_s = clock - dt_s * (1.0 - to_gate / step);
                let line = runner.gates.is_multiple_of(self.gates_per_lap) && runner.gates > 0;
                runner.gates += 1;
                if line {
                    let time_s = at_s - runner.lap_from_s;
                    runner.lap_from_s = at_s;
                    runner.best_s = Some(runner.best_s.map_or(time_s, |b| b.min(time_s)));
                    lap = Some((time_s, at_s));
                }
            }
        }
        runner.to_gate_m = ahead_m(spot.along_m, runner.gates);
        let home = runner.gates >= finish;
        let Some((time_s, at_s)) = lap else {
            return;
        };
        if home {
            runner.home_s = Some(at_s);
        }
        let fastest = self
            .runners
            .iter()
            .filter_map(|r| r.best_s)
            .fold(f32::INFINITY, f32::min);
        news.push(CircuitEvent::Lap {
            who,
            time_s,
            best: time_s <= fastest,
        });
        if home {
            if who < self.people {
                self.first_home_s.get_or_insert(at_s);
            }
            news.push(CircuitEvent::Home { who, time_s: at_s });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arena_hairpin_falls_between_checks() {
        let race = CircuitRace::new(2704.35, 4, 2, 3);
        assert!(race.gap_m() <= MAX_GAP_M);
        for gate in 0..race.gates_per_lap {
            assert!((gate as f32 * race.gap_m() - 1352.0).abs() > 40.0);
        }
    }

    const LENGTH: f32 = 1200.0;
    const DT: f32 = 1.0 / 120.0;

    /// Somebody who holds one speed, from `behind` metres before the line.
    struct Car {
        run_m: f32,
        mps: f32,
        aside_m: f32,
    }

    impl Car {
        fn new(behind: f32, mps: f32) -> Self {
            Self {
                run_m: -behind,
                mps,
                aside_m: 0.0,
            }
        }

        fn spot(&self) -> Spot {
            Spot {
                along_m: self.run_m.rem_euclid(LENGTH),
                aside_m: self.aside_m,
            }
        }
    }

    fn at(race: &CircuitRace, who: usize) -> Standing {
        let Some(standing) = race.standing(who) else {
            panic!("nobody number {who}");
        };
        standing
    }

    fn step(race: &mut CircuitRace, cars: &mut [Car]) -> Vec<CircuitEvent> {
        if race.is_running() {
            for car in cars.iter_mut() {
                car.run_m += car.mps * DT;
            }
        }
        let spots: Vec<Spot> = cars.iter().map(Car::spot).collect();
        race.update(&spots, DT)
    }

    fn until_over(race: &mut CircuitRace, cars: &mut [Car]) -> Vec<CircuitEvent> {
        let mut all = Vec::new();
        for _ in 0..(600.0 / DT) as usize {
            all.extend(step(race, cars));
            if race.is_over() {
                return all;
            }
        }
        panic!("never over: {all:?}");
    }

    #[test]
    fn counts_down_and_goes() {
        let mut race = CircuitRace::new(LENGTH, 3, 2, 0);
        let mut cars = [Car::new(6.0, 40.0), Car::new(12.0, 40.0)];
        let mut news = Vec::new();
        while !race.is_running() {
            news.extend(step(&mut race, &mut cars));
        }
        assert_eq!(
            news,
            [
                CircuitEvent::Count(3),
                CircuitEvent::Count(2),
                CircuitEvent::Count(1),
                CircuitEvent::Go
            ]
        );
    }

    #[test]
    fn the_grid_is_the_first_order() {
        let mut race = CircuitRace::new(LENGTH, 1, 3, 0);
        let mut cars = [Car::new(12.0, 0.0), Car::new(6.0, 0.0), Car::new(18.0, 0.0)];
        step(&mut race, &mut cars);
        assert_eq!(race.order(), [1, 0, 2]);
        assert_eq!(race.standing(0).map(|s| (s.place, s.lap)), Some((2, 1)));
    }

    #[test]
    fn the_faster_wins_with_the_right_time() {
        let mut race = CircuitRace::new(LENGTH, 2, 2, 0);
        let mut cars = [Car::new(10.0, 40.0), Car::new(20.0, 44.0)];
        let news = until_over(&mut race, &mut cars);
        let laps = news
            .iter()
            .filter(|e| matches!(e, CircuitEvent::Lap { .. }))
            .count();
        assert_eq!(laps, 4);
        assert_eq!(race.order(), [1, 0]);
        let first = race.standing(1).and_then(|s| s.home_s).unwrap_or_default();
        assert!(
            (first - (2.0 * LENGTH + 20.0) / 44.0).abs() < 0.02,
            "{first}"
        );
        // The lap from a standing grid has those metres more.
        let best = race.standing(1).and_then(|s| s.best_s).unwrap_or_default();
        assert!((best - LENGTH / 44.0).abs() < 0.02, "{best}");
    }

    #[test]
    fn a_short_cut_does_not_count() {
        let mut race = CircuitRace::new(LENGTH, 1, 2, 0);
        let mut cars = [Car::new(6.0, 40.0), Car::new(12.0, 40.0)];
        while race.clock_s() < 5.0 {
            step(&mut race, &mut cars);
        }
        // Over the grass, off the track, to near the end of the lap.
        cars[0].aside_m = 60.0;
        for _ in 0..40 {
            cars[0].run_m += 20.0;
            step(&mut race, &mut cars);
        }
        cars[0].aside_m = 0.0;
        for _ in 0..(4.0 / DT) as usize {
            step(&mut race, &mut cars);
        }
        let cheat = at(&race, 0);
        assert!(
            cheat.lost && cheat.home_s.is_none() && cheat.place == 2,
            "{cheat:?}"
        );
    }

    #[test]
    fn going_round_the_wrong_way_is_noticed() {
        let mut race = CircuitRace::new(LENGTH, 1, 1, 0);
        let mut cars = [Car::new(6.0, 40.0)];
        while race.clock_s() < 6.0 {
            step(&mut race, &mut cars);
        }
        assert!(!at(&race, 0).lost);
        cars[0].mps = -40.0;
        while race.clock_s() < 12.0 {
            step(&mut race, &mut cars);
        }
        assert!(at(&race, 0).lost);
    }

    #[test]
    fn being_put_back_on_the_track_goes_on_from_there() {
        let mut race = CircuitRace::new(LENGTH, 1, 1, 0);
        let mut cars = [Car::new(6.0, 40.0)];
        while race.clock_s() < 9.0 {
            step(&mut race, &mut cars);
        }
        cars[0].run_m = race.last_gate_m(0);
        until_over(&mut race, &mut cars);
        assert!(at(&race, 0).home_s.is_some());
    }

    #[test]
    fn who_never_arrives_does_not_hold_the_others() {
        let mut race = CircuitRace::new(LENGTH, 1, 3, 0);
        let mut cars = [
            Car::new(6.0, 0.0),
            Car::new(12.0, 50.0),
            Car::new(18.0, 40.0),
        ];
        until_over(&mut race, &mut cars);
        assert_eq!(race.order(), [1, 2, 0]);
        assert!(at(&race, 0).home_s.is_none());
    }

    #[test]
    fn waits_for_the_people_and_not_for_the_rivals() {
        let mut race = CircuitRace::new(LENGTH, 2, 1, 2);
        // One rival is home long before, and the other never gets there.
        let mut cars = [
            Car::new(18.0, 20.0),
            Car::new(12.0, 50.0),
            Car::new(6.0, 1.0),
        ];
        until_over(&mut race, &mut cars);
        assert_eq!(race.order(), [1, 0, 2]);
        assert!(at(&race, 0).home_s.is_some_and(|t| t > 100.0));
        assert!(at(&race, 2).home_s.is_none());
    }
}
