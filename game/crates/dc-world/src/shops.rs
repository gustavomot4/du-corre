//! What is sold in the city: trades with their names, brands, and what each
//! street tends to sell. `game/data/shops.toml` is the only copy: the importer
//! chooses from it and the game draws the signs from it.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

const SHEET: &str = include_str!("../../../data/shops.toml");
/// A shop front keeps its name in one byte.
pub const MOST_NAMES: usize = 256;

/// The inside seen through the glass, numbered as in `shop_rooms.gdshaderinc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
#[repr(u8)]
pub enum Room {
    Goods = 0,
    Eatery = 1,
    Mirrors = 2,
    Desk = 3,
    Books = 4,
    Niches = 5,
    Washers = 6,
    Pictures = 7,
    Bakery = 8,
    Pizza = 9,
    Market = 10,
    Greengrocer = 11,
    Butcher = 12,
    Pharmacy = 13,
    Church = 14,
    Garage = 15,
    Sound = 16,
    Lanterns = 17,
    Clothes = 18,
    Chain = 19,
    Bar = 20,
    /// Nothing to see: a drawn curtain.
    Curtain = 21,
    /// Always shut.
    Empty = 22,
}

/// sRGB, written `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct Tone(pub [u8; 3]);

impl TryFrom<String> for Tone {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let wrong = || format!("{text} is not a colour like #1a2b3c");
        let hex = text.strip_prefix('#').filter(|h| h.len() == 6);
        let n = hex
            .and_then(|h| u32::from_str_radix(h, 16).ok())
            .ok_or_else(wrong)?;
        let [_, r, g, b] = n.to_be_bytes();
        Ok(Self([r, g, b]))
    }
}

