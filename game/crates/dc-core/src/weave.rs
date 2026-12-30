//! A way between cars, for who drives faster than they do. Everything is told in
//! the frame of the road: metres along it and metres across, to the right. The
//! driver tries every place across the road, sees how long each one stays free
//! and takes the best.

/// Sideways a car gains this much, m/s², at no wider an angle than this (tangent).
const SIDE_MPS2: f32 = 6.0;
const WIDEST: f32 = 0.16;
/// Slow, the wheels turn further: by this much more standing still, and none from
/// this speed on, m/s.
const WIDER: f32 = 0.34;
const WIDER_MPS: f32 = 9.0;
/// How far ahead a way is thought through, s, and in what steps, s and m.
const AHEAD_S: f32 = 3.2;
const STEP_S: f32 = 0.08;
const AIM_M: f32 = 0.2;
/// Room left to a door and to a bumper, m.
const DOOR_M: f32 = 0.14;
const BUMPER_M: f32 = 0.4;
/// A driver would rather have this much more to the doors, m, and it is worth so
/// many seconds of free road.
const AIR_M: f32 = 0.3;
const AIR: f32 = 0.35;
/// Standing, a driver thinks as if the car went at this, m/s.
const THINKS_MPS: f32 = 5.0;
/// What a metre across costs, s, and one away from where the car was going already.
const ACROSS: f32 = 0.05;
const HOLDS: f32 = 0.08;
/// The line itself is worth this much more than anywhere else, s.
const LINE: f32 = 0.12;

/// Somebody in the way: middle, from the middle of the driver's car, and half sizes,
/// along the road and across it, m, and where it is going, m/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub going: [f32; 2],
}

/// The driver's own car across the road: where it is, how fast it moves there and
/// where it was going, m and m/s to the right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Across {
    pub at: f32,
    pub side: f32,
    pub aim: f32,
}

/// The way chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub aim: f32,
    /// Bumper to bumper up to whoever closes it, m, and how fast they go, m/s.
    pub closed_by: Option<(f32, f32)>,
}

impl Across {
    /// One step towards `aim`, as fast as still lets the car straighten up in the
    /// room there is.
    pub fn slide(&mut self, speed: f32, dt: f32) {
        let gap = self.aim - self.at;
        let most = (1.4 * SIDE_MPS2 * gap.abs()).sqrt();
        let angle = WIDEST + WIDER * (1.0 - speed / WIDER_MPS).max(0.0);
        let wish = gap.signum() * most.min(speed * angle);
        self.side += (wish - self.side).clamp(-SIDE_MPS2 * dt, SIDE_MPS2 * dt);
        if speed < 0.2 {
            self.side = 0.0;
        }
        self.at += self.side * dt;
    }

    /// The best way for a car of half sizes `own` at `speed`, with `room` for its
    /// middle on the left and on the right of the line.
    pub fn way_through(&self, speed: f32, own: [f32; 2], room: [f32; 2], blocks: &[Block]) -> Gap {
        let worth = |aim: f32| {
            let (free, hit) = self.free_for(aim, speed.max(THINKS_MPS), own, blocks);
            let value = free - ACROSS * (aim - self.at).abs() - HOLDS * (aim - self.aim).abs();
            (value + if aim == 0.0 { LINE } else { 0.0 }, hit)
        };
        let [left, right] = room;
        let mut chosen = self.aim.clamp(-left, right);
        let (mut best, mut hit) = worth(chosen);
        let steps = ((left + right) / AIM_M) as i32;
        let all = (0..=steps).map(|k| -left + k as f32 * AIM_M);
        for aim in all.chain([0.0]) {
            let (value, there) = worth(aim);
            if value > best {
                (best, hit, chosen) = (value, there, aim);
            }
        }
        Gap {
            aim: chosen,
            closed_by: hit.map(|b| (b.at[0] - b.half[0] - own[0], b.going[0])),
        }
    }

