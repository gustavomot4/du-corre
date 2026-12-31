//! Who rents each shop front. The street says what is sold there: by its name,
//! by the district around it or by how busy it is. Names and brands come from
//! `dc_world::Shops` and go round the city, so that none stands next to itself.

use dc_world::{Shops, StreetClass};

use crate::avenue;
use crate::buildings::AUGUSTA;
use crate::error::{ImportError, Result};
use crate::geo::{Buckets, P2, Rect, dist, draw};
use crate::madalena;
use crate::osm::Tags;
use crate::streets::Network;

/// A front with the same trade nearer than this makes it less likely.
const NEXT_DOOR_M: f64 = 12.0;
const NEXT_DOOR: f64 = 0.15;
/// No name twice within this, except where the street is known for the trade.
const SAME_NAME_M: f64 = 30.0;
/// From one shop of a brand to the next.
pub const SAME_BRAND_M: f64 = 400.0;
/// From an advert to another of the brand, or to a shop of it.
pub const SAME_ADVERT_M: f64 = 60.0;
/// A brand near another one is this much less likely: they are landmarks, and
/// serve better one by one.
const BRANDS_APART_M: f64 = 55.0;
const BRANDS_TOGETHER: f64 = 0.12;
const LIKED: f64 = 6.0;
/// A street is known for the trades with at least this share of its shops.
const KNOWN_FOR: f64 = 0.18;
/// What people open in the front room of a house.
const AT_HOME: [&str; 10] = [
    "padaria",
    "mercadinho",
    "hortifruti",
    "barbearia",
    "salao",
    "manicure",
    "igreja",
    "pet",
    "oficina",
    "lavanderia",
];

/// Around the streets that name a district, the small ones beside them sell
/// half the same. In metres of the real city, x and z; the first that fits wins,
/// since the wholesale streets begin inside the old centre.
const DISTRICTS: [(&str, [f64; 2], [f64; 2]); 3] = [
    ("liberdade", [1760.0, 2560.0], [-1030.0, 80.0]),
    ("atacado", [2250.0, 2900.0], [-2600.0, -1700.0]),
    ("centro", [1150.0, 2460.0], [-2120.0, -1050.0]),
];

/// What a front has on its sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sells {
    /// A cell of `Shops::names`.
    Name(u8),
    /// An index of `Shops::brands`.
    Brand(u8),
}

impl Default for Sells {
    fn default() -> Self {
        Self::Name(0)
    }
}

impl Sells {
    /// As it goes in the colour of a front, beside the flag that tells them apart.
    pub fn byte(self) -> u8 {
        match self {
            Self::Name(b) | Self::Brand(b) => b,
        }
    }
}

/// The market of a street, by its place in `Shops::markets`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zone {
    pub market: usize,
    /// Half of the fronts go by this one instead.
    pub other: Option<usize>,
    /// The street is on the list by its name.
    pub themed: bool,
}

impl Zone {
    fn plain(market: usize) -> Self {
        Self {
            market,
            other: None,
            themed: false,
        }
    }

    fn pick(self, seed: u64) -> usize {
        self.other
            .filter(|_| draw(seed, 701) < 0.5)
            .unwrap_or(self.market)
    }
}

/// The market of every street of the map.
#[derive(Debug, Default)]
pub struct Markets {
    /// In the order of `Network::edges`.
    pub edges: Vec<Zone>,
    pub malls: Vec<Zone>,
    pub shopping: usize,
    /// Streets of the list that the map does not have.
    pub missing: Vec<String>,
}

fn market(shops: &Shops, id: &'static str) -> Result<usize> {
    let found = shops.markets.iter().position(|m| m.id == id);
    found.ok_or(ImportError::NoMarket(id))
}

/// How sure a door is to be a shop in the streets that live from selling one thing,
/// most of which the map has as quiet ones: their name in `shops.toml` tells.
pub fn trading(shops: &Shops, street: &str) -> f64 {
    // A shop behind every door, from the centre to the Jardins.
    if street == crate::buildings::AUGUSTA {
        return 0.95;
    }
    let of = shops
        .markets
        .iter()
        .find(|m| m.streets.iter().any(|s| s == street));
    of.map_or(0.0, |m| match m.id.as_str() {
        "atacado" | "eletronicos" | "autopecas" | "centro" => 0.95,
        "liberdade" | "cantinas" => 0.6,
        _ => 0.0,
    })
}

