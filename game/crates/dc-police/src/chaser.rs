//! Who drives a police car. Out of sight of the player it follows the way it is
//! given; within sight it drives straight at the place its role asks for. Either
//! way it feels ahead for what is in the way, picks the freest direction close to
//! the one it wants, and backs out when it gets stuck.

use dc_vehicle::frame::Vec3;
use dc_vehicle::{Aim, Controls, Driver, DriverView, Route, SpeedPlan, VehicleSpec};

use crate::pursuit::MOST_LEVEL;

pub const FEELERS: usize = 9;
/// Where each feeler points, rad from the nose, positive to the left.
pub const FEELER_RAD: [f32; FEELERS] = [1.0, 0.62, 0.34, 0.15, 0.0, -0.15, -0.34, -0.62, -1.0];

/// Grip and brakes a chase counts on at pace 1, m/s².
const LATERAL_MPS2: f32 = 8.2;
const BRAKE_MPS2: f32 = 6.5;
const TOP_MPS: f32 = 52.0;
/// Pace at level 1 and what each level adds.
const PACE: f32 = 1.0;
const PACE_PER_LEVEL: f32 = 0.06;
/// How much faster than the player it closes in from afar, m/s.
const HASTE_MPS: f32 = 7.0;
const HASTE_PER_LEVEL_MPS: f32 = 2.0;
/// From this level on they no longer mind the paint: how much harder they press,
/// 0 at the first level and at most this.
const HARDEST: f32 = 2.0;
/// In front of the player and close enough, the one ahead slows down by this
/// much, m/s, to stop them on its bumper: up to here ahead and aside, m.
const BRAKE_CHECK_MPS: f32 = 5.0;
const IN_FRONT_M: (f32, f32) = (12.0, 1.8);
/// The push that spins the player round: nose beside their rear wheel, this near
/// the place it starts from, m, pointing the same way, as a cosine, for a moment,
/// s, at these speeds, m/s.
const LINED_UP_M: (f32, f32) = (1.1, 0.6);
const LINED_UP: f32 = 0.965;
const LINED_UP_S: f32 = 0.12;
const SPIN_AT_MPS: (f32, f32) = (7.0, 38.0);
/// Then it turns into them for this long, s, this much faster than they go, m/s,
/// to come out this far on the other side, m.
const PUSH_S: f32 = 1.3;
const PUSH_MPS: f32 = 5.0;
const PUSH_ACROSS_M: f32 = 4.0;
/// Until it tries again: at the first level, and less per level, s.
const AGAIN_S: f32 = 11.0;
const AGAIN_PER_LEVEL_S: f32 = 1.8;

const LOOK_M: f32 = 5.0;
const LOOK_PER_MPS: f32 = 0.4;
const LOOK_MOST_M: f32 = 24.0;
/// Room ahead a driver is happy with: at rest, per m/s and at most, m.
const ROOM_M: f32 = 5.0;
const ROOM_PER_MPS: f32 = 0.9;
const ROOM_MOST_M: f32 = 40.0;
/// Traffic that drives on counts as further away by this much of its way, s.
const YIELD_S: f32 = 1.2;
/// Leaving the wanted direction, and changing one's mind, cost this per rad.
const DETOUR_COST: f32 = 0.55;
const DITHER_COST: f32 = 0.2;
/// Bumper to whatever it stops in front of, m.
const NOSE_M: f32 = 2.6;
/// Turning round takes a walking pace, m/s; it starts beyond this angle, rad.
const TURN_ROUND_MPS: f32 = 5.5;
const BEHIND_RAD: f32 = 1.9;
/// Fast enough, it is done with the handbrake, m/s, until the nose is this close
/// to where it should point, rad, or the car is too slow to slide.
const SPIN_MPS: (f32, f32) = (5.5, 15.0);
const SPIN_ENDS_RAD: f32 = 0.9;
const SPIN_ENDS_MPS: f32 = 2.5;
/// Somebody who comes the other way is let through: it turns round this long
/// before they meet, s, to be going their way when they pass.
const MEET_S: f32 = 1.0;
/// This much further than its place it is ahead of the player, m.
const PAST_M: f32 = 5.0;

