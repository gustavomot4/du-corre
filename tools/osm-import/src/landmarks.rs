//! The famous buildings of the avenue, by their place in the map: what the
//! survey does not say about them. Streets, parks and stations keep their real
//! names; every company on a sign is invented (docs/mapa.md).
//!
//! Each one is built in a frame of its own: x to the right as seen from the
//! avenue, y up from its sidewalk, z away from the avenue.

mod abbey;
mod altino;
mod arena;
mod bandeiras;
mod belem;
mod bento;
mod bricola;
mod calvario;
mod cathedral;
mod centre;
mod civic;
mod college;
mod copan;
mod crespi;
mod culture;
mod figures;
mod freguesia;
mod glass;
mod houses;
mod hung;
mod imigrantes;
mod industrias;
mod italia;
mod julio;
mod luz;
mod market;
mod martinelli;
mod masonry;
mod matriz;
mod medicina;
mod modern;
mod museum;
mod neighbours;
mod niemeyer;
mod obelisco;
mod offices;
mod osorio;
pub mod park;
mod pinacoteca;
mod platina;
mod prado;
mod ramos;
mod se;
pub mod sumare;
mod tatuape;
mod theatre;
mod towers;
mod walls;
mod zero_mark;

use dc_world::{Shops, Surface};

use crate::buildings::{Body, CONCRETE, FRONT, Kind, Side};
use crate::dressing::{self, Shelf, Trim};
use crate::geo::{P2, Rect, add, dist, dot, draw, hash, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::poly;
use crate::streets::Network;
use crate::terrain::Terrain;

/// The number is what `landmark_looks.gdshaderinc` goes by: change both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Landmark {
    /// Conjunto Nacional: shops round the whole block, a terrace over them...
    Podium = 0,
    /// ...and the long tower behind it, with the clock on top.
    Slab = 1,
    /// The bank at the corner of the Rua Augusta, all in copper fins.
    Bank = 2,
    /// The dark one that gets narrower to the top and plays with lights.
    Pyramid = 3,
    /// Concrete ribs, a flight of steps and the tallest mast.
    Broadcaster = 4,
    Treasury = 5,
    MilkGlass = 6,
    GlassTower = 7,
    /// Residência Joaquim Franco de Melo, 1905, never restored.
    OldMansion = 8,
    /// Casa das Rosas.
    RoseHouse = 9,
    /// The white mansion that sells sandwiches.
    Diner = 10,
    Church = 11,
    /// What the pyramid stands on.
    PyramidFoot = 12,
    /// From `kiosks`, not from the map.
    Newsstand = 13,
    MetroStairs = 14,
    MetroTotem = 15,
    /// Of the old centre, in `centre.rs`: Catedral da Sé, Theatro Municipal,
    /// Edifício Copan.
    Cathedral = 16,
    Opera = 17,
    Wave = 20,
    /// Of the Parque Ibirapuera, in `bandeiras.rs` and `ibirapuera.rs`.
    Bandeiras = 23,
    Obelisco = 24,
    Marquise = 25,
    Oca = 26,
    Auditorium = 27,
    Bienal = 28,
    AfroMuseum = 29,
    Cultures = 30,
    Planetarium = 31,
    Japanese = 32,
    Navigator = 33,
    Porch = 34,
    /// Not a building: the tubes of `decks::tunnels`.
    Tunnel = 35,
    Assembly = 36,
    /// Of the avenue again, from 40 on. In `museum.rs`: the box on red pillars, whose walls are of `Kind::Gallery`,
    /// and its black tower. The two numbers that follow are walls of the tower.
    Museum = 40,
    Annex = 41,
    /// In `civic.rs`, with the church.
    School = 44,
    Pasteur = 45,
    /// Behind the pyramid, as tall as it.
    BrownSlab = 46,
    /// In `glass.rs`; 47 and 48 are walls of the broadcaster, in `modern.rs`.
    Mall = 49,
    BlueTower = 50,
    /// In `culture.rs`.
    Nations = 51,
    DrumTower = 52,
    CedarHouse = 53,
    DrumFoot = 54,
    /// In `hung.rs`, with the bank, `Treasury`.
    ArtsTower = 55,
    BankWing = 56,
    /// Who stands beside them, in `neighbours.rs`.
    Mackenzie = 64,
    Bricola = 65,
    BricolaFoot = 66,
    Esplanada = 67,
    EsplanadaWing = 68,
    Cbi = 69,
    GlassCorner = 70,
    Gloria = 71,
    Commerce = 72,
    CommerceFoot = 73,
    /// The same round Praça da Sé.
    OchreHouse = 74,
    PalaceteSaoPaulo = 75,
    FeijoCorner = 76,
    CathedralCorner = 77,
    Gazeau = 78,
    Henriqueta = 79,
    EastCorner = 80,
    Caixa = 81,
    Rolim = 82,
    RolimTower = 83,
    Justice = 84,
    SaoFrederico = 85,
    HotelCurve = 86,
    Bahia = 87,
    SquareCream = 88,
    SquareBrown = 89,
    /// And at the Pátio do Colégio.
    OfficeNorth = 90,
    OfficeEast = 91,
    OldCourt = 92,
    DarkCorner = 93,
    HouseOne = 94,
    /// Beside the Copan.
    RenataSampaio = 95,
    /// Monuments of the centre, from 96 on: the garden of Praça Ramos de Azevedo, in
    /// `ramos.rs`.
    RamosGarden = 96,
    /// Praça da Sé, in `se.rs`.
    ZeroMark = 97,
    SeSquare = 98,
    /// The church and college of the Jesuits, and the column before them.
    College = 99,
    Founders = 100,
    /// Round the Copan, in `towers.rs`.
    RoundHotel = 101,
    HotelFoot = 102,
    BladedSlab = 103,
    BandedFoot = 104,
    /// Edifício Itália, its foot and the wing behind it, in `italia.rs`.
    Italia = 105,
    ItaliaFoot = 106,
    ItaliaWing = 107,
    /// Edifício Altino Arantes, in `altino.rs`, and Martinelli, in `martinelli.rs`.
    WhiteTower = 108,
    PinkTower = 109,
    /// The offices of the Avenida Faria Lima and the Marginal, in `offices.rs`; 113
    /// is a wall of the last one.
    GateOfGlass = 110,
    Crystal = 111,
    SteelTower = 112,
    /// More of the centre, from 120 on: a kiosk of Praça Antônio Prado, in `prado.rs`,
    /// and the towers of the Banco do Brasil, in `altino.rs`.
    WoodenKiosk = 120,
    SandTower = 121,
    /// Estação da Luz, in `luz.rs`.
    Station = 122,
    /// Pinacoteca de São Paulo, in `pinacoteca.rs`.
    Pinacoteca = 123,
    /// Estação Júlio Prestes and its platforms, in `julio.rs`.
    JulioPrestes = 124,
    JulioSheds = 125,
    /// The red offices of the Sorocabana beside it, in `osorio.rs`.
    RedOffices = 126,
    /// The Mercado Municipal and the two houses beside it, in `market.rs`.
    Market = 127,
    MarketOffice = 128,
    /// The Mosteiro de São Bento, its church and the low houses behind them, in
    /// `bento.rs` and `abbey.rs`.
    Monastery = 129,
    Abbey = 130,
    CloisterHouse = 131,
    /// Along the Radial Leste, from 160 on: Palácio das Indústrias and the Bom Jesus
    /// do Brás.
    Industrias = 160,
    Matriz = 161,
    Imigrantes = 162,
    Crespi = 163,
    Javari = 164,
    Belem = 165,
    /// The tallest of the city, in Tatuapé.
    Platina = 166,
    /// The two on the sides of its station, and the one beside the station of Itaquera.
    TatuapeMall = 167,
    /// Nossa Senhora do Ó, in `freguesia.rs`: 220 on is the northwest.
    MatrizDoO = 220,
    /// Again who stands beside them, round Praça Antônio Prado.
    BankOfSaoPaulo = 176,
    RoundBalconies = 177,
    RoundOfQuinze = 178,
    Exchange = 179,
    /// Round Estação da Luz: the old row of Rua Mauá and the offices of the railway.
    MauaRow = 180,
    RailOffices = 181,
    /// Of Vila Madalena and Pinheiros, from 190 to 199.
    Calvario = 190,
    Medicina = 191,
    /// Not a building: the masts of the television, in `sumare.rs`.
    Masts = 192,
    /// The stadium of Itaquera, in `arena.rs`.
    Stadium = 200,
    Footbridge = 201,
}

