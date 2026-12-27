//! `fixtures.bin`: the few props the game needs of the whole city from the start.
//! Lamps for the light on the ground, traffic lights and bus stops for the
//! traffic. Without it every block would be read before the first car moves.

use crate::block::{Block, BlockId, Prop, PropKind};
use crate::codec::{DecodeError, Reader, Writer, unpack};

const MAGIC: &[u8; 4] = b"DCFX";
const VERSION: u32 = 1;
const HEAD: usize = 8;

/// Of each block, without its meshes. The blocks are in the order they came.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fixtures {
    pub blocks: Vec<Block>,
}

impl Fixtures {
    pub fn of<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> Self {
        let keep = |p: &&Prop| p.kind.is_fixture();
        let bare = |b: &Block| Block {
            id: b.id,
            meshes: Vec::new(),
            colliders: Vec::new(),
            props: b.props.iter().filter(keep).copied().collect(),
        };
        let blocks = blocks.into_iter().map(bare);
        Self {
            blocks: blocks.filter(|b| !b.props.is_empty()).collect(),
        }
    }

    pub fn count(&self, kind: PropKind) -> usize {
        let props = self.blocks.iter().flat_map(|b| &b.props);
        props.filter(|p| p.kind == kind).count()
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::new(MAGIC, VERSION);
        out.len(self.blocks.len());
        for block in &self.blocks {
            out.i32(block.id.x);
            out.i32(block.id.z);
            Prop::encode_all(&block.props, &mut out);
        }
        out.packed(HEAD)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let body = unpack(Reader::new(bytes, MAGIC, VERSION)?.rest())?;
        let mut input = Reader::raw(&body);
        let mut blocks = Vec::new();
        for _ in 0..input.len()? {
            blocks.push(Block {
                id: BlockId {
                    x: input.i32()?,
                    z: input.i32()?,
                },
                meshes: Vec::new(),
                colliders: Vec::new(),
                props: Prop::decode_all(&mut input)?,
            });
        }
        Ok(Self { blocks })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::BLANK;

    #[test]
    fn keeps_the_lamps_and_the_bus_stops_and_leaves_the_trees() {
        let prop = |kind| Prop {
            kind,
            position: [1.0, 2.0, 3.0],
            yaw: 0.5,
            scale: 1.0,
            labels: BLANK,
            phase: None,
        };
        let block = |x, kinds: &[PropKind]| Block {
            id: BlockId { x, z: -1 },
            meshes: Vec::new(),
            colliders: Vec::new(),
            props: kinds.iter().map(|k| prop(*k)).collect(),
        };
        let city = [
            block(0, &[PropKind::Tree, PropKind::StreetLight]),
            block(1, &[PropKind::Tree]),
            block(2, &[PropKind::BusStop, PropKind::Bench]),
        ];
        let fixtures = Fixtures::of(&city);
        let left: Vec<_> = fixtures.blocks.iter().map(|b| b.id.x).collect();
        assert_eq!(left, [0, 2]);
        assert_eq!(fixtures.count(PropKind::Tree), 0);
        assert_eq!(fixtures.count(PropKind::BusStop), 1);
        assert_eq!(Fixtures::decode(&fixtures.encode()), Ok(fixtures));
    }
}
