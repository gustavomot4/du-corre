//! Where things are on the body of a car: lamps, glass, mirrors and plates. The
//! damage needs to know what a hit breaks, and what can come off.

use dc_core::frame::Vec3;
use serde::Deserialize;

/// Left mirror, right mirror, front plate, rear plate.
pub const LOOSE_COUNT: usize = 4;

/// Measured on the generated mesh, in the car's frame, m. Both sides are alike, so
/// only the right one is written down.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodySpec {
    pub headlamp: [f32; 3],
    pub tail_lamp: [f32; 3],
    pub windscreen: Pane,
    pub rear_window: Pane,
    /// Of the front door.
    pub door_window: Pane,
    pub mirror: Space,
    pub front_plate: Space,
    pub rear_plate: Space,
}

/// The middle of a pane of glass and half its size.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pane {
    pub at: [f32; 3],
    pub half_height: f32,
    pub half_width: f32,
}

/// A box that holds something that can come off, and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Space {
    pub low: [f32; 3],
    pub high: [f32; 3],
}

impl BodySpec {
    /// Front left, front right, rear left, rear right.
    pub(crate) fn lamps(&self) -> [Vec3; 4] {
        let [front, rear] = [self.headlamp, self.tail_lamp].map(vec3);
        [mirrored(front), front, mirrored(rear), rear]
    }

    /// Windscreen, rear window, left and right doors.
    pub(crate) fn panes(&self) -> [(Vec3, Pane); 4] {
        let door = vec3(self.door_window.at);
        [
            (vec3(self.windscreen.at), self.windscreen),
            (vec3(self.rear_window.at), self.rear_window),
            (mirrored(door), self.door_window),
            (door, self.door_window),
        ]
    }

    /// Low and high corners, in the order of `LOOSE_COUNT`.
    pub(crate) fn loose(&self) -> [(Vec3, Vec3); LOOSE_COUNT] {
        let corners = |s: Space| (vec3(s.low), vec3(s.high));
        let (low, high) = corners(self.mirror);
        let left = (
            Vec3::new(-high.x, low.y, low.z),
            Vec3::new(-low.x, high.y, high.z),
        );
        let [front, rear] = [self.front_plate, self.rear_plate].map(corners);
        [left, (low, high), front, rear]
    }

    /// What is wrong with it, if anything: every number finite and every box and
    /// pane with a size.
    pub(crate) fn fault(&self) -> Option<&'static str> {
        let spaces = [self.mirror, self.front_plate, self.rear_plate];
        let thick = |s: &Space| (0..3).all(|i| s.high[i] > s.low[i]);
        if !spaces.iter().all(thick) {
            return Some("a box must go from its low corner to its high one");
        }
        if !self
            .panes()
            .iter()
            .all(|(at, pane)| at.is_finite() && pane.half_height > 0.0 && pane.half_width > 0.0)
        {
            return Some("a pane of glass has no size");
        }
        let lamps = self.lamps();
        (!lamps.iter().all(|at| at.is_finite())).then_some("a lamp is nowhere")
    }
}

fn mirrored(at: Vec3) -> Vec3 {
    Vec3::new(-at.x, at.y, at.z)
}

fn vec3([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}
