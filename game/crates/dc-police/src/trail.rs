//! Where the player went. Whoever chases follows the same ground, which is
//! known to be drivable: through the petrol station, over the kerb, whatever.

use std::collections::VecDeque;

use dc_vehicle::frame::Vec3;

const STEP_M: f32 = 2.5;
const MOST: usize = 180;
/// Further than this in one step is a jump across the map, not driving, m.
const JUMP_M: f32 = 20.0;
/// A chaser joins the trail from this far, m.
const JOIN_M: f32 = 15.0;
const LEVEL_M: f32 = 4.0;
/// Followed in strides of this many crumbs, evened out this many times: nobody
/// slows down for every twitch of the player's wheel.
const STRIDE: usize = 3;
const EVENED: usize = 2;

#[derive(Debug, Clone, Default)]
pub struct Trail {
    crumbs: VecDeque<Vec3>,
    /// Crumbs dropped after the last time anybody saw the player.
    unseen: usize,
}

impl Trail {
    pub fn clear(&mut self) {
        self.crumbs.clear();
        self.unseen = 0;
    }

    /// The player is `at`, in sight of the police or not.
    pub fn drop_at(&mut self, at: Vec3, seen: bool) {
        if seen {
            self.unseen = 0;
        }
        if let Some(last) = self.crumbs.back() {
            let step = (at - *last).length();
            if step > JUMP_M {
                self.clear();
            } else if step < STEP_M {
                return;
            }
        }
        self.crumbs.push_back(at);
        if !seen {
            self.unseen += 1;
        }
        if self.crumbs.len() > MOST {
            self.crumbs.pop_front();
        }
        self.unseen = self.unseen.min(self.crumbs.len());
    }

    /// What is left to drive along the trail from `from` to where the player
    /// was last seen, if the trail goes by.
    pub fn from(&self, from: Vec3) -> Option<Vec<Vec3>> {
        let known = self.crumbs.len() - self.unseen;
        // The latest pass: a loop in between is not worth driving.
        let start = (0..known).rev().find(|&i| {
            let gap = self.crumbs[i] - from;
            gap.x.hypot(gap.z) < JOIN_M && gap.y.abs() < LEVEL_M
        })?;
        let crumbs: Vec<Vec3> = self.crumbs.range(start..known).copied().collect();
        Some(even_out(&crumbs))
    }
}

/// The same way without the wiggles: both ends stay where they are.
fn even_out(crumbs: &[Vec3]) -> Vec<Vec3> {
    let Some(last) = crumbs.last() else {
        return Vec::new();
    };
    let mut way: Vec<Vec3> = crumbs.iter().step_by(STRIDE).copied().collect();
    if way.last() != Some(last) {
        way.push(*last);
    }
    for _ in 0..EVENED {
        let before = way.clone();
        for i in 1..way.len().saturating_sub(1) {
            way[i] = (before[i - 1] + before[i + 1]) * 0.25 + before[i] * 0.5;
        }
    }
    way
}

#[cfg(test)]
mod tests {
    use super::*;

    fn east(m: f32) -> Vec3 {
        Vec3::new(m, 0.0, 0.0)
    }

    #[test]
    fn the_trail_is_joined_where_it_passed_last_and_ends_where_it_was_seen() {
        let mut trail = Trail::default();
        // Out 100 m, back again and off to the south.
        let there = (0..100).map(|i| east(i as f32));
        let back = (0..100).map(|i| east(100.0 - i as f32));
        let south = (0..60).map(|i| Vec3::new(0.0, 0.0, i as f32));
        for (i, at) in there.chain(back).chain(south).enumerate() {
            trail.drop_at(at, i < 240);
        }
        let way = trail.from(Vec3::new(2.0, 0.5, -3.0));
        let way = way.unwrap_or_default();
        assert!((4..8).contains(&way.len()), "{way:?}");
        assert!(way.iter().all(|p| p.x < 1.0 && p.z <= 40.0), "{way:?}");
        assert!(way.last().is_some_and(|p| p.z > 34.0));
        assert_eq!(trail.from(Vec3::new(0.0, 0.0, 80.0)), None);
        assert_eq!(trail.from(Vec3::new(50.0, 12.0, 0.0)), None);
    }

    #[test]
    fn a_wobble_is_not_a_corner() {
        let mut trail = Trail::default();
        for i in 0..80 {
            let aside = if i % 4 < 2 { 0.5 } else { -0.5 };
            trail.drop_at(Vec3::new(i as f32 * 2.6, 0.0, aside), true);
        }
        let way = trail.from(east(10.0)).unwrap_or_default();
        assert!(way.len() > 20);
        let inner = &way[2..way.len() - 2];
        assert!(inner.iter().all(|p| p.z.abs() < 0.3), "{way:?}");
    }

    #[test]
    fn a_jump_across_the_map_starts_a_new_one() {
        let mut trail = Trail::default();
        for i in 0..40 {
            trail.drop_at(east(i as f32), true);
        }
        trail.drop_at(east(900.0), true);
        assert_eq!(trail.from(east(30.0)), None);
        assert_eq!(trail.from(east(900.0)).map(|w| w.len()), Some(1));
        for i in 0..2_000 {
            trail.drop_at(east(900.0 + i as f32), true);
        }
        assert!(trail.crumbs.len() <= MOST);
    }
}
