//! Who does what. Alone, a police car follows; together they take places around
//! the player: one brakes in front, one on each side closes the way, and one goes
//! for the rear corner to spin them round. The more they want the player, the
//! more of them there are and the less they mind the paint.

use crate::chaser::Role;

/// What the police puts in the streets at a level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Force {
    /// Cars after the player.
    pub chasing: usize,
    /// Closed streets at a time, cars in each at most, and seconds between one
    /// and the next.
    pub barriers: usize,
    pub barrier_cars: usize,
    pub barrier_every_s: f32,
    /// Whether they leave room to squeeze through.
    pub gap: bool,
    /// Streets watched on the edge of a search.
    pub gates: usize,
    /// Between two cars that join, s.
    pub backup_s: f32,
}

impl Force {
    pub fn at(level: u8) -> Self {
        let force = |chasing, barriers, barrier_cars, barrier_every_s, gap, gates, backup_s| Self {
            chasing,
            barriers,
            barrier_cars,
            barrier_every_s,
            gap,
            gates,
            backup_s,
        };
        match level {
            0 | 1 => force(2, 0, 0, 30.0, true, 0, 5.0),
            2 => force(3, 1, 2, 24.0, true, 1, 4.5),
            3 => force(4, 1, 3, 19.0, true, 2, 4.0),
            4 => force(5, 1, 3, 15.0, false, 3, 3.5),
            _ => force(7, 2, 3, 11.0, false, 4, 3.0),
        }
    }

    /// Places to fill, the most wanted first.
    fn roles(level: u8) -> &'static [Role] {
        use Role::{Ahead, Behind, Beside, OtherSide, Reserve, Spin};
        match level {
            0 | 1 => &[Behind, Beside],
            2 => &[Spin, Behind, Beside],
            3 => &[Spin, Ahead, Behind, Beside],
            4 => &[Spin, Ahead, Beside, OtherSide, Behind],
            _ => &[Spin, Ahead, Beside, OtherSide, Behind, Reserve],
        }
    }
}

/// A car on the hunt as the player sees it: metres ahead of them and to their
/// right, and what it is doing now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hunter {
    pub ahead_m: f32,
    pub right_m: f32,
    pub role: Role,
}

/// A place somebody already has is worth this many metres of driving.
const SETTLED_M: f32 = 9.0;
/// Going round the player to get ahead takes longer than it looks.
const OVERTAKE: f32 = 1.6;

/// Shares the places out, so that each is taken by who is closest to it.
pub fn share_out(hunters: &[Hunter], level: u8) -> Vec<Role> {
    let mut shared = vec![Role::Reserve; hunters.len()];
    let mut free: Vec<usize> = (0..hunters.len()).collect();
    for &role in Force::roles(level) {
        let (ahead, right) = role.place();
        let cost = |i: usize| {
            let hunter = &hunters[i];
            let short = ahead - hunter.ahead_m;
            let along = if short > 0.0 {
                short * OVERTAKE
            } else {
                -short
            };
            // Whoever spins them does it from the side they are on.
            let aside = if role == Role::Spin {
                (hunter.right_m.abs() - right).abs()
            } else {
                (hunter.right_m - right).abs()
            };
            let settled = if hunter.role == role { SETTLED_M } else { 0.0 };
            along + aside - settled
        };
        let best = (0..free.len()).min_by(|&a, &b| cost(free[a]).total_cmp(&cost(free[b])));
        let Some(best) = best else {
            break;
        };
        shared[free.swap_remove(best)] = role;
    }
    shared
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hunter(ahead_m: f32, right_m: f32, role: Role) -> Hunter {
        Hunter {
            ahead_m,
            right_m,
            role,
        }
    }

    #[test]
    fn each_level_is_worse_than_the_one_before() {
        for level in 1..5 {
            let (now, next) = (Force::at(level), Force::at(level + 1));
            assert!(next.chasing > now.chasing);
            assert!(next.barrier_every_s < now.barrier_every_s);
            assert!(next.gates > now.gates && next.barriers >= now.barriers);
            assert!(now.gap || !next.gap);
        }
    }

    #[test]
    fn the_nearest_takes_each_place_and_keeps_it() {
        let idle = Role::Reserve;
        let hunters = [
            hunter(-30.0, 0.0, idle),
            hunter(9.0, 1.0, idle),
            hunter(-4.0, -2.0, idle),
            hunter(1.0, 3.0, idle),
            hunter(0.0, -3.5, idle),
        ];
        let roles = share_out(&hunters, 4);
        assert_eq!(
            roles,
            [
                Role::Behind,
                Role::Ahead,
                Role::Spin,
                Role::Beside,
                Role::OtherSide
            ]
        );
        // A metre of advantage is no reason to change places.
        let swapped = [
            hunter(-3.2, 1.9, Role::Behind),
            hunter(-4.4, 1.9, Role::Spin),
        ];
        assert_eq!(share_out(&swapped, 2), [Role::Behind, Role::Spin]);
    }

    #[test]
    fn whoever_is_left_over_waits_for_a_turn() {
        let crowd = vec![hunter(-10.0, 0.0, Role::Reserve); 8];
        let roles = share_out(&crowd, 5);
        assert_eq!(roles.iter().filter(|r| **r == Role::Reserve).count(), 3);
        assert_eq!(share_out(&crowd[..1], 1), [Role::Behind]);
        assert!(share_out(&[], 5).is_empty());
    }
}
