//! One part: its sheet, and the arithmetic of putting it on a car.

use dc_vehicle::spec::AxleSpec;
use dc_vehicle::{NitroSpec, TurboSpec, VehicleSpec};
use serde::Deserialize;

/// Shelves of the shop, and pages of the garage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Mechanics,
    Body,
    Paint,
    Cabin,
}

impl Group {
    pub const ALL: [Self; 4] = [Self::Mechanics, Self::Body, Self::Paint, Self::Cabin];

    pub fn key(self) -> &'static str {
        match self {
            Self::Mechanics => "mechanics",
            Self::Body => "body",
            Self::Paint => "paint",
            Self::Cabin => "cabin",
        }
    }
}

macro_rules! slots {
    ($($name:ident, $key:literal, $group:ident;)*) => {
        /// Where a part goes. The order is the one in which changes are applied
        /// and shown.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Slot { $($name,)* }

        impl Slot {
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            /// The folder of its parts and its name in a saved garage.
            pub fn key(self) -> &'static str {
                match self { $(Self::$name => $key,)* }
            }

            pub fn group(self) -> Group {
                match self { $(Self::$name => Group::$group,)* }
            }
        }
    };
}

slots! {
    Engine, "engine", Mechanics;
    Turbo, "turbo", Mechanics;
    Nitro, "nitro", Mechanics;
    Ecu, "ecu", Mechanics;
    Intake, "intake", Mechanics;
    Exhaust, "exhaust", Mechanics;
    Gearbox, "gearbox", Mechanics;
    Differential, "differential", Mechanics;
    Suspension, "suspension", Mechanics;
    Brakes, "brakes", Mechanics;
    Tires, "tires", Mechanics;
    Diet, "diet", Mechanics;
    Front, "front", Body;
    Rear, "rear", Body;
    Skirts, "skirts", Body;
    Flares, "flares", Body;
    Hood, "hood", Body;
    Wing, "wing", Body;
    Roof, "roof", Body;
    Trunk, "trunk", Body;
    Louver, "louver", Body;
    Wheels, "wheels", Body;
    Fitment, "fitment", Body;
    Headlights, "headlights", Body;
    Taillights, "taillights", Body;
    Film, "film", Body;
    Neon, "neon", Body;
    Finish, "finish", Paint;
    Wrap, "wrap", Paint;
    Steering, "steering", Cabin;
    Shifter, "shifter", Cabin;
    Seats, "seats", Cabin;
    Trim, "trim", Cabin;
    Gauges, "gauges", Cabin;
}

impl Slot {
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.key() == key)
    }
}

/// Parts that changed shelf, old id and new one, so that a saved garage still
/// finds them.
const RENAMED: &[(&str, &str)] = &[("engine/backyard-turbo", "turbo/backyard")];

/// The id a part has today.
pub fn current_id(id: &str) -> &str {
    RENAMED
        .iter()
        .find(|(old, _)| *old == id)
        .map_or(id, |(_, new)| new)
}