impl Tone {
    /// As light, the way shaders want it.
    pub fn linear(self) -> [f32; 3] {
        self.0.map(|c| {
            let c = f32::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trade {
    pub id: String,
    pub about: String,
    pub board: Tone,
    pub ink: Tone,
    /// Hours of the day; `close` above 24 is after midnight.
    pub open: f32,
    pub close: f32,
    pub room: Room,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brand {
    /// Also the name of the file with its symbol.
    pub id: String,
    pub name: String,
    pub slogan: String,
    pub about: String,
    pub board: Tone,
    pub ink: Tone,
    pub accent: Tone,
    pub open: f32,
    pub close: f32,
    pub room: Room,
    /// Has shops of its own, not only adverts.
    #[serde(default = "yes")]
    pub front: bool,
    /// Markets where it is more common.
    #[serde(default)]
    pub likes: Vec<String>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    pub id: String,
    pub about: String,
    #[serde(default)]
    pub streets: Vec<String>,
    /// Chance of a brand, against the ones in `trades`.
    pub brands: u32,
    pub trades: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shops {
    pub trades: Vec<Trade>,
    pub brands: Vec<Brand>,
    pub markets: Vec<Market>,
    /// Trade and place in it of each name, in the order of the file.
    cells: Vec<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopsError(String);

impl fmt::Display for ShopsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "shops.toml: {}", self.0)
    }
}

impl std::error::Error for ShopsError {}

impl Shops {
    pub fn shipped() -> Result<Self, ShopsError> {
        Self::from_toml(SHEET)
    }

    pub fn from_toml(text: &str) -> Result<Self, ShopsError> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Sheet {
            trade: Vec<Trade>,
            brand: Vec<Brand>,
            market: Vec<Market>,
        }
        let sheet: Sheet = toml::from_str(text).map_err(|e| ShopsError(e.to_string()))?;
        let cells: Vec<(usize, usize)> = sheet
            .trade
            .iter()
            .enumerate()
            .flat_map(|(t, trade)| (0..trade.names.len()).map(move |k| (t, k)))
            .collect();
        let shops = Self {
            trades: sheet.trade,
            brands: sheet.brand,
            markets: sheet.market,
            cells,
        };
        shops.check()?;
        Ok(shops)
    }

    fn check(&self) -> Result<(), ShopsError> {
        let fail = |what: String| Err(ShopsError(what));
        if self.cells.len() > MOST_NAMES {
            return fail(format!("{} names, {MOST_NAMES} at most", self.cells.len()));
        }
        let mut names: Vec<&str> = self.names().collect();
        names.extend(self.brands.iter().map(|b| b.name.as_str()));
        names.sort_unstable();
        if let Some(twice) = names.windows(2).find(|w| w[0] == w[1]) {
            return fail(format!("{} is there twice", twice[0]));
        }
        for market in &self.markets {
            for trade in market.trades.keys() {
                if self.trade(trade).is_none() {
                    return fail(format!("{} sells {trade}, which is no trade", market.id));
                }
            }
        }
        for brand in &self.brands {
            for market in &brand.likes {
                if self.market(market).is_none() {
                    return fail(format!("{} likes {market}, which is no market", brand.id));
                }
            }
        }
        Ok(())
    }

    /// All names, in the order of their cells.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.cells
            .iter()
            .map(|(t, k)| self.trades[*t].names[*k].as_str())
    }

    /// The number a shop front keeps of a name.
    pub fn cell(&self, name: &str) -> Option<u8> {
        self.names()
            .position(|n| n == name)
            .and_then(|k| u8::try_from(k).ok())
    }

    /// Cells of a trade, by its place in `trades`.
    pub fn cells_of(&self, trade: usize) -> impl ExactSizeIterator<Item = u8> + use<> {
        let at = |t: usize| self.cells.partition_point(|(o, _)| *o < t) as u16;
        (at(trade)..at(trade + 1)).map(|cell| cell as u8)
    }

    pub fn trade_of(&self, cell: u8) -> Option<&Trade> {
        let (trade, _) = self.cells.get(usize::from(cell))?;
        self.trades.get(*trade)
    }

    pub fn trade(&self, id: &str) -> Option<usize> {
        self.trades.iter().position(|t| t.id == id)
    }

    pub fn brand(&self, id: &str) -> Option<usize> {
        self.brands.iter().position(|b| b.id == id)
    }

    pub fn market(&self, id: &str) -> Option<&Market> {
        self.markets.iter().find(|m| m.id == id)
    }

    /// The market a street has by its name.
    pub fn market_of_street(&self, street: &str) -> Option<&Market> {
        self.markets
            .iter()
            .find(|m| m.streets.iter().any(|s| s == street))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn the_shipped_sheet_is_whole() {
        let shops = Shops::shipped().unwrap();
        assert!(shops.names().count() > 200);
        assert!(shops.brands.len() >= 20);
        for id in ["avenida", "comercio", "bairro", "shopping"] {
            assert!(shops.market(id).is_some(), "{id}");
        }
        for t in shops.trades.iter() {
            assert!(!t.names.is_empty(), "{}", t.id);
            assert!(
                t.close >= t.open && t.close <= t.open + 24.0,
                "{} closes before it opens",
                t.id
            );
        }
        for b in &shops.brands {
            assert!(b.close > b.open && b.close <= b.open + 24.0, "{}", b.id);
            // Two lines of a sign.
            assert!(b.name.chars().count() <= 18, "{}", b.name);
            assert!(b.slogan.chars().count() <= 34, "{}", b.slogan);
        }
    }

    #[test]
    fn a_name_and_its_cell_lead_to_each_other() {
        let shops = Shops::shipped().unwrap();
        for (k, name) in shops.names().enumerate() {
            let cell = shops.cell(name).unwrap();
            assert_eq!(usize::from(cell), k);
            assert!(
                shops
                    .trade_of(cell)
                    .unwrap()
                    .names
                    .iter()
                    .any(|n| n == name)
            );
        }
        let bar = shops.trade("bar").unwrap();
        for cell in shops.cells_of(bar) {
            assert_eq!(shops.trade_of(cell).unwrap().id, "bar");
        }
        assert_eq!(shops.cells_of(bar).len(), shops.trades[bar].names.len());
    }

    #[test]
    fn a_street_sells_what_it_is_known_for() {
        let shops = Shops::shipped().unwrap();
        let parts = shops.market_of_street("Avenida Duque de Caxias").unwrap();
        let most = parts.trades.iter().max_by_key(|(_, w)| **w).unwrap();
        assert_eq!(most.0, "oficina");
        assert!(shops.market_of_street("Rua Sem Nome").is_none());
    }

    #[test]
    fn a_sheet_with_a_mistake_says_where() {
        let bad = SHEET.replacen("LANCHES DO TICO", "PASTELARIA TÔ FRITO", 1);
        let why = Shops::from_toml(&bad).unwrap_err().to_string();
        assert!(why.contains("PASTELARIA TÔ FRITO is there twice"), "{why}");
        let bad = SHEET.replacen("servico = 10", "servisso = 10", 1);
        assert!(Shops::from_toml(&bad).is_err());
    }
}
