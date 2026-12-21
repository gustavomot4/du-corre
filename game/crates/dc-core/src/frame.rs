//! Transform contract shared by the core and the Godot bridge.
//!
//! The core uses the same axes as Godot so the bridge can copy coordinates
//! one-to-one, without sign flips that are easy to get wrong. Distances are in
//! metres and angles in radians.

/// A plain 3D vector in metres.
///
/// Kept tiny on purpose: the core needs a value type that is independent of
/// any math or engine crate. It carries only what the vehicle model uses.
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

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Rotates around +Y by `angle_rad`. A positive angle turns forward (-Z)
    /// towards the left (-X), the same sign as positive steer.
    pub fn rotated_y(self, angle_rad: f32) -> Self {
        let (sin, cos) = angle_rad.sin_cos();
        Self::new(
            self.x * cos + self.z * sin,
            self.y,
            -self.x * sin + self.z * cos,
        )
    }
}

impl core::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl core::ops::AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl core::ops::Sub for Vec3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl core::ops::Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl core::ops::Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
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
        assert_eq!(RIGHT.cross(UP), -FORWARD);
    }

    #[test]
    fn positive_yaw_turns_forward_to_the_left() {
        let turned = FORWARD.rotated_y(core::f32::consts::FRAC_PI_2);
        assert!((turned - (-RIGHT)).length() < 1e-6, "{turned:?}");
    }
}
