//! The light of every street lamp on the ground, as one picture of the whole city.
//! A real light per lamp would cost thousands of lights; this costs one texture
//! read, and real lights are only needed near the camera.
//!
//! The city is long and full of holes, so the picture is cut in tiles, one for
//! each block with any light, and a second, tiny one says where each tile is.
//! `lamp_map.gdshaderinc` reads both.

use std::collections::BTreeMap;

use crate::block::{BLOCK_SIZE_M, Block, BlockId, Prop, PropKind};

/// Metres per pixel.
pub const LAMP_PIXEL_M: f32 = 2.0;
/// Pixels of a block, and of its tile: a border of what is next to it lets the
/// light run on smoothly from one to the other.
const SIDE: usize = (BLOCK_SIZE_M / LAMP_PIXEL_M) as usize;
const TILE: usize = SIDE + 2;
/// Tiles across the picture, as in the shader.
const ACROSS: usize = 32;
/// How far the arm reaches over the road from the post, m.
pub const LAMP_ARM_M: f32 = 1.8;
/// Height of the light, m.
pub const LAMP_HEIGHT_M: f32 = 8.2;
/// Where a lamp's light ends on the ground, m.
const REACH_M: f32 = 26.0;
/// Old sodium lamps come in stretches of this size, m.
const STRETCH_M: f32 = 210.0;

#[derive(Debug, Clone, PartialEq)]
pub struct LampMap {
    pub width: usize,
    pub height: usize,
    /// The tiles, two bytes per pixel: white LED light, sodium light.
    pub pixels: Vec<u8>,
    /// World x and z of the corner of the plan, m.
    pub origin: (f32, f32),
    pub blocks_across: usize,
    pub blocks_down: usize,
    /// The plan, two bytes per block, low one first: the number of its tile,
    /// counted from 1, or 0 where it is dark.
    pub plan: Vec<u8>,
}

/// Whether the lamp at (`x`, `z`) is still an old sodium one.
pub fn is_sodium(x: f32, z: f32) -> bool {
    let cell = |v: f32| (v / STRETCH_M).floor() as i32;
    let mut h = (cell(x) as u32).wrapping_mul(0x9E37_79B1) ^ (cell(z) as u32).rotate_left(13);
    h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
    (h ^ (h >> 13)) % 100 < 34
}

/// Where the light of a lamp post hangs, world (x, z).
pub fn head(x: f32, z: f32, yaw: f32) -> (f32, f32) {
    (x - yaw.sin() * LAMP_ARM_M, z - yaw.cos() * LAMP_ARM_M)
}

/// Colour of a light: white, sodium, or from here on one of the neon tubes.
pub const LED: u8 = 0;
pub const SODIUM: u8 = 1;
pub const FIRST_NEON: u8 = 2;

/// Where the light of a prop hangs in the world, if it lights the street, and
/// its colour. `corner` is the origin of its block.
pub fn light_of(prop: &Prop, corner: (f32, f32)) -> Option<([f32; 3], u8)> {
    let [x, y, z] = prop.position;
    let (x, z) = (corner.0 + x, corner.1 + z);
    match prop.kind {
        PropKind::StreetLight => {
            let (x, z) = head(x, z, prop.yaw);
            let color = if is_sodium(x, z) { SODIUM } else { LED };
            Some(([x, y + LAMP_HEIGHT_M, z], color))
        }
        PropKind::Downlight => Some(([x, y, z], LED)),
        PropKind::GardenLamp => Some(([x, y + GARDEN_LAMP_M, z], SODIUM)),
        PropKind::Lantern => Some(([x, y + LANTERN_M, z], SODIUM)),
        PropKind::Mast => Some(([x, y + MAST_M, z], LED)),
        PropKind::OldLamp => Some(([x, y + OLD_LAMP_M, z], SODIUM)),
        PropKind::TripleLamp => Some(([x, y + TRIPLE_LAMP_M, z], SODIUM)),
        PropKind::AvenueLight => {
            let (x, z) = (
                x - prop.yaw.sin() * AVENUE_ARM_M,
                z - prop.yaw.cos() * AVENUE_ARM_M,
            );
            Some(([x, y + AVENUE_LIGHT_M, z], LED))
        }
        PropKind::Neon => Some(([x, y, z], FIRST_NEON + prop.scale as u8)),
        _ => None,
    }
}

/// The globe of a garden lamp, above the ground.
pub const GARDEN_LAMP_M: f32 = 3.35;
/// The middle of the lanterns on their post, above the ground.
pub const LANTERN_M: f32 = 5.1;
/// The globes of the old centre, on their posts.
pub const OLD_LAMP_M: f32 = 4.1;
pub const TRIPLE_LAMP_M: f32 = 6.0;
/// The crown of the masts of Avenida Paulista, above the ground.
pub const MAST_M: f32 = 15.0;
/// The lamps of its sidewalks, above the ground and out over the road.
pub const AVENUE_LIGHT_M: f32 = 7.4;
pub const AVENUE_ARM_M: f32 = 1.0;
/// The crown has eight lamps, each as strong as one of the others.
const MAST_POWER: f32 = 4.0;

