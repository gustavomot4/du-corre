//! Writes a tiny made-up map: two crossing streets on a gentle slope, with
//! kerbs, a few buildings and street lights. The real map is generated from
//! data that is not in the repository, so the automatic tests drive on this.
//!
//! cargo run -p dc-world --example toy_map -- ../generated/world/toy

use std::error::Error;
use std::path::PathBuf;

use dc_world::{
    BLOCK_SIZE_M, Block, BlockId, Collider, Manifest, Mesh, Prop, PropKind, Spawn, Street,
    StreetClass, StreetGraph, Surface,
};

const HALF_BLOCKS: i32 = 4;
const ROAD_HALF_M: f32 = 6.0;
const KERB_M: f32 = 0.15;
const CELL_M: f32 = 8.0;
/// The long street runs along z here, clear of the block borders.
const STREET_X: f32 = 100.0;
const CROSS_Z: f32 = 60.0;

/// The ground rolls 3 m up and down.
fn height(x: f32, z: f32) -> f32 {
    3.0 * (z / 180.0).sin() + 0.004 * x
}

fn is_road(x: f32, z: f32) -> bool {
    (x - STREET_X).abs() < ROAD_HALF_M || (z - CROSS_Z).abs() < ROAD_HALF_M
}

#[derive(Default)]
struct Pile {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[u8; 4]>,
    indices: Vec<u32>,
}

impl Pile {
    /// Corners clockwise as seen from the front.
    fn quad(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], uvs: [[f32; 2]; 4]) {
        let first = self.positions.len() as u32;
        self.positions.extend(corners);
        self.normals.extend([normal; 4]);
        self.uvs.extend(uvs);
        self.colors.extend([[90, 3, 12, 0]; 4]);
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|i: u32| first + i));
    }

    fn mesh(&self, surface: Surface) -> Mesh {
        Mesh {
            surface,
            positions: self.positions.clone(),
            normals: self.normals.clone(),
            uvs: self.uvs.clone(),
            colors: self.colors.clone(),
            indices: self.indices.clone(),
        }
    }

    fn collider(&self, surface: Surface) -> Collider {
        Collider {
            surface,
            positions: self.positions.clone(),
            indices: self.indices.clone(),
        }
    }
}

/// Edges of the ground cells in one block: regular, plus the kerb lines.
fn cuts(origin: f32, road: f32) -> Vec<f32> {
    let steps = (BLOCK_SIZE_M / CELL_M) as i32;
    let mut cuts: Vec<f32> = (0..=steps).map(|i| i as f32 * CELL_M).collect();
    cuts.extend(
        [road - ROAD_HALF_M, road + ROAD_HALF_M]
            .map(|v| v - origin)
            .into_iter()
            .filter(|v| (0.0..=BLOCK_SIZE_M).contains(v)),
    );
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    cuts
}

fn block(id: BlockId, far: bool) -> Block {
    let (left, top) = id.origin();
    let (mut road, mut walk, mut kerb, mut facade) = (
        Pile::default(),
        Pile::default(),
        Pile::default(),
        Pile::default(),
    );
    let (xs, zs) = (cuts(left, STREET_X), cuts(top, CROSS_Z));
    for x in xs.windows(2) {
        for z in zs.windows(2) {
            let on_road = is_road(left + (x[0] + x[1]) * 0.5, top + (z[0] + z[1]) * 0.5);
            let lift = if on_road { 0.0 } else { KERB_M };
            let at = |x: f32, z: f32| [x, height(left + x, top + z) + lift, z];
            let corners = [
                at(x[0], z[0]),
                at(x[1], z[0]),
                at(x[1], z[1]),
                at(x[0], z[1]),
            ];
            let uvs = corners.map(|c| [left + c[0], top + c[2]]);
            let pile = if on_road { &mut road } else { &mut walk };
            pile.quad(corners, [0.0, 1.0, 0.0], uvs);
        }
    }
    let mut props = Vec::new();
    for z in zs.windows(2) {
        let z_mid = top + (z[0] + z[1]) * 0.5;
        if (z_mid - CROSS_Z).abs() < ROAD_HALF_M {
            continue;
        }
        for side in [-1.0_f32, 1.0] {
            let x = STREET_X + side * ROAD_HALF_M - left;
            if !(0.0..BLOCK_SIZE_M).contains(&x) {
                continue;
            }
            let at = |z: f32, up: f32| [x, height(left + x, top + z) + up, z];
            let (a, b) = if side > 0.0 {
                (z[0], z[1])
            } else {
                (z[1], z[0])
            };
            kerb.quad(
                [at(a, 0.0), at(a, KERB_M), at(b, KERB_M), at(b, 0.0)],
                [-side, 0.0, 0.0],
                [[0.0, 0.0]; 4],
            );
            let mut plant = |kind, z: f32, aside: f32, yaw: f32| {
                let p = at(z, KERB_M);
                props.push(Prop {
                    kind,
                    position: [p[0] + side * aside, p[1], p[2]],
                    yaw,
                    scale: 1.0,
                });
            };
            if (z[0] / 32.0).fract() == 0.5 {
                plant(PropKind::Tree, z[0], 1.6, z[0]);
            }
            // Four posts around the crossing, each facing who arrives.
            let gap = top + z[0] - CROSS_Z;
            if (ROAD_HALF_M..ROAD_HALF_M + CELL_M).contains(&gap) && side > 0.0 {
                plant(
                    PropKind::TrafficLight,
                    z[0] + 0.5,
                    0.5,
                    std::f32::consts::PI,
                );
            }
            // One lamp every 32 m, and a wall of offices behind the sidewalk.
            if (z[0] / 32.0).fract() == 0.0 {
                plant(
                    PropKind::StreetLight,
                    z[0],
                    0.5,
                    side * std::f32::consts::FRAC_PI_2,
                );
            }
            let wall = |z: f32, up: f32| {
                let p = at(z, up);
                [p[0] + side * 5.0, p[1], p[2]]
            };
            facade.quad(
                [wall(a, 0.0), wall(a, 38.0), wall(b, 38.0), wall(b, 0.0)],
                [-side, 0.0, 0.0],
                [[a, 0.0], [a, 38.0], [b, 38.0], [b, 0.0]],
            );
        }
    }
    let piles = [
        (Surface::Asphalt, road),
        (Surface::Sidewalk, walk),
        (Surface::Kerb, kerb),
        (Surface::Facade, facade),
    ];
    let filled = piles.iter().filter(|(_, p)| !p.indices.is_empty());
    Block {
        id,
        meshes: filled.clone().map(|(s, p)| p.mesh(*s)).collect(),
        colliders: if far {
            Vec::new()
        } else {
            filled.map(|(s, p)| p.collider(*s)).collect()
        },
        props,
    }
}

