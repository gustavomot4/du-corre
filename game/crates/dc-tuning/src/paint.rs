//! Colours: what they are called and what on a car they can cover.

/// A colour of the paint shop, or of a light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    pub id: &'static str,
    pub name: &'static str,
    /// sRGB, 0xRRGGBB.
    pub hex: u32,
}

impl Paint {
    /// The first one is the factory colour. The order is the one of the paint
    /// chart: around the wheel, then the earths, then the greys.
    pub const ALL: &'static [Self] = &[
        Self::new("farol", "VERMELHO FAROL", 0xdf_42_25),
        Self::new("pimenta", "VERMELHO PIMENTA", 0xc3_14_1c),
        Self::new("vinho", "VINHO BIXIGA", 0x6e_1a_26),
        Self::new("chiclete", "ROSA CHICLETE", 0xf0_7a_a8),
        Self::new("augusta", "PINK AUGUSTA", 0xd6_1f_7a),
        Self::new("acai", "ROXO AÇAÍ", 0x46_1a_4c),
        Self::new("balada", "ROXO BALADA", 0x8a_2c_b4),
        Self::new("quaresmeira", "LILÁS QUARESMEIRA", 0xa0_8a_d6),
        Self::new("giroflex", "AZUL GIROFLEX", 0x1f_5f_d6),
        Self::new("marginal", "AZUL MARGINAL", 0x1b_2c_4f),
        Self::new("piscina", "AZUL PISCINÃO", 0x19_a2_d6),
        Self::new("domingo", "AZUL DE DOMINGO", 0x93_bc_de),
        Self::new("represa", "TURQUESA REPRESA", 0x14_9a_90),
        Self::new("mongagua", "VERDE MONGAGUÁ", 0x12_4f_4d),
        Self::new("trianon", "VERDE TRIANON", 0x1f_5a_3a),
        Self::new("bandeira", "VERDE BANDEIRA", 0x0f_8a_3c),
        Self::new("geladeira", "VERDE GELADEIRA", 0x9d_bd_9a),
        Self::new("limao", "VERDE LIMÃO", 0xa6_d6_12),
        Self::new("milico", "VERDE MILICO", 0x4b_52_33),
        Self::new("marca-texto", "AMARELO MARCA-TEXTO", 0xe9_f0_1c),
        Self::new("ipe", "AMARELO IPÊ", 0xe8_b8_1e),
        Self::new("mostarda", "MOSTARDA DE DOGÃO", 0xb9_86_1a),
        Self::new("sodio", "LARANJA SÓDIO", 0xe0_7a_1c),
        Self::new("cone", "LARANJA CONE", 0xff_58_0c),
        Self::new("tijolo", "TIJOLO BAIANO", 0x9a_4a_2c),
        Self::new("fio", "COBRE DE FIO", 0xb0_66_3c),
        Self::new("tolo", "OURO DE TOLO", 0xc9_a0_46),
        Self::new("pingado", "MARROM PINGADO", 0x4c_30_22),
        Self::new("areia", "BEGE AREIA", 0xc4_b0_8a),
        Self::new("formatura", "CHAMPANHE FORMATURA", 0xd9_cb_ae),
        Self::new("padaria", "BRANCO PADARIA", 0xe9_e6_dc),
        Self::new("geladinho", "BRANCO GELADINHO", 0xf4_f7_f8),
        Self::new("garoa", "PRATA GAROA", 0xa9_b0_b8),
        Self::new("busao", "CINZA BUSÃO", 0x7c_82_88),
        Self::new("concreto", "CINZA CONCRETO", 0x5b_5f_63),
        Self::new("chumbo", "CHUMBO GROSSO", 0x31_35_3a),
        Self::new("asfalto", "PRETO ASFALTO", 0x14_15_18),
    ];

    /// Colours of light: neon under the car and the lamps of the dashboard.
    pub const GLOWS: &'static [Self] = &[
        Self::new("ambar", "ÂMBAR DE FÁBRICA", 0xff_9e_4d),
        Self::new("posto", "BRANCO POSTO 24H", 0xe6_f0_ff),
        Self::new("lan", "AZUL LAN HOUSE", 0x24_5c_ff),
        Self::new("aquario", "CIANO AQUÁRIO", 0x18_d8_ff),
        Self::new("farmacia", "VERDE FARMÁCIA", 0x22_ff_5e),
        Self::new("sinal", "VERDE LIMÃO", 0xb0_ff_1c),
        Self::new("abajur", "VERMELHO ABAJUR", 0xff_22_18),
        Self::new("motel", "ROSA MOTEL", 0xff_2a_9a),
        Self::new("inferninho", "ROXO INFERNINHO", 0x8a_38_ff),
    ];

    const fn new(id: &'static str, name: &'static str, hex: u32) -> Self {
        Self { id, name, hex }
    }

    /// The factory colour if there is no such id.
    pub fn find(id: &str) -> &'static Self {
        Self::ALL
            .iter()
            .find(|p| p.id == id)
            .unwrap_or(&Self::ALL[0])
    }
}

