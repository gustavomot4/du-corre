//! What `DcTraffic` knows of those who race in the streets. The simulation
//! moves them among the others; each one that is out wears a whole `DcCar`,
//! which goes where the simulation says until it is time to race. Then the
//! car drives itself and the traffic only minds it.

use dc_traffic::{Body, CarView, Course, Doing, KINDS, Racer, kind_of};
use dc_tuning::{Figures, gear_speeds};
use dc_vehicle::Other;
use godot::classes::RigidBody3D;
use godot::prelude::*;

use crate::car::{DcCar, Shown, to_core};
use crate::garage::DcGarage;
use crate::traffic::{CARS_LAYER, DcTraffic, player_body, vector};

/// Further than this from the camera a racer is one more car of the street, in its
/// own paint, m.
const WHOLE_M: f32 = 60.0;
/// A driver who races looks this far around, m.
const SIGHT_M: f32 = 80.0;
/// The size of a `DcCar` for the others, half of it, m.
const CAR_HALF_M: [f32; 2] = [2.0, 0.85];
/// What gets to the road of the power on the sheet.
const GETS_THERE: f32 = 0.84;
const WATTS_PER_CV: f32 = 735.5;

/// The whole car of a racer who is out.
struct Lent {
    who: usize,
    car: Gd<DcCar>,
}

#[derive(Default)]
pub struct StreetRacers {
    /// Of each one, in linear light.
    paints: Vec<[f32; 3]>,
    lent: Vec<Lent>,
    /// Those racing on their own, out of the hands of the simulation.
    pub away: Vec<Gd<RigidBody3D>>,
}

impl StreetRacers {
    pub fn paint(&self, who: usize) -> Option<[f32; 3]> {
        self.paints.get(who).copied()
    }

    /// Moves the whole car of a racer along with it. True when that is what the
    /// player sees; the light one is for the rest.
    pub fn show(&mut self, view: &CarView, at: Transform3D, eye: Vector3) -> bool {
        let Some(racer) = view.racer else {
            return false;
        };
        let lent = self.lent.iter_mut().find(|l| l.who == racer.who);
        let Some(lent) = lent.filter(|l| l.car.is_instance_valid()) else {
            return false;
        };
        let near = at.origin.distance_to(eye) < WHOLE_M;
        if lent.car.is_visible() != near {
            lent.car.set_visible(near);
        }
        let now = Shown {
            speed_mps: view.speed,
            steer_rad: view.steer,
            rolled_m: view.driven_m,
            braking: view.braking,
            rpm: racer.rpm,
            gear: racer.gear,
            shifting: racer.shifting,
            throttle: racer.throttle,
            pops: racer.pops,
        };
        lent.car.bind_mut().show_as(at, now);
        near
    }

    pub fn bodies(&mut self) -> Vec<Body> {
        self.away.retain(Gd::is_instance_valid);
        self.away.iter().map(player_body).collect()
    }
}

#[godot_api(secondary)]
impl DcTraffic {
    /// Who races in these streets, `{garage, model, color, pace}` each, and how many of
    /// them may be out at once. From now on each is known by its place in the list.
    #[func]
    fn set_racers(&mut self, all: Array<VarDictionary>, most: i32) {
        self.racers.paints.clear();
        let mut sheets = Vec::new();
        for one in all.iter_shared() {
            let garage = one
                .get("garage")
                .and_then(|g| g.try_to::<Gd<DcGarage>>().ok());
            let model = one.get("model").map(|m| m.stringify().to_string());
            let color = one.get("color").and_then(|c| c.try_to::<Color>().ok());
            let pace = one.get("pace").and_then(|p| p.try_to::<f64>().ok());
            let sheet = garage
                .zip(model.and_then(|m| kind_of(&m)))
                .and_then(|(garage, kind)| sheet_of(&garage, kind, pace.unwrap_or(1.0) as f32));
            let Some(sheet) = sheet else {
                godot_error!("DcTraffic: a racer without a car: {one}");
                return;
            };
            sheets.push(sheet);
            let paint = color.unwrap_or(Color::WHITE).srgb_to_linear();
            self.racers.paints.push([paint.r, paint.g, paint.b]);
        }
        if let Some(traffic) = self.simulation() {
            traffic.set_racers(sheets, most.max(0) as usize);
        }
    }

