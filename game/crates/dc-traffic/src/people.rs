//! Whoever is on foot. People keep to the lines `tools/osm-import` draws on the
//! sidewalks, cross at the painted crossings while the cars have a red light,
//! and get out of the player's way: the game never runs anybody over.

use std::collections::HashMap;

use dc_world::signals::small_hours;
use dc_world::{Company, Crossing, LifeMap, Moment, WalkMap};

use crate::chance::Chance;
use crate::geometry::{Line, Point, direction, distance, dot, lerp, right};
use crate::sim::{Body, CarView};

mod gather;
pub(crate) mod steer;

use gather::Group;
pub use steer::Dog;
use steer::{Coming, Goal};

/// Length of the pieces the lines are cut into to choose where people appear, m.
const PIECE_M: f32 = 20.0;
/// From the end of a crossing to the line it leads to, at most, m.
const JOIN_M: f32 = 5.0;
/// Between two crossings with a median in the middle, at most, m.
const MEDIAN_M: f32 = 18.0;
/// Everyone keeps this much to their right, so nobody meets head-on, m.
const KEEP_RIGHT_M: f32 = 0.3;
/// Around the bars there are this many times more people, and this share of
/// them stands about.
const LIVELY: f32 = 3.0;
const LIVELY_M: f32 = 13.0;
const STANDING_ABOUT: f32 = 0.45;
/// A crash close by freezes people for this long, s.
const SHOCK_S: f32 = 1.6;
/// To one's place in a queue, m/s.
const STROLL: f32 = 1.05;
/// A crash turns heads up to here, m, and scares whoever is this close.
const HEARD_M: f32 = 32.0;
/// The same for a horn.
const HORN_M: f32 = 14.0;
/// How fast one pose gives way to another, per second.
const POSE_IN: f32 = 4.5;
const POSE_OUT: f32 = 8.0;
/// Whoever left the line may be this far behind their place on it, m.
const BEHIND_M: f32 = 1.6;
/// Two who walk together and end up further apart than this no longer do, m.
const APART_M: f32 = 4.5;
/// Of those who just walk, this share walks a dog.
const WITH_DOG: f32 = 0.11;
const SCARED_M: f32 = 13.0;
/// Of those, this many stay to film it, and for how long, s.
const FILMING: f32 = 0.4;
const FILMING_S: [f32; 2] = [7.0, 18.0];

#[derive(Debug, Clone, Copy)]
pub struct CrowdSettings {
    pub most: usize,
    /// People live within this distance of the player, m.
    pub reach_m: f32,
    /// Line for each person where sidewalks are wide, m.
    pub spacing_m: f32,
    pub seed: u64,
}

