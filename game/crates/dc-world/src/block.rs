//! One 256 m square of the map: what to draw, what to hit and what to place.

use crate::codec::{DecodeError, Reader, Writer, unpack};
use crate::signals::Phase;

pub const BLOCK_SIZE_M: f32 = 256.0;

const MAGIC: &[u8; 4] = b"DCBK";
const VERSION: u32 = 9;
/// Bytes before the part that is compressed: mark, version and place.
const HEAD: usize = 16;
/// Finest steps kept: positions of a millimetre and of the pictures on them a
/// quarter of that, normals of a hundredth of a degree.
const PER_METRE: f32 = 1024.0;
const PER_UV: f32 = 4096.0;
const PER_NORMAL: f32 = 16_384.0;

/// Block (x, z) covers `[x, x + 1) × 256 m` east and `[z, z + 1) × 256 m` south.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId {
    pub x: i32,
    pub z: i32,
}

impl BlockId {
    pub fn containing(x_m: f32, z_m: f32) -> Self {
        Self {
            x: (x_m / BLOCK_SIZE_M).floor() as i32,
            z: (z_m / BLOCK_SIZE_M).floor() as i32,
        }
    }

    /// North-west corner in the world, metres (x, z).
    pub fn origin(self) -> (f32, f32) {
        (self.x as f32 * BLOCK_SIZE_M, self.z as f32 * BLOCK_SIZE_M)
    }

    /// `3_-2`, as in the file names.
    pub fn name(self) -> String {
        format!("{}_{}", self.x, self.z)
    }
}

/// What a triangle is made of. Picks the material, and for colliders the grip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Surface {
    Asphalt = 0,
    Cobble = 1,
    Sidewalk = 2,
    Kerb = 3,
    /// Lots and courtyards between the buildings.
    Lot = 4,
    Grass = 5,
    Water = 6,
    /// Painted lines, a couple of centimetres above the road.
    Marking = 7,
    Facade = 8,
    Roof = 9,
    /// Sides and railings of bridges, retaining walls.
    Concrete = 10,
    /// What sticks out of the walls: balconies, ledges, awnings, yard walls.
    Trim = 11,
    /// Railings and fences, seen through.
    Bars = 12,
    /// Cables between the poles.
    Wire = 13,
    /// What stands in the autodrome, by venue.gdshader.
    Venue = 14,
}

impl Surface {
    pub const ALL: [Self; 15] = [
        Self::Asphalt,
        Self::Cobble,
        Self::Sidewalk,
        Self::Kerb,
        Self::Lot,
        Self::Grass,
        Self::Water,
        Self::Marking,
        Self::Facade,
        Self::Roof,
        Self::Concrete,
        Self::Trim,
        Self::Bars,
        Self::Wire,
        Self::Venue,
    ];

    fn from_u8(v: u8) -> Result<Self, DecodeError> {
        Self::ALL
            .get(usize::from(v))
            .copied()
            .ok_or(DecodeError::Invalid("surface"))
    }

    /// Grip relative to dry asphalt.
    pub fn grip(self) -> f32 {
        match self {
            Self::Cobble => 0.82,
            Self::Grass => 0.55,
            Self::Water => 0.4,
            Self::Sidewalk | Self::Lot => 0.92,
            _ => 1.0,
        }
    }

    /// How rough it feels, 0 (smooth) to 1 (dirt track).
    pub fn roughness(self) -> f32 {
        match self {
            Self::Cobble => 0.55,
            Self::Grass => 0.7,
            Self::Lot => 0.25,
            Self::Sidewalk => 0.2,
            _ => 0.0,
        }
    }
}

/// Triangles of one surface. Positions are relative to the block's corner
/// (x, z), with y in the world. Front faces wind clockwise, as in Godot.
///
/// UVs and colours tell the shaders what each piece is, and are documented where
/// they are written, in `osm-import`: `paving` for the ground, `buildings` for
/// walls and roofs, `dressing` for what sticks out of them. Only `Marking` has a
/// colour in its colour.
///
/// A shop front is a quad of `Facade` with 64 in the green of its colour. Its blue
/// is the cell of its name in `Shops::names`, or the index of its brand in
/// `Shops::brands` when green also has 16.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub surface: Surface,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[u8; 4]>,
    pub indices: Vec<u32>,
}

