//! What crashes do to a car: dents in the body, a weaker engine, wheels out of
//! line, broken lamps and cracked glass.
//!
//! A hit is a point, a direction and the speed lost in it. Everything here is
//! in the car's frame, and plain numbers: the bridge finds the hits and moves
//! the vertices, a garage saves it all as text.

use dc_core::frame::{UP, Vec3};
use serde::{Deserialize, Serialize};

use crate::spec::WHEEL_COUNT;

/// Speed lost in one physics step below which the body only takes a scratch,
/// m/s.
const SOFT_MPS: f32 = 0.7;
/// Depth of a dent per speed lost above that, m per m/s.
const CRUSH_M_PER_MPS: f32 = 0.021;
/// The deepest a panel goes in, m. Beyond it the wheels would show through.
const DEEPEST_M: f32 = 0.34;
/// Shallowest mark kept, m.
const SHALLOW_M: f32 = 0.004;
/// How far around the hit the metal follows, m, and how much more per metre of
/// depth.
const REACH_M: f32 = 0.34;
const REACH_PER_DEPTH: f32 = 1.5;
/// Hits closer than this to a dent make it deeper instead of adding another.
const SAME_DENT_M: f32 = 0.24;
/// Dents kept. The next ones deepen the closest.
const MOST_DENTS: usize = 40;

/// Crumpled metal: folds about this far apart, m, and how high, as a share of
/// the dent.
const FOLD_M: f32 = 0.46;
const FOLD_SHARE: f32 = 0.36;
/// A crushed nose or tail throws the panel above it up: how much, as a share of
/// the depth, how far behind the dent, m, over what length, m, and from what
/// height up, m.
const BUCKLE_SHARE: f32 = 0.5;
const BUCKLE_BEHIND_M: f32 = 0.5;
const BUCKLE_HALF_M: f32 = 0.42;
const BUCKLE_FROM_M: f32 = 0.62;
const BUCKLE_FULL_M: f32 = 0.85;
/// Step of the slopes worked out by difference, m.
const SLOPE_STEP_M: f32 = 0.004;

/// Speed lost before the engine and the suspension suffer, m/s, and harm per m/s
/// above it. The knocks of a drive or of a chase stay under both: only a real
/// crash gets past the panels.
const ENGINE_TOUGH_MPS: f32 = 4.0;
const ENGINE_HARM: f32 = 0.042;
const WHEEL_TOUGH_MPS: f32 = 6.5;
const WHEEL_HARM: f32 = 0.055;
/// Up to this harm a wheel is crooked to look at and still drives straight.
const WHEEL_HOLDS: f32 = 0.3;
/// Hits reach a wheel from this far, m, measured from above.
const WHEEL_REACH_M: f32 = 1.0;
/// The engine sits behind this point and suffers from hits in front of it.
const ENGINE_BEHIND_Z: f32 = -1.35;
const ENGINE_HALF_WIDTH_M: f32 = 0.6;

/// What the worst harm costs. The car always gets home.
const LEAST_POWER: f32 = 0.45;
const LEAST_GRIP: f32 = 0.78;
const MOST_PULL_RAD: f32 = 0.03;

/// A lamp goes out when the body around it moves this much, m.
const LAMP_BREAKS_M: f32 = 0.05;
/// Glass cracks when a hit this hard, m/s, lands this close to it, m, or
/// anywhere on the car for the second value.
const GLASS_NEAR_M: f32 = 0.75;
const GLASS_NEAR_MPS: f32 = 2.6;
const GLASS_FAR_MPS: f32 = 9.0;