const STUCK_MPS: f32 = 0.7;
const STUCK_S: f32 = 1.1;
/// Backing out takes this long, then the car goes for the side it freed for a
/// while. Each failed try in a row makes both longer, s.
const BACK_S: f32 = 1.6;
const BACK_MORE_S: f32 = 0.6;
const VEER_S: f32 = 1.4;
const VEER_MORE_S: f32 = 0.8;
const VEER_RAD: f32 = 1.0;
const MOST_TRIES: f32 = 5.0;
/// Driving on for this long makes up for one failed try, s.
const FORGIVE_S: f32 = 4.0;
/// Speed planned this far ahead, s, so that braking starts in time.
const LEAD_S: f32 = 0.35;
const THROTTLE_GAIN: f32 = 0.45;
const BRAKE_GAIN: f32 = 0.4;
/// The player counts as standing below this, m/s.
const SLOW_MPS: f32 = 1.5;
/// Below this it is walked up to, m/s, to stop this far from it, m.
const WALKING_MPS: f32 = 3.0;
const BESIDE_M: f32 = 5.6;
/// The last metres of a way are driven at the speed of who is at its end.
const TAIL_END_M: f32 = 50.0;
/// This close to its end the way is over, m.
const OVER_M: f32 = 3.0;

/// Where a car belongs around the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    #[default]
    Behind,
    Beside,
    Ahead,
    /// On their left, when there are enough of them.
    OtherSide,
    /// By a rear wheel, on either side, to push it out.
    Spin,
    /// Further back, waiting for a turn.
    Reserve,
}

impl Role {
    /// Metres ahead of the player and to their right.
    pub(crate) fn place(self) -> (f32, f32) {
        match self {
            Self::Behind => (-8.0, 0.0),
            Self::Beside => (0.6, 2.7),
            Self::Ahead => (8.0, 0.0),
            Self::OtherSide => (-0.8, -2.9),
            Self::Spin => (-2.7, 1.95),
            Self::Reserve => (-17.0, 1.2),
        }
    }
}

/// The car being chased.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quarry {
    pub at: Vec3,
    pub velocity: Vec3,
}

#[derive(Debug, Clone)]
pub struct Chaser {
    aim: Aim,
    level: u8,
    role: Role,
    /// Weather, 1 for a dry road.
    grip: f32,
    way: Option<Route>,
    along: Option<f32>,
    /// Speed to arrive with at the end of the way, m/s, and never more than.
    arrive_mps: f32,
    top_mps: f32,
    quarry: Option<Quarry>,
    /// Free distance along each of `FEELER_RAD`, m, and how fast what is there
    /// goes the same way, m/s.
    feelers: [f32; FEELERS],
    leaving_mps: [f32; FEELERS],
    /// Direction of the last detour, rad.
    lean: f32,
    /// Side it turns round to, 1 to the left, and whether on the handbrake.
    turn: f32,
    spinning: bool,
    stuck_s: f32,
    back_s: f32,
    back_steer: f32,
    /// Side it goes for after backing out, 1 to the left, and for how long.
    veer: f32,
    veer_s: f32,
    /// Failed tries in a row, fading.
    tries: f32,
    /// Beside the rear wheel for how long, s; pushing it out, s, from the right
    /// (1) or the left; and until the next push, s.
    lined_up_s: f32,
    push_s: f32,
    push_from: f32,
    again_s: f32,
    pushes: u32,
}

impl Chaser {
    pub fn new(spec: &VehicleSpec) -> Self {
        Self {
            aim: Aim::new(spec),
            level: 1,
            role: Role::default(),
            grip: 1.0,
            way: None,
            along: None,
            arrive_mps: 0.0,
            top_mps: TOP_MPS,
            quarry: None,
            feelers: [f32::INFINITY; FEELERS],
            leaving_mps: [0.0; FEELERS],
            lean: 0.0,
            turn: 0.0,
            spinning: false,
            stuck_s: 0.0,
            back_s: 0.0,
            back_steer: 0.0,
            veer: 0.0,
            veer_s: 0.0,
            tries: 0.0,
            lined_up_s: 0.0,
            push_s: 0.0,
            push_from: 1.0,
            again_s: 0.0,
            pushes: 0,
        }
    }

    /// How much is at stake, and what the weather leaves of the grip.
    pub fn brace(&mut self, level: u8, grip: f32) {
        self.level = level.clamp(1, MOST_LEVEL);
        self.top_mps = TOP_MPS;
        self.grip = grip.clamp(0.2, 1.2);
    }

