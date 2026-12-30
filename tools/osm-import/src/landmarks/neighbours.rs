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

pub(super) const NEIGHBOURS: [Neighbour; 38] = [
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
    // The ochre one on the west side of Praça da Sé, on arches.
    Neighbour {
        id: -6_321_609,
        landmark: Landmark::OchreHouse,
        height: None,
        bay: 3.1,
        ledges: &[(6.00, 0.50, 0.45), (24.00, 0.40, 0.35), (-0.60, 0.60, 0.70)],
    },
    // Palacete São Paulo, 1924, with the dome on its corner.
    Neighbour {
        id: 425_456_189,
        landmark: Landmark::PalaceteSaoPaulo,
        height: None,
        bay: 5.2,
        ledges: &[(6.80, 0.50, 0.50), (-6.20, 0.80, 0.95), (-0.40, 0.40, 0.30)],
    },
    // Both corners of Senador Feijó.
    Neighbour {
        id: 425_456_039,
        landmark: Landmark::FeijoCorner,
        height: None,
        bay: 3.3,
        ledges: &[(5.30, 0.40, 0.30), (-0.80, 0.60, 0.50)],
    },
    Neighbour {
        id: 425_456_356,
        landmark: Landmark::CathedralCorner,
        height: None,
        bay: 3.0,
        ledges: &[(5.50, 0.40, 0.30), (-0.60, 0.50, 0.35)],
    },
    // Edifício Augusto Gazeau, with balconies round the corner.
    Neighbour {
        id: 425_456_027,
        landmark: Landmark::Gazeau,
        height: None,
        bay: 3.0,
        ledges: &[
            (4.60, 0.40, 0.60),
            (8.20, 0.25, 0.70),
            (11.50, 0.25, 0.70),
            (-1.00, 0.40, 0.70),
        ],
    },
    // Edifício Henriqueta Bueno.
    Neighbour {
        id: 425_456_433,
        landmark: Landmark::Henriqueta,
        height: None,
        bay: 3.4,
        ledges: &[(4.80, 0.40, 0.30), (-0.50, 0.50, 0.30)],
    },
    // The grey one on the corner of Filipe de Oliveira.
    Neighbour {
        id: 425_459_306,
        landmark: Landmark::EastCorner,
        height: None,
        bay: 3.3,
        ledges: &[(5.00, 0.40, 0.40), (-0.60, 0.60, 0.40)],
    },
    // The bank of 1939, light over a foot of black granite.
    Neighbour {
        id: -6_325_652,
        landmark: Landmark::Caixa,
        height: None,
        bay: 3.7,
        ledges: &[(8.60, 0.50, 0.25), (-1.20, 0.50, 0.50)],
    },
    // Edifício Rolim, 1928: balconies one over the other, and its tower.
    Neighbour {
        id: 1_463_640_973,
        landmark: Landmark::Rolim,
        height: None,
        bay: 2.7,
        ledges: &[
            (7.60, 0.50, 0.80),
            (11.20, 0.30, 0.65),
            (14.40, 0.30, 0.65),
            (17.60, 0.30, 0.65),
            (20.80, 0.30, 0.65),
            (24.00, 0.30, 0.65),
            (27.20, 0.30, 0.65),
            (30.40, 0.30, 0.65),
            (33.60, 0.30, 0.65),
            (-2.00, 0.50, 0.90),
        ],
    },
    Neighbour {
        id: 1_323_616_031,
        landmark: Landmark::RolimTower,
        height: None,
        bay: 2.2,
        ledges: &[(-1.00, 0.40, 0.30)],
    },
    // Palácio da Justiça, 1933.
    Neighbour {
        id: -6_321_638,
        landmark: Landmark::Justice,
        height: None,
        bay: 4.9,
        ledges: &[(7.00, 0.60, 0.35), (19.60, 0.80, 0.60), (-0.80, 0.80, 1.20)],
    },
    // Edifício São Frederico.
    Neighbour {
        id: 425_456_224,
        landmark: Landmark::SaoFrederico,
        height: None,
        bay: 3.2,
        ledges: &[(4.70, 0.40, 0.35), (-0.70, 0.60, 0.60)],
    },
    // The curved one at the far end of the square.
    Neighbour {
        id: -6_325_666,
        landmark: Landmark::HotelCurve,
        height: None,
        bay: 3.4,
        ledges: &[(4.80, 0.40, 0.50), (-0.50, 0.40, 0.25)],
    },
    // Edifício Bahia, between it and the cathedral.
    Neighbour {
        id: 425_456_151,
        landmark: Landmark::Bahia,
        height: None,
        bay: 3.2,
        ledges: &[(4.7, 0.4, 0.4), (-0.7, 0.4, 0.4)],
    },
    // The two after the Palacete, towards the Rua Direita.
    Neighbour {
        id: 425_456_178,
        landmark: Landmark::SquareCream,
        height: None,
        bay: 2.9,
        ledges: &[(4.8, 0.4, 0.6), (-0.6, 0.4, 0.35)],
    },
    Neighbour {
        id: 425_456_136,
        landmark: Landmark::SquareBrown,
        height: None,
        bay: 3.0,
        ledges: &[(4.8, 0.4, 0.6), (-0.6, 0.4, 0.35)],
    },
    // The two offices of Justice, by Ramos de Azevedo, 1891 and 1896.
    Neighbour {
        id: 75_531_453,
        landmark: Landmark::OfficeNorth,
        height: None,
        bay: 3.25,
        ledges: &[(5.9, 0.5, 0.35), (14.9, 0.4, 0.5), (15.3, 0.3, 0.8)],
    },
    Neighbour {
        id: 75_531_452,
        landmark: Landmark::OfficeEast,
        height: None,
        bay: 3.25,
        ledges: &[(5.9, 0.5, 0.35), (14.9, 0.4, 0.5), (15.3, 0.3, 0.8)],
    },
    // The first civil court of appeal.
    Neighbour {
        id: 96_124_509,
        landmark: Landmark::OldCourt,
        height: None,
        bay: 3.4,
        ledges: &[
            (7.0, 0.7, 0.55),
            (11.0, 0.4, 0.3),
            (-6.2, 0.8, 1.0),
            (-0.6, 0.6, 0.6),
        ],
    },
    // The dark one with the round corner, at the Rua Anchieta.
    Neighbour {
        id: 425_691_898,
        landmark: Landmark::DarkCorner,
        height: None,
        bay: 3.0,
        ledges: &[
            (4.9, 0.4, 0.4),
            (8.4, 0.4, 0.5),
            (-4.0, 0.4, 0.5),
            (-0.6, 0.6, 0.8),
        ],
    },
    // Casa Número Um, 1880s.
    Neighbour {
        id: 205_784_137,
        landmark: Landmark::HouseOne,
        height: None,
        bay: 2.6,
        ledges: &[(4.3, 0.3, 0.2), (8.4, 0.3, 0.2), (-0.8, 0.5, 0.5)],
    },
    // Edifício Renata Sampaio Ferreira, 1956.
    Neighbour {
        id: 352_147_216,
        landmark: Landmark::RenataSampaio,
        height: None,
        bay: 3.0,
        ledges: &[(5.2, 0.5, 0.6), (-0.5, 0.5, 0.35)],
    },
    // Banco de São Paulo, 1938, green granite at the street.
    Neighbour {
        id: 425_691_583,
        landmark: Landmark::BankOfSaoPaulo,
        height: None,
        bay: 3.6,
        ledges: &[(7.2, 0.5, 0.35), (-7.4, 0.5, 0.5), (-0.6, 0.6, 0.4)],
    },
    // The round balconies at the corner of Rua São Bento.
    Neighbour {
        id: 425_691_623,
        landmark: Landmark::RoundBalconies,
        height: None,
        bay: 3.2,
        ledges: &[
            (4.6, 0.5, 1.1),
            (8.8, 0.9, 0.9),
            (12.1, 0.9, 0.9),
            (15.5, 0.9, 0.9),
            (18.8, 0.9, 0.9),
            (22.2, 0.9, 0.9),
            (25.5, 0.9, 0.9),
            (28.9, 0.9, 0.9),
            (-0.5, 0.5, 0.4),
        ],
    },
    // The round corner of Rua Quinze de Novembro with Rua João Brícola.
    Neighbour {
        id: 425_691_601,
        landmark: Landmark::RoundOfQuinze,
        height: None,
        bay: 3.0,
        ledges: &[(4.8, 0.5, 0.7), (-4.2, 0.5, 0.5), (-0.5, 0.5, 0.4)],
    },
    // The exchange.
    Neighbour {
        id: 425_691_586,
        landmark: Landmark::Exchange,
        height: None,
        bay: 3.8,
        ledges: &[(7.6, 0.6, 0.45), (-3.0, 0.7, 0.8), (-0.6, 0.6, 0.4)],
    },
    // The old row of Rua Mauá, before the station.
    Neighbour {
        id: 330_229_519,
        landmark: Landmark::MauaRow,
        height: None,
        bay: 3.4,
        ledges: &[(4.9, 0.4, 0.3), (-1.0, 0.6, 0.6)],
    },
    // The offices of the railway, west of it.
    Neighbour {
        id: 453_408_816,
        landmark: Landmark::RailOffices,
        height: None,
        bay: 3.6,
        ledges: &[(5.6, 0.5, 0.35), (11.2, 0.4, 0.3), (-1.2, 0.8, 0.8)],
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

    /// The numbers of the first of them, as `FIRST_NEIGHBOUR` and `SECOND_NEIGHBOUR`
    /// in the shader, and how many the first list has.
    const FIRST: u8 = 64;
    const SECOND: u8 = 176;
    const BEFORE: u8 = 32;

    #[test]
    fn their_numbers_are_the_ones_the_shader_draws() {
        for (i, n) in NEIGHBOURS.iter().enumerate() {
            let i = i as u8;
            let number = if i < BEFORE {
                FIRST + i
            } else {
                SECOND + i - BEFORE
            };
            assert_eq!(n.landmark as u8, number);
            assert_eq!(of(n.landmark).map(|o| o.id), Some(n.id));
            assert!(!super::super::is_repeated(n.id));
        }
    }
}