    /// Changes how many of them may be out at once. Who is out stays.
    #[func]
    fn set_most_racers(&mut self, most: i32) {
        if let Some(traffic) = self.simulation() {
            traffic.set_most_racers(most.max(0) as usize);
        }
    }

    /// Those driving around: `{id, who, at, speed, called, waits, loose}`, `who` being the
    /// place in the list and `at` where the car stands, front towards -Z.
    #[func]
    fn racers(&self) -> Array<VarDictionary> {
        let cars = self.cars().into_iter();
        cars.filter_map(|(car, at)| Some((car.racer?, car, at)))
            .map(|(racer, car, at)| {
                vdict! {
                    "id" => i64::from(car.id),
                    "who" => racer.who as i64,
                    "at" => at,
                    "speed" => car.speed,
                    "called" => racer.called,
                    "waits" => racer.waits,
                    "loose" => car.doing == Doing::Loose,
                }
            })
            .collect()
    }

    /// The whole car of a racer, which goes along with it from now on.
    #[func]
    fn lend_body(&mut self, who: i64, car: Gd<DcCar>) {
        self.take_body(who);
        let who = who.max(0) as usize;
        self.racers.lent.push(Lent { who, car });
    }

    #[func]
    fn take_body(&mut self, who: i64) {
        let is = |l: &Lent| l.who as i64 == who;
        self.racers.lent.retain(|l| !is(l));
    }

    /// Asks a racer to stop and wait, or lets them go on.
    #[func]
    fn call_racer(&mut self, id: i64, on: bool) -> bool {
        self.simulation()
            .is_some_and(|t| t.call(u32::try_from(id).unwrap_or(0), on))
    }

    /// Keeps this place in the street free for whoever is about to stop there.
    #[func]
    fn save_place(&mut self, at: Vector3) {
        if let Some(traffic) = self.simulation() {
            traffic.save_place(Some([at.x, at.y, at.z]));
        }
    }

    #[func]
    fn free_place(&mut self) {
        if let Some(traffic) = self.simulation() {
            traffic.save_place(None);
        }
    }

