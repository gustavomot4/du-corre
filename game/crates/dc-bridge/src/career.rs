//! `DcCareer`: the view model of the career. It hands the streets and the car
//! to `dc_career`, and turns what comes back into dictionaries and events;
//! every rule lives over there.

use dc_career::{
    Arrest, CarState, Career, Cargo, Course, DeliveryEvent, DeliveryOffer, DeliveryRun, Dispatch,
    LICENCE_LIMIT, Medal, Period, Purchase, RaceEvent, RaceOffer, RaceRun, Repair, Rival,
    StreetRacer, TrackDay, TrackEvent, Weather, reais,
};
use dc_tuning::Fleet;
use dc_vehicle::{Route, SpeedPlan};
use dc_world::Stop;
use godot::prelude::*;

use crate::car::{DcCar, to_core};
use crate::garage::DcGarage;
use crate::world::DcWorld;

/// The jobs on offer are drawn again after the car has gone this far.
const NEIGHBOURHOOD_M: f32 = 900.0;

/// A race being driven, or about to be.
struct Racing {
    offer: RaceOffer,
    route: Route,
    run: RaceRun,
    player_m: f32,
    rival_m: f32,
}

/// What was drawn, when and where.
#[derive(Default)]
struct Offers {
    drawn: Option<(u64, Vector3)>,
    deliveries: Vec<DeliveryOffer>,
    races: Vec<RaceOffer>,
}

#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct DcCareer {
    life: Career,
    cargos: Vec<Cargo>,
    rivals: Vec<Rival>,
    /// Those who drive around the city and race on the spot.
    racers: Vec<StreetRacer>,
    /// Where a car can stop, worked out from the first map seen.
    dispatch: Option<Dispatch>,
    /// Where the cars meet at night, x and z. Not finite without such a place.
    meeting: Vector2,
    offers: Offers,
    delivery: Option<DeliveryRun>,
    racing: Option<Racing>,
    track: Option<TrackDay>,
    base: Base<RefCounted>,
}

#[godot_api]
impl IRefCounted for DcCareer {
    fn init(base: Base<RefCounted>) -> Self {
        let cargos = Cargo::shipped().inspect_err(|e| godot_error!("DcCareer: {e}"));
        let rivals = Rival::shipped().inspect_err(|e| godot_error!("DcCareer: {e}"));
        let racers = StreetRacer::shipped().inspect_err(|e| godot_error!("DcCareer: {e}"));
        Self {
            life: Career::default(),
            cargos: cargos.unwrap_or_default(),
            rivals: rivals.unwrap_or_default(),
            racers: racers.unwrap_or_default(),
            dispatch: None,
            meeting: Vector2::INF,
            offers: Offers::default(),
            delivery: None,
            racing: None,
            track: None,
            base,
        }
    }
}

#[godot_api]
impl DcCareer {
    /// Money, respect, belongings or the time of day are different now.
    #[signal]
    fn changed();

    /// `{balance_cents, respect, licence, licence_limit, day, clock, hour, night, weather, deliveries,
    /// best_lap_s, track_open}`. `clock` is text, `hour` the same as a number,
    /// `weather` one of "dry", "damp" and "wet", `best_lap_s` zero without a lap.
    #[func]
    fn status(&self) -> VarDictionary {
        let clock = self.life.clock_min();
        let weather = match self.life.weather() {
            Weather::Dry => "dry",
            Weather::Damp => "damp",
            Weather::Rain => "wet",
        };
        vdict! {
            "balance_cents" => self.life.balance_cents(),
            "respect" => i64::from(self.life.respect()),
            "licence" => i64::from(self.life.licence()),
            "licence_limit" => i64::from(LICENCE_LIMIT),
            "day" => i64::from(self.life.day()),
            "clock" => format!("{:02}:{:02}", clock / 60, clock % 60).as_str(),
            "hour" => f64::from(clock) / 60.0,
            "night" => self.life.period() == Period::Night,
            "weather" => weather,
            "deliveries" => i64::from(self.life.deliveries()),
            "best_lap_s" => self.life.best_lap_s().unwrap_or(0.0),
            "track_open" => self.life.track_is_open(),
        }
    }