/// Triangles to hit, one per surface with its own grip.
#[derive(Debug, Clone, PartialEq)]
pub struct Collider {
    pub surface: Surface,
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PropKind {
    Tree = 0,
    StreetLight = 1,
    TrafficLight = 2,
    Pole = 3,
    BusStop = 4,
    /// A lamp in a ceiling: `position` is the light itself.
    Downlight = 5,
    /// A litter bin on a post of its own.
    Bin = 6,
    /// Rubbish bags waiting for the lorry.
    Bags = 7,
    /// A traffic sign, facing who arrives.
    Sign = 8,
    /// A public telephone under its shell, open towards -Z.
    Phone = 9,
    Cone = 10,
    /// A folding table of a bar with its stools and bottles.
    Table = 11,
    /// What a neon sign sheds on the street: `position` is the light itself and
    /// `scale` the colour, as in `facade.gdshader`. It has no shape of its own.
    Neon = 12,
    /// Slats on iron feet, 1.7 m long; one sits looking at -Z.
    Bench = 13,
    /// What a street seller spreads on the ground, 1.9 by 1.1 m.
    Cloth = 14,
    /// The low lamp of a park.
    GardenLamp = 15,
    /// A tree of the forest or of a lawn, without the square of soil that street
    /// trees have.
    Grove = 16,
    /// What grows below them. Nothing a car or a person would notice.
    Bush = 17,
    /// The names of two streets at their corner; `names::NamePlates` in the
    /// labels says which and how they turn.
    NamePost = 18,
    /// A bus stop where there is no room for the shelter: a board on a post, its
    /// two faces along the street.
    BusTotem = 19,
    /// The street lamp of Liberdade: paper lanterns on a red post.
    Lantern = 20,
    /// A Japanese gate over the whole street, its pillars `GATE_HALF_M` to each
    /// side at scale 1.
    Gate = 21,
    /// Two metres of the black railing of Avenida Paulista, along its X.
    Railing = 22,
    /// The mast in the middle of the cycle track, with a crown of lamps.
    Mast = 23,
    /// The black column of the avenue: the lights of a junction and the name of
    /// the street there, an index of `names::NameTable` in the first label.
    Column = 24,
    /// The steel lamp post of the avenue's sidewalks.
    AvenueLight = 25,
    /// The black iron post of the old centre, with one globe.
    OldLamp = 26,
    /// The tall one of its squares and avenues, with three.
    TripleLamp = 27,
    /// An imperial palm: a grey column with a small crown.
    Palm = 28,
}

/// From the middle of a gate to each of its pillars, m.
pub const GATE_HALF_M: f32 = 5.5;

/// Something light enough for a car to send flying.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loose {
    pub radius_m: f32,
    pub height_m: f32,
    pub mass_kg: f32,
}

/// An upright post a car stops against, around the prop's own axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Post {
    pub x: f32,
    pub z: f32,
    pub radius_m: f32,
    pub height_m: f32,
}

const fn post(x: f32, z: f32, radius_m: f32, height_m: f32) -> Post {
    Post {
        x,
        z,
        radius_m,
        height_m,
    }
}

impl PropKind {
    pub const ALL: [Self; 29] = [
        Self::Tree,
        Self::StreetLight,
        Self::TrafficLight,
        Self::Pole,
        Self::BusStop,
        Self::Downlight,
        Self::Bin,
        Self::Bags,
        Self::Sign,
        Self::Phone,
        Self::Cone,
        Self::Table,
        Self::Neon,
        Self::Bench,
        Self::Cloth,
        Self::GardenLamp,
        Self::Grove,
        Self::Bush,
        Self::NamePost,
        Self::BusTotem,
        Self::Lantern,
        Self::Gate,
        Self::Railing,
        Self::Mast,
        Self::Column,
        Self::AvenueLight,
        Self::OldLamp,
        Self::TripleLamp,
        Self::Palm,
    ];

    /// Nothing to draw or to bump into: only light.
    pub fn is_shapeless(self) -> bool {
        self == Self::Neon
    }