impl Markets {
    /// `back` takes a point of the game to the real city.
    pub fn new(shops: &Shops, net: &Network, back: impl Fn(P2) -> P2) -> Result<Self> {
        let avenue = market(shops, "avenida")?;
        let busy = market(shops, "comercio")?;
        let quiet = market(shops, "bairro")?;
        let mut districts = Vec::new();
        for (id, x, z) in DISTRICTS {
            let bounds = Rect {
                min: [x[0], z[0]],
                max: [x[1], z[1]],
            };
            districts.push((market(shops, id)?, bounds));
        }
        let galleries = market(shops, "galerias")?;
        let zone = |name: &str, class: usize, middle: P2| {
            // The same street is another one on the other side of the avenue.
            if name == AUGUSTA && avenue::beyond(net, middle) {
                return Zone {
                    themed: true,
                    ..Zone::plain(galleries)
                };
            }
            let known = |m: &dc_world::Market| m.streets.iter().any(|s| s == name);
            if let Some(themed) = shops.markets.iter().position(known) {
                return Zone {
                    themed: true,
                    ..Zone::plain(themed)
                };
            }
            let real = back(middle);
            match districts.iter().find(|(_, b)| b.contains(real)) {
                Some((market, _)) => Zone {
                    other: Some(class),
                    ..Zone::plain(*market)
                },
                // The whole of the Jardins shops for clothes and drinks coffee.
                None if avenue::beyond(net, middle) && !madalena::is_past_reboucas(real) => Zone {
                    other: Some(class),
                    ..Zone::plain(galleries)
                },
                None => Zone::plain(class),
            }
        };
        let edges = net.edges.iter().map(|e| {
            let class = match e.class {
                StreetClass::Trunk | StreetClass::Primary => avenue,
                StreetClass::Secondary | StreetClass::Tertiary => busy,
                StreetClass::Residential | StreetClass::Service => quiet,
            };
            zone(&e.name, class, e.at(e.length() / 2.0).0)
        });
        let malls = net
            .malls
            .iter()
            .map(|m| zone(&m.name, busy, m.points[m.points.len() / 2]));
        let on_the_map = |s: &&String| {
            net.edges.iter().any(|e| e.name == **s) || net.malls.iter().any(|m| m.name == **s)
        };
        let listed = shops.markets.iter().flat_map(|m| &m.streets);
        Ok(Self {
            edges: edges.collect(),
            malls: malls.collect(),
            shopping: market(shops, "shopping")?,
            missing: listed.filter(|s| !on_the_map(s)).cloned().collect(),
        })
    }

    pub fn shopping(&self) -> Zone {
        Zone::plain(self.shopping)
    }
}

/// What the tags of a building say about its shop. Only the kind of place: the
/// names of the map belong to real people.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hint {
    pub trades: &'static [&'static str],
    pub brands: &'static [&'static str],
}

