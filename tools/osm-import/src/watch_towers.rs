//! The two towers at the southern end of the Ponte das Bandeiras, from 1942: white
//! and slender, each on its low house, made to watch the races on the river. The
//! height is taken from photographs.

use dc_world::BlockId;

use crate::autodrome::kit::{Built, Kit, Part, Spot, Tone, look};
use crate::geo::{P2, Region, dist};
use crate::mesh::BlockBuilder;
use crate::quercia::Open;
use crate::sambadrome::shapes::Site;
use crate::terrain::Terrain;

/// Where each stands, and the way from the tower along its house.
const TOWERS: [(P2, P2); 2] = [
    ([2592.2, -4638.8], [0.9972, 0.0748]),
    ([2658.4, -4634.1], [-0.9972, -0.0748]),
];
const HOUSE_M: [f64; 3] = [18.4, 7.2, 3.9];
const HALF_M: f64 = 2.1;
const TALL_M: f64 = 26.0;

pub struct Towers(Built);

impl Towers {
    pub fn build(region: Region, terrain: &Terrain) -> Option<Self> {
        let [x, z] = TOWERS[0].0;
        if !region.has(BlockId::containing(x as f32, z as f32)) {
            return None;
        }
        let mut kit = Kit::new(terrain, &Open);
        for (at, ahead) in TOWERS {
            let y = terrain.height(at);
            tower(&mut Site {
                kit: &mut kit,
                spot: Spot { at, y, ahead },
            });
        }
        Some(Self(kit.finish()))
    }

    pub fn emit(&self, id: BlockId, near: bool, block: &mut BlockBuilder) {
        if near {
            self.0.emit(id, block);
        } else {
            self.0.emit_far(id, block);
        }
    }
}

/// Whether something of the street would stand in one.
pub fn stands_on(p: P2) -> bool {
    TOWERS.iter().any(|(at, ahead)| {
        let far = [at[0] + ahead[0] * 12.0, at[1] + ahead[1] * 12.0];
        let half = [at[0] + ahead[0] * 6.0, at[1] + ahead[1] * 6.0];
        [*at, half, far].iter().any(|q| dist(p, *q) < 5.4)
    })
}

fn tower(site: &mut Site) {
    let white = look(Part::Paint, 0, Tone::White);
    let bright = look(Part::Paint, 0, Tone::Bright);
    let dark = look(Part::Glazing, 0, Tone::Black);
    let [long, deep, low] = HOUSE_M;
    let start = -HALF_M - 0.4;
    site.kit.far = true;
    site.block(
        [start, start + long],
        [-deep / 2.0, deep / 2.0],
        [-1.0, low],
        white,
    );
    site.block(
        [start - 0.2, start + long + 0.2],
        [-deep / 2.0 - 0.2, deep / 2.0 + 0.2],
        [low, low + 0.3],
        bright,
    );
    let crown = TALL_M - 4.2;
    site.block([-HALF_M, HALF_M], [-HALF_M, HALF_M], [low, crown], white);
    // The open room at the top, and its flat roof.
    let post = HALF_M - 0.42;
    for u in [-post, post] {
        for v in [-post, post] {
            let (a, b) = ([u - 0.42, u + 0.42], [v - 0.42, v + 0.42]);
            site.block(a, b, [crown, TALL_M - 0.7], white);
        }
    }
    let inner = HALF_M - 0.5;
    site.block(
        [-inner, inner],
        [-inner, inner],
        [crown, crown + 1.1],
        white,
    );
    let roof = HALF_M + 0.25;
    site.block([-roof, roof], [-roof, roof], [TALL_M - 0.7, TALL_M], bright);
    site.kit.far = false;
    // Edges that stand out, and a window on each landing.
    for u in [-HALF_M, HALF_M] {
        for v in [-HALF_M, HALF_M] {
            let (a, b) = ([u - 0.16, u + 0.16], [v - 0.16, v + 0.16]);
            site.block(a, b, [low, crown], bright);
        }
    }
    let mut w = low + 2.0;
    while w < crown - 1.8 {
        for side in [-HALF_M, HALF_M] {
            let out = if side < 0.0 {
                [side - 0.04, side]
            } else {
                [side, side + 0.04]
            };
            site.block([-0.4, 0.4], out, [w, w + 1.2], dark);
            site.block(out, [-0.4, 0.4], [w, w + 1.2], dark);
        }
        w += 3.1;
    }
    let door = look(Part::Shutter, 0, Tone::Teal);
    for k in 0..4 {
        let u = 4.0 + f64::from(k) * 3.4;
        for side in [-1.0, 1.0] {
            let v = side * deep / 2.0;
            let out = [v.min(v + side * 0.05), v.max(v + side * 0.05)];
            let (look, high) = if k == 1 { (door, 2.3) } else { (dark, 2.5) };
            let foot = if k == 1 { 0.05 } else { 1.1 };
            site.block([u, u + 1.3], out, [foot, high], look);
        }
    }
    let ends = [start, start + long];
    for v in [-deep / 2.0, deep / 2.0] {
        site.stop([ends[0], v], [ends[1], v], 5.0);
    }
    for u in ends {
        site.stop([u, -deep / 2.0], [u, deep / 2.0], 5.0);
    }
}
