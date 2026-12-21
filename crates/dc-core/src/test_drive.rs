//! Minimal kinematic driver used to prove the core-to-Godot pipeline.
//!
//! It is not a vehicle model (that arrives in phase 1); it only moves a point
//! along its heading so the bridge, the transform contract and the input path
//! can be checked end to end.

use std::fmt;

use crate::frame::Vec3;

/// Why a step was refused. The state is left untouched in every case, so a
/// bad frame never corrupts the simulation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StepError {
    /// `dt_s` was NaN or infinite.
    NonFiniteDt(f32),
    /// `dt_s` was below zero; time never runs backwards in the simulation.
    NegativeDt(f32),
    /// A speed, rate or input was NaN or infinite.
    NonFiniteInput,
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteDt(dt) => write!(f, "time step is not finite: {dt}"),
            Self::NegativeDt(dt) => write!(f, "time step is negative: {dt} s"),
            Self::NonFiniteInput => write!(f, "an input, speed or turn rate is not finite"),
        }
    }
}

impl std::error::Error for StepError {}

/// Position and heading of a point driven on the ground plane.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TestDrive {
    /// Position in metres.
    pub position: Vec3,
    /// Rotation around +Y in radians; 0 faces -Z, positive turns left
    /// (counter-clockwise seen from above), matching Godot's `rotation.y`.
    pub heading_rad: f32,
}

impl TestDrive {
    /// Advances the state by `dt_s` seconds.
    ///
    /// `throttle` and `steer` are clamped to [-1, 1] so a broken input device
    /// cannot push the body faster than `speed_mps` or `turn_rate_rad_s`.
    pub fn step(
        &mut self,
        dt_s: f32,
        throttle: f32,
        steer: f32,
        speed_mps: f32,
        turn_rate_rad_s: f32,
    ) -> Result<(), StepError> {
        if !dt_s.is_finite() {
            return Err(StepError::NonFiniteDt(dt_s));
        }
        if dt_s < 0.0 {
            return Err(StepError::NegativeDt(dt_s));
        }
        if ![throttle, steer, speed_mps, turn_rate_rad_s]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err(StepError::NonFiniteInput);
        }

        let throttle = throttle.clamp(-1.0, 1.0);
        let steer = steer.clamp(-1.0, 1.0);

        // Turn first, then move: the body travels along the heading it has at
        // the end of the step, which keeps a single-step turn visible.
        let heading = self.heading_rad + steer * turn_rate_rad_s * dt_s;
        let distance = throttle * speed_mps * dt_s;

        // Rotating FORWARD (0, 0, -1) by `heading` around +Y.
        let (sin, cos) = heading.sin_cos();
        let next = Vec3::new(
            self.position.x - sin * distance,
            self.position.y,
            self.position.z - cos * distance,
        );
        if !next.is_finite() || !heading.is_finite() {
            return Err(StepError::NonFiniteInput);
        }

        self.heading_rad = heading;
        self.position = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEED: f32 = 4.0;
    const TURN: f32 = 1.8;

    #[test]
    fn forward_at_heading_zero_decreases_z() {
        let mut drive = TestDrive::default();
        assert_eq!(drive.step(0.5, 1.0, 0.0, SPEED, TURN), Ok(()));
        assert!((drive.position.z - (-2.0)).abs() < 1e-6);
        assert!(drive.position.x.abs() < 1e-6);
        assert_eq!(drive.position.y, 0.0);
    }

    #[test]
    fn positive_steer_turns_left() {
        let mut drive = TestDrive::default();
        assert_eq!(drive.step(0.5, 0.0, 1.0, SPEED, TURN), Ok(()));
        assert!((drive.heading_rad - 0.9).abs() < 1e-6);
        // No throttle, so turning in place must not move the body.
        assert_eq!(drive.position, Vec3::ZERO);

        // Driving forward after a left turn heads towards -X.
        assert_eq!(drive.step(0.5, 1.0, 0.0, SPEED, TURN), Ok(()));
        assert!(drive.position.x < 0.0);
        assert!(drive.position.z < 0.0);
    }

    #[test]
    fn inputs_are_clamped() {
        let mut clamped = TestDrive::default();
        let mut full = TestDrive::default();
        assert_eq!(clamped.step(0.25, 7.0, -3.0, SPEED, TURN), Ok(()));
        assert_eq!(full.step(0.25, 1.0, -1.0, SPEED, TURN), Ok(()));
        assert_eq!(clamped, full);
    }

    #[test]
    fn invalid_dt_is_rejected_without_changing_state() {
        let mut drive = TestDrive::default();
        assert_eq!(
            drive.step(-1.0, 1.0, 0.0, SPEED, TURN),
            Err(StepError::NegativeDt(-1.0))
        );
        assert!(matches!(
            drive.step(f32::NAN, 1.0, 0.0, SPEED, TURN),
            Err(StepError::NonFiniteDt(_))
        ));
        assert_eq!(
            drive.step(f32::INFINITY, 1.0, 0.0, SPEED, TURN),
            Err(StepError::NonFiniteDt(f32::INFINITY))
        );
        assert_eq!(
            drive.step(0.1, f32::NAN, 0.0, SPEED, TURN),
            Err(StepError::NonFiniteInput)
        );
        assert_eq!(drive, TestDrive::default());
    }

    #[test]
    fn same_inputs_give_same_state() {
        let run = || {
            let mut drive = TestDrive::default();
            for i in 0..600 {
                let steer = ((i % 37) as f32 / 18.0) - 1.0;
                let throttle = if i % 5 == 0 { -0.5 } else { 1.0 };
                assert_eq!(drive.step(1.0 / 60.0, throttle, steer, SPEED, TURN), Ok(()));
            }
            drive
        };
        let a = run();
        let b = run();
        assert_eq!(a.position.x.to_bits(), b.position.x.to_bits());
        assert_eq!(a.position.z.to_bits(), b.position.z.to_bits());
        assert_eq!(a.heading_rad.to_bits(), b.heading_rad.to_bits());
    }

    #[test]
    fn error_messages_are_readable() {
        assert_eq!(
            StepError::NegativeDt(-1.0).to_string(),
            "time step is negative: -1 s"
        );
    }
}
