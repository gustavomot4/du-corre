//! `DcGarage`: the garage screen's view model. It turns `dc_tuning::Garage`
//! into dictionaries and a signal; every rule lives over there.

use dc_tuning::{Catalog, Figures, Garage, Look, Paint, Part, Setup, Slot};
use dc_vehicle::{Damage, SpecError, VehicleSpec};
use godot::prelude::*;

use crate::car::{DEFAULT_SPEC, DcCar};

/// The only car so far, by the name of its sheet.
const CAR: &str = "hatch";

#[derive(GodotClass)]
#[class(base = RefCounted)]
pub struct DcGarage {
    garage: Option<Garage>,
    base: Base<RefCounted>,
}

#[godot_api]
impl IRefCounted for DcGarage {
    fn init(base: Base<RefCounted>) -> Self {
        Self {
            garage: open(),
            base,
        }
    }
}

fn open() -> Option<Garage> {
    let catalog = Catalog::shipped()
        .inspect_err(|error| godot_error!("DcGarage: {error}"))
        .ok()?;
    let chassis = VehicleSpec::from_toml(DEFAULT_SPEC)
        .inspect_err(|error| godot_error!("DcGarage: {error}"))
        .ok()?;
    Some(Garage::new(catalog, chassis, CAR))
}

#[godot_api]
impl DcGarage {
    /// Something on the car is different now.
    #[signal]
    fn changed();

    /// Keys of the places for parts, in the order to show them.
    #[func]
    fn slots() -> PackedStringArray {
        Slot::ALL.iter().map(|s| GString::from(s.key())).collect()
    }

    /// Id of the part in a slot; empty for the original one.
    #[func]
    fn installed(&self, slot: GString) -> GString {
        let part = self
            .garage
            .as_ref()
            .zip(slot_of(&slot))
            .and_then(|(garage, slot)| garage.installed(slot));
        part.map_or_else(GString::new, |p| GString::from(p.id.as_str()))
    }

    /// What fits a slot: `{id, name, brand, about, price}`. The original part
    /// is not listed; its id is the empty string.
    #[func]
    fn shelf(&self, slot: GString) -> Array<VarDictionary> {
        let Some((garage, slot)) = self.garage.as_ref().zip(slot_of(&slot)) else {
            return Array::new();
        };
        let describe = |part: &Part| {
            vdict! {
                "id" => part.id.as_str(),
                "name" => part.name.as_str(),
                "brand" => part.brand.as_str(),
                "about" => part.about.as_str(),
                "price" => i64::from(part.price),
            }
        };
        garage
            .catalog()
            .of(slot)
            .into_iter()
            .map(describe)
            .collect()
    }

    /// Puts a part on the car, or the original back when `id` is empty.
    #[func]
    fn install(&mut self, slot: GString, id: GString) -> bool {
        let id = id.to_string();
        let Some((garage, slot)) = self.garage.as_mut().zip(slot_of(&slot)) else {
            return false;
        };
        if let Err(error) = garage.install(slot, wanted(&id)) {
            godot_error!("DcGarage: {error}");
            return false;
        }
        self.signals().changed().emit();
        true
    }

    /// What the car does now: power, torque, weight and times.
    #[func]
    fn figures(&self) -> VarDictionary {
        self.garage
            .as_ref()
            .and_then(|g| report(g.figures()))
            .unwrap_or_default()
    }

    /// What it would do with this part on.
    #[func]
    fn figures_if(&self, slot: GString, id: GString) -> VarDictionary {
        let id = id.to_string();
        self.garage
            .as_ref()
            .zip(slot_of(&slot))
            .and_then(|(garage, slot)| report(garage.figures_with(slot, wanted(&id))))
            .unwrap_or_default()
    }

    /// How the car shows its parts: `{wheels, exhaust, exhaust_noise,
    /// lowering_m, color}`.
    #[func]
    fn look(&self) -> VarDictionary {
        self.garage.as_ref().map_or_else(VarDictionary::new, |g| {
            dress(&g.look(), g.spec().ok(), g.paint())
        })
    }

    /// The same, as if this part were on.
    #[func]
    fn look_if(&self, slot: GString, id: GString) -> VarDictionary {
        let id = id.to_string();
        let found = self.garage.as_ref().zip(slot_of(&slot));
        found.map_or_else(VarDictionary::new, |(g, slot)| {
            let part = wanted(&id);
            dress(
                &g.look_if(slot, part),
                g.spec_with(slot, part).ok(),
                g.paint(),
            )
        })
    }

    /// The colours there are: `{id, name, color}`.
    #[func]
    fn paints() -> Array<VarDictionary> {
        let describe = |paint: &Paint| {
            vdict! { "id" => paint.id, "name" => paint.name, "color" => color_of(paint) }
        };
        Paint::ALL.iter().map(describe).collect()
    }

    #[func]
    fn paint(&self) -> GString {
        self.garage
            .as_ref()
            .map_or_else(GString::new, |g| GString::from(g.paint().id))
    }

    #[func]
    fn set_paint(&mut self, id: GString) {
        if let Some(garage) = self.garage.as_mut() {
            garage.set_paint(&id.to_string());
            self.signals().changed().emit();
        }
    }