const PLACES: &[(i64, Landmark)] = &[
    (301_967_702, Landmark::RoundHotel),
    (301_967_703, Landmark::HotelFoot),
    (299_735_680, Landmark::BladedSlab),
    (421_215_454, Landmark::BandedFoot),
    (205_784_140, Landmark::College),
    (258_418_502, Landmark::Podium),
    (1_218_038_200, Landmark::Slab),
    (300_541_049, Landmark::Bank),
    (405_782_251, Landmark::BankWing),
    (407_403_382, Landmark::Pyramid),
    (1_460_250_380, Landmark::Broadcaster),
    (115_800_685, Landmark::Treasury),
    (315_938_639, Landmark::MilkGlass),
    (301_601_821, Landmark::ArtsTower),
    // The low houses at its feet.
    (409_182_265, Landmark::GlassTower),
    (409_182_255, Landmark::GlassTower),
    (406_888_708, Landmark::OldMansion),
    (301_601_819, Landmark::RoseHouse),
    (406_706_669, Landmark::Diner),
    (316_590_804, Landmark::Church),
    (407_381_485, Landmark::PyramidFoot),
    (115_800_684, Landmark::PyramidFoot),
    (8_093_737, Landmark::Cathedral),
    (46_927_931, Landmark::Opera),
    (191_607_149, Landmark::WhiteTower),
    (191_607_150, Landmark::PinkTower),
    (1_481_242_289, Landmark::WoodenKiosk),
    (1_481_242_290, Landmark::WoodenKiosk),
    (1_481_242_291, Landmark::WoodenKiosk),
    // The rest of the round corner of Rua Quinze, and two of the same years behind the
    // Edifício Altino Arantes.
    (425_691_670, Landmark::RoundOfQuinze),
    (425_691_773, Landmark::RoundOfQuinze),
    (425_691_874, Landmark::RoundOfQuinze),
    (425_691_585, Landmark::RoundOfQuinze),
    (425_691_521, Landmark::RoundOfQuinze),
    (421_301_403, Landmark::MauaRow),
    (421_301_577, Landmark::MauaRow),
    (421_301_571, Landmark::MauaRow),
    (453_408_817, Landmark::RailOffices),
    (425_691_464, Landmark::SandTower),
    (425_691_468, Landmark::SandTower),
    (425_691_888, Landmark::SandTower),
    (425_691_891, Landmark::SandTower),
    (425_691_597, Landmark::SandTower),
    (425_691_525, Landmark::SandTower),
    (8_100_248, Landmark::Wave),
    (251_211_619, Landmark::Italia),
    (421_215_400, Landmark::ItaliaFoot),
    (421_215_419, Landmark::ItaliaWing),
    (8_105_832, Landmark::Station),
    (231_110_974, Landmark::Pinacoteca),
    (51_414_740, Landmark::JulioPrestes),
    (173_544_445, Landmark::JulioSheds),
    (191_591_077, Landmark::RedOffices),
    (-4_602_996, Landmark::Market),
    (305_138_600, Landmark::MarketOffice),
    (424_587_187, Landmark::MarketOffice),
    (-4_611_189, Landmark::Monastery),
    (1_583_300_166, Landmark::Abbey),
    (-22_225_567, Landmark::CloisterHouse),
    (-22_225_568, Landmark::CloisterHouse),
    (419_131_764, Landmark::Calvario),
    // The two twins of the Faculdade de Medicina.
    (419_362_791, Landmark::Medicina),
    (419_362_789, Landmark::Medicina),
    // A relation: its number goes with a minus.
    (-18_874_084, Landmark::Annex),
    (265_727_475, Landmark::School),
    (304_688_167, Landmark::Pasteur),
    (115_800_661, Landmark::BrownSlab),
    (1_068_372_310, Landmark::Bandeiras),
    (125_451_290, Landmark::Obelisco),
    (-2_738_162, Landmark::Marquise),
    (27_030_322, Landmark::Oca),
    (125_450_896, Landmark::Auditorium),
    (27_030_314, Landmark::Bienal),
    (27_030_316, Landmark::AfroMuseum),
    (27_030_315, Landmark::Cultures),
    (78_266_853, Landmark::Planetarium),
    (462_801_302, Landmark::Porch),
    (-7_543_420, Landmark::Assembly),
    (27_030_317, Landmark::Japanese),
    (125_450_967, Landmark::Navigator),
    (449_874_123, Landmark::GateOfGlass),
    (367_518_879, Landmark::Crystal),
    (733_085_661, Landmark::SteelTower),
    (186_629_596, Landmark::Mall),
    (369_621_908, Landmark::BlueTower),
    // The dark office beside the mall.
    (178_307_788, Landmark::GlassTower),
    // A relation again.
    (-6_310_510, Landmark::Industrias),
    (-6_084_030, Landmark::Nations),
    (409_182_227, Landmark::DrumTower),
    (183_853_727, Landmark::CedarHouse),
    (409_182_321, Landmark::DrumFoot),
    (409_182_250, Landmark::GlassTower),
    (345_613_921, Landmark::Matriz),
    (466_032_785, Landmark::Imigrantes),
    (466_031_700, Landmark::Crespi),
    (466_031_561, Landmark::Javari),
    (50_226_583, Landmark::Belem),
    (765_992_032, Landmark::Platina),
    (-4_585_475, Landmark::Stadium),
    (155_185_740, Landmark::TatuapeMall),
    (17_925_935, Landmark::TatuapeMall),
    (124_518_853, Landmark::TatuapeMall),
    (174_698_036, Landmark::MatrizDoO),
];

/// Outlines drawn twice, and pieces of what is modelled here.
const REPEATED: &[i64] = &[
    // The roof of the footbridge of Itaquera.
    1_467_300_741,
    // The whole of the Edifício Itália, and its restaurant.
    421_215_442,
    457_506_927,
    457_506_928,
    457_506_929,
    457_506_930,
    457_506_931,
    457_506_932,
    // Two masts of the Sumaré, which the survey has as houses as tall as their feet.
    519_806_598,
    519_805_652,
    // The whole block of the Cotonifício Crespi, and the aisles of São José do Belém.
    198_295_047,
    // The tower of Nossa Senhora do Ó.
    1_254_359_850,
    // The gates of the stadium of the Rua Javari.
    466_031_562,
    464_394_072,
    464_394_073,
    464_394_074,
    // The middle of the Palácio das Indústrias.
    424_630_727,
    // The courts of the Edifício Alexandre Mackenzie.
    96_124_529,
    421_318_688,
    421_318_689,
    1_041_613_184,
    // Pieces of the broadcaster.
    405_943_529,
    405_943_532,
    405_943_541,
    405_943_578,
    405_943_580,
    405_943_591,
    405_943_602,
    405_943_619,
    1_460_250_381,
    1_460_250_383,
    1_460_250_384,
    // Of the pyramid, which stands on open pillars.
    407_381_560,
    407_381_494,
    407_381_509,
    // Towers, naves and domes of the centre.
    394_932_554,
    394_932_555,
    394_932_556,
    394_932_557,
    394_932_558,
    421_318_690,
    425_691_323,
    425_691_363,
    425_691_378,
    425_691_380,
    453_409_290,
    // The canopy by its tracks, which is drawn with them, and a wall.
    453_409_260,
    1_466_919_857,
    // The other half of the Júlio Prestes, and the low rooms behind it.
    453_409_054,
    421_359_614,
    // The round ramp to the cars below the yard, whose wall is low.
    -6_711_248,
    6_711_248,
    // The terrace of the café of the Pinacoteca.
    543_893_341,
    // Its low rooms and the lodge.
    1_466_919_851,
    1_466_919_858,
    1_466_919_863,
    1_466_919_862,
];

pub fn is_repeated(id: i64) -> bool {
    REPEATED.contains(&id)
}

const AVENUE: &str = "Avenida Paulista";
/// Names of shops.toml that have one place of their own.
const SIGN_BROADCASTER: &str = "RÁDIO E TV GAROA";
const SIGN_METRO: &str = "METRÔ";
/// Brands of shops.toml.
const BRAND_BANK: &str = "eu-juro";
const BRAND_DINER: &str = "big-benga";
/// Colours of a sign, in trim.gdshader.
const YELLOW_ON_RED: u8 = 1;
const WHITE_ON_NAVY: u8 = 2;
const WHITE_ON_BLUE: u8 = 3;
/// Styles of bars.gdshader.
const BALUSTERS: u8 = 4;
const LATTICE: u8 = 5;
/// Colours of a lamp.
const RED_LAMP: u8 = 0;

impl Landmark {
    pub fn of(id: i64) -> Option<Self> {
        let known = PLACES.iter().find(|(i, _)| *i == id).map(|(_, l)| *l);
        known.or_else(|| neighbours::at(id).map(|n| n.landmark))
    }

    pub fn is_mansion(self) -> bool {
        matches!(self, Self::OldMansion | Self::RoseHouse | Self::Diner)
    }

