//! Draws the people of `dc-traffic`: one instance each, whose shader dresses
//! and moves it.

use dc_traffic::{Act, Body, CarView, People, PersonView};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{Mesh, MultiMesh, MultiMeshInstance3D};
use godot::prelude::*;

/// Floats per person: a transform and the custom data.
const STRIDE: usize = 16;
/// Cars this close to someone waiting matter to them, m.
const CARS_REACH_M: f32 = 90.0;

pub struct Crowd {
    pub people: People,
    drawer: Gd<MultiMesh>,
}

impl Crowd {
    /// The people and the node that shows them.
    pub fn new(people: People, mesh: &Gd<Mesh>) -> (Self, Gd<MultiMeshInstance3D>) {
        let mut drawer = MultiMesh::new_gd();
        drawer.set_transform_format(TransformFormat::TRANSFORM_3D);
        drawer.set_use_custom_data(true);
        drawer.set_mesh(mesh);
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&drawer);
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        let everywhere = Vector3::splat(1e5);
        node.set_custom_aabb(Aabb::new(-everywhere, everywhere * 2.0));
        (Self { people, drawer }, node)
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
    }

    /// Writes whoever `seen` says is in the picture.
    pub fn draw(&mut self, seen: impl Fn(Vector3, f32) -> bool) {
        let mut data: Vec<f32> = Vec::with_capacity(200 * STRIDE);
        for person in self.people.people() {
            let [x, y, z] = person.at;
            if seen(Vector3::new(x, y + 1.0, z), 1.6) {
                write(&mut data, &person);
            }
        }
        let count = data.len() / STRIDE;
        let room = self.drawer.get_instance_count() as usize;
        if count > room || room == 0 {
            self.drawer
                .set_instance_count(count.next_multiple_of(32).max(32) as i32);
        }
        data.resize(self.drawer.get_instance_count() as usize * STRIDE, 0.0);
        self.drawer.set_buffer(&PackedFloat32Array::from(data));
        self.drawer.set_visible_instance_count(count as i32);
    }
}

fn write(data: &mut Vec<f32>, person: &PersonView) {
    let share = (person.style & 0xF_FFFF) as f32 / 1_048_576.0;
    // Most adults stand between 1.55 and 1.86 m; the mesh is 1.74 m tall.
    let tall = 0.89 + 0.18 * (person.style >> 20 & 0xFF) as f32 / 255.0;
    let [hx, hz] = person.heading.map(|v| v * tall);
    // -Z points where they go: x to the right, then up, then back.
    data.extend([-hz, 0.0, -hx, person.at[0]]);
    data.extend([0.0, tall, 0.0, person.at[1]]);
    data.extend([hx, 0.0, -hz, person.at[2]]);
    let doing = match person.act {
        Act::Walking => 0.0,
        Act::Idle => 1.0,
        Act::Waiting => 2.0,
        Act::Fleeing => 3.0,
    };
    data.extend([person.gait, person.speed, doing, share]);
}