impl Hint {
    pub fn of(tags: &Tags) -> Option<Self> {
        const BURGER: &[&str] = &["coroa-quente", "big-benga"];
        // Some places list several, as "regional;burger;sandwich".
        let cuisine = |kinds: &[&str]| {
            let list = tags.get("cuisine").unwrap_or_default();
            list.split(';').any(|c| kinds.contains(&c.trim()))
        };
        let hint = |trades, brands| Some(Self { trades, brands });
        let by_shop = match tags.get("shop") {
            Some("bakery" | "pastry" | "confectionery" | "chocolate") => hint(&["padaria"], &[]),
            Some("supermarket") => hint(&["mercadinho"], &["leva-e-chora"]),
            Some("convenience" | "general" | "deli" | "beverages") => hint(&["mercadinho"], &[]),
            Some("greengrocer") => hint(&["hortifruti"], &[]),
            Some("butcher" | "seafood") => hint(&["acougue"], &[]),
            Some("chemist") => hint(&["farmacia"], &["toma-que-passa"]),
            Some("hairdresser") => hint(&["salao", "barbearia"], &[]),
            Some("beauty") => hint(&["manicure"], &[]),
            Some("mobile_phone" | "electronics" | "computer") => hint(&["celular"], &["ta-mudo"]),
            Some("lottery") => hint(&["loterica"], &[]),
            Some("pet") => hint(&["pet"], &[]),
            Some("hardware" | "doityourself" | "paint" | "trade") => {
                hint(&["material"], &["leva-ferro"])
            }
            Some("car_repair" | "car_parts" | "tyres") => hint(&["oficina"], &["troca-oleo"]),
            Some("clothes" | "shoes" | "second_hand" | "bag") => hint(&["roupas"], &["tira-facil"]),
            Some("books" | "stationery") => hint(&["papelaria"], &[]),
            Some("department_store") => hint(&["vitrine"], &["casa-do-carne"]),
            Some("optician" | "florist" | "furniture" | "lighting" | "kitchen") => {
                hint(&["vitrine"], &[])
            }
            Some("antiques" | "art") => hint(&["arte"], &[]),
            Some("laundry" | "dry_cleaning") => hint(&["lavanderia"], &[]),
            _ => None,
        };
        let by_amenity = || match tags.get("amenity") {
            Some("pharmacy") => hint(&["farmacia"], &["toma-que-passa"]),
            Some("place_of_worship") => hint(&["igreja"], &[]),
            Some("veterinary") => hint(&["pet"], &[]),
            Some("bank") => hint(&["servico"], &["eu-juro"]),
            Some("bar" | "pub") => hint(&["bar"], &[]),
            Some("cafe") => hint(&["padaria"], &["cafe-na-cama"]),
            Some("ice_cream") => hint(&["lanchonete"], &["lambe-duas"]),
            Some("dentist") => hint(&["servico"], &[]),
            Some("restaurant" | "fast_food") if cuisine(&["burger"]) => {
                hint(&["lanchonete"], BURGER)
            }
            Some("restaurant" | "fast_food") if cuisine(&["pizza", "italian"]) => {
                hint(&["pizzaria"], &["come-quieto"])
            }
            Some("restaurant" | "fast_food") if cuisine(&["japanese", "chinese", "asian"]) => {
                hint(&["oriental"], &[])
            }
            Some("restaurant") if cuisine(&["barbecue", "steak_house"]) => {
                hint(&["churrascaria"], &[])
            }
            Some("fast_food") if cuisine(&["chicken"]) => hint(&["lanchonete"], &["dona-penosa"]),
            Some("fast_food") if cuisine(&["arab"]) => hint(&["lanchonete"], &["abre-te-esfiha"]),
            Some("fast_food") if cuisine(&["sandwich"]) => {
                hint(&["lanchonete"], &["trinta-centimetros"])
            }
            Some("fast_food") => hint(&["lanchonete"], &[]),
            Some("restaurant") => hint(&["quilo"], &[]),
            _ => None,
        };
        let by_leisure = || match tags.get("leisure") {
            Some("fitness_centre" | "sports_centre") => hint(&["academia"], &["bomba-fit"]),
            _ => None,
        };
        by_shop.or_else(by_amenity).or_else(by_leisure)
    }
}

/// A front looking for whoever will rent it.
#[derive(Debug, Clone, Copy)]
pub struct Vacancy {
    pub at: P2,
    pub width: f64,
    pub seed: u64,
    /// Opens when the others close: always a bar.
    pub night: bool,
    pub corner: bool,
    /// The front room of a house.
    pub home: bool,
    pub zone: Zone,
    pub hint: Option<Hint>,
}

/// How much the width of the door says about the trade.
fn fits(trade: &str, width: f64) -> f64 {
    if width <= 4.0 {
        return match trade {
            "barbearia" | "manicure" | "celular" | "servico" => 2.0,
            "loterica" => 1.5,
            "mercadinho" | "quilo" | "academia" | "material" | "churrascaria" | "igreja" => 0.0,
            _ => 1.0,
        };
    }
    if width <= 7.0 {
        return match trade {
            "igreja" if width < 5.0 => 0.0,
            "academia" | "churrascaria" | "material" => 0.4,
            _ => 1.0,
        };
    }
    match trade {
        "academia" | "churrascaria" | "material" | "igreja" | "mercadinho" => 2.5,
        "manicure" | "celular" | "barbearia" => 0.2,
        _ => 1.0,
    }
}

