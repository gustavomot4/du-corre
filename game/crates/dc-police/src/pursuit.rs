//! The pursuit from the first siren to the ticket or to the police giving up.
//! It only knows what happened: who sees the player, how close the nearest car
//! is, how fast everything goes. The scene says so and moves the cars.

use dc_vehicle::frame::Vec3;

use crate::offence::{Offence, Tally};
use crate::watch::{Doings, Watch};

pub const MOST_LEVEL: u8 = 5;

/// The police still knows where the player is this long after losing sight, s.
const RADIO_S: f32 = 3.5;
/// And this long when they came because somebody called, s.
const TIP_S: f32 = 14.0;
/// Time out of sight to get away: at level 1, and more per level, s.
const SEARCH_S: f32 = 15.0;
const SEARCH_PER_LEVEL_S: f32 = 6.0;
/// Outside the circle they search the time runs this much faster.
const OUTSIDE: f32 = 1.8;
/// The circle, m: at first, per second and at most.
const CIRCLE_M: f32 = 95.0;
const CIRCLE_MPS: f32 = 4.0;
const CIRCLE_MOST_M: f32 = 190.0;
/// Pulled over: slower than this, m/s, with a police car this close, m, for
/// this long, s. More cars around make it quicker.
const STOPPED_MPS: f32 = 1.8;
const AT_THE_DOOR_M: f32 = 9.0;
const PULL_OVER_S: f32 = 3.0;
/// Levels gained per second of chase, for each new offence and for each hit on
/// a police car.
const HEAT_PER_S: f32 = 1.0 / 45.0;
const HEAT_PER_OFFENCE: f32 = 0.15;
const HEAT_PER_RAM: f32 = 0.4;
/// One crash is one hit, however long the cars scrape along each other, s.
const SAME_RAM_S: f32 = 2.5;
/// And for each patrol that saw it go by and came along.
const HEAT_PER_JOIN: f32 = 0.3;
/// How fast offences pile up during a chase, compared with a patrol watching.
const WRITING: f32 = 0.25;
/// Every so often not pulling over goes on the ticket, s.
const FLEEING_EVERY_S: f32 = 35.0;
/// After it is over nobody wants to see the player for a while, s.
const TRUCE_S: f32 = 20.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Calm,
    /// They know where the player is.
    Chase,
    /// They know where the player was.
    Search,
}

/// What the scene saw since the last step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Scene {
    pub at: Vec3,
    pub doings: Doings,
    /// Distance from the nearest police car that can see the player, m.
    pub seen_from_m: Option<f32>,
    /// From the nearest car in the pursuit, m, and how many are at the door.
    pub nearest_m: f32,
    pub at_the_door: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    /// The siren goes on.
    Started,
    Raised(u8),
    /// Nobody sees the player any more.
    LostSight,
    SeenAgain,
    /// They gave up. The level it had reached.
    Escaped(u8),
    /// Pulled over: see `ticket`. The level it had reached.
    Caught(u8),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pursuit {
    phase: Phase,
    watch: Watch,
    tally: Tally,
    /// Level minus one, with what is missing for the next.
    heat: f32,
    /// Until nobody knows any more, s.
    known_s: f32,
    last_known: Vec3,
    search_s: f32,
    /// How long it takes to lose them, s.
    search_needs_s: f32,
    search_age_s: f32,
    door_s: f32,
    fled_s: f32,
    truce_s: f32,
    /// Until another hit on them counts, s.
    ram_s: f32,
}

impl Pursuit {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// From 1 to `MOST_LEVEL` during a pursuit, else 0.
    pub fn level(&self) -> u8 {
        if self.phase == Phase::Calm {
            0
        } else {
            1 + (self.heat as u8).min(MOST_LEVEL - 1)
        }
    }

    pub fn watch(&self) -> &Watch {
        &self.watch
    }

    /// What the player has been charged with; after `Caught`, the whole bill.
    pub fn ticket(&self) -> &Tally {
        &self.tally
    }

