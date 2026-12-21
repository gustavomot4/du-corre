//! Transform contract shared by the core and the Godot bridge.
//!
//! The core uses the same axes as Godot so the bridge can copy coordinates
//! one-to-one, without sign flips that are easy to get wrong. Distances are in
//! metres and angles in radians.

/// A plain 3D vector in metres.
///
/// Kept tiny on purpose: the core needs a value type that is independent of
/// any math or engine crate, and phase 0 only adds and scales vectors.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// World up, as in Godot.
pub const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// Local forward of every body: Godot cameras and `look_at` treat -Z as front,
/// so vehicles follow the same rule.
pub const FORWARD: Vec3 = Vec3::new(0.0, 0.0, -1.0);

/// Local right, completing a right-handed basis with `UP` and `FORWARD`.
pub const RIGHT: Vec3 = Vec3::new(1.0, 0.0, 0.0);

/// Unit of every length in the core.
pub const METRES_PER_UNIT: f32 = 1.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_is_right_handed() {
        // RIGHT x UP must give -FORWARD (that is, +Z, the back of the body).
        let cross = Vec3::new(
            RIGHT.y * UP.z - RIGHT.z * UP.y,
            RIGHT.z * UP.x - RIGHT.x * UP.z,
            RIGHT.x * UP.y - RIGHT.y * UP.x,
        );
        assert_eq!(cross, Vec3::new(-FORWARD.x, -FORWARD.y, -FORWARD.z));
    }
}
