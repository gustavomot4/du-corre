//! Draws the people of `dc-traffic`: one instance each, whose shader dresses
//! and moves it, one more for the bicycle of those who ride and one for the
//! dog of those who walk one. Who is next to the camera gets a finer body.

use dc_traffic::{Act, Body, CarView, Dog, People, PersonView, RiderView, Riders, Role};
use dc_world::Moment;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{Mesh, MultiMesh, MultiMeshInstance3D};
use godot::prelude::*;

/// Floats per person: a transform and the custom data.
const STRIDE: usize = 16;
/// Cars this close to someone waiting matter to them, m.
const CARS_REACH_M: f32 = 90.0;

/// Up to here someone is drawn with the finer body, m.
const FINE_REACH_M: f32 = 20.0;

/// What `people.gdshader` calls riding.
const RIDES: f32 = 7.0 + POSED;
/// Added to what someone does when the pose is complete.
const POSED: f32 = 0.49;
/// The role of `people.gdshader` that holds a leash.
const HOLDS_LEASH: u32 = 7;
/// Size of each of the coats of `dog.gdshader`, and how fast a dog trots, m/s.
const DOGS: [f32; 5] = [1.0, 0.62, 1.12, 0.52, 0.80];
const TROT_MPS: f32 = 2.5;

pub struct Crowd {
    pub people: People,
    pub riders: Riders,
    near: Gd<MultiMesh>,
    far: Gd<MultiMesh>,
    bicycles: Gd<MultiMesh>,
    dogs: Gd<MultiMesh>,
}

impl Crowd {
    /// The people and the nodes that show them. `bodies` are the finer one and the
    /// plain one.
    pub fn new(
        people: People,
        riders: Riders,
        bodies: [&Gd<Mesh>; 2],
        bicycle: Option<&Gd<Mesh>>,
        dog: Option<&Gd<Mesh>>,
    ) -> (Self, Vec<Gd<MultiMeshInstance3D>>) {
        let [(near, close), (far, afoot)] = bodies.map(|body| many_of(Some(body)));
        let (bicycles, wheels) = many_of(bicycle);
        let (dogs, paws) = many_of(dog);
        let crowd = Self {
            people,
            riders,
            near,
            far,
            bicycles,
            dogs,
        };
        (crowd, vec![close, afoot, wheels, paws])
    }

    pub fn update(
        &mut self,
        delta: f32,
        clock: f64,
        player: &Body,
        loose: &[Body],
        cars: Vec<CarView>,
    ) {
        let near = |c: &CarView| {
            let [x, _, z] = c.pose.front;
            (x - player.at[0]).hypot(z - player.at[2]) < CARS_REACH_M * 2.0
        };
        let cars: Vec<CarView> = cars.into_iter().filter(near).collect();
        self.people.update(delta, clock, player, loose, &cars);
        self.riders.update(delta, clock, player, loose);
    }

    pub fn set_moment(&mut self, now: Moment) {
        self.people.set_moment(now);
        self.riders.set_hour(now.hour, now.night);
    }

    pub fn clear(&mut self) {
        self.people.clear();
        self.riders.clear();
    }

    /// Writes whoever `seen` says is in the picture taken from `eye`.
    pub fn draw(&mut self, eye: Vector3, seen: impl Fn(Vector3, f32) -> bool) {
        let mut near: Vec<f32> = Vec::with_capacity(32 * STRIDE);
        let mut far: Vec<f32> = Vec::with_capacity(200 * STRIDE);
        let mut dogs: Vec<f32> = Vec::new();
        for person in self.people.people() {
            let [x, y, z] = person.at;
            let middle = Vector3::new(x, y + 1.0, z);
            if seen(middle, 1.6) {
                let fine = middle.distance_to(eye) < FINE_REACH_M;
                write(if fine { &mut near } else { &mut far }, &person);
                if let Some(dog) = &person.dog {
                    write_dog(&mut dogs, &person, dog);
                }
            }
        }
        let mut wheels: Vec<f32> = Vec::new();
        for rider in self.riders.riders() {
            let [x, y, z] = rider.at;
            let middle = Vector3::new(x, y + 1.0, z);
            if seen(middle, 1.6) {
                let fine = middle.distance_to(eye) < FINE_REACH_M;
                let body = if fine { &mut near } else { &mut far };
                write_rider(body, &rider, [rider.rolled, rider.speed, RIDES]);
                write_rider(&mut wheels, &rider, [rider.rolled, rider.speed, 0.0]);
            }
        }
        fill(&mut self.near, near);
        fill(&mut self.far, far);
        fill(&mut self.bicycles, wheels);
        fill(&mut self.dogs, dogs);
    }
}

fn many_of(mesh: Option<&Gd<Mesh>>) -> (Gd<MultiMesh>, Gd<MultiMeshInstance3D>) {
    let mut drawer = MultiMesh::new_gd();
    drawer.set_transform_format(TransformFormat::TRANSFORM_3D);
    drawer.set_use_custom_data(true);
    if let Some(mesh) = mesh {
        drawer.set_mesh(mesh);
    }
    let mut node = MultiMeshInstance3D::new_alloc();
    node.set_multimesh(&drawer);
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    let everywhere = Vector3::splat(1e5);
    node.set_custom_aabb(Aabb::new(-everywhere, everywhere * 2.0));
    (drawer, node)
}

