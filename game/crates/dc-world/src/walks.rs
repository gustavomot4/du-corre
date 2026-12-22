//! Where people walk: lines along the sidewalks and the painted crossings that
//! join them.

use crate::codec::{DecodeError, Reader, Writer};

const MAGIC: &[u8; 4] = b"DCWK";
const VERSION: u32 = 2;

/// A line with half a metre of clear pavement on each side.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    /// On the pavement, world frame. A closed line repeats its first point.
    pub points: Vec<[f32; 3]>,
    /// From the kerb, m. Lines side by side differ in this.
    pub kerb_m: f32,
}

/// A painted crossing over one carriageway.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// On the pavement at each side, a step away from the kerb.
    pub ends: [[f32; 3]; 2],
    /// Half the length of the bars, m.
    pub half_width_m: f32,
    /// With traffic lights, the half of their cycle in which cars go: false
    /// is the first.
    pub cars_second: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WalkMap {
    pub walks: Vec<Walk>,
    pub crossings: Vec<Crossing>,
    /// Along the streets that are full of people at night, x and z.
    pub lively: Vec<[f32; 2]>,
}

impl WalkMap {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::new(MAGIC, VERSION);
        out.len(self.walks.len());
        for walk in &self.walks {
            out.f32(walk.kerb_m);
            out.floats(&walk.points);
        }
        out.len(self.crossings.len());
        for crossing in &self.crossings {
            for v in crossing.ends.as_flattened() {
                out.f32(*v);
            }
            out.f32(crossing.half_width_m);
            out.u8(match crossing.cars_second {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            });
        }
        out.floats(&self.lively);
        out.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Reader::new(bytes, MAGIC, VERSION)?;
        let mut map = Self::default();
        for _ in 0..input.len()? {
            let kerb_m = input.f32()?;
            let points = input.floats::<3>()?;
            if points.len() < 2 {
                return Err(DecodeError::Invalid("walk"));
            }
            map.walks.push(Walk { points, kerb_m });
        }
        for _ in 0..input.len()? {
            let mut ends = [[0.0; 3]; 2];
            for v in ends.as_flattened_mut() {
                *v = input.f32()?;
            }
            map.crossings.push(Crossing {
                ends,
                half_width_m: input.f32()?,
                cars_second: match input.u8()? {
                    0 => None,
                    1 => Some(false),
                    2 => Some(true),
                    _ => return Err(DecodeError::Invalid("crossing")),
                },
            });
        }
        map.lively = input.floats::<2>()?;
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_a_round_trip() {
        let crossing = |cars_second| Crossing {
            ends: [[0.0, 1.0, 2.0], [9.0, 1.5, 2.0]],
            half_width_m: 2.0,
            cars_second,
        };
        let map = WalkMap {
            walks: vec![Walk {
                points: vec![[0.0, 1.0, 2.0], [3.0, 4.0, 5.0], [0.0, 1.0, 2.0]],
                kerb_m: 2.05,
            }],
            crossings: vec![crossing(None), crossing(Some(false)), crossing(Some(true))],
            lively: vec![[4.0, 5.0], [6.0, 7.0]],
        };
        assert_eq!(WalkMap::decode(&map.encode()), Ok(map.clone()));
        let bytes = map.encode();
        assert!(WalkMap::decode(&bytes[..bytes.len() - 1]).is_err());
    }
}