    /// Notes the state the car is in, to save it. Does nothing if it has not
    /// changed.
    #[func]
    fn note_damage(&mut self, car: Gd<DcCar>) {
        let damage = car.bind().damage().clone();
        self.set_damage(damage);
    }

    /// What there is to repair, each 0..1: `{mechanical, bodywork}`.
    #[func]
    fn harm(&self) -> VarDictionary {
        let harm = |of: fn(&Damage) -> f32| self.garage.as_ref().map_or(0.0, |g| of(g.damage()));
        vdict! {
            "mechanical" => harm(Damage::mechanical),
            "bodywork" => harm(Damage::bodywork),
        }
    }

    /// Mends what makes it go (`mechanical`) or the body, the lamps and the
    /// glass (`bodywork`).
    #[func]
    fn repair(&mut self, what: GString) {
        let Some(mut damage) = self.garage.as_ref().map(|g| g.damage().clone()) else {
            return;
        };
        match what.to_string().as_str() {
            "mechanical" => damage.repair_mechanical(),
            "bodywork" => damage.repair_bodywork(),
            other => godot_error!("DcGarage: cannot repair {other}"),
        }
        self.set_damage(damage);
    }

    /// Everything on the car as text, for the save file.
    #[func]
    fn saved(&self) -> GString {
        let text = self.garage.as_ref().map(|g| g.setup().to_toml());
        match text {
            Some(Ok(text)) => GString::from(text.as_str()),
            Some(Err(error)) => {
                godot_error!("DcGarage: could not save: {error}");
                GString::new()
            }
            None => GString::new(),
        }
    }

    /// Takes back a text from `saved`. False, changing nothing, if it cannot
    /// be read.
    #[func]
    fn restore(&mut self, text: GString) -> bool {
        match Setup::from_toml(&text.to_string()) {
            Ok(setup) => {
                self.put_on(setup);
                true
            }
            Err(error) => {
                godot_warn!("DcGarage: saved garage not used: {error}");
                false
            }
        }
    }
}

impl DcGarage {
    pub fn part(&self, id: &str) -> Option<&Part> {
        self.garage.as_ref()?.catalog().get(id)
    }

    pub fn setup(&self) -> Option<&Setup> {
        Some(self.garage.as_ref()?.setup())
    }

    /// Puts a whole saved car on, as `restore` does with its text.
    pub fn put_on(&mut self, setup: Setup) {
        let Some(garage) = self.garage.as_mut() else {
            return;
        };
        for id in garage.restore(setup) {
            godot_warn!("DcGarage: {id} no longer exists; the original part is back");
        }
        self.signals().changed().emit();
    }

    pub fn damage(&self) -> Option<&Damage> {
        self.garage.as_ref().map(Garage::damage)
    }

    fn set_damage(&mut self, damage: Damage) {
        let Some(garage) = self.garage.as_mut().filter(|g| *g.damage() != damage) else {
            return;
        };
        garage.set_damage(damage);
        self.signals().changed().emit();
    }

    /// The car sheet with everything on it, and how loud its exhaust is.
    pub fn car(&self) -> Option<(VehicleSpec, f32)> {
        let garage = self.garage.as_ref()?;
        Some((garage.spec().ok()?, garage.look().exhaust_noise))
    }

    /// The car sheet as if this part were on it.
    pub fn car_with(&self, slot: &GString, id: &GString) -> Option<VehicleSpec> {
        let slot = slot_of(slot)?;
        let id = id.to_string();
        self.garage
            .as_ref()?
            .spec_with(slot, wanted(&id))
            .inspect_err(|error| godot_error!("DcGarage: {error}"))
            .ok()
    }
}

fn wanted(id: &str) -> Option<&str> {
    (!id.is_empty()).then_some(id)
}

fn slot_of(key: &GString) -> Option<Slot> {
    let slot = Slot::from_key(&key.to_string());
    if slot.is_none() {
        godot_error!("DcGarage: no slot called {key}");
    }
    slot
}

fn report(figures: Result<Figures, SpecError>) -> Option<VarDictionary> {
    let f = figures
        .inspect_err(|error| godot_error!("DcGarage: {error}"))
        .ok()?;
    Some(vdict! {
        "power_cv" => f.power_cv,
        "power_rpm" => f.power_rpm,
        "torque_nm" => f.torque_nm,
        "torque_rpm" => f.torque_rpm,
        "mass_kg" => f.mass_kg,
        "sprint_s" => f.sprint_s,
        "top_kmh" => f.top_kmh,
        "stop_m" => f.stop_m,
        "corner_dry_g" => f.corner_dry_g,
        "corner_wet_g" => f.corner_wet_g,
    })
}

fn dress(look: &Look, spec: Option<VehicleSpec>, paint: &Paint) -> VarDictionary {
    vdict! {
        "wheels" => look.wheels.as_str(),
        "exhaust" => look.exhaust.as_str(),
        "exhaust_noise" => look.exhaust_noise,
        "lowering_m" => spec.map_or(0.0, |s| s.lowering_m),
        "color" => color_of(paint),
    }
}

fn color_of(paint: &Paint) -> Color {
    let [_, r, g, b] = paint.hex.to_be_bytes();
    Color::from_rgba8(r, g, b, 255)
}