    /// Cents as they are written in the game.
    #[func]
    fn money(cents: i64) -> GString {
        GString::from(reais(cents).as_str())
    }

    /// Sleeps until nightfall, or until morning.
    #[func]
    fn wait(&mut self) {
        self.life.wait();
        self.signals().changed().emit();
    }

    // --- Cars

    /// How the player stands with a car: `{owned, cents, swap, yard_cents}`.
    /// `cents` is what it costs now, `swap` whether it takes the place of the first
    /// one, and `yard_cents` what the yard asks for it, zero if it is not there.
    #[func]
    fn car(&self, garage: Gd<DcGarage>, id: GString) -> VarDictionary {
        let garage = garage.bind();
        let id = id.to_string();
        let Some(model) = garage.model(&id) else {
            return VarDictionary::new();
        };
        vdict! {
            "owned" => self.life.owns_car(&id),
            "cents" => self.life.car_cents(model),
            "swap" => self.life.is_a_swap(model),
            "yard_cents" => self.life.yard_cents(&id).unwrap_or(0),
        }
    }

    /// Pays for a car, or for the yard to give it back. Returns the cents that are
    /// missing; zero means it is waiting in the garage (`DcGarage.drive`).
    #[func]
    fn take_car(&mut self, garage: Gd<DcGarage>, id: GString) -> i64 {
        let id = id.to_string();
        let Some(model) = garage.bind().model(&id).cloned() else {
            return i64::MAX;
        };
        for done in [self.life.buy_car(&model), self.life.free_car(&id)] {
            if let Purchase::Short(cents) = done {
                return cents;
            }
        }
        self.signals().changed().emit();
        0
    }

    // --- Shop

    #[func]
    fn owns_part(&self, id: GString) -> bool {
        id.is_empty() || self.life.owns_part(&id.to_string())
    }

    /// Pays for a part if the player does not have it yet. Returns the cents
    /// that are missing; zero means it is theirs.
    #[func]
    fn buy_part(&mut self, garage: Gd<DcGarage>, id: GString) -> i64 {
        if id.is_empty() {
            return 0;
        }
        let garage = garage.bind();
        let Some(part) = garage.part(&id.to_string()) else {
            godot_error!("DcCareer: no part called {id}");
            return i64::MAX;
        };
        let done = self.life.buy_part(part);
        drop(garage);
        self.settle(done)
    }

    /// What the workshop asks for `mechanical` or `bodywork`, in cents.
    #[func]
    fn repair_cents(garage: Gd<DcGarage>, what: GString) -> i64 {
        let garage = garage.bind();
        garage
            .damage()
            .zip(repair_of(&what))
            .map_or(0, |(damage, repair)| Career::repair_cents(damage, repair))
    }

    /// As `buy_part`, for a repair. `DcGarage.repair` does it.
    #[func]
    fn pay_repair(&mut self, garage: Gd<DcGarage>, what: GString) -> i64 {
        let damage = garage.bind().damage().cloned();
        let Some((damage, repair)) = damage.zip(repair_of(&what)) else {
            return i64::MAX;
        };
        let done = self.life.pay_repair(&damage, repair);
        self.settle(done)
    }

    #[func]
    fn owns_paint(&self, id: GString) -> bool {
        self.life.owns_paint(&id.to_string())
    }

    #[func]
    fn paint_cents() -> i64 {
        Career::paint_cents()
    }

    /// As `buy_part`, for a colour.
    #[func]
    fn buy_paint(&mut self, id: GString) -> i64 {
        let done = self.life.buy_paint(&id.to_string());
        self.settle(done)
    }

    // --- Offers

    /// Finds today's jobs for a car at `at` facing `heading`: `{cargo, from,
    /// about, kind, kg, pay_cents, tip_cents, deadline_s, length_m, pickup,
    /// drop, at}`: `pickup` and `drop` are names of streets, `at` where the first
    /// one is, (x, z). The list stays the same until something is finished or
    /// the car goes somewhere else.
    #[func]
    fn deliveries(
        &mut self,
        world: Gd<DcWorld>,
        at: Vector3,
        heading: Vector3,
    ) -> Array<VarDictionary> {
        self.look_around(&world.bind(), at, heading);
        self.offers.deliveries.iter().map(describe_job).collect()
    }

