//! People who stay: the queue at the door of a bar, whoever talks around a car,
//! the stools, the busker and those who listen. The map says where; here they
//! come, go in, run from a car and come back.

use dc_world::{Company, Gathering, Spot};

use super::{Finder, Leg, People, Role, Then};
use crate::chance::Chance;
use crate::geometry::{Point, distance};
use crate::sim::Body;

/// Gatherings live within this distance of the player, m, and let go of their
/// people a little further.
const REACH_M: f32 = 112.0;
const LET_GO_M: f32 = 130.0;
/// Most people staying somewhere at once.
const MOST: usize = 130;
/// The doorman lets someone in this often, and someone comes out, s.
const IN_S: [f32; 2] = [7.0, 24.0];
const OUT_S: [f32; 2] = [12.0, 40.0];
/// Whoever walks by this close may join a queue, m.
const JOIN_M: f32 = 4.5;
/// From a stool to a line on the sidewalk, at most, m.
const LEAVE_M: f32 = 11.5;

#[derive(Debug)]
pub(super) struct Group {
    pub gathering: Gathering,
    /// Who has each spot.
    members: Vec<Option<u32>>,
    open: bool,
    /// Nobody sits down again where a car has been.
    broken: bool,
    next_in_s: f32,
    next_out_s: f32,
    /// The line people leave by.
    exit: Option<(u32, f32)>,
}

impl Group {
    pub fn new(gathering: Gathering, finder: &Finder) -> Self {
        let exit = finder.nearest(gathering.spots[0].at, LEAVE_M, None);
        Self {
            members: vec![None; gathering.spots.len()],
            gathering,
            open: false,
            broken: false,
            next_in_s: 0.0,
            next_out_s: 0.0,
            exit,
        }
    }

    pub fn spot(&self, place: u32) -> Spot {
        self.gathering.spots[place as usize]
    }

    fn at(&self) -> Point {
        self.gathering.spots[0].at
    }

    pub fn close(&mut self) {
        self.open = false;
        self.broken = false;
        self.members.fill(None);
    }

    /// Which spots are taken when one arrives.
    fn first_ones(&self, chance: &mut Chance) -> Vec<usize> {
        let all = self.gathering.spots.len();
        match self.gathering.company {
            Company::Queue => {
                let full = chance.between(0.55, 1.0) * (all - 1) as f32;
                (1..=(full.round() as usize).min(all - 1)).collect()
            }
            Company::Busker | Company::Seller => (0..all)
                .filter(|k| *k == 0 || chance.share() < 0.8)
                .collect(),
            // One alone would talk to the wall.
            _ => (0..all)
                .filter(|k| *k < 2 || chance.share() < 0.8)
                .collect(),
        }
    }
}

impl People {
    /// Opens the gatherings around the player, closes those left behind and
    /// lets the queues move.
    pub(super) fn tend_gatherings(&mut self, dt: f32, player: &Body) {
        let mut closed = false;
        for g in 0..self.groups.len() {
            let away = distance(self.groups[g].at(), player.at);
            let now = self.groups[g].gathering.when.is_now(&self.now);
            match (self.groups[g].open, now) {
                (true, _) if away > LET_GO_M => {
                    self.groups[g].close();
                    closed = true;
                }
                (true, false) => self.send_home(g),
                (true, true) => {
                    self.scatter(g);
                    if self.groups[g].gathering.company == Company::Queue {
                        self.move_queue(g, dt, player);
                    }
                }
                (false, true) if away < REACH_M => self.gather(g),
                _ => {}
            }
        }
        if closed {
            let groups = &self.groups;
            self.people.retain(|p| match p.leg {
                Leg::Stay { group, .. } | Leg::Enter { group } => groups[group as usize].open,
                _ => true,
            });
        }
    }

    /// Those who are not walking anywhere.
    pub(super) fn staying(&self) -> usize {
        self.people.iter().filter(|p| p.leg.stays()).count()
    }

    fn gather(&mut self, g: usize) {
        let places = self.groups[g].first_ones(&mut self.chance);
        if self.staying() + places.len() > MOST {
            return;
        }
        self.groups[g].open = true;
        self.groups[g].next_in_s = self.chance.between(IN_S[0], IN_S[1]);
        self.groups[g].next_out_s = self.chance.between(OUT_S[0], OUT_S[1]);
        for place in places {
            let leg = Leg::Stay {
                group: g as u32,
                place: place as u32,
            };
            let spot = self.groups[g].gathering.spots[place];
            let who = self.join(leg, spot.at, None);
            let role = match self.groups[g].gathering.company {
                Company::Guard => Role::Guard,
                Company::Officer => Role::Officer,
                Company::Busker | Company::Seller if place == 0 => Role::Casual,
                Company::Queue | Company::Talk | Company::Table if self.night => {
                    if self.chance.share() < 0.6 {
                        Role::Party
                    } else {
                        Role::Casual
                    }
                }
                _ => Role::Casual,
            };
            self.dress(who, role);
            let act = self.act(&self.people[who]);
            let person = &mut self.people[who];
            person.pose = (act, 1.0);
            person.heading = spot.heading;
            person.speed = 0.0;
            person.aside = 0.0;
            self.groups[g].members[place] = Some(person.id);
        }
    }

