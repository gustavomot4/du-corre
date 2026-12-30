//! The kinds of ordinary building of São Paulo, over the five ways to build each
//! `Kind`: which there are, which of them stand in each part of the city
//! (`areas/mixes.toml`) and what the shader has to know. What sticks out of them
//! is in `typology_dress.rs`, and their walls in
//! `game/godot/world/typology_looks.gdshaderinc`: change the three together.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::buildings::Kind;
use crate::error::{ImportError, Result};
use crate::geo::{P2, draw, hash};
use crate::style::Guard;

/// In the order of the shader. New ones go at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Typology {
    /// A house of two floors with its gable to the street, and deep eaves.
    Gable = 0,
    /// Twin houses in a row, each of its own colour.
    Row = 1,
    /// The small palace of the immigrants: arches, white stucco, balustrades.
    Palacete = 2,
    /// Built by who lives in it, a floor at a time: bare brick and a slab that
    /// waits for the next one.
    SelfBuilt = 3,
    /// White boxes, wood and wide glass behind the walls of the rich.
    Modern = 4,
    /// The seventies: arches of the porch, stone, iron railings, clay tiles.
    Seventies = 5,
    /// Stepped parapet, fins and three lines that run to the corner.
    Deco = 6,
    /// Tall arched windows over the shops, with iron and a heavy cornice.
    Eclectic = 7,
    /// An old shop behind a new face of metal, from side to side.
    Clad = 8,
    /// Black steel, wood and glass, with plants on top.
    Steel = 9,
    /// A works of brick, with small panes and a roof like a saw.
    Brickworks = 10,
    /// A shed of metal sheets under a vault.
    Shed = 11,
    /// Three to six floors without a lift: tile, and hollow blocks on the stairs.
    WalkUp = 12,
    /// The towers of the thirties and forties: ribs from bottom to top.
    Ribbed = 13,
    /// The fifties: bands of coloured tile between bands of glass.
    Band = 14,
    /// Beige mouldings, round balconies and a crown, as sold in the nineties.
    Neoclassic = 15,
    /// Balconies as wide as the flat, half of them closed with glass.
    Veranda = 16,
    /// Tiny flats of today: windows that never line up, black, white and wood.
    Studio = 17,
    /// The eighties: brick and concrete, with whole columns that come forward.
    Shafted = 18,
    /// Housing blocks: small windows, stripes of colour and a stair in between.
    Housing = 19,
    /// Mirrors from the ground to a crown, with a place for helicopters.
    Mirror = 20,
    /// Glass behind fins of aluminium, with light between them at night.
    Finned = 21,
    /// A grid of concrete that keeps the sun off the offices.
    Brise = 22,
    /// Floors of parked cars, open to the street.
    CarPark = 23,
}

/// What is asked of a building before it can be of a kind.
struct Sheet {
    id: &'static str,
    /// What it is used for, which is how it lives at night.
    kind: Kind,
    floors: [u8; 2],
    /// Only on a plan that is nearly a rectangle, up to this wide in front, m.
    boxed: Option<f64>,
    /// Aimed at for a bay of windows, m.
    bay: f64,
}

const fn sheet(
    id: &'static str,
    kind: Kind,
    floors: [u8; 2],
    boxed: Option<f64>,
    bay: f64,
) -> Sheet {
    Sheet {
        id,
        kind,
        floors,
        boxed,
        bay,
    }
}

const SHEETS: [Sheet; 24] = [
    sheet("gable", Kind::House, [1, 3], Some(11.0), 2.9),
    sheet("row", Kind::House, [1, 3], None, 2.5),
    sheet("palacete", Kind::House, [2, 3], None, 2.0),
    sheet("self-built", Kind::House, [1, 3], None, 3.2),
    sheet("modern", Kind::House, [1, 3], None, 3.6),
    sheet("seventies", Kind::House, [1, 3], None, 3.2),
    sheet("deco", Kind::Shop, [1, 3], None, 3.0),
    sheet("eclectic", Kind::Shop, [2, 3], None, 2.1),
    sheet("clad", Kind::Shop, [2, 3], None, 3.4),
    sheet("steel", Kind::Shop, [1, 3], None, 3.4),
    sheet("brickworks", Kind::Industrial, [1, 4], None, 4.4),
    sheet("shed", Kind::Industrial, [1, 3], None, 5.2),
    sheet("walk-up", Kind::Apartments, [4, 7], None, 3.0),
    sheet("ribbed", Kind::Apartments, [5, 60], None, 2.4),
    sheet("band", Kind::Apartments, [5, 60], None, 3.2),
    sheet("neoclassic", Kind::Apartments, [9, 60], None, 3.0),
    sheet("veranda", Kind::Apartments, [8, 60], None, 3.8),
    sheet("studio", Kind::Apartments, [5, 60], None, 2.7),
    sheet("shafted", Kind::Apartments, [5, 60], None, 3.1),
    sheet("housing", Kind::Apartments, [4, 14], None, 2.8),
    sheet("mirror", Kind::Office, [6, 60], None, 1.3),
    sheet("finned", Kind::Office, [4, 60], None, 1.8),
    sheet("brise", Kind::Office, [4, 60], None, 2.4),
    sheet("car-park", Kind::Industrial, [4, 16], None, 5.0),
];

