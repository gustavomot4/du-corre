//! The light of every street lamp on the ground, as one small picture of the
//! whole map. A real light per lamp would cost thousands of lights; this costs
//! one texture read, and real lights are only needed near the camera.

use crate::block::{BLOCK_SIZE_M, Block, BlockId, Prop, PropKind};

/// Metres per pixel.
pub const LAMP_PIXEL_M: f32 = 1.0;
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
    /// World x and z of the first pixel's corner, m.
    pub origin: (f32, f32),
    pub width: usize,
    pub height: usize,
    /// Two bytes per pixel: white LED light, sodium light.
    pub pixels: Vec<u8>,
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
/// The crown of the masts of Avenida Paulista, above the ground.
pub const MAST_M: f32 = 15.0;
/// The lamps of its sidewalks, above the ground and out over the road.
pub const AVENUE_LIGHT_M: f32 = 7.4;
pub const AVENUE_ARM_M: f32 = 1.0;
/// The crown has eight lamps, each as strong as one of the others.
const MAST_POWER: f32 = 4.0;

impl LampMap {
    /// A dark map covering all these blocks.
    pub fn new(blocks: &[BlockId]) -> Self {
        let bounds = |pick: fn(&BlockId) -> i32| {
            let low = blocks.iter().map(pick).min().unwrap_or(0);
            let high = blocks.iter().map(pick).max().unwrap_or(-1);
            (low, (high - low + 1).max(0) as usize)
        };
        let ((x, across), (z, down)) = (bounds(|b| b.x), bounds(|b| b.z));
        let side = (BLOCK_SIZE_M / LAMP_PIXEL_M) as usize;
        let (width, height) = (across * side, down * side);
        Self {
            origin: (x as f32 * BLOCK_SIZE_M, z as f32 * BLOCK_SIZE_M),
            width,
            height,
            pixels: vec![0; width * height * 2],
        }
    }

    /// Adds the street lights of one block. Their light may cross its border.
    pub fn add(&mut self, block: &Block) {
        for prop in &block.props {
            // Neon is too weak to count from afar.
            if let Some(([x, _, z], color)) = light_of(prop, block.id.origin())
                && color < FIRST_NEON
            {
                let (height, power) = match prop.kind {
                    PropKind::Mast => (MAST_M, MAST_POWER * (LAMP_HEIGHT_M / MAST_M).powi(2)),
                    _ => (LAMP_HEIGHT_M, 1.0),
                };
                self.splat(x, z, usize::from(color), height, power);
            }
        }
    }

    fn splat(&mut self, x: f32, z: f32, channel: usize, height: f32, power: f32) {
        let cx = (x - self.origin.0) / LAMP_PIXEL_M;
        let cz = (z - self.origin.1) / LAMP_PIXEL_M;
        let reach_m = REACH_M * height / LAMP_HEIGHT_M;
        let reach = reach_m / LAMP_PIXEL_M;
        let span = |c: f32, size: usize| {
            let low = (c - reach).floor().max(0.0) as usize;
            let high = ((c + reach).ceil().max(0.0) as usize).min(size);
            low..high
        };
        for row in span(cz, self.height) {
            for column in span(cx, self.width) {
                let d = (column as f32 + 0.5 - cx).hypot(row as f32 + 0.5 - cz) * LAMP_PIXEL_M;
                let level = ground_light(d, height, reach_m) * power;
                let pixel = &mut self.pixels[(row * self.width + column) * 2 + channel];
                *pixel = pixel.saturating_add((level * 200.0) as u8);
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

    fn total(map: &LampMap, x: usize, z: usize) -> u32 {
        let i = (z * map.width + x) * 2;
        u32::from(map.pixels[i]) + u32::from(map.pixels[i + 1])
    }

    #[test]
    fn a_lamp_lights_the_road_in_front_of_it_and_crosses_borders() {
        let blocks = [BlockId { x: 0, z: 0 }, BlockId { x: -1, z: 0 }];
        let mut map = LampMap::new(&blocks);
        assert_eq!((map.width, map.height), (512, 256));
        assert_eq!(map.origin, (-256.0, 0.0));
        map.add(&lit_block(3.0, 100.0));
        // The arm points to -Z, so the brightest spot is that way.
        let under = total(&map, 256 + 3, 98);
        assert!(under > 190, "{under}");
        assert!(total(&map, 256 + 3, 106) < under);
        assert!(total(&map, 250, 98) > 0, "the next block stays dark");
        assert_eq!(total(&map, 256 + 60, 98), 0);
    }

    #[test]
    fn a_mast_lights_further_than_a_lamp() {
        let mut map = LampMap::new(&[BlockId { x: 0, z: 0 }]);
        let mut block = lit_block(100.0, 100.0);
        map.add(&block);
        assert_eq!(total(&map, 135, 98), 0);
        block.props[0].kind = PropKind::Mast;
        let mut tall = LampMap::new(&[block.id]);
        tall.add(&block);
        assert!(total(&tall, 135, 98) > 5, "{}", total(&tall, 135, 98));
    }

    #[test]
    fn neon_has_its_own_colour_and_is_left_out_of_the_map() {
        let mut block = lit_block(3.0, 100.0);
        block.props[0].kind = PropKind::Neon;
        block.props[0].scale = 4.0;
        let light = light_of(&block.props[0], (256.0, 0.0));
        assert_eq!(light, Some(([259.0, 0.0, 100.0], FIRST_NEON + 4)));
        let mut map = LampMap::new(&[block.id]);
        map.add(&block);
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
