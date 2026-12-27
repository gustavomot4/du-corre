//! What is written on the signs of the streets: the names on the plates at the
//! corners, one table for each area and one for all, and the faces of the traffic signs.

use std::f32::consts::PI;

use crate::block::BLANK;
use crate::codec::{DecodeError, Reader, Writer};

const MAGIC: &[u8; 4] = b"DCNM";
const VERSION: u32 = 1;
/// A plate keeps its name in this many bits; the last number means none.
const NAME_BITS: u32 = 12;
pub const MOST_NAMES: usize = (1 << NAME_BITS) - 1;
/// The rest of the two labels holds the turn between the plates.
const TURN_BITS: u32 = 16 - NAME_BITS;
const TURNS: u16 = 1 << (2 * TURN_BITS);

/// The faces of the traffic signs, numbered as `sign_faces.gd` draws them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u16)]
pub enum Face {
    /// PARE, R-1.
    Stop = 0,
    /// Dê a preferência, R-2.
    GiveWay = 1,
    /// R-3.
    NoEntry = 2,
    /// R-6a.
    NoParking = 3,
    /// Limits, R-19.
    Limit30 = 4,
    Limit40 = 5,
    Limit50 = 6,
    Limit60 = 7,
    /// The way the traffic goes, R-24a.
    OneWay = 8,
    /// People crossing, A-32b.
    Pedestrians = 9,
    /// A school, A-33b.
    School = 10,
}

impl Face {
    pub const ALL: [Self; 11] = [
        Self::Stop,
        Self::GiveWay,
        Self::NoEntry,
        Self::NoParking,
        Self::Limit30,
        Self::Limit40,
        Self::Limit50,
        Self::Limit60,
        Self::OneWay,
        Self::Pedestrians,
        Self::School,
    ];

    /// The sign for a limit, if there is one drawn.
    pub fn of_limit(kmh: u32) -> Option<Self> {
        match kmh {
            30 => Some(Self::Limit30),
            40 => Some(Self::Limit40),
            50 => Some(Self::Limit50),
            60 => Some(Self::Limit60),
            _ => None,
        }
    }

    /// The labels of a sign with this face.
    pub fn labels(self) -> [u16; 2] {
        [self as u16, BLANK[1]]
    }

    pub fn from_labels(labels: [u16; 2]) -> Option<Self> {
        Self::ALL.get(usize::from(labels[0])).copied()
    }
}

/// The two plates of a corner post.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NamePlates {
    /// In the table of names: the plate along the X of the post, and the other.
    pub names: [u16; 2],
    /// From the first plate to the second, around +Y, 0 to half a turn, rad.
    pub turn: f32,
}

impl NamePlates {
    /// The name in the low bits of each label and half of the turn above it, as
    /// `name_post.gdshader` takes them apart.
    pub fn labels(&self) -> [u16; 2] {
        let turn = (self.turn.rem_euclid(PI) / PI * f32::from(TURNS)).round() as u16 % TURNS;
        let half = [turn & ((1 << TURN_BITS) - 1), turn >> TURN_BITS];
        [0, 1].map(|k| self.names[k].min(MOST_NAMES as u16) | half[k] << NAME_BITS)
    }

    pub fn from_labels(labels: [u16; 2]) -> Self {
        let turn = labels[0] >> NAME_BITS | labels[1] >> NAME_BITS << TURN_BITS;
        Self {
            names: labels.map(|l| l & MOST_NAMES as u16),
            turn: f32::from(turn) / f32::from(TURNS) * PI,
        }
    }
}

/// Every text the plates of the map show, each one once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NameTable {
    texts: Vec<String>,
}

impl NameTable {
    /// In alphabetical order. What does not fit in a label is left out.
    pub fn new(texts: impl IntoIterator<Item = String>) -> Self {
        let mut texts: Vec<String> = texts.into_iter().filter(|t| !t.is_empty()).collect();
        texts.sort_unstable();
        texts.dedup();
        texts.truncate(MOST_NAMES);
        Self { texts }
    }

    pub fn texts(&self) -> &[String] {
        &self.texts
    }

    pub fn get(&self, index: u16) -> Option<&str> {
        self.texts.get(usize::from(index)).map(String::as_str)
    }

    pub fn find(&self, text: &str) -> Option<u16> {
        let at = self.texts.binary_search_by(|t| t.as_str().cmp(text)).ok()?;
        u16::try_from(at).ok()
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Writer::new(MAGIC, VERSION);
        out.len(self.texts.len());
        for text in &self.texts {
            out.text(text);
        }
        out.0
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut input = Reader::new(bytes, MAGIC, VERSION)?;
        let mut texts = Vec::new();
        for _ in 0..input.len()? {
            texts.push(input.text()?);
        }
        if texts.len() > MOST_NAMES || !texts.is_sorted() {
            return Err(DecodeError::Invalid("list of names"));
        }
        Ok(Self { texts })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_survive_the_file_and_are_found_again() {
        let names = ["R. Augusta", "Av. Paulista", "Pça. da Sé", "R. Augusta", ""];
        let table = NameTable::new(names.map(str::to_owned));
        assert_eq!(table.texts().len(), 3);
        assert_eq!(NameTable::decode(&table.encode()), Ok(table.clone()));
        for text in table.texts() {
            assert_eq!(table.find(text).and_then(|i| table.get(i)), Some(&**text));
        }
        assert_eq!(table.find("R. Que Não Existe"), None);
        assert!(NameTable::decode(&table.encode()[..20]).is_err());
    }

    #[test]
    fn a_post_keeps_its_names_and_the_angle_between_them() {
        for step in 0..180 {
            let plates = NamePlates {
                names: [step, MOST_NAMES as u16 - 1 - step],
                turn: f32::from(step).to_radians(),
            };
            let back = NamePlates::from_labels(plates.labels());
            assert_eq!(back.names, plates.names);
            assert!((back.turn - plates.turn).abs() < 0.007, "{back:?}");
        }
        assert_eq!(NamePlates::from_labels(BLANK).names, [MOST_NAMES as u16; 2]);
    }

    #[test]
    fn faces_are_numbered_like_the_cells_of_their_drawing() {
        for (index, face) in Face::ALL.into_iter().enumerate() {
            assert_eq!(face as usize, index);
            assert_eq!(Face::from_labels(face.labels()), Some(face));
        }
        assert_eq!(Face::from_labels(BLANK), None);
        assert_eq!(Face::of_limit(40), Some(Face::Limit40));
        assert_eq!(Face::of_limit(45), None);
    }
}