fn fill(drawer: &mut Gd<MultiMesh>, mut data: Vec<f32>) {
    let count = data.len() / STRIDE;
    let room = drawer.get_instance_count() as usize;
    if count > room || room == 0 {
        drawer.set_instance_count(count.next_multiple_of(32).max(32) as i32);
    }
    data.resize(drawer.get_instance_count() as usize * STRIDE, 0.0);
    drawer.set_buffer(&PackedFloat32Array::from(data));
    drawer.set_visible_instance_count(count as i32);
}

/// The role and what is random about someone, in one number.
fn share_of(style: u32, role: u32) -> f32 {
    (role as f32 + (style & 0xFFFF) as f32 / 65_536.0) / 16.0
}

/// A rider and the bicycle lean as one.
fn write_rider(data: &mut Vec<f32>, rider: &RiderView, special: [f32; 3]) {
    let [hx, hz] = rider.heading;
    let (s, c) = rider.lean.sin_cos();
    // Right, up and back, the first two turned about the third.
    let right = [-hz * c, -s, hx * c];
    let up = [-hz * s, c, hx * s];
    data.extend([right[0], up[0], -hx, rider.at[0]]);
    data.extend([right[1], up[1], 0.0, rider.at[1]]);
    data.extend([right[2], up[2], -hz, rider.at[2]]);
    data.extend(special);
    // Half of them came out to sweat.
    let role = if rider.style >> 18 & 1 == 0 {
        Role::Runner
    } else {
        Role::Casual
    };
    data.push(share_of(rider.style, role as u32));
}

fn write(data: &mut Vec<f32>, person: &PersonView) {
    // Women, the lower half of the shares, stand between 1.46 and 1.76 m and
    // men up to 1.92 m; the mesh is 1.74 m tall.
    let up = (person.style >> 20 & 0xFF) as f32 / 255.0;
    let tall = if person.style & 0xFFFF < 0x8000 {
        0.84 + 0.17 * up
    } else {
        0.90 + 0.20 * up
    };
    let tall = match person.role {
        Role::Guard | Role::Officer => tall.max(1.0),
        _ => tall,
    };
    let [hx, hz] = person.heading;
    // -Z points where they go: x to the right, then up, then back.
    let axes = [[-hz, 0.0, hx], [0.0, 1.0, 0.0], [-hx, 0.0, -hz]];
    let [x, y, z] = tipped(axes, person.lean).map(|axis| axis.map(|v| v * tall));
    for k in 0..3 {
        data.extend([x[k], y[k], z[k], person.at[k]]);
    }
    let (act, posed) = person.pose;
    let doing = match act {
        Act::Walking => 0.0,
        Act::Idle => 1.0,
        Act::Waiting => 2.0,
        Act::Fleeing => 3.0,
        Act::Talking => 4.0,
        Act::Sitting => 5.0,
        Act::Playing => 6.0,
        Act::Resting => 8.0,
        Act::Angry => 9.0,
    };
    let role = match person.dog {
        Some(_) => HOLDS_LEASH,
        None => person.role as u32,
    };
    let share = share_of(person.style, role);
    data.extend([person.gait, person.speed, doing + posed * POSED, share]);
}

/// Three axes turned over the feet towards `lean`, whose length is the angle.
fn tipped(axes: [[f32; 3]; 3], lean: [f32; 2]) -> [[f32; 3]; 3] {
    let angle = lean[0].hypot(lean[1]);
    if angle < 1e-3 {
        return axes;
    }
    let [lx, lz] = lean.map(|v| v / angle);
    let (s, c) = angle.sin_cos();
    axes.map(|[x, y, z]| {
        let along = x * lx + z * lz;
        let more = along * (c - 1.0) + y * s;
        [x + lx * more, y * c - along * s, z + lz * more]
    })
}

fn write_dog(data: &mut Vec<f32>, person: &PersonView, dog: &Dog) {
    // The yellow stray is the most common of all.
    let coat = [0, 0, 1, 2, 3, 4, 0, 3][(person.style >> 22 & 7) as usize];
    let size = DOGS[coat];
    let [hx, hz] = dog.heading;
    data.extend([-hz * size, 0.0, -hx * size, dog.at[0]]);
    data.extend([0.0, size, 0.0, dog.at[1]]);
    data.extend([hx * size, 0.0, -hz * size, dog.at[2]]);
    // The left hand, as the dog sees it.
    let [px, pz] = person.heading;
    let hand = [
        person.at[0] + px * 0.22 + pz * 0.24 - dog.at[0],
        person.at[2] + pz * 0.22 - px * 0.24 - dog.at[2],
    ];
    let pace = (dog.speed / TROT_MPS).min(1.0) * 0.9;
    data.extend([
        dog.gait,
        coat as f32 + pace,
        (-hz * hand[0] + hx * hand[1]) / size,
        -(hx * hand[0] + hz * hand[1]) / size,
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_that_tips_over_keeps_its_shape() {
        let upright = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        assert_eq!(tipped(upright, [0.0; 2]), upright);
        let turned = tipped(upright, [0.18, -0.24]);
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        for i in 0..3 {
            for k in 0..3 {
                let want = f32::from(u8::from(i == k));
                assert!((dot(turned[i], turned[k]) - want).abs() < 1e-5);
            }
        }
        // The head goes where the lean points.
        let [x, y, z] = turned[1];
        assert!(x > 0.0 && z < 0.0 && (y - 0.3_f32.cos()).abs() < 1e-5);
    }
}