    /// What a car is doing and who is around it, in words, for a test that fails.
    #[func]
    fn tell(&self, id: i64) -> GString {
        let id = u32::try_from(id).unwrap_or(0);
        let Some(traffic) = self.streets_open() else {
            return GString::new();
        };
        let Some(car) = traffic.cars().find(|c| c.id == id) else {
            return GString::from("gone");
        };
        let way = car.pose.heading();
        let mut all = Vec::new();
        for other in traffic.cars() {
            let gap = [0, 2].map(|k| other.pose.front[k] - car.pose.front[k]);
            let along = gap[0] * way[0] + gap[1] * way[1];
            let across = gap[1] * way[0] - gap[0] * way[1];
            if (-15.0..60.0).contains(&along) && across.abs() < 8.0 {
                let (still, doing) = (other.still_s, other.doing);
                let does = traffic.explain(other.id);
                let line = format!("{along:.1} {across:.1} {doing:?}, still {still:.0} s: {does}");
                all.push((along, line));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let lines: Vec<String> = all.into_iter().map(|(_, line)| line).collect();
        GString::from(lines.join("\n").as_str())
    }

    /// Whether a racer who stands has the road ahead to race from there in `in_s`.
    #[func]
    fn is_open_ahead(&self, id: i64, in_s: f64) -> bool {
        let id = u32::try_from(id).unwrap_or(0);
        self.streets_open()
            .is_some_and(|t| t.is_open_ahead(id, in_s as f32))
    }

    /// A way to race along from where a racer stands, or would if called now,
    /// `{points, room, length}`, or empty where the street ends too soon: the line on
    /// the ground, how far from it the middle of a car may go to the left (x) and to the
    /// right (y) at each point, and where along it the finish is, m.
    #[func]
    fn race_way(&self, id: i64, length_m: f64) -> VarDictionary {
        let id = u32::try_from(id).unwrap_or(0);
        let course = self
            .streets_open()
            .and_then(|t| t.course(id, length_m as f32));
        let Some(Course {
            points,
            room_m,
            length_m,
        }) = course
        else {
            return VarDictionary::new();
        };
        let points: PackedVector3Array = points.into_iter().map(vector).collect();
        let room: PackedVector2Array = room_m.into_iter().map(Vector2::from_array).collect();
        vdict! { "points" => &points, "room" => &room, "length" => length_m }
    }

    /// The car of a racer leaves the simulation and drives itself, from where it is.
    #[func]
    fn send_away(&mut self, id: i64) -> bool {
        let id = u32::try_from(id).unwrap_or(0);
        let who = self.cars().into_iter().find(|(car, _)| car.id == id);
        let Some(racer) = who.and_then(|(car, _)| car.racer) else {
            return false;
        };
        let Some(lent) = self.racers.lent.iter().position(|l| l.who == racer.who) else {
            return false;
        };
        self.take_out(id);
        let mut car = self.racers.lent.swap_remove(lent).car;
        car.set_visible(true);
        let mask = car.get_collision_mask();
        car.set_collision_mask(mask | CARS_LAYER);
        car.bind_mut().let_drive();
        self.racers.away.push(car.upcast());
        true
    }

    /// A car that raced goes back among the others, if there is room for it in a lane
    /// right there. It is `lend_body` again.
    #[func]
    fn take_back(&mut self, who: i64, car: Gd<DcCar>) -> bool {
        let at = car.get_global_transform();
        let speed = car.get_linear_velocity().dot(-at.basis.col_c()).max(0.0);
        let place = usize::try_from(who).unwrap_or(usize::MAX);
        let Some(traffic) = self.simulation() else {
            return false;
        };
        if traffic.take_in(place, at_axles(&at), speed).is_none() {
            return false;
        }
        self.leave_away(car.clone().upcast());
        self.lend_body(who, car);
        true
    }

    /// Nobody has to mind this car any more.
    #[func]
    fn leave_away(&mut self, car: Gd<RigidBody3D>) {
        self.racers.away.retain(|c| *c != car);
    }

    /// A racer does not come out again for `rest_s`.
    #[func]
    fn rest_racer(&mut self, who: i64, rest_s: f64) {
        if let Some(traffic) = self.simulation() {
            traffic.rest(who.max(0) as usize, rest_s as f32);
        }
    }
}

impl DcTraffic {
    /// Everybody around `at` for a driver who races, but the one who asks.
    pub fn others_near(&self, at: Vector3, asks: InstanceId) -> Vec<Other> {
        let cars = self.cars().into_iter().map(|(car, at)| {
            let k = &KINDS[car.kind];
            let ahead = -at.basis.col_c();
            let middle = at.origin + ahead * ((k.nose_m - k.tail_m + k.axles_m) * 0.5);
            Other {
                at: to_core(middle),
                forward: to_core(ahead),
                velocity: to_core(ahead * car.speed),
                half_m: [(k.nose_m + k.tail_m) * 0.5, k.half_width_m],
            }
        });
        let bodies = self.minded_bodies().filter(|c| c.instance_id() != asks);
        let bodies = bodies.map(|car| Other {
            at: to_core(car.get_global_position()),
            forward: to_core(-car.get_global_transform().basis.col_c()),
            velocity: to_core(car.get_linear_velocity()),
            half_m: CAR_HALF_M,
        });
        let near = |o: &Other| (o.at.x - at.x).hypot(o.at.z - at.z) < SIGHT_M;
        cars.chain(bodies).filter(near).collect()
    }
}

/// From a car's own place to that of its axles, as the simulation has it.
fn at_axles(at: &Transform3D) -> dc_traffic::Pose {
    // Close enough for any of them: the lane sets it straight.
    let half = -at.basis.col_c() * 1.22;
    let low = at.origin;
    dc_traffic::Pose {
        front: [low.x + half.x, low.y + half.y, low.z + half.z],
        rear: [low.x - half.x, low.y - half.y, low.z - half.z],
    }
}

fn sheet_of(garage: &Gd<DcGarage>, kind: usize, pace: f32) -> Option<Racer> {
    let (spec, _) = garage.bind().car()?;
    let f = Figures::of(&spec);
    let power = f.power_cv * WATTS_PER_CV * GETS_THERE / f.mass_kg.max(1.0);
    // Who drives worse gets less out of the same car.
    let skill = pace.clamp(0.6, 1.1);
    let [power_wkg, launch_mps2] = Racer::sprint(power, f.sprint_s / skill);
    Some(Racer {
        kind,
        launch_mps2,
        power_wkg,
        top_mps: f.top_kmh / 3.6,
        gears_mps: gear_speeds(&spec).iter().map(|kmh| kmh / 3.6).collect(),
        idle_rpm: spec.engine.idle_rpm,
        redline_rpm: spec.engine.redline_rpm,
    })
}
