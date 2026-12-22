//! Collects triangles into the meshes and colliders of a block.

use std::collections::{BTreeMap, HashMap};

use dc_world::{Block, BlockId, Collider, Mesh, Prop, Surface};

pub const WHITE: [u8; 4] = [255; 4];

/// World frame, metres. Kept in `f64` until the block corner is subtracted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex {
    pub at: [f64; 3],
    pub normal: [f64; 3],
    pub uv: [f64; 2],
    pub color: [u8; 4],
}

fn minus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Out of the front face of a triangle that winds clockwise, as Godot draws.
pub fn face_normal(t: [[f64; 3]; 3]) -> [f64; 3] {
    cross(minus(t[2], t[0]), minus(t[1], t[0]))
}

type Key = ([u32; 3], [u32; 3], [u32; 2], [u8; 4]);

#[derive(Default)]
struct MeshBuilder {
    seen: HashMap<Key, u32>,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[u8; 4]>,
    indices: Vec<u32>,
}

#[derive(Default)]
struct ColliderBuilder {
    seen: HashMap<[u32; 3], u32>,
    positions: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

pub struct BlockBuilder {
    id: BlockId,
    corner: [f64; 2],
    meshes: BTreeMap<u8, MeshBuilder>,
    colliders: BTreeMap<u8, ColliderBuilder>,
    pub props: Vec<Prop>,
}

impl BlockBuilder {
    pub fn new(id: BlockId) -> Self {
        let (x, z) = id.origin();
        Self {
            id,
            corner: [f64::from(x), f64::from(z)],
            meshes: BTreeMap::new(),
            colliders: BTreeMap::new(),
            props: Vec::new(),
        }
    }

    /// Relative to the block's corner.
    pub fn local(&self, at: [f64; 3]) -> [f32; 3] {
        [
            (at[0] - self.corner[0]) as f32,
            at[1] as f32,
            (at[2] - self.corner[1]) as f32,
        ]
    }

    /// Orders the corners so the front face looks along the vertex normals.
    fn wind(t: [Vertex; 3]) -> Option<[Vertex; 3]> {
        let n = face_normal(t.map(|v| v.at));
        let along: f64 = (0..3)
            .map(|k| n[k] * (t[0].normal[k] + t[1].normal[k] + t[2].normal[k]))
            .sum();
        if n.iter().map(|v| v * v).sum::<f64>() < 1e-14 {
            None
        } else if along < 0.0 {
            Some([t[0], t[2], t[1]])
        } else {
            Some(t)
        }
    }

    pub fn draw(&mut self, surface: Surface, t: [Vertex; 3]) {
        if let Some(t) = Self::wind(t) {
            self.draw_as_is(surface, t);
        }
    }

    /// For ribbons that only the shader opens: no winding, and no area yet.
    pub fn draw_as_is(&mut self, surface: Surface, t: [Vertex; 3]) {
        let points = t.map(|v| self.local(v.at));
        let mesh = self.meshes.entry(surface as u8).or_default();
        let corners: [u32; 3] = std::array::from_fn(|i| {
            let v = &t[i];
            let normal = v.normal.map(|c| c as f32);
            let uv = v.uv.map(|c| c as f32);
            let key = (
                points[i].map(f32::to_bits),
                normal.map(f32::to_bits),
                uv.map(f32::to_bits),
                v.color,
            );
            *mesh.seen.entry(key).or_insert_with(|| {
                mesh.positions.push(points[i]);
                mesh.normals.push(normal);
                mesh.uvs.push(uv);
                mesh.colors.push(v.color);
                mesh.positions.len() as u32 - 1
            })
        });
        // Points closer than an `f32` step become one, and the triangle a line.
        if corners[0] != corners[1] && corners[1] != corners[2] && corners[0] != corners[2] {
            mesh.indices.extend(corners);
        }
    }

    pub fn collide(&mut self, surface: Surface, t: [Vertex; 3]) {
        let Some(t) = Self::wind(t) else { return };
        let points = t.map(|v| self.local(v.at));
        let collider = self.colliders.entry(surface as u8).or_default();
        let corners = points.map(|p| {
            *collider.seen.entry(p.map(f32::to_bits)).or_insert_with(|| {
                collider.positions.push(p);
                collider.positions.len() as u32 - 1
            })
        });
        if corners[0] != corners[1] && corners[1] != corners[2] && corners[0] != corners[2] {
            collider.indices.extend(corners);
        }
    }

    /// Drawn and solid, with the grip of `solid`.
    pub fn both(&mut self, surface: Surface, solid: Surface, t: [Vertex; 3]) {
        self.draw(surface, t);
        self.collide(solid, t);
    }

    pub fn finish(self) -> Block {
        let surface = |s: u8| Surface::ALL[usize::from(s)];
        Block {
            id: self.id,
            meshes: self
                .meshes
                .into_iter()
                .filter(|(_, m)| !m.indices.is_empty())
                .map(|(s, m)| Mesh {
                    surface: surface(s),
                    positions: m.positions,
                    normals: m.normals,
                    uvs: m.uvs,
                    colors: m.colors,
                    indices: m.indices,
                })
                .collect(),
            colliders: self
                .colliders
                .into_iter()
                .filter(|(_, c)| !c.indices.is_empty())
                .map(|(s, c)| Collider {
                    surface: surface(s),
                    positions: c.positions,
                    indices: c.indices,
                })
                .collect(),
            props: self.props,
        }
    }
}

/// The two triangles of a quad given around its rim.
pub fn quad(v: [Vertex; 4]) -> [[Vertex; 3]; 2] {
    [[v[0], v[1], v[2]], [v[0], v[2], v[3]]]
}

/// An upright quad between two points of the plan, with its own bottom and top
/// at each end. `u` runs along it and `v` up from `v0`.
pub struct Wall {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub bottom: [f64; 2],
    pub top: [f64; 2],
    pub normal: [f64; 2],
    pub u: [f64; 2],
    /// Height that counts as v = 0.
    pub v0: [f64; 2],
    pub color: [u8; 4],
}

impl Wall {
    pub fn triangles(&self) -> [[Vertex; 3]; 2] {
        let corner = |end: usize, y: f64| {
            let p = [self.a, self.b][end];
            Vertex {
                at: [p[0], y, p[1]],
                normal: [self.normal[0], 0.0, self.normal[1]],
                uv: [self.u[end], y - self.v0[end]],
                color: self.color,
            }
        };
        quad([
            corner(0, self.bottom[0]),
            corner(1, self.bottom[1]),
            corner(1, self.top[1]),
            corner(0, self.top[0]),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_faces_wind_clockwise_whatever_the_input_order() {
        let v = |x: f64, z: f64| Vertex {
            at: [x, 0.0, z],
            normal: [0.0, 1.0, 0.0],
            uv: [x, z],
            color: WHITE,
        };
        for t in [
            [v(0.0, 0.0), v(1.0, 0.0), v(0.0, 1.0)],
            [v(0.0, 0.0), v(0.0, 1.0), v(1.0, 0.0)],
        ] {
            let mut b = BlockBuilder::new(BlockId { x: 0, z: 0 });
            b.both(Surface::Asphalt, Surface::Asphalt, t);
            let block = b.finish();
            let m = &block.meshes[0];
            // Seen from above, X right and Z down: north-west, north-east,
            // south-west is clockwise.
            let p: Vec<_> = m.indices.iter().map(|i| m.positions[*i as usize]).collect();
            assert_eq!(p, [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
            assert_eq!(block.colliders[0].indices, m.indices);
        }
    }
}