    /// The hour has passed: everyone walks away.
    fn send_home(&mut self, g: usize) {
        for person in 0..self.people.len() {
            if matches!(self.people[person].leg, Leg::Stay { group, .. } if group as usize == g) {
                self.leave(person, g);
            }
        }
        self.groups[g].close();
    }

    fn leave(&mut self, person: usize, g: usize) {
        let Some((walk, s)) = self.groups[g].exit else {
            return;
        };
        let to = self.lines[walk as usize].at(s);
        let person = &mut self.people[person];
        person.leg = Leg::Straight {
            from: person.at,
            to,
            done: 0.0,
            on_road: false,
            then: Then::Walk { walk, s },
        };
    }

    /// A table a car went through is over: once calm, its people go.
    fn scatter(&mut self, g: usize) {
        if !matches!(
            self.groups[g].gathering.company,
            Company::Table | Company::Floor
        ) {
            return;
        }
        let mine = |leg: &Leg| matches!(leg, Leg::Stay { group, .. } if *group as usize == g);
        let ran = |p: &super::Person| p.free && p.astray_m > 0.8;
        self.groups[g].broken |= self.people.iter().any(|p| mine(&p.leg) && ran(p));
        if !self.groups[g].broken {
            return;
        }
        for person in 0..self.people.len() {
            if mine(&self.people[person].leg) && self.people[person].fear_s <= 0.0 {
                self.leave(person, g);
            }
        }
    }

    fn move_queue(&mut self, g: usize, dt: f32, player: &Body) {
        self.drop_the_missing(g);
        let group = &mut self.groups[g];
        group.next_in_s -= dt;
        group.next_out_s -= dt;
        if group.next_in_s <= 0.0 {
            group.next_in_s = self.chance.between(IN_S[0], IN_S[1]);
            if let Some(first) = self.groups[g].members[1] {
                self.let_in(g, first);
            }
        }
        if self.groups[g].next_out_s <= 0.0 {
            self.groups[g].next_out_s = self.chance.between(OUT_S[0], OUT_S[1]);
            self.come_out(g);
        }
        self.close_ranks(g);
        self.take_the_end(g, player);
    }

    /// Forgets members who are gone.
    fn drop_the_missing(&mut self, g: usize) {
        for place in 0..self.groups[g].members.len() {
            let Some(id) = self.groups[g].members[place] else {
                continue;
            };
            let here = self.people.iter().any(|p| {
                p.id == id && matches!(p.leg, Leg::Stay { group, .. } if group as usize == g)
            });
            if !here {
                self.groups[g].members[place] = None;
            }
        }
    }

    fn let_in(&mut self, g: usize, first: u32) {
        let Some(person) = self.people.iter_mut().find(|p| p.id == first) else {
            return;
        };
        if person.fear_s > 0.0 || person.rest_s > 0.0 {
            return;
        }
        person.leg = Leg::Enter { group: g as u32 };
        self.groups[g].members[1] = None;
    }

    fn come_out(&mut self, g: usize) {
        let Some((walk, s)) = self.groups[g].exit else {
            return;
        };
        let door = self.groups[g].spot(0);
        let leg = Leg::Straight {
            from: door.at,
            to: self.lines[walk as usize].at(s),
            done: 0.0,
            on_road: false,
            then: Then::Walk { walk, s },
        };
        let who = self.join(leg, door.at, None);
        self.people[who].aside = 0.0;
        self.people[who].heading = door.heading;
    }

    /// Everyone moves up to the first free place ahead.
    fn close_ranks(&mut self, g: usize) {
        for place in 2..self.groups[g].members.len() {
            if self.groups[g].members[place - 1].is_none()
                && let Some(id) = self.groups[g].members[place].take()
            {
                self.groups[g].members[place - 1] = Some(id);
                if let Some(person) = self.people.iter_mut().find(|p| p.id == id) {
                    person.leg = Leg::Stay {
                        group: g as u32,
                        place: place as u32 - 1,
                    };
                }
            }
        }
    }

    /// Someone passing by joins at the end; unseen, anybody does.
    fn take_the_end(&mut self, g: usize, player: &Body) {
        let Some(place) = (1..self.groups[g].members.len())
            .find(|place| self.groups[g].members[*place].is_none())
        else {
            return;
        };
        let spot = self.groups[g].gathering.spots[place];
        let leg = Leg::Stay {
            group: g as u32,
            place: place as u32,
        };
        let leaders: Vec<u32> = self.people.iter().filter_map(|p| p.with).collect();
        let passer = self.people.iter_mut().find(|p| {
            matches!(p.leg, Leg::Along { .. })
                && p.with.is_none()
                && p.rest_s <= 0.0
                && p.fear_s <= 0.0
                && distance(p.at, spot.at) < JOIN_M
                // The same ones always pass by.
                && p.style % 5 < 2
                && !leaders.contains(&p.id)
        });
        if let Some(person) = passer {
            person.leg = leg;
            person.aside = 0.0;
            self.groups[g].members[place] = Some(person.id);
        } else if distance(spot.at, player.at) > 90.0 {
            let who = self.join(leg, spot.at, None);
            self.people[who].aside = 0.0;
            self.people[who].heading = spot.heading;
            self.people[who].speed = 0.0;
            self.groups[g].members[place] = Some(self.people[who].id);
        }
    }
}

