//! Who drives a car. The player, the autopilot and, later, traffic and the
//! police all hand the same `Controls` to the same `Vehicle`: swapping the
//! driver never changes the car.

use dc_core::frame::{UP, Vec3};
use dc_core::weave::{Across, Block};

use crate::powertrain::Controls;
use crate::route::{Route, RouteError};
use crate::spec::VehicleSpec;

/// What a driver sees of its car, in world coordinates (metres, +Y up).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverView {
    pub position: Vec3,
    /// Unit vector out of the car's nose.
    pub forward: Vec3,
    /// Unit vector out of the car's right side.
    pub right: Vec3,
    pub velocity: Vec3,
}

impl DriverView {
    pub fn forward_speed(&self) -> f32 {
        self.velocity.dot(self.forward)
    }

    pub fn is_finite(&self) -> bool {
        self.position.is_finite()
            && self.forward.is_finite()
            && self.right.is_finite()
            && self.velocity.is_finite()
    }
}

pub trait Driver {
    /// Controls for the next physics step.
    fn controls(&mut self, view: &DriverView, dt_s: f32) -> Controls;
}

/// How the autopilot drives. The defaults keep a road car smooth and inside
/// its lane; a chase driver would shorten the look-ahead and raise the gains.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutopilotTuning {
    /// Look-ahead at a standstill, m, plus this many metres per m/s.
    pub look_ahead_m: f32,
    pub look_ahead_per_mps: f32,
    pub look_ahead_min_m: f32,
    pub look_ahead_max_m: f32,
    /// The speed target is read this far ahead in time, s, so the car starts
    /// braking before the profile drops rather than after.
    pub speed_lead_s: f32,
    /// Throttle per m/s below the target and brake per m/s above it.
    pub throttle_gain: f32,
    pub brake_gain: f32,
}

impl Default for AutopilotTuning {
    fn default() -> Self {
        Self {
            look_ahead_m: 5.0,
            look_ahead_per_mps: 0.45,
            look_ahead_min_m: 7.0,
            look_ahead_max_m: 28.0,
            speed_lead_s: 0.25,
            throttle_gain: 0.4,
            brake_gain: 0.25,
        }
    }
}

/// Below this speed the autopilot counts as stopped, m/s.
const STOPPED_MPS: f32 = 0.5;
/// Pedal for the last metres before a stop, 0..1.
const LAST_BRAKE: f32 = 0.75;

/// Nitrous is for a clear stretch: with the car nearly straight, faster than
/// this, m/s, and this much slower than the route allows from here to the place
/// it reaches in so many seconds. It takes that long to be worth the gas.
const NITRO_STEER: f32 = 0.2;
const NITRO_FROM_MPS: f32 = 9.0;
const NITRO_SPARE_MPS: f32 = 6.0;
const NITRO_AHEAD_S: f32 = 2.0;

/// Room for another car. Within this much along the way, m, it is beside; a slower
/// one ahead is seen from as many seconds away as it takes to go around it.
const BESIDE_M: f32 = 4.6;
const SEEN_S: f32 = 1.6;
/// Once going around it, it is only given up from this far behind, m.
const GIVES_UP_M: f32 = 18.0;
/// Middles are kept this far apart, m, leaving the line by so much at most, m.
const ROOM_M: f32 = 2.3;
const MOST_DODGE_M: f32 = 2.4;
/// One this far to the left of the line, m, is passed on the right.
const LEFT_TAKEN_M: f32 = 0.5;
/// Closer than this, m, doors would touch. Whoever is not this much ahead, m, then
/// lifts off until slower than the other by so much, m/s, but never stops for it.
const DOORS_M: f32 = 1.85;
const AHEAD_M: f32 = 0.6;
const LIFTS_MPS: f32 = 1.2;
const CREEP_MPS: f32 = 3.0;
/// The same before running into the back of it, with this warning, s.
const WARNING_S: f32 = 0.45;

/// Among other cars the way is chosen this often, s, looking this far, m. Whoever
/// closes it is reached this short of the bumper, m, braking with this, m/s².
const THINK_S: f32 = 1.0 / 30.0;
const CROWD_M: f32 = 110.0;
const SHORT_M: f32 = 2.2;
const CROWD_BRAKE: f32 = 6.0;

/// How fast a gliding car gains speed, m/s²: about what a hatch does in town.
const GLIDE_MPS2: f32 = 2.2;