    /// Who races tonight: `{name, talk, stake_cents, length_m, again, street,
    /// finish, at}`, with the start at `at`, (x, z). Empty by daylight.
    #[func]
    fn races(&mut self, world: Gd<DcWorld>, at: Vector3, heading: Vector3) -> Array<VarDictionary> {
        self.look_around(&world.bind(), at, heading);
        self.offers.races.iter().map(describe_race).collect()
    }

    /// Tonight's races leave from around this place, where the cars meet.
    #[func]
    fn meet_at(&mut self, at: Vector3) {
        self.meeting = Vector2::new(at.x, at.z);
    }

    /// Everybody who races, from the easiest to the hardest: `{id, name, car, paint,
    /// tints, parts}`, for whoever shows their cars.
    #[func]
    fn cast(&self) -> Array<VarDictionary> {
        self.rivals
            .iter()
            .map(|r| {
                vdict! {
                    "id" => r.id.as_str(),
                    "name" => r.name.as_str(),
                    "car" => r.car.as_str(),
                    "paint" => r.paint.as_str(),
                    "tints" => &tints_of(r),
                    "parts" => &parts_of(r),
                }
            })
            .collect()
    }

    /// Those who drive around the city, as `cast` and with `{level, look, talk, pace,
    /// stake_cents, again}`: `look` is what the style of the car is called, `again`
    /// whether the player beat them before.
    #[func]
    fn street_cast(&self) -> Array<VarDictionary> {
        let racers = self.racers.iter().map(|racer| {
            let rival = racer.as_rival(true);
            vdict! {
                "id" => racer.id.as_str(),
                "name" => racer.name.as_str(),
                "level" => i64::from(racer.level),
                "look" => racer.look.as_str(),
                "talk" => racer.talk.as_str(),
                "pace" => racer.pace,
                "stake_cents" => rival.stake_cents(),
                "again" => self.life.has_beaten(&rival),
                "car" => racer.car.as_str(),
                "paint" => racer.paint.as_str(),
                "tints" => &tints_of(&rival),
                "parts" => &parts_of(&rival),
            }
        });
        racers.collect()
    }

    /// The next rival, while the player lacks the respect: `{name, respect}`.
    #[func]
    fn out_of_reach(&self) -> VarDictionary {
        self.life
            .out_of_reach(&self.rivals)
            .map_or_else(VarDictionary::new, |r| {
                vdict! { "name" => r.name.as_str(), "respect" => i64::from(r.respect) }
            })
    }

    /// The drive to where the player is expected now: a pickup, a drop or the
    /// start of a race. Empty when nobody waits, or no street leads there.
    #[func]
    fn way(&self, world: Gd<DcWorld>, at: Vector3, heading: Vector3) -> PackedVector3Array {
        let race = self.racing.as_ref().map(|r| &r.offer.course.start);
        let Some(stop) = self.delivery.as_ref().map(DeliveryRun::target).or(race) else {
            return PackedVector3Array::new();
        };
        let world = world.bind();
        let drive = world
            .graph()
            .reach([at.x, at.z], [heading.x, heading.z])
            .and_then(|reach| reach.drive_to(stop));
        drive.map_or_else(PackedVector3Array::new, |d| {
            d.points.iter().map(point).collect()
        })
    }