    /// Seen from afar at night, so distant blocks keep it.
    pub fn is_light(self) -> bool {
        matches!(
            self,
            Self::StreetLight
                | Self::TrafficLight
                | Self::Downlight
                | Self::Neon
                | Self::GardenLamp
                | Self::Lantern
                | Self::Mast
                | Self::Column
                | Self::AvenueLight
                | Self::OldLamp
                | Self::TripleLamp
        )
    }

    /// Stops the traffic: its phase says when.
    pub fn is_signal(self) -> bool {
        matches!(self, Self::TrafficLight | Self::Column)
    }

    /// What the game knows of the whole city from the start; see `Fixtures`.
    pub fn is_fixture(self) -> bool {
        self.is_light() || matches!(self, Self::BusStop | Self::BusTotem)
    }

    /// What flies when a car hits it, and how heavy it is.
    pub fn loose(self) -> Option<Loose> {
        let (radius_m, height_m, mass_kg) = match self {
            Self::Bin => (0.22, 1.1, 9.0),
            Self::Bags => (0.42, 0.5, 14.0),
            Self::Sign => (0.12, 2.75, 14.0),
            // Below 3 m, or it would fall like a lamp post.
            Self::NamePost => (0.1, 2.95, 14.0),
            Self::Phone => (0.36, 2.05, 38.0),
            Self::Cone => (0.2, 0.7, 3.0),
            Self::Table => (0.55, 0.8, 16.0),
            Self::BusTotem => (0.12, 2.9, 42.0),
            _ => return None,
        };
        Some(Loose {
            radius_m,
            height_m,
            mass_kg,
        })
    }

    /// Whether it is made of leaves, which the graphics card draws the slowest.
    pub fn is_green(self) -> bool {
        matches!(self, Self::Tree | Self::Grove | Self::Bush | Self::Palm)
    }

    /// Steel posts give way to a car faster than [`BREAKS_MPS`]: they come off at
    /// the foot and fly like everything else.
    pub fn breaks(self) -> Option<Loose> {
        let (radius_m, height_m, mass_kg) = match self {
            Self::StreetLight => (0.1, 8.2, 62.0),
            Self::TrafficLight => (0.09, 5.2, 55.0),
            Self::GardenLamp => (0.07, 3.6, 30.0),
            Self::Lantern => (0.09, 6.4, 58.0),
            // Its rails reach further than its post.
            Self::Railing => (0.5, 1.1, 24.0),
            Self::Column => (0.2, 7.6, 90.0),
            Self::AvenueLight => (0.09, 7.5, 60.0),
            Self::OldLamp => (0.1, 4.6, 74.0),
            Self::TripleLamp => (0.12, 7.2, 120.0),
            _ => return None,
        };
        Some(Loose {
            radius_m,
            height_m,
            mass_kg,
        })
    }

    /// What does not move when a car hits it, or only when it goes fast; see
    /// [`PropKind::breaks`].
    pub fn posts(self) -> &'static [Post] {
        const TREE: [Post; 1] = [post(0.0, 0.0, 0.2, 2.8)];
        const TRUNK: [Post; 1] = [post(0.0, 0.0, 0.24, 4.0)];
        const LIGHT: [Post; 1] = [post(0.0, 0.0, 0.1, 6.0)];
        const SIGNAL: [Post; 1] = [post(0.0, 0.0, 0.085, 5.0)];
        const POLE: [Post; 1] = [post(0.0, 0.0, 0.17, 6.0)];
        const GARDEN: [Post; 1] = [post(0.0, 0.0, 0.06, 3.5)];
        const BENCH: [Post; 2] = [post(-0.6, 0.0, 0.2, 0.5), post(0.6, 0.0, 0.2, 0.5)];
        const SHELTER: [Post; 2] = [post(-1.7, 0.35, 0.07, 2.5), post(1.7, 0.35, 0.07, 2.5)];
        const RAIL: [Post; 1] = [post(0.0, 0.0, 0.05, 1.1)];
        const MAST: [Post; 1] = [post(0.0, 0.0, 0.24, 8.0)];
        const PALM: [Post; 1] = [post(0.0, 0.0, 0.3, 9.0)];
        const COLUMN: [Post; 1] = [post(0.0, 0.0, 0.2, 6.0)];
        const GATE: [Post; 2] = [
            post(-GATE_HALF_M, 0.0, 0.42, 7.0),
            post(GATE_HALF_M, 0.0, 0.42, 7.0),
        ];
        match self {
            Self::Tree => &TREE,
            Self::Grove => &TRUNK,
            Self::StreetLight
            | Self::Lantern
            | Self::AvenueLight
            | Self::OldLamp
            | Self::TripleLamp => &LIGHT,
            Self::Palm => &PALM,
            Self::Railing => &RAIL,
            Self::Mast => &MAST,
            Self::Column => &COLUMN,
            Self::Gate => &GATE,
            Self::TrafficLight => &SIGNAL,
            Self::Pole => &POLE,
            Self::BusStop => &SHELTER,
            Self::Bench => &BENCH,
            Self::GardenLamp => &GARDEN,
            _ => &[],
        }
    }
}