impl Typology {
    pub const ALL: [Self; 24] = [
        Self::Gable,
        Self::Row,
        Self::Palacete,
        Self::SelfBuilt,
        Self::Modern,
        Self::Seventies,
        Self::Deco,
        Self::Eclectic,
        Self::Clad,
        Self::Steel,
        Self::Brickworks,
        Self::Shed,
        Self::WalkUp,
        Self::Ribbed,
        Self::Band,
        Self::Neoclassic,
        Self::Veranda,
        Self::Studio,
        Self::Shafted,
        Self::Housing,
        Self::Mirror,
        Self::Finned,
        Self::Brise,
        Self::CarPark,
    ];

    fn sheet(self) -> &'static Sheet {
        &SHEETS[self as usize]
    }

    pub fn id(self) -> &'static str {
        self.sheet().id
    }

    fn find(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.id() == id)
    }

    /// What it is used for.
    pub fn kind(self) -> Kind {
        self.sheet().kind
    }

    /// What goes to the shader instead of the kind of the building.
    pub fn code(self) -> Kind {
        [Kind::TypeA, Kind::TypeB, Kind::TypeC][usize::from(self as u8 / 8)]
    }

    fn fits(self, lot: &Lot) -> bool {
        let sheet = self.sheet();
        // Storeys of a house are not those of the rest.
        let same = (sheet.kind == Kind::House) == (lot.kind == Kind::House);
        let floors = sheet.floors[0]..=sheet.floors[1];
        let wide = sheet
            .boxed
            .is_none_or(|most| lot.boxed.is_some_and(|front| front <= most));
        same && floors.contains(&lot.floors) && wide
    }
}

/// How one building was built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Built {
    pub typology: Typology,
    /// One of 32: its colours and the small choices.
    pub variant: u8,
    /// Where its main front looks.
    pub facing: P2,
}

impl Built {
    /// The seed that the shader gets: eight typologies to each code.
    pub fn seed(self) -> u8 {
        (self.typology as u8 % 8) << 5 | self.variant
    }

    pub fn pick(self, n: u8) -> u8 {
        self.variant % n
    }

    pub fn bay(self) -> f64 {
        self.typology.sheet().bay
    }

    /// Whether the bay in column `k` has a balcony on each floor, on the sides
    /// that face a street.
    pub fn balcony(self, k: u32) -> bool {
        match self.typology {
            Typology::WalkUp => k % 4 == 2 && self.variant & 4 != 0,
            Typology::Ribbed => k % 4 == 1,
            Typology::Neoclassic => k % 4 < 2,
            Typology::Veranda => k % 4 != 3,
            Typology::Studio => (k + 1).is_multiple_of(3) && self.variant & 8 != 0,
            _ => false,
        }
    }

    pub fn guard(self) -> Guard {
        match self.typology {
            Typology::Veranda | Typology::Studio => Guard::Glass,
            Typology::Neoclassic => Guard::Turned,
            Typology::Ribbed => Guard::Bars,
            _ => Guard::Solid,
        }
    }

    /// From the wall to the edge of a balcony, metres.
    pub fn balcony_depth(self) -> f64 {
        match self.typology {
            Typology::Veranda => 1.9,
            Typology::Neoclassic => 1.2,
            Typology::Ribbed => 0.45,
            _ => 0.9,
        }
    }

    /// Of the walls above the roof, and `None` for what the rest have.
    pub fn parapet(self) -> Option<f64> {
        match self.typology {
            Typology::Gable | Typology::Row | Typology::Seventies => None,
            Typology::SelfBuilt => Some(0.0),
            Typology::Palacete => Some(0.35),
            Typology::Modern => Some(0.45),
            Typology::Shed => Some(0.3),
            Typology::CarPark => Some(1.0),
            _ => None,
        }
    }