/// Brands pay for the wide fronts and for the corners.
fn brand_fits(width: f64, corner: bool) -> f64 {
    let wide = match width {
        w if w <= 4.0 => 0.0,
        w if w < 5.0 => 0.3,
        w if w <= 7.0 => 1.0,
        _ => 2.5,
    };
    if corner { wide * 2.5 } else { wide }
}

/// How often each trade and each brand came out, for the summary.
#[derive(Debug, Default, Clone)]
pub struct Tally {
    /// Fronts by trade and market.
    pub trades: Vec<Vec<usize>>,
    /// Fronts by brand and market.
    pub brands: Vec<Vec<usize>>,
    pub adverts: Vec<usize>,
}

impl Tally {
    fn new(shops: &Shops) -> Self {
        let markets = shops.markets.len();
        Self {
            trades: vec![vec![0; markets]; shops.trades.len()],
            brands: vec![vec![0; markets]; shops.brands.len()],
            adverts: vec![0; shops.brands.len()],
        }
    }

    /// Trades down, markets across.
    pub fn table(&self, shops: &Shops) -> String {
        use std::fmt::Write;
        let mut s = format!("{:<20}", "fronts");
        for m in &shops.markets {
            let short: String = m.id.chars().take(7).collect();
            let _ = write!(s, "{short:>8}");
        }
        s.push_str("     all adverts\n");
        let mut row = |name: &str, counts: &[usize], adverts: Option<usize>| {
            let _ = write!(s, "{name:<20}");
            counts.iter().for_each(|n| {
                let _ = write!(s, "{n:>8}");
            });
            let _ = write!(s, "{:>8}", counts.iter().sum::<usize>());
            if let Some(n) = adverts {
                let _ = write!(s, "{n:>8}");
            }
            s.push('\n');
        };
        for (trade, counts) in shops.trades.iter().zip(&self.trades) {
            if counts.iter().any(|n| *n > 0) {
                row(&trade.id, counts, None);
            }
        }
        for ((brand, counts), adverts) in shops.brands.iter().zip(&self.brands).zip(&self.adverts) {
            row(&brand.id, counts, Some(*adverts));
        }
        let sum = |rows: &[Vec<usize>]| -> Vec<usize> {
            (0..shops.markets.len())
                .map(|m| rows.iter().map(|r| r[m]).sum())
                .collect()
        };
        row("all names", &sum(&self.trades), None);
        let adverts = self.adverts.iter().sum();
        row("all brands", &sum(&self.brands), Some(adverts));
        s
    }
}

/// The city as it fills up, one front after the other.
pub struct Stock<'a> {
    shops: &'a Shops,
    /// Where each trade and each name is so far.
    rented: Vec<(P2, usize, u8)>,
    near: Buckets,
    names: Vec<Vec<P2>>,
    brands: Vec<Vec<P2>>,
    adverts: Vec<Vec<P2>>,
    pub tally: Tally,
}

fn nearest(spots: &[P2], p: P2) -> f64 {
    spots.iter().map(|q| dist(*q, p)).fold(f64::MAX, f64::min)
}

/// One of the items, by weight.
fn drawn<T: Copy>(items: &[(T, f64)], luck: f64) -> Option<T> {
    let mut left = luck * items.iter().map(|i| i.1).sum::<f64>();
    let open = || items.iter().filter(|i| i.1 > 0.0);
    for (item, weight) in open() {
        left -= weight;
        if left < 0.0 {
            return Some(*item);
        }
    }
    open().next_back().map(|i| i.0)
}

impl<'a> Stock<'a> {
    pub fn new(shops: &'a Shops) -> Self {
        Self {
            shops,
            rented: Vec::new(),
            near: Buckets::default(),
            names: vec![Vec::new(); shops.names().count()],
            brands: vec![Vec::new(); shops.brands.len()],
            adverts: vec![Vec::new(); shops.brands.len()],
            tally: Tally::new(shops),
        }
    }