    /// What an offer looks like on the map: `{approach, way}`, the drive to
    /// where it starts and the one it pays for.
    #[func]
    fn preview(
        &self,
        world: Gd<DcWorld>,
        at: Vector3,
        heading: Vector3,
        is_race: bool,
        index: i64,
    ) -> VarDictionary {
        let line =
            |points: &[[f32; 3]]| -> PackedVector3Array { points.iter().map(point).collect() };
        let Ok(index) = usize::try_from(index) else {
            return VarDictionary::new();
        };
        let world = world.bind();
        let to = |from: [f32; 2], heading: [f32; 2], stop: &Stop| {
            let reach = world.graph().reach(from, heading)?;
            Some(reach.drive_to(stop)?.points)
        };
        let from = [at.x, at.z];
        let facing = [heading.x, heading.z];
        let found = if is_race {
            self.offers.races.get(index).and_then(|race| {
                let course = &race.course;
                Some((
                    to(from, facing, &course.start)?,
                    course.drive.points.clone(),
                ))
            })
        } else {
            self.offers.deliveries.get(index).and_then(|job| {
                let (pickup, drop) = (&job.trip.pickup, &job.trip.drop);
                let paid = to([pickup.at[0], pickup.at[2]], pickup.heading, drop)?;
                Some((to(from, facing, pickup)?, paid))
            })
        };
        found.map_or_else(VarDictionary::new, |(approach, way)| {
            vdict! { "approach" => &line(&approach), "way" => &line(&way) }
        })
    }

    // --- Delivery

    #[func]
    fn take_delivery(&mut self, index: i64) -> bool {
        let offer = usize::try_from(index)
            .ok()
            .and_then(|i| self.offers.deliveries.get(i));
        self.delivery = offer.cloned().map(DeliveryRun::new);
        self.delivery.is_some()
    }

    /// Forgets the job. It costs the time it takes, and nothing else.
    /// How much of the loading or unloading is done, 0..1.
    #[func]
    fn handling(&self) -> f64 {
        self.delivery
            .as_ref()
            .map_or(0.0, |run| f64::from(run.handling()))
    }

    #[func]
    fn drop_delivery(&mut self) {
        if self.delivery.take().is_some() {
            self.life.finish_delivery(None);
            self.signals().changed().emit();
        }
    }

    /// The job under way, or empty: what `deliveries` says of it and `{loaded,
    /// left_s, condition, delicate, handling, target, street}`.
    #[func]
    fn delivery(&self) -> VarDictionary {
        let Some(run) = &self.delivery else {
            return VarDictionary::new();
        };
        let mut out = describe_job(&run.offer);
        out.extend_dictionary(
            &vdict! {
                "loaded" => run.is_loaded(),
                "left_s" => run.left_s(),
                "condition" => run.condition(),
                "delicate" => run.is_delicate(),
                "handling" => run.handling(),
                "target" => place(run.target()),
                "street" => run.target().street.as_str(),
            },
            true,
        );
        out
    }

    /// Moves the job along. Returns empty, or `{event}` with "loaded",
    /// "ruined", "gave_up" or "delivered"; the last one with `{pay_cents,
    /// tip_cents, late}`.
    #[func]
    fn step_delivery(&mut self, car: Gd<DcCar>, delta: f64) -> VarDictionary {
        let Some(run) = self.delivery.as_mut() else {
            return VarDictionary::new();
        };
        let Some(event) = run.update(&state_of(&car), delta as f32) else {
            return VarDictionary::new();
        };
        let (name, receipt) = match event {
            DeliveryEvent::Loaded => return vdict! { "event" => "loaded" },
            DeliveryEvent::Ruined => ("ruined", None),
            DeliveryEvent::GaveUp => ("gave_up", None),
            DeliveryEvent::Delivered(receipt) => ("delivered", Some(receipt)),
        };
        self.delivery = None;
        self.life.finish_delivery(receipt.as_ref());
        self.signals().changed().emit();
        let mut out = vdict! { "event" => name };
        if let Some(receipt) = receipt {
            out.set("pay_cents", receipt.pay_cents);
            out.set("tip_cents", receipt.tip_cents);
            out.set("late", receipt.late);
        }
        out
    }

    // --- Street race

    /// Puts the bet down. Returns the cents that are missing; zero means the
    /// race is on.
    #[func]
    fn enter_race(&mut self, index: i64) -> i64 {
        let offer = usize::try_from(index)
            .ok()
            .and_then(|i| self.offers.races.get(i));
        match offer.cloned() {
            Some(offer) => self.start_race(offer),
            None => i64::MAX,
        }
    }