/// Slower than this a steel post stops the car, m/s.
pub const BREAKS_MPS: f32 = 7.0;

/// Something repeated many times and drawn as instances. `yaw` turns around +Y
/// from -Z, positive to the left, as in `dc_core::frame`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prop {
    pub kind: PropKind,
    /// Relative to the block's corner, like the meshes.
    pub position: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
    /// What is written on it. Signs: a `names::Face` first. Name posts:
    /// `names::NamePlates`. `NO_LABEL` where there is nothing.
    pub labels: [u16; 2],
    /// Traffic lights: when they turn.
    pub phase: Option<Phase>,
}

pub const NO_LABEL: u16 = 0xFFFF;
/// Of a railing that climbs a metre each metre, in its label.
const SLOPE_ONE: f32 = 1e4;
/// Of a prop with nothing written on it.
pub const BLANK: [u16; 2] = [NO_LABEL; 2];

impl Prop {
    /// A repeatable number from where it stands, to choose how it looks.
    pub fn dice(&self) -> u32 {
        let [x, _, z] = self.position;
        let h = x.to_bits().wrapping_mul(0x9E37_79B1) ^ z.to_bits().rotate_left(15);
        let h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
        h ^ (h >> 13)
    }

    /// Which of the `of` meshes of its kind this one is.
    pub fn variant(&self, of: usize) -> usize {
        // Palms, the last of the forest trees, are the rare ones.
        const GROVE: [usize; 7] = [0, 1, 0, 1, 0, 1, 2];
        let dice = self.dice() as usize;
        match self.kind {
            PropKind::Grove => GROVE[dice % GROVE.len()].min(of - 1),
            _ => dice % of,
        }
    }

    /// How much a piece of railing climbs along its X, metres each metre.
    pub fn slope(&self) -> f32 {
        f32::from(self.labels[0].cast_signed()) / SLOPE_ONE
    }

    /// The labels of a piece of railing that climbs like that.
    pub fn sloping(slope: f32) -> [u16; 2] {
        let steps = (slope * SLOPE_ONE).round().clamp(-3e4, 3e4) as i16;
        [steps.cast_unsigned(), NO_LABEL]
    }

    pub(crate) fn encode_all(props: &[Self], out: &mut Writer) {
        out.len(props.len());
        for prop in props {
            out.u8(prop.kind as u8);
            for v in prop.position {
                out.f32(v);
            }
            out.f32(prop.yaw);
            out.f32(prop.scale);
            for label in prop.labels {
                out.u16(label);
            }
            Phase::encode(prop.phase.as_ref(), out);
        }
    }

    pub(crate) fn decode_all(input: &mut Reader) -> Result<Vec<Self>, DecodeError> {
        let mut props = Vec::new();
        for _ in 0..input.len()? {
            let kind = PropKind::ALL
                .get(usize::from(input.u8()?))
                .copied()
                .ok_or(DecodeError::Invalid("prop kind"))?;
            props.push(Self {
                kind,
                position: [input.f32()?, input.f32()?, input.f32()?],
                yaw: input.f32()?,
                scale: input.f32()?,
                labels: [input.u16()?, input.u16()?],
                phase: Phase::decode(input)?,
            });
        }
        Ok(props)
    }

