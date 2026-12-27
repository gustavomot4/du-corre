//! Men and horses of stone, for the monuments: each is put together from the
//! same strokes, and what tells one from the other is how it stands.

use crate::sculpt::{Axes, Clay, P3, between, cross, dot, less, long, plus, times, unit};

/// Ahead, to the right and up of someone who looks along `ahead`.
#[derive(Debug, Clone, Copy)]
struct Stance {
    at: P3,
    ahead: P3,
    right: P3,
    tall: f64,
}

impl Stance {
    /// From measures in statures.
    fn way(&self, ahead: f64, up: f64, right: f64) -> P3 {
        plus(
            times(self.ahead, ahead * self.tall),
            plus(
                [0.0, up * self.tall, 0.0],
                times(self.right, right * self.tall),
            ),
        )
    }
}

/// What someone has on besides the skin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wear {
    Nothing,
    /// A band from the shoulder to the hip, to pull by.
    Band,
    /// Cloth rolled over one shoulder.
    Roll,
    /// From the shoulders to the calves.
    Cloak,
}

/// A man, in statures and degrees. Left is what comes first in the pairs.
#[derive(Debug, Clone, Copy)]
pub struct Man {
    /// Below the hips, on the ground.
    pub at: P3,
    /// Where he looks, in plan: 0 is along x.
    pub faces: f64,
    pub tall: f64,
    pub hips: f64,
    /// Of the trunk: ahead, and to the right.
    pub leans: [f64; 2],
    /// Shoulders and head against the hips, to the right; and the head down.
    pub turns: [f64; 3],
    /// Ankles from the hips: ahead, up from the ground and out to its side.
    pub feet: [P3; 2],
    /// Hands from the shoulders: ahead, up and out to its side.
    pub hands: [P3; 2],
    pub wears: Wear,
    pub beard: bool,
    pub cap: bool,
}

/// Lengths of the bones, in statures.
const THIGH: f64 = 0.250;
const SHIN: f64 = 0.235;
const ARM: f64 = 0.178;
const FOREARM: f64 = 0.165;

/// The joint between two bones that go from `a` to `b`, on the side of `pole`.
fn joint(a: P3, b: P3, (first, second): (f64, f64), pole: P3) -> (P3, P3) {
    let way = unit(less(b, a));
    let reach = long(less(b, a)).clamp((first - second).abs() + 1e-3, (first + second) * 0.998);
    let along = (first * first - second * second + reach * reach) / (2.0 * reach);
    let out = (first * first - along * along).max(0.0).sqrt();
    let side = unit(less(pole, times(way, dot(pole, way))));
    let bend = plus(a, plus(times(way, along), times(side, out)));
    (bend, plus(a, times(way, reach)))
}

fn turned(p: P3, axis: P3, degrees: f64) -> P3 {
    let (s, c) = degrees.to_radians().sin_cos();
    plus(
        plus(times(p, c), times(cross(axis, p), s)),
        times(axis, dot(axis, p) * (1.0 - c)),
    )
}

/// The parts of a statue, each cast by itself: the finer ones have a face.
#[derive(Debug, Clone, Default)]
pub struct Statue {
    pub bodies: Vec<Clay>,
    pub heads: Vec<Clay>,
}

impl Man {
    pub fn standing(x: f64, z: f64, faces: f64) -> Self {
        Self {
            at: [x, 0.0, z],
            faces,
            tall: 4.25,
            hips: 0.505,
            leans: [0.0, 0.0],
            turns: [0.0; 3],
            feet: [[0.02, 0.0, 0.05], [-0.02, 0.0, 0.05]],
            hands: [[0.03, -0.33, 0.03], [0.03, -0.33, 0.03]],
            wears: Wear::Nothing,
            beard: false,
            cap: false,
        }
    }