/// What on the car takes a colour of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tint {
    Body,
    /// The second colour: the one of the wrap.
    Second,
    Wheels,
    Calipers,
    Neon,
    /// The light of the instruments.
    Dash,
    /// The middle of the seats.
    Seats,
    /// Their sides and headrests.
    Bolsters,
    /// Doors, console and dashboard.
    Trim,
    /// Seams, piping and belts.
    Stitch,
}

impl Tint {
    pub const ALL: [Self; 10] = [
        Self::Body,
        Self::Second,
        Self::Wheels,
        Self::Calipers,
        Self::Neon,
        Self::Dash,
        Self::Seats,
        Self::Bolsters,
        Self::Trim,
        Self::Stitch,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Body => "body",
            Self::Second => "second",
            Self::Wheels => "wheels",
            Self::Calipers => "calipers",
            Self::Neon => "neon",
            Self::Dash => "dash",
            Self::Seats => "seats",
            Self::Bolsters => "bolsters",
            Self::Trim => "trim",
            Self::Stitch => "stitch",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    /// Light comes with the lamp; paint is bought by the can.
    pub fn is_light(self) -> bool {
        matches!(self, Self::Neon | Self::Dash)
    }

    pub fn chart(self) -> &'static [Paint] {
        if self.is_light() {
            Paint::GLOWS
        } else {
            Paint::ALL
        }
    }

    pub fn find(self, id: &str) -> Option<&'static Paint> {
        self.chart().iter().find(|p| p.id == id)
    }

    /// The colour of something nobody chose one for. `None` is the metal or the
    /// plastic or the cloth it came in.
    pub fn default_for(self, body: &Paint) -> Option<&'static Paint> {
        match self {
            Self::Body => Some(&Paint::ALL[0]),
            Self::Second => {
                let light = [16, 8, 0]
                    .iter()
                    .map(|at| (body.hex >> at) & 0xff)
                    .sum::<u32>()
                    > 480;
                self.find(if light { "asfalto" } else { "padaria" })
            }
            Self::Neon => self.find("lan"),
            Self::Dash => Some(&Paint::GLOWS[0]),
            Self::Wheels
            | Self::Calipers
            | Self::Seats
            | Self::Bolsters
            | Self::Trim
            | Self::Stitch => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_has_its_own_name_and_id() {
        for chart in [Paint::ALL, Paint::GLOWS] {
            for (i, a) in chart.iter().enumerate() {
                assert!(a.hex <= 0xff_ff_ff);
                for b in &chart[i + 1..] {
                    assert!(
                        a.id != b.id && a.name != b.name && a.hex != b.hex,
                        "{}",
                        a.id
                    );
                }
            }
        }
    }

    #[test]
    fn a_wrap_shows_on_any_body() {
        for body in Paint::ALL {
            let second = Tint::Second.default_for(body);
            assert!(second.is_some_and(|s| s.hex != body.hex), "{}", body.id);
        }
    }
}
