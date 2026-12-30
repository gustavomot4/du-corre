//! What the streets of Vila Madalena and Pinheiros have of their own: the alley of
//! the paintings, the walls painted round it and the corners full of bars.
//! `docs/vila-madalena.md` says where it comes from.

use crate::geo::{P2, Rect, add, dist, dot, draw, mul, right, sub, unit};
use crate::osm::Osm;
use crate::streets::{Edge, Network};

/// A street with painted walls: where, how far from there, and the share of its
/// buildings that are.
struct Painted {
    street: &'static str,
    at: P2,
    reach: f64,
    share: f64,
}

const fn painted(street: &'static str, at: P2, reach: f64, share: f64) -> Painted {
    Painted {
        street,
        at,
        reach,
        share,
    }
}

const ALLEY: P2 = [-3150.0, -545.0];
const PAINTED: [Painted; 12] = [
    painted("Beco dos Grafites", ALLEY, 200.0, 1.0),
    painted("Rua Gonçalo Afonso", ALLEY, 200.0, 1.0),
    painted("Rua Medeiros de Albuquerque", ALLEY, 130.0, 1.0),
    painted("Travessa Alonso", ALLEY, 130.0, 1.0),
    painted("Rua Medeiros de Albuquerque", ALLEY, 400.0, 0.35),
    painted("Rua Aspicuelta", ALLEY, 500.0, 0.22),
    painted("Rua Harmonia", ALLEY, 500.0, 0.25),
    painted("Rua Girassol", ALLEY, 600.0, 0.16),
    painted("Rua Fidalga", ALLEY, 600.0, 0.16),
    painted("Rua Luís Murat", ALLEY, 400.0, 0.30),
    painted("Rua Belmiro Braga", [-3270.0, -100.0], 400.0, 0.40),
    painted("Rua Cardeal Arcoverde", [-3000.0, -350.0], 260.0, 0.20),
];
/// None of them is outside, m.
const AROUND: Rect = Rect {
    min: [-3800.0, -1200.0],
    max: [-2600.0, 350.0],
};
/// From the sidewalk back to a wall that still belongs to the street, m.
const SET_BACK_M: f64 = 6.0;

/// Pavements of the alley, as narrow as in its photographs, m.
const SIDEWALKS: [(&str, f64); 2] = [("Beco dos Grafites", 0.9), ("Rua Gonçalo Afonso", 1.2)];

/// Two points of the Avenida Rebouças in the real city, which it runs nearly
/// straight between.
const REBOUCAS: [P2; 2] = [[-1174.0, -374.0], [-4231.0, 1417.0]];

/// Whether a point of the real city is on the far side of the Avenida Rebouças: in
/// Pinheiros, not in the Jardins, whose shops are others.
pub fn is_past_reboucas(real: P2) -> bool {
    let [a, b] = REBOUCAS;
    real[0] < a[0] && dot(right(sub(b, a)), sub(real, a)) > 0.0
}

/// The grounds of the Faculdade de Medicina, which the map has as one bare lot.
const COLLEGE: i64 = 176_499_520;
/// Of the areas laid there: the courts, then the lawns.
pub const COURTS: [i64; 2] = [900_000_000_000_190, 900_000_000_000_191];
const FIRST_LAWN: i64 = 900_000_000_000_192;
/// The corner of the first twin in the real city and which way its front runs; the
/// other one stands `TWIN_M` further.
const COLLEGE_CORNER: P2 = [-1505.5, -744.7];
const COLLEGE_WAY: P2 = [0.9124, 0.4092];
const TWIN_M: f64 = 79.4;
/// Along the front and away from the avenue, m, from photographs of the garden.
const COURT: [P2; 2] = [[25.0, 44.5], [-37.0, 0.4]];
const LAWNS: [[P2; 2]; 4] = [
    [[2.0, 23.5], [-37.0, -5.0]],
    [[46.0, 67.0], [-37.0, -13.0]],
    [[2.0, 25.5], [3.0, 32.0]],
    [[44.0, 64.0], [3.0, 32.0]],
];