impl LampMap {
    /// From the lamps of all these blocks; meshes are not looked at.
    pub fn new<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Self {
        let mut tiles = BTreeMap::new();
        for block in blocks {
            add(&mut tiles, block);
        }
        let bounds = |pick: fn(&BlockId) -> i32| {
            let low = tiles.keys().map(pick).min().unwrap_or(0);
            let high = tiles.keys().map(pick).max().unwrap_or(low);
            (low, (high - low + 1) as usize)
        };
        let ((x, blocks_across), (z, blocks_down)) = (bounds(|b| b.x), bounds(|b| b.z));
        let width = ACROSS * TILE;
        let height = tiles.len().div_ceil(ACROSS).max(1) * TILE;
        let mut pixels = vec![0; width * height * 2];
        let mut plan = vec![0; blocks_across * blocks_down * 2];
        for (n, (id, tile)) in tiles.iter().enumerate() {
            let (left, top) = (n % ACROSS * TILE, n / ACROSS * TILE);
            for (row, line) in tile.as_chunks::<{ TILE * 2 }>().0.iter().enumerate() {
                let at = ((top + row) * width + left) * 2;
                pixels[at..at + TILE * 2].copy_from_slice(line);
            }
            let at = (id.z - z) as usize * blocks_across + (id.x - x) as usize;
            let number = u16::try_from(n + 1).unwrap_or(0).to_le_bytes();
            plan[at * 2..at * 2 + 2].copy_from_slice(&number);
        }
        Self {
            width,
            height,
            pixels,
            origin: (x as f32 * BLOCK_SIZE_M, z as f32 * BLOCK_SIZE_M),
            blocks_across,
            blocks_down,
            plan,
        }
    }

    /// The two lights at a point, as the shader finds them, without smoothing.
    pub fn at(&self, x: f32, z: f32) -> [u8; 2] {
        let (x, z) = (x - self.origin.0, z - self.origin.1);
        let block = [x, z].map(|v| (v / BLOCK_SIZE_M).floor());
        let size = [self.blocks_across, self.blocks_down];
        if (0..2).any(|k| block[k] < 0.0 || block[k] >= size[k] as f32) {
            return [0; 2];
        }
        let at = (block[1] as usize * self.blocks_across + block[0] as usize) * 2;
        let number = usize::from(u16::from_le_bytes([self.plan[at], self.plan[at + 1]]));
        let Some(n) = number.checked_sub(1) else {
            return [0; 2];
        };
        let inside = |v: f32| ((v.rem_euclid(BLOCK_SIZE_M)) / LAMP_PIXEL_M) as usize + 1;
        let row = n / ACROSS * TILE + inside(z);
        let pixel = (row * self.width + n % ACROSS * TILE + inside(x)) * 2;
        [self.pixels[pixel], self.pixels[pixel + 1]]
    }
}

type Tiles = BTreeMap<BlockId, Vec<u8>>;

/// Adds the street lights of one block. Their light may cross its border.
fn add(tiles: &mut Tiles, block: &Block) {
    for prop in &block.props {
        // Neon is too weak to count from afar.
        if let Some(([x, _, z], color)) = light_of(prop, block.id.origin())
            && color < FIRST_NEON
        {
            let (height, power) = match prop.kind {
                PropKind::Mast => (MAST_M, MAST_POWER * (LAMP_HEIGHT_M / MAST_M).powi(2)),
                _ => (LAMP_HEIGHT_M, 1.0),
            };
            splat(tiles, [x, z], usize::from(color), height, power);
        }
    }
}

fn splat(tiles: &mut Tiles, [x, z]: [f32; 2], channel: usize, height: f32, power: f32) {
    let reach = REACH_M * height / LAMP_HEIGHT_M;
    let far = reach + LAMP_PIXEL_M;
    let (low, high) = (
        BlockId::containing(x - far, z - far),
        BlockId::containing(x + far, z + far),
    );
    for id in (low.z..=high.z).flat_map(|z| (low.x..=high.x).map(move |x| BlockId { x, z })) {
        let (left, top) = id.origin();
        // In pixels of the tile, whose border hangs over the block.
        let cx = (x - left) / LAMP_PIXEL_M + 1.0;
        let cz = (z - top) / LAMP_PIXEL_M + 1.0;
        let span = |c: f32| {
            let r = reach / LAMP_PIXEL_M;
            let low = (c - r).floor().max(0.0) as usize;
            low..((c + r).ceil().max(0.0) as usize).min(TILE)
        };
        for row in span(cz) {
            for column in span(cx) {
                let d = (column as f32 + 0.5 - cx).hypot(row as f32 + 0.5 - cz) * LAMP_PIXEL_M;
                let level = (ground_light(d, height, reach) * power * 200.0) as u8;
                if level > 0 {
                    let tile = tiles.entry(id).or_insert_with(|| vec![0; TILE * TILE * 2]);
                    let pixel = &mut tile[(row * TILE + column) * 2 + channel];
                    *pixel = pixel.saturating_add(level);
                }
            }
        }
    }
}