/// Turns a place to drive to into steering, for one car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    wheelbase_m: f32,
    max_steer_rad: f32,
    high_speed_steer_rad: f32,
    high_speed_mps: f32,
}

impl Aim {
    pub fn new(spec: &VehicleSpec) -> Self {
        let s = &spec.steering;
        Self {
            wheelbase_m: (spec.rear.z_m - spec.front.z_m).abs(),
            max_steer_rad: s.max_angle_deg.to_radians(),
            high_speed_steer_rad: s.high_speed_angle_deg.to_radians(),
            high_speed_mps: s.high_speed_kmh / 3.6,
        }
    }

    /// Steering input, -1..1 (positive turns left), for the arc that leaves the
    /// car along its nose and goes through `target`. The input is scaled by the
    /// angle the car allows at this speed; the closed loop absorbs what the
    /// assists add on top.
    pub fn towards(&self, view: &DriverView, target: Vec3, speed_mps: f32) -> f32 {
        let to_target = target - view.position;
        let side = to_target.dot(view.right);
        let ahead = to_target.dot(view.forward);
        let distance_sq = (side * side + ahead * ahead).max(1.0);
        let wheel_angle = -(self.wheelbase_m * 2.0 * side / distance_sq).atan();
        let blend = (speed_mps / self.high_speed_mps).clamp(0.0, 1.0);
        let max_angle =
            self.max_steer_rad + (self.high_speed_steer_rad - self.max_steer_rad) * blend;
        if max_angle <= 0.0 {
            return 0.0;
        }
        (wheel_angle / max_angle).clamp(-1.0, 1.0)
    }
}

/// Another car on the road: its middle, where it points and goes, in the world, and
/// half its length and width, m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Other {
    pub at: Vec3,
    pub forward: Vec3,
    pub velocity: Vec3,
    pub half_m: [f32; 2],
}

/// What a driver who races among the traffic knows.
#[derive(Debug, Clone)]
struct Crowd {
    others: Vec<Other>,
    /// Room for the middle of the car on the left and on the right of the route from
    /// each of these distances on, m.
    room: Vec<(f32, [f32; 2])>,
    half_m: [f32; 2],
    aim: f32,
    most_mps: f32,
    think_in: f32,
}

/// Follows a `Route` with pure pursuit: it steers for the arc through a point
/// ahead on the route and holds the speed the route plans.
#[derive(Debug, Clone)]
pub struct Autopilot {
    route: Route,
    tuning: AutopilotTuning,
    aim: Aim,
    distance: Option<f32>,
    progress: f32,
    has_nitro: bool,
    /// Place and velocity of the car this driver leaves room for.
    other: Option<(Vec3, Vec3)>,
    /// The side it is going around it, once it started: 1 is the right.
    passing: Option<f32>,
    crowd: Option<Crowd>,
}

impl Autopilot {
    pub fn new(route: Route, spec: &VehicleSpec, tuning: AutopilotTuning) -> Self {
        Self {
            route,
            tuning,
            aim: Aim::new(spec),
            distance: None,
            progress: 0.0,
            has_nitro: spec.nitro.is_some(),
            other: None,
            passing: None,
            crowd: None,
        }
    }

    /// Where another car is now, in the world, and its velocity: this driver leaves
    /// room for it instead of leaning on it.
    pub fn mind(&mut self, other: Option<(Vec3, Vec3)>) {
        self.other = other.filter(|(at, going)| at.is_finite() && going.is_finite());
    }

    /// Races among the traffic from now on, in a car of half sizes `half_m`. `room` has
    /// how far from the route its middle may go, left and right, m, from each distance
    /// along it on.
    pub fn race_among(&mut self, half_m: [f32; 2], room: Vec<(f32, [f32; 2])>) {
        self.crowd = Some(Crowd {
            others: Vec::new(),
            room,
            half_m,
            aim: 0.0,
            most_mps: f32::INFINITY,
            think_in: 0.0,
        });
    }

    /// Whether `race_among` is waiting to hear of the others.
    pub fn is_among(&self) -> bool {
        self.crowd.is_some()
    }

    /// Everybody else on the road, now.
    pub fn see(&mut self, others: Vec<Other>) {
        if let Some(crowd) = &mut self.crowd {
            crowd.others = others;
        }
    }