    /// As `enter_race`, against one of `street_cast` and right there: along `points`,
    /// with the finish `length` m on. Without a `bet` it is only for the respect.
    #[func]
    fn enter_street_race(
        &mut self,
        world: Gd<DcWorld>,
        index: i64,
        points: PackedVector3Array,
        length: f64,
        bet: bool,
    ) -> i64 {
        let racer = usize::try_from(index).ok().and_then(|i| self.racers.get(i));
        let Some(rival) = racer.map(|r| r.as_rival(bet)) else {
            return i64::MAX;
        };
        let points: Vec<_> = points.as_slice().iter().map(|p| [p.x, p.y, p.z]).collect();
        let world = world.bind();
        let Some(course) = Course::along(&points, length as f32, |at| world.street_name(at)) else {
            return i64::MAX;
        };
        let offer = self.life.race_with(&rival, course);
        self.start_race(offer)
    }

    /// The race under way, or empty: what `races` says of it and `{start,
    /// target, way, grid, rival_way,
    /// rival_grid, pace, car, paint, parts, lost_talk, clock_s, player_m,
    /// rival_m, stray_left_s, rival_home}`. `start` and `target` are places to
    /// stand at; `stray_left_s` is negative on the way.
    #[func]
    fn race(&self) -> VarDictionary {
        let Some(race) = &self.racing else {
            return VarDictionary::new();
        };
        let rival = &race.offer.rival;
        let course = &race.offer.course;
        let way: PackedVector3Array = course.drive.points.iter().map(point).collect();
        let rival_way: PackedVector3Array = course.rival_way().iter().map(point).collect();
        let grid = course.grid();
        let parts = parts_of(rival);
        let mut out = describe_race(&race.offer);
        out.extend_dictionary(
            &vdict! {
                "start" => place(&course.start),
                "target" => place(&course.finish),
                "way" => &way,
                "rival_way" => &rival_way,
                "grid" => pose(grid.player, grid.heading),
                "rival_grid" => pose(grid.rival, grid.heading),
                "pace" => rival.pace,
                "car" => rival.car.as_str(),
                "paint" => rival.paint.as_str(),
                "tints" => &tints_of(rival),
                "parts" => &parts,
                "lost_talk" => rival.lost.as_str(),
                "boss" => rival.boss,
                "clock_s" => race.run.clock_s(),
                "player_m" => race.player_m,
                "rival_m" => race.rival_m,
                "stray_left_s" => race.run.stray_left_s().unwrap_or(-1.0),
                "rival_home" => race.run.is_lost(),
            },
            true,
        );
        out
    }

    /// Whether the car stands where the race starts, ready for it.
    #[func]
    fn is_at_start(&self, car: Gd<DcCar>) -> bool {
        self.racing
            .as_ref()
            .is_some_and(|race| state_of(&car).stands_at(&race.offer.course.start))
    }

    /// Moves the race along. Returns "", "3", "2", "1", "go", "won", "lost" or
    /// "strayed". After the last three, call `finish_race`.
    #[func]
    fn step_race(&mut self, player: Vector3, rival: Vector3, delta: f64) -> GString {
        let Some(race) = self.racing.as_mut() else {
            return GString::new();
        };
        let track = |at: Vector3, last: f32| {
            race.route
                .closest_distance(to_core(at), Some(last).filter(|l| *l > 0.0))
        };
        race.player_m = track(player, race.player_m);
        race.rival_m = track(rival, race.rival_m);
        let mut on_way = race.route.point_at(race.player_m);
        let mut off = Vector2::new(on_way.x - player.x, on_way.z - player.z).length();
        if off > NEAR_WAY_M {
            // Came back somewhere else along it.
            let anywhere = race.route.closest_distance(to_core(player), None);
            on_way = race.route.point_at(anywhere);
            let away = Vector2::new(on_way.x - player.x, on_way.z - player.z).length();
            if away < NEAR_WAY_M {
                race.player_m = anywhere;
                off = away;
            }
        }
        let event = race
            .run
            .update(race.player_m, off, race.rival_m, delta as f32);
        let name = match event {
            None => return GString::new(),
            Some(RaceEvent::Count(left)) => return GString::from(left.to_string().as_str()),
            Some(RaceEvent::Go) => "go",
            Some(RaceEvent::Won) => "won",
            Some(RaceEvent::Lost) => "lost",
            Some(RaceEvent::Strayed) => "strayed",
        };
        GString::from(name)
    }