impl Default for CrowdSettings {
    fn default() -> Self {
        Self {
            most: 240,
            reach_m: 140.0,
            spacing_m: 7.5,
            seed: 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Walking,
    /// Stopped for a while, phone in hand.
    Idle,
    /// At the kerb, for the light.
    Waiting,
    /// Running from the player, or still scared.
    Fleeing,
    /// In a circle of friends, glass in hand.
    Talking,
    /// On a stool or a bench.
    Sitting,
    /// On the ground, knees up.
    Resting,
    /// The guitar.
    Playing,
    /// A fist for whoever almost ran them over.
    Angry,
}

/// What someone does for a living, or was doing today: it dresses them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Casual,
    /// Suit and briefcase.
    Office,
    Guard,
    Runner,
    /// Dressed for the night.
    Party,
    /// A big box on the back.
    Courier,
    /// Sweeps the streets, in orange.
    Sweeper,
    /// The police. 7 is taken by whoever walks a dog.
    Officer = 8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PersonView {
    pub id: u32,
    /// A number to pick clothes and build from.
    pub style: u32,
    pub at: Point,
    pub heading: [f32; 2],
    pub speed: f32,
    /// Steps taken, in cycles of two.
    pub gait: f32,
    pub act: Act,
    pub role: Role,
    /// What the body shows and how much of it: one pose turns into another
    /// little by little, 0..1.
    pub pose: (Act, f32),
    /// How far the body tips over its feet, rad east and south.
    pub lean: [f32; 2],
    pub dog: Option<Dog>,
    /// On a carriageway, where cars have to stop for them.
    pub crossing: bool,
}

/// Where a straight stretch away from the lines leads.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Then {
    Walk {
        walk: u32,
        s: f32,
    },
    /// Wait for the light at one end of a crossing.
    Kerb {
        crossing: u32,
        end: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Leg {
    Along {
        walk: u32,
        s: f32,
        way: f32,
    },
    Straight {
        from: Point,
        to: Point,
        done: f32,
        on_road: bool,
        then: Then,
    },
    Kerb {
        crossing: u32,
        end: usize,
    },
    /// Has a place of their own in a gathering.
    Stay {
        group: u32,
        place: u32,
    },
    /// Through the door the queue was for.
    Enter {
        group: u32,
    },
}

impl Leg {
    fn stays(&self) -> bool {
        matches!(self, Self::Stay { .. } | Self::Enter { .. })
    }
}

#[derive(Debug, Clone)]
struct Person {
    id: u32,
    style: u32,
    pace: f32,
    leg: Leg,
    /// Walks beside this other one, to the left.
    with: Option<u32>,
    aside: f32,
    role: Role,
    /// Off the line, moving by `vel`.
    free: bool,
    vel: [f32; 2],
    /// Turning to the right, rad/s.
    spin: f32,
    lean: [f32; 2],
    /// The side they run to.
    away: [f32; 2],
    close_call: bool,
    /// Behind the place on the line where they should be, and away from it, m.
    behind_m: f32,
    astray_m: f32,
    pose: (Act, f32),
    dog: Option<Dog>,
    at: Point,
    heading: [f32; 2],
    speed: f32,
    gait: f32,
    /// Standing still for this long, s.
    rest_s: f32,
    waited_s: f32,
    fear_s: f32,
    /// What they look at while standing still.
    watching: Option<Point>,
}

/// Where one end of a crossing leads.
#[derive(Debug, Clone, Copy)]
struct Landing {
    then: Option<Then>,
}

#[derive(Debug)]
struct Piece {
    middle: Point,
    walk: u32,
    from: f32,
    to: f32,
    weight: f32,
    lively: bool,
    /// A sidewalk of the avenue.
    wide: bool,
}

pub struct People {
    settings: CrowdSettings,
    chance: Chance,
    lines: Vec<Line>,
    closed: Vec<bool>,
    /// Crossings beside each line: how far along, which one and which end.
    doors: Vec<Vec<(f32, u32, usize)>>,
    /// Lines that go on where another ends: `[at the start, at the end]`.
    onward: Vec<[Option<(u32, f32)>; 2]>,
    crossings: Vec<Crossing>,
    landings: Vec<[Landing; 2]>,
    pieces: Vec<Piece>,
    around: Vec<(u32, f32)>,
    around_at: Option<Point>,
    filled: bool,
    /// The small hours, when some traffic lights sleep.
    late: bool,
    night: bool,
    now: Moment,
    groups: Vec<Group>,
    people: Vec<Person>,
    next_id: u32,
}

/// Narrow sidewalks belong to quiet streets.
fn busy(kerb_m: f32) -> f32 {
    if kerb_m < 3.0 {
        0.3
    } else if kerb_m < 4.0 {
        0.55
    } else {
        1.0
    }
}

/// The lines found by where they are.
struct Finder<'a> {
    lines: &'a [Line],
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl<'a> Finder<'a> {
    const CELL: f32 = 12.0;

    fn cell(p: Point) -> (i32, i32) {
        (
            (p[0] / Self::CELL).floor() as i32,
            (p[2] / Self::CELL).floor() as i32,
        )
    }

    fn new(lines: &'a [Line]) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (i, line) in lines.iter().enumerate() {
            let steps = (line.length() / 3.0).ceil() as usize;
            for k in 0..=steps {
                let cell = Self::cell(line.at(k as f32 * 3.0));
                let list = cells.entry(cell).or_default();
                if list.last() != Some(&(i as u32)) {
                    list.push(i as u32);
                }
            }
        }
        Self { lines, cells }
    }

    /// The closest line within `reach`, which stays below a cell.
    fn nearest(&self, p: Point, reach: f32, not: Option<u32>) -> Option<(u32, f32)> {
        let (i, j) = Self::cell(p);
        let mut best: Option<(f32, u32, f32)> = None;
        for cell in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))) {
            for walk in self.cells.get(&cell).into_iter().flatten() {
                if Some(*walk) == not {
                    continue;
                }
                if let Some(near) = self.lines[*walk as usize].nearest(p, 0.0)
                    && near.distance < best.map_or(reach, |b| b.0)
                {
                    best = Some((near.distance, *walk, near.along));
                }
            }
        }
        best.map(|(_, walk, s)| (walk, s))
    }
}

impl People {
    pub fn new(map: &WalkMap, settings: CrowdSettings) -> Self {
        let lines: Vec<Line> = map
            .walks
            .iter()
            .map(|w| Line::new(w.points.clone()))
            .collect();
        let finder = Finder::new(&lines);
        let closed: Vec<bool> = map
            .walks
            .iter()
            .map(|w| w.points.first() == w.points.last())
            .collect();
        let onward = (0..lines.len() as u32)
            .map(|i| {
                let line = &lines[i as usize];
                [0.0, line.length()].map(|s| finder.nearest(line.at(s), 2.4, Some(i)))
            })
            .collect();
        let landings: Vec<[Landing; 2]> = map
            .crossings
            .iter()
            .enumerate()
            .map(|(i, c)| [0, 1].map(|end| land(map, &finder, i, c, end)))
            .collect();
        let mut doors = vec![Vec::new(); lines.len()];
        for (i, ends) in landings.iter().enumerate() {
            for (end, landing) in ends.iter().enumerate() {
                // Only if the other side leads somewhere too.
                if let Some(Then::Walk { walk, s }) = landing.then
                    && ends[1 - end].then.is_some()
                {
                    doors[walk as usize].push((s, i as u32, end));
                }
            }
        }
        let lively = |p: Point| {
            let near = |q: &[f32; 2]| (q[0] - p[0]).hypot(q[1] - p[2]) < LIVELY_M;
            map.lively.iter().any(near)
        };
        let mut pieces = Vec::new();
        for (i, line) in lines.iter().enumerate() {
            let n = (line.length() / PIECE_M).ceil().max(1.0);
            for k in 0..n as usize {
                let (from, to) = (
                    k as f32 * line.length() / n,
                    (k + 1) as f32 * line.length() / n,
                );
                let middle = line.at((from + to) * 0.5);
                let lively = lively(middle);
                let more = if lively { LIVELY } else { 1.0 };
                pieces.push(Piece {
                    middle,
                    lively,
                    wide: map.walks[i].kerb_m >= 4.0,
                    walk: i as u32,
                    from,
                    to,
                    weight: (to - from) * busy(map.walks[i].kerb_m) * more,
                });
            }
        }
        Self {
            settings,
            chance: Chance::new(settings.seed),
            closed,
            doors,
            onward,
            crossings: map.crossings.clone(),
            landings,
            pieces,
            around: Vec::new(),
            around_at: None,
            filled: false,
            late: false,
            night: false,
            now: Moment::default(),
            groups: Vec::new(),
            people: Vec::new(),
            next_id: 0,
            lines,
        }
    }