    pub fn rent(&mut self, v: &Vacancy) -> Sells {
        let market = v.zone.pick(v.seed);
        if v.night {
            let bar = self.shops.trade("bar").unwrap_or_default();
            return self.open(bar, market, v);
        }
        if let Some(hint) = v.hint {
            let free = |b: &usize| nearest(&self.brands[*b], v.at) >= SAME_BRAND_M;
            let brands: Vec<(usize, f64)> = hint
                .brands
                .iter()
                .filter_map(|id| self.shops.brand(id))
                .filter(free)
                .map(|b| (b, 1.0))
                .collect();
            if let Some(brand) = drawn(&brands, draw(v.seed, 702)) {
                return self.open_brand(brand, market, v.at);
            }
            let trades = hint.trades.iter().filter_map(|id| self.shops.trade(id));
            let trades: Vec<(usize, f64)> = trades.map(|t| (t, 1.0)).collect();
            if let Some(trade) = drawn(&trades, draw(v.seed, 703)) {
                return self.open(trade, market, v);
            }
        }
        if let Some(brand) = self.brand_for(market, v) {
            return self.open_brand(brand, market, v.at);
        }
        let trade = self.trade_for(market, v);
        self.open(trade, market, v)
    }

    fn brand_for(&self, market: usize, v: &Vacancy) -> Option<usize> {
        if v.home {
            return None;
        }
        let sells = &self.shops.markets[market];
        let others: u32 = sells.trades.values().sum();
        let mut chance = f64::from(sells.brands) * brand_fits(v.width, v.corner);
        let close = self
            .brands
            .iter()
            .any(|b| nearest(b, v.at) < BRANDS_APART_M);
        if close {
            chance *= BRANDS_TOGETHER;
        }
        if draw(v.seed, 704) * (chance + f64::from(others)) >= chance {
            return None;
        }
        let brands = self.shops.brands.iter().enumerate();
        let open: Vec<(usize, f64)> = brands
            .filter(|(b, brand)| brand.front && nearest(&self.brands[*b], v.at) >= SAME_BRAND_M)
            .map(|(b, brand)| {
                let liked = brand.likes.contains(&sells.id);
                (b, if liked { LIKED } else { 1.0 })
            })
            .collect();
        drawn(&open, draw(v.seed, 705))
    }

    fn trade_for(&self, market: usize, v: &Vacancy) -> usize {
        let sells = &self.shops.markets[market];
        let total: u32 = sells.trades.values().sum();
        let around: Vec<(f64, usize, u8)> = self
            .near
            .near(v.at, SAME_NAME_M)
            .into_iter()
            .map(|i| {
                let (p, trade, cell) = self.rented[i];
                (dist(p, v.at), trade, cell)
            })
            .collect();
        let mut plain = Vec::new();
        let mut choice = Vec::new();
        for (id, weight) in &sells.trades {
            if v.home && !AT_HOME.contains(&id.as_str()) {
                continue;
            }
            let Some(trade) = self.shops.trade(id) else {
                continue;
            };
            let weight = f64::from(*weight) * fits(id, v.width);
            plain.push((trade, weight));
            let known =
                v.zone.themed && f64::from(sells.trades[id]) >= KNOWN_FOR * f64::from(total);
            let next_door = around
                .iter()
                .any(|(d, t, _)| *t == trade && *d < NEXT_DOOR_M);
            let used_up = self.shops.cells_of(trade).all(|cell| {
                around
                    .iter()
                    .any(|(d, _, c)| *c == cell && *d < SAME_NAME_M)
            });
            let factor = match (known, used_up, next_door) {
                (true, ..) => 1.0,
                (_, true, _) => 0.0,
                (.., true) => NEXT_DOOR,
                _ => 1.0,
            };
            choice.push((trade, weight * factor));
        }
        let luck = draw(v.seed, 706);
        drawn(&choice, luck)
            .or_else(|| drawn(&plain, luck))
            .unwrap_or_default()
    }

