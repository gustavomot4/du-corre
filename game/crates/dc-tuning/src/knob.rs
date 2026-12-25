//! Fine tuning: what the player turns with a spanner once the part on the car
//! allows it.

use dc_vehicle::VehicleSpec;

use crate::part::{Slot, add_downforce};

/// Pressure the tyres come with, psi.
const STOCK_PSI: f32 = 30.0;
const LOWER_PER_STEP_M: f32 = 0.006;
const CAMBER_PER_STEP_DEG: f32 = 0.5;
/// Wing at rest, degrees, for the reading.
const WING_DEG: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Knob {
    Height,
    SpringFront,
    SpringRear,
    Damping,
    BarFront,
    BarRear,
    CamberFront,
    CamberRear,
    BrakeBalance,
    Pressure,
    FinalDrive,
    DiffLock,
    Boost,
    WingAngle,
}

impl Knob {
    pub const ALL: [Self; 14] = [
        Self::Height,
        Self::SpringFront,
        Self::SpringRear,
        Self::Damping,
        Self::BarFront,
        Self::BarRear,
        Self::CamberFront,
        Self::CamberRear,
        Self::BrakeBalance,
        Self::Pressure,
        Self::FinalDrive,
        Self::DiffLock,
        Self::Boost,
        Self::WingAngle,
    ];

    /// Its name in a saved garage.
    pub fn key(self) -> &'static str {
        match self {
            Self::Height => "height",
            Self::SpringFront => "spring_front",
            Self::SpringRear => "spring_rear",
            Self::Damping => "damping",
            Self::BarFront => "bar_front",
            Self::BarRear => "bar_rear",
            Self::CamberFront => "camber_front",
            Self::CamberRear => "camber_rear",
            Self::BrakeBalance => "brake_balance",
            Self::Pressure => "pressure",
            Self::FinalDrive => "final_drive",
            Self::DiffLock => "diff_lock",
            Self::Boost => "boost",
            Self::WingAngle => "wing_angle",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.key() == key)
    }

    /// The slot whose part must be adjustable. `None` turns on any car.
    pub fn slot(self) -> Option<Slot> {
        match self {
            Self::Height
            | Self::SpringFront
            | Self::SpringRear
            | Self::Damping
            | Self::BarFront
            | Self::BarRear
            | Self::CamberFront
            | Self::CamberRear => Some(Slot::Suspension),
            Self::BrakeBalance => Some(Slot::Brakes),
            Self::Pressure => None,
            Self::FinalDrive => Some(Slot::Gearbox),
            Self::DiffLock => Some(Slot::Differential),
            Self::Boost => Some(Slot::Turbo),
            Self::WingAngle => Some(Slot::Wing),
        }
    }

    /// Steps it turns each way from where the part comes.
    pub fn range(self) -> (i32, i32) {
        match self {
            Self::CamberFront | Self::CamberRear => (-2, 6),
            Self::Boost => (-4, 4),
            _ => (-5, 5),
        }
    }

    pub(crate) fn apply(self, spec: &mut VehicleSpec, step: i32) {
        let n = step as f32;
        match self {
            Self::Height => {
                spec.lowering_m = (spec.lowering_m + LOWER_PER_STEP_M * n).clamp(-0.07, 0.07);
            }
            Self::SpringFront => spec.front.ride_frequency_hz *= 1.0 + 0.045 * n,
            Self::SpringRear => spec.rear.ride_frequency_hz *= 1.0 + 0.045 * n,
            Self::Damping => {
                for axle in [&mut spec.front, &mut spec.rear] {
                    axle.damping_bump *= 1.0 + 0.09 * n;
                    axle.damping_rebound *= 1.0 + 0.09 * n;
                }
            }
            Self::BarFront => spec.front.anti_roll_n_per_m *= 1.0 + 0.15 * n,
            Self::BarRear => spec.rear.anti_roll_n_per_m *= 1.0 + 0.15 * n,
            Self::CamberFront => spec.front.camber_deg += CAMBER_PER_STEP_DEG * n,
            Self::CamberRear => spec.rear.camber_deg += CAMBER_PER_STEP_DEG * n,
            Self::BrakeBalance => {
                spec.front.brake_nm *= 1.0 + 0.05 * n;
                spec.rear.brake_nm *= 1.0 - 0.10 * n;
            }
            Self::Pressure => {
                // Hard tyres roll easily and answer at once; the patch shrinks.
                // A little soft grips best, very soft overheats and squirms.
                let t = &mut spec.tire;
                t.friction *= 1.012 - 0.003 * (n + 2.0) * (n + 2.0);
                t.relaxation_length_m *= 1.0 - 0.05 * n;
                t.peak_slip_angle_deg -= 0.22 * n;
                spec.rolling_resistance *= 1.0 - 0.05 * n;
            }
            Self::FinalDrive => spec.gearbox.final_drive *= 1.0 + 0.035 * n,
            Self::DiffLock => {
                for axle in [&mut spec.front, &mut spec.rear] {
                    if axle.driven {
                        axle.diff_lock = (axle.diff_lock + 0.09 * n).clamp(0.05, 1.0);
                    }
                }
            }
            Self::Boost => {
                if let Some(turbo) = &mut spec.turbo {
                    turbo.torque_gain *= 1.0 + 0.09 * n;
                    turbo.peak_bar *= 1.0 + 0.09 * n;
                    turbo.lag_s *= 1.0 + 0.05 * n;
                }
            }
            Self::WingAngle => {
                add_downforce(spec, [0.0, 0.045 * n]);
                spec.drag_area_m2 += 0.009 * n;
            }
        }
    }

    /// Where it stands on the finished car, in the unit a mechanic would say:
    /// mm, N/mm, share of the original, degrees, % on the front, psi, ratio, %
    /// and bar.
    pub fn reading(self, spec: &VehicleSpec, step: i32) -> f32 {
        let wheels = spec.wheels();
        let brakes = [&spec.front, &spec.rear].map(|axle| axle.brake_nm);
        match self {
            Self::Height => -1000.0 * spec.lowering_m,
            Self::SpringFront => wheels[0].spring / 1000.0,
            Self::SpringRear => wheels[2].spring / 1000.0,
            Self::Damping => 100.0 * (1.0 + 0.09 * step as f32),
            Self::BarFront => spec.front.anti_roll_n_per_m / 1000.0,
            Self::BarRear => spec.rear.anti_roll_n_per_m / 1000.0,
            Self::CamberFront => -spec.front.camber_deg,
            Self::CamberRear => -spec.rear.camber_deg,
            Self::BrakeBalance => 100.0 * brakes[0] / (brakes[0] + brakes[1]),
            Self::Pressure => STOCK_PSI + 1.5 * step as f32,
            Self::FinalDrive => spec.gearbox.final_drive,
            Self::DiffLock => 100.0 * spec.front.diff_lock.max(spec.rear.diff_lock),
            Self::Boost => spec.turbo.map_or(0.0, |turbo| turbo.peak_bar),
            Self::WingAngle => WING_DEG + 2.0 * step as f32,
        }
    }
}
