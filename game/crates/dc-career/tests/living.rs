//! A life in Du Corre, from the first delivery to the last race.

use dc_career::{
    CarState, Career, Cargo, CargoKind, Course, DeliveryEvent, DeliveryOffer, DeliveryRun, Medal,
    Period, Purchase, RaceEvent, RaceRun, Receipt, Rival, StreetRacer, TrackDay, TrackEvent, Trip,
};
use dc_tuning::{CarModel, Catalog, Fleet, Garage, Paint, Part, Setup, Tint};
use dc_world::{Drive, Stop};

const DT_S: f32 = 1.0 / 120.0;

fn stop(street: &str, x: f32) -> Stop {
    Stop {
        street: street.to_owned(),
        at: [x, 0.0, 0.0],
        heading: [1.0, 0.0],
        width_m: 9.0,
        stretch: 0,
        backwards: false,
    }
}

fn trip(length_m: f32) -> Trip {
    Trip {
        pickup: stop("Rua Augusta", 0.0),
        drop: stop("Avenida Paulista", length_m),
        length_m,
    }
}

fn course(length_m: f32) -> Course {
    Course {
        start: stop("Avenida Paulista", 0.0),
        finish: stop("Rua Augusta", length_m),
        drive: Drive {
            points: vec![[0.0; 3], [length_m, 0.0, 0.0]],
            length_m,
            width_m: 9.0,
        },
        run_off: Vec::new(),
    }
}

fn cargo(kind: CargoKind) -> Cargo {
    let all = Cargo::shipped().unwrap_or_else(|e| panic!("{e}"));
    let found = all.into_iter().find(|c| c.kind == kind);
    found.unwrap_or_else(|| panic!("no {kind:?} cargo"))
}

fn rivals() -> Vec<Rival> {
    Rival::shipped().unwrap_or_else(|e| panic!("{e}"))
}

fn stopped_at(x: f32) -> CarState {
    CarState {
        at: [x, 0.0, 0.0],
        ..CarState::default()
    }
}

fn hold(run: &mut DeliveryRun, car: CarState, seconds: f32) -> Option<DeliveryEvent> {
    (0..(seconds / DT_S) as usize).find_map(|_| run.update(&car, DT_S))
}

/// Loads, drives for `seconds` in the given state and unloads.
fn deliver(kind: CargoKind, seconds: f32, on_the_way: CarState) -> Option<DeliveryEvent> {
    let mut run = DeliveryRun::new(DeliveryOffer::new(cargo(kind), trip(1_500.0), 1.0));
    assert_eq!(
        hold(&mut run, stopped_at(3.0), 2.0),
        Some(DeliveryEvent::Loaded)
    );
    hold(&mut run, on_the_way, seconds).or_else(|| hold(&mut run, stopped_at(1_497.0), 2.0))
}

fn paid(event: Option<DeliveryEvent>) -> Receipt {
    match event {
        Some(DeliveryEvent::Delivered(receipt)) => receipt,
        other => panic!("not delivered: {other:?}"),
    }
}

fn driving(push_mps2: f32, shake_mps2: f32) -> CarState {
    CarState {
        at: [700.0, 0.0, 0.0],
        speed_mps: 14.0,
        push_mps2,
        shake_mps2,
        crashed_mps: 0.0,
    }
}