    /// Never faster than this until braced again: nobody is in a hurry.
    pub fn hurry_up_to(&mut self, top_mps: f32) {
        self.top_mps = top_mps;
    }

    pub fn take_role(&mut self, role: Role) {
        self.role = role;
    }

    pub fn role(&self) -> Role {
        self.role
    }

    /// Times it tried to spin the player round.
    pub fn pushes(&self) -> u32 {
        self.pushes
    }

    /// Drives along `points`, to get there at `arrive_mps`.
    pub fn go_along(&mut self, points: &[Vec3], arrive_mps: f32) {
        self.quarry = None;
        self.arrive_mps = arrive_mps.max(0.0);
        self.along = None;
        let pace = self.pace();
        let plan = SpeedPlan {
            lateral_mps2: LATERAL_MPS2 * pace,
            brake_mps2: BRAKE_MPS2 * pace,
            max_mps: TOP_MPS,
        };
        self.way = Route::new(points, false, plan).ok();
    }

    /// Drives straight at the player, who is in plain sight.
    pub fn go_for(&mut self, quarry: Quarry) {
        self.quarry = Some(quarry);
        self.way = None;
    }

    /// Stops where it is.
    pub fn stand_down(&mut self) {
        (self.quarry, self.way) = (None, None);
        (self.lined_up_s, self.push_s) = (0.0, 0.0);
    }

    pub fn is_after_the_player(&self) -> bool {
        self.quarry.is_some()
    }

    /// Whether the way it was given is over.
    pub fn arrived(&self) -> bool {
        match (&self.way, self.along) {
            (Some(way), Some(along)) => way.length() - along < 12.0,
            (Some(_), None) => false,
            (None, _) => self.quarry.is_none(),
        }
    }

    /// Free distance along each of `FEELER_RAD`, m; infinite where nothing is.
    /// What is there may be driving on, `leaving_mps`.
    pub fn feel(&mut self, free_m: [f32; FEELERS], leaving_mps: [f32; FEELERS]) {
        self.feelers = free_m;
        self.leaving_mps = leaving_mps.map(|mps| mps.max(0.0));
    }

    pub fn is_backing_out(&self) -> bool {
        self.back_s > 0.0
    }

    fn pace(&self) -> f32 {
        (PACE + PACE_PER_LEVEL * f32::from(self.level - 1)) * self.grip
    }

    /// Where to drive to along the way and how fast.
    fn along_way(&mut self, view: &DriverView, speed: f32) -> Option<(Vec3, f32)> {
        let way = self.way.as_ref()?;
        let along = way.closest_distance(view.position, self.along);
        self.along = Some(along);
        if way.length() - along < OVER_M && self.arrive_mps < SLOW_MPS {
            // Nowhere left to go: stops, instead of circling the last point.
            return None;
        }
        let look = (LOOK_M + LOOK_PER_MPS * speed).min(LOOK_MOST_M);
        let planned = way.speed_at(along + speed * LEAD_S);
        // The plan stops at the end; whoever is there may not.
        let wanted = if way.length() - along < TAIL_END_M {
            planned.hypot(self.arrive_mps)
        } else {
            planned
        };
        Some((way.point_at(along + look), wanted))
    }