    /// Takes the name of the trade that is farthest from here.
    fn open(&mut self, trade: usize, market: usize, v: &Vacancy) -> Sells {
        let far = |cell: &u8| {
            let away = nearest(&self.names[usize::from(*cell)], v.at);
            (away, draw(v.seed, 710 + u64::from(*cell)))
        };
        let cells = self.shops.cells_of(trade);
        let cell = cells
            .map(|c| (c, far(&c)))
            .max_by(|(_, a), (_, b)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map_or(0, |c| c.0);
        self.names[usize::from(cell)].push(v.at);
        let bounds = Rect::around([&v.at]);
        self.near.insert(self.rented.len(), &bounds);
        self.rented.push((v.at, trade, cell));
        self.tally.trades[trade][market] += 1;
        Sells::Name(cell)
    }

    fn open_brand(&mut self, brand: usize, market: usize, at: P2) -> Sells {
        self.brands[brand].push(at);
        self.tally.brands[brand][market] += 1;
        Sells::Brand(brand as u8)
    }

    /// The brand on a panel: one that is far from its own shops and adverts.
    pub fn advertise(&mut self, at: P2, zone: Zone, seed: u64) -> Option<u8> {
        /// Beyond this nobody remembers the last one.
        const FORGOTTEN_M: f64 = 1500.0;
        let market = &self.shops.markets[zone.pick(seed)].id;
        let brand = (0..self.shops.brands.len())
            .filter_map(|b| {
                let last = nearest(&self.adverts[b], at);
                if last.min(nearest(&self.brands[b], at)) < SAME_ADVERT_M {
                    return None;
                }
                let brand = &self.shops.brands[b];
                let liked = if brand.likes.contains(market) {
                    1.5
                } else {
                    1.0
                };
                // The ones without shops are only seen here.
                let only = if brand.front { 1.0 } else { 1.4 };
                let luck = 0.6 + 0.8 * draw(seed, 720 + b as u64);
                Some((b, last.min(FORGOTTEN_M) * liked * only * luck))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        self.adverts[brand].push(at);
        self.tally.adverts[brand] += 1;
        Some(brand as u8)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::sync::LazyLock;

    use super::*;
    use crate::geo::Projection;
    use crate::osm::Osm;
    use crate::plan::CITY;

    static SHOPS: LazyLock<Shops> = LazyLock::new(|| Shops::shipped().unwrap());

    fn zone(market: &str) -> Zone {
        let at = SHOPS.markets.iter().position(|m| m.id == market).unwrap();
        Zone::plain(at)
    }

    /// Both sides of a straight street, with doors as wide as in the city.
    fn row(market: &str, themed: bool, n: u64) -> Vec<Vacancy> {
        let mut along = 0.0;
        (0..n)
            .map(|k| {
                let width = 3.0 + 6.0 * draw(k, 1);
                along += width / 2.0;
                Vacancy {
                    at: [along, if k % 2 == 0 { 0.0 } else { 18.0 }],
                    width,
                    seed: hash_of(k),
                    night: false,
                    corner: k % 12 == 0,
                    home: false,
                    zone: Zone {
                        themed,
                        ..zone(market)
                    },
                    hint: None,
                }
            })
            .collect()
    }

    fn hash_of(k: u64) -> u64 {
        crate::geo::hash(k)
    }

    fn rent(row: &[Vacancy]) -> (Vec<Sells>, Tally) {
        let mut stock = Stock::new(&SHOPS);
        let sells = row.iter().map(|v| stock.rent(v)).collect();
        (sells, stock.tally)
    }

    fn trade(sells: Sells) -> &'static str {
        match sells {
            Sells::Name(cell) => &SHOPS.trade_of(cell).unwrap().id,
            Sells::Brand(_) => "",
        }
    }

    #[test]
    fn every_trade_and_brand_spoken_of_here_is_in_the_sheet() {
        for id in AT_HOME {
            assert!(SHOPS.trade(id).is_some(), "{id}");
            assert!(SHOPS.market("bairro").unwrap().trades.contains_key(id));
        }
        for (id, ..) in DISTRICTS {
            assert!(SHOPS.market(id).is_some(), "{id}");
        }
        let source = include_str!("trades.rs");
        let hints = source.split("impl Hint").nth(1).unwrap();
        let hints = hints.split("/// A front looking").next().unwrap();
        let mut found = 0;
        for call in hints.split("hint(").skip(1) {
            let call = call.split(')').next().unwrap();
            let [trades, brands] = [0, 1].map(|k| {
                let list = call.split("&[").nth(k + 1).unwrap_or_default();
                let list = list.split(']').next().unwrap_or_default();
                let ids: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
                ids
            });
            for id in trades {
                assert!(SHOPS.trade(id).is_some(), "{id}");
                found += 1;
            }
            for id in brands {
                assert!(SHOPS.brand(id).is_some(), "{id}");
            }
        }
        assert!(found > 25, "{found}");
    }

    #[test]
    fn brands_stand_far_apart_and_only_the_ones_with_shops_open_one() {
        let row = row("avenida", false, 900);
        let (sells, tally) = rent(&row);
        let mut spots: Vec<(u8, P2)> = Vec::new();
        for (v, s) in row.iter().zip(&sells) {
            if let Sells::Brand(b) = *s {
                assert!(SHOPS.brands[usize::from(b)].front);
                assert!(v.width > 4.0);
                let same = spots.iter().filter(|o| o.0 == b);
                assert!(same.into_iter().all(|o| dist(o.1, v.at) >= SAME_BRAND_M));
                spots.push((b, v.at));
            }
        }
        // About one for each block of a hundred metres, on each side.
        let length = row.last().unwrap().at[0];
        let each = length / spots.len() as f64;
        assert!(
            (35.0..80.0).contains(&each),
            "one every {each} m, {}",
            spots.len()
        );
        let counted: usize = tally.brands.iter().flatten().sum();
        assert_eq!(counted, spots.len());
    }

    #[test]
    fn a_name_is_not_seen_twice_at_a_time() {
        for market in ["avenida", "comercio", "bairro"] {
            let row = row(market, false, 600);
            let (sells, _) = rent(&row);
            for (i, a) in sells.iter().enumerate() {
                for (j, b) in sells.iter().enumerate().skip(i + 1) {
                    let near = dist(row[i].at, row[j].at) < SAME_NAME_M;
                    assert!(!near || a != b, "{market}: {a:?} at {i} and {j}");
                }
            }
        }
    }

    #[test]
    fn a_street_known_for_a_trade_is_full_of_it() {
        let share = |market: &str, themed: bool, trades: &[&str]| {
            let (sells, _) = rent(&row(market, themed, 400));
            let known = sells.iter().filter(|s| trades.contains(&trade(**s)));
            known.count() as f64 / 400.0
        };
        let cars = share("autopecas", true, &["oficina", "som"]);
        assert!(cars > 0.45, "{cars}");
        let lanterns = share("liberdade", true, &["oriental"]);
        assert!(lanterns > 0.35, "{lanterns}");
        // Elsewhere the same trade does not stand in rows.
        let (sells, _) = rent(&row("comercio", false, 400));
        let pairs = sells.windows(3);
        let rows = pairs.filter(|w| !trade(w[0]).is_empty() && trade(w[0]) == trade(w[2]));
        assert!(rows.count() < 24);
    }

    #[test]
    fn a_door_is_wide_enough_for_what_it_sells() {
        let row = row("bairro", false, 1500);
        let (sells, _) = rent(&row);
        for (v, s) in row.iter().zip(sells) {
            let trade = trade(s);
            assert!(trade != "igreja" || v.width >= 5.0);
            assert!(trade != "mercadinho" || v.width > 4.0);
        }
    }

    #[test]
    fn the_front_room_of_a_house_sells_what_neighbours_need() {
        let mut row = row("bairro", false, 500);
        row.iter_mut().for_each(|v| v.home = true);
        let (sells, _) = rent(&row);
        assert!(sells.iter().all(|s| AT_HOME.contains(&trade(*s))));
    }

    #[test]
    fn a_shop_open_by_night_is_a_bar_whatever_the_street() {
        let mut row = row("autopecas", true, 60);
        row.iter_mut().for_each(|v| v.night = true);
        let (sells, _) = rent(&row);
        assert!(sells.iter().all(|s| trade(*s) == "bar"));
    }

    #[test]
    fn the_map_says_what_kind_of_shop_it_was() {
        let tags = |k: &str, v: &str| {
            let xml = format!(
                r#"<osm><node id="1" lat="-23.55" lon="-46.65"/>
                <node id="2" lat="-23.56" lon="-46.65"/>
                <way id="3"><nd ref="1"/><nd ref="2"/><tag k="{k}" v="{v}"/>
                <tag k="name" v="Padaria Real"/></way></osm>"#
            );
            let projection = Projection::new(crate::build::ORIGIN.0, crate::build::ORIGIN.1);
            let osm = Osm::parse(&xml, projection).unwrap();
            osm.ways[0].tags.clone()
        };
        let mut row = row("avenida", false, 3);
        let bank = Hint::of(&tags("amenity", "bank"));
        row.iter_mut().for_each(|v| v.hint = bank);
        let (sells, _) = rent(&row);
        assert_eq!(
            sells[0],
            Sells::Brand(SHOPS.brand("eu-juro").unwrap() as u8)
        );
        // The second is too near for the same brand.
        assert_eq!(trade(sells[1]), "servico");
        row[0].hint = Hint::of(&tags("shop", "butcher"));
        assert_eq!(trade(rent(&row).0[0]), "acougue");
        assert_eq!(Hint::of(&tags("office", "yes")), None);
    }

    #[test]
    fn adverts_of_a_brand_keep_away_from_each_other_and_from_its_shops() {
        let mut stock = Stock::new(&SHOPS);
        let shops: Vec<(Sells, P2)> = row("avenida", false, 200)
            .iter()
            .map(|v| (stock.rent(v), v.at))
            .collect();
        let mut seen: Vec<(u8, P2)> = Vec::new();
        for k in 0..60 {
            let at = [f64::from(k) * 12.0, 5.0];
            let brand = stock.advertise(at, zone("avenida"), u64::from(k as u32));
            let Some(brand) = brand else {
                continue;
            };
            let near = |p: P2| dist(p, at) < SAME_ADVERT_M;
            assert!(!seen.iter().any(|o| o.0 == brand && near(o.1)));
            let shop = |s: &(Sells, P2)| s.0 == Sells::Brand(brand) && near(s.1);
            assert!(!shops.iter().any(shop));
            seen.push((brand, at));
        }
        assert!(seen.len() > 50);
        // Brands without shops only appear here.
        let only = |b: u8| !SHOPS.brands[usize::from(b)].front;
        assert!(seen.iter().any(|s| only(s.0)));
    }

    /// The raw data of the Paulista is not in the repository: without it there is
    /// nothing to compare the list with. The Vila brings its own.
    #[test]
    fn every_street_of_the_list_that_the_plan_keeps_is_a_street_of_the_map() {
        let raw = concat!(env!("CARGO_MANIFEST_DIR"), "/../../generated/world/raw/");
        let files =
            ["paulista.osm", "centro.osm"].map(|f| std::fs::read_to_string(raw.to_owned() + f));
        let [Ok(a), Ok(b)] = files else {
            return;
        };
        if cfg!(debug_assertions) {
            // Minutes without the optimizer.
            return;
        }
        let vila = concat!(env!("CARGO_MANIFEST_DIR"), "/areas/madalena/map.osm.gz");
        let vila = crate::area::unpacked(vila.as_ref()).unwrap();
        let projection = Projection::new(crate::build::ORIGIN.0, crate::build::ORIGIN.1);
        let mut osm = Osm::join(&[a, b, vila], projection).unwrap();
        let missing = |osm: &Osm| {
            let net = Network::build(osm, &[], &Buckets::default());
            Markets::new(&SHOPS, &net, |p| p).unwrap().missing
        };
        assert_eq!(missing(&osm), Vec::<String>::new(), "misspelt");
        crate::shrink::apply(&mut osm, &CITY, &crate::plan::REGION.rect(), None);
        let lost = missing(&osm);
        let kept = |s: &String| CITY.streets.contains(&s.as_str());
        assert!(!lost.iter().any(kept), "{lost:?}");
    }
}