#[test]
fn the_sheets_are_whole() {
    let cargos = Cargo::shipped().unwrap_or_else(|e| panic!("{e}"));
    for kind in [
        CargoKind::Plain,
        CargoKind::Hot,
        CargoKind::Fragile,
        CargoKind::Heavy,
    ] {
        assert!(cargos.iter().filter(|c| c.kind == kind).count() >= 3);
    }
    assert!(
        cargos
            .iter()
            .all(|c| c.kind != CargoKind::Heavy || c.kg >= 100.0)
    );
    let catalog = Catalog::shipped().unwrap_or_else(|e| panic!("{e:?}"));
    let cars = CarModel::shipped().unwrap_or_else(|e| panic!("{e}"));
    let rivals = rivals();
    for pair in rivals.windows(2) {
        assert!(pair[0].respect < pair[1].respect);
        assert!(pair[0].stake < pair[1].stake && pair[0].pace < pair[1].pace);
    }
    for rival in &rivals {
        assert_eq!(Paint::find(&rival.paint).id, rival.paint);
        assert!(
            cars.iter().any(|c| c.id == rival.car),
            "{}: no car {}",
            rival.name,
            rival.car
        );
        for part in &rival.parts {
            assert!(
                catalog.get(part).is_some(),
                "{}: no part {part}",
                rival.name
            );
        }
    }
    assert_eq!(rivals[0].respect, 0, "somebody has to race a nobody");
}

