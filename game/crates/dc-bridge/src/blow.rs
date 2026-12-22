//! What a body ran into during a physics step, one entry for each thing.

use godot::classes::PhysicsDirectBodyState3D;
use godot::prelude::*;

/// Contacts read per step; a car against a wall makes four or five.
pub const MOST_CONTACTS: i32 = 8;
/// The same for a body that lies on the road with its whole belly, where each
/// triangle underneath takes a few places before the crash gets one.
pub const MOST_CONTACTS_LYING: i32 = 32;
/// A push from below on the lower body is the car touching down, not a crash:
/// this much of it upwards, below this height, m.
const LANDING_UP: f32 = 0.7;
const LANDING_BELOW_M: f32 = 0.5;
/// Speed lost in a contact worth looking at, m/s. Leaning on a wall with the
/// throttle down stays under it.
const LIGHT_MPS: f32 = 0.12;

/// The contacts with one thing in one step, added up, in the body's frame.
pub struct Blow {
    pub low: Vector3,
    pub high: Vector3,
    /// Unit vector into the body.
    pub push: Vector3,
    /// Speed it took from the body, m/s.
    pub speed: f32,
    /// How fast the other thing slid along, m/s.
    pub slide: f32,
}

impl Blow {
    pub fn middle(&self) -> Vector3 {
        (self.low + self.high) * 0.5
    }
}

/// The blows of this step. `mass` turns impulses into speed, kg.
pub fn blows(state: &Gd<PhysicsDirectBodyState3D>, mass: f32) -> Vec<Blow> {
    let to_body = state.get_transform().affine_inverse();
    let mut found: Vec<(u64, Blow)> = Vec::new();
    for i in 0..state.get_contact_count() {
        let push = to_body.basis * state.get_contact_local_normal(i);
        let point = to_body * state.get_contact_local_position(i);
        let impulse = to_body.basis * state.get_contact_impulse(i);
        let speed = impulse.dot(push) / mass.max(1.0);
        let landing = push.y > LANDING_UP && point.y < LANDING_BELOW_M;
        if landing || speed <= 0.0 {
            continue;
        }
        let slide = state.get_contact_local_velocity_at_position(i)
            - state.get_contact_collider_velocity_at_position(i);
        let slide = to_body.basis * slide;
        let slide = (slide - push * slide.dot(push)).length();
        let who = state.get_contact_collider_id(i);
        match found.iter_mut().find(|(other, _)| *other == who) {
            Some((_, blow)) => {
                blow.low = blow.low.coord_min(point);
                blow.high = blow.high.coord_max(point);
                blow.push += push * speed;
                blow.speed += speed;
                blow.slide = blow.slide.max(slide);
            }
            None => found.push((
                who,
                Blow {
                    low: point,
                    high: point,
                    push: push * speed,
                    speed,
                    slide,
                },
            )),
        }
    }
    let mut blows: Vec<Blow> = found.into_iter().map(|(_, blow)| blow).collect();
    blows.retain(|blow| blow.speed > LIGHT_MPS);
    for blow in &mut blows {
        blow.push = blow.push.normalized_or_zero();
    }
    blows
}
