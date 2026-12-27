//! `DcGarage`: the garage screen's view model. It turns `dc_tuning::Garage`
//! into dictionaries and a signal; every rule lives over there.

use std::sync::OnceLock;

use dc_tuning::{
    CarLook, CarModel, Catalog, Figures, Fleet, Garage, Group, Knob, Paint, Part, Setup, Slot,
    Tint, dyno, gear_speeds,
};
use dc_vehicle::{Damage, SpecError, VehicleSpec};
use godot::prelude::*;

use crate::car::DcCar;

/// The car of a player who never chose one.
const CAR: &str = "hatch";
/// Points of a dynamometer curve.
const DYNO_POINTS: usize = 64;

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
    Garage::new(catalog, models().to_vec(), CAR)
}

/// The cars that ship with the game, read once.
pub fn models() -> &'static [CarModel] {
    static MODELS: OnceLock<Vec<CarModel>> = OnceLock::new();
    MODELS.get_or_init(|| {
        CarModel::shipped()
            .inspect_err(|error| godot_error!("DcGarage: {error}"))
            .unwrap_or_default()
    })
}

#[godot_api]
impl DcGarage {
    /// Something on the car is different now.
    #[signal]
    fn changed();

    /// Every car for sale, in the order to show them: `{id, brand, name, year, about,
    /// price, starter}`.
    #[func]
    fn cars(&self) -> Array<VarDictionary> {
        let describe = |car: &CarModel| {
            vdict! {
                "id" => car.id.as_str(),
                "brand" => car.brand.as_str(),
                "name" => car.name.as_str(),
                "year" => i64::from(car.year),
                "about" => car.about.as_str(),
                "price" => i64::from(car.price),
                "starter" => car.starter,
            }
        };
        let models = self.garage.as_ref().map(Garage::models);
        let sold = models.unwrap_or_default().iter().filter(|car| car.for_sale);
        sold.map(describe).collect()
    }

    /// Id of the car the garage is about.
    #[func]
    pub fn driving(&self) -> GString {
        let setup = self.setup();
        setup.map_or_else(GString::new, |s| GString::from(s.car.as_str()))
    }

    /// Parks this car and takes another one, as it was left there.
    #[func]
    fn drive(&mut self, car: GString) -> bool {
        let there = self
            .garage
            .as_mut()
            .is_some_and(|garage| garage.drive(&car.to_string()));
        if there {
            self.signals().changed().emit();
        } else {
            godot_error!("DcGarage: there is no car called {car}");
        }
        there
    }

    /// Gives a parked car away.
    #[func]
    fn forget(&mut self, car: GString) {
        if let Some(garage) = self.garage.as_mut() {
            garage.forget(&car.to_string());
            self.signals().changed().emit();
        }
    }

    /// `figures` of any car, as it is parked or as it comes.
    #[func]
    fn figures_of(&self, car: GString) -> VarDictionary {
        let car = car.to_string();
        let figures = |g: &Garage| Ok(Figures::of(&g.spec_of(&car)?));
        self.garage
            .as_ref()
            .and_then(|g| report(figures(g)))
            .unwrap_or_default()
    }

    /// `look` of any car, as it is parked or as it comes.
    #[func]
    fn look_of(&self, car: GString) -> VarDictionary {
        let car = car.to_string();
        let garage = self.garage.as_ref();
        garage
            .and_then(|g| {
                let setup = g.setup_of(&car)?;
                Some(dress(&g.look_of(&setup), g.spec_of(&car).ok(), &setup))
            })
            .unwrap_or_default()
    }

    /// Keys of the places for parts, in the order to show them.
    #[func]
    fn slots() -> PackedStringArray {
        Slot::ALL.iter().map(|s| GString::from(s.key())).collect()
    }

