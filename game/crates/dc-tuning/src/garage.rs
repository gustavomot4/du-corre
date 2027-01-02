//! The garage as a screen sees it: what is on the car, what could be, and what
//! would change.

use std::collections::BTreeMap;

use dc_vehicle::{Damage, SpecError, VehicleSpec};

use crate::catalog::Catalog;
use crate::figures::Figures;
use crate::knob::Knob;
use crate::paint::{Paint, Tint};
use crate::part::{Part, Slot};
use crate::setup::{Fleet, Setup};
use crate::showroom::CarModel;

/// What shows and sounds, all parts together.
#[derive(Debug, Clone, PartialEq)]
pub struct CarLook {
    /// Style of the part in each slot that does not have the original one.
    pub styles: BTreeMap<Slot, String>,
    pub exhaust_noise: f32,
    /// How much of the street hears the radio, 0..=1.
    pub speakers: f32,
    /// How wide the wheels of each axle are over the ones of the car, front and rear.
    pub wheel_widths: [f32; 2],
}

impl Default for CarLook {
    fn default() -> Self {
        Self {
            styles: BTreeMap::new(),
            exhaust_noise: 0.0,
            speakers: 0.0,
            wheel_widths: [1.0; 2],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Garage {
    catalog: Catalog,
    models: Vec<CarModel>,
    /// Every car in it is one of `models`.
    fleet: Fleet,
}

impl Garage {
    /// With one car, straight from the factory. `None` if there is no such car.
    pub fn new(catalog: Catalog, models: Vec<CarModel>, car: &str) -> Option<Self> {
        let first = models.iter().find(|m| m.id == car)?.stock();
        Some(Self {
            catalog,
            models,
            fleet: Fleet {
                car: first,
                parked: Vec::new(),
            },
        })
    }

    /// Every car there is, in the order to show them.
    pub fn models(&self) -> &[CarModel] {
        &self.models
    }

    pub fn model(&self, car: &str) -> Option<&CarModel> {
        self.models.iter().find(|m| m.id == car)
    }

    /// The car being driven and the parked ones.
    pub fn fleet(&self) -> &Fleet {
        &self.fleet
    }

    /// Parks this car and takes another one, as it was left or as it leaves the
    /// factory. False, changing nothing, if there is no such car.
    pub fn drive(&mut self, car: &str) -> bool {
        if self.fleet.car.car == car {
            return true;
        }
        let Some(next) = self.setup_of(car) else {
            return false;
        };
        let old = std::mem::replace(&mut self.fleet.car, next);
        self.fleet.parked.retain(|setup| setup.car != car);
        self.fleet.parked.push(old);
        true
    }

    /// Gives a parked car away.
    pub fn forget(&mut self, car: &str) {
        self.fleet.parked.retain(|setup| setup.car != car);
    }

    /// How a car is, or would come.
    pub fn setup_of(&self, car: &str) -> Option<Setup> {
        let kept = self.fleet.all().find(|setup| setup.car == car).cloned();
        kept.or_else(|| Some(self.model(car)?.stock()))
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// Whether a part goes with the car being driven. One that does not still
    /// fits, for whoever already has it.
    pub fn suits(&self, part: &str) -> bool {
        let model = self.model(&self.fleet.car.car);
        let part = self.catalog.get(part);
        model
            .zip(part)
            .is_none_or(|(model, part)| model.suits(part))
    }

    /// The parts that fit a slot of the car being driven, in the order of the
    /// shelf. Empty where this car has nothing to put.
    pub fn shelf(&self, slot: Slot) -> Vec<&Part> {
        let mut found = self.catalog.of(slot);
        found.retain(|part| part.fits(&self.fleet.car.car));
        found
    }

    pub fn setup(&self) -> &Setup {
        &self.fleet.car
    }

    /// Takes saved cars. Parts the game no longer has go back to the original,
    /// cars it no longer has are gone, and the ids of both come back.
    pub fn restore(&mut self, fleet: Fleet) -> Vec<String> {
        let mut lost = Vec::new();
        let mut cars = Vec::new();
        for setup in std::iter::once(fleet.car).chain(fleet.parked) {
            if self.model(&setup.car).is_some() {
                cars.push(self.checked(setup, &mut lost));
            } else {
                lost.push(setup.car);
            }
        }
        if !cars.is_empty() {
            let car = cars.remove(0);
            self.fleet = Fleet { car, parked: cars };
        }
        lost
    }

    fn checked(&self, mut setup: Setup, lost: &mut Vec<String>) -> Setup {
        let car = setup.car.clone();
        let fits = |key: &String, id: &String| {
            let part = self.catalog.get(id).filter(|part| part.fits(&car));
            part.and_then(Part::slot).is_some_and(|s| s.key() == key)
        };
        setup.parts.retain(|key, id| {
            let keep = fits(key, id);
            if !keep {
                lost.push(id.clone());
            }
            keep
        });
        setup.paint = Paint::find(&setup.paint).id.to_owned();
        setup
            .tints
            .retain(|key, id| Tint::from_key(key).is_some_and(|t| t.find(id).is_some()));
        setup.tuning.retain(|key, _| Knob::from_key(key).is_some());
        setup
    }

    pub fn installed(&self, slot: Slot) -> Option<&Part> {
        self.catalog.get(self.fleet.car.part(slot)?)
    }

    /// `None` puts the original back. Refuses, changing nothing, a part that
    /// does not exist, does not fit the slot or makes the car impossible.
    pub fn install(&mut self, slot: Slot, part: Option<&str>) -> Result<(), SpecError> {
        let next = self.with(slot, part)?;
        self.assemble(&next)?;
        self.fleet.car = next;
        Ok(())
    }

    pub fn paint(&self) -> &'static Paint {
        Paint::find(&self.fleet.car.paint)
    }

    pub fn tint(&self, tint: Tint) -> Option<&'static Paint> {
        self.fleet.car.tint(tint)
    }

    pub fn set_tint(&mut self, tint: Tint, id: Option<&str>) {
        self.fleet.car.set_tint(tint, id);
    }

    /// Whether the part on the car lets the player turn this.
    pub fn can_turn(&self, knob: Knob) -> bool {
        self.turns(&self.fleet.car, knob)
    }

    pub fn turn(&mut self, knob: Knob, step: i32) -> Result<(), SpecError> {
        let mut next = self.fleet.car.clone();
        next.turn(knob, step);
        self.assemble(&next)?;
        self.fleet.car = next;
        Ok(())
    }

    /// Everything back to where the parts came.
    pub fn untune(&mut self) {
        self.fleet.car.tuning.clear();
    }

    pub fn reading(&self, knob: Knob) -> Result<f32, SpecError> {
        Ok(knob.reading(&self.spec()?, self.fleet.car.step(knob)))
    }

    pub fn damage(&self) -> &Damage {
        &self.fleet.car.damage
    }

    /// The car came back like this, or left the workshop like this.
    pub fn set_damage(&mut self, damage: Damage) {
        self.fleet.car.damage = damage;
    }

    /// The car with everything that is on it.
    pub fn spec(&self) -> Result<VehicleSpec, SpecError> {
        self.assemble(&self.fleet.car)
    }

    /// The car if this part were on it.
    pub fn spec_with(&self, slot: Slot, part: Option<&str>) -> Result<VehicleSpec, SpecError> {
        self.assemble(&self.with(slot, part)?)
    }

    /// The car as `setup_of` tells it.
    pub fn spec_of(&self, car: &str) -> Result<VehicleSpec, SpecError> {
        let setup = self.setup_of(car);
        self.assemble(&setup.ok_or_else(|| no_car(car))?)
    }

    pub fn figures(&self) -> Result<Figures, SpecError> {
        Ok(Figures::of(&self.spec()?))
    }

    pub fn figures_with(&self, slot: Slot, part: Option<&str>) -> Result<Figures, SpecError> {
        Ok(Figures::of(&self.spec_with(slot, part)?))
    }

    /// What shows and sounds now.
    pub fn look(&self) -> CarLook {
        self.look_of(&self.fleet.car)
    }

    /// The looks if this part were on the car.
    pub fn look_if(&self, slot: Slot, part: Option<&str>) -> CarLook {
        self.with(slot, part)
            .map_or_else(|_| self.look(), |setup| self.look_of(&setup))
    }

    /// The looks of any car, as `setup_of` tells it.
    pub fn look_of(&self, setup: &Setup) -> CarLook {
        let mut out = CarLook::default();
        for (slot, part) in self.parts_of(setup) {
            out.styles.insert(slot, part.look.style.clone());
            out.speakers = out.speakers.max(part.look.speakers);
            for (width, scale) in out.wheel_widths.iter_mut().zip(part.look.wheel_widths) {
                *width *= scale;
            }
            // Two loud parts are louder than one, never past the top.
            out.exhaust_noise = 1.0 - (1.0 - out.exhaust_noise) * (1.0 - part.look.exhaust_noise);
        }
        out
    }

    fn turns(&self, setup: &Setup, knob: Knob) -> bool {
        knob.slot().is_none_or(|slot| {
            let part = setup.part(slot).and_then(|id| self.catalog.get(id));
            part.is_some_and(|part| part.adjustable)
        })
    }

    fn with(&self, slot: Slot, part: Option<&str>) -> Result<Setup, SpecError> {
        if let Some(id) = part {
            let car = &self.fleet.car.car;
            let part = self.catalog.get(id).filter(|part| part.fits(car));
            let fits = part.and_then(Part::slot) == Some(slot);
            if !fits {
                return Err(SpecError::Invalid(format!(
                    "no part {id} for the {} slot",
                    slot.key()
                )));
            }
        }
        let mut next = self.fleet.car.clone();
        next.put(slot, part);
        Ok(next)
    }

    fn parts_of<'a>(&'a self, setup: &'a Setup) -> impl Iterator<Item = (Slot, &'a Part)> {
        Slot::ALL
            .iter()
            .filter_map(|slot| Some((*slot, self.catalog.get(setup.part(*slot)?)?)))
    }

    fn assemble(&self, setup: &Setup) -> Result<VehicleSpec, SpecError> {
        let model = self.model(&setup.car);
        let mut spec = model.ok_or_else(|| no_car(&setup.car))?.chassis.clone();
        for (_, part) in self.parts_of(setup) {
            part.install(&mut spec);
        }
        for knob in Knob::ALL {
            let step = setup.step(knob);
            if step != 0 && self.turns(setup, knob) {
                knob.apply(&mut spec, step);
            }
        }
        spec.validate()?;
        Ok(spec)
    }
}

fn no_car(car: &str) -> SpecError {
    SpecError::Invalid(format!("there is no car called {car}"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Slots that some cars have nothing for, which their shops leave out.
    const OWN: [Slot; 3] = [Slot::Trunk, Slot::Louver, Slot::Fitment];
    use crate::part::Group;

    fn garage() -> Garage {
        garage_with("hatch")
    }

    fn garage_with(car: &str) -> Garage {
        let models = CarModel::shipped().unwrap();
        Garage::new(Catalog::shipped().unwrap(), models, car).unwrap()
    }

    fn every_garage() -> impl Iterator<Item = Garage> {
        let models = CarModel::shipped().unwrap();
        models.into_iter().map(|model| garage_with(&model.id))
    }

    #[test]
    fn the_stock_car_has_believable_figures() {
        let f = garage().figures().unwrap();
        assert!((75.0..115.0).contains(&f.power_cv), "{f:?}");
        assert!((8.0..13.0).contains(&f.sprint_s), "{f:?}");
        assert!((160.0..205.0).contains(&f.top_kmh), "{f:?}");
        assert!((28.0..45.0).contains(&f.stop_m), "{f:?}");
        assert!(f.corner_wet_g < f.corner_dry_g, "{f:?}");
    }

    /// The least and the most.
    type Range = [f32; 2];

    /// Power, cv, from standing still to 100 km/h, s, and top speed, km/h.
    const REMEMBERED: [(&str, Range, Range, Range); 20] = [
        // The cheapest: the slowest of the small ones, and the lightest.
        ("unico", [52.0, 60.0], [11.0, 15.0], [140.0, 160.0]),
        // The beetle: an air-cooled engine behind the axle, all torque and no top speed.
        ("fuzue", [54.0, 64.0], [11.0, 15.0], [128.0, 146.0]),
        // The other one litre, light on its feet too.
        ("seta", [62.0, 78.0], [10.0, 14.0], [150.0, 175.0]),
        // The small rear-driven sedan.
        ("charrete", [76.0, 90.0], [9.0, 13.0], [148.0, 168.0]),
        // The empty pickup: the engine of a family car and nothing over the rear axle.
        ("saideira", [82.0, 96.0], [9.0, 12.5], [155.0, 175.0]),
        // The family one: a small engine that likes to sing.
        ("pareo", [74.0, 86.0], [9.5, 12.5], [162.0, 182.0]),
        // The round one: no more power than the pickup, but light and slippery.
        ("bolota", [82.0, 96.0], [8.0, 11.0], [170.0, 188.0]),
        // Sixteen valves: the first hatch that runs near the GTI on a long straight.
        ("firula", [104.0, 118.0], [8.0, 11.0], [186.0, 200.0]),
        // The GTI: the quick one, until the straight six turns up.
        ("gole", [112.0, 128.0], [6.0, 8.5], [178.0, 200.0]),
        ("topazio", [160.0, 176.0], [5.5, 8.5], [182.0, 206.0]),
        ("hatch", [90.0, 104.0], [7.5, 10.0], [178.0, 196.0]),
        // It sleeps up to six thousand turns and then goes past the straight six.
        ("civico", [184.0, 200.0], [5.5, 8.0], [208.0, 228.0]),
        // The turbo that the whole street wanted at the end of the nineties.
        ("galope", [172.0, 188.0], [5.6, 7.9], [218.0, 236.0]),
        // The big sedan: all torque, and in no hurry.
        ("moleza", [105.0, 115.0], [7.9, 9.0], [178.0, 190.0]),
        // Four driven wheels and a turbo: nothing else gets off the line like it.
        ("lanca", [285.0, 305.0], [4.5, 6.0], [236.0, 256.0]),
        // The van that carries everybody, with the engine of the beetle.
        ("comboio", [54.0, 62.0], [18.0, 26.0], [112.0, 130.0]),
        // The work truck: a lorry's diesel, two tonnes, and no hurry at all.
        ("devinte", [88.0, 96.0], [21.0, 25.0], [122.0, 133.0]),
        // The family van dressed for the mud: tall, heavy and as wide as a wall.
        ("dobro", [109.0, 119.0], [10.0, 11.8], [158.0, 174.0]),
        ("hilario", [165.0, 177.0], [9.8, 12.0], [174.0, 188.0]),
        ("coroa", [146.0, 162.0], [8.3, 10.8], [194.0, 212.0]),
    ];

    #[test]
    fn each_car_is_what_people_remember() {
        let figures = |car: &str| garage_with(car).figures().unwrap();
        for (car, power_cv, sprint_s, top_kmh) in REMEMBERED {
            let is = figures(car);
            let fits = |[least, most]: Range, x: f32| (least..most).contains(&x);
            assert!(fits(power_cv, is.power_cv), "{car}: {is:?}");
            assert!(fits(sprint_s, is.sprint_s), "{car}: {is:?}");
            assert!(fits(top_kmh, is.top_kmh), "{car}: {is:?}");
        }
        let models = CarModel::shipped().unwrap();
        for model in models.iter().filter(|m| m.for_sale) {
            let known = REMEMBERED.iter().any(|(car, ..)| *car == model.id);
            assert!(known, "nobody said how {} should go", model.id);
        }
        let lighter = [
            ("unico", "seta"),
            ("seta", "hatch"),
            ("seta", "pareo"),
            ("bolota", "saideira"),
            ("hatch", "firula"),
        ];
        for (light, heavy) in lighter {
            assert!(
                figures(light).mass_kg < figures(heavy).mass_kg,
                "{light} {heavy}"
            );
        }
        assert!(figures("fuzue").torque_nm > figures("seta").torque_nm);
    }

    #[test]
    fn the_first_cars_go_better_the_more_they_cost() {
        let rating = [
            "unico", "fuzue", "seta", "charrete", "saideira", "pareo", "bolota", "hatch", "firula",
            "gole", "topazio",
        ]
        .map(|car| garage_with(car).figures().unwrap().rating());
        assert!(rating.is_sorted_by(|a, b| a < b), "{rating:?}");
    }

    #[test]
    fn the_patrol_is_not_for_sale_and_keeps_up() {
        let models = CarModel::shipped().unwrap();
        let kept: Vec<_> = models.iter().filter(|car| !car.for_sale).collect();
        assert_eq!(
            kept.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            ["giro"]
        );
        assert!(kept.iter().all(|car| !car.starter));
        let [patrol, hatch] = ["giro", "hatch"].map(|car| garage_with(car).figures().unwrap());
        assert!((108.0..130.0).contains(&patrol.power_cv), "{patrol:?}");
        assert!((patrol.sprint_s - hatch.sprint_s).abs() < 0.4, "{patrol:?}");
        assert!((patrol.top_kmh - hatch.top_kmh).abs() < 8.0, "{patrol:?}");
        assert!(
            (patrol.corner_dry_g - hatch.corner_dry_g).abs() < 0.04,
            "{patrol:?}"
        );
    }

    #[test]
    fn a_bigger_engine_wakes_up_a_weak_car_the_most() {
        let gain = |car: &str| {
            let garage = garage_with(car);
            let swap = Some("engine/junkyard-swap");
            let [before, after] = [None, swap].map(|p| garage.figures_with(Slot::Engine, p));
            after.unwrap().torque_nm / before.unwrap().torque_nm
        };
        let [seta, hatch, gole] = ["seta", "hatch", "gole"].map(gain);
        assert!(seta > 1.8 && seta > hatch && hatch > gole && gole > 1.1);
    }

    #[test]
    fn cars_wait_where_they_were_parked() {
        let mut garage = garage();
        garage.set_tint(Tint::Body, Some("ipe"));
        assert!(garage.drive("gole") && !garage.drive("spaceship"));
        assert_eq!(garage.setup().car, "gole");
        assert_eq!(garage.paint(), garage.model("gole").unwrap().paint);
        garage.set_tint(Tint::Body, Some("cone"));
        assert!(garage.drive("hatch") && garage.drive("hatch"));
        assert_eq!(garage.paint().id, "ipe");
        assert_eq!(garage.setup_of("gole").unwrap().paint, "cone");
        assert_ne!(
            garage.spec_of("gole").unwrap().name,
            garage.spec().unwrap().name
        );

        let text = toml::to_string(garage.fleet()).unwrap();
        let mut other = garage_with("seta");
        assert!(other.restore(Fleet::from_toml(&text).unwrap()).is_empty());
        assert_eq!(other.fleet(), garage.fleet());
        // A car that left the game takes nobody along.
        let gone = text.replacen("\"hatch\"", "\"gone\"", 1);
        assert_eq!(other.restore(Fleet::from_toml(&gone).unwrap()), ["gone"]);
        assert_eq!(other.setup().car, "gole");

        garage.forget("gole");
        assert_eq!(garage.fleet().all().count(), 1);
    }

    #[test]
    fn every_part_fits_every_car_and_can_be_felt() {
        for garage in every_garage() {
            feel_every_part(&garage);
        }
    }

    fn feel_every_part(garage: &Garage) {
        let stock = garage.figures().unwrap();
        let shift_time = garage.spec().unwrap().gearbox.shift_time_s;
        for &slot in Slot::ALL {
            let shelf = garage.shelf(slot);
            let some = shelf.len() >= 2 || OWN.contains(&slot);
            assert!(some, "{slot:?} has nothing to choose from");
            for part in shelf {
                assert!(!part.about.is_empty(), "{}", part.id);
                let spec = garage.spec_with(slot, Some(&part.id)).unwrap();
                let f = Figures::of(&spec);
                let sane = f.sprint_s < 27.0 && f.top_kmh < 320.0 && f.stop_m < 70.0;
                assert!(sane, "{}: {f:?}", part.id);
                let changed = f != stock
                    || spec.gearbox.shift_time_s != shift_time
                    || spec.lowering_m != 0.0
                    || spec.front.diff_lock.max(spec.rear.diff_lock) > 0.0
                    || slot.group() != Group::Mechanics;
                assert!(changed, "{} does nothing", part.id);
            }
        }
    }

    #[test]
    fn each_shop_leaves_out_what_does_not_go_with_the_car() {
        let mut garage = garage_with("gole");
        for model in CarModel::shipped().unwrap() {
            for id in &model.without {
                assert!(garage.catalog().get(id).is_some(), "{}: no {id}", model.id);
            }
            let varal = garage.catalog().get("wing/clothesline").unwrap();
            assert!(model.suits(varal), "{}", model.id);
            for &slot in Slot::ALL {
                let shelf = garage.catalog().of(slot);
                let offered = |part: &&&Part| part.fits(&model.id) && model.suits(part);
                let left = shelf.iter().filter(offered).count();
                // The van has no hood: the nose ends at the windscreen.
                let bare = model.id == "comboio" && slot == Slot::Hood;
                assert!(
                    if bare {
                        left == 0
                    } else {
                        left >= 2 || OWN.contains(&slot)
                    },
                    "{}: {left} parts for {slot:?}",
                    model.id
                );
            }
        }
        // It follows the car, and what is already the player's still goes on.
        assert!(!garage.suits("exhaust/quad") && garage.suits("hood/blower"));
        garage.install(Slot::Exhaust, Some("exhaust/quad")).unwrap();
        assert!(garage.drive("hatch"));
        assert!(garage.suits("exhaust/quad") && !garage.suits("hood/blower"));
    }

    #[test]
    fn wings_follow_the_lines_of_the_car() {
        const WORDS: [&str; 5] = ["round", "square", "hatch", "trunk", "bed"];
        let catalog = Catalog::shipped().unwrap();
        let known = |word: &String| WORDS.contains(&word.as_str());
        assert!(catalog.all().all(|part| part.body.iter().all(known)));
        for model in CarModel::shipped().unwrap() {
            assert!(
                model.body.iter().all(known),
                "{}: {:?}",
                model.id,
                model.body
            );
            if !model.for_sale || model.body.is_empty() {
                continue;
            }
            let wings = catalog.of(Slot::Wing);
            let offered = wings.iter().filter(|w| w.fits(&model.id) && model.suits(w));
            let (own, any): (Vec<&&Part>, Vec<&&Part>) =
                offered.partition(|w| !w.body.is_empty() || !w.cars.is_empty());
            assert!(
                own.len() >= 2,
                "{}: {} wings of its own",
                model.id,
                own.len()
            );
            assert!(own.len() + any.len() >= 3, "{}", model.id);
        }
    }

    #[test]
    fn some_parts_are_made_for_one_car() {
        let models = CarModel::shipped().unwrap();
        let known = |id: &String| models.iter().any(|model| model.id == *id);
        for part in Catalog::shipped().unwrap().all() {
            assert!(part.cars.iter().all(known), "{}: {:?}", part.id, part.cars);
        }
        let wall = Some("trunk/wall");
        let mut garage = garage_with("saideira");
        let empty = garage.spec().unwrap().mass_kg;
        garage.install(Slot::Trunk, wall).unwrap();
        assert!(garage.look().speakers > 0.9 && garage.spec().unwrap().mass_kg > empty + 100.0);
        assert!(garage.drive("hatch"));
        assert!(garage.install(Slot::Trunk, wall).is_err());
        assert!(
            garage
                .shelf(Slot::Trunk)
                .iter()
                .all(|p| p.id != "trunk/wall")
        );
        // A file that says otherwise loses the part and keeps the car.
        let mut odd = Setup::stock("hatch");
        odd.put(Slot::Trunk, wall);
        let parked = Vec::new();
        assert_eq!(garage.restore(Fleet { car: odd, parked }), ["trunk/wall"]);
        assert_eq!(garage.setup().car, "hatch");
    }

    #[test]
    fn any_mix_of_parts_still_drives() {
        for mut garage in every_garage() {
            drive_any_mix(&mut garage);
        }
    }

    /// One of each shelf at a time, then the last of every shelf together.
    fn drive_any_mix(garage: &mut Garage) {
        for turn in 0..6 {
            for &slot in Slot::ALL {
                let shelf = garage.shelf(slot);
                if shelf.is_empty() {
                    continue;
                }
                let id = shelf[turn % shelf.len()].id.clone();
                garage.install(slot, Some(&id)).unwrap();
            }
            let f = garage.figures().unwrap();
            assert!(f.sprint_s.is_finite() && f.power_cv > 50.0, "{f:?}");
        }
        // And with everything turned as far as it goes, both ways.
        for side in 0..2 {
            for knob in Knob::ALL {
                let (least, most) = knob.range();
                garage.turn(knob, [least, most][side]).unwrap();
                assert!(garage.reading(knob).unwrap().is_finite(), "{knob:?}");
            }
            let f = garage.figures().unwrap();
            assert!(f.sprint_s.is_finite() && f.stop_m < 80.0, "{f:?}");
        }
    }

    /// The first part of a slot that can be set up.
    fn adjustable(garage: &Garage, slot: Slot) -> String {
        let shelf = garage.catalog().of(slot);
        shelf.iter().find(|p| p.adjustable).unwrap().id.clone()
    }

    #[test]
    fn a_knob_turns_only_with_the_part_that_has_it() {
        let mut garage = garage();
        for knob in Knob::ALL {
            let Some(slot) = knob.slot() else { continue };
            garage.turn(knob, 3).unwrap();
            let before = garage.reading(knob).unwrap();
            assert!(!garage.can_turn(knob), "{knob:?}");
            garage.turn(knob, 0).unwrap();
            if !matches!(knob, Knob::Damping | Knob::WingAngle) {
                assert_eq!(garage.reading(knob).unwrap(), before, "{knob:?}");
            }

            let id = adjustable(&garage, slot);
            garage.install(slot, Some(&id)).unwrap();
            assert!(garage.can_turn(knob), "{knob:?}");
            let as_it_came = garage.reading(knob).unwrap();
            garage.turn(knob, 3).unwrap();
            assert_ne!(garage.reading(knob).unwrap(), as_it_came, "{knob:?}");
            garage.turn(knob, 0).unwrap();
            garage.install(slot, None).unwrap();
        }
        assert!(garage.setup().tuning.is_empty());
    }

    #[test]
    fn figures_follow_the_wing_the_turbo_and_the_camber() {
        let mut garage = garage();
        let stock = garage.figures().unwrap();
        let turbo = garage
            .figures_with(Slot::Turbo, Some("turbo/backyard"))
            .unwrap();
        assert!(turbo.power_cv > 1.4 * stock.power_cv, "{turbo:?}");
        assert!(turbo.sprint_s < stock.sprint_s && turbo.rating() > stock.rating());
        let id = adjustable(&garage, Slot::Wing);
        garage.install(Slot::Wing, Some(&id)).unwrap();
        let winged = garage.figures().unwrap();
        assert!(winged.corner_fast_g > stock.corner_fast_g && winged.top_kmh < stock.top_kmh);
        assert!((winged.corner_dry_g - stock.corner_dry_g).abs() < 0.02);
        let id = adjustable(&garage, Slot::Suspension);
        garage.install(Slot::Suspension, Some(&id)).unwrap();
        let upright = garage.figures().unwrap().corner_dry_g;
        garage.turn(Knob::CamberFront, 3).unwrap();
        garage.turn(Knob::CamberRear, 3).unwrap();
        assert!(garage.figures().unwrap().corner_dry_g > upright);
    }

    #[test]
    fn figures_tell_nitros_differentials_and_springs_apart() {
        for garage in every_garage() {
            let stock = garage.figures().unwrap();
            assert_eq!(stock.sprint_nitro_s, stock.sprint_s);
            assert_eq!(stock.lowering_m, [0.0; 2]);
            let (mut sprint, mut rating) = (stock.sprint_s, stock.rating());
            for id in ["nitro/small", "nitro/street", "nitro/double"] {
                let fed = garage.figures_with(Slot::Nitro, Some(id)).unwrap();
                assert!(fed.sprint_nitro_s < sprint && fed.rating() > rating, "{id}");
                (sprint, rating) = (fed.sprint_nitro_s, fed.rating());
            }
            for slot in [Slot::Differential, Slot::Suspension] {
                let mut seen = vec![(stock.diff_lock, stock.lowering_m, stock.spring_hz)];
                for part in garage.shelf(slot) {
                    let f = garage.figures_with(slot, Some(&part.id)).unwrap();
                    let own = (f.diff_lock, f.lowering_m, f.spring_hz);
                    assert!(!seen.contains(&own), "{} looks like another", part.id);
                    seen.push(own);
                }
            }
        }
    }

    #[test]
    fn putting_the_original_back_undoes_everything() {
        let mut garage = garage();
        let stock = garage.figures().unwrap();
        for &slot in Slot::ALL {
            let Some(id) = garage.shelf(slot).first().map(|part| part.id.clone()) else {
                continue;
            };
            garage.install(slot, Some(&id)).unwrap();
            garage.install(slot, None).unwrap();
        }
        assert_eq!(garage.figures().unwrap(), stock);
        assert!(garage.setup().parts.is_empty());
    }

    #[test]
    fn a_part_only_goes_where_it_fits() {
        let mut garage = garage();
        let tire = garage.catalog().of(Slot::Tires)[0].id.clone();
        assert!(garage.install(Slot::Engine, Some(&tire)).is_err());
        assert!(
            garage
                .install(Slot::Engine, Some("engine/warp-drive"))
                .is_err()
        );
        assert_eq!(garage.setup(), &Setup::stock("hatch"));
    }

    #[test]
    fn a_saved_garage_comes_back_and_lost_parts_do_not_break_it() {
        let mut garage = garage();
        for slot in [Slot::Tires, Slot::Exhaust] {
            let id = garage.catalog().of(slot)[1].id.clone();
            garage.install(slot, Some(&id)).unwrap();
        }
        garage.set_tint(Tint::Body, Some("ipe"));
        garage.set_tint(Tint::Neon, Some("motel"));
        garage.turn(Knob::Pressure, -2).unwrap();
        let text = toml::to_string(garage.fleet()).unwrap();
        let mut other = garage_with("hatch");
        assert!(other.restore(Fleet::from_toml(&text).unwrap()).is_empty());
        assert_eq!(other.setup(), garage.setup());

        let mut old = garage.setup().clone();
        old.put(Slot::Engine, Some("engine/gone"));
        old.paint = "gone".to_owned();
        old.tints.insert("wheels".to_owned(), "gone".to_owned());
        old.tuning.insert("gone".to_owned(), 3);
        let old = Fleet {
            car: old,
            parked: Vec::new(),
        };
        assert_eq!(other.restore(old), ["engine/gone"]);
        assert_eq!(other.paint(), &Paint::ALL[0]);
        assert!(other.installed(Slot::Tires).is_some());
        assert_eq!(other.tint(Tint::Wheels), None);
        assert_eq!(other.tint(Tint::Neon).unwrap().id, "motel");
        assert_eq!(other.setup().tuning.len(), 1);

        // A file from before the turbo had a shelf of its own.
        let first = "version = 1\ncar = \"hatch\"\npaint = \"ipe\"\n\
                     [parts]\nengine = \"engine/backyard-turbo\"\ntires = \"tires/sport\"";
        assert!(other.restore(Fleet::from_toml(first).unwrap()).is_empty());
        assert_eq!(other.installed(Slot::Turbo).unwrap().id, "turbo/backyard");
        assert!(other.installed(Slot::Engine).is_none());

        assert!(Fleet::from_toml("version = 99\ncar = \"hatch\"\npaint = \"ipe\"").is_err());
        assert!(Fleet::from_toml("nonsense").is_err());
    }
}
