//! What goes on in the streets besides walking: queues, tables, music, bicycles
//! and the cars people bring to be looked at.

use crate::codec::{DecodeError, Reader, Writer};
use crate::moment::Moment;
use crate::signals::Phase;

const MAGIC: &[u8; 4] = b"DCLF";
const VERSION: u32 = 3;

/// Part of the day something happens in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum When {
    Always = 0,
    Day = 1,
    Night = 2,
    /// Saturday and Sunday in the light.
    DayOff = 3,
    /// From Friday evening to Sunday night, when the bars are full.
    Party = 4,
}

impl When {
    pub fn is_now(self, now: &Moment) -> bool {
        match self {
            Self::Always => true,
            Self::Day => !now.night,
            Self::Night => now.night,
            Self::DayOff => now.is_day_off(),
            Self::Party => now.is_party(),
        }
    }

    fn decode(input: &mut Reader) -> Result<Self, DecodeError> {
        match input.u8()? {
            0 => Ok(Self::Always),
            1 => Ok(Self::Day),
            2 => Ok(Self::Night),
            3 => Ok(Self::DayOff),
            4 => Ok(Self::Party),
            _ => Err(DecodeError::Invalid("time of the day")),
        }
    }
}

/// What a handful of people do together in one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Company {
    /// At the door of a bar. The first spot is the doorway itself, which only
    /// lets people through; the line begins at the second.
    Queue = 0,
    /// On their feet, talking.
    Talk = 1,
    /// On stools or benches, 45 cm high.
    Table = 2,
    /// On the ground.
    Floor = 3,
    /// The first one plays, the others listen.
    Busker = 4,
    /// The first one sells, the others look.
    Seller = 5,
    /// One alone, watching a door or a corner.
    Guard = 6,
    /// The police, by their car.
    Officer = 7,
}

impl Company {
    const ALL: [Self; 8] = [
        Self::Queue,
        Self::Talk,
        Self::Table,
        Self::Floor,
        Self::Busker,
        Self::Seller,
        Self::Guard,
        Self::Officer,
    ];
}

/// A place on the ground and where one looks from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub at: [f32; 3],
    pub heading: [f32; 2],
}

impl Spot {
    fn encode(&self, out: &mut Writer) {
        for v in self.at.iter().chain(&self.heading) {
            out.f32(*v);
        }
    }

    fn decode(input: &mut Reader) -> Result<Self, DecodeError> {
        let mut v = [0.0; 5];
        for v in &mut v {
            *v = input.f32()?;
        }
        let [x, y, z, hx, hz] = v;
        if (hx.hypot(hz) - 1.0).abs() > 0.01 {
            return Err(DecodeError::Invalid("heading"));
        }
        Ok(Self {
            at: [x, y, z],
            heading: [hx, hz],
        })
    }

    fn encode_all(spots: &[Self], out: &mut Writer) {
        out.len(spots.len());
        for spot in spots {
            spot.encode(out);
        }
    }

    fn decode_all(input: &mut Reader) -> Result<Vec<Self>, DecodeError> {
        (0..input.len()?).map(|_| Self::decode(input)).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gathering {
    pub company: Company,
    pub when: When,
    pub spots: Vec<Spot>,
}

/// What is heard, in the order of `dc_audio::Tune`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Tune {
    Samba = 0,
    Rock = 1,
    Electronic = 2,
    /// Only voices.
    Chatter = 3,
    /// The heavy bass of a car with its boot open.
    Bass = 4,
    Guitar = 5,
}

impl Tune {
    pub const ALL: [Self; 6] = [
        Self::Samba,
        Self::Rock,
        Self::Electronic,
        Self::Chatter,
        Self::Bass,
        Self::Guitar,
    ];
}

/// Where music comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Source {
    pub spot: Spot,
    pub tune: Tune,
    pub when: When,
    /// Behind a door: what reaches the street is muffled.
    pub indoors: bool,
}

/// Where a bicycle lane crosses a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Halt {
    /// Along the lane, m: where one waits when going forward, and backward.
    pub before: [f32; 2],
    pub phase: Phase,
}

