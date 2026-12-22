//! Tyre: a simplified Pacejka "magic formula" with combined slip and
//! relaxation length.
//!
//! The tyre carcass is modelled as a spring that deflects while the contact
//! patch slips (`deflection_*`, in metres). Slip is the deflection divided by
//! the relaxation length, so at speed it settles to the textbook slip ratio
//! and slip angle, and at a standstill it behaves like a spring instead of
//! dividing by zero. That is what lets a parked car stay parked and keeps the
//! model stable at 480 Hz without special cases.

use crate::spec::TireSpec;

/// Below this forward speed the tyre adds damping so the standstill spring
/// does not ring. Faded out linearly up to this value.
const LOW_SPEED_MPS: f32 = 3.0;

/// Deflection is clamped to this many times the peak slip, so a wheelspin
/// from a standstill cannot wind up a deflection that takes seconds to undo.
const MAX_SLIP_OVER_PEAK: f32 = 3.0;

/// Fraction of critical damping used at a standstill.
const STANDSTILL_DAMPING: f32 = 0.7;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TireState {
    pub deflection_long: f32,
    pub deflection_lat: f32,
}

/// Tyre force in the wheel frame, newtons. `long` pushes the car forward,
/// `lat` pushes it to the wheel's right.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TireForce {
    pub long: f32,
    pub lat: f32,
    /// Combined slip over peak slip: below 1 the tyre grips, above 1 it slides.
    pub slip: f32,
}

/// Inputs of one tyre substep, all in the wheel frame.
#[derive(Debug, Clone, Copy)]
pub struct TireInput {
    /// Ground speed of the contact patch along the wheel's forward axis, m/s.
    pub v_long: f32,
    /// Ground speed of the contact patch along the wheel's right axis, m/s.
    pub v_lat: f32,
    /// Wheel surface speed (angular speed × radius), m/s.
    pub wheel_speed: f32,
    /// Normal load, N.
    pub load: f32,
    /// Static load the tyre is tuned around, N.
    pub nominal_load: f32,
    /// Surface grip multiplier (1 = dry asphalt).
    pub grip: f32,
    /// Wheel inertia over radius squared, kg: the mass the tread feels when
    /// the tyre pushes on the wheel. Sizes the standstill damping so it never
    /// destabilises the wheel spin.
    pub spin_mass: f32,
}

impl TireState {
    /// Advances the carcass deflection by `dt_s` and returns the force.
    pub fn step(&mut self, spec: &TireSpec, input: &TireInput, dt_s: f32) -> TireForce {
        let sigma = spec.relaxation_length_m;
        let speed = input.v_long.abs();

        if input.load <= 0.0 {
            // Airborne: the carcass relaxes and the tyre pushes nothing.
            let decay = 1.0 / (1.0 + dt_s * 20.0);
            self.deflection_long *= decay;
            self.deflection_lat *= decay;
            return TireForce::default();
        }

        // Slip velocity: positive when the ground moves faster than the tread,
        // which is braking. Semi-implicit update, stable for any dt.
        let slip_velocity = input.v_long - input.wheel_speed;
        let relax = 1.0 + dt_s * speed / sigma;
        self.deflection_long = (self.deflection_long - dt_s * slip_velocity) / relax;
        self.deflection_lat = (self.deflection_lat - dt_s * input.v_lat) / relax;

        let peak_long = spec.peak_slip_ratio;
        let peak_lat = spec.peak_slip_angle_deg.to_radians().tan();
        // Normalised slip: 1.0 is the grip peak in each direction. Clamp the
        // vector, not each axis, so a locked wheel keeps sliding in the true
        // direction instead of gaining lateral grip.
        let mut nx = self.deflection_long / sigma / peak_long;
        let mut ny = self.deflection_lat / sigma / peak_lat;
        let mut slip = (nx * nx + ny * ny).sqrt();
        if slip > MAX_SLIP_OVER_PEAK {
            let scale = MAX_SLIP_OVER_PEAK / slip;
            nx *= scale;
            ny *= scale;
            slip = MAX_SLIP_OVER_PEAK;
            self.deflection_long = nx * sigma * peak_long;
            self.deflection_lat = ny * sigma * peak_lat;
        }

        let peak_force = peak_force(spec, input.load, input.nominal_load, input.grip);
        let ratio = curve_over_slip(spec.shape, slip);
        let mut long = peak_force * ratio * nx;
        let mut lat = peak_force * ratio * ny;

        // Standstill damping, faded out with speed.
        let fade = (1.0 - speed / LOW_SPEED_MPS).clamp(0.0, 1.0);
        if fade > 0.0 {
            let corner_mass = input.nominal_load / crate::spec::GRAVITY;
            let stiffness_long = peak_force * slope(spec.shape) / (sigma * peak_long);
            let stiffness_lat = peak_force * slope(spec.shape) / (sigma * peak_lat);
            // Along the tread the tyre also drives the wheel, which is much
            // lighter than the corner of the car.
            let long_mass = corner_mass.min(input.spin_mass.max(0.0));
            let damp_long = 2.0 * STANDSTILL_DAMPING * (stiffness_long * long_mass).sqrt();
            let damp_lat = 2.0 * STANDSTILL_DAMPING * (stiffness_lat * corner_mass).sqrt();
            long -= fade * damp_long * slip_velocity;
            lat -= fade * damp_lat * input.v_lat;
        }

        // Friction circle: the patch can never push more than the peak force.
        let total = (long * long + lat * lat).sqrt();
        if total > peak_force && total > 0.0 {
            let scale = peak_force / total;
            long *= scale;
            lat *= scale;
        }
        TireForce { long, lat, slip }
    }
}