    /// Settles the bet and returns the respect won, or lost.
    #[func]
    fn finish_race(&mut self, won: bool) -> i64 {
        let Some(race) = self.racing.take() else {
            return 0;
        };
        let respect = self.life.finish_race(&race.offer, won);
        self.signals().changed().emit();
        i64::from(respect)
    }

    // --- Police

    /// Whether somebody called the police on the race that just finished.
    #[func]
    fn told_on(&self) -> bool {
        self.life.told_on()
    }

    /// The player was pulled over in a pursuit of `level`, in the car the garage
    /// is about, with a ticket of `cents` and `points`. Pays what there is to pay,
    /// and may lose the job under way, the night and the car. Returns `{factor,
    /// fine_cents, course_cents, bail_cents, total_cents, paid_cents, points,
    /// licence, nights, lost_job, lost_race, next_car}`: `factor` is how many times
    /// dearer the record made the fine, the course is what a suspended licence
    /// costs, and `next_car` is the one to drive now that this one is in the yard,
    /// empty if it is not.
    #[func]
    fn be_caught(
        &mut self,
        garage: Gd<DcGarage>,
        level: i64,
        cents: i64,
        points: i64,
    ) -> VarDictionary {
        let car = garage.bind().driving().to_string();
        let sentence = self.life.be_caught(&Arrest {
            level: level.clamp(1, 9) as u8,
            cents,
            points: points.clamp(0, i64::from(LICENCE_LIMIT)) as u32,
            car: &car,
            cars: self.life.cars_at_hand().count(),
        });
        let other = self.life.cars_at_hand().next();
        let next = other.filter(|_| sentence.impounded).unwrap_or_default();
        let next = GString::from(next);
        let lost_job = sentence.cargo_seized && self.delivery.take().is_some();
        // The rival waited, and nobody came.
        let missed = if sentence.nights > 0 {
            self.racing.take()
        } else {
            None
        };
        if let Some(race) = &missed {
            self.life.finish_race(&race.offer, false);
        }
        self.signals().changed().emit();
        vdict! {
            "factor" => sentence.factor,
            "fine_cents" => sentence.fine_cents,
            "course_cents" => sentence.course_cents,
            "bail_cents" => sentence.bail_cents,
            "total_cents" => sentence.total_cents(),
            "paid_cents" => sentence.paid_cents,
            "points" => i64::from(sentence.points),
            "licence" => i64::from(sentence.licence),
            "nights" => i64::from(sentence.nights),
            "lost_job" => lost_job,
            "lost_race" => missed.is_some(),
            "next_car" => &next,
        }
    }

    /// Respect for getting away from a pursuit of `level`.
    #[func]
    fn escape(&mut self, level: i64) -> i64 {
        let gained = self.life.escape(level.clamp(0, 9) as u8);
        self.signals().changed().emit();
        i64::from(gained)
    }

    // --- Track day

    #[func]
    fn track_cents() -> i64 {
        TrackDay::ENTRY_CENTS
    }

    /// Medals from the best: `{key, time_s, prize_cents, respect}`.
    #[func]
    fn medals() -> Array<VarDictionary> {
        Medal::ALL.into_iter().map(describe_medal).collect()
    }

    /// Pays the entry. Returns the cents that are missing.
    #[func]
    fn enter_track(&mut self) -> i64 {
        let done = self.life.enter_track();
        self.settle(done)
    }

    /// The cars are out: `length` is the circuit's, m.
    #[func]
    fn open_track(&mut self, length: f64) {
        self.track = Some(TrackDay::new(length as f32));
    }