    /// Where across the route to drive, m, and how fast at most, m/s, to get through
    /// the others.
    fn thread(&mut self, view: &DriverView, distance: f32, speed: f32, dt_s: f32) -> (f32, f32) {
        let Some(crowd) = &mut self.crowd else {
            return (0.0, f32::INFINITY);
        };
        crowd.think_in -= dt_s;
        if crowd.think_in > 0.0 {
            return (crowd.aim, crowd.most_mps);
        }
        crowd.think_in = THINK_S;
        let way = self.route.direction_at(distance);
        let right = way.cross(UP);
        let own = view.position - self.route.point_at(distance);
        let across = Across {
            at: own.dot(right),
            side: view.velocity.dot(right),
            aim: crowd.aim,
        };
        let near = |o: &&Other| (o.at - view.position).length() < CROWD_M;
        let blocks: Vec<Block> = crowd
            .others
            .iter()
            .filter(near)
            .map(|o| {
                let along = self.route.closest_distance(o.at, Some(distance));
                let way = self.route.direction_at(along);
                let right = way.cross(UP);
                let gap = o.at - self.route.point_at(along);
                let [long, wide] = o.half_m;
                let (ahead, aside) = (o.forward.dot(way).abs(), o.forward.dot(right).abs());
                Block {
                    // Before the start and past the end the road goes on straight.
                    at: [along - distance + gap.dot(way), gap.dot(right)],
                    half: [long * ahead + wide * aside, wide * ahead + long * aside],
                    going: [o.velocity.dot(way), o.velocity.dot(right)],
                }
            })
            .collect();
        let known = crowd.room.partition_point(|(from, _)| *from <= distance);
        let room = crowd.room.get(known.max(1) - 1).map_or([0.0; 2], |r| r.1);
        let gap = across.way_through(speed, crowd.half_m, room, &blocks);
        crowd.aim = gap.aim;
        crowd.most_mps = gap.closed_by.map_or(f32::INFINITY, |(room, theirs)| {
            let theirs = theirs.max(0.0);
            (theirs * theirs + 2.0 * CROWD_BRAKE * (room - SHORT_M).max(0.0)).sqrt()
        });
        (crowd.aim, crowd.most_mps)
    }

    /// How far to the right of its line to drive, m, and how fast at most, m/s, for
    /// the sake of the other car.
    fn leave_room(&mut self, view: &DriverView, distance: f32, speed: f32) -> (f32, f32) {
        let free = (0.0, f32::INFINITY);
        let Some((at, going)) = self.other else {
            return free;
        };
        let way = self.route.direction_at(distance);
        let right = way.cross(UP);
        let gap = at - view.position;
        let (ahead, side) = (gap.dot(way), gap.dot(right));
        let (their_speed, closing) = (going.dot(way), (speed - going.dot(way)).max(0.0));
        let sees = BESIDE_M + closing * SEEN_S;
        let far = self.passing.map_or(sees, |_| sees.max(GIVES_UP_M));
        if !(-BESIDE_M..far).contains(&ahead) {
            self.passing = None;
            return free;
        }
        let theirs = (at - self.route.point_at(distance)).dot(right);
        let by = *self.passing.get_or_insert(if ahead < BESIDE_M {
            -1.0f32.copysign(side)
        } else if theirs < -LEFT_TAKEN_M {
            1.0
        } else {
            -1.0
        });
        // The line itself may already leave room.
        let dodge = ((theirs + by * ROOM_M) * by).clamp(0.0, MOST_DODGE_M) * by;
        let near = (-AHEAD_M..BESIDE_M + closing * WARNING_S).contains(&ahead);
        if side.abs() > DOORS_M || !near {
            return (dodge, f32::INFINITY);
        }
        (dodge, (their_speed - LIFTS_MPS).max(CREEP_MPS))
    }

    /// Whether the way ahead is worth the nitrous.
    fn may_burn(&self, distance: f32, speed: f32, steer: f32) -> bool {
        let reach = speed * NITRO_AHEAD_S;
        let clear = |share: f32| {
            let at = distance + reach * share;
            (self.route.is_closed() || at < self.route.length())
                && self.route.speed_at(at) - speed > NITRO_SPARE_MPS
        };
        speed > NITRO_FROM_MPS
            && steer.abs() < NITRO_STEER
            && [0.0, 0.5, 1.0].into_iter().all(clear)
    }

    pub fn route(&self) -> &Route {
        &self.route
    }