    pub fn model(&self, into: &mut Statue) {
        let (s, c) = self.faces.to_radians().sin_cos();
        let ahead = [c, 0.0, s];
        let stance = Stance {
            at: self.at,
            ahead,
            right: [-s, 0.0, c],
            tall: self.tall,
        };
        let k = self.tall;
        let up = [0.0, 1.0, 0.0];
        let hips = plus(stance.at, stance.way(0.0, self.hips, 0.0));
        let mut spine = turned(up, stance.right, -self.leans[0]);
        spine = turned(spine, stance.ahead, self.leans[1]);
        let hip_axes = Axes::new(spine, stance.ahead);
        // Turning right brings the left shoulder ahead.
        let chest_axes = Axes::new(spine, turned(stance.ahead, up, -self.turns[0]));
        let [front, _, right] = chest_axes.0;
        let on_chest = |p: P3| chest_axes.at(times(p, k));
        let neck = plus(hips, times(spine, 0.325 * k));
        let chest = plus(hips, times(spine, 0.215 * k));
        let mut body = Clay::new(0.045 * k);
        // Trunk: hips, belly, ribs and what lies over them.
        body.egg(
            plus(hips, times(spine, 0.012 * k)),
            hip_axes,
            [0.072 * k, 0.078 * k, 0.088 * k],
        );
        body.egg(
            plus(hips, times(spine, 0.105 * k)),
            chest_axes,
            [0.062 * k, 0.095 * k, 0.082 * k],
        );
        body.egg(chest, chest_axes, [0.080 * k, 0.110 * k, 0.106 * k]);
        body.melt(0.022 * k);
        for side in [-1.0, 1.0] {
            let breast = plus(chest, on_chest([0.040, 0.028, 0.045 * side]));
            body.egg(breast, chest_axes, [0.036 * k, 0.040 * k, 0.052 * k]);
            let blade = plus(chest, on_chest([-0.040, 0.045, 0.052 * side]));
            body.egg(blade, chest_axes, [0.034 * k, 0.062 * k, 0.045 * k]);
            let seat = plus(hips, hip_axes.at(times([-0.045, -0.018, 0.042 * side], k)));
            body.egg(seat, hip_axes, [0.044 * k, 0.052 * k, 0.048 * k]);
        }
        let shoulder = |side: f64| plus(chest, on_chest([-0.004, 0.068, 0.112 * side]));
        for side in [-1.0, 1.0] {
            // From the neck down to the shoulders.
            body.limb(
                plus(neck, times(spine, 0.022 * k)),
                shoulder(side),
                0.034 * k,
                0.040 * k,
            );
        }
        for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
            let hip = plus(hips, hip_axes.at(times([0.0, -0.012, 0.047 * side], k)));
            let foot = self.feet[n];
            let ankle = plus(
                stance.at,
                stance.way(foot[0], foot[1] + 0.042, (0.047 + foot[2]) * side),
            );
            let pole = plus(stance.ahead, times(stance.right, 0.22 * side));
            let (knee, ankle) = joint(hip, ankle, (THIGH * k, SHIN * k), pole);
            body.melt(0.028 * k);
            body.limb(hip, knee, 0.071 * k, 0.047 * k);
            body.melt(0.018 * k);
            body.limb(knee, ankle, 0.040 * k, 0.027 * k);
            let back = unit(less(between(hip, ankle, 0.5), knee));
            let calf = plus(between(knee, ankle, 0.30), times(back, 0.012 * k));
            let shin = Axes::new(less(knee, ankle), stance.ahead);
            body.egg(calf, shin, [0.041 * k, 0.075 * k, 0.039 * k]);
            // The foot stays flat, or hangs from an ankle in the air.
            let toe_way = plus(stance.ahead, times(stance.right, 0.25 * side));
            let sole = plus(ankle, [0.0, -0.020 * k, 0.0]);
            let toes = plus(
                plus(sole, times(unit(toe_way), 0.098 * k)),
                [0.0, -0.006 * k, 0.0],
            );
            body.limb(
                plus(sole, times(toe_way, -0.018 * k)),
                toes,
                0.031 * k,
                0.022 * k,
            );
        }
        for (n, side) in [-1.0, 1.0].into_iter().enumerate() {
            let from = shoulder(side);
            let [a, u, o] = self.hands[n];
            let hand = plus(
                from,
                plus(
                    times(front, a * k),
                    plus(times(up, u * k), times(right, o * side * k)),
                ),
            );
            let pole = plus(
                times(front, -0.55),
                plus(times(right, 0.8 * side), [0.0, -0.45, 0.0]),
            );
            let (elbow, wrist) = joint(from, hand, (ARM * k, FOREARM * k), pole);
            body.melt(0.022 * k);
            body.egg(from, chest_axes, [0.052 * k, 0.057 * k, 0.050 * k]);
            body.limb(from, elbow, 0.044 * k, 0.035 * k);
            body.melt(0.014 * k);
            body.limb(elbow, wrist, 0.038 * k, 0.026 * k);
            let palm = plus(wrist, times(unit(less(wrist, elbow)), 0.030 * k));
            body.limb(wrist, palm, 0.028 * k, 0.031 * k);
        }
        self.dress(&mut body, (hips, chest, spine), chest_axes);
        into.bodies.push(body);