    /// Seconds until it touches somebody on the way to `aim`, and whom.
    fn free_for<'a>(
        &self,
        aim: f32,
        speed: f32,
        own: [f32; 2],
        blocks: &'a [Block],
    ) -> (f32, Option<&'a Block>) {
        let mut car = Self { aim, ..*self };
        let (mut t, mut air) = (0.0, AIR_M);
        while t < AHEAD_S {
            car.slide(speed, STEP_S);
            t += STEP_S;
            let gone = speed * t;
            for b in blocks {
                let long = b.half[0] + own[0];
                if (b.at[0] + b.going[0] * t - gone).abs() > long + BUMPER_M {
                    continue;
                }
                let door =
                    |at: f32, t: f32| (b.at[1] + b.going[1] * t - at).abs() - b.half[1] - own[1];
                // Already this close beside them: only not any closer.
                let least = if b.at[0].abs() < long - 0.3 {
                    DOOR_M.min(door(self.at, 0.0) - 0.01)
                } else {
                    DOOR_M
                };
                let left = door(car.at, t) - least;
                if left < 0.0 {
                    return (t, Some(b));
                }
                air = air.min(left);
            }
        }
        (AHEAD_S + AIR * (air / AIR_M - 1.0), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: [f32; 2] = [2.0, 0.83];
    const CAR: [f32; 2] = [2.1, 0.85];

    fn stands(along: f32, across: f32) -> Block {
        Block {
            at: [along, across],
            half: CAR,
            going: [0.0; 2],
        }
    }

    fn on_the_line() -> Across {
        Across {
            at: 0.0,
            side: 0.0,
            aim: 0.0,
        }
    }

    #[test]
    fn an_empty_road_keeps_the_line() {
        let gap = on_the_line().way_through(20.0, OWN, [3.0, 3.0], &[]);
        assert_eq!((gap.aim, gap.closed_by), (0.0, None));
    }

    #[test]
    fn it_goes_between_two_queues() {
        let queues: Vec<Block> = (0..6)
            .flat_map(|k| [-1.4, 3.0].map(|x| stands(35.0 + k as f32 * 6.0, x)))
            .collect();
        let mut car = on_the_line();
        let (mut along, speed, dt) = (0.0, 18.0, 1.0 / 60.0);
        while along < 80.0 {
            let ahead: Vec<Block> = queues
                .iter()
                .map(|b| Block {
                    at: [b.at[0] - along, b.at[1]],
                    ..*b
                })
                .collect();
            let gap = car.way_through(speed, OWN, [3.0, 5.0], &ahead);
            car.aim = gap.aim;
            car.slide(speed, dt);
            along += speed * dt;
            if (40.0..60.0).contains(&along) {
                assert!((0.3..1.3).contains(&car.at), "{}", car.at);
            }
            for b in &ahead {
                let touches = b.at[0].abs() < b.half[0] + OWN[0]
                    && (b.at[1] - car.at).abs() < b.half[1] + OWN[1];
                assert!(!touches, "at {along:.1} m, {:.2} across", car.at);
            }
        }
    }

    #[test]
    fn it_waits_for_who_crosses() {
        let crosses = Block {
            at: [38.0, -7.0],
            half: [0.85, 2.1],
            going: [0.0, 3.5],
        };
        let gap = on_the_line().way_through(20.0, OWN, [1.0, 1.0], &[crosses]);
        assert!(gap.closed_by.is_some());
    }

    #[test]
    fn a_closed_road_says_who_closes_it() {
        let wall = [-3.0, -1.0, 1.0, 3.0].map(|x| stands(30.0, x));
        let gap = on_the_line().way_through(20.0, OWN, [3.0, 3.0], &wall);
        let (room, speed) = gap.closed_by.unwrap_or_default();
        assert!((room - 25.9).abs() < 0.1 && speed == 0.0, "{gap:?}");
    }
}