    /// `{lap, laps, lap_s, best_s}`; `lap` is zero before the line, `best_s`
    /// zero without a lap.
    #[func]
    fn track_day(&self) -> VarDictionary {
        self.track.as_ref().map_or_else(VarDictionary::new, |day| {
            vdict! {
                "lap" => i64::from(day.lap()),
                "laps" => i64::from(TrackDay::laps()),
                "lap_s" => day.lap_s(),
                "best_s" => day.best_s().unwrap_or(0.0),
            }
        })
    }

    /// `at_m` is the distance along the circuit from the start line. Returns
    /// empty, or `{event}` with "started", "lap" (and `{time_s, best}`) or
    /// "over" (and `{best_s, medal}`, the medal as in `medals`, or empty).
    #[func]
    fn step_track(&mut self, at_m: f64, delta: f64) -> VarDictionary {
        let event = self
            .track
            .as_mut()
            .and_then(|day| day.update(at_m as f32, delta as f32));
        match event {
            None => VarDictionary::new(),
            Some(TrackEvent::Started) => vdict! { "event" => "started" },
            Some(TrackEvent::Lap { time_s, best }) => {
                vdict! { "event" => "lap", "time_s" => time_s, "best" => best }
            }
            Some(TrackEvent::Over { best_s }) => {
                self.track = None;
                let medal = self.life.finish_track(Some(best_s));
                self.signals().changed().emit();
                let medal = medal.map_or_else(VarDictionary::new, describe_medal);
                vdict! { "event" => "over", "best_s" => best_s, "medal" => &medal }
            }
        }
    }

    // --- Save file

    /// The career and the cars in it, as text.
    #[func]
    fn saved(&self, garage: Gd<DcGarage>) -> GString {
        let garage = garage.bind();
        let Some(fleet) = garage.fleet() else {
            return GString::new();
        };
        match self.life.to_toml(fleet) {
            Ok(text) => GString::from(text.as_str()),
            Err(error) => {
                godot_error!("DcCareer: could not save: {error}");
                GString::new()
            }
        }
    }

    /// Takes back a text from `saved`, cars included. False, changing nothing,
    /// if it cannot be read.
    #[func]
    fn restore(&mut self, text: GString, mut garage: Gd<DcGarage>) -> bool {
        let (life, fleet): (Career, Fleet) = match Career::from_toml(&text.to_string()) {
            Ok(read) => read,
            Err(error) => {
                godot_warn!("DcCareer: the saved career was not used: {error}");
                return false;
            }
        };
        self.life = life;
        self.delivery = None;
        self.racing = None;
        self.track = None;
        self.offers = Offers::default();
        garage.bind_mut().take_back(fleet);
        self.signals().changed().emit();
        true
    }
}

/// Closer to the way than this, m, a car is on it.
const NEAR_WAY_M: f32 = 12.0;

impl DcCareer {
    fn start_race(&mut self, offer: RaceOffer) -> i64 {
        let points: Vec<_> = offer.course.drive.points.iter().map(point).collect();
        let points: Vec<_> = points.into_iter().map(to_core).collect();
        let route = match Route::new(&points, false, SpeedPlan::default()) {
            Ok(route) => route,
            Err(error) => {
                godot_error!("DcCareer: the race has no way: {error}");
                return i64::MAX;
            }
        };
        let done = self.life.enter_race(&offer);
        if done == Purchase::Bought {
            self.racing = Some(Racing {
                run: RaceRun::new(route.length()),
                route,
                offer,
                player_m: 0.0,
                rival_m: 0.0,
            });
        }
        self.settle(done)
    }

    fn settle(&mut self, done: Purchase) -> i64 {
        match done {
            Purchase::AlreadyYours => 0,
            Purchase::Bought => {
                self.signals().changed().emit();
                0
            }
            Purchase::Short(cents) => cents,
        }
    }

