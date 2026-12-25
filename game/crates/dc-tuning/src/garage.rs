//! The garage as a screen sees it: what is on the car, what could be, and what
//! would change.

use std::collections::BTreeMap;

use dc_vehicle::{Damage, SpecError, VehicleSpec};

use crate::catalog::Catalog;
use crate::figures::Figures;
use crate::knob::Knob;
use crate::paint::{Paint, Tint};
use crate::part::{Part, Slot};
use crate::setup::Setup;

/// What shows and sounds, all parts together.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CarLook {
    /// Style of the part in each slot that does not have the original one.
    pub styles: BTreeMap<Slot, String>,
    pub exhaust_noise: f32,
}

#[derive(Debug, Clone)]
pub struct Garage {
    catalog: Catalog,
    chassis: VehicleSpec,
    setup: Setup,
}

impl Garage {
    pub fn new(catalog: Catalog, chassis: VehicleSpec, car: &str) -> Self {
        Self {
            catalog,
            chassis,
            setup: Setup::stock(car),
        }
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    /// Takes a saved setup. Parts the game no longer has go back to the
    /// original, and their ids come back.
    pub fn restore(&mut self, mut setup: Setup) -> Vec<String> {
        let fits = |key: &String, id: &String| {
            let slot = self.catalog.get(id).and_then(Part::slot);
            slot.is_some_and(|s| s.key() == key)
        };
        let mut lost = Vec::new();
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
        self.setup = setup;
        lost
    }

    pub fn installed(&self, slot: Slot) -> Option<&Part> {
        self.catalog.get(self.setup.part(slot)?)
    }

    /// `None` puts the original back. Refuses, changing nothing, a part that
    /// does not exist, does not fit the slot or makes the car impossible.
    pub fn install(&mut self, slot: Slot, part: Option<&str>) -> Result<(), SpecError> {
        let next = self.with(slot, part)?;
        self.assemble(&next)?;
        self.setup = next;
        Ok(())
    }

    pub fn paint(&self) -> &'static Paint {
        Paint::find(&self.setup.paint)
    }