/// Where the lamps are, in the order of `lamps_out`: front left, front right,
/// rear left, rear right.
const LAMPS: [Vec3; 4] = [
    Vec3::new(-0.6, 0.64, -1.9),
    Vec3::new(0.6, 0.64, -1.9),
    Vec3::new(-0.6, 0.98, 1.68),
    Vec3::new(0.6, 0.98, 1.68),
];
/// Middle of each pane: windscreen, rear window, left and right doors, and its
/// half height and half width.
const PANES: [(Vec3, f32, f32); 4] = [
    (Vec3::new(0.0, 1.2, -0.33), 0.17, 0.46),
    (Vec3::new(0.0, 1.17, 1.56), 0.18, 0.44),
    (Vec3::new(-0.7, 1.1, -0.05), 0.14, 0.3),
    (Vec3::new(0.7, 1.1, -0.05), 0.14, 0.3),
];
/// Things that come off, and the hit that takes them, m/s.
const LOOSE: [(Vec3, f32, f32); LOOSE_COUNT] = [
    (Vec3::new(-0.87, 0.98, -0.64), 0.5, 1.1),
    (Vec3::new(0.87, 0.98, -0.64), 0.5, 1.1),
    (Vec3::new(0.0, 0.35, -2.05), 0.62, 5.0),
    (Vec3::new(0.0, 0.36, 1.87), 0.5, 5.0),
];
/// Left mirror, right mirror, front plate, rear plate.
pub const LOOSE_COUNT: usize = 4;

/// One blow, in the car's frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// Middle of the patch that touched, and half its size.
    pub point: Vec3,
    pub half: Vec3,
    /// Unit vector the panel is pushed along, into the car.
    pub push: Vec3,
    /// Speed the car lost in it, m/s.
    pub speed_mps: f32,
    /// How fast the other thing slid along the panel, m/s.
    pub scrape_mps: f32,
}

impl Hit {
    /// From the edge of the patch to a point, m.
    fn away_from(&self, point: Vec3) -> f32 {
        beyond(point - self.point, self.half).length()
    }
}

/// A bruise. `push` is how far and where to the metal went, m.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Dent {
    at: [f32; 3],
    /// Half the size of what pushed it: zero for a post, wide for a wall.
    half: [f32; 3],
    push: [f32; 3],
    reach: f32,
    /// Paint scratched off, 0..=1.
    scratch: f32,
}

/// Everything wrong with a car. The default is a car in one piece.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Damage {
    /// 0 is a sound engine and 1 one that barely runs.
    engine: f32,
    /// The same for each wheel's suspension, front left first.
    wheels: [f32; WHEEL_COUNT],
    lamps_out: [bool; LAMPS.len()],
    lost: [bool; LOOSE_COUNT],
    /// Centre of the cracks in each pane; an unbroken one has none.
    cracks: Vec<Crack>,
    dents: Vec<Dent>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Crack {
    pane: usize,
    at: [f32; 3],
}

/// What the damage takes from the driving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handicap {
    /// Share of the engine's torque left.
    pub power: f32,
    /// The car wanders this way by itself, rad at the wheels, left positive.
    pub pull_rad: f32,
    /// Share of the grip left on each wheel.
    pub grip: [f32; WHEEL_COUNT],
}

impl Handicap {
    pub const NONE: Self = Self {
        power: 1.0,
        pull_rad: 0.0,
        grip: [1.0; WHEEL_COUNT],
    };
}

/// A ball of the body that is not where it was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    pub center: Vec3,
    pub reach: f32,
}

impl Damage {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    pub fn engine(&self) -> f32 {
        self.engine
    }

    pub fn wheels(&self) -> [f32; WHEEL_COUNT] {
        self.wheels
    }

    pub fn lamps_out(&self) -> [bool; LAMPS.len()] {
        self.lamps_out
    }

    pub fn lost(&self) -> [bool; LOOSE_COUNT] {
        self.lost
    }

    /// Where the cracks of a pane start, if it is broken: 0 windscreen, 1 rear
    /// window, 2 left and 3 right door.
    pub fn crack(&self, pane: usize) -> Option<Vec3> {
        let crack = self.cracks.iter().find(|c| c.pane == pane)?;
        Some(vec3(crack.at))
    }

    /// How bad what makes the car go is, 0..=1.
    pub fn mechanical(&self) -> f32 {
        let wheels = self.wheels.iter().sum::<f32>() / WHEEL_COUNT as f32;
        (self.engine * 0.55 + wheels * 0.45).clamp(0.0, 1.0)
    }

    /// How bad the body, the lamps and the glass are, 0..=1.
    pub fn bodywork(&self) -> f32 {
        let dents: f32 = self
            .dents
            .iter()
            .map(|d| (vec3(d.push).length() / DEEPEST_M) * 0.16 + d.scratch * 0.02)
            .sum();
        let count = |flags: &[bool]| flags.iter().filter(|f| **f).count() as f32;
        let small = count(&self.lamps_out) * 0.05
            + count(&self.lost) * 0.02
            + self.cracks.len() as f32 * 0.06;
        (dents + small).min(1.0)
    }