    /// Caps the speed over a stretch of the route (see `Route::limit_speed`).
    pub fn limit_speed(
        &mut self,
        start_m: f32,
        end_m: f32,
        max_mps: f32,
    ) -> Result<(), RouteError> {
        self.route.limit_speed(start_m, end_m, max_mps)
    }

    /// Where the car is along the route, m, once it has been seen.
    pub fn distance(&self) -> Option<f32> {
        self.distance
    }

    /// Distance driven along the route since the autopilot took over, m.
    /// Counts past the start on a closed route, so a lap is its length.
    pub fn progress(&self) -> f32 {
        self.progress
    }

    /// True once an open route's end is reached and the car has stopped.
    pub fn arrived(&self, view: &DriverView) -> bool {
        !self.route.is_closed()
            && self
                .distance
                .is_some_and(|d| d >= self.route.length() - 1.0)
            && view.forward_speed().abs() < STOPPED_MPS
    }

    /// Horizontal distance from the car to the route, m.
    pub fn off_route(&self, view: &DriverView) -> f32 {
        let d = self
            .distance
            .unwrap_or_else(|| self.route.closest_distance(view.position, None));
        let gap = view.position - self.route.point_at(d);
        Vec3::new(gap.x, 0.0, gap.z).length()
    }

    /// Moves along the route by itself for `dt_s`, without a car: for one that
    /// is too far away to be simulated. Takes and returns the speed, m/s, and
    /// says where on the route it is by then and which way it faces.
    pub fn glide(&mut self, speed_mps: f32, dt_s: f32) -> (Vec3, Vec3, f32) {
        let from = self.distance.unwrap_or(0.0);
        let wanted = self.route.speed_at(from + speed_mps * dt_s);
        let speed = wanted.min(speed_mps + GLIDE_MPS2 * dt_s);
        let step = speed * dt_s;
        self.distance = Some(if self.route.is_closed() {
            (from + step).rem_euclid(self.route.length())
        } else {
            (from + step).min(self.route.length())
        });
        self.progress += step;
        let at = self.distance.unwrap_or(from);
        (self.route.point_at(at), self.route.direction_at(at), speed)
    }

    fn track(&mut self, view: &DriverView) -> f32 {
        let found = self.route.closest_distance(view.position, self.distance);
        if let Some(last) = self.distance {
            let mut step = found - last;
            if self.route.is_closed() {
                let length = self.route.length();
                step = (step + 0.5 * length).rem_euclid(length) - 0.5 * length;
            }
            self.progress += step;
        }
        self.distance = Some(found);
        found
    }

    /// Steering input for the arc through the look-ahead point.
    fn steer(&self, view: &DriverView, distance: f32, speed: f32, dodge: f32) -> f32 {
        let t = &self.tuning;
        let look = (t.look_ahead_m + t.look_ahead_per_mps * speed)
            .clamp(t.look_ahead_min_m, t.look_ahead_max_m);
        let across = self.route.direction_at(distance + look).cross(UP);
        let target = self.route.point_at(distance + look) + across * dodge;
        self.aim.towards(view, target, speed)
    }
}