    /// The place this car's role asks for, and the speed to get there.
    fn close_in(&self, view: &DriverView, quarry: &Quarry) -> (Vec3, f32) {
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        let velocity = flat(quarry.velocity);
        let pace = velocity.length();
        let gap = flat(quarry.at - view.position);
        let away = gap.length();
        if pace < WALKING_MPS {
            // Whoever stands still can be reached from any side.
            let wanted = ((away - BESIDE_M) * 0.6).clamp(0.0, HASTE_MPS + 2.0);
            return (quarry.at, wanted + pace);
        }
        let way = velocity * (1.0 / pace);
        let right = Vec3::new(-way.z, 0.0, way.x);
        let eager = f32::from(self.level - 1);
        let hard = eager.min(HARDEST);
        // Places are measured from the player: along their way and to its right.
        let place = self.role.place();
        let (ahead, aside) = match self.role {
            Role::Behind => (place.0 + 2.2 * hard, place.1),
            Role::Beside => (place.0, place.1 - 0.5 * hard),
            Role::Ahead => (place.0 - hard, place.1),
            Role::OtherSide => (place.0, place.1 + 0.5 * hard),
            // Between two tries it follows like anybody else.
            Role::Spin if self.again_s > 0.6 => (place.0 - 4.0, place.1),
            Role::Spin => place,
            Role::Reserve => (place.0 + 2.2 * hard, place.1),
        };
        let (along, off) = (-gap.dot(way), -gap.dot(right));
        let facing = way.dot(view.forward);
        let going = view.velocity.length();
        let past = along > ahead.max(0.0) + PAST_M;
        if past && facing < -0.3 {
            // Coming the other way: up to them, and then round in time to be
            // going their way when they pass.
            let soon = (going + pace) * MEET_S + 4.0;
            if away > soon {
                let wanted = SPIN_MPS.1 - 3.0 + (away - soon) * 0.25;
                return (quarry.at, wanted.min(TOP_MPS));
            }
        }
        let side = if off >= 0.0 { 1.0 } else { -1.0 };
        // Falling back from beside them it keeps to its own side.
        let aside = match self.role {
            // The rear wheel on the side it is on.
            Role::Spin => side * aside,
            // Pressing from both sides, each keeps to its own.
            Role::Beside | Role::OtherSide if hard > 0.0 && side * aside > 0.0 => aside,
            _ if along.abs() < PAST_M && ahead.abs() > PAST_M => side * aside.abs().max(2.7),
            _ => aside,
        };
        let lead = (away / 25.0).clamp(0.0, 0.9);
        let mut to = ahead + pace * lead;
        if facing > -0.3 || past {
            // Never a place it has already passed: it slows down instead.
            to = to.max(along + 7.0 + 0.4 * going);
        }
        let target = quarry.at + way * to + right * aside;
        let short = ahead - along;
        let haste = HASTE_MPS + HASTE_PER_LEVEL_MPS * eager;
        let in_front = self.role == Role::Ahead
            && hard >= HARDEST
            && (0.0..IN_FRONT_M.0).contains(&along)
            && off.abs() < IN_FRONT_M.1;
        let wanted = if in_front {
            // Theirs is the bumper the player has to push.
            (pace - BRAKE_CHECK_MPS).max(0.0)
        } else if past {
            // Lets them come, without standing in the way.
            (pace + short * 0.25).max(SPIN_MPS.0)
        } else if away > 25.0 {
            pace + haste + away * 0.08
        } else {
            pace + (short * 0.6).clamp(-8.0, haste)
        };
        (target, wanted.clamp(0.0, TOP_MPS))
    }

    /// Pushes the player's rear wheel out when the moment is right. The way to
    /// drive for that, else nothing.
    fn push(&mut self, view: &DriverView, quarry: &Quarry, dt_s: f32) -> Option<(Vec3, f32)> {
        self.again_s = (self.again_s - dt_s).max(0.0);
        let velocity = Vec3::new(quarry.velocity.x, 0.0, quarry.velocity.z);
        let pace = velocity.length();
        if self.role != Role::Spin || !(SPIN_AT_MPS.0..SPIN_AT_MPS.1).contains(&pace) {
            (self.lined_up_s, self.push_s) = (0.0, 0.0);
            return None;
        }
        let way = velocity * (1.0 / pace);
        let right = Vec3::new(-way.z, 0.0, way.x);
        let gap = view.position - quarry.at;
        let (along, off) = (gap.dot(way), gap.dot(right));
        if self.push_s <= 0.0 {
            let (ahead, aside) = Role::Spin.place();
            let there = (along - ahead).abs() < LINED_UP_M.0
                && (off.abs() - aside).abs() < LINED_UP_M.1
                && way.dot(view.forward) > LINED_UP;
            self.lined_up_s = if there { self.lined_up_s + dt_s } else { 0.0 };
            if self.lined_up_s < LINED_UP_S || self.again_s > 0.0 {
                return None;
            }
            self.push_s = PUSH_S;
            self.push_from = if off >= 0.0 { 1.0 } else { -1.0 };
            self.again_s = AGAIN_S - AGAIN_PER_LEVEL_S * f32::from(self.level);
            self.pushes += 1;
        }
        self.push_s -= dt_s;
        // Across their tail and out on the other side.
        let on = along + 5.0 + 0.45 * view.velocity.length();
        let across = right * (-self.push_from * PUSH_ACROSS_M);
        Some((quarry.at + way * on + across, pace + PUSH_MPS))
    }