    /// Where the body differs from the one with `old`, so that only that is
    /// drawn again.
    pub fn changes_since(&self, old: &Self) -> Vec<Mark> {
        let mark = |d: &Dent| Mark {
            center: vec3(d.at),
            // As far as the buckled panel goes.
            reach: d.reach.max(BUCKLE_BEHIND_M + BUCKLE_HALF_M) + vec3(d.half).length(),
        };
        let new = self.dents.iter().filter(|d| !old.dents.contains(d));
        let gone = old.dents.iter().filter(|d| !self.dents.contains(d));
        new.chain(gone).map(mark).collect()
    }

    /// Takes a blow. False if it left no mark. With `only_looks` the engine and
    /// the wheels get away with it.
    pub fn take(&mut self, hit: &Hit, only_looks: bool) -> bool {
        if !hit.point.is_finite() || !hit.push.is_finite() || !hit.speed_mps.is_finite() {
            return false;
        }
        let depth = (hit.speed_mps - SOFT_MPS).max(0.0) * CRUSH_M_PER_MPS;
        let scratch = (hit.speed_mps * 0.25).min(0.5) + (hit.scrape_mps * 0.02).min(0.25);
        if depth < SHALLOW_M && scratch < 0.05 {
            return false;
        }
        self.dent(hit, depth, scratch);
        self.break_small_things(hit);
        if !only_looks {
            self.harm(hit);
        }
        true
    }

    /// The engine, the steering and the suspension as new again.
    pub fn repair_mechanical(&mut self) {
        self.engine = 0.0;
        self.wheels = [0.0; WHEEL_COUNT];
    }

    /// The body, the lamps and the glass as new again.
    pub fn repair_bodywork(&mut self) {
        *self = Self {
            engine: self.engine,
            wheels: self.wheels,
            ..Self::default()
        };
    }

    pub fn handicap(&self) -> Handicap {
        // The first dents in the engine bay cost little; the last ones a lot.
        let engine = self.engine * self.engine * 0.6 + self.engine * 0.4;
        let bent = self
            .wheels
            .map(|w| ((w - WHEEL_HOLDS) / (1.0 - WHEEL_HOLDS)).max(0.0));
        let [left, right, ..] = bent;
        Handicap {
            power: 1.0 - (1.0 - LEAST_POWER) * engine,
            // A bent wheel drags its own side back.
            pull_rad: (left - right) * MOST_PULL_RAD,
            grip: bent.map(|w| 1.0 - (1.0 - LEAST_GRIP) * w),
        }
    }

    /// Moves a piece of the body to where the dents put it. `normals` turn with
    /// the metal, and `scars` gets how much of the paint is gone at each
    /// vertex, 0..=1. All three run along each other.
    pub fn bend(&self, points: &mut [Vec3], normals: &mut [Vec3], scars: &mut [f32]) {
        for ((point, normal), scar) in points.iter_mut().zip(normals).zip(scars) {
            let (moved, turned, bare) = self.bent(*point, *normal);
            (*point, *normal, *scar) = (moved, turned, bare);
        }
    }

    /// How far the body has moved at a point, m.
    pub fn shift_at(&self, point: Vec3) -> Vec3 {
        let mut shift = Vec3::ZERO;
        for dent in &self.dents {
            shift += dent.shift_at(point);
        }
        shift * (DEEPEST_M / shift.length().max(DEEPEST_M))
    }

    fn bent(&self, point: Vec3, normal: Vec3) -> (Vec3, Vec3, f32) {
        // Most of the body is far from every dent.
        if !self.dents.iter().any(|d| d.reaches(point)) {
            return (point, normal, 0.0);
        }
        let bare = self
            .dents
            .iter()
            .map(|d| d.bare_at(point))
            .fold(0.0, f32::max);
        let moved = |p: Vec3| p + self.shift_at(p);
        let here = moved(point);
        // Where three short steps along the axes end up tells how the surface
        // tilts there.
        let [a, b, c] = [
            Vec3::new(SLOPE_STEP_M, 0.0, 0.0),
            Vec3::new(0.0, SLOPE_STEP_M, 0.0),
            Vec3::new(0.0, 0.0, SLOPE_STEP_M),
        ]
        .map(|step| (moved(point + step) - here) * (1.0 / SLOPE_STEP_M));
        let turned = b.cross(c) * normal.x + c.cross(a) * normal.y + a.cross(b) * normal.z;
        (here, unit(turned).unwrap_or(normal), bare)
    }

