//! What the map is made of: which blocks exist, which places keep their real
//! size and how far they came. `docs/mapa.md` says why.

use crate::geo::{Rect, Region};
use crate::shrink::{Place, Plan};

const fn place(x: (f64, f64), z: (f64, f64), by: [f64; 2]) -> Place {
    Place {
        from: Rect {
            min: [x.0, z.0],
            max: [x.1, z.1],
        },
        by,
    }
}

const STAYS: [f64; 2] = [0.0, 0.0];

/// Paulista and Augusta, Sé and Liberdade, and the old centre up to Luz.
pub const REGION: Region = Region {
    gaps: &[
        // Higienópolis, west of the Minhocão.
        Region::new(-6, 0, -11, -6),
        Region::new(1, 1, -9, -6),
        // Beside Luz.
        Region::new(1, 3, -11, -11),
        Region::new(9, 9, -11, -11),
        // Glicério and Aclimação.
        Region::new(7, 9, -1, 6),
        // Where the viaducts of Glicério begin, which are of the Radial Leste.
        Region::new(9, 9, -3, -3),
        // The bridges of Paraíso over 23 de Maio stay whole on this side; the
        // rest of the row is of the Ibirapuera.
        Region::new(-6, 4, 6, 6),
        Region::new(6, 6, 6, 6),
    ],
    ..Region::new(-6, 9, -11, 6)
};

pub const CITY: Plan = Plan {
    places: &[
        // Paulista and Augusta, with what is beyond the border: to the south
        // the next area begins, and it has to find the same streets.
        place((-1700.0, 1792.0), (-1290.0, 2200.0), STAYS),
        place((-1700.0, 700.0), (-1430.0, -1290.0), STAYS),
        // Minhocão, Copan, República, Theatro Municipal, São Bento.
        place((700.0, 2430.0), (-2090.0, -1280.0), STAYS),
        // Sé and Liberdade.
        place((1780.0, 2700.0), (-1300.0, -200.0), STAYS),
        // Luz, Pinacoteca and Júlio Prestes.
        place((1560.0, 2430.0), (-3260.0, -2700.0), [-20.0, 400.0]),
        // Mercadão.
        place((2570.0, 2800.0), (-2330.0, -2060.0), [-230.0, 60.0]),
        // The ramp of the Minhocão, by Praça Marechal Deodoro.
        place((40.0, 300.0), (-3040.0, -2860.0), [270.0, 400.0]),
    ],
    streets: &[
        "Avenida Cásper Líbero",
        "Avenida Duque de Caxias",
        "Avenida Ipiranga",
        "Avenida Mercúrio",
        "Avenida Prestes Maia",
        "Avenida Rio Branco",
        "Avenida Senador Queirós",
        "Avenida São João",
        "Avenida Tiradentes",
        "Avenida Vieira de Carvalho",
        "Avenida do Estado",
        "Elevado Presidente João Goulart",
        "Largo Santa Cecília",
        "Largo do Arouche",
        "Praça Alfredo Paulino",
        "Praça Júlio Mesquita",
        "Praça Júlio Prestes",
        "Praça Marechal Deodoro",
        "Praça Princesa Isabel",
        "Praça da Luz",
        "Rua Amaral Gurgel",
        "Rua Aurora",
        "Rua Brigadeiro Tobias",
        "Rua Florêncio de Abreu",
        "Rua Mauá",
        "Rua Paula Sousa",
        "Rua Santa Ifigênia",
        "Rua Sebastião Pereira",
        "Rua Vinte e Cinco de Março",
        "Rua da Cantareira",
        "Rua das Palmeiras",
        "Rua do Arouche",
        "Viaduto Santa Ifigênia",
    ],
    // The Minhocão ends at Santa Cecília and begins at Marechal Deodoro.
    works: false,
    gone: &[
        679_365_055,
        679_365_053,
        679_365_054,
        679_365_052,
        13_972_584,
        13_972_603,
        936_855_636,
        38_583_165,
        426_253_598,
        // A ramp of the Avenida do Estado, alone among the houses behind the Sé.
        128_521_816,
        // A ramp over 23 de Maio that lands on the very kerb of the avenue.
        96_124_534,
        153_878_962,
    ],
    raised: &[],
    sunk: &[],
    tunnels: &[],
    paved: &[],
    room: false,
    greens: None,
};
