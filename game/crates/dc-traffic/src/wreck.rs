//! What a crash leaves on a car of the traffic. There are too many of them for
//! the panel by panel damage of the player's car: each one is eight patches
//! around the body, few enough to travel with it to the graphics card.

use crate::kinds::Kind;

/// Speed a panel takes without a mark, m/s.
const SOFT_MPS: f32 = 0.5;
/// Of the deepest dent, for each m/s above that.
const CRUSH_PER_MPS: f32 = 0.14;
/// A bumper gives more than a door, but the door folds sooner.
const DOOR: f32 = 1.25;
/// Radiator gone: how deep the whole front can go before that.
const DEAD_FRONT: f32 = 0.62;
/// Everything around the car added up, with which nobody drives on.
const DEAD_SUM: f32 = 2.6;
/// Dent that takes the lamp of its corner along.
const LAMP: f32 = 0.4;
/// Steps of a patch in `code`.
const STEPS: f32 = 7.0;

/// Clockwise seen from above.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Patch {
    FrontLeft,
    Front,
    FrontRight,
    Right,
    RearRight,
    Rear,
    RearLeft,
    Left,
}

impl Patch {
    pub const COUNT: usize = 8;
    const NOSE: [Self; 3] = [Self::FrontLeft, Self::Front, Self::FrontRight];
    const TAIL: [Self; 3] = [Self::RearLeft, Self::Rear, Self::RearRight];
    const RIGHT: [Self; 3] = [Self::FrontRight, Self::Right, Self::RearRight];
    const LEFT: [Self; 3] = [Self::FrontLeft, Self::Left, Self::RearLeft];
}

/// How far in each patch is, 0 whole to 1 as deep as it goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wreck {
    depth: [f32; Patch::COUNT],
}

impl Wreck {
    /// A blow at `point`, pushing along the unit vector `push` and taking
    /// `speed_mps` from the car. All in the car's frame: origin on the ground
    /// between the axles, x to the right and the front towards -z. Tells
    /// whether it left a mark.
    pub fn take(&mut self, kind: &Kind, point: [f32; 3], push: [f32; 3], speed_mps: f32) -> bool {
        let depth = (speed_mps - SOFT_MPS) * CRUSH_PER_MPS;
        // Comparing this way also turns away what is not a number.
        if !(depth > 0.0 && point.iter().chain(&push).all(|v| v.is_finite())) {
            return false;
        }
        let (front, rear) = (
            -kind.axles_m * 0.5 - kind.nose_m,
            kind.tail_m - kind.axles_m * 0.5,
        );
        let across = (point[0] / kind.half_width_m).clamp(-1.0, 1.0);
        let along = ((point[2] - (front + rear) * 0.5) / ((rear - front) * 0.5)).clamp(-1.0, 1.0);
        let end = if along < 0.0 {
            Patch::NOSE
        } else {
            Patch::TAIL
        };
        let side = if across < 0.0 {
            Patch::LEFT
        } else {
            Patch::RIGHT
        };
        self.press(end, across, depth * push[2].abs());
        self.press(side, along, depth * push[0].abs() * DOOR);
        true
    }

    /// Pushes three patches in a row, standing at -1, 0 and 1, by how close
    /// they are to `at`.
    fn press(&mut self, row: [Patch; 3], at: f32, depth: f32) {
        for (patch, stands) in row.into_iter().zip([-1.0, 0.0, 1.0]) {
            let share = 1.0 - (at - stands).abs() * 0.5;
            let now = &mut self.depth[patch as usize];
            *now = (*now + depth * share.max(0.0)).min(1.0);
        }
    }

    pub fn depth(&self, patch: Patch) -> f32 {
        self.depth[patch as usize]
    }

    /// How deep the worst patch is.
    pub fn worst(&self) -> f32 {
        self.depth.iter().copied().fold(0.0, f32::max)
    }

    /// Whether the engine still runs and the wheels still turn.
    pub fn drives(&self) -> bool {
        self.depth(Patch::Front) < DEAD_FRONT && self.depth.iter().sum::<f32>() < DEAD_SUM
    }

    pub fn lamp_out(&self, corner: Patch) -> bool {
        self.depth(corner) > LAMP
    }

    /// The eight patches in 24 bits, three each and `FrontLeft` lowest: what a
    /// 32-bit float can carry whole to a shader.
    pub fn code(&self) -> u32 {
        self.depth
            .iter()
            .rev()
            .fold(0, |code, depth| code << 3 | (depth * STEPS).round() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::KINDS;

    const HATCH: &Kind = &KINDS[0];
    const BACK: [f32; 3] = [0.0, 0.0, 1.0];

    fn after(point: [f32; 3], push: [f32; 3], speed: f32) -> Wreck {
        let mut wreck = Wreck::default();
        wreck.take(HATCH, point, push, speed);
        wreck
    }

    #[test]
    fn a_nudge_leaves_nothing_and_a_crash_does() {
        let mut wreck = Wreck::default();
        assert!(!wreck.take(HATCH, [0.0, 0.5, -1.9], BACK, 0.4));
        assert!(!wreck.take(HATCH, [0.0, 0.5, -1.9], BACK, f32::NAN));
        assert!(wreck.code() == 0 && wreck.drives());
        assert!(wreck.take(HATCH, [0.0, 0.5, -1.9], BACK, 4.0));
        assert!(wreck.code() != 0 && wreck.worst() > 0.3);
    }

    #[test]
    fn the_blow_marks_the_side_it_came_from() {
        let front = after([0.0, 0.5, -1.9], BACK, 4.0);
        assert!(front.depth(Patch::Front) > front.depth(Patch::FrontLeft));
        assert_eq!(
            front.depth(Patch::FrontLeft),
            front.depth(Patch::FrontRight)
        );
        assert_eq!(front.depth(Patch::Rear), 0.0);

        let door = after([0.84, 0.5, 0.0], [-1.0, 0.0, 0.0], 4.0);
        assert!(door.depth(Patch::Right) > door.depth(Patch::RearRight));
        assert_eq!(door.depth(Patch::Left), 0.0);

        let corner = after([-0.8, 0.5, 1.9], [0.0, 0.0, -1.0], 5.0);
        assert!(corner.lamp_out(Patch::RearLeft));
        assert!(!corner.lamp_out(Patch::RearRight));
    }

    #[test]
    fn a_light_crash_lets_it_drive_on_and_a_hard_one_does_not() {
        assert!(after([0.3, 0.5, -1.9], BACK, 3.0).drives());
        assert!(!after([0.3, 0.5, -1.9], BACK, 8.0).drives());
        // From behind the engine is safe until the whole car is short.
        assert!(after([0.3, 0.5, 1.9], [0.0, 0.0, -1.0], 8.0).drives());
    }

    #[test]
    fn the_code_fits_a_float_and_keeps_the_order() {
        let mut worst = Wreck::default();
        for z in [-1.9, 0.0, 1.9] {
            for x in [-0.84, 0.0, 0.84_f32] {
                worst.take(HATCH, [x, 0.5, z], [-x.signum(), 0.0, 0.0], 90.0);
                worst.take(HATCH, [x, 0.5, z], [0.0, 0.0, -1.0], 90.0);
            }
        }
        assert_eq!(worst.code(), 0xFF_FFFF);
        assert_eq!(worst.code() as f32 as u32, worst.code());

        let front = after([-0.84, 0.5, -1.9], BACK, 20.0).code();
        assert_eq!((front & 7, front >> 3 & 7, front >> 6), (7, 7, 0));
    }
}