    /// Whether clay tiles cover it, and whether they end in gables.
    pub fn tiles(self) -> Option<bool> {
        match self.typology {
            Typology::Gable | Typology::Row => Some(true),
            Typology::Seventies => Some(false),
            _ => None,
        }
    }

    /// Whether the ridge runs away from the street instead of along the house.
    pub fn ridge_inwards(self) -> bool {
        self.typology == Typology::Gable
    }

    /// Whether air conditioners hang under the windows.
    pub fn conditioned(self) -> bool {
        matches!(
            self.typology,
            Typology::Ribbed
                | Typology::Band
                | Typology::WalkUp
                | Typology::Eclectic
                | Typology::Housing
        ) && self.variant & 1 == 0
    }
}

/// What a mix gives to one sort of building: the weight of each typology.
/// `plain` stands for the five ways of its kind.
type Weights = BTreeMap<String, f64>;

/// The tables of a mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    House,
    Shop,
    Low,
    Tower,
    Office,
    Shed,
}

const PLAIN: &str = "plain";
/// The mix of a part of the city that chose none.
pub const USUAL: &str = "bairro";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sheets {
    #[serde(rename = "mix")]
    mixes: Vec<Mix>,
    /// Of the first area, which has no `area.toml`.
    #[serde(rename = "quarter")]
    quarters: Vec<Quarter>,
}

/// The buildings of a neighbourhood, by what they are for.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mix {
    id: String,
    /// For whoever reads the file.
    #[serde(rename = "about")]
    _about: String,
    house: Weights,
    shop: Weights,
    /// Flats and offices over shops, up to seven floors.
    low: Weights,
    tower: Weights,
    office: Weights,
    shed: Weights,
}

impl Mix {
    fn table(&self, class: Class) -> &Weights {
        match class {
            Class::House => &self.house,
            Class::Shop => &self.shop,
            Class::Low => &self.low,
            Class::Tower => &self.tower,
            Class::Office => &self.office,
            Class::Shed => &self.shed,
        }
    }
}

/// A rectangle with a mix of its own, in metres of the real city.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quarter {
    pub mix: String,
    pub x: [f64; 2],
    pub z: [f64; 2],
}

/// An ordinary building somebody looked up, so that it is not left to chance.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Known {
    /// Its number in OpenStreetMap.
    pub id: i64,
    #[serde(rename = "type")]
    pub typology: String,
    /// One of 32, for its colours.
    #[serde(default)]
    pub variant: u8,
}

/// What a building is asked before it gets a typology.
#[derive(Debug, Clone, Copy)]
pub struct Lot {
    pub seed: u64,
    pub kind: Kind,
    pub floors: u8,
    /// Width of its front when the plan is nearly a rectangle.
    pub boxed: Option<f64>,
    pub facing: P2,
}

impl Lot {
    fn class(&self) -> Option<Class> {
        Some(match self.kind {
            Kind::House => Class::House,
            Kind::Shop | Kind::Office if self.floors <= 3 => Class::Shop,
            Kind::Shop => Class::Low,
            Kind::Apartments if self.floors <= 7 => Class::Low,
            Kind::Apartments => Class::Tower,
            Kind::Office => Class::Office,
            Kind::Industrial => Class::Shed,
            _ => return None,
        })
    }
}

/// The mixes of an area and where each one holds.
#[derive(Debug, Default)]
pub struct Quarters {
    mixes: Vec<Mix>,
    /// Places in `mixes`; the first that holds a point wins.
    places: Vec<(usize, Quarter)>,
    usual: Option<usize>,
    /// By the seed of the building, which is its number in OpenStreetMap.
    known: BTreeMap<u64, (Typology, u8)>,
}

impl Quarters {
    /// Those of an area: `mix` where no quarter says otherwise.
    pub fn of(mix: Option<&str>, quarters: &[Quarter]) -> Result<Self> {
        let sheets = Sheets::shipped()?;
        Self::new(sheets.mixes, mix, quarters)
    }

    /// With the ones that were looked up.
    pub fn knowing(mut self, known: &[Known]) -> Result<Self> {
        for k in known {
            let typology = Typology::find(&k.typology).ok_or_else(|| {
                ImportError::Mixes(format!("{} is {}, which is no typology", k.id, k.typology))
            })?;
            self.known.insert(k.id as u64, (typology, k.variant & 31));
        }
        Ok(self)
    }