impl Driver for Autopilot {
    fn controls(&mut self, view: &DriverView, dt_s: f32) -> Controls {
        if !view.is_finite() {
            return Controls {
                brake: 1.0,
                ..Controls::default()
            };
        }
        let distance = self.track(view);
        let speed = view.forward_speed();
        let (dodge, most) = if self.is_among() {
            self.thread(view, distance, speed.max(0.0), dt_s)
        } else {
            self.leave_room(view, distance, speed)
        };
        let steer = self.steer(view, distance, speed.max(0.0), dodge);
        let wanted = self
            .route
            .speed_at(distance + speed.max(0.0) * self.tuning.speed_lead_s)
            .min(most);
        let t = &self.tuning;
        let at_end = !self.route.is_closed() && distance >= self.route.length() - 1.0;
        let stopping = wanted < STOPPED_MPS || at_end;
        if stopping && speed < STOPPED_MPS {
            // Hold with the handbrake: the foot brake at a standstill asks the
            // automatic gearbox for reverse.
            return Controls {
                handbrake: 1.0,
                steer,
                ..Controls::default()
            };
        }
        Controls {
            throttle: ((wanted - speed) * t.throttle_gain).clamp(0.0, 1.0),
            // The last bit is braked for firmly: downhill and with the gearbox
            // pushing, a brake that fades with speed never quite stops the car.
            brake: ((speed - wanted) * t.brake_gain)
                .clamp(if stopping { LAST_BRAKE } else { 0.0 }, 1.0),
            steer,
            nitro: self.has_nitro && speed < most && self.may_burn(distance, speed, steer),
            ..Controls::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::route::SpeedPlan;
    use dc_core::frame::{FORWARD, RIGHT};

    const HATCH: &str = include_str!("../../../data/cars/hatch.toml");

    fn spec() -> VehicleSpec {
        VehicleSpec::from_toml(HATCH).unwrap_or_else(|e| panic!("hatch spec parses: {e}"))
    }

    fn straight(length: f32) -> Route {
        let points = [Vec3::ZERO, FORWARD * length];
        Route::new(&points, false, SpeedPlan::default()).unwrap_or_else(|e| panic!("route: {e}"))
    }

    fn view_at(position: Vec3, heading_rad: f32, speed: f32) -> DriverView {
        let forward = FORWARD.rotated_y(heading_rad);
        DriverView {
            position,
            forward,
            right: RIGHT.rotated_y(heading_rad),
            velocity: forward * speed,
        }
    }

    #[test]
    fn burns_nitrous_only_on_a_clear_stretch() {
        let mut fed = spec();
        fed.nitro = Some(crate::boost::NitroSpec {
            engine_share: 0.1,
            torque_nm: 40.0,
            seconds: 4.0,
            refill_s: 40.0,
        });
        let burns = |spec: &VehicleSpec, at: f32, heading: f32, speed: f32| {
            Autopilot::new(straight(400.0), spec, AutopilotTuning::default())
                .controls(&view_at(FORWARD * at, heading, speed), 0.01)
                .nitro
        };
        assert!(burns(&fed, 50.0, 0.0, 12.0));
        assert!(!burns(&spec(), 50.0, 0.0, 12.0), "there is no bottle");
        assert!(
            !burns(&fed, 50.0, 0.0, 3.0),
            "it would only spin the wheels"
        );
        assert!(!burns(&fed, 50.0, 0.5, 12.0), "it is turning");
        assert!(!burns(&fed, 385.0, 0.0, 12.0), "the end is too close");
    }

    #[test]
    fn races_between_the_others_and_stops_where_there_is_no_way() {
        let car = |x: f32, z: f32| Other {
            at: Vec3::new(x, 0.0, -z),
            forward: FORWARD,
            velocity: Vec3::ZERO,
            half_m: [2.0, 0.85],
        };
        let mut pilot = Autopilot::new(straight(400.0), &spec(), AutopilotTuning::default());
        pilot.race_among([2.0, 0.83], vec![(0.0, [1.0, 4.0]), (200.0, [1.0, 1.0])]);
        let view = view_at(FORWARD * 50.0, 0.0, 20.0);
        // Somebody ahead: around them, on the side with room.
        pilot.see(vec![car(0.0, 95.0)]);
        let around = pilot.controls(&view, 0.1);
        assert!(around.steer < -0.01 && around.brake == 0.0, "{around:?}");
        // Everything closed.
        pilot.see(vec![
            car(-1.0, 75.0),
            car(1.0, 75.0),
            car(3.2, 75.0),
            car(4.6, 75.0),
        ]);
        let closed = pilot.controls(&view, 0.1);
        assert!(closed.brake > 0.1 && closed.throttle == 0.0, "{closed:?}");
        // Nobody there.
        pilot.see(Vec::new());
        let free = pilot.controls(&view, 0.1);
        assert!(free.brake == 0.0 && free.throttle > 0.0, "{free:?}");
    }

    #[test]
    fn steers_back_towards_the_route() {
        let mut pilot = Autopilot::new(straight(200.0), &spec(), AutopilotTuning::default());
        let right_of_line = pilot.controls(&view_at(RIGHT * 2.0, 0.0, 10.0), 0.01);
        assert!(right_of_line.steer > 0.1, "{right_of_line:?}");
        let mut pilot = Autopilot::new(straight(200.0), &spec(), AutopilotTuning::default());
        let left_of_line = pilot.controls(&view_at(-RIGHT * 2.0, 0.0, 10.0), 0.01);
        assert!(left_of_line.steer < -0.1, "{left_of_line:?}");
        let mut pilot = Autopilot::new(straight(200.0), &spec(), AutopilotTuning::default());
        let on_line = pilot.controls(&view_at(Vec3::ZERO, 0.0, 10.0), 0.01);
        assert!(
            on_line.steer.abs() < 1e-3 && on_line.throttle > 0.0,
            "{on_line:?}"
        );
    }

    #[test]
    fn leaves_room_for_a_car_beside_it() {
        let with = |other: Vec3| {
            let mut pilot = Autopilot::new(straight(200.0), &spec(), AutopilotTuning::default());
            pilot.mind(Some((FORWARD * 50.0 + other, FORWARD * 10.0)));
            pilot.controls(&view_at(FORWARD * 50.0, 0.0, 10.0), 0.01)
        };
        let alone = with(FORWARD * 20.0);
        assert!(
            alone.steer.abs() < 1e-3 && alone.throttle > 0.5,
            "{alone:?}"
        );
        // Doors almost touching: away from it, and off the throttle.
        let right = with(RIGHT * 1.7);
        assert!(right.steer > 0.02 && right.throttle == 0.0, "{right:?}");
        let left = with(-RIGHT * 1.7);
        assert!(left.steer < -0.02 && left.throttle == 0.0, "{left:?}");
        // The one in front keeps going, and so does one with some room.
        assert!(with(RIGHT * 1.7 - FORWARD * 1.5).throttle > 0.5);
        assert!(with(RIGHT * 2.2).throttle > 0.5);
    }

    /// Closed loop on a kinematic bicycle: a faster driver goes around a slower car
    /// on the same line, or a stopped one, without touching it.
    #[test]
    fn goes_around_a_slower_car() {
        for (their_speed, their_side, their_lead) in [
            (10.0, 0.0, 40.0),
            (10.0, -1.0, 40.0),
            (10.0, 0.8, 40.0),
            (0.0, 0.2, 40.0),
            // Already on its tail, no faster than it.
            (12.0, 0.0, 6.0),
        ] {
            let spec = spec();
            let mut pilot = Autopilot::new(straight(900.0), &spec, AutopilotTuning::default());
            assert!(pilot.limit_speed(0.0, 900.0, 18.0).is_ok());
            let (mut position, mut heading, mut speed) = (Vec3::ZERO, 0.0f32, 12.0f32);
            let mut other = FORWARD * their_lead + RIGHT * their_side;
            let wheelbase = (spec.rear.z_m - spec.front.z_m).abs();
            let dt = 1.0 / 120.0;
            for _ in 0..120 * 16 {
                pilot.mind(Some((other, FORWARD * their_speed)));
                let view = view_at(position, heading, speed);
                let c = pilot.controls(&view, dt);
                let blend = (speed / (spec.steering.high_speed_kmh / 3.6)).clamp(0.0, 1.0);
                let max = spec.steering.max_angle_deg
                    + (spec.steering.high_speed_angle_deg - spec.steering.max_angle_deg) * blend;
                speed = (speed + (3.0 * c.throttle - 8.0 * c.brake) * dt).max(0.0);
                heading += speed * (c.steer * max.to_radians()).tan() / wheelbase * dt;
                position += FORWARD.rotated_y(heading) * (speed * dt);
                other += FORWARD * (their_speed * dt);
                let gap = other - position;
                assert!(
                    gap.dot(FORWARD).abs() > 3.9 || gap.dot(RIGHT).abs() > 1.68,
                    "touches one at {their_speed} m/s, {their_side} m aside: {gap:?}"
                );
            }
            let lead = (position - other).dot(FORWARD);
            assert!(
                lead > 20.0,
                "still behind {their_speed}, {their_side}: {lead}"
            );
            let off = pilot.off_route(&view_at(position, heading, speed));
            assert!(
                off < 0.3,
                "{off} m off its line after {their_speed}, {their_side}, {their_lead}: {lead}"
            );
        }
    }

    #[test]
    fn brakes_when_too_fast_and_holds_at_the_end() {
        let mut pilot = Autopilot::new(straight(100.0), &spec(), AutopilotTuning::default());
        let near_end = view_at(FORWARD * 95.0, 0.0, 20.0);
        let fast = pilot.controls(&near_end, 0.01);
        assert!(fast.brake > 0.5 && fast.throttle == 0.0, "{fast:?}");
        let rolling = pilot.controls(&view_at(FORWARD * 99.6, 0.0, 0.7), 0.01);
        assert!(rolling.brake >= 0.4, "rolls on downhill: {rolling:?}");
        let stopped = view_at(FORWARD * 99.8, 0.0, 0.0);
        let hold = pilot.controls(&stopped, 0.01);
        assert_eq!((hold.brake, hold.handbrake, hold.throttle), (0.0, 1.0, 0.0));
        assert!(pilot.arrived(&stopped));
    }

    #[test]
    fn a_gliding_car_keeps_to_the_plan_and_stops_at_the_end() {
        let mut pilot = Autopilot::new(straight(400.0), &spec(), AutopilotTuning::default());
        let (mut speed, mut top, mut at) = (0.0f32, 0.0f32, Vec3::ZERO);
        for _ in 0..120 * 60 {
            let plan = pilot.route().speed_at(pilot.distance().unwrap_or(0.0));
            (at, _, speed) = pilot.glide(speed, 1.0 / 120.0);
            assert!(speed <= plan + 0.2, "{speed} over {plan}");
            top = top.max(speed);
        }
        assert!(top > 15.0, "{top}");
        assert!(
            (at - FORWARD * 400.0).length() < 1.0 && speed < 0.5,
            "{at:?}"
        );
        assert!((pilot.progress() - 400.0).abs() < 1.0);
    }

    #[test]
    fn counts_laps_across_the_start() {
        let points: Vec<Vec3> = (0..48)
            .map(|i| {
                let a = i as f32 / 48.0 * core::f32::consts::TAU;
                Vec3::new(40.0 * a.cos(), 0.0, 40.0 * a.sin())
            })
            .collect();
        let route = Route::new(&points, true, SpeedPlan::default())
            .unwrap_or_else(|e| panic!("route: {e}"));
        let length = route.length();
        let mut pilot = Autopilot::new(route, &spec(), AutopilotTuning::default());
        let mut d = length - 20.0;
        while d < length + 30.0 {
            let p = pilot.route().point_at(d);
            pilot.controls(&view_at(p, 0.0, 10.0), 0.01);
            d += 2.0;
        }
        assert!(
            (pilot.progress() - 48.0).abs() < 1.0,
            "{}",
            pilot.progress()
        );
    }

    /// Closed loop on a kinematic bicycle: the autopilot must hold a 30 m
    /// circle and its own speed plan without drifting off.
    #[test]
    fn holds_a_circle_in_closed_loop() {
        let spec = spec();
        let points: Vec<Vec3> = (0..64)
            .map(|i| {
                let a = i as f32 / 64.0 * core::f32::consts::TAU;
                Vec3::new(30.0 * a.cos(), 0.0, 30.0 * a.sin())
            })
            .collect();
        let route = Route::new(&points, true, SpeedPlan::default())
            .unwrap_or_else(|e| panic!("route: {e}"));
        let start = route.point_at(0.0);
        let heading_dir = route.direction_at(0.0);
        let mut heading = (-heading_dir.x).atan2(-heading_dir.z);
        let mut pilot = Autopilot::new(route, &spec, AutopilotTuning::default());
        let mut position = start;
        let mut speed = 0.0f32;
        let wheelbase = (spec.rear.z_m - spec.front.z_m).abs();
        let dt = 1.0 / 120.0;
        let mut worst = 0.0f32;
        for tick in 0..120 * 40 {
            let view = view_at(position, heading, speed);
            let c = pilot.controls(&view, dt);
            let blend = (speed / (spec.steering.high_speed_kmh / 3.6)).clamp(0.0, 1.0);
            let max = spec.steering.max_angle_deg
                + (spec.steering.high_speed_angle_deg - spec.steering.max_angle_deg) * blend;
            let angle = c.steer * max.to_radians();
            speed = (speed + (3.0 * c.throttle - 8.0 * c.brake) * dt).max(0.0);
            heading += speed * angle.tan() / wheelbase * dt;
            position += FORWARD.rotated_y(heading) * (speed * dt);
            if tick > 120 * 5 {
                worst = worst.max(pilot.off_route(&view));
            }
        }
        let corner = (SpeedPlan::default().lateral_mps2 * 30.0).sqrt();
        assert!(worst < 1.0, "drifted {worst} m off the circle");
        assert!(
            (speed - corner).abs() < 2.0,
            "speed {speed} vs plan {corner}"
        );
        assert!(pilot.progress() > 300.0, "{}", pilot.progress());
    }
}