    /// Of the walls, where the survey has it wrong or has none.
    pub fn height(self) -> Option<f64> {
        match self {
            Self::Podium => Some(18.3),
            Self::Slab => Some(88.0),
            Self::Broadcaster => Some(92.5),
            Self::Mall => Some(28.9),
            Self::BlueTower => Some(80.0),
            Self::Nations => Some(64.0),
            Self::DrumTower => Some(58.0),
            Self::CedarHouse => Some(14.4),
            Self::DrumFoot => Some(5.0),
            Self::ArtsTower => Some(58.9),
            Self::MilkGlass => Some(44.8),
            Self::Bank => Some(90.2),
            Self::BankWing => Some(21.6),
            Self::Treasury => Some(82.0),
            Self::Pyramid => Some(99.5),
            Self::OldMansion => Some(6.6),
            Self::RoseHouse => Some(9.0),
            Self::Diner => Some(8.72),
            Self::Church => Some(13.9),
            Self::School => Some(11.3),
            Self::Pasteur => Some(8.55),
            Self::BrownSlab => Some(101.0),
            Self::PyramidFoot => Some(6.4),
            Self::Newsstand => Some(STAND_ROOF_M),
            Self::MetroStairs => Some(1.05),
            Self::MetroTotem => Some(3.5),
            Self::Cathedral => Some(17.0),
            Self::Opera => Some(17.5),
            Self::College => Some(7.7),
            Self::WhiteTower => Some(altino::TOP),
            Self::PinkTower => Some(martinelli::ROOF),
            Self::WoodenKiosk => Some(3.0),
            Self::Wave => Some(115.0),
            Self::Italia => Some(158.0),
            Self::Station => Some(luz::TOP),
            Self::Pinacoteca => Some(pinacoteca::TOP),
            Self::JulioPrestes => Some(julio::TOP),
            Self::JulioSheds => Some(14.4),
            Self::RedOffices => Some(osorio::TOP),
            Self::Market => Some(market::TOP),
            Self::MarketOffice => Some(8.6),
            Self::Monastery => Some(bento::TOP),
            Self::Abbey => Some(abbey::TOP),
            Self::CloisterHouse => Some(11.5),
            Self::Industrias => Some(17.6),
            Self::Calvario => Some(17.6),
            Self::Medicina => Some(14.5),
            Self::Matriz | Self::MatrizDoO => Some(17.0),
            Self::Imigrantes => Some(10.6),
            Self::Crespi => Some(18.4),
            Self::Javari => Some(8.2),
            Self::Belem => Some(16.0),
            Self::Platina => Some(platina::TOP),
            Self::Bandeiras => Some(8.2),
            Self::Obelisco => Some(76.7),
            Self::Marquise => Some(5.3),
            Self::Oca => Some(18.0),
            Self::Auditorium => Some(24.0),
            Self::Bienal => Some(22.4),
            Self::AfroMuseum => Some(11.7),
            Self::Cultures => Some(13.2),
            Self::Planetarium => Some(14.0),
            Self::Porch => Some(5.7),
            Self::Assembly => Some(21.2),
            Self::Japanese => Some(7.4),
            Self::Navigator => Some(9.2),
            Self::Annex => Some(70.0),
            Self::Stadium => Some(30.0),
            Self::GateOfGlass => Some(offices::GAP_TOP),
            Self::Crystal => Some(offices::CRYSTAL_TOP),
            Self::SteelTower => Some(offices::STEEL_TOP),
            _ => neighbours::of(self)?.height,
        }
    }

    /// How tall it is from the sidewalk of the avenue, for those whose back stands in a
    /// lower street.
    fn above_the_avenue(self) -> Option<f64> {
        match self {
            Self::Podium => Some(14.4),
            Self::Broadcaster => Some(85.0),
            Self::Mall => Some(28.9),
            Self::BlueTower => Some(80.0),
            Self::Nations => Some(64.0),
            Self::DrumTower => Some(58.0),
            Self::CedarHouse => Some(14.4),
            Self::DrumFoot => Some(5.0),
            _ => None,
        }
    }

    /// Width aimed at for a bay, metres.
    pub fn bay(self) -> f64 {
        match self {
            Self::Slab => 3.3,
            Self::GlassTower => 1.25,
            Self::Church => 3.4,
            Self::Cathedral => 5.6,
            Self::Opera => 4.4,
            Self::Wave => 3.0,
            _ => neighbours::of(self).map_or(2.9, |n| n.bay),
        }
    }

    pub fn parapet(self) -> f64 {
        match self {
            Self::Wave => 1.0,
            _ => 0.0,
        }
    }

    /// Whether it draws its own walls round the outline, and wants the plain roof.
    pub fn is_lidded(self) -> bool {
        matches!(
            self,
            Self::HotelFoot
                | Self::BladedSlab
                | Self::BandedFoot
                | Self::Italia
                | Self::ItaliaFoot
                | Self::ItaliaWing
                | Self::SandTower
        )
    }

    /// Whether the outline of the map stands as walls.
    pub fn is_walled(self) -> bool {
        !matches!(
            self,
            Self::Pyramid
                | Self::Broadcaster
                | Self::Mall
                | Self::BlueTower
                | Self::Nations
                | Self::DrumTower
                | Self::CedarHouse
                | Self::DrumFoot
                | Self::ArtsTower
                | Self::MilkGlass
                | Self::Bank
                | Self::BankWing
                | Self::Treasury
                | Self::Cathedral
                | Self::Opera
                | Self::Annex
                | Self::Church
                | Self::School
                | Self::BrownSlab
                | Self::Diner
                | Self::Pasteur
                | Self::OldMansion
                | Self::RoseHouse
                | Self::RamosGarden
                | Self::Industrias
                | Self::Matriz
                | Self::Calvario
                | Self::Medicina
                | Self::MatrizDoO
                | Self::Imigrantes
                | Self::Crespi
                | Self::Javari
                | Self::Belem
                | Self::Stadium
                | Self::Footbridge
                | Self::Platina
                | Self::TatuapeMall
                | Self::ZeroMark
                | Self::SeSquare
                | Self::College
                | Self::RoundHotel
                | Self::HotelFoot
                | Self::BladedSlab
                | Self::BandedFoot
                | Self::Italia
                | Self::ItaliaFoot
                | Self::ItaliaWing
                | Self::WhiteTower
                | Self::PinkTower
                | Self::WoodenKiosk
                | Self::SandTower
                | Self::Station
                | Self::Pinacoteca
                | Self::JulioPrestes
                | Self::JulioSheds
                | Self::RedOffices
                | Self::Market
                | Self::MarketOffice
                | Self::Monastery
                | Self::Abbey
                | Self::CloisterHouse
                | Self::Founders
                | Self::Bandeiras
                | Self::Obelisco
                | Self::Marquise
                | Self::Oca
                | Self::Auditorium
                | Self::Bienal
                | Self::AfroMuseum
                | Self::Cultures
                | Self::Planetarium
                | Self::Porch
                | Self::Assembly
                | Self::Japanese
                | Self::Navigator
                | Self::GateOfGlass
                | Self::Crystal
                | Self::SteelTower
        ) && !self.is_kiosk()
    }

    /// Small, and on the sidewalk.
    pub fn is_kiosk(self) -> bool {
        matches!(self, Self::Newsstand | Self::MetroStairs | Self::MetroTotem)
    }

    /// Where the front looks, when that is not the avenue.
    fn looks(self) -> Option<P2> {
        match self {
            Self::Cathedral => Some([0.41, -0.91]),
            Self::Opera => Some([-0.58, 0.81]),
            Self::GateOfGlass => Some([-0.97, 0.24]),
            Self::Crystal => Some([0.96, -0.27]),
            Self::SteelTower => Some([-0.49, 0.87]),
            Self::Industrias => Some([0.12, 0.99]),
            Self::Matriz => Some([0.545, 0.838]),
            Self::Calvario => Some([0.555, 0.832]),
            Self::Medicina => Some([0.409, -0.912]),
            Self::MatrizDoO => Some([0.907, -0.422]),
            Self::Imigrantes => Some([-0.519, -0.855]),
            Self::Crespi => Some([-0.119, 0.993]),
            Self::Stadium => Some([0.0, 1.0]),
            Self::Javari => Some([-0.096, 0.995]),
            Self::Belem => Some([-0.388, -0.922]),
            Self::Platina => Some([0.22, 0.976]),
            _ => None,
        }
    }

    pub fn has_shops(self) -> bool {
        self == Self::Podium
    }
}

/// Where a landmark stands, as seen from the avenue.
#[derive(Debug, Clone, Copy)]
struct Frame {
    corner: P2,
    x: P2,
    z: P2,
    /// Width and depth of the box round the outline.
    size: P2,
    y: f64,
}