/// A bicycle lane for both ways.
#[derive(Debug, Clone, PartialEq)]
pub struct Ride {
    pub points: Vec<[f32; 3]>,
    /// In order along it.
    pub halts: Vec<Halt>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LifeMap {
    pub gatherings: Vec<Gathering>,
    pub sources: Vec<Source>,
    pub rides: Vec<Ride>,
    /// Cars brought to the meeting point, at night. The place is the middle of
    /// the car.
    pub shown: Vec<Spot>,
    /// Where the police keep a car standing on the pavement, its middle.
    pub posts: Vec<Spot>,
}

impl LifeMap {
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::new(MAGIC, VERSION);
        out.len(self.gatherings.len());
        for gathering in &self.gatherings {
            out.u8(gathering.company as u8);
            out.u8(gathering.when as u8);
            Spot::encode_all(&gathering.spots, &mut out);
        }
        out.len(self.sources.len());
        for source in &self.sources {
            source.spot.encode(&mut out);
            out.u8(source.tune as u8);
            out.u8(source.when as u8);
            out.u8(u8::from(source.indoors));
        }
        out.len(self.rides.len());
        for ride in &self.rides {
            out.floats(&ride.points);
            out.len(ride.halts.len());
            for halt in &ride.halts {
                out.f32(halt.before[0]);
                out.f32(halt.before[1]);
                Phase::encode(Some(&halt.phase), &mut out);
            }
        }
        Spot::encode_all(&self.shown, &mut out);
        Spot::encode_all(&self.posts, &mut out);
        out.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Reader::new(bytes, MAGIC, VERSION)?;
        let mut map = Self::default();
        for _ in 0..input.len()? {
            let company = pick(&Company::ALL, input.u8()?, "company")?;
            let when = When::decode(&mut input)?;
            let spots = Spot::decode_all(&mut input)?;
            if spots.is_empty() {
                return Err(DecodeError::Invalid("gathering"));
            }
            map.gatherings.push(Gathering {
                company,
                when,
                spots,
            });
        }
        for _ in 0..input.len()? {
            map.sources.push(Source {
                spot: Spot::decode(&mut input)?,
                tune: pick(&Tune::ALL, input.u8()?, "tune")?,
                when: When::decode(&mut input)?,
                indoors: input.u8()? != 0,
            });
        }
        for _ in 0..input.len()? {
            let points = input.floats::<3>()?;
            if points.len() < 2 {
                return Err(DecodeError::Invalid("bicycle lane"));
            }
            let mut halts = Vec::new();
            for _ in 0..input.len()? {
                halts.push(Halt {
                    before: [input.f32()?, input.f32()?],
                    phase: Phase::decode(&mut input)?
                        .ok_or(DecodeError::Invalid("bicycle lane"))?,
                });
            }
            map.rides.push(Ride { points, halts });
        }
        map.shown = Spot::decode_all(&mut input)?;
        map.posts = Spot::decode_all(&mut input)?;
        Ok(map)
    }
}

fn pick<T: Copy>(all: &[T], byte: u8, what: &'static str) -> Result<T, DecodeError> {
    all.get(usize::from(byte))
        .copied()
        .ok_or(DecodeError::Invalid(what))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moment::Weekday;
    use crate::signals::Timing;

    #[test]
    fn survives_a_round_trip() {
        let spot = |x| Spot {
            at: [x, 1.0, 2.0],
            heading: [0.6, 0.8],
        };
        let map = LifeMap {
            gatherings: Company::ALL
                .iter()
                .map(|company| Gathering {
                    company: *company,
                    when: When::Night,
                    spots: vec![spot(1.0), spot(2.0)],
                })
                .collect(),
            sources: Tune::ALL
                .iter()
                .map(|tune| Source {
                    spot: spot(3.0),
                    tune: *tune,
                    when: When::Day,
                    indoors: *tune == Tune::Samba,
                })
                .collect(),
            rides: vec![Ride {
                points: vec![[0.0; 3], [9.0, 0.0, 0.0]],
                halts: vec![Halt {
                    before: [3.0, 6.0],
                    phase: Phase {
                        timing: Timing {
                            cycle_s: 44,
                            lead_s: 0,
                            first_s: 22,
                            seed: 1,
                            sleeps: true,
                        },
                        second: true,
                    },
                }],
            }],
            shown: vec![spot(4.0)],
            posts: vec![spot(5.0), spot(6.0)],
        };
        let bytes = map.encode();
        assert_eq!(LifeMap::decode(&bytes), Ok(map));
        assert!(LifeMap::decode(&bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn the_night_people_go_home_by_day() {
        let at = |hour, night| Moment::new(Weekday::Monday, hour, night);
        let (day, night) = (at(14.0, false), at(21.0, true));
        assert!(When::Night.is_now(&night) && !When::Night.is_now(&day));
        assert!(When::Day.is_now(&day) && !When::Day.is_now(&night));
        assert!(When::Always.is_now(&night) && When::Always.is_now(&day));
        assert!(!When::Party.is_now(&night) && !When::DayOff.is_now(&day));
    }
}