#[cfg(test)]
mod tests {
    use dc_world::{LifeMap, When};

    use super::super::tests::{PARKED, run, street};
    use super::super::{Act, CrowdSettings};
    use super::*;

    /// A queue of six along the wall of the first sidewalk, a table and a
    /// guitar on the second.
    fn life() -> LifeMap {
        let spot = |x: f32, z: f32, heading| Spot {
            at: [x, 0.15, z],
            heading,
        };
        let gathering = |company, when, spots| Gathering {
            company,
            when,
            spots,
        };
        LifeMap {
            gatherings: vec![
                gathering(
                    Company::Queue,
                    When::Night,
                    (0..7)
                        .map(|k| spot(20.0 + k as f32 * 0.8, -10.5, [-1.0, 0.0]))
                        .collect(),
                ),
                gathering(
                    Company::Table,
                    When::Always,
                    vec![
                        spot(-20.0, 10.0, [1.0, 0.0]),
                        spot(-19.0, 10.0, [-1.0, 0.0]),
                    ],
                ),
                gathering(
                    Company::Busker,
                    When::Always,
                    vec![spot(40.0, 11.0, [0.0, -1.0]), spot(40.0, 9.0, [0.0, 1.0])],
                ),
            ],
            ..LifeMap::default()
        }
    }

    fn town(night: bool) -> People {
        let mut people = People::new(&street(None), CrowdSettings::default()).with_life(&life());
        people.set_hour(if night { 21.0 } else { 14.0 }, night);
        people
    }

    fn count(people: &People, act: Act) -> usize {
        people.people().filter(|p| p.act == act).count()
    }

    fn queuing(people: &People) -> usize {
        people
            .people()
            .filter(|p| (p.at[2] + 10.5).abs() < 0.1 && p.speed < 0.3)
            .count()
    }

    #[test]
    fn the_night_brings_a_queue_that_moves() {
        let mut people = town(true);
        run(&mut people, 1.0, &PARKED, |_, _| {});
        assert!(queuing(&people) >= 3, "{}", queuing(&people));
        assert_eq!(count(&people, Act::Sitting), 2);
        assert_eq!(count(&people, Act::Playing), 1);
        let mut through_the_door = 0;
        let mut seen: Vec<u32> = Vec::new();
        run(&mut people, 120.0, &PARKED, |p, _| {
            for one in p.people() {
                let near = distance(one.at, [20.0, 0.15, -10.5]) < 0.3;
                if near && !seen.contains(&one.id) {
                    seen.push(one.id);
                    through_the_door += 1;
                }
            }
        });
        assert!(through_the_door > 6, "{through_the_door}");
        assert!(queuing(&people) > 0, "nobody joined the queue");
        // Morning: the queue walks away, the table does not.
        people.set_hour(9.0, false);
        run(&mut people, 12.0, &PARKED, |_, _| {});
        assert_eq!(queuing(&people), 0);
        assert_eq!(count(&people, Act::Sitting), 2);
    }

    #[test]
    fn nobody_queues_by_day_and_those_left_behind_are_let_go() {
        let mut people = town(false);
        run(&mut people, 1.0, &PARKED, |_, _| {});
        assert_eq!(queuing(&people), 0);
        assert_eq!(people.staying(), 4);
        let far = Body {
            at: [0.0, 0.0, 900.0],
            ..PARKED
        };
        run(&mut people, 1.0, &far, |_, _| {});
        assert_eq!(people.staying(), 0);
    }

    #[test]
    fn a_car_through_the_table_ends_the_party() {
        let mut people = town(true);
        run(&mut people, 1.0, &PARKED, |_, _| {});
        let mut car = Body {
            at: [-60.0, 0.15, 10.0],
            heading: [1.0, 0.0],
            speed: 14.0,
            slide: 0.0,
            turn: 0.0,
        };
        for k in 0..240 {
            car.at[0] += car.speed / 60.0;
            people.update(1.0 / 60.0, f64::from(k) / 60.0, &car, &[], &[]);
            for one in people.people() {
                let to = [one.at[0] - car.at[0], one.at[2] - car.at[2]];
                assert!(to[0].abs() > 1.95 || to[1].abs() > 0.83, "{one:?} {car:?}");
            }
        }
        car.speed = 0.0;
        car.at[0] = 60.0;
        run(&mut people, 6.0, &car, |_, _| {});
        assert_eq!(count(&people, Act::Sitting), 0);
    }
}