    fn look_around(&mut self, world: &DcWorld, at: Vector3, heading: Vector3) {
        let key = self.life.luck_key();
        let still = |(drawn, place): (u64, Vector3)| {
            drawn == key && place.distance_to(at) < NEIGHBOURHOOD_M
        };
        if self.offers.drawn.is_some_and(still) {
            return;
        }
        let graph = world.graph();
        let dispatch = self.dispatch.get_or_insert_with(|| Dispatch::new(graph));
        let (from, facing) = ([at.x, at.z], [heading.x, heading.z]);
        self.offers = Offers {
            drawn: Some((key, at)),
            deliveries: dispatch.deliveries(graph, &self.life, &self.cargos, from, facing),
            races: if self.life.period() == Period::Night {
                let meeting = self
                    .meeting
                    .is_finite()
                    .then_some([self.meeting.x, self.meeting.y]);
                dispatch.races(graph, &self.life, &self.rivals, from, facing, meeting)
            } else {
                Vec::new()
            },
        };
    }
}

fn state_of(car: &Gd<DcCar>) -> CarState {
    let at = car.get_global_position();
    let (push, shake) = car.bind().ride();
    CarState {
        at: [at.x, at.y, at.z],
        speed_mps: car.get_linear_velocity().length(),
        push_mps2: push,
        shake_mps2: shake,
        crashed_mps: car.bind().crashed_mps(),
    }
}

fn repair_of(what: &GString) -> Option<Repair> {
    match what.to_string().as_str() {
        "mechanical" => Some(Repair::Mechanical),
        "bodywork" => Some(Repair::Bodywork),
        other => {
            godot_error!("DcCareer: cannot repair {other}");
            None
        }
    }
}

fn describe_job(offer: &DeliveryOffer) -> VarDictionary {
    vdict! {
        "cargo" => offer.cargo.name.as_str(),
        "from" => offer.cargo.from.as_str(),
        "about" => offer.cargo.about.as_str(),
        "kind" => offer.cargo.kind.key(),
        "kg" => offer.cargo.kg,
        "pay_cents" => offer.pay_cents,
        "tip_cents" => offer.tip_cents,
        "deadline_s" => offer.deadline_s,
        "length_m" => offer.trip.length_m,
        "pickup" => offer.trip.pickup.street.as_str(),
        "drop" => offer.trip.drop.street.as_str(),
        "at" => flat(&offer.trip.pickup),
    }
}

/// The other colours of a rival's car, by what they cover.
fn tints_of(rival: &Rival) -> VarDictionary {
    let mut out = VarDictionary::new();
    for (key, id) in &rival.tints {
        out.set(key.as_str(), id.as_str());
    }
    out
}

fn parts_of(rival: &Rival) -> PackedStringArray {
    rival
        .parts
        .iter()
        .map(|p| GString::from(p.as_str()))
        .collect()
}

fn describe_race(offer: &RaceOffer) -> VarDictionary {
    vdict! {
        "id" => offer.rival.id.as_str(),
        "name" => offer.rival.name.as_str(),
        "talk" => offer.rival.talk.as_str(),
        "stake_cents" => offer.rival.stake_cents(),
        "length_m" => offer.course.drive.length_m,
        "again" => offer.again,
        "street" => offer.course.start.street.as_str(),
        "finish" => offer.course.finish.street.as_str(),
        "at" => flat(&offer.course.start),
    }
}

fn describe_medal(medal: Medal) -> VarDictionary {
    vdict! {
        "key" => medal.key(),
        "time_s" => medal.time_s(),
        "prize_cents" => medal.prize_cents(),
        "respect" => i64::from(medal.respect()),
    }
}

/// A stop as a pose: standing there, facing the way traffic goes.
fn place(stop: &Stop) -> Transform3D {
    pose(stop.at, stop.heading)
}

fn pose(at: [f32; 3], heading: [f32; 2]) -> Transform3D {
    let yaw = (-heading[0]).atan2(-heading[1]);
    Transform3D::new(Basis::from_axis_angle(Vector3::UP, yaw), point(&at))
}

/// Where a stop is on a map.
fn flat(stop: &Stop) -> Vector2 {
    Vector2::new(stop.at[0], stop.at[2])
}

fn point(at: &[f32; 3]) -> Vector3 {
    Vector3::new(at[0], at[1], at[2])
}