/// Peak force for a load, with load sensitivity: a tyre twice as loaded grips
/// less than twice as hard.
pub fn peak_force(spec: &TireSpec, load: f32, nominal_load: f32, grip: f32) -> f32 {
    let load_ratio = if nominal_load > 0.0 {
        load / nominal_load
    } else {
        1.0
    };
    let mu = spec.friction * (1.0 - spec.load_sensitivity * (load_ratio - 1.0)).clamp(0.5, 1.5);
    mu * grip.max(0.0) * load
}

/// Magic-formula stiffness factor that puts the peak at normalised slip 1.
fn stiffness_factor(shape: f32) -> f32 {
    (core::f32::consts::FRAC_PI_2 / shape).tan()
}

/// Normalised force curve: 0 at no slip, 1 at the peak, falling to
/// `sin(shape × π/2)` when fully sliding.
pub fn curve(shape: f32, slip: f32) -> f32 {
    (shape * (stiffness_factor(shape) * slip).atan()).sin()
}

/// `curve(slip) / slip`, finite at zero slip.
fn curve_over_slip(shape: f32, slip: f32) -> f32 {
    if slip < 1e-6 {
        slope(shape)
    } else {
        curve(shape, slip) / slip
    }
}

/// Slope of the normalised curve at zero slip.
fn slope(shape: f32) -> f32 {
    shape * stiffness_factor(shape)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> TireSpec {
        TireSpec {
            friction: 1.0,
            peak_slip_ratio: 0.1,
            peak_slip_angle_deg: 7.0,
            shape: 1.45,
            load_sensitivity: 0.1,
            relaxation_length_m: 0.3,
            wet_grip: 1.0,
        }
    }

    #[test]
    fn curve_peaks_at_one_and_falls_after() {
        let peak = curve(1.45, 1.0);
        assert!((peak - 1.0).abs() < 1e-5, "{peak}");
        assert!(curve(1.45, 0.5) < peak);
        assert!(curve(1.45, 3.0) < peak);
        assert!(curve(1.45, 3.0) > 0.5);
    }

    fn settle(input: TireInput) -> TireForce {
        let mut state = TireState::default();
        let mut force = TireForce::default();
        for _ in 0..2000 {
            force = state.step(&spec(), &input, 1.0 / 480.0);
        }
        force
    }

    #[test]
    fn braking_wheel_pushes_backwards_and_spinning_wheel_forwards() {
        let base = TireInput {
            v_long: 20.0,
            v_lat: 0.0,
            wheel_speed: 20.0,
            load: 3000.0,
            nominal_load: 3000.0,
            grip: 1.0,
            spin_mass: 12.0,
        };
        let braking = settle(TireInput {
            wheel_speed: 18.0,
            ..base
        });
        let driving = settle(TireInput {
            wheel_speed: 22.0,
            ..base
        });
        assert!(braking.long < 0.0, "{braking:?}");
        assert!(driving.long > 0.0, "{driving:?}");
        // 10 % slip is the peak: close to the full friction force.
        assert!(braking.long.abs() > 2900.0, "{braking:?}");
    }

    #[test]
    fn sliding_to_the_right_pushes_to_the_left() {
        let force = settle(TireInput {
            v_long: 20.0,
            v_lat: 1.0,
            wheel_speed: 20.0,
            load: 3000.0,
            nominal_load: 3000.0,
            grip: 1.0,
            spin_mass: 12.0,
        });
        assert!(force.lat < 0.0, "{force:?}");
        assert!(force.long.abs() < 1.0, "{force:?}");
    }

    #[test]
    fn force_never_exceeds_the_friction_circle() {
        let force = settle(TireInput {
            v_long: 10.0,
            v_lat: 6.0,
            wheel_speed: 0.0,
            load: 3000.0,
            nominal_load: 3000.0,
            grip: 1.0,
            spin_mass: 12.0,
        });
        let total = (force.long * force.long + force.lat * force.lat).sqrt();
        assert!(total <= 3000.0 + 1e-3, "{total}");
        assert!(force.slip > 1.0, "{force:?}");
    }

    #[test]
    fn no_load_no_force() {
        let force = settle(TireInput {
            v_long: 10.0,
            v_lat: 2.0,
            wheel_speed: 0.0,
            load: 0.0,
            nominal_load: 3000.0,
            grip: 1.0,
            spin_mass: 12.0,
        });
        assert_eq!(force, TireForce::default());
    }
}