    fn dent(&mut self, hit: &Hit, depth: f32, scratch: f32) {
        let push = hit.push * depth;
        let closest = self
            .dents
            .iter_mut()
            .map(|d| ((vec3(d.at) - hit.point).length(), d))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match closest {
            Some((away, dent)) if away < SAME_DENT_M => {
                let sum = vec3(dent.push) + push;
                let sum = sum * (DEEPEST_M / sum.length().max(DEEPEST_M));
                dent.push = array(sum);
                dent.reach = dent.reach.max(reach_of(sum.length()));
                let (had, has) = (dent.half, array(hit.half));
                dent.half = [0, 1, 2].map(|i| had[i].max(has[i]));
                dent.scratch = (dent.scratch + scratch * 0.5).min(1.0);
            }
            _ => self.dents.push(Dent {
                at: array(hit.point),
                half: array(hit.half),
                push: array(push),
                reach: reach_of(depth),
                scratch,
            }),
        }
        if self.dents.len() > MOST_DENTS {
            self.forget_the_smallest();
        }
    }

    fn forget_the_smallest(&mut self) {
        let size = |d: &Dent| vec3(d.push).length() + d.scratch * 0.01;
        let smallest = (0..self.dents.len())
            .min_by(|a, b| size(&self.dents[*a]).total_cmp(&size(&self.dents[*b])));
        if let Some(index) = smallest {
            self.dents.remove(index);
        }
    }

    fn break_small_things(&mut self, hit: &Hit) {
        for (index, lamp) in LAMPS.iter().enumerate() {
            self.lamps_out[index] |= self.shift_at(*lamp).length() > LAMP_BREAKS_M;
        }
        for (lost, (at, near, speed)) in self.lost.iter_mut().zip(LOOSE) {
            *lost |= hit.away_from(at) < near && hit.speed_mps + hit.scrape_mps * 0.1 > speed;
        }
        for (pane, (center, half_height, half_width)) in PANES.iter().enumerate() {
            let away = hit.away_from(*center);
            let cracks = hit.speed_mps > GLASS_FAR_MPS && pane == 0
                || hit.speed_mps > GLASS_NEAR_MPS && away < GLASS_NEAR_M;
            if !cracks || self.crack(pane).is_some() {
                continue;
            }
            // The cracks start at the spot of the glass closest to the hit.
            let side = pane >= 2;
            let across = if side {
                hit.point.z - center.z
            } else {
                hit.point.x - center.x
            }
            .clamp(-half_width, *half_width);
            let up = (hit.point.y - center.y).clamp(-half_height, *half_height);
            let at = if side {
                Vec3::new(center.x, center.y + up, center.z + across)
            } else {
                Vec3::new(center.x + across, center.y + up, center.z)
            };
            self.cracks.push(Crack {
                pane,
                at: array(at),
            });
        }
    }

    fn harm(&mut self, hit: &Hit) {
        let past = |tough: f32| (hit.speed_mps - tough).max(0.0);
        let force = past(ENGINE_TOUGH_MPS);
        if hit.point.z < ENGINE_BEHIND_Z {
            // A blow in the middle goes for the radiator; a corner spares it.
            let middle = 1.0 - (hit.point.x.abs() / ENGINE_HALF_WIDTH_M).min(1.0) * 0.6;
            let straight = hit.push.z.abs();
            self.engine = (self.engine + force * ENGINE_HARM * middle * straight).min(1.0);
        }
        let force = past(WHEEL_TOUGH_MPS);
        for (harm, wheel) in self.wheels.iter_mut().zip(WHEELS) {
            let away = hit.away_from(Vec3::new(wheel.x, hit.point.y, wheel.z));
            let near = (1.0 - away / WHEEL_REACH_M).max(0.0);
            // Hits above the wheel arch bend metal, not the suspension.
            let low = (1.4 - hit.point.y).clamp(0.0, 1.0);
            *harm = (*harm + force * WHEEL_HARM * near.sqrt() * low).min(1.0);
        }
    }
}