    /// Free room at an angle, as a share of what a driver wants, with what is
    /// beside it counting half.
    fn openness(&self, index: usize, need: f32) -> f32 {
        // Somebody driving on makes room as one gets there.
        let room = |i: usize| self.feelers[i] + self.leaving_mps[i] * YIELD_S;
        let open = |i: usize| (room(i) / need).clamp(0.0, 1.0);
        let own = open(index);
        let beside = open(index.saturating_sub(1)).min(open((index + 1).min(FEELERS - 1)));
        own.min(0.5 * (own + beside))
    }

    /// The direction to take instead of `wanted`, rad, the room there, m, and how
    /// fast what is at its end drives on, m/s.
    fn detour(&mut self, wanted: f32, speed: f32, target_m: f32) -> (f32, f32, f32) {
        let closest = |angle: f32| {
            (0..FEELERS)
                .min_by(|a, b| {
                    let off = |i: usize| (FEELER_RAD[i] - angle).abs();
                    off(*a).total_cmp(&off(*b))
                })
                .unwrap_or(FEELERS / 2)
        };
        let need = (ROOM_M + ROOM_PER_MPS * speed)
            .min(ROOM_MOST_M)
            .min(target_m.max(ROOM_M));
        let straight = closest(wanted);
        if wanted.abs() > FEELER_RAD[0] + 0.2 || self.openness(straight, need) > 0.97 {
            self.lean = wanted;
            return (wanted, self.feelers[straight], self.leaving_mps[straight]);
        }
        let score = |i: usize| {
            self.openness(i, need)
                - DETOUR_COST * (FEELER_RAD[i] - wanted).abs()
                - DITHER_COST * (FEELER_RAD[i] - self.lean).abs()
        };
        let best = (0..FEELERS)
            .max_by(|a, b| score(*a).total_cmp(&score(*b)))
            .unwrap_or(straight);
        self.lean = FEELER_RAD[best];
        (self.lean, self.feelers[best], self.leaving_mps[best])
    }

    /// Stuck: backs out, to try again on the side of `bearing`, or on the other
    /// one if that already failed.
    fn give_up(&mut self, bearing: f32) {
        self.stuck_s = 0.0;
        let side = if bearing >= 0.0 { 1.0 } else { -1.0 };
        self.veer = if self.tries > 0.5 { -self.veer } else { side };
        self.back_s = BACK_S + BACK_MORE_S * self.tries;
        self.veer_s = VEER_S + VEER_MORE_S * self.tries;
        self.tries = (self.tries + 1.0).min(MOST_TRIES);
        // Backwards the nose swings the other way.
        self.back_steer = -self.veer;
    }

    /// Which way to turn round when the target is at `angle`, behind: the short
    /// way, or the one with more room when both are as long. It sticks to it.
    fn turning_side(&mut self, angle: f32) -> f32 {
        if self.turn == 0.0 {
            let room = |side: &[f32]| side.iter().fold(0.0, |sum, free| sum + free.min(12.0));
            let left = room(&self.feelers[..FEELERS / 2]);
            let right = room(&self.feelers[FEELERS / 2 + 1..]);
            let short = angle.abs() < 2.5 || (left - right).abs() < 2.0;
            let to_left = if short { angle >= 0.0 } else { left > right };
            self.turn = if to_left { 1.0 } else { -1.0 };
        }
        self.turn
    }

    fn back_out(&mut self, dt_s: f32) -> Controls {
        self.back_s -= dt_s;
        Controls {
            brake: 0.85,
            steer: self.back_steer,
            ..Controls::default()
        }
    }
}

fn hold() -> Controls {
    Controls {
        handbrake: 1.0,
        ..Controls::default()
    }
}

