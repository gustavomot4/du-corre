//! A street closed with police cars across it. Up to the third level they leave
//! room to squeeze through on one side; from the fourth on only force does.

use dc_vehicle::frame::Vec3;
use dc_world::Chokepoint;

use crate::posts::Post;

/// Bumper to bumper, and what a car across the street needs, m.
const LONG_M: f32 = 4.0;
/// The room left when they leave one, m: a car and a half.
const GAP_M: f32 = 3.3;
/// Closed means that nobody gets by between two of them, m.
const TIGHT_M: f32 = 1.2;
/// Not quite square to the street, rad, and every other one a little further
/// back when they would touch, m.
const LEAN_RAD: f32 = 0.22;
const BACK_M: f32 = 2.4;

/// A closed street: where, the way the player comes, how wide and its cars.
#[derive(Debug, Clone, PartialEq)]
pub struct Barrier {
    pub at: Vec3,
    pub heading: [f32; 2],
    pub width_m: f32,
    pub cars: Vec<Post>,
}

impl Barrier {
    /// Closes `place` with at most `most` cars. With `gap` they leave room on
    /// one side: the right one if `right`.
    pub fn across(place: &Chokepoint, most: usize, gap: bool, right: bool) -> Self {
        let room = place.room_m;
        let count = if gap {
            ((room - GAP_M) / LONG_M).round()
        } else {
            ((room - TIGHT_M) / LONG_M).ceil()
        };
        let count = (count.max(1.0) as usize).min(most.max(1));
        let covered = if gap {
            // Against the kerb of the other side.
            (count as f32 * (LONG_M + 0.3))
                .min(room - GAP_M)
                .max(LONG_M)
        } else {
            room
        };
        let from = if gap && !right {
            room * 0.5 - covered
        } else {
            -room * 0.5
        };
        let [x, y, z] = place.at;
        let at = Vec3::new(x, y, z);
        let way = Vec3::new(place.heading[0], 0.0, place.heading[1]);
        let side = Vec3::new(-way.z, 0.0, way.x);
        let each = covered / count as f32;
        let cars = (0..count)
            .map(|i| {
                let odd = i % 2 == 1;
                let aside = from + each * (i as f32 + 0.5);
                let back = if odd && each < LONG_M + 0.2 {
                    BACK_M
                } else {
                    0.0
                };
                // Nose to the kerb, one this way and the next the other way.
                let (sin, cos) = LEAN_RAD.sin_cos();
                let nose = if odd { side * -1.0 } else { side };
                let nose = nose * cos - way * sin;
                Post {
                    at: at + side * aside + way * back,
                    heading: [nose.x, nose.z],
                }
            })
            .collect();
        Self {
            at,
            heading: place.heading,
            width_m: room,
            cars,
        }
    }

    /// How far past it somebody is, m, going the way it was meant to stop.
    pub fn passed_m(&self, at: Vec3) -> f32 {
        let gap = at - self.at;
        gap.x * self.heading[0] + gap.z * self.heading[1]
    }

    /// Both ends of the line, for the map.
    pub fn ends(&self) -> [Vec3; 2] {
        let half = self.width_m * 0.5;
        let side = Vec3::new(-self.heading[1], 0.0, self.heading[0]);
        [self.at - side * half, self.at + side * half]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn street(room_m: f32) -> Chokepoint {
        Chokepoint {
            at: [100.0, 5.0, 0.0],
            heading: [1.0, 0.0],
            room_m,
            away_m: 150.0,
            turns_m: 0.0,
        }
    }

    /// Widest place without a car, along the line: south is to their right.
    fn widest(barrier: &Barrier) -> f32 {
        let half = LONG_M * 0.5 * LEAN_RAD.cos();
        let mut spans: Vec<[f32; 2]> = barrier
            .cars
            .iter()
            .map(|c| [c.at.z - half, c.at.z + half])
            .collect();
        spans.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let edge = barrier.width_m * 0.5;
        let mut free: f32 = 0.0;
        let mut last = -edge;
        for [from, to] in spans {
            free = free.max(from - last);
            last = last.max(to);
        }
        free.max(edge - last)
    }

    #[test]
    fn with_a_gap_one_car_and_a_half_gets_through() {
        for room in [6.5, 7.5, 9.0, 11.0, 14.0] {
            for right in [false, true] {
                let barrier = Barrier::across(&street(room), 3, true, right);
                let free = widest(&barrier);
                assert!((2.3..6.0).contains(&free), "{room} m: {free}");
                let lean = barrier.cars.iter().map(|c| c.at.z).sum::<f32>();
                assert!(right == (lean < 0.0), "{room} {right}: {lean}");
            }
        }
    }

    #[test]
    fn closed_is_closed_and_nobody_stands_on_the_pavement() {
        for room in [6.0, 7.5, 9.0, 11.0, 13.0] {
            let barrier = Barrier::across(&street(room), 3, false, true);
            assert!(widest(&barrier) < 1.6, "{room} m: {}", widest(&barrier));
            for car in &barrier.cars {
                assert!(car.at.z.abs() + LONG_M * 0.5 < room * 0.5 + 0.6, "{car:?}");
                let across = car.heading[1].abs();
                assert!(across > 0.95, "{car:?}");
            }
        }
        // Only as many as there are.
        assert_eq!(Barrier::across(&street(20.0), 3, false, true).cars.len(), 3);
    }

    #[test]
    fn who_went_by_is_past_it() {
        let barrier = Barrier::across(&street(9.0), 2, false, true);
        assert_eq!(barrier.passed_m(Vec3::new(130.0, 0.0, 9.0)), 30.0);
        assert!(barrier.passed_m(Vec3::ZERO) < 0.0);
        let [a, b] = barrier.ends();
        assert_eq!(((b - a).length(), a.x), (9.0, 100.0));
    }
}
