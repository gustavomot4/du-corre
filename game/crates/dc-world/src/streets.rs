//! Street centrelines with names and widths: the HUD map, routes for the
//! autopilot and, later, traffic.

use crate::codec::{DecodeError, Reader, Writer};

const MAGIC: &[u8; 4] = b"DCST";
const VERSION: u32 = 1;

/// Ordered from the widest role to the narrowest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum StreetClass {
    Trunk = 0,
    Primary = 1,
    Secondary = 2,
    Tertiary = 3,
    Residential = 4,
    Service = 5,
}

impl StreetClass {
    pub const ALL: [Self; 6] = [
        Self::Trunk,
        Self::Primary,
        Self::Secondary,
        Self::Tertiary,
        Self::Residential,
        Self::Service,
    ];
}

/// A stretch of street between two junctions. Streets sharing a node index
/// meet there.
#[derive(Debug, Clone, PartialEq)]
pub struct Street {
    pub name: String,
    pub class: StreetClass,
    /// Carriageway, kerb to kerb, m.
    pub width_m: f32,
    /// Traffic only runs from the first point to the last.
    pub one_way: bool,
    pub start_node: u32,
    pub end_node: u32,
    /// Centreline on the road surface, world frame.
    pub points: Vec<[f32; 3]>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreetGraph {
    pub streets: Vec<Street>,
}

impl StreetGraph {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::new(MAGIC, VERSION);
        out.len(self.streets.len());
        for street in &self.streets {
            out.text(&street.name);
            out.u8(street.class as u8);
            out.f32(street.width_m);
            out.u8(u8::from(street.one_way));
            out.u32(street.start_node);
            out.u32(street.end_node);
            out.floats(&street.points);
        }
        out.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Reader::new(bytes, MAGIC, VERSION)?;
        let mut streets = Vec::new();
        for _ in 0..input.len()? {
            streets.push(Street {
                name: input.text()?,
                class: StreetClass::ALL
                    .get(usize::from(input.u8()?))
                    .copied()
                    .ok_or(DecodeError::Invalid("street class"))?,
                width_m: input.f32()?,
                one_way: input.u8()? != 0,
                start_node: input.u32()?,
                end_node: input.u32()?,
                points: input.floats::<3>()?,
            });
        }
        Ok(Self { streets })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip_with_accents() {
        let graph = StreetGraph {
            streets: vec![Street {
                name: "Rua da Consolação".to_owned(),
                class: StreetClass::Secondary,
                width_m: 11.5,
                one_way: true,
                start_node: 4,
                end_node: 9,
                points: vec![[0.0, 1.0, 2.0], [3.0, 4.0, 5.0]],
            }],
        };
        assert_eq!(StreetGraph::decode(&graph.encode()), Ok(graph));
    }
}
