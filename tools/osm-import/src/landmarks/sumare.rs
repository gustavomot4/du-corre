//! The masts of the television on the ridge of the Sumaré, which the whole west side
//! looks up to: OpenStreetMap has a point for each. The heights of two are in the map;
//! those of the others are estimated (docs/vila-madalena.md).

use dc_world::{BlockId, Shops};

use super::{Frame, Landmark, Model, RED_LAMP};
use crate::dressing::Trim;
use crate::geo::{P2, dist};
use crate::mesh::BlockBuilder;
use crate::osm::Osm;
use crate::terrain::Terrain;

/// Red and white in bands, in trim.gdshader.
const BANDS: u8 = 2;

/// A mast: its point in the map, how high it goes over the roof it stands on, how high
/// that is, and half of the width of its foot, m.
struct Known {
    id: i64,
    tall: f64,
    roof: f64,
    half: f64,
}

const KNOWN: [Known; 4] = [
    Known {
        id: 9_522_238_678,
        tall: 155.0,
        roof: 0.0,
        half: 7.6,
    },
    Known {
        id: 13_355_126_727,
        tall: 160.0,
        roof: 0.0,
        half: 8.2,
    },
    Known {
        id: 6_631_931_659,
        tall: 105.0,
        roof: 0.0,
        half: 5.6,
    },
    Known {
        id: 9_032_149_687,
        tall: 46.0,
        roof: 48.3,
        half: 3.0,
    },
];
/// Height and half width of the legs, as shares of the whole and of the foot, up to
/// where they meet; a thin lattice goes on from there.
const LEGS: [P2; 7] = [
    [0.0, 1.0],
    [0.12, 0.78],
    [0.25, 0.58],
    [0.38, 0.41],
    [0.50, 0.28],
    [0.61, 0.19],
    [0.70, 0.14],
];
const THIN: [P2; 3] = [[0.70, 0.14], [0.86, 0.075], [1.0, 0.015]];
const SIDES: [P2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

struct Mast {
    at: P2,
    foot: f64,
    tall: f64,
    half: f64,
}

pub struct Masts(Vec<Mast>);

impl Masts {
    pub fn find(osm: &Osm, terrain: &Terrain) -> Self {
        let map = terrain.bounds();
        let found = KNOWN.iter().filter_map(|k| {
            let at = osm.node(k.id)?.at;
            map.contains(at).then(|| Mast {
                at,
                foot: terrain.height(at) + k.roof,
                tall: k.tall,
                half: k.half,
            })
        });
        Self(found.collect())
    }

    /// Whether one of them has its legs there.
    pub fn stands_on(&self, p: P2) -> bool {
        self.0.iter().any(|m| dist(m.at, p) < m.half * 1.5 + 0.5)
    }

    pub fn emit(&self, id: BlockId, shops: &Shops, near: bool, block: &mut BlockBuilder) {
        for mast in &self.0 {
            if BlockId::containing(mast.at[0] as f32, mast.at[1] as f32) == id {
                let mut m = Model {
                    f: Frame {
                        corner: mast.at,
                        x: [1.0, 0.0],
                        z: [0.0, 1.0],
                        size: [0.0; 2],
                        y: mast.foot,
                    },
                    landmark: Landmark::Masts,
                    shops,
                    near,
                    finish: 0,
                    block,
                };
                m.tv_mast(mast.tall, mast.half);
            }
        }
    }
}

impl Model<'_> {
    fn tv_mast(&mut self, tall: f64, half: f64) {
        let red = self.trim(Trim::Paint, BANDS);
        let level = |[h, r]: P2| [h * tall, r * half];
        let at = |l: P2, k: usize| {
            let [h, r] = level(l);
            [r * SIDES[k % 4][0], h, r * SIDES[k % 4][1]]
        };
        for w in LEGS.windows(2) {
            let (low, high) = (w[0], w[1]);
            let thick = 0.10 + 0.024 * low[1] * half;
            for k in 0..4 {
                self.bar(at(low, k), at(high, k), thick, red);
                self.bar(at(high, k), at(high, k + 1), thick * 0.6, red);
                self.bar(at(low, k), at(high, k + 1), thick * 0.5, red);
                if self.near {
                    self.bar(at(low, k + 1), at(high, k), thick * 0.5, red);
                }
            }
        }
        let thin = THIN.map(level);
        self.lattice([0.0, 0.0], 0.0, &thin);
        let dark = self.trim(Trim::Metal, 0);
        for l in [LEGS[3], LEGS[5], THIN[0], THIN[1]] {
            let [h, r] = level(l);
            let r = r + 0.6;
            self.cuboid([-r, r], [h, h + 0.25], [-r, r], dark);
        }
        // Drums and panels of the transmitters, up on the thin part.
        let pale = self.trim(Trim::Paint, 0);
        for k in 0..5 {
            let h = tall * (0.72 + 0.026 * f64::from(k));
            let r = half * 0.13 + 0.35;
            for (dx, dz) in [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)] {
                let (x, z) = ([dx - 0.22, dx + 0.22], [dz - 0.22, dz + 0.22]);
                self.cuboid(x, [h, h + tall * 0.018], z, pale);
            }
        }
        let lamp = self.trim(Trim::Lamp, RED_LAMP);
        for l in [LEGS[3], THIN[0], THIN[2]] {
            let [h, r] = level(l);
            for s in [-1.0, 1.0] {
                let c = s * (r + 0.3);
                self.cuboid(
                    [c - 0.3, c + 0.3],
                    [h + 0.3, h + 0.9],
                    [c - 0.3, c + 0.3],
                    lamp,
                );
            }
        }
    }
}