fn streets() -> StreetGraph {
    let end = HALF_BLOCKS as f32 * BLOCK_SIZE_M - 20.0;
    let line = |from: [f32; 2], to: [f32; 2]| -> Vec<[f32; 3]> {
        (0..=40)
            .map(|i| {
                let t = i as f32 / 40.0;
                let x = from[0] + (to[0] - from[0]) * t;
                let z = from[1] + (to[1] - from[1]) * t;
                [x, height(x, z), z]
            })
            .collect()
    };
    let street = |name: &str, nodes: [u32; 2], points| Street {
        name: name.to_owned(),
        class: StreetClass::Primary,
        width_m: ROAD_HALF_M * 2.0,
        one_way: false,
        start_node: nodes[0],
        end_node: nodes[1],
        points,
    };
    let corner = [STREET_X, CROSS_Z];
    StreetGraph {
        streets: vec![
            street("Rua da Prova", [1, 2], line([STREET_X, end], corner)),
            street("Rua da Prova", [2, 3], line(corner, [STREET_X, -end])),
            street("Travessa do Teste", [4, 2], line([-end, CROSS_Z], corner)),
            street("Travessa do Teste", [2, 5], line(corner, [end, CROSS_Z])),
        ],
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder: PathBuf = std::env::args()
        .nth(1)
        .ok_or("usage: toy_map <folder>")?
        .into();
    let ids: Vec<BlockId> = (-HALF_BLOCKS..HALF_BLOCKS)
        .flat_map(|x| (-HALF_BLOCKS..HALF_BLOCKS).map(move |z| BlockId { x, z }))
        .collect();
    for (kind, far) in [("blocks", false), ("far", true)] {
        let folder = folder.join(kind);
        std::fs::create_dir_all(&folder)?;
        for id in &ids {
            let file = folder.join(format!("{}.dcb", id.name()));
            std::fs::write(file, block(*id, far).encode())?;
        }
    }
    std::fs::write(folder.join("streets.bin"), streets().encode())?;
    let start_z = HALF_BLOCKS as f32 * BLOCK_SIZE_M - 40.0;
    let x = STREET_X + ROAD_HALF_M * 0.5;
    let manifest = Manifest {
        name: "Mapa de teste".to_owned(),
        attribution: vec!["Mapa inventado, sem dados de terceiros".to_owned()],
        origin_lat: 0.0,
        origin_lon: 0.0,
        base_altitude_m: 0.0,
        blocks: ids.iter().map(|id| [id.x, id.z]).collect(),
        spawns: vec![Spawn {
            name: "Rua da Prova".to_owned(),
            position: [x, height(x, start_z), start_z],
            yaw: 0.0,
        }],
    };
    std::fs::write(folder.join("world.toml"), manifest.to_toml()?)?;
    println!("OK: {} blocks in {}", ids.len(), folder.display());
    Ok(())
}