    /// Those of the first area.
    pub fn first() -> Result<Self> {
        let sheets = Sheets::shipped()?;
        Self::new(sheets.mixes, None, &sheets.quarters)
    }

    fn new(mixes: Vec<Mix>, mix: Option<&str>, quarters: &[Quarter]) -> Result<Self> {
        let find = |id: &str| {
            let at = mixes.iter().position(|m| m.id == id);
            at.ok_or_else(|| ImportError::NoMix(id.to_owned()))
        };
        let places = quarters
            .iter()
            .map(|q| Ok((find(&q.mix)?, q.clone())))
            .collect::<Result<_>>()?;
        let usual = Some(find(mix.unwrap_or(USUAL))?);
        Ok(Self {
            places,
            usual,
            mixes,
            known: BTreeMap::new(),
        })
    }

    /// One typology in each place and nothing else, for who wants to see them all.
    #[cfg(test)]
    pub fn one_each(places: &[(Typology, [f64; 2], [f64; 2])]) -> Self {
        let alone = |t: Typology| Weights::from([(t.id().to_owned(), 1.0)]);
        let mix = |t: Typology| Mix {
            id: t.id().to_owned(),
            _about: String::new(),
            house: alone(t),
            shop: alone(t),
            low: alone(t),
            tower: alone(t),
            office: alone(t),
            shed: alone(t),
        };
        let quarter = |(t, x, z): &(Typology, [f64; 2], [f64; 2])| Quarter {
            mix: t.id().to_owned(),
            x: *x,
            z: *z,
        };
        Self {
            mixes: places.iter().map(|p| mix(p.0)).collect(),
            places: places.iter().map(quarter).enumerate().collect(),
            usual: None,
            known: BTreeMap::new(),
        }
    }

    /// The mix at a point of the real city.
    fn at(&self, p: P2) -> Option<&Mix> {
        let holds =
            |q: &Quarter| (0..2).all(|k| ([q.x, q.z][k][0]..[q.x, q.z][k][1]).contains(&p[k]));
        let place = self.places.iter().find(|(_, q)| holds(q));
        place
            .map(|(mix, _)| *mix)
            .or(self.usual)
            .map(|k| &self.mixes[k])
    }

    /// How a building at `real` was built, or `None` for the five plain ways.
    /// `beside` says how many like it stand around.
    pub fn build(&self, real: P2, lot: &Lot, beside: impl Fn(Typology) -> usize) -> Option<Built> {
        /// The second in a row is that much less likely, but for the houses that
        /// are built in a row.
        const AGAIN: f64 = 0.55;
        if let Some(&(typology, variant)) = self.known.get(&lot.seed) {
            return Some(Built {
                typology,
                variant,
                facing: lot.facing,
            });
        }
        let table = self.at(real)?.table(lot.class()?);
        let choices: Vec<(Option<Typology>, f64)> = table
            .iter()
            .filter_map(|(id, weight)| {
                let Some(typology) = Typology::find(id) else {
                    return Some((None, *weight));
                };
                let near = if typology == Typology::Row {
                    0
                } else {
                    beside(typology).min(2) as i32
                };
                typology
                    .fits(lot)
                    .then(|| (Some(typology), weight * AGAIN.powi(near)))
            })
            .collect();
        let mut left = draw(lot.seed, 801) * choices.iter().map(|c| c.1).sum::<f64>();
        let found = choices.iter().find(|(_, weight)| {
            left -= weight;
            left < 0.0
        });
        found?.0.map(|typology| Built {
            typology,
            variant: (hash(lot.seed ^ 0x7e11) >> 9) as u8 & 31,
            facing: lot.facing,
        })
    }
}

impl Sheets {
    fn shipped() -> Result<Self> {
        const TEXT: &str = include_str!("../areas/mixes.toml");
        let sheets: Self = toml::from_str(TEXT).map_err(|e| ImportError::Mixes(e.to_string()))?;
        for mix in &sheets.mixes {
            for class in [
                Class::House,
                Class::Shop,
                Class::Low,
                Class::Tower,
                Class::Office,
                Class::Shed,
            ] {
                let unknown = |id: &&String| *id != PLAIN && Typology::find(id).is_none();
                if let Some(id) = mix.table(class).keys().find(unknown) {
                    let what = format!("{} has {id}, which is no typology", mix.id);
                    return Err(ImportError::Mixes(what));
                }
            }
        }
        Ok(sheets)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn lot(kind: Kind, floors: u8, seed: u64) -> Lot {
        Lot {
            seed,
            kind,
            floors,
            boxed: Some(9.0),
            facing: [0.0, 1.0],
        }
    }

    /// Of a thousand lots alike, how many got each typology.
    fn tally(quarters: &Quarters, kind: Kind, floors: u8) -> BTreeMap<Option<&'static str>, usize> {
        let mut out = BTreeMap::new();
        for seed in 0..1000 {
            let built = quarters.build([5000.0, 5000.0], &lot(kind, floors, seed), |_| 0);
            *out.entry(built.map(|b| b.typology.id())).or_default() += 1;
        }
        out
    }