impl Dent {
    /// Whether it moves anything at this point.
    fn reaches(&self, point: Vec3) -> bool {
        self.near(point) < 1.0 || self.buckle(point) > 0.0
    }

    /// Distance from the edge of the patch over the reach, squared.
    fn near(&self, point: Vec3) -> f32 {
        let from = beyond(point - vec3(self.at), vec3(self.half));
        from.dot(from) / (self.reach * self.reach)
    }

    fn shift_at(&self, point: Vec3) -> Vec3 {
        let push = vec3(self.push);
        let mut shift = UP * self.buckle(point);
        let near = self.near(point);
        if near < 1.0 {
            let weight = (1.0 - near) * (1.0 - near);
            shift += push * (weight * (1.0 + FOLD_SHARE * folds(point)));
        }
        shift
    }

    /// How far up the bonnet or the boot is thrown at this point, m.
    fn buckle(&self, point: Vec3) -> f32 {
        let along = self.push[2];
        if along.abs() < SHALLOW_M || point.y < BUCKLE_FROM_M {
            return 0.0;
        }
        let ridge = self.at[2] + along.signum() * BUCKLE_BEHIND_M;
        let off = (point.z - ridge) / BUCKLE_HALF_M;
        let aside = beyond(point - vec3(self.at), vec3(self.half)).x / (self.reach * 1.3);
        if off.abs() >= 1.0 || aside.abs() >= 1.0 {
            return 0.0;
        }
        let high = ((point.y - BUCKLE_FROM_M) / (BUCKLE_FULL_M - BUCKLE_FROM_M)).min(1.0);
        // A crease on top, like a bonnet that gave way in the middle.
        let ridge = (1.0 - off.abs()) * (1.0 - 0.35 * off.abs());
        let bump = ridge * (1.0 - aside * aside);
        along.abs() * BUCKLE_SHARE * bump * high * (1.0 + 0.3 * folds(point))
    }

    /// Paint gone at this point, 0..=1: most where it touched, and along the
    /// folds.
    fn bare_at(&self, point: Vec3) -> f32 {
        let near = self.near(point);
        if near >= 1.0 {
            return 0.0;
        }
        let rim = 1.0 - near;
        let deep = (vec3(self.push).length() / 0.16).min(1.0);
        let touched = self.scratch * rim * rim * rim;
        let creased = deep * 0.34 * rim * folds(point).abs();
        (touched + creased).min(1.0)
    }
}

/// Where the wheels are, close enough to tell which one a hit reaches.
const WHEELS: [Vec3; WHEEL_COUNT] = [
    Vec3::new(-0.73, 0.29, -1.245),
    Vec3::new(0.73, 0.29, -1.245),
    Vec3::new(-0.73, 0.29, 1.245),
    Vec3::new(0.73, 0.29, 1.245),
];

fn reach_of(depth: f32) -> f32 {
    REACH_M + depth * REACH_PER_DEPTH
}

/// Folds of crumpled metal, about -1..=1. Sheet steel does not wave: it breaks into
/// flat faces that meet at sharp creases, so three sets of folds that wander cut each
/// other. Kept wide, because the body has a vertex every 5 cm; auto_surface.gdshader
/// draws the smaller ones.
fn folds(p: Vec3) -> f32 {
    let wander = 0.15 * (p.x * 5.3 + p.y * 2.1).sin() + 0.08 * (p.z * 9.1 - p.y * 6.7).sin();
    let long = crease((p.y * 0.8 + p.z * 0.62 + p.x * 0.17) / FOLD_M + wander);
    let across = crease((p.x * 0.93 - p.y * 0.34 + p.z * 0.4) * 1.27 / FOLD_M + wander * 1.4);
    let short = crease((p.x * 0.52 + p.y * 0.71 - p.z * 0.47) * 1.9 / FOLD_M - wander);
    0.5 * long + 0.31 * across + 0.19 * short
}

/// A straight way up and a straight way down, -1..=1, once per unit.
fn crease(at: f32) -> f32 {
    4.0 * (at - (at + 0.5).floor()).abs() - 1.0
}