    /// Where the player was last seen.
    pub fn last_known(&self) -> Vec3 {
        self.last_known
    }

    /// Radius of the search, m.
    pub fn circle_m(&self) -> f32 {
        (CIRCLE_M + CIRCLE_MPS * self.search_age_s).min(CIRCLE_MOST_M)
    }

    /// How much of the time out of sight is still missing: 1 when it starts, 0
    /// when they give up.
    pub fn search_left(&self) -> f32 {
        if self.phase == Phase::Search {
            (1.0 - self.search_s / self.search_needs_s.max(0.1)).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Seconds out of sight still missing.
    pub fn search_left_s(&self) -> f32 {
        (self.search_needs_s - self.search_s).max(0.0)
    }

    /// How close they are to pulling the player over, 0..1.
    pub fn door(&self) -> f32 {
        (self.door_s / PULL_OVER_S).clamp(0.0, 1.0)
    }

    /// Somebody called the police on the player, who is `at`.
    pub fn call(&mut self, offence: Offence, at: Vec3) -> Option<News> {
        self.tally.add(offence);
        self.last_known = at;
        if self.phase != Phase::Calm {
            return None;
        }
        self.begin();
        self.known_s = TIP_S;
        Some(News::Started)
    }

    /// A patrol on its round came along: the more of them, the worse.
    pub fn joined_by_patrol(&mut self) {
        self.heat = (self.heat + HEAT_PER_JOIN).min(f32::from(MOST_LEVEL));
    }

    /// At least this level from now on, once they are after the player.
    pub fn raise_to(&mut self, level: u8) {
        let heat = f32::from(level.clamp(1, MOST_LEVEL) - 1);
        self.heat = self.heat.max(heat);
    }

    /// Forgets everything, as when the player leaves the city.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn update(&mut self, scene: &Scene, dt_s: f32) -> Option<News> {
        self.truce_s = (self.truce_s - dt_s).max(0.0);
        if self.phase == Phase::Calm {
            return self.keep_an_eye(scene, dt_s);
        }
        let before = self.level();
        // Whoever is chasing has other things to do than write.
        let look_s = dt_s * WRITING;
        self.watch.look(&scene.doings, scene.seen_from_m, look_s);
        if self.watch.take_proven(&mut self.tally) {
            self.heat += HEAT_PER_OFFENCE;
        }
        self.ram_s = (self.ram_s - dt_s).max(0.0);
        if scene.doings.rammed && self.ram_s <= 0.0 {
            self.heat += HEAT_PER_RAM;
            self.ram_s = SAME_RAM_S;
        }
        let news = match self.phase {
            Phase::Search => self.search(scene, dt_s),
            _ => self.chase(scene, dt_s),
        };
        self.heat = self.heat.min(f32::from(MOST_LEVEL));
        if news.is_some() {
            return news;
        }
        let now = self.level();
        (now > before).then_some(News::Raised(now))
    }

    fn keep_an_eye(&mut self, scene: &Scene, dt_s: f32) -> Option<News> {
        let seen = scene.seen_from_m.filter(|_| self.truce_s <= 0.0);
        self.watch.look(&scene.doings, seen, dt_s);
        self.watch.overlook();
        if self.watch.suspicion() < 1.0 {
            return None;
        }
        self.tally = Tally::default();
        self.watch.take_all(&mut self.tally);
        self.last_known = scene.at;
        self.begin();
        Some(News::Started)
    }

    fn begin(&mut self) {
        self.phase = Phase::Chase;
        self.watch.forget();
        self.known_s = RADIO_S;
        (self.heat, self.door_s, self.fled_s, self.ram_s) = (0.0, 0.0, 0.0, 0.0);
    }

    fn chase(&mut self, scene: &Scene, dt_s: f32) -> Option<News> {
        self.heat += HEAT_PER_S * dt_s;
        if scene.seen_from_m.is_some() {
            self.known_s = self.known_s.max(RADIO_S);
        } else {
            self.known_s -= dt_s;
        }
        if self.known_s <= 0.0 {
            self.phase = Phase::Search;
            self.search_needs_s =
                SEARCH_S + SEARCH_PER_LEVEL_S * f32::from(self.level().saturating_sub(1));
            (self.search_s, self.search_age_s, self.door_s) = (0.0, 0.0, 0.0);
            return Some(News::LostSight);
        }
        self.last_known = scene.at;
        let standing = scene.doings.speed_mps < STOPPED_MPS;
        if standing && scene.nearest_m < AT_THE_DOOR_M {
            self.door_s += dt_s * (0.75 + 0.25 * scene.at_the_door.max(1) as f32);
        } else {
            self.door_s = (self.door_s - 1.5 * dt_s).max(0.0);
        }
        if self.door_s >= PULL_OVER_S {
            let level = self.level();
            self.end();
            return Some(News::Caught(level));
        }
        if !standing {
            self.fled_s += dt_s;
            if self.fled_s > FLEEING_EVERY_S {
                self.fled_s = 0.0;
                self.tally.add(Offence::Fleeing);
            }
        }
        None
    }

    fn search(&mut self, scene: &Scene, dt_s: f32) -> Option<News> {
        if scene.seen_from_m.is_some() {
            self.phase = Phase::Chase;
            self.known_s = RADIO_S;
            self.last_known = scene.at;
            return Some(News::SeenAgain);
        }
        self.search_age_s += dt_s;
        let gap = scene.at - self.last_known;
        let outside = gap.x.hypot(gap.z) > self.circle_m();
        self.search_s += dt_s * if outside { OUTSIDE } else { 1.0 };
        if self.search_s < self.search_needs_s {
            return None;
        }
        let level = self.level();
        self.end();
        Some(News::Escaped(level))
    }

    /// Calm again, with the ticket kept for whoever asks.
    fn end(&mut self) {
        self.phase = Phase::Calm;
        self.watch.forget();
        self.truce_s = TRUCE_S;
        self.door_s = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 0.1;

    /// Fast and against the traffic.
    fn fast(seen: Option<f32>) -> Scene {
        Scene {
            doings: Doings {
                speed_mps: 32.0,
                limit_mps: 15.5,
                wrong_way: true,
                ..Doings::default()
            },
            seen_from_m: seen,
            nearest_m: seen.unwrap_or(300.0),
            ..Scene::default()
        }
    }

    fn run(pursuit: &mut Pursuit, scene: &Scene, seconds: f32) -> Vec<News> {
        (0..(seconds / DT) as usize)
            .filter_map(|_| pursuit.update(scene, DT))
            .collect()
    }

    fn chased() -> Pursuit {
        let mut pursuit = Pursuit::default();
        assert_eq!(
            run(&mut pursuit, &fast(Some(20.0)), 3.0),
            vec![News::Started]
        );
        pursuit
    }

    #[test]
    fn a_patrol_lets_a_fast_car_go_by() {
        let mut pursuit = Pursuit::default();
        let mut scene = fast(Some(10.0));
        scene.doings.wrong_way = false;
        scene.doings.speed_mps = 50.0;
        assert!(run(&mut pursuit, &scene, 60.0).is_empty());
        // Until that ends against somebody.
        scene.doings.crashed_mps = 6.0;
        assert_eq!(pursuit.update(&scene, DT), Some(News::Started));
    }

    #[test]
    fn driving_wildly_starts_it_and_time_raises_it() {
        let mut pursuit = Pursuit::default();
        assert_eq!((pursuit.level(), pursuit.phase()), (0, Phase::Calm));
        let news = run(&mut pursuit, &fast(Some(20.0)), 200.0);
        let raised = (2..=MOST_LEVEL).map(News::Raised);
        let all: Vec<_> = [News::Started].into_iter().chain(raised).collect();
        assert_eq!(news, all);
        assert_eq!(pursuit.level(), MOST_LEVEL);
        assert!(pursuit.ticket().count(Offence::Fleeing) >= 2);
        assert!(pursuit.ticket().count(Offence::Speeding) >= 1);
    }

    #[test]
    fn staying_out_of_sight_long_enough_loses_them() {
        let mut pursuit = chased();
        let news = run(&mut pursuit, &fast(None), 10.0);
        assert_eq!(news, vec![News::LostSight]);
        assert!(pursuit.search_left() < 0.7);
        assert_eq!(
            run(&mut pursuit, &fast(Some(40.0)), 0.1),
            vec![News::SeenAgain]
        );
        let news = run(&mut pursuit, &fast(None), 20.0);
        assert_eq!(news, vec![News::LostSight, News::Escaped(1)]);
        // And for a while nobody wants to know.
        assert!(run(&mut pursuit, &fast(Some(20.0)), 5.0).is_empty());
    }

    #[test]
    fn leaving_the_search_behind_is_quicker() {
        let time = |away: f32| {
            let mut pursuit = chased();
            let mut scene = fast(None);
            (0..600)
                .find(|_| {
                    // Seen at the start, then gone.
                    if pursuit.phase() == Phase::Search {
                        scene.at = Vec3::new(away, 0.0, 0.0);
                    }
                    matches!(pursuit.update(&scene, DT), Some(News::Escaped(_)))
                })
                .unwrap_or(600)
        };
        assert!(
            time(400.0) < time(10.0) * 3 / 4,
            "{} {}",
            time(400.0),
            time(10.0)
        );
    }

    #[test]
    fn stopping_beside_them_ends_in_a_ticket() {
        let mut pursuit = chased();
        let stopped = Scene {
            seen_from_m: Some(6.0),
            nearest_m: 6.0,
            at_the_door: 1,
            ..Scene::default()
        };
        assert!(run(&mut pursuit, &stopped, 2.0).is_empty());
        assert!(pursuit.door() > 0.5);
        // A last run for it.
        assert!(run(&mut pursuit, &fast(Some(6.0)), 2.0).is_empty());
        assert_eq!(pursuit.door(), 0.0);
        assert_eq!(run(&mut pursuit, &stopped, 4.0), vec![News::Caught(1)]);
        assert_eq!(pursuit.phase(), Phase::Calm);
        assert!(pursuit.ticket().total_cents() > 0);
    }

    #[test]
    fn a_call_brings_them_even_if_nobody_saw() {
        let mut pursuit = Pursuit::default();
        let called = pursuit.call(Offence::Racing, Vec3::ZERO);
        assert_eq!(called, Some(News::Started));
        assert!(run(&mut pursuit, &fast(None), 10.0).is_empty());
        assert_eq!(run(&mut pursuit, &fast(None), 6.0), vec![News::LostSight]);
        assert_eq!(pursuit.ticket().count(Offence::Racing), 1);
    }

    #[test]
    fn hitting_them_is_the_quickest_way_up() {
        let mut pursuit = Pursuit::default();
        let mut ram = fast(Some(3.0));
        ram.doings.rammed = true;
        assert_eq!(pursuit.update(&ram, DT), Some(News::Started));
        assert_eq!(pursuit.ticket().count(Offence::Ramming), 1);
        // Scraping along for two seconds is still one crash; three are three.
        assert!(run(&mut pursuit, &ram, 2.0).is_empty());
        assert_eq!(run(&mut pursuit, &ram, 5.0), vec![News::Raised(2)]);
    }

    #[test]
    fn every_patrol_that_comes_along_makes_it_worse() {
        let mut pursuit = chased();
        for _ in 0..4 {
            pursuit.joined_by_patrol();
        }
        assert_eq!(pursuit.level(), 2);
        for _ in 0..40 {
            pursuit.joined_by_patrol();
        }
        assert_eq!(pursuit.level(), MOST_LEVEL);
    }
}