#[test]
fn every_level_has_racers_whose_cars_are_worth_it() {
    let catalog = Catalog::shipped().unwrap_or_else(|e| panic!("{e:?}"));
    let cars = CarModel::shipped().unwrap_or_else(|e| panic!("{e}"));
    let racers = StreetRacer::shipped().unwrap_or_else(|e| panic!("{e}"));
    let rivals = rivals();
    let mut wrong = Vec::new();
    for racer in &racers {
        let id = &racer.id;
        assert!(rivals.iter().all(|r| r.id != *id), "{id} is a rival too");
        assert_eq!(Paint::find(&racer.paint).id, racer.paint, "{id}");
        let Some(mut garage) = Garage::new(catalog.clone(), cars.clone(), &racer.car) else {
            panic!("{id}: no car {}", racer.car);
        };
        for part in &racer.parts {
            let Some(slot) = catalog.get(part).and_then(Part::slot) else {
                panic!("{id}: no part {part}");
            };
            assert!(garage.suits(part), "{id}: {part} is not for this car");
            assert!(garage.installed(slot).is_none(), "{id}: two of {part}");
            garage
                .install(slot, Some(part))
                .unwrap_or_else(|e| panic!("{id}: {part}: {e}"));
        }
        for (key, color) in &racer.tints {
            let found = Tint::from_key(key).and_then(|t| t.find(color));
            assert!(found.is_some(), "{id}: no {key} in {color}");
        }
        let figures = garage.figures().unwrap_or_else(|e| panic!("{id}: {e}"));
        let rating = figures.rating();
        if StreetRacer::level_of(rating) != racer.level {
            wrong.push(format!("{id}: level {} with {rating}", racer.level));
        }
        // They stand out from everybody else in the street.
        assert!(racer.tints.contains_key("neon"), "{id} goes without neon");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for level in 1..=StreetRacer::LEVELS {
        let of = racers.iter().filter(|r| r.level == level);
        assert!(of.count() >= 3, "level {level} is short of racers");
    }
}

#[test]
fn a_quick_and_careful_delivery_earns_the_whole_tip() {
    let offer = DeliveryOffer::new(cargo(CargoKind::Plain), trip(1_500.0), 1.0);
    let receipt = paid(deliver(CargoKind::Plain, 70.0, driving(3.0, 2.0)));
    assert_eq!(receipt.pay_cents, offer.pay_cents);
    assert_eq!(receipt.tip_cents, offer.tip_cents);
    assert!(!receipt.late);
}

#[test]
fn being_late_costs_the_tip_and_then_the_pay() {
    let offer = DeliveryOffer::new(cargo(CargoKind::Plain), trip(1_500.0), 1.0);
    let late = paid(deliver(
        CargoKind::Plain,
        offer.deadline_s * 1.3,
        driving(3.0, 2.0),
    ));
    assert!(late.late);
    assert_eq!(late.tip_cents, 0);
    assert!(late.pay_cents < offer.pay_cents && late.pay_cents > offer.pay_cents / 2);
    let forgotten = deliver(CargoKind::Plain, offer.deadline_s * 2.5, driving(3.0, 2.0));
    assert_eq!(forgotten, Some(DeliveryEvent::GaveUp));
}

#[test]
fn only_delicate_cargo_minds_hard_driving() {
    // Cornering and braking at 0.8 g half of the time, as in a hurry.
    let rough = driving(0.8 * 9.81, 6.0);
    let plain = paid(deliver(CargoKind::Heavy, 40.0, rough));
    let calm = paid(deliver(CargoKind::Heavy, 40.0, driving(2.0, 2.0)));
    assert_eq!(plain, calm);
    assert_eq!(
        deliver(CargoKind::Fragile, 40.0, rough),
        Some(DeliveryEvent::Ruined)
    );
    let short = paid(deliver(CargoKind::Fragile, 3.0, rough));
    let whole = paid(deliver(CargoKind::Fragile, 3.0, driving(2.0, 2.0)));
    assert!(short.tip_cents < whole.tip_cents);
}

#[test]
fn hitting_something_hurts_whatever_is_inside() {
    let mut run = DeliveryRun::new(DeliveryOffer::new(
        cargo(CargoKind::Heavy),
        trip(900.0),
        1.0,
    ));
    hold(&mut run, stopped_at(0.0), 2.0);
    // A few steps of a crash count as one hit, not many.
    hold(&mut run, driving(0.0, 180.0), 0.1);
    assert!(
        (0.6..0.95).contains(&run.condition()),
        "{}",
        run.condition()
    );
}

#[test]
fn a_crash_costs_the_cargo_what_it_took_from_the_car() {
    let after = |kind: CargoKind, lost_mps: f32| {
        let mut run = DeliveryRun::new(DeliveryOffer::new(cargo(kind), trip(900.0), 1.0));
        // Whatever the car went through before is not this cargo's business.
        let mut car = CarState {
            crashed_mps: 40.0,
            ..stopped_at(0.0)
        };
        hold(&mut run, car, 2.0);
        assert!(run.is_loaded() && run.condition() == 1.0);
        car = CarState {
            crashed_mps: 40.0 + lost_mps,
            ..driving(0.0, 180.0)
        };
        hold(&mut run, car, 0.1);
        let once = run.condition();
        hold(&mut run, driving(0.0, 0.0), 1.0);
        assert_eq!(run.condition(), once, "counted twice");
        once
    };
    let (soft, hard) = (
        after(CargoKind::Fragile, 1.5),
        after(CargoKind::Fragile, 7.0),
    );
    assert!(
        soft > 0.8 && hard < 0.5 && hard > 0.2,
        "{soft:.2} {hard:.2}"
    );
    assert!(after(CargoKind::Plain, 7.0) > 0.75);
}

#[test]
fn passing_by_does_not_load() {
    let mut run = DeliveryRun::new(DeliveryOffer::new(
        cargo(CargoKind::Plain),
        trip(900.0),
        1.0,
    ));
    let passing = CarState {
        speed_mps: 5.0,
        ..CarState::default()
    };
    assert_eq!(hold(&mut run, passing, 3.0), None);
    assert_eq!(hold(&mut run, stopped_at(40.0), 3.0), None);
    assert!(!run.is_loaded());
    assert_eq!(run.left_s(), run.offer.deadline_s);
}

#[test]
fn a_day_of_deliveries_buys_a_part_and_brings_the_night() {
    let mut career = Career::default();
    let catalog = Catalog::shipped().unwrap_or_else(|e| panic!("{e:?}"));
    let Some(springs) = catalog.get("suspension/sport-springs") else {
        panic!("the part is gone");
    };
    assert_eq!(career.period(), Period::Day);
    assert!(matches!(career.buy_part(springs), Purchase::Short(_)));
    let cargos = Cargo::shipped().unwrap_or_else(|e| panic!("{e}"));
    let mut worked = 0;
    while career.period() == Period::Day {
        let offers = career.deliveries_for(vec![trip(1_400.0); 3], &cargos);
        assert_eq!(offers.len(), 3);
        assert_ne!(offers[0].cargo, offers[1].cargo);
        assert_eq!(
            offers,
            career.deliveries_for(vec![trip(1_400.0); 3], &cargos)
        );
        let receipt = Receipt {
            pay_cents: offers[0].pay_cents,
            tip_cents: offers[0].tip_cents / 2,
            late: false,
        };
        career.finish_delivery(Some(&receipt));
        worked += 1;
    }
    assert!((4..=6).contains(&worked), "{worked} deliveries in a day");
    assert!((40_000..100_000).contains(&career.balance_cents()));
    let had = career.balance_cents();
    assert_eq!(career.buy_part(springs), Purchase::Bought);
    assert_eq!(career.balance_cents(), had - i64::from(springs.price) * 100);
    assert_eq!(career.buy_part(springs), Purchase::AlreadyYours);
}

#[test]
fn respect_opens_the_way_to_the_next_rival() {
    let all = rivals();
    let mut career = Career::default();
    let first = career.rivals(&all);
    assert_eq!(first.len(), 1);
    let offer = career.race_with(first[0], course(1_800.0));
    // The starting money does not cover the bet: work first.
    assert!(matches!(career.enter_race(&offer), Purchase::Short(_)));
    career.finish_delivery(Some(&Receipt {
        pay_cents: 100_000,
        tip_cents: 0,
        late: false,
    }));
    let before = career.balance_cents();
    assert_eq!(career.enter_race(&offer), Purchase::Bought);
    assert_eq!(career.balance_cents(), before - 15_000);
    assert_eq!(career.finish_race(&offer, true), 20);
    assert_eq!(career.balance_cents(), before + 15_000);
    // Bia still finds the player a nobody; Magrão wants his money back.
    assert_eq!(
        career.out_of_reach(&all).map(|r| r.id.as_str()),
        Some("bia")
    );
    let again = career.race_with(career.rivals(&all)[0], course(1_800.0));
    assert!(again.again);
    assert_eq!(career.finish_race(&again, true), 6);
    assert_eq!(career.rivals(&all)[0].id, "bia");
    assert_eq!(career.finish_race(&again, false), -4);
}

#[test]
fn a_race_is_counted_down_and_the_first_one_home_wins() {
    let mut race = RaceRun::new(1_000.0);
    let mut heard = Vec::new();
    for _ in 0..(3.2 / DT_S) as usize {
        heard.extend(race.update(0.0, 0.0, 0.0, DT_S));
    }
    let count = [3, 2, 1].map(RaceEvent::Count);
    assert_eq!(heard, [&count[..], &[RaceEvent::Go]].concat());
    let mut won = race.clone();
    assert_eq!(won.update(995.0, 2.0, 990.0, DT_S), Some(RaceEvent::Won));
    assert_eq!(race.update(900.0, 2.0, 996.0, DT_S), None);
    assert!(race.is_lost());
    assert_eq!(
        race.update(996.0, 2.0, 1_000.0, DT_S),
        Some(RaceEvent::Lost)
    );
}

#[test]
fn leaving_the_way_loses_the_race_unless_the_car_comes_back() {
    let mut race = RaceRun::new(1_000.0);
    for _ in 0..(3.2 / DT_S) as usize {
        race.update(0.0, 0.0, 0.0, DT_S);
    }
    let away = |race: &mut RaceRun, seconds: f32| {
        (0..(seconds / DT_S) as usize).find_map(|_| race.update(400.0, 60.0, 300.0, DT_S))
    };
    assert_eq!(away(&mut race, 6.0), None);
    assert!(race.stray_left_s().is_some_and(|s| s < 2.1));
    race.update(420.0, 3.0, 300.0, DT_S);
    assert_eq!(race.stray_left_s(), None);
    assert_eq!(away(&mut race, 9.0), Some(RaceEvent::Strayed));
}

#[test]
fn laps_are_timed_at_the_line_and_the_best_one_pays() {
    let length = 1_600.0;
    let mut day = TrackDay::new(length);
    let mut at = length - 50.0;
    let mut events = Vec::new();
    // 1.25 s to the line, then laps at 40, 32 and 20 m/s.
    for (distance, speed) in [
        (50.0, 40.0),
        (length, 40.0),
        (length, 32.0),
        (length + 1.0, 20.0),
    ] {
        for _ in 0..(distance / speed / DT_S) as usize {
            at = (at + speed * DT_S) % length;
            events.extend(day.update(at, DT_S));
        }
    }
    assert_eq!(events.first(), Some(&TrackEvent::Started));
    let Some(TrackEvent::Lap { time_s, best: true }) = events.get(1).copied() else {
        panic!("{events:?}");
    };
    assert!((time_s - 40.0).abs() < 0.05, "{time_s}");
    assert!(matches!(events[2], TrackEvent::Lap { best: false, .. }));
    let Some(TrackEvent::Over { best_s }) = events.get(3).copied() else {
        panic!("{events:?}");
    };
    assert!((best_s - 40.0).abs() < 0.05);
    assert_eq!(Medal::of(best_s), Some(Medal::Gold));
    assert_eq!(Medal::of(66.0), Some(Medal::Silver));
    assert_eq!(Medal::of(90.0), None);
}

#[test]
fn going_back_and_forth_over_the_line_is_not_a_lap() {
    let mut day = TrackDay::new(1_600.0);
    let mut events = Vec::new();
    for at in [1_590.0, 5.0, 1_590.0, 5.0, 1_590.0, 5.0] {
        events.extend(day.update(at, 1.0));
    }
    assert_eq!(events, [TrackEvent::Started]);
}

#[test]
fn the_track_opens_once_a_day_and_only_by_daylight() {
    let mut career = Career::default();
    assert!(career.track_is_open());
    assert_eq!(career.enter_track(), Purchase::Bought);
    assert_eq!(career.finish_track(Some(66.0)), Some(Medal::Silver));
    assert_eq!(career.best_lap_s(), Some(66.0));
    assert!(!career.track_is_open());
    career.wait();
    assert_eq!(career.period(), Period::Night);
    assert!(!career.track_is_open());
    career.wait();
    assert_eq!((career.day(), career.period()), (2, Period::Day));
    assert!(career.track_is_open());
}

#[test]
fn a_saved_life_comes_back_the_same() {
    let mut career = Career::default();
    career.finish_delivery(Some(&Receipt {
        pay_cents: 500_000,
        tip_cents: 50,
        late: false,
    }));
    let all = rivals();
    let offer = career.race_with(&all[0], course(900.0));
    career.finish_race(&offer, true);
    career.finish_track(Some(70.25));
    career.buy_paint("ipe");
    let mut car = Setup::stock("hatch");
    car.paint = "ipe".to_owned();
    let fleet = alone(car);
    let text = career.to_toml(&fleet).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(Career::from_toml(&text), Ok((career, fleet)), "{text}");
    assert!(Career::from_toml("version = 99").is_err());
    assert!(Career::from_toml("not a save").is_err());
}

fn alone(car: Setup) -> Fleet {
    Fleet {
        car,
        parked: Vec::new(),
    }
}

#[test]
fn a_part_on_the_car_is_always_the_players() {
    let mut car = Setup::stock("hatch");
    car.parts
        .insert("exhaust".to_owned(), "exhaust/straight-pipe".to_owned());
    let text = Career::default()
        .to_toml(&alone(car))
        .unwrap_or_else(|e| panic!("{e}"));
    let (career, _) = Career::from_toml(&text).unwrap_or_else(|e| panic!("{e}"));
    assert!(career.owns_part("exhaust/straight-pipe"));
}