/// What a part changes. Every number left out changes nothing, so a sheet
/// says only what matters. `_scale` multiplies and the rest adds, except where
/// a comment says it replaces.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// `<slot>/<file name>`, filled in by the catalog.
    #[serde(skip)]
    pub id: String,
    /// Texts of the game, in Portuguese.
    pub name: String,
    pub brand: String,
    pub about: String,
    /// Reais. The career will charge it.
    pub price: u32,
    /// Place in the list of its slot, cheapest idea first.
    #[serde(default)]
    pub order: u32,
    /// Names of the sheets of the only cars that take it; empty when any does.
    #[serde(default)]
    pub cars: Vec<String>,
    /// What the body of a car must be for this to look right on it, all of it: the words
    /// of `CarModel::body`. Empty when it goes with any. It only keeps the part off the
    /// shelf: whoever has it may put it on.
    #[serde(default)]
    pub body: Vec<String>,
    /// Weight over the original part, kg, and where it sits in the car.
    #[serde(default)]
    pub mass_kg: f32,
    #[serde(default)]
    pub mass_at: Option<[f32; 3]>,
    /// Air resistance added or saved, m² of drag area.
    #[serde(default)]
    pub drag_area_m2: f32,
    /// The player can set it up: see `Knob`.
    #[serde(default)]
    pub adjustable: bool,
    #[serde(default)]
    pub engine: EngineChange,
    /// Replaces the turbo and the bottle, if there were any.
    #[serde(default)]
    pub turbo: Option<TurboSpec>,
    #[serde(default)]
    pub nitro: Option<NitroSpec>,
    #[serde(default)]
    pub gearbox: GearboxChange,
    #[serde(default)]
    pub tire: TireChange,
    #[serde(default)]
    pub suspension: SuspensionChange,
    #[serde(default)]
    pub brakes: BrakesChange,
    #[serde(default)]
    pub wheels: WheelsChange,
    /// Lock of the differential of the driven axle, 0..=1. Replaces.
    #[serde(default)]
    pub diff_lock: Option<f32>,
    /// Push towards the road over the front and the rear axle, m².
    #[serde(default)]
    pub downforce_m2: [f32; 2],
    #[serde(default)]
    pub look: Look,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct EngineChange {
    /// [rpm, share of the torque] pairs; straight lines between them.
    pub torque: Vec<[f32; 2]>,
    /// [rpm, N·m] pairs of an engine out of another car: with it no car pulls less
    /// than this, however weak the one it had was.
    pub least_nm: Vec<[f32; 2]>,
    pub idle_rpm: f32,
    pub redline_rpm: f32,
    pub engine_brake_scale: f32,
    /// How eagerly the exhaust pops on the overrun, 0..=1.
    pub backfire: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct GearboxChange {
    /// Replaces the gears.
    pub ratios: Option<Vec<f32>>,
    /// Replaces the final drive.
    pub final_drive: Option<f32>,
    pub shift_time_scale: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TireChange {
    pub friction_scale: f32,
    /// Grip on a wet road over what the stock tyre keeps there.
    pub wet_scale: f32,
    pub peak_slip_angle_deg: f32,
    pub shape: f32,
    pub relaxation_scale: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SuspensionChange {
    pub lowering_m: f32,
    pub front_frequency_scale: f32,
    pub rear_frequency_scale: f32,
    pub bump_scale: f32,
    pub rebound_scale: f32,
    pub front_anti_roll_scale: f32,
    pub rear_anti_roll_scale: f32,
    pub travel_scale: f32,
    /// Lean of the wheels, front and rear.
    pub camber_deg: [f32; 2],
    /// What each end of the body goes down on top of `lowering_m`, front and rear.
    pub axle_lowering_m: [f32; 2],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct BrakesChange {
    pub front_scale: f32,
    pub rear_scale: f32,
    pub handbrake_scale: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WheelsChange {
    pub inertia_scale: f32,
    /// Moves each wheel outwards.
    pub half_track_m: f32,
    /// Grip of the tyres of each axle over what they had, front and rear.
    pub axle_grip_scale: [f32; 2],
}

/// What the part changes on screen and to the ear.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Look {
    /// The name the car's scene knows it by; the name of the file if empty.
    pub style: String,
    /// 0 is a stock exhaust, 1 a loud one.
    pub exhaust_noise: f32,
    /// How much of the street hears the radio: 0 is nobody, 1 the whole block.
    pub speakers: f32,
    /// How wide the wheels of each axle are over the ones of the car, front and rear.
    pub wheel_widths: [f32; 2],
}

impl Default for Look {
    fn default() -> Self {
        Self {
            style: String::new(),
            exhaust_noise: 0.0,
            speakers: 0.0,
            wheel_widths: [1.0; 2],
        }
    }
}

impl Default for EngineChange {
    fn default() -> Self {
        Self {
            torque: Vec::new(),
            least_nm: Vec::new(),
            idle_rpm: 0.0,
            redline_rpm: 0.0,
            engine_brake_scale: 1.0,
            backfire: 0.0,
        }
    }
}

impl Default for GearboxChange {
    fn default() -> Self {
        Self {
            ratios: None,
            final_drive: None,
            shift_time_scale: 1.0,
        }
    }
}

impl Default for TireChange {
    fn default() -> Self {
        Self {
            friction_scale: 1.0,
            wet_scale: 1.0,
            peak_slip_angle_deg: 0.0,
            shape: 0.0,
            relaxation_scale: 1.0,
        }
    }
}

impl Default for SuspensionChange {
    fn default() -> Self {
        Self {
            lowering_m: 0.0,
            front_frequency_scale: 1.0,
            rear_frequency_scale: 1.0,
            bump_scale: 1.0,
            rebound_scale: 1.0,
            front_anti_roll_scale: 1.0,
            rear_anti_roll_scale: 1.0,
            travel_scale: 1.0,
            camber_deg: [0.0; 2],
            axle_lowering_m: [0.0; 2],
        }
    }
}

impl Default for BrakesChange {
    fn default() -> Self {
        Self {
            front_scale: 1.0,
            rear_scale: 1.0,
            handbrake_scale: 1.0,
        }
    }
}

impl Default for WheelsChange {
    fn default() -> Self {
        Self {
            inertia_scale: 1.0,
            half_track_m: 0.0,
            axle_grip_scale: [1.0; 2],
        }
    }
}

/// Why a sheet was refused.
#[derive(Debug, Clone, PartialEq)]
pub struct PartError {
    pub id: String,
    pub reason: String,
}

impl core::fmt::Display for PartError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "part {}: {}", self.id, self.reason)
    }
}

impl std::error::Error for PartError {}

impl Part {
    pub fn from_toml(id: &str, text: &str) -> Result<Self, PartError> {
        let refuse = |reason: String| PartError {
            id: id.to_owned(),
            reason,
        };
        let mut part: Self = toml::from_str(text).map_err(|e| refuse(e.to_string()))?;
        part.id = id.to_owned();
        if part.slot().is_none() {
            return Err(refuse("its folder is not the name of a slot".to_owned()));
        }
        let rising = |w: &[[f32; 2]]| w[1][0] > w[0][0];
        if !part.engine.torque.windows(2).all(rising) {
            return Err(refuse("engine.torque rpm values must increase".to_owned()));
        }
        if part.look.style.is_empty() {
            let name = id.split('/').next_back().unwrap_or_default();
            part.look.style = name.to_owned();
        }
        Ok(part)
    }

    /// Whether a car has where to put it.
    pub fn fits(&self, car: &str) -> bool {
        self.cars.is_empty() || self.cars.iter().any(|id| id == car)
    }

    pub fn slot(&self) -> Option<Slot> {
        Slot::from_key(self.id.split('/').next()?)
    }

    /// Changes `spec` in place. The caller validates the finished car.
    pub(crate) fn install(&self, spec: &mut VehicleSpec) {
        self.add_mass(spec);
        spec.drag_area_m2 += self.drag_area_m2;

        let e = &self.engine;
        if !e.torque.is_empty() {
            // The part may bend the curve between two points of the original.
            let mut rpms: Vec<f32> = spec.engine.torque_curve.iter().map(|p| p[0]).collect();
            rpms.extend(e.torque.iter().chain(&e.least_nm).map(|p| p[0]));
            rpms.sort_by(f32::total_cmp);
            rpms.dedup_by(|a, b| (*a - *b).abs() < 1.0);
            spec.engine.torque_curve = rpms
                .into_iter()
                .map(|rpm| {
                    let torque = along(&spec.engine.torque_curve, rpm);
                    let least = if e.least_nm.is_empty() {
                        0.0
                    } else {
                        along(&e.least_nm, rpm)
                    };
                    [rpm, (torque * along(&e.torque, rpm)).max(least)]
                })
                .collect();
        }
        spec.engine.idle_rpm += e.idle_rpm;
        if e.redline_rpm != 0.0 {
            let old = spec.engine.redline_rpm;
            spec.engine.redline_rpm += e.redline_rpm;
            // The automatic keeps changing up the same way before the cut.
            let share = spec.engine.redline_rpm / old;
            spec.gearbox.auto_up_rpm[1] *= share;
        }
        spec.engine.engine_brake_nm *= e.engine_brake_scale;
        spec.engine.engine_brake_nm_per_krpm *= e.engine_brake_scale;
        spec.engine.backfire = (spec.engine.backfire + e.backfire).min(1.0);
        spec.turbo = self.turbo.or(spec.turbo);
        spec.nitro = self.nitro.or(spec.nitro);
        if let Some(lock) = self.diff_lock {
            for axle in [&mut spec.front, &mut spec.rear] {
                axle.diff_lock = if axle.driven { lock } else { 0.0 };
            }
        }
        add_downforce(spec, self.downforce_m2);

        let g = &self.gearbox;
        if let Some(ratios) = &g.ratios {
            spec.gearbox.ratios.clone_from(ratios);
        }
        if let Some(final_drive) = g.final_drive {
            spec.gearbox.final_drive = final_drive;
        }
        spec.gearbox.shift_time_s *= g.shift_time_scale;

        let t = &self.tire;
        spec.tire.friction *= t.friction_scale;
        spec.tire.wet_grip *= t.wet_scale;
        spec.tire.peak_slip_angle_deg += t.peak_slip_angle_deg;
        spec.tire.shape += t.shape;
        spec.tire.relaxation_length_m *= t.relaxation_scale;

        let s = &self.suspension;
        spec.lowering_m += s.lowering_m;
        let frequency = [s.front_frequency_scale, s.rear_frequency_scale];
        let anti_roll = [s.front_anti_roll_scale, s.rear_anti_roll_scale];
        for (end, axle) in [&mut spec.front, &mut spec.rear].into_iter().enumerate() {
            axle.lowering_m += s.axle_lowering_m[end];
            axle.camber_deg += s.camber_deg[end];
            axle.ride_frequency_hz *= frequency[end];
            axle.anti_roll_n_per_m *= anti_roll[end];
            axle.damping_bump *= s.bump_scale;
            axle.damping_rebound *= s.rebound_scale;
            axle.bump_travel_m *= s.travel_scale;
            axle.wheel_inertia_kg_m2 *= self.wheels.inertia_scale;
            axle.half_track_m += self.wheels.half_track_m;
            axle.grip_scale *= self.wheels.axle_grip_scale[end];
        }
        let stop = |axle: &mut AxleSpec, scale: f32| {
            axle.brake_nm *= scale;
            axle.handbrake_nm *= self.brakes.handbrake_scale;
        };
        stop(&mut spec.front, self.brakes.front_scale);
        stop(&mut spec.rear, self.brakes.rear_scale);
    }

    fn add_mass(&self, spec: &mut VehicleSpec) {
        spec.add_mass(self.mass_kg, self.mass_at.unwrap_or(spec.center_of_mass));
    }
}

/// Adds push towards the road over each axle, m² of lift area.
pub(crate) fn add_downforce(spec: &mut VehicleSpec, [front, rear]: [f32; 2]) {
    let a = &mut spec.assists;
    let old = a.downforce_area_m2;
    let total = (old + front + rear).max(0.0);
    if total > 0.0 {
        let on_rear = old * a.downforce_rear_share + rear;
        a.downforce_rear_share = (on_rear / total).clamp(0.0, 1.0);
    }
    a.downforce_area_m2 = total;
}

/// Value of a curve of [x, y] points, flat beyond its ends.
fn along(points: &[[f32; 2]], x: f32) -> f32 {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return 1.0;
    };
    if x <= first[0] {
        return first[1];
    }
    points
        .windows(2)
        .find(|w| x <= w[1][0])
        .map_or(last[1], |w| {
            let t = (x - w[0][0]) / (w[1][0] - w[0][0]);
            w[0][1] + t * (w[1][1] - w[0][1])
        })
}
