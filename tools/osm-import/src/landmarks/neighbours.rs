//! The houses that stand beside the famous ones and are half of their picture:
//! which they are in the map and what the survey does not say. How each is drawn
//! is in `neighbour_looks.gdshaderinc`: change both together. Measures and tones
//! come from photographs that were only looked at (docs/mapa.md).

use super::Landmark;

/// A ledge round the house: its foot over the street, or below the top when it is
/// negative, how tall it is and how far it stands out, m.
type Ledge = (f64, f64, f64);

pub(super) struct Neighbour {
    pub(super) id: i64,
    pub(super) landmark: Landmark,
    /// Of the walls, where the survey has none.
    pub(super) height: Option<f64>,
    pub(super) bay: f64,
    pub(super) ledges: &'static [Ledge],
}

pub(super) const NEIGHBOURS: [Neighbour; 10] = [
    // Edifício Alexandre Mackenzie, of the Light, 1929.
    Neighbour {
        id: 421_318_705,
        landmark: Landmark::Mackenzie,
        height: Some(44.0),
        bay: 3.9,
        ledges: &[
            (10.0, 0.6, 0.35),
            (25.4, 1.1, 0.7),
            (34.8, 0.45, 0.3),
            (-3.2, 1.0, 1.15),
            (-0.4, 0.4, 0.2),
        ],
    },
    // Edifício João Brícola, 1939: the tower, and its foot along the square.
    Neighbour {
        id: 421_318_900,
        landmark: Landmark::Bricola,
        height: None,
        bay: 3.1,
        ledges: &[(4.2, 0.5, 1.9), (-0.5, 0.5, 0.15)],
    },
    Neighbour {
        id: 421_318_911,
        landmark: Landmark::BricolaFoot,
        height: None,
        bay: 5.2,
        ledges: &[(4.2, 0.5, 1.9), (8.0, 0.3, 0.25), (-0.5, 0.5, 0.2)],
    },
    // The hotel Esplanada, 1923, and the wing behind it.
    Neighbour {
        id: 421_318_887,
        landmark: Landmark::Esplanada,
        height: Some(34.5),
        bay: 3.3,
        ledges: &[
            (5.0, 0.5, 0.35),
            (20.0, 0.5, 0.45),
            (-1.5, 0.7, 0.9),
            (-0.3, 0.3, 0.2),
        ],
    },
    Neighbour {
        id: 421_318_893,
        landmark: Landmark::EsplanadaWing,
        height: None,
        bay: 3.3,
        ledges: &[(5.0, 0.4, 0.3), (-1.2, 0.6, 0.6)],
    },
    // CBI Esplanada, 1951.
    Neighbour {
        id: 370_497_536,
        landmark: Landmark::Cbi,
        height: None,
        bay: 2.35,
        ledges: &[(5.4, 0.6, 0.5), (-0.6, 0.6, 0.3)],
    },
    // The glass one at the corner of Barão de Itapetininga, 18.
    Neighbour {
        id: 421_318_943,
        landmark: Landmark::GlassCorner,
        height: None,
        bay: 1.75,
        ledges: &[(4.7, 0.7, 0.5), (-3.4, 0.25, 0.12), (-0.3, 0.3, 0.12)],
    },
    // Prédio Glória, 1928.
    Neighbour {
        id: 421_318_810,
        landmark: Landmark::Gloria,
        height: None,
        bay: 5.4,
        ledges: &[
            (5.7, 0.45, 0.35),
            (-7.1, 0.7, 0.95),
            (-5.6, 0.25, 0.75),
            (-0.4, 0.4, 0.3),
        ],
    },
    // Palácio do Comércio, 1959: the tower and the foot it stands on.
    Neighbour {
        id: 180_588_183,
        landmark: Landmark::Commerce,
        height: None,
        bay: 1.65,
        ledges: &[(-2.4, 0.25, 0.15), (-0.4, 0.4, 0.2)],
    },
    Neighbour {
        id: 421_318_650,
        landmark: Landmark::CommerceFoot,
        height: None,
        bay: 1.65,
        ledges: &[(5.8, 0.7, 0.6), (-0.4, 0.4, 0.25)],
    },
];

pub(super) fn at(id: i64) -> Option<&'static Neighbour> {
    NEIGHBOURS.iter().find(|n| n.id == id)
}

pub(super) fn of(landmark: Landmark) -> Option<&'static Neighbour> {
    NEIGHBOURS.iter().find(|n| n.landmark == landmark)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The number of the first of them, as `FIRST_NEIGHBOUR` in the shader.
    const FIRST: u8 = 64;

    #[test]
    fn their_numbers_are_the_ones_the_shader_draws() {
        for (i, n) in NEIGHBOURS.iter().enumerate() {
            assert_eq!(n.landmark as u8, FIRST + i as u8);
            assert_eq!(of(n.landmark).map(|o| o.id), Some(n.id));
            assert!(!super::super::is_repeated(n.id));
        }
    }
}