    /// Adds those who stay somewhere.
    pub fn with_life(mut self, life: &LifeMap) -> Self {
        let finder = Finder::new(&self.lines);
        let groups = life.gatherings.iter();
        self.groups = groups.map(|g| Group::new(g.clone(), &finder)).collect();
        self
    }

    pub fn people(&self) -> impl Iterator<Item = PersonView> + '_ {
        self.people.iter().map(|p| PersonView {
            id: p.id,
            style: p.style,
            at: p.at,
            heading: p.heading,
            speed: p.speed,
            gait: p.gait,
            act: self.act(p),
            role: p.role,
            pose: p.pose,
            lean: p.lean,
            dog: p.dog,
            crossing: matches!(p.leg, Leg::Straight { on_road: true, .. }),
        })
    }

    fn act(&self, p: &Person) -> Act {
        if p.fear_s > 0.0 {
            return match p.speed > 1.2 || p.close_call {
                true if p.speed < 0.6 && p.style >> 17 & 3 == 0 => Act::Angry,
                true => Act::Fleeing,
                false => Act::Waiting,
            };
        }
        if p.free {
            return Act::Walking;
        }
        if let Leg::Stay { group, place } = p.leg
            && p.speed < 0.3
        {
            let company = self.groups[group as usize].gathering.company;
            let host = place == 0;
            match company {
                Company::Table => return Act::Sitting,
                Company::Floor => return Act::Resting,
                Company::Busker if host => return Act::Playing,
                _ if p.rest_s > 0.0 => return Act::Idle,
                Company::Talk => return Act::Talking,
                Company::Seller if host => return Act::Talking,
                Company::Busker | Company::Seller | Company::Guard | Company::Officer => {
                    return Act::Waiting;
                }
                // The wait is long.
                Company::Queue => {
                    return match p.style >> 3 & 3 {
                        0 | 1 => Act::Idle,
                        2 => Act::Talking,
                        _ => Act::Waiting,
                    };
                }
            }
        }
        match p.leg {
            _ if p.rest_s > 0.0 => Act::Idle,
            Leg::Kerb { .. } => Act::Waiting,
            _ => Act::Walking,
        }
    }

    /// Everyone leaves; the next update brings others.
    pub fn clear(&mut self) {
        self.people.clear();
        self.groups.iter_mut().for_each(Group::close);
        self.filled = false;
        self.around_at = None;
    }

    /// The day and the hour, for who is out.
    pub fn set_moment(&mut self, now: Moment) {
        self.late = small_hours(now.hour);
        self.night = now.night;
        self.now = now;
    }

    /// Hour of the day, 0..24, and whether the lamps are on.
    pub fn set_hour(&mut self, hour: f32, night: bool) {
        self.set_moment(Moment::new(self.now.day, hour, night));
    }

    /// Something crashed at `at`: those close to it freeze, others look, and
    /// some take the phone out. Nobody stops in the middle of a crossing.
    pub fn startle(&mut self, at: Point) {
        for person in &mut self.people {
            let away = distance(person.at, at);
            let busy = matches!(person.leg, Leg::Straight { on_road: true, .. });
            if away > HEARD_M || busy {
                continue;
            }
            person.watching = Some(at);
            if away < SCARED_M {
                person.fear_s = person.fear_s.max(SHOCK_S);
            }
            let stay = if self.chance.share() < FILMING {
                self.chance.between(FILMING_S[0], FILMING_S[1])
            } else {
                self.chance.between(0.8, 3.0)
            };
            person.rest_s = person.rest_s.max(stay);
        }
    }

    /// A horn at `at`: heads turn for a moment, and nobody is scared.
    pub fn turn_heads(&mut self, at: Point) {
        for person in &mut self.people {
            let busy = matches!(person.leg, Leg::Straight { on_road: true, .. });
            if busy || person.fear_s > 0.0 || distance(person.at, at) > HORN_M {
                continue;
            }
            // Not all of them bother.
            if self.chance.share() < 0.6 {
                person.watching = Some(at);
                person.rest_s = person.rest_s.max(self.chance.between(0.5, 1.4));
            }
        }
    }

    /// `clock` is the one of the traffic lights. `loose` are the cars physics has, each heading where it slides.
    pub fn update(&mut self, dt: f32, clock: f64, player: &Body, loose: &[Body], cars: &[CarView]) {
        let dt = dt.clamp(0.0, 0.1);
        self.look_around(player);
        self.renew(player);
        self.tend_gatherings(dt, player);
        let leaders: HashMap<u32, _> = self
            .people
            .iter()
            .map(|p| (p.id, (p.at, p.leg, p.rest_s, p.waited_s, p.watching)))
            .collect();
        let places: Vec<Point> = self.people.iter().map(|p| p.at).collect();
        let around: Vec<Coming> = std::iter::once(player)
            .chain(loose)
            .map(Coming::new)
            .collect();
        for i in 0..self.people.len() {
            let mut person = self.people[i].clone();
            match person.with.map(|id| leaders.get(&id)) {
                // A scare took them apart: each goes on alone from there.
                Some(Some((at, ..))) if distance(*at, person.at) > APART_M => person.with = None,
                Some(Some((_, leg, rest, waited, watching))) if person.fear_s <= 0.0 => {
                    (person.leg, person.rest_s) = (*leg, *rest);
                    (person.waited_s, person.watching) = (*waited, *watching);
                }
                Some(None) => person.with = None,
                _ => {}
            }
            let goal = self.plan(&mut person, dt, clock, cars);
            person.fear_s = (person.fear_s - dt).max(0.0);
            if person.fear_s > 0.0 && person.watching.is_none() {
                person.watching = Some(player.at);
            }
            steer::go(&mut person, dt, &goal, &around, &places, i);
            let (shown, amount) = person.pose;
            let act = self.act(&person);
            person.pose = if act == shown {
                (shown, (amount + dt * POSE_IN).min(1.0))
            } else if amount > 0.0 {
                (shown, (amount - dt * POSE_OUT).max(0.0))
            } else {
                (act, 0.0)
            };
            if let Some(dog) = &mut person.dog {
                dog.follow(person.at, person.heading, person.speed, dt);
            }
            self.people[i] = person;
        }
        let groups = &self.groups;
        self.people.retain(|p| match p.leg {
            Leg::Enter { group } => distance(p.at, groups[group as usize].spot(0).at) > 0.1,
            _ => true,
        });
    }

    // --- who is there ---

    fn look_around(&mut self, player: &Body) {
        if self
            .around_at
            .is_some_and(|at| distance(at, player.at) < 25.0)
        {
            return;
        }
        self.around_at = Some(player.at);
        self.around.clear();
        let mut total = 0.0;
        for (i, piece) in self.pieces.iter().enumerate() {
            if distance(piece.middle, player.at) < self.settings.reach_m {
                total += piece.weight;
                self.around.push((i as u32, total));
            }
        }
    }

    fn renew(&mut self, player: &Body) {
        let reach = self.settings.reach_m + 25.0;
        self.people.retain(|p| distance(p.at, player.at) < reach);
        let total = self.around.last().map_or(0.0, |(_, sum)| *sum);
        let wanted = ((total / self.settings.spacing_m.max(2.0)) as usize).min(self.settings.most);
        let tries = if self.filled { 6 } else { wanted * 6 };
        let staying = self.staying();
        for _ in 0..tries {
            if self.people.len() >= wanted + staying {
                break;
            }
            self.arrive(player, total);
        }
        self.filled = true;
    }

    fn arrive(&mut self, player: &Body, total: f32) {
        let pick = self.chance.share() * total;
        let found = self.around.partition_point(|(_, sum)| *sum < pick);
        let Some((index, _)) = self.around.get(found).copied() else {
            return;
        };
        let piece = &self.pieces[index as usize];
        let (walk, s) = (piece.walk, self.chance.between(piece.from, piece.to));
        let (lively, wide) = (piece.lively, piece.wide);
        let idle = if lively { STANDING_ABOUT } else { 0.13 };
        let at = self.lines[walk as usize].at(s);
        let away = distance(at, player.at);
        let ahead = dot(direction(player.at, at), player.heading) > 0.5;
        let hidden = match (self.filled, ahead) {
            (false, _) => 7.0,
            (true, true) => 95.0,
            (true, false) => 45.0,
        };
        if away < hidden || self.people.iter().any(|p| distance(p.at, at) < 1.3) {
            return;
        }
        let way = if self.chance.share() < 0.5 { 1.0 } else { -1.0 };
        let role = self.role_at(lively, wide);
        let leader = self.join(Leg::Along { walk, s, way }, at, None);
        self.dress(leader, role);
        if role == Role::Casual && !lively && self.chance.share() < WITH_DOG {
            let one = &mut self.people[leader];
            one.heading = self.lines[walk as usize].heading(s).map(|v| v * way);
            one.dog = Some(Dog::beside(at, one.heading));
            return;
        }
        if role == Role::Runner {
            return;
        }
        if self.chance.share() < idle {
            self.people[leader].rest_s = self.chance.between(8.0, 45.0);
        }
        if self.chance.share() < 0.16 {
            let (id, pace) = (self.people[leader].id, self.people[leader].pace);
            let friend = self.join(Leg::Along { walk, s, way }, at, Some(id));
            self.people[friend].pace = pace;
            self.dress(friend, role);
        }
    }

    fn join(&mut self, leg: Leg, at: Point, with: Option<u32>) -> usize {
        self.next_id = self.next_id.wrapping_add(1);
        let pace = self.chance.between(1.05, 1.65);
        self.people.push(Person {
            id: self.next_id,
            style: self.chance.next() as u32,
            pace,
            leg,
            with,
            aside: KEEP_RIGHT_M,
            role: Role::Casual,
            free: false,
            vel: [0.0; 2],
            spin: 0.0,
            lean: [0.0; 2],
            away: [0.0; 2],
            close_call: false,
            behind_m: 0.0,
            astray_m: 0.0,
            pose: (Act::Walking, 0.0),
            dog: None,
            at,
            heading: [0.0, 1.0],
            speed: pace,
            gait: self.chance.share(),
            rest_s: 0.0,
            waited_s: 0.0,
            fear_s: 0.0,
            watching: None,
        });
        self.people.len() - 1
    }

    /// Who one meets there at this hour.
    fn role_at(&mut self, lively: bool, wide: bool) -> Role {
        // Office, runner, party, courier, sweeper.
        let odds = match (self.night, lively, wide) {
            (true, true, _) => [0.05, 0.0, 0.52, 0.05, 0.0],
            (true, false, true) => [0.16, 0.05, 0.10, 0.05, 0.03],
            (true, false, false) => [0.06, 0.04, 0.08, 0.05, 0.0],
            (false, _, true) => [0.36, 0.05, 0.0, 0.05, 0.04],
            (false, _, false) => [0.10, 0.05, 0.0, 0.04, 0.03],
        };
        let roles = [
            Role::Office,
            Role::Runner,
            Role::Party,
            Role::Courier,
            Role::Sweeper,
        ];
        let mut left = self.chance.share();
        for (role, odds) in roles.into_iter().zip(odds) {
            left -= odds;
            if left < 0.0 {
                return role;
            }
        }
        Role::Casual
    }

    fn dress(&mut self, person: usize, role: Role) {
        let pace = match role {
            Role::Runner => self.chance.between(2.5, 3.1),
            Role::Office => self.chance.between(1.3, 1.8),
            Role::Sweeper => self.chance.between(0.7, 1.0),
            _ => self.people[person].pace,
        };
        self.people[person].role = role;
        self.people[person].pace = pace;
    }

    // --- what each of them does ---

    /// Moves their plans on and tells where those put them.
    fn plan(&mut self, person: &mut Person, dt: f32, clock: f64, cars: &[CarView]) -> Goal {
        let still = person.rest_s > 0.0 || person.fear_s > 0.0;
        person.rest_s = (person.rest_s - dt).max(0.0);
        let pace = if still { 0.0 } else { person.pace };
        // The line waits for whoever had to leave it.
        let step = match person.free {
            true if person.behind_m > BEHIND_M => 0.0,
            true => pace * dt * steer::LAG,
            false => pace * dt,
        };
        let (at, mut way) = match &mut person.leg {
            Leg::Along { walk, s, way } => {
                let line = &self.lines[*walk as usize];
                let before = *s;
                *s += step * *way;
                let length = line.length();
                if self.closed[*walk as usize] {
                    *s = s.rem_euclid(length);
                }
                let heading = line.heading(s.clamp(0.0, length)).map(|v| v * *way);
                let (walk, now, way) = (*walk, *s, *way);
                let at = line.at(now.clamp(0.0, length));
                if now < 0.0 || now > length {
                    person.leg = self.turn_or_go_on(walk, way);
                } else if let Some((crossing, end)) = self.door(walk, before, now) {
                    person.leg = Leg::Straight {
                        from: at,
                        to: self.crossings[crossing as usize].ends[end],
                        done: 0.0,
                        on_road: false,
                        then: Then::Kerb { crossing, end },
                    };
                    person.waited_s = 0.0;
                }
                (at, heading)
            }
            Leg::Straight {
                from,
                to,
                done,
                then,
                ..
            } => {
                // Nobody dawdles in front of the cars.
                *done += step * 1.12;
                let length = distance(*from, *to).max(0.01);
                let at = lerp(*from, *to, (*done / length).min(1.0));
                let heading = direction(*from, *to);
                if *done >= length {
                    person.leg = match *then {
                        Then::Walk { walk, s } => {
                            let way = if self.chance.share() < 0.5 { 1.0 } else { -1.0 };
                            Leg::Along { walk, s, way }
                        }
                        Then::Kerb { crossing, end } => Leg::Kerb { crossing, end },
                    };
                }
                (at, heading)
            }
            Leg::Kerb { crossing, end } => {
                let (crossing, end) = (*crossing, *end);
                let c = self.crossings[crossing as usize];
                let (from, to) = (c.ends[end], c.ends[1 - end]);
                person.waited_s += dt;
                if !still && self.may_cross(&c, person, clock, cars) {
                    if let Some(then) = self.landings[crossing as usize][1 - end].then {
                        person.leg = Leg::Straight {
                            from,
                            to,
                            done: 0.0,
                            on_road: true,
                            then,
                        };
                    }
                } else if person.waited_s > 50.0
                    && let Some(Then::Walk { walk, s }) = self.landings[crossing as usize][end].then
                {
                    person.leg = Leg::Along { walk, s, way: 1.0 };
                }
                (from, direction(from, to))
            }
            Leg::Stay { group, place } => {
                let spot = self.groups[*group as usize].spot(*place);
                (spot.at, spot.heading)
            }
            Leg::Enter { group } => {
                let door = self.groups[*group as usize].spot(0);
                (door.at, door.heading.map(|v| -v))
            }
        };
        let line_way = way;
        let waiting = matches!(person.leg, Leg::Kerb { .. });
        let stays = person.leg.stays();
        // Someone with a place walks only to get there.
        let away = distance(person.at, at);
        if stays && person.fear_s <= 0.0 && away > 0.15 {
            way = direction(person.at, at);
        }
        let goal = if still || waiting || stays && away < 0.1 {
            0.0
        } else if stays {
            STROLL
        } else {
            pace
        };
        if person.rest_s <= 0.0 && person.fear_s <= 0.0 {
            person.watching = None;
        }
        // Whoever waits spreads along the kerb instead of standing in a pile.
        let spread = (person.style % 64) as f32 / 63.0 * 2.6 - 1.3;
        let own = match person.leg {
            Leg::Along { .. } => KEEP_RIGHT_M,
            Leg::Stay { .. } | Leg::Enter { .. } => 0.0,
            _ => spread,
        };
        let own = if person.with.is_some() {
            own - 0.62
        } else {
            own
        };
        person.aside += (own - person.aside) * (dt * 1.4).min(1.0);
        let side = right(line_way);
        Goal {
            at: [
                at[0] + side[0] * person.aside,
                at[1],
                at[2] + side[1] * person.aside,
            ],
            way: line_way,
            look: way,
            pace: goal,
            stays,
        }
    }

    /// At the end of a line: the one beside it, or back.
    fn turn_or_go_on(&mut self, walk: u32, way: f32) -> Leg {
        let line = &self.lines[walk as usize];
        let end = usize::from(way > 0.0);
        let here = if way > 0.0 { line.length() } else { 0.0 };
        if let Some((next, s)) = self.onward[walk as usize][end] {
            let other = &self.lines[next as usize];
            let along = dot(other.heading(s), line.heading(here).map(|v| v * way));
            let ahead = if along > 0.0 { other.length() - s } else { s };
            if along.abs() > 0.6 && ahead > 8.0 {
                return Leg::Along {
                    walk: next,
                    s,
                    way: along.signum(),
                };
            }
        }
        Leg::Along {
            walk,
            s: here,
            way: -way,
        }
    }

    /// A crossing passed in this step and chosen.
    fn door(&mut self, walk: u32, from: f32, to: f32) -> Option<(u32, usize)> {
        let (low, high) = (from.min(to), from.max(to));
        let (_, crossing, end) = self.doors[walk as usize]
            .iter()
            .find(|(s, ..)| *s >= low && *s < high && high - low < 1.0)?;
        (self.chance.share() < 0.4).then_some((*crossing, *end))
    }

    fn may_cross(&self, c: &Crossing, person: &Person, clock: f64, cars: &[CarView]) -> bool {
        let length = distance(c.ends[0], c.ends[1]);
        let needed = length / (person.pace * 1.12) + 1.0;
        // Everyone starts at their own time.
        let slow = (person.style >> 6 & 15) as f32 * 0.09;
        // Blinking lights are no lights.
        let light = c.cars.filter(|p| !(self.late && p.timing.sleeps));
        if let Some(phase) = light {
            let left = phase.red_left(clock, false);
            return left > needed && person.waited_s > 0.3 + slow;
        }
        let middle = lerp(c.ends[0], c.ends[1], 0.5);
        person.waited_s > 0.8 + slow
            && cars.iter().all(|car| {
                let to = [middle[0] - car.pose.front[0], middle[2] - car.pose.front[2]];
                let ahead = dot(to, car.pose.heading());
                car.speed < 0.5 || ahead < 0.0 || to[0].hypot(to[1]) > 8.0 + car.speed * needed
            })
    }
}

