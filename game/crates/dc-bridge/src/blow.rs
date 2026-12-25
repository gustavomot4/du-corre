//! What a body ran into during a physics step, one entry for each thing.

use godot::classes::PhysicsDirectBodyState3D;
use godot::prelude::*;

/// Contacts read per step. A car against a wall makes four or five, but where its
/// belly touches the ground each triangle underneath takes a few places first.
pub const MOST_CONTACTS: i32 = 32;
/// A push from below on the lower body is the car touching down, not a crash:
/// this much of it upwards, below this height, m.
const LANDING_UP: f32 = 0.7;
const LANDING_BELOW_M: f32 = 0.5;
/// Speed lost in a contact worth looking at, m/s. Leaning on a wall with the
/// throttle down stays under it.
const LIGHT_MPS: f32 = 0.12;

/// What the physics says of an impact is a guess made before it is worked out: a
/// post that touches two shapes of the car counts twice. The speed the body really
/// lost sets it right, but for this much, m/s, which wheels and engine may do.
const OTHER_CAUSES_MPS: f32 = 0.5;

/// A contact the physics says nothing of still tells where a crash was, m/s.
const FAINTEST_MPS: f32 = 1e-3;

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
    let mut blows = touches(state, mass);
    blows.retain(|blow| blow.speed > LIGHT_MPS);
    blows
}

/// The same, set right by the velocity the body had a step ago, m/s in the world.
pub fn blows_since(state: &Gd<PhysicsDirectBodyState3D>, mass: f32, before: Vector3) -> Vec<Blow> {
    let velocity = state.get_linear_velocity();
    let lost = state.get_transform().basis.inverse() * (velocity - before);
    let mut blows = touches(state, mass);
    settle(&mut blows, lost, velocity.length() < before.length());
    blows.retain(|blow| blow.speed > LIGHT_MPS);
    blows
}

fn touches(state: &Gd<PhysicsDirectBodyState3D>, mass: f32) -> Vec<Blow> {
    let to_body = state.get_transform().affine_inverse();
    let mut found: Vec<(u64, Blow)> = Vec::new();
    for i in 0..state.get_contact_count() {
        let push = to_body.basis * state.get_contact_local_normal(i);
        let point = to_body * state.get_contact_local_position(i);
        let impulse = to_body.basis * state.get_contact_impulse(i);
        let speed = impulse.dot(push) / mass.max(1.0);
        let landing = push.y > LANDING_UP && point.y < LANDING_BELOW_M;
        if landing {
            continue;
        }
        let speed = speed.max(FAINTEST_MPS);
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
    for blow in &mut blows {
        blow.push = blow.push.normalized_or_zero();
    }
    blows
}

/// Makes the blows of a step add up to the `lost` velocity, m/s in the body's frame.
/// Only a body that got slower had its speed taken by them.
fn settle(blows: &mut [Blow], lost: Vector3, slower: bool) {
    let told: Vector3 = blows.iter().map(|blow| blow.push * blow.speed).sum();
    let sum = told.length();
    if sum <= 0.0 {
        return;
    }
    let real = lost.dot(told / sum).max(0.0);
    let most = real + OTHER_CAUSES_MPS;
    let least = if slower { real - OTHER_CAUSES_MPS } else { 0.0 };
    let share = sum.clamp(least.min(most), most) / sum;
    for blow in blows {
        blow.speed *= share;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blow(push: Vector3, speed: f32) -> Blow {
        Blow {
            low: Vector3::ZERO,
            high: Vector3::ZERO,
            push,
            speed,
            slide: 0.0,
        }
    }

    #[test]
    fn a_crash_counts_once_and_never_goes_unnoticed() {
        let back = Vector3::new(0.0, 0.0, 1.0);
        let felt = |told: f32, lost: f32, slower: bool| {
            let mut blows = [blow(back, told)];
            settle(&mut blows, back * lost, slower);
            blows[0].speed
        };
        // Two shapes of the car on the same post.
        assert!((felt(24.0, 11.5, true) - 12.0).abs() < 0.01);
        // As the physics said.
        assert_eq!(felt(10.4, 10.6, true), 10.4);
        // It said almost nothing of a real crash.
        assert!((felt(0.2, 10.5, true) - 10.0).abs() < 0.01);
        assert!((felt(FAINTEST_MPS, 10.5, true) - 10.0).abs() < 0.01);
        // Leaning on a wall, or put somewhere else at another speed.
        assert_eq!(felt(0.2, 0.05, true), 0.2);
        assert_eq!(felt(0.3, 11.0, false), 0.3);
    }
}
