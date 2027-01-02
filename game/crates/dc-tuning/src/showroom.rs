//! The cars there are.

use dc_vehicle::VehicleSpec;
use serde::Deserialize;

use crate::paint::Paint;
use crate::part::Part;
use crate::setup::Setup;

const SHEET: &str = include_str!("../../../data/cars/showroom.toml");
/// Written by `build.rs`: the name and the text of every other sheet of the folder.
const CHASSIS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/cars.rs"));

/// A car of the game, as it leaves the factory.
#[derive(Debug, Clone)]
pub struct CarModel {
    /// Name of its sheet and of its meshes.
    pub id: String,
    /// Texts of the game, in Portuguese.
    pub brand: String,
    pub name: String,
    pub about: String,
    pub year: u32,
    /// Whole reais.
    pub price: u32,
    /// A career can start with it.
    pub starter: bool,
    /// The player can have it. The police keep theirs.
    pub for_sale: bool,
    /// Factory colour.
    pub paint: &'static Paint,
    /// Its lines and its tail, as the parts ask for them: `round` or `square`, and
    /// `hatch`, `trunk` or `bed`. Without words, every part goes with it.
    pub body: Vec<String>,
    /// Ids of the parts that would look silly on it all the same.
    pub without: Vec<String>,
    pub chassis: VehicleSpec,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Showroom {
    car: Vec<Line>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    id: String,
    brand: String,
    name: String,
    about: String,
    year: u32,
    price: u32,
    #[serde(default)]
    starter: bool,
    #[serde(default = "yes")]
    for_sale: bool,
    paint: String,
    #[serde(default)]
    body: Vec<String>,
    #[serde(default)]
    without: Vec<String>,
}

fn yes() -> bool {
    true
}

impl CarModel {
    /// The cars that ship with the game, in the order to show them.
    pub fn shipped() -> Result<Vec<Self>, String> {
        let sheet: Showroom = toml::from_str(SHEET).map_err(|e| format!("showroom.toml: {e}"))?;
        sheet.car.into_iter().map(Self::build).collect()
    }

    pub fn price_cents(&self) -> i64 {
        i64::from(self.price) * 100
    }

    /// Whether the shop offers this part to whoever comes in with this car.
    pub fn suits(&self, part: &Part) -> bool {
        let fits_lines = self.body.is_empty() || part.body.iter().all(|w| self.body.contains(w));
        fits_lines && !self.without.contains(&part.id)
    }

    /// One of these with nothing changed on it.
    pub fn stock(&self) -> Setup {
        let mut setup = Setup::stock(&self.id);
        self.paint.id.clone_into(&mut setup.paint);
        setup
    }

    fn build(line: Line) -> Result<Self, String> {
        let id = line.id;
        let text = CHASSIS.iter().find(|(name, _)| *name == id);
        let (_, text) = text.ok_or_else(|| format!("no sheet for the car {id}"))?;
        let chassis = VehicleSpec::from_toml(text).map_err(|e| format!("{id}.toml: {e}"))?;
        let paint = Paint::ALL.iter().find(|p| p.id == line.paint);
        Ok(Self {
            brand: line.brand,
            name: line.name,
            about: line.about,
            year: line.year,
            price: line.price,
            starter: line.starter,
            for_sale: line.for_sale,
            paint: paint.ok_or_else(|| format!("{id}: no paint {}", line.paint))?,
            body: line.body,
            without: line.without,
            chassis,
            id,
        })
    }
}
