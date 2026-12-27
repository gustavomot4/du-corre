//! How busy each street is, for whatever piles up where people pass.

use std::collections::HashMap;

use crate::shops::Shops;
use crate::streets::{Street, StreetClass, StreetGraph};

/// Posts stand within a cell of the street they belong to, m.
const CELL_M: f32 = 12.0;
const NOWHERE: f32 = 0.2;

/// Looked up for every post of a block as it comes in, so it is a grid and not a
/// search through the streets.
#[derive(Debug, Clone, Default)]
pub struct Bustle(HashMap<(i32, i32), f32>);

fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL_M).floor() as i32, (z / CELL_M).floor() as i32)
}

fn share(street: &Street, shops: Option<&Shops>) -> f32 {
    if shops.is_some_and(|s| s.market_of_street(&street.name).is_some()) {
        return 1.0;
    }
    match street.class {
        StreetClass::Primary | StreetClass::Secondary | StreetClass::Tertiary => 0.65,
        StreetClass::Residential => 0.35,
        StreetClass::Trunk | StreetClass::Service => NOWHERE,
    }
}

impl Bustle {
    pub fn new(graph: &StreetGraph) -> Self {
        let shops = Shops::shipped().ok();
        let mut cells = HashMap::new();
        for street in &graph.streets {
            let share = share(street, shops.as_ref());
            for w in street.points.windows(2) {
                let (dx, dz) = (w[1][0] - w[0][0], w[1][2] - w[0][2]);
                let steps = (dx.hypot(dz) / (CELL_M * 0.5)).ceil().max(1.0);
                for k in 0..=steps as usize {
                    let t = k as f32 / steps;
                    let (i, j) = cell(w[0][0] + dx * t, w[0][2] + dz * t);
                    // Wide avenues have their posts a cell away.
                    for at in (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))) {
                        let known: &mut f32 = cells.entry(at).or_insert(share);
                        *known = known.max(share);
                    }
                }
            }
        }
        Self(cells)
    }

    /// From 0, where nobody goes, to 1, for the streets known by what they sell.
    pub fn at(&self, [x, z]: [f32; 2]) -> f32 {
        self.0.get(&cell(x, z)).copied().unwrap_or(NOWHERE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn street(name: &str, class: StreetClass, z: f32) -> Street {
        Street {
            name: name.to_owned(),
            class,
            width_m: 9.0,
            one_way: false,
            bus_lane: false,
            start_node: 0,
            end_node: 1,
            points: vec![[0.0, 0.0, z], [200.0, 0.0, z]],
        }
    }

    #[test]
    fn a_street_of_shops_is_busier_than_one_of_houses() {
        let bustle = Bustle::new(&StreetGraph {
            streets: vec![
                street("Rua Augusta", StreetClass::Tertiary, 0.0),
                street("Rua Sem Nome", StreetClass::Residential, 200.0),
            ],
        });
        let (shops, houses) = (bustle.at([90.0, 6.0]), bustle.at([90.0, 206.0]));
        assert!(shops > houses && houses > bustle.at([90.0, 100.0]));
        assert_eq!(shops, 1.0);
    }
}