    #[test]
    fn every_mix_has_something_for_every_building() {
        let mixes = Sheets::shipped().unwrap().mixes;
        assert!(mixes.iter().any(|m| m.id == USUAL));
        for mix in &mixes {
            let quarters = Quarters::of(Some(&mix.id), &[]).unwrap();
            for (kind, floors) in [
                (Kind::House, 2),
                (Kind::Shop, 2),
                (Kind::Apartments, 5),
                (Kind::Apartments, 18),
                (Kind::Office, 18),
                (Kind::Industrial, 2),
            ] {
                let found = tally(&quarters, kind, floors);
                assert!(found.len() > 1, "{} {kind:?}: {found:?}", mix.id);
                let most = found.values().max().unwrap();
                assert!(*most < 800, "{} {kind:?}: {found:?}", mix.id);
            }
        }
    }

    #[test]
    fn neighbourhoods_are_not_alike() {
        let share = |mix, id| {
            let quarters = Quarters::of(Some(mix), &[]).unwrap();
            let found = tally(&quarters, Kind::House, 2);
            found.get(&Some(id)).copied().unwrap_or(0)
        };
        assert!(share("quebrada", "self-built") > 3 * share("vila", "self-built").max(100));
        assert!(share("bixiga", "palacete") > 200);
        assert_eq!(share("quebrada", "palacete"), 0);
    }

    #[test]
    fn a_quarter_wins_over_the_rest_of_the_area() {
        let glass = Quarter {
            mix: "berrini".to_owned(),
            x: [0.0, 100.0],
            z: [0.0, 100.0],
        };
        let quarters = Quarters::of(Some("quebrada"), &[glass]).unwrap();
        let id = |p| quarters.at(p).unwrap().id.as_str();
        assert_eq!(id([50.0, 50.0]), "berrini");
        assert_eq!(id([150.0, 50.0]), "quebrada");
    }

    #[test]
    fn what_does_not_fit_is_never_built() {
        let quarters = Quarters::of(Some("quebrada"), &[]).unwrap();
        for seed in 0..300 {
            for kind in [Kind::House, Kind::Shop, Kind::Apartments, Kind::Office] {
                for floors in [1, 3, 6, 25] {
                    let lot = lot(kind, floors, seed);
                    let Some(built) = quarters.build([0.0; 2], &lot, |_| 0) else {
                        continue;
                    };
                    let sheet = built.typology.sheet();
                    assert!((sheet.floors[0]..=sheet.floors[1]).contains(&floors));
                    assert_eq!(sheet.kind == Kind::House, kind == Kind::House);
                }
            }
        }
        let public = lot(Kind::Public, 3, 1);
        assert!(quarters.build([0.0; 2], &public, |_| 0).is_none());
    }

    #[test]
    fn no_one_has_a_mix_that_does_not_exist() {
        let wrong = Quarters::of(Some("atlantida"), &[]);
        assert!(matches!(wrong, Err(ImportError::NoMix(id)) if id == "atlantida"));
    }

    /// The numbers and the uses of the shader are these ones.
    #[test]
    fn the_shader_has_the_same_list() {
        const SHADER: &str = include_str!("../../../game/godot/world/typology_style.gdshaderinc");
        for typology in Typology::ALL {
            let name = typology.id().replace('-', "_").to_uppercase();
            let line = format!("const int T_{name} = {};", typology as u8);
            assert!(SHADER.contains(&line), "{line}");
            let built = Built {
                typology,
                variant: 21,
                facing: [0.0; 2],
            };
            let first = Kind::TypeA as u8;
            let number = (typology.code() as u8 - first) * 8 + (built.seed() >> 5);
            assert_eq!(number, typology as u8);
            assert_eq!(built.seed() & 31, 21);
            assert_eq!(Typology::find(typology.id()), Some(typology));
        }
    }
}