/// Where someone arriving at `end` of a crossing goes next.
fn land(map: &WalkMap, finder: &Finder, own: usize, c: &Crossing, end: usize) -> Landing {
    let at = c.ends[end];
    if let Some((walk, s)) = finder.nearest(at, JOIN_M, None) {
        return Landing {
            then: Some(Then::Walk { walk, s }),
        };
    }
    let way = direction(c.ends[1 - end], at);
    let next = map
        .crossings
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != own)
        .flat_map(|(i, o)| [0, 1].map(|k| (i, k, o.ends[k], o.ends[1 - k])))
        .filter(|(_, _, near, far)| {
            distance(at, *near) < MEDIAN_M
                && dot(direction(*near, *far), way) > 0.7
                && (distance(at, *near) < 1.0 || dot(direction(at, *near), way) > 0.5)
        })
        .min_by(|a, b| distance(at, a.2).total_cmp(&distance(at, b.2)));
    Landing {
        then: next.map(|(i, end, ..)| Then::Kerb {
            crossing: i as u32,
            end,
        }),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::lanes::tests::phase;
    use dc_world::Walk;

    /// Two sidewalks along x with a crossing between them at x = 0.
    pub fn street(light: Option<bool>) -> WalkMap {
        let line = |z: f32, kerb_m| Walk {
            points: (-10..=10).map(|k| [k as f32 * 10.0, 0.15, z]).collect(),
            kerb_m,
        };
        WalkMap {
            walks: vec![line(-8.0, 5.0), line(8.0, 5.0)],
            crossings: vec![Crossing {
                ends: [[0.0, 0.15, -6.9], [0.0, 0.15, 6.9]],
                half_width_m: 2.0,
                cars: light.map(phase),
            }],
            lively: Vec::new(),
        }
    }

    #[test]
    fn the_street_of_the_bars_has_more_people_and_more_of_them_stand_about() {
        let quiet = street(None);
        let lively = WalkMap {
            lively: (-10..=10).map(|k| [k as f32 * 10.0, 0.0]).collect(),
            ..quiet.clone()
        };
        let [few, many] = [quiet, lively].map(|map| {
            let mut people = People::new(&map, CrowdSettings::default());
            people.update(0.1, 0.0, &PARKED, &[], &[]);
            let idle = people.people().filter(|p| p.act == Act::Idle).count();
            [people.people().count(), idle]
        });
        assert!(many[0] * 2 > few[0] * 3, "{few:?} {many:?}");
        assert!(many[1] > 3 * few[1], "{few:?} {many:?}");
    }

    pub const PARKED: Body = Body {
        at: [0.0, 0.0, 40.0],
        heading: [1.0, 0.0],
        speed: 0.0,
        slide: 0.0,
        turn: 0.0,
    };

    pub fn run(
        people: &mut People,
        seconds: f32,
        player: &Body,
        mut each: impl FnMut(&People, f64),
    ) {
        for k in 0..(seconds * 60.0) as usize {
            let clock = k as f64 / 60.0;
            people.update(1.0 / 60.0, clock, player, &[], &[]);
            each(people, clock);
        }
    }

    #[test]
    fn people_fill_both_sidewalks_and_cross_only_on_red() {
        let mut people = People::new(&street(Some(false)), CrowdSettings::default());
        let (mut crossed, mut seen) = (0, 0);
        run(&mut people, 180.0, &PARKED, |p, clock| {
            for one in p.people() {
                seen += 1;
                let on_road = one.at[2].abs() < 5.4;
                assert!(!on_road || one.crossing, "{one:?} strolls on the road");
                if on_road {
                    crossed += 1;
                    assert!(
                        phase(false).red_left(clock, false) > 0.0,
                        "{one:?} at {clock:.1} s"
                    );
                }
            }
        });
        assert!(seen > 100_000, "{seen}");
        assert!(crossed > 1_000, "nobody crosses");
    }

    #[test]
    fn nobody_moves_faster_than_a_run_nor_jumps() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        let mut before: HashMap<u32, Point> = HashMap::new();
        run(&mut people, 60.0, &PARKED, |p, _| {
            for one in p.people() {
                if let Some(old) = before.insert(one.id, one.at) {
                    let moved = distance(old, one.at) * 60.0;
                    let most = if one.role == Role::Runner { 4.4 } else { 3.2 };
                    assert!(moved < most, "{moved:.1} m/s: {one:?}");
                }
            }
        });
    }

    #[test]
    fn the_player_never_runs_anybody_over() {
        // Down the middle of a sidewalk at 70 km/h.
        let mut people = People::new(&street(None), CrowdSettings::default());
        run(&mut people, 2.0, &PARKED, |_, _| {});
        let mut car = Body {
            // Before the first of them: nobody can leap from under a car
            // that was not there a moment ago.
            at: [-130.0, 0.15, -8.0],
            heading: [1.0, 0.0],
            speed: 19.4,
            slide: 0.0,
            turn: 0.0,
        };
        let mut scared = 0;
        for k in 0..600 {
            car.at[0] += car.speed / 60.0;
            people.update(1.0 / 60.0, f64::from(k) / 60.0, &car, &[], &[]);
            for one in people.people() {
                let to = [one.at[0] - car.at[0], one.at[2] - car.at[2]];
                scared += usize::from(one.act == Act::Fleeing);
                assert!(
                    to[0].abs() > 1.95 || to[1].abs() > 0.83,
                    "ran over {one:?} at {car:?}"
                );
            }
        }
        assert!(scared > 0);
    }

    #[test]
    fn people_walk_around_a_car_left_on_the_sidewalk() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        let car = Body {
            at: [20.0, 0.15, -8.0],
            heading: [0.96, 0.28],
            speed: 0.0,
            slide: 0.0,
            turn: 0.0,
        };
        let mut before: HashMap<u32, PersonView> = HashMap::new();
        let mut passed = std::collections::HashSet::new();
        let (mut steps, mut slides) = (0, 0);
        for k in 0..60 * 90 {
            people.update(1.0 / 60.0, f64::from(k) / 60.0, &car, &[], &[]);
            for one in people.people() {
                let to = [one.at[0] - car.at[0], one.at[2] - car.at[2]];
                let along = dot(to, car.heading);
                let across = dot(to, right(car.heading));
                if k > 120 {
                    let inside = along.abs() < 2.0 && across.abs() < 0.8;
                    assert!(!inside, "{one:?} is in the car");
                }
                if let Some(old) = before.insert(one.id, one)
                    && k > 120
                {
                    let moved = distance(old.at, one.at) * 60.0;
                    // Turning back at the end of the street is another matter.
                    let still = one.speed < 0.5 || one.at[0].abs() > 90.0;
                    assert!(moved < 4.4, "{moved:.1} m/s: {one:?}");
                    steps += 1;
                    slides += usize::from((moved - one.speed).abs() > 0.9 && !still);
                    let turned = dot(old.heading, one.heading);
                    assert!(turned > 0.96, "snaps {turned}: {one:?}");
                    if (old.at[0] - car.at[0]) * to[0] < 0.0 && one.at[2] < 0.0 {
                        passed.insert(one.id);
                    }
                }
            }
        }
        // The feet take a few frames to stop.
        assert!(slides * 200 < steps, "{slides} of {steps}");
        assert!(passed.len() > 12, "only {} got past", passed.len());
    }

    #[test]
    fn whoever_runs_from_a_car_really_moves_and_then_walks_back() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        run(&mut people, 2.0, &PARKED, |_, _| {});
        let mut car = Body {
            at: [-95.0, 0.15, -7.4],
            heading: [1.0, 0.0],
            speed: 16.0,
            slide: 0.0,
            turn: 0.0,
        };
        let mut before: HashMap<u32, PersonView> = HashMap::new();
        let (mut ran, mut in_place) = (0, 0);
        for k in 0..60 * 11 {
            car.at[0] += car.speed / 60.0;
            people.update(1.0 / 60.0, f64::from(k) / 60.0, &car, &[], &[]);
            for one in people.people() {
                if let Some(old) = before.insert(one.id, one)
                    && one.act == Act::Fleeing
                    && one.speed > 2.0
                {
                    let moved = distance(old.at, one.at) * 60.0;
                    ran += 1;
                    in_place += usize::from(moved < one.speed * 0.5);
                    assert!(moved < 12.0, "{moved:.1} m/s: {one:?}");
                }
            }
        }
        assert!(ran > 200 && in_place * 50 < ran, "{in_place} of {ran}");
        car.at = PARKED.at;
        car.speed = 0.0;
        run(&mut people, 9.0, &car, |_, _| {});
        let lost = people.people.iter().filter(|p| p.free).count();
        assert_eq!(lost, 0, "still off their line");
    }

    #[test]
    fn a_scare_that_parts_two_friends_does_not_put_them_back_together() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        run(&mut people, 1.0, &PARKED, |_, _| {});
        let Some(friend) = people.people.iter().position(|p| p.with.is_some()) else {
            panic!("nobody walks with somebody")
        };
        // Everything of theirs is 15 m further on.
        let one = &mut people.people[friend];
        let Leg::Along { s, .. } = &mut one.leg else {
            panic!("{one:?} walks")
        };
        let ahead = if *s > 100.0 { -15.0 } else { 15.0 };
        *s += ahead;
        one.at[0] += ahead;
        let (id, mut at) = (one.id, one.at);
        run(&mut people, 5.0, &PARKED, |p, _| {
            if let Some(one) = p.people().find(|p| p.id == id) {
                let moved = distance(at, one.at) * 60.0;
                assert!(moved < 3.2, "{moved:.1} m/s: {one:?}");
                at = one.at;
            }
        });
    }

    #[test]
    fn dogs_keep_close_to_their_owners() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        let mut dogs = 0;
        run(&mut people, 60.0, &PARKED, |p, _| {
            for one in p.people() {
                if let Some(dog) = one.dog {
                    dogs += 1;
                    let far = distance(dog.at, one.at);
                    assert!((0.25..1.5).contains(&far), "{far}: {one:?}");
                }
            }
        });
        assert!(dogs > 1000, "{dogs}");
    }

    #[test]
    fn a_crash_turns_heads_and_then_life_goes_on() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        run(&mut people, 3.0, &PARKED, |_, _| {});
        let spot = [0.0, 0.0, -5.0];
        people.startle(spot);
        run(&mut people, 1.0, &PARKED, |_, _| {});
        let mut looking = 0;
        for one in people.people().filter(|p| !p.crossing) {
            if distance(one.at, spot) < SCARED_M {
                assert!(dot(direction(one.at, spot), one.heading) > 0.9, "{one:?}");
                assert_ne!(one.act, Act::Walking);
                looking += 1;
            }
        }
        assert!(looking > 0);
        run(&mut people, 25.0, &PARKED, |_, _| {});
        let walking = people.people().filter(|p| p.act == Act::Walking).count();
        assert!(walking * 2 > people.people().count(), "{walking} walking");
    }

    #[test]
    fn a_car_sent_sliding_does_not_run_anybody_over_either() {
        let mut people = People::new(&street(None), CrowdSettings::default());
        run(&mut people, 2.0, &PARKED, |_, _| {});
        let mut car = Body {
            at: [-60.0, 0.15, -8.0],
            heading: [1.0, 0.0],
            speed: 12.0,
            slide: 0.0,
            turn: 0.0,
        };
        for k in 0..480 {
            car.at[0] += car.speed / 60.0;
            people.update(1.0 / 60.0, f64::from(k) / 60.0, &PARKED, &[car], &[]);
            for one in people.people() {
                let to = [one.at[0] - car.at[0], one.at[2] - car.at[2]];
                assert!(to[0].abs() > 1.95 || to[1].abs() > 0.83, "{one:?} {car:?}");
            }
        }
    }

    #[test]
    fn a_median_joins_two_crossings_into_one_way_over() {
        let mut map = street(Some(true));
        map.crossings = vec![
            Crossing {
                ends: [[0.0, 0.15, -6.9], [0.0, 0.15, -1.0]],
                half_width_m: 2.0,
                cars: Some(phase(true)),
            },
            Crossing {
                ends: [[1.0, 0.15, 1.0], [1.0, 0.15, 6.9]],
                half_width_m: 2.0,
                cars: Some(phase(true)),
            },
        ];
        let people = People::new(&map, CrowdSettings::default());
        assert_eq!(
            people.landings[0][1].then,
            Some(Then::Kerb {
                crossing: 1,
                end: 0
            })
        );
        assert_eq!(
            people.landings[1][0].then,
            Some(Then::Kerb {
                crossing: 0,
                end: 1
            })
        );
        assert_eq!(people.doors.iter().map(Vec::len).sum::<usize>(), 2);
    }
}