/// Light on flat ground at `d` metres from under a lamp at this height, 1 right
/// below it: the inverse square and the slant of the light, faded out at the end.
fn ground_light(d: f32, height: f32, reach: f32) -> f32 {
    let slope = (1.0 + (d / height).powi(2)).recip();
    let fade = (1.0 - (d / reach).powi(2)).max(0.0);
    slope * slope.sqrt() * fade
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Prop;

    fn lit_block(x: f32, z: f32) -> Block {
        Block {
            id: BlockId { x: 0, z: 0 },
            meshes: Vec::new(),
            colliders: Vec::new(),
            props: vec![Prop {
                kind: PropKind::StreetLight,
                position: [x, 0.0, z],
                yaw: 0.0,
                scale: 1.0,
                labels: crate::block::BLANK,
                phase: None,
            }],
        }
    }

    fn total(map: &LampMap, x: f32, z: f32) -> u32 {
        map.at(x, z).map(u32::from).iter().sum()
    }

    #[test]
    fn a_lamp_lights_the_road_in_front_of_it_and_crosses_borders() {
        let map = LampMap::new([&lit_block(3.0, 100.0)]);
        assert_eq!((map.blocks_across, map.blocks_down), (2, 1));
        assert_eq!(map.origin, (-256.0, 0.0));
        // The arm points to -Z, so the brightest spot is that way.
        let under = total(&map, 3.0, 98.0);
        assert!(under > 180, "{under}");
        assert!(total(&map, 3.0, 106.0) < under);
        assert!(total(&map, -6.0, 98.0) > 0, "the next block stays dark");
        assert_eq!(total(&map, 60.0, 98.0), 0);
        assert_eq!(total(&map, 9000.0, 98.0), 0);
    }

    #[test]
    fn the_border_of_a_tile_is_what_the_next_one_begins_with() {
        let map = LampMap::new([&lit_block(3.0, 100.0)]);
        // The last column of the west tile and the first inside the east one.
        let row = 50;
        let at = |column: usize| (row * map.width + column) * 2;
        let (west, east) = (at(TILE - 1), at(TILE + 1));
        assert!(map.pixels[west] > 0 || map.pixels[west + 1] > 0);
        assert_eq!(map.pixels[west..west + 2], map.pixels[east..east + 2]);
    }

    #[test]
    fn a_city_with_two_far_ends_only_pays_for_what_is_lit() {
        let mut far = lit_block(100.0, 100.0);
        far.id = BlockId { x: 60, z: 70 };
        let map = LampMap::new([&lit_block(100.0, 100.0), &far]);
        assert_eq!(map.height, TILE);
        assert_eq!(map.plan.iter().filter(|b| **b > 0).count(), 2);
        let (x, z) = far.id.origin();
        assert!(total(&map, x + 100.0, z + 98.0) > 180);
    }

    #[test]
    fn a_mast_lights_further_than_a_lamp() {
        let mut block = lit_block(100.0, 100.0);
        assert_eq!(total(&LampMap::new([&block]), 135.0, 98.0), 0);
        block.props[0].kind = PropKind::Mast;
        let tall = total(&LampMap::new([&block]), 135.0, 98.0);
        assert!(tall > 5, "{tall}");
    }

    #[test]
    fn neon_has_its_own_colour_and_is_left_out_of_the_map() {
        let mut block = lit_block(3.0, 100.0);
        block.props[0].kind = PropKind::Neon;
        block.props[0].scale = 4.0;
        let light = light_of(&block.props[0], (256.0, 0.0));
        assert_eq!(light, Some(([259.0, 0.0, 100.0], FIRST_NEON + 4)));
        let map = LampMap::new([&block]);
        assert!(map.pixels.iter().all(|p| *p == 0));
    }

    #[test]
    fn some_stretches_are_sodium_and_most_are_not() {
        let sodium = (0..40)
            .flat_map(|x| (0..40).map(move |z| (x, z)))
            .filter(|&(x, z)| is_sodium(x as f32 * STRETCH_M, z as f32 * STRETCH_M))
            .count();
        assert!((350..750).contains(&sodium), "{sodium}");
    }
}