impl Driver for Chaser {
    fn controls(&mut self, view: &DriverView, dt_s: f32) -> Controls {
        if !view.is_finite() {
            return hold();
        }
        if self.back_s > 0.0 {
            return self.back_out(dt_s);
        }
        let speed = view.forward_speed();
        let going = speed.max(0.0);
        let push = self.quarry.and_then(|q| self.push(view, &q, dt_s));
        let pushing = push.is_some();
        let plan = match self.quarry {
            Some(_) if pushing => push,
            Some(quarry) => {
                let gap = quarry.at - view.position;
                let standing = quarry.velocity.length() < SLOW_MPS;
                if standing && gap.x.hypot(gap.z) < 7.5 && going < 2.0 {
                    self.stuck_s = 0.0;
                    return hold();
                }
                Some(self.close_in(view, &quarry))
            }
            None => self.along_way(view, going),
        };
        let Some((target, mut wanted)) = plan else {
            return if speed.abs() > 1.0 {
                Controls {
                    brake: 0.7,
                    ..Controls::default()
                }
            } else {
                hold()
            };
        };
        let to_target = target - view.position;
        let (side, ahead) = (to_target.dot(view.right), to_target.dot(view.forward));
        let away = side.hypot(ahead);
        let mut bearing = (-side).atan2(ahead);
        if self.veer_s > 0.0 {
            self.veer_s -= dt_s;
            bearing = self.veer * VEER_RAD;
        }
        if bearing.abs() > BEHIND_RAD && (SPIN_MPS.0..SPIN_MPS.1 + 1.0).contains(&going) {
            self.spinning = true;
        }
        if self.spinning {
            self.spinning = bearing.abs() > SPIN_ENDS_RAD && view.velocity.length() > SPIN_ENDS_MPS;
            return Controls {
                handbrake: 1.0,
                steer: self.turning_side(bearing),
                ..Controls::default()
            };
        }
        let (angle, room, leaving) = self.detour(bearing, going, away);

        let look = (LOOK_M + LOOK_PER_MPS * going)
            .min(LOOK_MOST_M)
            .min(away.max(3.0));
        let (sin, cos) = angle.sin_cos();
        let point = view.position + view.forward * (cos * look) - view.right * (sin * look);
        // The arc through that point is only so wide.
        let bend = look / (2.0 * sin.abs().max(1e-3));
        if !pushing {
            wanted = wanted.min((LATERAL_MPS2 * self.pace() * bend).sqrt().max(4.0));
        }
        wanted = wanted.min(self.top_mps);
        let clear = (room - NOSE_M).max(0.0);
        // What stands beyond the place it goes to is not in the way.
        if self.quarry.is_some() || room < away + 2.0 {
            let stop = (2.0 * BRAKE_MPS2 * self.grip * clear).sqrt() + 1.0;
            wanted = wanted.min(leaving + stop);
        }
        let mut steer = self.aim.towards(view, point, going);
        if angle.abs() > BEHIND_RAD {
            // Down to a speed at which the handbrake does it, or a slow turn.
            let top = if going > SPIN_MPS.0 {
                SPIN_MPS.1
            } else {
                TURN_ROUND_MPS
            };
            wanted = wanted.min(top);
            steer = self.turning_side(angle);
        } else {
            self.turn = 0.0;
        }

        self.stuck_s = if wanted > 0.9 && speed.abs() < STUCK_MPS && away > 4.0 {
            self.stuck_s + dt_s
        } else {
            0.0
        };
        if self.stuck_s > STUCK_S {
            self.give_up(bearing);
            return self.back_out(dt_s);
        }
        if speed > 2.0 {
            self.tries = (self.tries - dt_s / FORGIVE_S).max(0.0);
        }
        Controls {
            throttle: ((wanted - speed) * THROTTLE_GAIN).clamp(0.0, 1.0),
            brake: ((speed - wanted - 0.5) * BRAKE_GAIN).clamp(0.0, 1.0),
            steer,
            ..Controls::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dc_vehicle::frame::{FORWARD, RIGHT};

    const HATCH: &str = include_str!("../../../data/cars/hatch.toml");
    const DT: f32 = 1.0 / 60.0;

    /// A bicycle on flat ground, with posts to run into: enough to judge where
    /// the chaser wants to go.
    struct Toy {
        at: Vec3,
        yaw: f32,
        speed: f32,
        posts: Vec<Vec3>,
        still_s: f32,
    }

    impl Toy {
        fn new(at: Vec3, yaw: f32) -> Self {
            Self {
                at,
                yaw,
                speed: 0.0,
                posts: Vec::new(),
                still_s: 0.0,
            }
        }

        fn view(&self) -> DriverView {
            let forward = FORWARD.rotated_y(self.yaw);
            DriverView {
                position: self.at,
                forward,
                right: RIGHT.rotated_y(self.yaw),
                velocity: forward * self.speed,
            }
        }

        fn feelers(&self) -> [f32; FEELERS] {
            FEELER_RAD.map(|angle| {
                let way = FORWARD.rotated_y(self.yaw + angle);
                let mut free = f32::INFINITY;
                for post in &self.posts {
                    let gap = *post - self.at;
                    let along = gap.dot(way);
                    let aside = (gap - way * along).length();
                    if along > 0.0 && aside < 1.3 {
                        free = free.min(along - 0.5);
                    }
                }
                free
            })
        }

        fn step(&mut self, chaser: &mut Chaser) {
            chaser.feel(self.feelers(), [0.0; FEELERS]);
            let c = chaser.controls(&self.view(), DT);
            self.still_s = if self.speed.abs() < 0.1 {
                self.still_s + DT
            } else {
                0.0
            };
            let braking = 8.0 * c.brake + 6.0 * c.handbrake;
            if self.speed > 0.0 || c.throttle > 0.0 {
                self.speed = (self.speed + 5.0 * c.throttle * DT).max(0.0);
                self.speed = (self.speed - braking * DT).max(0.0);
            } else if c.brake > 0.0 && self.still_s > 0.25 || self.speed < 0.0 {
                self.speed = (self.speed - 3.0 * c.brake * DT).max(-4.0);
            }
            // The angles of hatch.toml, and the grip of a dry road.
            let angle = c.steer * (0.61 - 0.4 * (self.speed / 44.0).clamp(0.0, 1.0));
            let most = 9.0 / self.speed.abs().max(1.0);
            let turn = (self.speed * angle.tan() / 2.47).clamp(-most, most);
            self.yaw += turn * DT;
            let step = FORWARD.rotated_y(self.yaw) * (self.speed * DT);
            let next = self.at + step;
            let blocked = self.posts.iter().any(|p| {
                let gap = *p - next;
                gap.length() < 1.9 && gap.dot(step) > 0.0
            });
            if blocked {
                self.speed = 0.0;
            } else {
                self.at = next;
            }
        }
    }

    fn chaser() -> Chaser {
        let spec = VehicleSpec::from_toml(HATCH).unwrap_or_else(|e| panic!("hatch: {e}"));
        Chaser::new(&spec)
    }

    fn driving_away(at: Vec3, mps: f32) -> Quarry {
        Quarry {
            at,
            velocity: FORWARD * mps,
        }
    }

    #[test]
    fn it_catches_up_and_stays_behind_without_ramming() {
        let (mut toy, mut chaser) = (Toy::new(Vec3::ZERO, 0.0), chaser());
        let mut closest = f32::INFINITY;
        for tick in 0..60 * 40 {
            let at = FORWARD * (60.0 + 15.0 * tick as f32 * DT);
            chaser.go_for(driving_away(at, 15.0));
            toy.step(&mut chaser);
            closest = closest.min((at - toy.at).length());
        }
        let gap = (FORWARD * (60.0 + 15.0 * 40.0) - toy.at).length();
        assert!((5.5..11.0).contains(&gap), "{gap}");
        assert!(closest > 5.0, "{closest}");
    }

    #[test]
    fn at_the_top_level_it_pushes() {
        let (mut toy, mut chaser) = (Toy::new(Vec3::ZERO, 0.0), chaser());
        chaser.brace(3, 1.0);
        let mut closest = f32::INFINITY;
        for tick in 0..60 * 30 {
            let at = FORWARD * (40.0 + 15.0 * tick as f32 * DT);
            chaser.go_for(driving_away(at, 15.0));
            toy.step(&mut chaser);
            closest = closest.min((at - toy.at).length());
        }
        // Bumper to bumper is 4.1 m between the middles.
        assert!(closest < 4.3, "{closest}");
    }

    #[test]
    fn it_lines_up_by_the_rear_wheel_and_goes_across() {
        let (mut toy, mut chaser) = (Toy::new(RIGHT * 2.5, 0.0), chaser());
        chaser.brace(3, 1.0);
        chaser.take_role(Role::Spin);
        let (mut crossed, mut touching) = (false, 0);
        for tick in 0..60 * 30 {
            let at = FORWARD * (40.0 + 18.0 * tick as f32 * DT);
            chaser.go_for(driving_away(at, 18.0));
            let before = chaser.pushes();
            toy.step(&mut chaser);
            let gap = toy.at - at;
            let (along, off) = (gap.dot(FORWARD), gap.dot(RIGHT));
            if chaser.pushes() > before {
                // The nose is past their rear bumper, but not past the wheel.
                assert!((-3.9..-1.5).contains(&along), "{along}");
                assert!((1.3..2.6).contains(&off.abs()), "{off}");
            }
            // The toy has no body: it drives through the corner it would hit.
            crossed |= off < 0.0 && chaser.pushes() > 0;
            touching += usize::from(off.abs() < 1.6 && along.abs() < 3.9);
        }
        assert!(crossed && touching > 10, "{crossed} {touching}");
        assert!((2..6).contains(&chaser.pushes()), "{}", chaser.pushes());
    }

    #[test]
    fn the_one_in_front_brakes_and_only_when_it_is_serious() {
        let gap_after = |level: u8| {
            let (mut toy, mut chaser) = (Toy::new(FORWARD * 9.0, 0.0), chaser());
            chaser.brace(level, 1.0);
            chaser.take_role(Role::Ahead);
            toy.speed = 15.0;
            let mut at = Vec3::ZERO;
            for _ in 0..60 * 4 {
                chaser.go_for(driving_away(at, 15.0));
                toy.step(&mut chaser);
                at += FORWARD * (15.0 * DT);
            }
            (toy.at - at).dot(FORWARD)
        };
        assert!(gap_after(2) > 5.0, "{}", gap_after(2));
        // Nobody stops the invented player, so it falls behind them.
        assert!(gap_after(4) < 3.0, "{}", gap_after(4));
    }

    #[test]
    fn it_goes_round_a_post_and_turns_round_for_who_is_behind() {
        let (mut toy, mut chaser) = (Toy::new(Vec3::ZERO, 0.0), chaser());
        toy.posts = vec![FORWARD * 35.0, FORWARD * 60.0 + RIGHT * 1.0];
        let standing = driving_away(FORWARD * 100.0, 0.0);
        for _ in 0..60 * 14 {
            chaser.go_for(standing);
            toy.step(&mut chaser);
        }
        let gap = (standing.at - toy.at).length();
        assert!(gap < 9.0 && toy.speed < 0.5, "{gap} {}", toy.speed);

        let behind = driving_away(FORWARD * -40.0, 0.0);
        let mut toy = Toy::new(Vec3::ZERO, 0.0);
        for _ in 0..60 * 16 {
            chaser.go_for(behind);
            toy.step(&mut chaser);
        }
        let gap = (behind.at - toy.at).length();
        assert!(gap < 9.0 && toy.speed < 0.5, "{gap} {}", toy.speed);
    }

    #[test]
    fn against_a_wall_it_backs_out() {
        let (mut toy, mut chaser) = (Toy::new(Vec3::ZERO, 0.0), chaser());
        // Nose against a wall 12 m wide, with the player on the other side.
        toy.posts = (-4..=4)
            .map(|i| FORWARD * 2.4 + RIGHT * (i as f32 * 1.5))
            .collect();
        let mut backed = false;
        for _ in 0..60 * 25 {
            chaser.go_for(driving_away(FORWARD * 45.0, 0.0));
            toy.step(&mut chaser);
            backed |= chaser.is_backing_out();
        }
        let gap = (FORWARD * 45.0 - toy.at).length();
        assert!(backed && gap < 9.0, "{backed} {gap} {:?}", toy.at);
    }

    #[test]
    fn it_follows_a_way_round_the_corner_and_arrives_moving() {
        let (mut toy, mut chaser) = (Toy::new(Vec3::ZERO, 0.0), chaser());
        let corner = FORWARD * 120.0;
        let way = [
            Vec3::ZERO,
            corner - FORWARD * 8.0,
            corner - FORWARD * 2.0 + RIGHT * 2.0,
            corner + RIGHT * 8.0,
            corner + RIGHT * 120.0,
        ];
        chaser.go_along(&way, 14.0);
        let mut widest: f32 = 0.0;
        let mut arrived = None;
        for tick in 0..60 * 30 {
            toy.step(&mut chaser);
            if toy.at.x > 20.0 && arrived.is_none() {
                widest = widest.max((toy.at.z - corner.z).abs());
            }
            if chaser.arrived() && arrived.is_none() {
                arrived = Some((tick as f32 * DT, toy.speed));
            }
        }
        let (seconds, speed) = arrived.unwrap_or((f32::INFINITY, 0.0));
        assert!(seconds < 22.0 && speed > 12.0, "{seconds} s, {speed} m/s");
        assert!(widest < 3.0, "{widest}");
        chaser.stand_down();
        for _ in 0..60 * 5 {
            toy.step(&mut chaser);
        }
        assert!(toy.speed < 0.5);
    }
}