impl Frame {
    fn new(landmark: Landmark, body: &Body, net: &Network) -> Self {
        let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
        let avenue = net
            .edges
            .iter()
            .filter(|e| landmark.is_kiosk() || e.name == AVENUE)
            .map(|e| {
                let (s, d) = e.nearest(middle);
                (d, e.at(s).0)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let along = body.longest_side();
        let toward = landmark
            .looks()
            .or_else(|| avenue.map(|(_, p)| unit(sub(p, middle))))
            .unwrap_or(along);
        // The side of the outline that looks at the avenue most squarely. A kiosk
        // always lies along its kerb, even with a corner close by.
        let ends = if landmark.is_kiosk() { 2 } else { 4 };
        let out = [
            right(along),
            mul(right(along), -1.0),
            along,
            mul(along, -1.0),
        ]
        .into_iter()
        .take(ends)
        .max_by(|a, b| dot(*a, toward).total_cmp(&dot(*b, toward)))
        .unwrap_or(along);
        let z = mul(out, -1.0);
        let x = right(z);
        let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &body.rings[0] {
            for (k, axis) in [x, z].into_iter().enumerate() {
                low[k] = low[k].min(dot(*p, axis));
                high[k] = high[k].max(dot(*p, axis));
            }
        }
        Self {
            corner: add(mul(x, low[0]), mul(z, low[1])),
            x,
            z,
            size: [high[0] - low[0], high[1] - low[1]],
            y: body.street,
        }
    }

    fn plan(&self, x: f64, z: f64) -> P2 {
        add(self.corner, add(mul(self.x, x), mul(self.z, z)))
    }
}

type P3 = [f64; 3];

fn minus(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: P3, b: P3) -> P3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn long3(a: P3) -> f64 {
    dot3(a, a).sqrt()
}

fn unit3(a: P3) -> P3 {
    let l = dot3(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}

/// Where the walls of a newsstand end and how high its shutters go, m.
const STAND_ROOF_M: f64 = 2.6;
const STAND_OPEN_M: f64 = 2.15;
/// How far the racks of its far end stick out.
const STAND_SIDE_M: f64 = 0.2;

/// Detail of `Trim::Kiosk`.
#[derive(Clone, Copy)]
#[repr(u8)]
enum KioskLook {
    Body = 0,
    /// The same with paper pasted on it.
    Papers = 1,
    /// What it sells, in big letters.
    Words = 2,
    Inside = 3,
    Ceiling = 4,
}

/// What is particular to one newsstand.
struct Stand {
    w: f64,
    d: f64,
    seed: u8,
    /// The traffic beside it comes from the left of the frame.
    turned: bool,
}

impl Stand {
    fn new(f: &Frame, body: &Body, net: &Network) -> Self {
        let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
        let street = net
            .edges
            .iter()
            .map(|e| {
                let (s, d) = e.nearest(middle);
                (d, e, s)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        // Two ways: the lane beside it keeps the kerb on its right.
        let turned = street.is_some_and(|(_, e, s)| e.one_way && dot(e.at(s).1, f.x) > 0.0);
        Self {
            w: f.size[0],
            d: f.size[1],
            seed: stand_seed(body),
            turned,
        }
    }

    /// Along the frame, counted from the end the traffic goes to.
    fn x(&self, v: f64) -> f64 {
        if self.turned { self.w - v } else { v }
    }
}

/// Its name in `shops.toml`, and the brand that pays for the back wall.
fn stand_names(shops: &Shops, body: &Body) -> (u8, u8) {
    let luck = |n: u64, of: usize| (draw(body.seed, n) * of as f64) as usize;
    let name = shops.trade("banca").and_then(|t| {
        let mut names = shops.cells_of(t);
        names.nth(luck(83, names.len()))
    });
    (name.unwrap_or(0), luck(84, shops.brands.len()) as u8)
}

/// What trim.gdshader picks the colour and the hours of a stand by.
fn stand_seed(body: &Body) -> u8 {
    hash(body.seed) as u8
}

/// One in four: trim.gdshader leaves the shutters of the same ones up.
pub fn open_all_night(body: &Body) -> bool {
    stand_seed(body) < 64
}

/// The one who sells, and where those who buy stand, each with where they look.
pub fn at_the_counter(body: &Body, net: &Network) -> ((P2, P2), [(P2, P2); 2]) {
    let f = Frame::new(Landmark::Newsstand, body, net);
    let stand = Stand::new(&f, body, net);
    let (at, z) = (stand.w - 0.95, stand.d);
    let place = |along: f64, z: f64| f.plan(stand.x(along), z);
    let toward = mul(f.z, -1.0);
    (
        (place(at, (z - 0.95).max(0.36)), f.z),
        [
            (place(at - 0.1, z + 0.5), toward),
            (place(at - 0.85, z + 0.66), toward),
        ],
    )
}

/// An upright rectangle and how its picture lies on it.
struct Panel {
    ends: [P2; 2],
    toward: P2,
    y: [f64; 2],
    lay: Lay,
}

#[derive(Clone, Copy)]
enum Lay {
    /// Metres above the floor.
    Metres,
    /// Metres above its own foot.
    Foot,
    /// Metres below its top.
    Top,
    /// From 0 to 1 both ways.
    Whole,
}

impl Panel {
    fn new(ends: [P2; 2], toward: P2, y: [f64; 2]) -> Self {
        Self {
            ends,
            toward,
            y,
            lay: Lay::Metres,
        }
    }

    fn above_its_foot(self) -> Self {
        Self {
            lay: Lay::Foot,
            ..self
        }
    }

    fn below_its_top(self) -> Self {
        Self {
            lay: Lay::Top,
            ..self
        }
    }

    fn whole(self) -> Self {
        Self {
            lay: Lay::Whole,
            ..self
        }
    }

    fn uv(&self) -> [[f64; 2]; 2] {
        let (long, [low, high]) = (dist(self.ends[0], self.ends[1]), self.y);
        match self.lay {
            Lay::Metres => [[0.0, long], [low, high]],
            Lay::Foot => [[0.0, long], [0.0, high - low]],
            Lay::Top => [[0.0, long], [high - low, 0.0]],
            Lay::Whole => [[0.0, 1.0], [0.0, 1.0]],
        }
    }
}

/// Draws in the frame of one landmark.
struct Model<'a> {
    f: Frame,
    landmark: Landmark,
    shops: &'a Shops,
    /// Close to the camera; otherwise only what shapes the skyline.
    near: bool,
    /// What the pieces of `walls.rs` are made of: a `detail` of `Trim::Ashlar`.
    finish: u8,
    block: &'a mut BlockBuilder,
}

impl Model<'_> {
    fn trim(&self, trim: Trim, detail: u8) -> [u8; 4] {
        dressing::paint(self.landmark as u8, trim, detail, Kind::Landmark)
    }

    fn vertex(&self, p: P3, n: P3, uv: P2, color: [u8; 4]) -> Vertex {
        let at = self.f.plan(p[0], p[2]);
        let way = add(mul(self.f.x, n[0]), mul(self.f.z, n[2]));
        Vertex {
            at: [at[0], self.f.y + p[1], at[1]],
            normal: [way[0], n[1], way[1]],
            uv,
            color,
        }
    }

    /// A flat face with its corners in order. `toward` tells which side is out.
    /// UV in metres: along it, and up.
    fn face(&mut self, surface: Surface, points: &[P3], toward: P3, color: [u8; 4]) {
        let n = unit3(cross3(
            minus(points[1], points[0]),
            minus(points[2], points[0]),
        ));
        let n = if dot3(n, toward) < 0.0 {
            n.map(|v| -v)
        } else {
            n
        };
        let flat = n[1].abs() > 0.99;
        let along = if flat {
            [1.0, 0.0, 0.0]
        } else {
            unit3([n[2], 0.0, -n[0]])
        };
        let up = if flat {
            [0.0, 0.0, 1.0]
        } else {
            let up = cross3(n, along);
            if up[1] < 0.0 { up.map(|v| -v) } else { up }
        };
        let upright = n[1].abs() < 0.01;
        let v: Vec<Vertex> = points
            .iter()
            .map(|p| {
                let rise = if upright {
                    p[1]
                } else {
                    dot3(minus(*p, points[0]), up)
                };
                self.vertex(*p, n, [dot3(*p, along), rise], color)
            })
            .collect();
        for k in 1..v.len() - 1 {
            self.block.draw(surface, [v[0], v[k], v[k + 1]]);
        }
    }

    fn cuboid(&mut self, x: [f64; 2], y: [f64; 2], z: [f64; 2], color: [u8; 4]) {
        let c = |i: usize, j: usize, k: usize| [x[i], y[j], z[k]];
        for (k, n) in [(0, [0.0, 0.0, -1.0]), (1, [0.0, 0.0, 1.0])] {
            let side = [c(0, 0, k), c(1, 0, k), c(1, 1, k), c(0, 1, k)];
            self.face(Surface::Trim, &side, n, color);
        }
        for (i, n) in [(0, [-1.0, 0.0, 0.0]), (1, [1.0, 0.0, 0.0])] {
            let side = [c(i, 0, 0), c(i, 0, 1), c(i, 1, 1), c(i, 1, 0)];
            self.face(Surface::Trim, &side, n, color);
        }
        for (j, up) in [(0, -1.0), (1, 1.0)] {
            // Nobody sees what lies on the ground.
            if j == 1 || y[0] > 2.0 {
                let lid = [c(0, j, 0), c(1, j, 0), c(1, j, 1), c(0, j, 1)];
                self.face(Surface::Trim, &lid, [0.0, up, 0.0], color);
            }
        }
    }

    /// Something turned on a lathe: radius and height, from the foot up.
    fn lathe(&mut self, [cx, cz]: P2, profile: &[[f64; 2]], sides: usize, color: [u8; 4]) {
        let slope = |k: usize| {
            let (a, b) = (
                profile[k.saturating_sub(1)],
                profile[(k + 1).min(profile.len() - 1)],
            );
            let l = (b[1] - a[1]).hypot(b[0] - a[0]).max(1e-9);
            [(b[1] - a[1]) / l, (a[0] - b[0]) / l]
        };
        let point = |k: usize, s: usize| {
            let turn = s as f64 * std::f64::consts::TAU / sides as f64;
            let (sn, cs) = turn.sin_cos();
            let ([r, y], [out, up]) = (profile[k], slope(k));
            (
                [cx + r * cs, y, cz + r * sn],
                [out * cs, up, out * sn],
                [turn * profile[k][0].max(0.4), y],
            )
        };
        for k in 1..profile.len() {
            for s in 0..sides {
                let corners = [
                    point(k - 1, s),
                    point(k - 1, s + 1),
                    point(k, s + 1),
                    point(k, s),
                ]
                .map(|(p, n, uv)| self.vertex(p, n, uv, color));
                for t in quad(corners) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
    }

    fn column(&mut self, c: P2, r: f64, [low, high]: [f64; 2], color: [u8; 4]) {
        let sides = if self.near { 10 } else { 5 };
        if self.near {
            let profile = [
                [1.35 * r, low],
                [1.35 * r, low + 0.16],
                [r, low + 0.22],
                [0.86 * r, high - 0.36],
                [1.32 * r, high - 0.2],
                [1.32 * r, high],
            ];
            self.lathe(c, &profile, sides, color);
        } else {
            self.lathe(c, &[[r, low], [r, high]], sides, color);
        }
    }

    /// A balustrade between two points, with a rail on top.
    fn balustrade(&mut self, a: P2, b: P2, foot: f64) {
        const TALL: f64 = 0.9;
        let color = dressing::paint(self.landmark as u8, Trim::Metal, BALUSTERS, Kind::Landmark);
        let d = unit(sub(b, a));
        let n = [d[1], 0.0, -d[0]];
        let l = dist(a, b);
        let corner = |p: P2, s: f64, y: f64| (p, s, y);
        let v = [
            corner(a, 0.0, 0.0),
            corner(b, l, 0.0),
            corner(b, l, TALL),
            corner(a, 0.0, TALL),
        ]
        .map(|(p, s, y)| self.vertex([p[0], foot + y, p[1]], n, [s, y], color));
        for t in quad(v) {
            self.block.draw(Surface::Bars, t);
        }
        if self.near {
            let rail = self.trim(Trim::Moulding, 0);
            let shelf = Shelf {
                a: self.f.plan(a[0], a[1]),
                b: self.f.plan(b[0], b[1]),
                outward: add(mul(self.f.x, n[0]), mul(self.f.z, n[2])),
                out: [-0.11, 0.11],
                y: [self.f.y + foot + TALL - 0.12, self.f.y + foot + TALL],
                v0: self.f.y,
            };
            let faces = dressing::FRONT | dressing::BACK | dressing::TOP | dressing::ENDS;
            shelf.emit(self.block, Surface::Trim, faces, rail);
        }
    }

    /// Four slopes that lean in, and a flat top.
    fn mansard(&mut self, x: P2, z: P2, y: f64, rise: f64, inset: f64, tile: Trim) {
        let color = self.trim(tile, 0);
        let (l, h) = (y, y + rise);
        let low = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        let i = inset
            .min((x[1] - x[0]) / 2.0 - 0.05)
            .min((z[1] - z[0]) / 2.0 - 0.05);
        let top = [
            [x[0] + i, z[0] + i],
            [x[1] - i, z[0] + i],
            [x[1] - i, z[1] - i],
            [x[0] + i, z[1] - i],
        ];
        for k in 0..4 {
            let n = (k + 1) % 4;
            let out = [
                [0.0, 0.3, -1.0],
                [1.0, 0.3, 0.0],
                [0.0, 0.3, 1.0],
                [-1.0, 0.3, 0.0],
            ][k];
            let slope = [
                [low[k][0], l, low[k][1]],
                [low[n][0], l, low[n][1]],
                [top[n][0], h, top[n][1]],
                [top[k][0], h, top[k][1]],
            ];
            self.face(Surface::Trim, &slope, out, color);
        }
        let lid = top.map(|p| [p[0], h, p[1]]);
        self.face(Surface::Trim, &lid, [0.0, 1.0, 0.0], color);
    }

    /// Walls with the windows of the landmark itself, `bays` along each face.
    fn wing(&mut self, x: P2, y: P2, z: P2, bays: [f64; 2]) {
        let body = |bay: f64| {
            [
                self.landmark as u8,
                Kind::Landmark as u8 | FRONT,
                (y[1] * 2.0).round().clamp(0.0, 255.0) as u8,
                (bay * 32.0).round().clamp(1.0, 255.0) as u8,
            ]
        };
        let (wide, deep) = (x[1] - x[0], z[1] - z[0]);
        let walls = [
            ([x[0], z[0]], [x[1], z[0]], [0.0, 0.0, -1.0], wide, bays[0]),
            ([x[1], z[0]], [x[1], z[1]], [1.0, 0.0, 0.0], deep, bays[1]),
            ([x[0], z[1]], [x[0], z[0]], [-1.0, 0.0, 0.0], deep, bays[1]),
            ([x[1], z[1]], [x[0], z[1]], [0.0, 0.0, 1.0], wide, bays[0]),
        ];
        for (a, b, n, length, bays) in walls {
            let color = body(length / bays);
            let v = [
                (a, 0.0, y[0]),
                (b, bays, y[0]),
                (b, bays, y[1]),
                (a, 0.0, y[1]),
            ]
            .map(|(p, u, h)| self.vertex([p[0], h, p[1]], n, [u, h], color));
            for t in quad(v) {
                self.block.draw(Surface::Facade, t);
            }
        }
        let lid = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        let cap = self.trim(Trim::Concrete, 0);
        self.face(
            Surface::Trim,
            &lid.map(|p| [p[0], y[1], p[1]]),
            [0.0, 1.0, 0.0],
            cap,
        );
    }

    /// A board with a name of shops.toml, read from `a` to `b`. Turned ones read
    /// upwards.
    fn sign(&mut self, a: P3, b: P3, y: P2, name: &str, colors: u8, turned: bool) {
        if let Some(cell) = self.shops.cell(name) {
            self.sign_cell(a, b, y, cell, colors, turned);
        }
    }

    /// The same, with the name by its number.
    fn sign_cell(&mut self, a: P3, b: P3, y: P2, cell: u8, colors: u8, turned: bool) {
        let ends = [self.f.plan(a[0], a[2]), self.f.plan(b[0], b[2])];
        let y = y.map(|y| y + self.f.y);
        dressing::board(self.block, ends, y, [0.0, 1.0], cell, colors, turned);
    }

    /// The advert of a brand, four times as long as wide, as `sign`.
    fn advert(&mut self, [a, b]: [P2; 2], y: P2, brand: &str, turned: bool) {
        let brand = self.shops.brand(brand).and_then(|b| u8::try_from(b).ok());
        if let Some(brand) = brand {
            let ends = [a, b].map(|p| self.f.plan(p[0], p[1]));
            let y = y.map(|y| y + self.f.y);
            dressing::advert(self.block, ends, y, brand, turned);
        }
    }

    /// Four legs of lattice that lean together, with lamps for the aeroplanes.
    fn mast(&mut self, [cx, cz]: P2, foot: f64, height: f64, half: [f64; 2]) {
        let color = dressing::paint(self.landmark as u8, Trim::Metal, LATTICE, Kind::Landmark);
        let mut y = 0.0;
        let mut cell = 0.0;
        while y < height - 0.5 {
            let at = |y: f64| half[0] + (half[1] - half[0]) * (y / height).powf(0.8);
            let r0 = at(y);
            // As tall as wide, a few cells at once.
            let next = (y + (r0 * 8.0).max(6.0)).min(height);
            let r1 = at(next);
            let cells = ((next - y) / (r0 + r1)).round().max(1.0);
            for (dx, dz) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                let (sx, sz): (f64, f64) = (-dz, dx);
                let corner = |r: f64, h: f64, k: f64, u: f64, v: f64| {
                    self.vertex(
                        [cx + r * (dx + k * sx), foot + h, cz + r * (dz + k * sz)],
                        [dx, 0.0, dz],
                        [u, v],
                        color,
                    )
                };
                let v = [
                    corner(r0, y, -1.0, 0.0, cell),
                    corner(r0, y, 1.0, 1.0, cell),
                    corner(r1, next, 1.0, 1.0, cell + cells),
                    corner(r1, next, -1.0, 0.0, cell + cells),
                ];
                for t in quad(v) {
                    self.block.draw(Surface::Bars, t);
                }
            }
            y = next;
            cell += cells;
        }
        let lamp = self.trim(Trim::Lamp, RED_LAMP);
        for share in [0.5, 1.0] {
            let h = foot + height * share;
            let r = if share < 1.0 { half[0] * 0.62 } else { 0.3 };
            self.cuboid([cx - r, cx + r], [h, h + 0.6], [cz - r, cz + r], lamp);
        }
    }

    /// An upright face of a kiosk, its picture starting on the left of whoever
    /// looks at it.
    fn panel(&mut self, panel: &Panel, color: [u8; 4]) {
        let toward = add(
            mul(self.f.x, panel.toward[0]),
            mul(self.f.z, panel.toward[1]),
        );
        let [mut a, mut b] = panel.ends;
        let across = sub(self.f.plan(b[0], b[1]), self.f.plan(a[0], a[1]));
        if dot(right(across), toward) < 0.0 {
            (a, b) = (b, a);
        }
        let ([u, v], y) = (panel.uv(), panel.y);
        let n = [panel.toward[0], 0.0, panel.toward[1]];
        let corner =
            |p: P2, i: usize, j: usize| self.vertex([p[0], y[j], p[1]], n, [u[i], v[j]], color);
        let corners = [
            corner(a, 0, 0),
            corner(b, 1, 0),
            corner(b, 1, 1),
            corner(a, 0, 1),
        ];
        for t in quad(corners) {
            self.block.draw(Surface::Trim, t);
        }
    }

    /// Open to the walkers and to the end the traffic comes from, with racks on
    /// the other end and an advert to the street. The shutters are drawn closed:
    /// trim.gdshader rolls them up by day.
    fn newsstand(&mut self, body: &Body, net: &Network) {
        let stand = Stand::new(&self.f, body, net);
        let (name, brand) = stand_names(self.shops, body);
        let Stand { w, d, seed, .. } = stand;
        let x = |v: f64| stand.x(v);
        let span = |a: f64, b: f64| {
            let (a, b) = (x(a), x(b));
            [a.min(b), a.max(b)]
        };
        let paint = |part: Trim, detail: u8| dressing::paint(seed, part, detail, Kind::Landmark);
        let skin = |look: KioskLook| paint(Trim::Kiosk, look as u8);
        let (street, walkers) = ([0.0, -1.0], [0.0, 1.0]);
        let ahead = [x(1.0) - x(0.0), 0.0];
        let behind = mul(ahead, -1.0);
        let (low, roof, open) = (-0.4, STAND_ROOF_M, STAND_OPEN_M);
        const FLOOR: f64 = 0.06;
        const THICK: f64 = 0.1;
        const JAMB: f64 = 0.2;
        const SILL: f64 = 0.9;
        // The fridge stands in the end wall, beside the window.
        const FRIDGE: [f64; 2] = [0.1, 0.72];
        let window = [0.85, (d - 0.25).max(0.85)];

        // Outside. The numbers are where it starts and ends, and between what heights.
        let ends = |at: f64, z: [f64; 2]| [[x(at), z[0]], [x(at), z[1]]];
        let long = |z: f64, along: [f64; 2]| [[x(along[0]), z], [x(along[1]), z]];
        let sheet = |ends: [P2; 2], toward: P2, y: P2| Panel::new(ends, toward, y);
        let (plain, papers) = (skin(KioskLook::Body), skin(KioskLook::Papers));
        let walls = [
            (long(0.0, [0.0, w]), street, [low, roof], plain),
            (ends(0.0, [0.0, d]), behind, [low, roof], papers),
            (ends(w, [0.0, d]), ahead, [low, SILL], papers),
            (ends(w, [0.0, window[0]]), ahead, [SILL, open], plain),
            (ends(w, [window[1], d]), ahead, [SILL, open], plain),
            (ends(w, [0.0, d]), ahead, [open, roof], plain),
            (long(d, [0.0, w]), walkers, [low, FLOOR], plain),
            (long(d, [0.0, w]), walkers, [open, roof], plain),
            (long(d, [0.0, JAMB]), walkers, [FLOOR, open], plain),
            (long(d, [w - JAMB, w]), walkers, [FLOOR, open], plain),
        ];
        for (ends, toward, y, color) in walls {
            self.panel(&sheet(ends, toward, y), color);
        }
        // Big letters right below the roof, to both sides.
        let middle = [w / 2.0 - 1.76, w / 2.0 + 1.76];
        for (z, toward) in [(-0.01, street), (d + 0.01, walkers)] {
            let board = sheet(long(z, middle), toward, [open + 0.005, roof - 0.005]);
            self.panel(&board.whole(), skin(KioskLook::Words));
        }
        let wide = (w - 0.7).min(5.2);
        let ad = [w / 2.0 - wide / 2.0, w / 2.0 + wide / 2.0];
        let ad = sheet(long(-0.03, ad), street, [2.06 - wide / 4.0, 2.06]);
        let shown = [seed, Trim::Advert as u8, brand, (wide * 16.0).round() as u8];
        self.panel(&ad.above_its_foot(), shown);

        // Inside.
        let inner = skin(KioskLook::Inside);
        let covers = paint(Trim::Rack, 0);
        let (near, far) = (THICK, d - THICK);
        let rooms = [
            (long(near, [THICK, w - THICK]), walkers, open, covers),
            (ends(THICK, [near, far]), ahead, open, covers),
            (ends(w - THICK, [near, far]), behind, SILL, inner),
            (ends(w - THICK, [window[1], far]), behind, open, inner),
            (long(far, [THICK, JAMB]), street, open, inner),
            (long(far, [w - JAMB, w - THICK]), street, open, inner),
        ];
        for (ends, toward, top, color) in rooms {
            self.panel(&sheet(ends, toward, [FLOOR, top]), color);
        }
        for (y, up, color) in [
            (FLOOR, 1.0, paint(Trim::Concrete, 0)),
            (open + 0.04, -1.0, skin(KioskLook::Ceiling)),
        ] {
            let [a, b] = span(0.0, w);
            let lid = [[a, y, 0.0], [b, y, 0.0], [b, y, d], [a, y, d]];
            self.face(Surface::Trim, &lid, [0.0, up, 0.0], color);
        }
        let metal = paint(Trim::Metal, 0);
        for k in 0..4 {
            // The planks the magazines stand on, a third of a metre apart.
            let y = 0.33 + 0.34 * f64::from(k);
            let y = [y, y + 0.02];
            self.cuboid(span(THICK, w - 0.7), y, [near, near + 0.14], metal);
            self.cuboid(span(THICK, 0.24), y, [near, far], metal);
            self.cuboid(span(-0.14, 0.0), y, [0.3, d - 0.3], metal);
        }
        let steel = paint(Trim::Fridge, 1);
        self.cuboid(span(w - 0.68, w - 0.02), [FLOOR, 2.0], FRIDGE, steel);
        let door = sheet(ends(w + 0.02, FRIDGE), ahead, [0.12, 1.98]);
        self.panel(&door.above_its_foot(), paint(Trim::Fridge, 0));
        let front = [d - 0.62, d - 0.14];
        let counter = paint(Trim::Rack, 3);
        self.cuboid(span(w - 1.6, w - 0.14), [FLOOR, 0.94], front, counter);
        for k in 0..3_u8 {
            let at = 0.32 + 0.44 * f64::from(k);
            let tall = 0.24 + 0.22 * draw(body.seed, 90 + u64::from(k));
            let pile = paint(Trim::Rack, 1);
            self.cuboid(span(at, at + 0.34), [FLOOR, tall], front, pile);
            // Today's, face up, to be read from the sidewalk.
            let [a, b] = span(at, at + 0.34);
            let up = [0.0, 1.0, 0.0];
            let cover = paint(Trim::Rack, 4);
            let corner =
                |x: f64, z: usize, uv: P2| self.vertex([x, tall + 0.004, front[z]], up, uv, cover);
            let page = quad([
                corner(b, 1, [0.0, 0.0]),
                corner(a, 1, [1.0, 0.0]),
                corner(a, 0, [1.0, 1.0]),
                corner(b, 0, [0.0, 1.0]),
            ]);
            for t in page {
                self.block.draw(Surface::Trim, t);
            }
        }
        // Balls, bags and dolls hang where both sides can see them.
        let hung = |k: u8| paint(Trim::Rack, 2 + 8 * (1 + (seed ^ k.wrapping_mul(37)) % 8));
        for k in 0..5_u8 {
            let at = 0.4 + (w - 0.9) * f64::from(k) / 5.0;
            let y = [1.72 + 0.06 * f64::from(k % 2), 2.1];
            self.cuboid(span(at, at + 0.2), y, [d - 0.32, d - 0.16], hung(k));
        }
        // The narrowest ones have no window to hang them in.
        let more = if window[1] - window[0] > 0.6 {
            5..8_u8
        } else {
            0..0
        };
        for k in more {
            let at = window[0] + 0.06 + (window[1] - window[0]) * f64::from(k - 5) / 3.0;
            let y = [1.78, 2.1];
            self.cuboid(span(w - 0.3, w - 0.14), y, [at, at + 0.2], hung(k));
        }

        // The racks of the far end hang outside, in a shallow cupboard.
        let cupboard = [0.26, d - 0.26];
        let shelf = [-STAND_SIDE_M, 0.0];
        self.panel(&sheet(ends(-0.02, cupboard), behind, [0.3, 2.04]), covers);
        let sides = [
            ([0.26, 0.3], [0.26, 2.1]),
            ([d - 0.3, d - 0.26], [0.26, 2.1]),
            (cupboard, [2.04, 2.1]),
        ];
        for (z, y) in sides {
            self.cuboid(span(shelf[0], shelf[1]), y, z, plain);
        }

        // Everything a shutter covers, with v measured down from its roll.
        let shutter = paint(Trim::Shutter, 0);
        for (ends, toward, y) in [
            (long(d - 0.02, [JAMB, w - JAMB]), walkers, [0.0, open]),
            (ends(w + 0.05, [0.04, d - 0.2]), ahead, [0.0, open]),
            (ends(-STAND_SIDE_M - 0.01, cupboard), behind, [0.26, 2.06]),
        ] {
            self.panel(&sheet(ends, toward, y).below_its_top(), shutter);
        }

        let slab = span(-0.25, w + 0.25);
        let eaves = if d < 2.0 { 0.55 } else { 0.9 };
        self.cuboid(slab, [roof, roof + 0.14], [-0.2, d + eaves], plain);
        let y = [roof + 0.14, roof + 0.72];
        self.cuboid([0.15, w - 0.15], y, [0.35, d - 0.35], plain);
        for (a, b, z) in [(0.2, w - 0.2, 0.32), (w - 0.2, 0.2, d - 0.32)] {
            let (a, b) = ([a, 0.0, z], [b, 0.0, z]);
            self.sign_cell(a, b, y, name, YELLOW_ON_RED, false);
        }
    }

    /// The board people look for, on its post.
    fn metro_board(&mut self, z: f64) {
        let Some(cell) = self.shops.cell(SIGN_METRO) else {
            return;
        };
        let dark = self.trim(Trim::Metal, 0);
        self.cuboid([0.02, 0.14], [0.0, 3.5], [z - 0.06, z + 0.06], dark);
        let (x, y) = ([0.14, 1.94], [2.85, 3.45]);
        self.cuboid(x, y, [z - 0.05, z + 0.05], dark);
        for (a, b, z) in [(x[0], x[1], z - 0.06), (x[1], x[0], z + 0.06)] {
            let (a, b) = (self.f.plan(a, z), self.f.plan(b, z));
            let y = y.map(|y| y + self.f.y);
            dressing::board(
                self.block,
                [a, b],
                y,
                [0.31, 0.69],
                cell,
                WHITE_ON_BLUE,
                false,
            );
        }
    }

    /// Where the stairs do not fit, the board alone.
    fn metro_totem(&mut self) {
        let [w, d] = self.f.size;
        let foot = self.trim(Trim::Concrete, 0);
        self.cuboid([0.0, w], [-0.4, 0.16], [0.0, d], foot);
        self.metro_board(d / 2.0);
    }

    fn metro_stairs(&mut self) {
        let [w, d] = self.f.size;
        let (stone, steel) = (self.trim(Trim::Concrete, 0), self.trim(Trim::Glass, 0));
        const THICK: f64 = 0.22;
        let y = [-0.4, 0.62];
        self.cuboid([0.0, w], y, [0.0, THICK], stone);
        self.cuboid([0.0, w], y, [d - THICK, d], stone);
        self.cuboid([w - THICK, w], y, [THICK, d - THICK], stone);
        // Glass over the low walls.
        for (a, b, n) in [
            ([0.0, 0.11], [w, 0.11], [0.0, 0.0, -1.0]),
            ([0.0, d - 0.11], [w, d - 0.11], [0.0, 0.0, 1.0]),
            ([w - 0.11, 0.0], [w - 0.11, d], [1.0, 0.0, 0.0]),
        ] {
            let l = dist(a, b);
            for k in [1.0, -1.0] {
                let n = [n[0] * k, 0.0, n[2] * k];
                let v = [(a, 0.0, 0.62), (b, l, 0.62), (b, l, 1.12), (a, 0.0, 1.12)]
                    .map(|(p, u, y)| self.vertex([p[0], y, p[1]], n, [u, y - 0.06], steel));
                for t in quad(v) {
                    self.block.draw(Surface::Trim, t);
                }
            }
        }
        // The way down is only painted, in depth: UV runs across it and in.
        let hole = self.trim(Trim::Stairs, 0);
        let (l, r) = (0.15, w - THICK);
        let v = [
            ([l, THICK], [0.0, 0.0]),
            ([r, THICK], [0.0, r - l]),
            ([r, d - THICK], [d - 2.0 * THICK, r - l]),
            ([l, d - THICK], [d - 2.0 * THICK, 0.0]),
        ]
        .map(|(p, uv): (P2, P2)| self.vertex([p[0], 0.03, p[1]], [0.0, 1.0, 0.0], uv, hole));
        for t in quad(v) {
            self.block.draw(Surface::Trim, t);
        }
        self.metro_board(0.11);
    }
}

/// Draws the whole of those that do not stand on the walls of their outline, and
/// says whether it did.
pub fn stand(
    landmark: Landmark,
    body: &Body,
    terrain: &Terrain,
    trade: (&Shops, bool),
    block: &mut BlockBuilder,
) -> bool {
    match landmark {
        Landmark::Wave => copan::emit(body, terrain, trade, block),
        Landmark::Bandeiras => {
            bandeiras::emit(body, terrain, trade.1, block);
            true
        }
        Landmark::Obelisco => {
            obelisco::emit(body, terrain, trade.1, block);
            true
        }
        // Drawn with the ground, in all the blocks it covers.
        Landmark::Marquise => true,
        Landmark::Oca => {
            niemeyer::oca(body, trade.1, block);
            true
        }
        Landmark::Auditorium => {
            niemeyer::auditorium(body, trade.1, block);
            true
        }
        Landmark::Planetarium => {
            niemeyer::planetarium(body, trade.1, block);
            true
        }
        Landmark::Assembly => {
            niemeyer::assembly(body, terrain, trade.1, block);
            true
        }
        Landmark::Porch => {
            niemeyer::porch(body, trade.1, block);
            true
        }
        Landmark::Japanese => {
            niemeyer::japanese(body, terrain, trade.1, block);
            true
        }
        Landmark::Navigator => {
            niemeyer::navigator(body, trade.1, block);
            true
        }
        Landmark::Bienal | Landmark::AfroMuseum | Landmark::Cultures => {
            niemeyer::pavilion(landmark, body, terrain, trade.1, block);
            true
        }
        _ => false,
    }
}

/// Ground that belongs to a landmark, drawn block by block as all ground is.
pub fn grounds(
    bodies: &[Body],
    terrain: &Terrain,
    bounds: &Rect,
    near: bool,
    block: &mut BlockBuilder,
) {
    for body in bodies {
        match body.landmark {
            Some(Landmark::Obelisco) => obelisco::mound_in(body, terrain, bounds, near, block),
            Some(Landmark::Marquise) => niemeyer::marquise_in(body, terrain, bounds, near, block),
            _ => {}
        }
    }
    niemeyer::bridge_in(terrain, bounds, near, block);
    niemeyer::crossing_in(terrain, bounds, near, block);
}

/// What is on the box of the museum and below it.
pub fn dress_museum(body: &Body, net: &Network, shops: &Shops, block: &mut BlockBuilder) {
    let mut m = Model {
        f: Frame::new(Landmark::Museum, body, net),
        landmark: Landmark::Museum,
        shops,
        near: true,
        finish: 0,
        block,
    };
    m.museum(body);
    m.pools();
}

/// Everything but the plain walls. `sides` are the walls that can be seen.
pub fn dress(
    landmark: Landmark,
    body: &Body,
    sides: &[Side],
    (net, terrain): (&Network, &Terrain),
    (shops, near): (&Shops, bool),
    block: &mut BlockBuilder,
) {
    let mut m = Model {
        f: Frame::new(landmark, body, net),
        landmark,
        shops,
        near,
        finish: 0,
        block,
    };
    // These stand on a slope: their front goes by the avenue.
    if let Some(tall) = landmark.above_the_avenue() {
        m.f.y = body.top - tall;
    }
    let foot = body.foot - m.f.y;
    match landmark {
        Landmark::Podium => m.podium(),
        Landmark::Slab => m.slab(),
        Landmark::Bank => m.bank(foot),
        Landmark::BankWing => m.bank_wing(foot),
        Landmark::Pyramid => m.pyramid(foot),
        Landmark::Broadcaster => m.broadcaster(foot),
        Landmark::OldMansion => m.old_mansion(),
        Landmark::RoseHouse => m.rose_house(),
        Landmark::Diner => m.diner(),
        Landmark::Church => m.church(),
        Landmark::School => m.school(),
        Landmark::Pasteur => m.pasteur(),
        Landmark::BrownSlab => m.brown_slab(foot),
        Landmark::Mall => m.mall(foot),
        Landmark::BlueTower => m.blue_tower(foot),
        Landmark::Nations => m.nations(foot),
        Landmark::DrumTower => m.drum_tower(foot),
        Landmark::CedarHouse => m.cedar_house(foot),
        Landmark::DrumFoot => m.drum_foot(foot),
        Landmark::ArtsTower => m.arts_tower(foot),
        Landmark::Treasury => m.central_bank(foot),
        Landmark::Newsstand => m.newsstand(body, net),
        Landmark::MetroStairs => m.metro_stairs(),
        Landmark::MetroTotem => m.metro_totem(),
        Landmark::Cathedral => m.cathedral(),
        Landmark::Opera => m.theatre(terrain),
        Landmark::WhiteTower => m.altino(body),
        Landmark::PinkTower => m.martinelli(body, terrain),
        Landmark::Station => m.luz(body, terrain),
        Landmark::Pinacoteca => m.pinacoteca(body),
        Landmark::JulioPrestes => m.julio_prestes(body),
        Landmark::JulioSheds => m.julio_sheds(body),
        Landmark::RedOffices => m.red_offices(body),
        Landmark::Market => m.market(body),
        Landmark::MarketOffice => m.market_office(body),
        Landmark::BricolaFoot => m.bricola_clock(body),
        Landmark::Monastery => m.monastery(body, terrain),
        Landmark::Abbey => m.abbey(body, terrain),
        Landmark::CloisterHouse => m.cloister_house(body, terrain),
        Landmark::Annex => m.annex(body),
        Landmark::MilkGlass => m.photo_house(foot),
        Landmark::GlassTower | Landmark::PyramidFoot | Landmark::Wave | Landmark::Museum => {}
        Landmark::RamosGarden => m.ramos_garden(terrain),
        Landmark::ZeroMark => m.zero_mark(terrain),
        Landmark::SeSquare => m.se_square(terrain),
        Landmark::Industrias => m.industrias(terrain),
        Landmark::Matriz => m.matriz(terrain),
        Landmark::Calvario => m.calvario(terrain),
        Landmark::Medicina => m.medicina(terrain),
        Landmark::MatrizDoO => m.matriz_do_o(),
        Landmark::Imigrantes => m.imigrantes(terrain),
        Landmark::Crespi => m.crespi(),
        Landmark::Javari => m.javari(terrain),
        Landmark::Belem => m.belem(terrain),
        Landmark::Stadium => m.stadium(terrain),
        Landmark::Footbridge => m.red_footbridge(terrain),
        Landmark::Platina => m.platina(),
        Landmark::TatuapeMall => m.tatuape_mall(body),
        Landmark::PalaceteSaoPaulo => m.palacete_tower(body),
        Landmark::RolimTower => m.rolim_lantern(body),
        Landmark::Justice => m.palace_of_justice(body),
        Landmark::College => m.college(body),
        Landmark::Founders => m.founders(terrain),
        Landmark::OfficeNorth => m.office(body, [[2358.9, -1433.5], [2334.6, -1424.1]], 7.2),
        Landmark::OfficeEast => m.office(body, [[2386.1, -1446.4], [2373.7, -1441.4]], 6.4),
        Landmark::DarkCorner => m.dark_corner(body, [2314.6, -1430.3]),
        Landmark::OldCourt => m.old_court(body, [[2310.7, -1447.3], [2300.8, -1471.5]]),
        Landmark::RoundHotel => m.round_hotel(body),
        Landmark::HotelFoot => m.hotel_foot(body),
        Landmark::BladedSlab => m.bladed_slab(body, 16.4),
        Landmark::BandedFoot => m.banded_foot(body),
        Landmark::Italia => m.italia(body),
        Landmark::ItaliaFoot => m.italia_foot(body),
        Landmark::ItaliaWing => m.italia_wing(body),
        Landmark::WoodenKiosk => m.wooden_kiosk(body),
        Landmark::SandTower => m.sand_fins(body),
        Landmark::GateOfGlass => m.gate_of_glass(),
        Landmark::Crystal => m.crystal(),
        Landmark::SteelTower => m.steel_tower(body),
        _ => {}
    }
    // Cornices, the marquise of the podium and the balustrades of the mansions.
    let top = body.top + landmark.parapet();
    let color = m.trim(Trim::Moulding, 0);
    let rows: &[(f64, f64, f64)] = match landmark {
        Landmark::Slab => &[(-0.6, 0.0, 0.25)],
        _ => &[],
    };
    let ledges = neighbours::of(landmark).map_or(&[][..], |n| n.ledges);
    for side in sides {
        let d = unit(sub(side.q, side.p));
        // To where it meets the one round the corner: no farther than on a square one.
        let bend = |at: P2| {
            let next = |s: &&Side| {
                (s.p != side.p || s.q != side.q) && (dist(s.p, at) < 0.05 || dist(s.q, at) < 0.05)
            };
            sides.iter().find(next).map_or(1.0, |s| {
                let n = unit(add(side.outward, s.outward));
                let c = dot(n, side.outward).max(0.1);
                ((1.0 - c * c).max(0.0).sqrt() / c).min(1.0)
            })
        };
        let bends = [bend(side.p), bend(side.q)];
        let shelf = |out: f64, y: [f64; 2]| Shelf {
            a: sub(side.p, mul(d, out * bends[0])),
            b: add(side.q, mul(d, out * bends[1])),
            outward: side.outward,
            out: [0.0, out],
            y,
            v0: body.street,
        };
        let faces = dressing::FRONT | dressing::TOP | dressing::BOTTOM;
        for (at, tall, out) in ledges {
            let low = at + if *at < 0.0 { top } else { body.street };
            // From afar only what cuts the sky or a long shadow.
            if near || *out > 0.8 {
                shelf(*out, [low, low + tall]).emit(m.block, Surface::Trim, faces, color);
            }
        }
        for (low, high, out) in rows {
            shelf(*out, [top + low, top + high]).emit(m.block, Surface::Trim, faces, color);
        }
    }
}

/// Solid pieces in front of a landmark: the floors of the porches and the foot
/// of the stairs.
pub fn annexes(body: &Body, net: &Network) -> Vec<Body> {
    let landmark = match body.landmark {
        Some(landmark) => landmark,
        None if body.kind == Kind::Gallery => Landmark::Museum,
        None => return Vec::new(),
    };
    let f = Frame::new(landmark, body, net);

    let boxes: Vec<([f64; 2], [f64; 2], f64)> = match landmark {
        Landmark::Museum => museum::solids(f.size),
        _ => Vec::new(),
    };
    boxes
        .into_iter()
        .map(|(x, z, height)| {
            let ring = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]]
                .map(|p| f.plan(p[0], p[1]));
            let shape = poly::piece(&ring);
            Body {
                rings: poly::to_rings(&shape),
                bounds: poly::bounds(&shape),
                shape,
                kind: Kind::Painted,
                landmark: None,
                paint: CONCRETE,
                floors: 1,
                floating: false,
                foot: body.foot.min(body.street - 1.5),
                top: body.street + height,
                ..body.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn every_fixed_sign_is_in_the_list_of_shops() {
        let shops = Shops::shipped();
        assert!(shops.is_ok_and(|s| {
            let names = [SIGN_BROADCASTER, SIGN_METRO];
            let brands = [BRAND_BANK, BRAND_DINER];
            names.iter().all(|n| s.cell(n).is_some()) && brands.iter().all(|b| s.brand(b).is_some())
        }));
    }

    #[test]
    fn every_place_is_listed_once() {
        for (i, (id, landmark)) in PLACES.iter().enumerate() {
            assert_eq!(Landmark::of(*id), Some(*landmark));
            assert!(!is_repeated(*id));
            assert!(PLACES[..i].iter().all(|p| p.0 != *id));
        }
        assert_eq!(Landmark::of(1), None);
    }

    #[test]
    fn the_names_of_the_kiosks_are_in_the_sheet() {
        let shops = Shops::shipped().unwrap();
        let stands = shops.trade("banca").map(|t| shops.cells_of(t).len());
        assert!(stands.is_some_and(|n| n > 3));
    }
}