    /// The labels as the four numbers of 0 to 1 a shader gets for each instance:
    /// low and high byte of the first, then of the second.
    pub fn for_plate(&self) -> [f32; 4] {
        let [a, b] = self.labels.map(u16::to_le_bytes);
        [a[0], a[1], b[0], b[1]].map(|v| f32::from(v) / 255.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub id: BlockId,
    pub meshes: Vec<Mesh>,
    pub colliders: Vec<Collider>,
    pub props: Vec<Prop>,
}

impl Block {
    /// Moves everything to where the file will have it, for whoever checks a
    /// block before writing it.
    pub fn snap(&mut self) {
        fn steps<const N: usize>(items: &mut [[f32; N]], per_unit: f32) {
            for v in items.as_flattened_mut() {
                *v = (*v * per_unit).round() / per_unit;
            }
        }
        for mesh in &mut self.meshes {
            steps(&mut mesh.positions, PER_METRE);
            steps(&mut mesh.normals, PER_NORMAL);
            steps(&mut mesh.uvs, PER_UV);
        }
        for collider in &mut self.colliders {
            steps(&mut collider.positions, PER_METRE);
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::new(MAGIC, VERSION);
        out.i32(self.id.x);
        out.i32(self.id.z);
        out.len(self.meshes.len());
        for mesh in &self.meshes {
            out.u8(mesh.surface as u8);
            out.vertices(&mesh.positions, PER_METRE);
            out.vertices(&mesh.normals, PER_NORMAL);
            out.vertices(&mesh.uvs, PER_UV);
            out.colors(&mesh.colors);
            out.triangles(&mesh.indices);
        }
        out.len(self.colliders.len());
        for collider in &self.colliders {
            out.u8(collider.surface as u8);
            out.vertices(&collider.positions, PER_METRE);
            out.triangles(&collider.indices);
        }
        Prop::encode_all(&self.props, &mut out);
        out.packed(HEAD)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Reader::new(bytes, MAGIC, VERSION)?;
        let id = BlockId {
            x: input.i32()?,
            z: input.i32()?,
        };
        let body = unpack(input.rest())?;
        let mut input = Reader::raw(&body);
        let mut meshes = Vec::new();
        for _ in 0..input.len()? {
            let surface = Surface::from_u8(input.u8()?)?;
            let positions = input.vertices::<3>(PER_METRE)?;
            let normals = input.vertices::<3>(PER_NORMAL)?;
            let uvs = input.vertices::<2>(PER_UV)?;
            let colors = input.colors()?;
            let n = positions.len();
            if normals.len() != n || uvs.len() != n || colors.len() != n {
                return Err(DecodeError::Invalid("vertex count"));
            }
            let indices = input.triangles(n)?;
            meshes.push(Mesh {
                surface,
                positions,
                normals,
                uvs,
                colors,
                indices,
            });
        }
        let mut colliders = Vec::new();
        for _ in 0..input.len()? {
            let surface = Surface::from_u8(input.u8()?)?;
            let positions = input.vertices::<3>(PER_METRE)?;
            let indices = input.triangles(positions.len())?;
            colliders.push(Collider {
                surface,
                positions,
                indices,
            });
        }
        let props = Prop::decode_all(&mut input)?;
        Ok(Self {
            id,
            meshes,
            colliders,
            props,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signals::Timing;

    fn sample() -> Block {
        Block {
            id: BlockId { x: 3, z: -2 },
            meshes: vec![Mesh {
                surface: Surface::Facade,
                positions: vec![[0.0, 1.0, 2.0], [3.0, 4.0, 5.0], [6.0, 7.0, 8.0]],
                normals: vec![[0.0, 1.0, 0.0]; 3],
                uvs: vec![[0.5, 0.25]; 3],
                colors: vec![[1, 2, 3, 255]; 3],
                indices: vec![0, 1, 2],
            }],
            colliders: vec![Collider {
                surface: Surface::Cobble,
                positions: vec![[0.0; 3]; 3],
                indices: vec![2, 1, 0],
            }],
            props: vec![Prop {
                kind: PropKind::TrafficLight,
                position: [1.0, 2.0, 3.0],
                yaw: -1.5,
                scale: 1.1,
                labels: [7, 0x1234],
                phase: Some(Phase {
                    timing: Timing {
                        cycle_s: 60,
                        lead_s: 7,
                        first_s: 34,
                        seed: 3,
                        sleeps: false,
                    },
                    second: true,
                }),
            }],
        }
    }

    #[test]
    fn a_railing_keeps_its_slope() {
        let mut rail = sample().props[0];
        for slope in [0.0, 0.08, -0.31] {
            rail.labels = Prop::sloping(slope);
            assert!((rail.slope() - slope).abs() < 1e-4, "{slope}");
        }
        rail.labels = BLANK;
        assert!(rail.slope().abs() < 1e-3);
    }

    #[test]
    fn survives_a_round_trip() {
        assert_eq!(Block::decode(&sample().encode()), Ok(sample()));
    }

    #[test]
    fn a_snapped_block_is_the_one_in_the_file() {
        let mut block = sample();
        block.meshes[0].positions[1] = [0.123_456, 9.876_543, -3.3];
        block.meshes[0].normals[0] = [0.577_35, 0.577_35, 0.577_35];
        block.colliders[0].positions[2] = [255.999_9, 1.0 / 3.0, 0.1];
        let file = Block::decode(&block.encode());
        assert_ne!(file, Ok(block.clone()));
        block.snap();
        assert_eq!(file, Ok(block));
    }

    #[test]
    fn a_map_of_before_the_labels_asks_to_be_made_again() {
        let mut old = sample().encode();
        old[4] = 7;
        let error = Block::decode(&old);
        assert_eq!(error, Err(DecodeError::Version(7)));
        let text = error.map_or_else(|e| e.to_string(), |_| String::new());
        assert!(text.contains("rebuild the map"), "{text}");
    }

    #[test]
    fn a_shader_gets_the_labels_back_whole() {
        for labels in [[0, 1], [300, 2047], BLANK] {
            let prop = Prop {
                labels,
                ..sample().props[0]
            };
            let bytes = prop.for_plate().map(|v| (v * 255.0).round() as u16);
            let back = [bytes[0] | bytes[1] << 8, bytes[2] | bytes[3] << 8];
            assert_eq!(back, labels);
        }
    }

    #[test]
    fn a_prop_stands_firm_or_flies_but_never_both() {
        for (index, kind) in PropKind::ALL.into_iter().enumerate() {
            assert_eq!(kind as usize, index);
            assert!(
                kind.loose().is_none() || kind.posts().is_empty(),
                "{kind:?}"
            );
            // Whatever gives light stays where it is until its post breaks.
            assert!(!(kind.is_light() && kind.loose().is_some()), "{kind:?}");
            assert!(
                kind.breaks().is_none() || kind.posts().len() == 1,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn refuses_foreign_cut_and_inconsistent_files() {
        let good = sample().encode();
        assert_eq!(Block::decode(b"PNG!0000"), Err(DecodeError::Magic));
        for cut in [3, 7, 20, good.len() - 1] {
            assert!(Block::decode(&good[..cut]).is_err(), "cut at {cut}");
        }
        let mut old = good.clone();
        old[4] = 99;
        assert_eq!(Block::decode(&old), Err(DecodeError::Version(99)));
        let mut wild = sample();
        wild.meshes[0].indices[1] = 77;
        assert_eq!(
            Block::decode(&wild.encode()),
            Err(DecodeError::Invalid("triangle"))
        );
    }

    #[test]
    fn blocks_cover_the_plane_without_gaps() {
        assert_eq!(BlockId::containing(0.0, 0.0), BlockId { x: 0, z: 0 });
        assert_eq!(BlockId::containing(-0.1, 256.0), BlockId { x: -1, z: 1 });
        assert_eq!(BlockId { x: -1, z: 1 }.origin(), (-256.0, 256.0));
        assert_eq!(BlockId { x: 3, z: -2 }.name(), "3_-2");
    }
}