    pub fn tint(&self, tint: Tint) -> Option<&'static Paint> {
        self.setup.tint(tint)
    }

    pub fn set_tint(&mut self, tint: Tint, id: Option<&str>) {
        self.setup.set_tint(tint, id);
    }

    /// Whether the part on the car lets the player turn this.
    pub fn can_turn(&self, knob: Knob) -> bool {
        self.turns(&self.setup, knob)
    }

    pub fn turn(&mut self, knob: Knob, step: i32) -> Result<(), SpecError> {
        let mut next = self.setup.clone();
        next.turn(knob, step);
        self.assemble(&next)?;
        self.setup = next;
        Ok(())
    }

    /// Everything back to where the parts came.
    pub fn untune(&mut self) {
        self.setup.tuning.clear();
    }

    pub fn reading(&self, knob: Knob) -> Result<f32, SpecError> {
        Ok(knob.reading(&self.spec()?, self.setup.step(knob)))
    }

    pub fn damage(&self) -> &Damage {
        &self.setup.damage
    }

    /// The car came back like this, or left the workshop like this.
    pub fn set_damage(&mut self, damage: Damage) {
        self.setup.damage = damage;
    }

    /// The car with everything that is on it.
    pub fn spec(&self) -> Result<VehicleSpec, SpecError> {
        self.assemble(&self.setup)
    }

    /// The car if this part were on it.
    pub fn spec_with(&self, slot: Slot, part: Option<&str>) -> Result<VehicleSpec, SpecError> {
        self.assemble(&self.with(slot, part)?)
    }

    pub fn figures(&self) -> Result<Figures, SpecError> {
        Ok(Figures::of(&self.spec()?))
    }

    pub fn figures_with(&self, slot: Slot, part: Option<&str>) -> Result<Figures, SpecError> {
        Ok(Figures::of(&self.spec_with(slot, part)?))
    }

    /// What shows and sounds now.
    pub fn look(&self) -> CarLook {
        self.look_with(&self.setup)
    }

    /// The looks if this part were on the car.
    pub fn look_if(&self, slot: Slot, part: Option<&str>) -> CarLook {
        self.with(slot, part)
            .map_or_else(|_| self.look(), |setup| self.look_with(&setup))
    }

    fn look_with(&self, setup: &Setup) -> CarLook {
        let mut out = CarLook::default();
        for (slot, part) in self.parts_of(setup) {
            out.styles.insert(slot, part.look.style.clone());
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
            let fits = self.catalog.get(id).and_then(Part::slot) == Some(slot);
            if !fits {
                return Err(SpecError::Invalid(format!(
                    "no part {id} for the {} slot",
                    slot.key()
                )));
            }
        }
        let mut next = self.setup.clone();
        next.put(slot, part);
        Ok(next)
    }

    fn parts_of<'a>(&'a self, setup: &'a Setup) -> impl Iterator<Item = (Slot, &'a Part)> {
        Slot::ALL
            .iter()
            .filter_map(|slot| Some((*slot, self.catalog.get(setup.part(*slot)?)?)))
    }

    fn assemble(&self, setup: &Setup) -> Result<VehicleSpec, SpecError> {
        let mut spec = self.chassis.clone();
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::part::Group;

    const HATCH: &str = include_str!("../../../data/cars/hatch.toml");

    fn garage() -> Garage {
        let chassis = VehicleSpec::from_toml(HATCH).unwrap();
        Garage::new(Catalog::shipped().unwrap(), chassis, "hatch")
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

    #[test]
    fn every_part_fits_the_car_and_can_be_felt() {
        let garage = garage();
        let stock = garage.figures().unwrap();
        for &slot in Slot::ALL {
            let shelf = garage.catalog().of(slot);
            assert!(shelf.len() >= 2, "{slot:?} has nothing to choose from");
            for part in shelf {
                assert!(!part.about.is_empty(), "{}", part.id);
                let spec = garage.spec_with(slot, Some(&part.id)).unwrap();
                let f = Figures::of(&spec);
                let sane = f.sprint_s < 20.0 && f.top_kmh < 320.0 && f.stop_m < 70.0;
                assert!(sane, "{}: {f:?}", part.id);
                let changed = f != stock
                    || spec.gearbox.shift_time_s != garage.chassis.gearbox.shift_time_s
                    || spec.lowering_m != 0.0
                    || spec.front.diff_lock > 0.0
                    || slot.group() != Group::Mechanics;
                assert!(changed, "{} does nothing", part.id);
            }
        }
    }

    #[test]
    fn any_mix_of_parts_still_drives() {
        // One of each shelf at a time, then the last of every shelf together.
        let mut garage = garage();
        for turn in 0..6 {
            for &slot in Slot::ALL {
                let shelf = garage.catalog().of(slot);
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
    fn putting_the_original_back_undoes_everything() {
        let mut garage = garage();
        let stock = garage.figures().unwrap();
        for &slot in Slot::ALL {
            let id = garage.catalog().of(slot)[0].id.clone();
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
        let text = garage.setup().to_toml().unwrap();
        let mut other = Garage {
            setup: Setup::stock("hatch"),
            ..garage.clone()
        };
        assert!(other.restore(Setup::from_toml(&text).unwrap()).is_empty());
        assert_eq!(other.setup(), garage.setup());

        let mut old = garage.setup().clone();
        old.put(Slot::Engine, Some("engine/gone"));
        old.paint = "gone".to_owned();
        old.tints.insert("wheels".to_owned(), "gone".to_owned());
        old.tuning.insert("gone".to_owned(), 3);
        assert_eq!(other.restore(old), ["engine/gone"]);
        assert_eq!(other.paint(), &Paint::ALL[0]);
        assert!(other.installed(Slot::Tires).is_some());
        assert_eq!(other.tint(Tint::Wheels), None);
        assert_eq!(other.tint(Tint::Neon).unwrap().id, "motel");
        assert_eq!(other.setup().tuning.len(), 1);

        // A file from before the turbo had a shelf of its own.
        let first = "version = 1\ncar = \"hatch\"\npaint = \"ipe\"\n\
                     [parts]\nengine = \"engine/backyard-turbo\"\ntires = \"tires/sport\"";
        assert!(other.restore(Setup::from_toml(first).unwrap()).is_empty());
        assert_eq!(other.installed(Slot::Turbo).unwrap().id, "turbo/backyard");
        assert!(other.installed(Slot::Engine).is_none());

        assert!(Setup::from_toml("version = 99\ncar = \"hatch\"\npaint = \"ipe\"").is_err());
        assert!(Setup::from_toml("nonsense").is_err());
    }
}