/// What is left of `v` past a box of this half size around the origin.
fn beyond(v: Vec3, half: Vec3) -> Vec3 {
    let past = |v: f32, half: f32| v - v.clamp(-half, half);
    Vec3::new(past(v.x, half.x), past(v.y, half.y), past(v.z, half.z))
}

fn unit(v: Vec3) -> Option<Vec3> {
    let length = v.length();
    (length > 1e-6).then(|| v * (1.0 / length))
}

fn vec3([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3::new(x, y, z)
}

/// To the tenth of a millimetre: a save has no use for more.
fn array(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z].map(|c| (c * 1e4).round() / 1e4)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head_on(speed_mps: f32) -> Hit {
        Hit {
            point: Vec3::new(0.0, 0.5, -2.05),
            half: Vec3::ZERO,
            push: Vec3::new(0.0, 0.0, 1.0),
            speed_mps,
            scrape_mps: 0.0,
        }
    }

    #[test]
    fn a_nudge_leaves_the_car_alone() {
        let mut damage = Damage::default();
        assert!(!damage.take(&head_on(0.15), false));
        assert!(damage.is_none());
        assert_eq!(damage.handicap(), Handicap::NONE);
    }

    #[test]
    fn harder_hits_go_deeper_up_to_a_limit() {
        let depth = |speed: f32| {
            let mut damage = Damage::default();
            damage.take(&head_on(speed), false);
            damage.shift_at(Vec3::new(0.0, 0.5, -2.05)).z
        };
        assert!(depth(3.0) > 0.03, "{}", depth(3.0));
        assert!(depth(12.0) > depth(3.0) * 2.0);
        assert!(depth(60.0) <= DEEPEST_M + 1e-4);
        // The back of the car does not feel it.
        let mut damage = Damage::default();
        damage.take(&head_on(12.0), false);
        assert_eq!(damage.shift_at(Vec3::new(0.0, 0.8, 1.7)), Vec3::ZERO);
        // The bonnet folds upwards.
        assert!(damage.shift_at(Vec3::new(0.0, 0.88, -1.5)).y > 0.02);
    }

    #[test]
    fn a_crash_spread_over_steps_is_one_dent() {
        let mut damage = Damage::default();
        for _ in 0..4 {
            damage.take(&head_on(3.0), false);
        }
        assert_eq!(damage.dents.len(), 1);
        let before = damage.clone();
        damage.take(&head_on(3.0), false);
        assert_eq!(damage.changes_since(&before).len(), 2);
        assert!(damage.changes_since(&damage).is_empty());
        for i in 0..200 {
            let mut hit = head_on(2.0);
            hit.point = Vec3::new(
                (i % 17) as f32 * 0.1 - 0.8,
                0.5,
                (i % 41) as f32 * 0.1 - 2.0,
            );
            damage.take(&hit, false);
        }
        assert!(damage.dents.len() <= MOST_DENTS);
    }

    #[test]
    fn a_wall_flattens_the_whole_front() {
        let mut damage = Damage::default();
        let mut hit = head_on(8.0);
        hit.half = Vec3::new(0.66, 0.15, 0.0);
        damage.take(&hit, false);
        let at = |x: f32| damage.shift_at(Vec3::new(x, 0.5, -2.05)).z;
        assert!(at(0.6) > 0.1 && (at(0.6) - at(0.0)).abs() < 0.09);
        assert_eq!(damage.lamps_out(), [true, true, false, false]);
    }

    #[test]
    fn a_ruined_car_still_gets_home() {
        let mut damage = Damage::default();
        for x in [-0.7, 0.0, 0.7] {
            let mut hit = head_on(40.0);
            hit.point.x = x;
            damage.take(&hit, false);
        }
        let left = damage.handicap();
        assert!(left.power >= LEAST_POWER - 1e-4 && left.power < 0.6);
        assert!(left.grip.iter().all(|g| *g >= LEAST_GRIP - 1e-4));
        assert!(damage.mechanical() > 0.5 && damage.bodywork() > 0.3);
    }

    /// Something hits the left front wheel from the side.
    fn on_the_left_wheel(speed_mps: f32) -> Hit {
        Hit {
            point: Vec3::new(-0.82, 0.45, -1.4),
            half: Vec3::ZERO,
            push: Vec3::new(1.0, 0.0, 0.0),
            speed_mps,
            scrape_mps: 0.0,
        }
    }

    #[test]
    fn a_bent_left_wheel_pulls_left() {
        let mut damage = Damage::default();
        damage.take(&on_the_left_wheel(17.0), false);
        assert!(damage.handicap().pull_rad > 0.004);
        assert!(damage.engine() < 0.05, "a blow from the side spares it");
        assert_eq!(damage.wheels()[3], 0.0);
    }

    #[test]
    fn ordinary_knocks_leave_it_driving_straight() {
        let mut damage = Damage::default();
        for _ in 0..12 {
            damage.take(&on_the_left_wheel(6.0), false);
            damage.take(&head_on(3.5), false);
        }
        assert!(damage.bodywork() > 0.1, "the body does get dents");
        assert_eq!(damage.handicap(), Handicap::NONE);
        // Neither does one good crash alone.
        damage.take(&on_the_left_wheel(11.0), false);
        assert!(damage.wheels()[0] > 0.1);
        assert_eq!(damage.handicap().pull_rad, 0.0);
    }

    #[test]
    fn lamps_glass_and_mirrors_break_where_they_are_hit() {
        let mut damage = Damage::default();
        let mut hit = head_on(8.0);
        hit.point.x = -0.6;
        damage.take(&hit, false);
        assert_eq!(damage.lamps_out(), [true, false, false, false]);
        assert_eq!(damage.crack(0), None);
        damage.take(&head_on(11.0), false);
        assert!(
            damage.crack(0).is_some(),
            "a hard one cracks the windscreen"
        );
        damage.take(
            &Hit {
                point: Vec3::new(0.85, 0.9, -0.5),
                half: Vec3::ZERO,
                push: Vec3::new(-1.0, 0.0, 0.0),
                speed_mps: 3.0,
                scrape_mps: 6.0,
            },
            false,
        );
        assert_eq!(damage.lost()[..2], [false, true]);
        assert!(damage.crack(3).is_some() && damage.crack(2).is_none());
    }

    #[test]
    fn only_looks_spares_what_makes_it_go() {
        let mut damage = Damage::default();
        damage.take(&head_on(15.0), true);
        assert!(damage.bodywork() > 0.0);
        assert_eq!(damage.handicap(), Handicap::NONE);
    }

    #[test]
    fn repairs_are_two_jobs() {
        let mut damage = Damage::default();
        damage.take(&head_on(12.0), false);
        let mut body = damage.clone();
        body.repair_bodywork();
        assert_eq!(body.bodywork(), 0.0);
        assert_eq!(body.handicap(), damage.handicap());
        body.repair_mechanical();
        assert!(body.is_none());
        damage.repair_mechanical();
        assert_eq!(damage.handicap(), Handicap::NONE);
        assert!(!damage.is_none());
    }

    #[test]
    fn normals_follow_the_dent_and_stay_whole() {
        let mut damage = Damage::default();
        damage.take(&head_on(9.0), false);
        let mut points: Vec<Vec3> = (0..40)
            .map(|i| Vec3::new(i as f32 * 0.04 - 0.8, 0.5, -2.05))
            .collect();
        let mut normals = vec![Vec3::new(0.0, 0.0, -1.0); points.len()];
        let mut scars = vec![0.0; points.len()];
        damage.bend(&mut points, &mut normals, &mut scars);
        assert!(normals.iter().all(|n| (n.length() - 1.0).abs() < 1e-3));
        assert!(normals.iter().any(|n| n.x.abs() > 0.1), "a flat dent");
        assert!(scars.iter().all(|s| (0.0..=1.0).contains(s)));
        assert!(scars.iter().any(|s| *s > 0.1), "{scars:?}");
    }

    #[test]
    fn it_survives_being_saved() -> Result<(), String> {
        let mut damage = Damage::default();
        for speed in [3.0, 12.0, 7.0] {
            damage.take(&head_on(speed), false);
        }
        let text = toml::to_string(&damage).map_err(|e| e.to_string())?;
        let back: Damage = toml::from_str(&text).map_err(|e| e.to_string())?;
        assert_eq!(back, damage);
        let empty: Damage = toml::from_str("").map_err(|e| e.to_string())?;
        assert!(empty.is_none());
        Ok(())
    }
}