        // The head.
        let look = turned(
            turned(stance.ahead, up, -self.turns[0]),
            spine,
            -self.turns[1],
        );
        let straight = Axes::new(between(spine, up, 0.4), look);
        let side = straight.0[2];
        let axes = Axes::new(
            turned(straight.0[1], side, -self.turns[2]),
            turned(straight.0[0], side, -self.turns[2]),
        );
        let base = plus(neck, times(axes.0[1], 0.045 * k));
        let on_head = |p: P3| plus(base, axes.at(times(p, k)));
        // Large for the body, as he carved them.
        let k = 1.17 * k;
        let mut head = Clay::new(0.020 * k);
        head.limb(
            plus(neck, times(spine, -0.03 * k)),
            base,
            0.043 * k,
            0.036 * k,
        );
        head.egg(
            on_head([-0.006, 0.070, 0.0]),
            axes,
            [0.056 * k, 0.054 * k, 0.045 * k],
        );
        head.melt(0.012 * k);
        head.egg(
            on_head([0.016, 0.034, 0.0]),
            axes,
            [0.038 * k, 0.046 * k, 0.034 * k],
        );
        // Brow, nose and mouth.
        head.melt(0.006 * k);
        head.limb(
            on_head([0.043, 0.069, -0.022]),
            on_head([0.043, 0.069, 0.022]),
            0.0085 * k,
            0.0085 * k,
        );
        head.limb(
            on_head([0.047, 0.066, 0.0]),
            on_head([0.058, 0.040, 0.0]),
            0.0065 * k,
            0.010 * k,
        );
        head.limb(
            on_head([0.046, 0.019, -0.010]),
            on_head([0.046, 0.019, 0.010]),
            0.0075 * k,
            0.0075 * k,
        );
        for ear in [-1.0, 1.0] {
            head.egg(
                on_head([-0.004, 0.050, 0.043 * ear]),
                axes,
                [0.010 * k, 0.017 * k, 0.007 * k],
            );
        }
        if self.beard {
            head.melt(0.010 * k);
            head.egg(
                on_head([0.034, 0.000, 0.0]),
                axes,
                [0.026 * k, 0.040 * k, 0.030 * k],
            );
        }
        // Hair cut like a helmet, or a cap down to the neck.
        head.melt(0.004 * k);
        head.egg(
            on_head([-0.014, 0.080, 0.0]),
            axes,
            [0.057 * k, 0.050 * k, 0.050 * k],
        );
        if self.cap {
            head.egg(
                on_head([-0.034, 0.030, 0.0]),
                axes,
                [0.032 * k, 0.055 * k, 0.044 * k],
            );
        }
        into.heads.push(head);
    }

    fn dress(&self, body: &mut Clay, (hips, chest, spine): (P3, P3, P3), axes: Axes) {
        let k = self.tall;
        let at = |from: P3, p: P3| plus(from, axes.at(times(p, k)));
        body.melt(0.008 * k);
        match self.wears {
            Wear::Nothing => {}
            Wear::Band => {
                let points = [
                    [-0.085, -0.03, -0.02],
                    [-0.045, 0.075, 0.065],
                    [0.010, 0.112, 0.085],
                    [0.062, 0.060, 0.060],
                    [0.085, 0.0, 0.010],
                    [0.066, -0.075, -0.055],
                    [0.0, -0.10, -0.088],
                ];
                body.chain(&points.map(|p| (at(chest, p), 0.014 * k)));
            }
            Wear::Roll => {
                let points = [
                    [-0.075, -0.06, 0.09],
                    [-0.050, 0.070, 0.115],
                    [0.015, 0.115, 0.118],
                    [0.070, 0.040, 0.125],
                    [0.072, -0.060, 0.125],
                ];
                body.chain(&points.map(|p| (at(chest, p), 0.030 * k)));
            }
            Wear::Cloak => {
                body.melt(0.03 * k);
                let back = axes.0[0];
                for side in [-0.085, 0.0, 0.085] {
                    let top = at(chest, [-0.052, 0.075, side]);
                    let foot = plus(at(hips, [-0.10, -0.30, side * 1.25]), times(back, 0.0));
                    body.limb(top, between(top, foot, 0.5), 0.050 * k, 0.058 * k);
                    body.limb(between(top, foot, 0.5), foot, 0.058 * k, 0.062 * k);
                }
                body.limb(
                    at(chest, [0.02, 0.095, -0.10]),
                    at(chest, [0.02, 0.095, 0.10]),
                    0.048 * k,
                    0.048 * k,
                );
            }
        }
        // A cloth round the loins.
        body.melt(0.02 * k);
        body.egg(
            plus(hips, times(spine, -0.03 * k)),
            axes,
            [0.070 * k, 0.050 * k, 0.082 * k],
        );
    }
}