    /// The pages of the garage: `{key, slots}`.
    #[func]
    fn groups() -> Array<VarDictionary> {
        let page = |group: &Group| {
            let slots: PackedStringArray = Slot::ALL
                .iter()
                .filter(|slot| slot.group() == *group)
                .map(|slot| GString::from(slot.key()))
                .collect();
            vdict! { "key" => group.key(), "slots" => &slots }
        };
        Group::ALL.iter().map(page).collect()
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

    /// What fits a slot: `{id, name, brand, about, price, adjustable, suits}`. The original
    /// part is not listed; its id is the empty string. The shop of this car only offers what
    /// `suits` it.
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
                "adjustable" => part.adjustable,
                "suits" => garage.suits(&part.id),
            }
        };
        garage.shelf(slot).into_iter().map(describe).collect()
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

    /// Curves of the engine on the dynamometer: rpm, N·m and cv of each point.
    #[func]
    fn dyno(&self) -> PackedVector3Array {
        self.garage
            .as_ref()
            .and_then(|g| g.spec().ok())
            .map_or_else(PackedVector3Array::new, |spec| curve(&spec))
    }

    #[func]
    fn dyno_if(&self, slot: GString, id: GString) -> PackedVector3Array {
        self.car_with(&slot, &id)
            .map_or_else(PackedVector3Array::new, |spec| curve(&spec))
    }

    /// Speed at the limiter in each gear, km/h.
    #[func]
    fn gears(&self) -> PackedFloat32Array {
        self.garage
            .as_ref()
            .and_then(|g| g.spec().ok())
            .map_or_else(PackedFloat32Array::new, |spec| {
                gear_speeds(&spec).into_iter().collect()
            })
    }

    #[func]
    fn gears_if(&self, slot: GString, id: GString) -> PackedFloat32Array {
        self.car_with(&slot, &id)
            .map_or_else(PackedFloat32Array::new, |spec| {
                gear_speeds(&spec).into_iter().collect()
            })
    }

    /// How the car shows its parts: `{styles, tints, exhaust_noise,
    /// speakers, wheel_widths, lowering_m, half_track_m}`. `styles` has the style of the
    /// part in each slot, by its key, and leaves out the original ones. `tints` has the
    /// colour of each thing that takes one and leaves out what is bare metal.
    /// `wheel_widths` and `lowering_m` tell the front and the rear.
    #[func]
    fn look(&self) -> VarDictionary {
        self.garage.as_ref().map_or_else(VarDictionary::new, |g| {
            dress(&g.look(), g.spec().ok(), g.setup())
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
                g.setup(),
            )
        })
    }

    /// The same, as if this colour were on.
    #[func]
    fn look_tinted(&self, tint: GString, id: GString) -> VarDictionary {
        let id = id.to_string();
        let found = self.garage.as_ref().zip(tint_of(&tint));
        found.map_or_else(VarDictionary::new, |(g, tint)| {
            let mut setup = g.setup().clone();
            setup.set_tint(tint, wanted(&id));
            dress(&g.look(), g.spec().ok(), &setup)
        })
    }

    /// The colours of the body: `{id, name, color}`.
    #[func]
    fn paints() -> Array<VarDictionary> {
        chart_of(Paint::ALL)
    }

    /// The colours something can have, in the same form. `tint` is "body",
    /// "second", "wheels", "calipers", "neon" or "dash".
    #[func]
    fn chart(tint: GString) -> Array<VarDictionary> {
        tint_of(&tint).map_or_else(Array::new, |tint| chart_of(tint.chart()))
    }

    /// Whether a colour of this comes with its lamp instead of being bought.
    #[func]
    fn is_light(tint: GString) -> bool {
        tint_of(&tint).is_some_and(Tint::is_light)
    }

    /// Id of the colour of something; empty for the material it came in.
    #[func]
    fn tint(&self, tint: GString) -> GString {
        self.garage
            .as_ref()
            .zip(tint_of(&tint))
            .and_then(|(garage, tint)| garage.tint(tint))
            .map_or_else(GString::new, |paint| GString::from(paint.id))
    }

    /// An empty id goes back to the original.
    #[func]
    fn set_tint(&mut self, tint: GString, id: GString) {
        let id = id.to_string();
        if let Some((garage, tint)) = self.garage.as_mut().zip(tint_of(&tint)) {
            garage.set_tint(tint, wanted(&id));
            self.signals().changed().emit();
        }
    }

    #[func]
    fn paint(&self) -> GString {
        self.tint(GString::from(Tint::Body.key()))
    }

    #[func]
    fn set_paint(&mut self, id: GString) {
        self.set_tint(GString::from(Tint::Body.key()), id);
    }

    /// The fine tuning: `{key, slot, step, least, most, ready, reading}` of
    /// each knob. `ready` is false while the part in `slot` cannot be set up.
    #[func]
    fn knobs(&self) -> Array<VarDictionary> {
        let Some(garage) = self.garage.as_ref() else {
            return Array::new();
        };
        let describe = |knob: Knob| {
            let (least, most) = knob.range();
            vdict! {
                "key" => knob.key(),
                "slot" => knob.slot().map_or("", Slot::key),
                "step" => garage.setup().step(knob),
                "least" => least,
                "most" => most,
                "ready" => garage.can_turn(knob),
                "reading" => garage.reading(knob).unwrap_or(0.0),
            }
        };
        Knob::ALL.into_iter().map(describe).collect()
    }

    #[func]
    fn turn(&mut self, knob: GString, step: i32) {
        let Some(garage) = self.garage.as_mut() else {
            return;
        };
        let Some(knob) = Knob::from_key(&knob.to_string()) else {
            godot_error!("DcGarage: no knob called {knob}");
            return;
        };
        if let Err(error) = garage.turn(knob, step) {
            godot_error!("DcGarage: {error}");
            return;
        }
        self.signals().changed().emit();
    }

    /// Every knob back to where its part came.
    #[func]
    fn untune(&mut self) {
        if let Some(garage) = self.garage.as_mut() {
            garage.untune();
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
        let text = self.garage.as_ref().map(|g| g.fleet().to_toml());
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
        match Fleet::from_toml(&text.to_string()) {
            Ok(fleet) => {
                self.take_back(fleet);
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

    /// Every car in here, for a save file.
    pub fn fleet(&self) -> Option<&Fleet> {
        Some(self.garage.as_ref()?.fleet())
    }

    pub fn model(&self, car: &str) -> Option<&CarModel> {
        self.garage.as_ref()?.model(car)
    }

    /// Puts saved cars in here, as `restore` does with their text.
    pub fn take_back(&mut self, fleet: Fleet) {
        let Some(garage) = self.garage.as_mut() else {
            return;
        };
        for id in garage.restore(fleet) {
            godot_warn!("DcGarage: {id} no longer exists; it was left out");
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

    /// The sheet of any of the cars, as `setup_of` tells it, how loud it is and what
    /// it went through.
    pub fn car_of(&self, car: &str) -> Option<(VehicleSpec, f32, Damage)> {
        let garage = self.garage.as_ref()?;
        let setup = garage.setup_of(car)?;
        let noise = garage.look_of(&setup).exhaust_noise;
        Some((garage.spec_of(car).ok()?, noise, setup.damage))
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

fn tint_of(key: &GString) -> Option<Tint> {
    let tint = Tint::from_key(&key.to_string());
    if tint.is_none() {
        godot_error!("DcGarage: nothing called {key} takes a colour");
    }
    tint
}

fn chart_of(paints: &[Paint]) -> Array<VarDictionary> {
    let describe = |paint: &Paint| {
        vdict! { "id" => paint.id, "name" => paint.name, "color" => color_of(paint) }
    };
    paints.iter().map(describe).collect()
}

fn curve(spec: &VehicleSpec) -> PackedVector3Array {
    dyno(spec, DYNO_POINTS)
        .into_iter()
        .map(|[rpm, torque, power]| Vector3::new(rpm, torque, power))
        .collect()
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
        "corner_fast_g" => f.corner_fast_g,
        "nitro_cv" => f.nitro_cv,
        "nitro_s" => f.nitro_s,
        "sprint_nitro_s" => f.sprint_nitro_s,
        "diff_lock" => f.diff_lock,
        "lowering_m" => Vector2::from_array(f.lowering_m),
        "spring_hz" => Vector2::from_array(f.spring_hz),
        "rating" => f.rating(),
    })
}

fn dress(look: &CarLook, spec: Option<VehicleSpec>, setup: &Setup) -> VarDictionary {
    let mut styles = VarDictionary::new();
    for (slot, style) in &look.styles {
        styles.set(slot.key(), style.as_str());
    }
    let mut tints = VarDictionary::new();
    for tint in Tint::ALL {
        if let Some(paint) = setup.tint(tint) {
            tints.set(tint.key(), color_of(paint));
        }
    }
    vdict! {
        "car" => setup.car.as_str(),
        "styles" => &styles,
        "tints" => &tints,
        "exhaust_noise" => look.exhaust_noise,
        "speakers" => look.speakers,
        "wheel_widths" => Vector2::from_array(look.wheel_widths),
        "lowering_m" => spec.as_ref().map_or(Vector2::ZERO, |s| {
            Vector2::splat(s.lowering_m) + Vector2::new(s.front.lowering_m, s.rear.lowering_m)
        }),
        "half_track_m" => spec.as_ref().map_or(0.0, |s| s.front.half_track_m),
    }
}

fn color_of(paint: &Paint) -> Color {
    let [_, r, g, b] = paint.hex.to_be_bytes();
    Color::from_rgba8(r, g, b, 255)
}
