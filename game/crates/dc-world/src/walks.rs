//! Where people walk: lines along the sidewalks and the painted crossings that
//! join them.

use crate::codec::{DecodeError, Reader, Writer};
use crate::signals::Phase;

const MAGIC: &[u8; 4] = b"DCWK";
const VERSION: u32 = 3;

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
    /// With traffic lights, the one the cars have.
    pub cars: Option<Phase>,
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
            Phase::encode(crossing.cars.as_ref(), &mut out);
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
                cars: Phase::decode(&mut input)?,
            });
        }
        map.lively = input.floats::<2>()?;
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signals::Timing;

    #[test]
    fn survives_a_round_trip() {
        let light = |second| Phase {
            timing: Timing {
                cycle_s: 44,
                lead_s: 0,
                first_s: 22,
                seed: 1,
                sleeps: true,
            },
            second,
        };
        let crossing = |cars| Crossing {
            ends: [[0.0, 1.0, 2.0], [9.0, 1.5, 2.0]],
            half_width_m: 2.0,
            cars,
        };
        let map = WalkMap {
            walks: vec![Walk {
                points: vec![[0.0, 1.0, 2.0], [3.0, 4.0, 5.0], [0.0, 1.0, 2.0]],
                kerb_m: 2.05,
            }],
            crossings: vec![
                crossing(None),
                crossing(Some(light(false))),
                crossing(Some(light(true))),
            ],
            lively: vec![[4.0, 5.0], [6.0, 7.0]],
        };
        assert_eq!(WalkMap::decode(&map.encode()), Ok(map.clone()));
        let bytes = map.encode();
        assert!(WalkMap::decode(&bytes[..bytes.len() - 1]).is_err());
    }
}