/// Lays the gardens before the college, where the map has it.
pub fn plant(osm: &mut Osm) {
    if !osm.areas.iter().any(|a| a.id == COLLEGE) {
        return;
    }
    let away = right(COLLEGE_WAY);
    let ring = |[u, v]: [P2; 2], twin: usize| {
        let shift = twin as f64 * TWIN_M;
        [[0, 0], [1, 0], [1, 1], [0, 1]]
            .map(|[i, j]| {
                let along = mul(COLLEGE_WAY, u[i] + shift);
                add(COLLEGE_CORNER, add(along, mul(away, v[j])))
            })
            .to_vec()
    };
    let mut id = FIRST_LAWN;
    for (twin, court) in COURTS.into_iter().enumerate() {
        osm.lay(court, ("leisure", "square"), ring(COURT, twin));
        for lawn in LAWNS {
            osm.lay(id, ("leisure", "park"), ring(lawn, twin));
            id += 1;
        }
    }
}

/// Whether a building may have any.
pub fn is_near(p: P2) -> bool {
    AROUND.contains(p)
}

pub fn sidewalk(e: &Edge) -> Option<f64> {
    let own = SIDEWALKS.iter().find(|(name, _)| *name == e.name);
    own.map(|(_, wide)| *wide)
}

/// Streets of bars, and the share of the shops that open at night.
pub const NIGHT_STREETS: [(&str, f64); 9] = [
    ("Rua Aspicuelta", 0.60),
    ("Rua Mourato Coelho", 0.45),
    ("Rua Fidalga", 0.45),
    ("Rua Wisard", 0.45),
    ("Rua Inácio Pereira da Rocha", 0.30),
    ("Rua Fradique Coutinho", 0.25),
    ("Rua Girassol", 0.20),
    ("Rua Harmonia", 0.20),
    ("Rua dos Pinheiros", 0.30),
];
/// Those where the tables take the pavement.
const LIVELY: [&str; 3] = ["Rua Aspicuelta", "Rua Fidalga", "Rua Mourato Coelho"];
/// Where they do, m.
const LIVELY_AT: (P2, f64) = ([-3480.0, -480.0], 560.0);

pub fn is_nightlife(e: &Edge) -> bool {
    let (at, reach) = LIVELY_AT;
    LIVELY.contains(&e.name.as_str()) && dist(e.at(e.length() / 2.0).0, at) < reach
}

/// Whether the wall behind this point is one of paintings from end to end, without
/// windows. By the `luck` of its building, or without it only in the alley itself,
/// where nobody has a door.
pub fn is_painted(net: &Network, luck: Option<u64>, middle: P2, outward: P2) -> bool {
    if !AROUND.contains(middle) {
        return false;
    }
    let ahead = add(middle, mul(outward, 1.0));
    let near = net
        .near(ahead, SET_BACK_M + 10.0)
        .into_iter()
        .filter_map(|i| {
            let e = &net.edges[i];
            let (s, d) = e.nearest(ahead);
            let (p, _, half) = e.at(s);
            let away = d - half - crate::ground::sidewalk_width(e);
            let towards = dot(unit(sub(p, middle)), outward) > 0.5;
            (!e.bridge && towards && away < SET_BACK_M).then_some((away, e))
        });
    let Some((_, e)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else {
        return false;
    };
    let share = PAINTED
        .iter()
        .find(|p| p.street == e.name && dist(p.at, middle) < p.reach)
        .map_or(0.0, |p| p.share);
    share >= 1.0 || luck.is_some_and(|luck| draw(luck, 960) < share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reboucas_parts_pinheiros_from_the_jardins() {
        // Largo da Batata and Rua Aspicuelta; Rua Oscar Freire and the avenue itself.
        assert!(is_past_reboucas([-3900.0, 400.0]));
        assert!(is_past_reboucas([-3450.0, -600.0]));
        assert!(!is_past_reboucas([-1300.0, 300.0]));
        assert!(!is_past_reboucas([-300.0, -100.0]));
    }

    #[test]
    fn every_painted_street_is_inside_the_bounds() {
        for p in &PAINTED {
            assert!(is_near(p.at), "{}", p.street);
            assert!((0.0..=1.0).contains(&p.share));
        }
    }
}
