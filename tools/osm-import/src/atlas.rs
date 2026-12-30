//! What the big map of the game shows besides the streets: names of districts,
//! parks, stations and famous buildings, and the outlines worth drawing. It
//! ends up in `places.toml` (`dc_world::places`).

use std::collections::BTreeMap;

use dc_world::{BlockId, Outline, OutlineKind, Place, PlaceKind, PlaceMap, PropKind, StreetGraph};

use crate::geo::{P2, Region, add, dist, mul};
use crate::kiosks::Entrance;
use crate::osm::{Area, Osm};
use crate::poly::{self, Shapes};

/// Written over the streets, so they stand where there is room for them.
const DISTRICTS: &[(&str, P2)] = &[
    ("Paulista", [300.0, 330.0]),
    ("Baixo Augusta", [330.0, -640.0]),
    ("Consolação", [560.0, -1210.0]),
    ("Higienópolis", [-420.0, -1080.0]),
    ("Cerqueira César", [-1000.0, -330.0]),
    ("Jardins", [-760.0, 660.0]),
    ("Bixiga", [960.0, -520.0]),
    ("Bela Vista", [980.0, 330.0]),
    ("Paraíso", [1400.0, 1130.0]),
    ("Liberdade", [2100.0, -440.0]),
    ("Centro Velho", [2130.0, -1560.0]),
    ("República", [1300.0, -1700.0]),
    ("Santa Cecília", [700.0, -2060.0]),
    ("Santa Ifigênia", [1780.0, -2260.0]),
    ("Luz", [2180.0, -2520.0]),
    // Radial Leste.
    ("Parque Dom Pedro", [3020.0, -1560.0]),
    ("Glicério", [2760.0, -700.0]),
    ("Brás", [3700.0, -1560.0]),
    ("Mooca", [4900.0, -900.0]),
    ("Belém", [6500.0, -1850.0]),
    ("Tatuapé", [8330.0, -1980.0]),
    // From there to Itaquera.
    ("Vila Carrão", [9900.0, -2250.0]),
    ("Penha", [11450.0, -3600.0]),
    ("Vila Matilde", [12950.0, -2900.0]),
    ("Guilhermina", [14250.0, -3250.0]),
    ("Patriarca", [15500.0, -3150.0]),
    ("Artur Alvim", [17150.0, -2700.0]),
    ("Cohab I", [17650.0, -1950.0]),
    ("Itaquera", [19650.0, -1950.0]),
    // Marginal Pinheiros to Interlagos.
    ("Granja Julieta", [-5750.0, 8250.0]),
    ("Panamby", [-6900.0, 7950.0]),
    ("Santo Amaro", [-6000.0, 10250.0]),
    ("Socorro", [-5850.0, 11950.0]),
    ("Jurubatuba", [-4550.0, 12500.0]),
    ("Veleiros", [-5150.0, 12950.0]),
    ("Interlagos", [-4700.0, 14300.0]),
    ("Cidade Dutra", [-4850.0, 16050.0]),
    // Marginal Pinheiros.
    ("Pinheiros", [-4040.0, 830.0]),
    ("Butantã", [-5180.0, 900.0]),
    ("Jardim Paulistano", [-3300.0, 2150.0]),
    ("Itaim Bibi", [-2300.0, 2900.0]),
    ("Vila Olímpia", [-2900.0, 3700.0]),
    ("Cidade Jardim", [-4350.0, 3550.0]),
    ("Brooklin", [-3300.0, 4900.0]),
    ("Real Parque", [-4620.0, 5000.0]),
    ("Morumbi", [-5250.0, 6150.0]),
    ("Vila Cordeiro", [-4150.0, 6250.0]),
    // Marginal Tietê.
    ("Barra Funda", [-1000.0, -3560.0]),
    ("Bom Retiro", [1500.0, -3900.0]),
    ("Canindé", [3560.0, -4150.0]),
    ("Anhembi", [1150.0, -5350.0]),
    ("Casa Verde", [-900.0, -5700.0]),
    ("Santana", [3000.0, -5800.0]),
    ("Limão", [-2200.0, -5900.0]),
    ("Freguesia do Ó", [-4150.0, -6000.0]),
    ("Água Branca", [-2600.0, -4200.0]),
    ("Lapa", [-4900.0, -4350.0]),
    ("Piqueri", [-5900.0, -5950.0]),
    ("Vila Leopoldina", [-7300.0, -3900.0]),
    ("Vila dos Remédios", [-9300.0, -5300.0]),
    ("Vila Jaguara", [-7900.0, -5750.0]),
    ("Cebolão", [-9700.0, -4350.0]),
    ("Jaguaré", [-8600.0, -1700.0]),
    ("Alto de Pinheiros", [-6300.0, -1500.0]),
    ("Vila Guilherme", [4900.0, -5000.0]),
    ("Vila Maria", [6700.0, -4400.0]),
    ("Belenzinho", [5700.0, -3050.0]),
    // Bandeirantes and Jaraguá.
    ("Pirituba", [-7300.0, -8300.0]),
    ("Parque São Domingos", [-8430.0, -6570.0]),
    ("Jardim Íris", [-7030.0, -6900.0]),
    ("Jardim Regina", [-8580.0, -9400.0]),
    ("Vila Clarice", [-9260.0, -10000.0]),
    ("Jaraguá", [-9070.0, -11510.0]),
    ("City Jaraguá", [-8230.0, -13740.0]),
    // Brasilândia, and the ridge before it.
    ("Vila Palmeiras", [-3150.0, -6960.0]),
    ("Itaberaba", [-3950.0, -8150.0]),
    ("Vila Nova Cachoeirinha", [-1700.0, -9300.0]),
    ("Vila Penteado", [-2900.0, -9780.0]),
    ("Brasilândia", [-3890.0, -10310.0]),
    ("Jardim Damasceno", [-4270.0, -12110.0]),
];

/// Outlines of the survey by their number, negative for a relation, with the
/// name people use. Whatever belongs to a company has the name it goes by in the
/// game (docs/mapa.md).
const NAMED: &[(i64, PlaceKind, &str)] = &[
    (1_370_081_491, PlaceKind::Landmark, "Museu do Vão"),
    (1_218_038_200, PlaceKind::Landmark, "Conjunto Nacional"),
    (407_403_382, PlaceKind::Landmark, "Pirâmide da Indústria"),
    (1_460_250_380, PlaceKind::Landmark, "Rádio e TV Garoa"),
    (406_888_708, PlaceKind::Landmark, "Casarão Franco de Melo"),
    (301_601_819, PlaceKind::Landmark, "Casa das Rosas"),
    (316_590_804, PlaceKind::Landmark, "Igreja São Luís"),
    (8_093_737, PlaceKind::Landmark, "Catedral da Sé"),
    (46_927_931, PlaceKind::Landmark, "Theatro Municipal"),
    (191_607_149, PlaceKind::Landmark, "Altino Arantes"),
    (191_607_150, PlaceKind::Landmark, "Martinelli"),
    (8_100_248, PlaceKind::Landmark, "Copan"),
    (251_211_619, PlaceKind::Landmark, "Edifício Itália"),
    (8_105_832, PlaceKind::Landmark, "Estação da Luz"),
    (231_110_974, PlaceKind::Landmark, "Pinacoteca"),
    (51_414_740, PlaceKind::Landmark, "Estação Júlio Prestes"),
    (-4_602_996, PlaceKind::Landmark, "Mercadão"),
    (-4_611_189, PlaceKind::Landmark, "Mosteiro de São Bento"),
    (205_784_140, PlaceKind::Landmark, "Pátio do Colégio"),
    (
        48_661_210,
        PlaceKind::Landmark,
        "Biblioteca Mário de Andrade",
    ),
    (-7_398_292, PlaceKind::Park, "Parque Trianon"),
    (72_317_303, PlaceKind::Park, "Parque Mário Covas"),
    (-16_822_937, PlaceKind::Park, "Parque Augusta"),
    (161_217_162, PlaceKind::Park, "Praça Roosevelt"),
    (8_840_623, PlaceKind::Park, "Praça da República"),
    (230_916_732, PlaceKind::Park, "Largo do Arouche"),
    (8_843_657, PlaceKind::Park, "Parque Princesa Isabel"),
    (231_110_975, PlaceKind::Park, "Parque da Luz"),
    (48_511_928, PlaceKind::Park, "Vale do Anhangabaú"),
    (75_488_634, PlaceKind::Park, "Praça da Sé"),
    (237_212_801, PlaceKind::Park, "Praça da Liberdade"),
    (101_534_723, PlaceKind::Park, "Praça do Ciclista"),
    // Radial Leste.
    (-6_310_510, PlaceKind::Landmark, "Palácio das Indústrias"),
    (303_343_981, PlaceKind::Landmark, "Casa das Retortas"),
    (
        424_631_382,
        PlaceKind::Landmark,
        "Quartel do Parque Dom Pedro",
    ),
    (345_613_921, PlaceKind::Landmark, "Bom Jesus do Brás"),
    (207_393_698, PlaceKind::Landmark, "Estádio da Rua Javari"),
    (198_295_047, PlaceKind::Landmark, "Cotonifício Crespi"),
    (50_226_583, PlaceKind::Landmark, "São José do Belém"),
    (1_392_878_292, PlaceKind::Landmark, "Fábrica do Belenzinho"),
    (-4_585_475, PlaceKind::Landmark, "Estádio de Itaquera"),
    (30_033_852, PlaceKind::Metro, "Carrão"),
    (16_808_324, PlaceKind::Metro, "Penha"),
    (715_933_597, PlaceKind::Metro, "Vila Matilde"),
    (16_807_677, PlaceKind::Metro, "Artur Alvim"),
    (16_807_553, PlaceKind::Metro, "Corinthians-Itaquera"),
    (
        16_806_792,
        PlaceKind::Park,
        "Centro Esportivo Eduardo Gomes",
    ),
    (682_645_827, PlaceKind::Park, "Praça Haroldo Daltro"),
    (1_377_490_534, PlaceKind::Park, "Parque do Rincão"),
    (409_875_802, PlaceKind::Metro, "Pedro II"),
    (230_397_723, PlaceKind::Metro, "Brás"),
    (466_026_357, PlaceKind::Metro, "Bresser-Mooca"),
    (16_945_503, PlaceKind::Metro, "Belém"),
    (16_945_487, PlaceKind::Metro, "Tatuapé"),
    (299_735_681, PlaceKind::Park, "Parque Dom Pedro II"),
    (342_616_610, PlaceKind::Park, "Parque Benemérito José Brás"),
    (237_048_450, PlaceKind::Park, "Largo da Concórdia"),
    (16_809_565, PlaceKind::Park, "Praça Silvio Romero"),
    (237_689_571, PlaceKind::Park, "Largo São José do Belém"),
    // Marginal Pinheiros.
    (51_388_366, PlaceKind::Park, "Parque do Povo"),
    (75_196_540, PlaceKind::Park, "Parque Alfredo Volpi"),
    (1_055_191_647, PlaceKind::Park, "Parque Bruno Covas"),
    (423_876_509, PlaceKind::Park, "Largo da Batata"),
    // Marginal Tietê.
    (318_729_277, PlaceKind::Landmark, "Estádio do Canindé"),
    (317_517_550, PlaceKind::Landmark, "Estádio Nicolau Alayon"),
    (203_621_978, PlaceKind::Landmark, "Pavilhão do Anhembi"),
    (520_679_189, PlaceKind::Landmark, "Mercado da Lapa"),
    (157_905_662, PlaceKind::Landmark, "CEAGESP"),
    (104_410_401, PlaceKind::Landmark, "Museu de Arte Sacra"),
    (1_191_543_516, PlaceKind::Park, "Memorial da América Latina"),
    (158_296_140, PlaceKind::Park, "Campo de Bagatelle"),
    (299_735_683, PlaceKind::Park, "Praça Armênia"),
    (555_270_239, PlaceKind::Park, "Parque Jardim das Perdizes"),
    (320_142_567, PlaceKind::Park, "Parque Orlando Villas-Bôas"),
    (320_142_569, PlaceKind::Park, "Parque Cândido Portinari"),
    (23_268_044, PlaceKind::Park, "Parque Villa-Lobos"),
    (172_870_063, PlaceKind::Park, "Praça Panamericana"),
    (16_150_374, PlaceKind::Park, "Parque Piqueri"),
    (186_523_219, PlaceKind::Park, "Parque do Belém"),
    // Bandeirantes, Jaraguá and Brasilândia.
    (684_896_665, PlaceKind::Park, "Pico do Jaraguá"),
    (199_276_067, PlaceKind::Park, "Parque Anhanguera"),
    (607_553_618, PlaceKind::Park, "Parque Antônio Inocêncio"),
    (383_351_069, PlaceKind::Park, "Parque Cidade de Toronto"),
    (243_738_993, PlaceKind::Park, "Parque Rodrigo de Gásperi"),
    (79_437_680, PlaceKind::Park, "Parque Jacintho Alberto"),
    (
        174_698_036,
        PlaceKind::Landmark,
        "Matriz de Nossa Senhora do Ó",
    ),
    (543_894_559, PlaceKind::Park, "Parque Linear do Canivete"),
    (248_648_344, PlaceKind::Park, "Praça Flávio Rangel"),
    (529_088_751, PlaceKind::Metro, "Freguesia do Ó"),
    (529_088_943, PlaceKind::Metro, "João Paulo I"),
    (879_367_969, PlaceKind::Landmark, "Terminal Cachoeirinha"),
];

/// Streets that are a place by themselves.
const STREETS: [(&str, &str); 2] = [
    ("Elevado Presidente João Goulart", "Minhocão"),
    ("Avenida Duque de Caxias", "Rua do Som"),
];

/// Train stations along the rivers, by the part of their name that is a place.
const TRAINS: &[(&str, P2)] = &[
    ("Pinheiros", [-4814.0, 557.0]),
    ("Hebraica-Rebouças", [-4364.0, 1348.0]),
    ("Cidade Jardim", [-3602.0, 2640.0]),
    ("Vila Olímpia", [-3760.0, 3541.0]),
    ("Berrini", [-4174.0, 4797.0]),
    ("Morumbi", [-4670.0, 6667.0]),
    ("Barra Funda", [-1173.0, -3975.0]),
    ("Tiradentes", [2385.0, -3377.0]),
    ("Armênia", [2722.0, -3987.0]),
    ("Portuguesa-Tietê", [3129.0, -5012.0]),
    ("Carandiru", [3158.0, -5777.0]),
    ("Água Branca", [-3308.0, -4440.0]),
    ("Santa Marina", [-3653.0, -5239.0]),
    ("Lapa", [-4902.0, -4845.0]),
    ("Domingos de Moraes", [-6715.0, -4720.0]),
    ("Imperatriz Leopoldina", [-8341.0, -4173.0]),
    ("Ceasa", [-8848.0, -2672.0]),
    ("Villa-Lobos - Jaguaré", [-7835.0, -1741.0]),
    ("Cidade Universitária", [-5711.0, -424.0]),
    ("Pirituba", [-7163.0, -8072.0]),
    ("Jaraguá", [-8506.0, -11811.0]),
    ("Vila Aurora", [-9343.0, -13614.0]),
];
const BRIDGES: &[(&str, P2)] = &[
    ("Ponte Estaiada", [-4401.0, 5692.0]),
    ("Usina de Traição", [-3890.0, 3790.0]),
    ("Sambódromo do Anhembi", [1040.0, -5012.0]),
    ("Estaiadinha", [1924.0, -4646.0]),
    ("Torres da Ponte das Bandeiras", [2625.0, -4637.0]),
];

/// Patches smaller than this are not drawn, m².
const SMALLEST_M2: f64 = 300.0;
/// How far a drawn edge may be from the real one, m.
const ROUGH_M: f64 = 1.2;

pub struct Scene<'a> {
    pub osm: &'a Osm,
    pub region: Region,
    pub streets: &'a StreetGraph,
    pub metro: &'a [Entrance],
    pub props: &'a BTreeMap<(i32, i32), Vec<dc_world::Prop>>,
}

pub fn build(scene: &Scene) -> PlaceMap {
    let mut places: Vec<Place> = DISTRICTS
        .iter()
        .map(|(name, at)| place(PlaceKind::District, name, *at))
        .collect();
    let mut drawn: BTreeMap<OutlineKind, Shapes> = BTreeMap::new();
    for area in &scene.osm.areas {
        let named = NAMED.iter().find(|(id, ..)| *id == area.id);
        let kind = match named {
            Some((_, PlaceKind::Landmark | PlaceKind::Metro, _)) => OutlineKind::Building,
            Some(_) => OutlineKind::Green,
            _ if area.tags.is("natural", "water") => OutlineKind::Water,
            _ if is_green(area) => OutlineKind::Green,
            _ => continue,
        };
        let shapes = poly::from_rings(&area.rings);
        let Some(middle) = middle(&shapes) else {
            continue;
        };
        if let Some((_, kind, name)) = named {
            places.push(place(*kind, name, middle));
        }
        drawn.entry(kind).or_default().extend(shapes);
    }
    places.extend(STREETS.iter().filter_map(|(street, name)| {
        Some(place(
            PlaceKind::Landmark,
            name,
            half_way(scene.streets, street)?,
        ))
    }));
    places.extend(gate(scene).map(|at| place(PlaceKind::Landmark, "Portal da Liberdade", at)));
    places.extend(
        stations(scene.metro)
            .into_iter()
            .map(|(name, at)| place(PlaceKind::Metro, &name, at)),
    );
    places.extend(
        TRAINS
            .iter()
            .map(|(name, at)| place(PlaceKind::Metro, name, *at)),
    );
    places.extend(
        BRIDGES
            .iter()
            .map(|(name, at)| place(PlaceKind::Landmark, name, *at)),
    );
    places.retain(|p| scene.region.holds(p.at.map(f64::from), 0.0));
    places.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.name.cmp(&b.name)));
    places.dedup_by(|a, b| a.kind == b.kind && a.name == b.name);

    let outlines = drawn
        .into_iter()
        .map(|(kind, shapes)| Outline {
            kind,
            corners: corners(&shapes, scene.region),
        })
        .filter(|o| !o.corners.is_empty())
        .collect();
    PlaceMap { places, outlines }
}

fn place(kind: PlaceKind, name: &str, at: P2) -> Place {
    Place {
        kind,
        name: name.to_owned(),
        // Half a metre is finer than any map shows.
        at: at.map(|v| ((v * 2.0).round() / 2.0) as f32),
    }
}

fn is_green(area: &Area) -> bool {
    area.tags.is_any("leisure", &["park", "garden"]) || area.tags.is("natural", "wood")
}

/// The middle of the largest piece.
fn middle(shapes: &Shapes) -> Option<P2> {
    let largest = shapes
        .iter()
        .max_by(|a, b| poly::shape_area(a).total_cmp(&poly::shape_area(b)))?;
    let bounds = poly::bounds(largest);
    Some(mul(add(bounds.min, bounds.max), 0.5))
}

/// Triangles in decimetres, cut where the map ends.
pub fn corners(shapes: &Shapes, region: Region) -> Vec<[i32; 2]> {
    let shapes = poly::simplify(&poly::union(shapes), ROUGH_M);
    let mut out = Vec::new();
    for id in region.blocks() {
        let block = poly::rect(&Region::one(id).rect());
        for shape in poly::keep_larger_than(poly::intersect(&shapes, &block), SMALLEST_M2 / 16.0) {
            poly::triangulate(&shape, |triangle| {
                let rounded = triangle.map(|p| poly::p2(p).map(|v| (v * 10.0).round() as i32));
                let [a, b, c] = rounded;
                if a != b && b != c && c != a {
                    out.extend(rounded);
                }
            });
        }
    }
    out
}

/// A spot on the street, in the middle of its stretches.
fn half_way(streets: &StreetGraph, name: &str) -> Option<P2> {
    let points: Vec<P2> = streets
        .streets
        .iter()
        .filter(|s| s.name == name)
        .flat_map(|s| &s.points)
        .map(|p| [f64::from(p[0]), f64::from(p[2])])
        .collect();
    let sum = points.iter().fold([0.0; 2], |sum, p| add(sum, *p));
    let mean = mul(sum, 1.0 / points.len().max(1) as f64);
    points
        .into_iter()
        .min_by(|a, b| dist(*a, mean).total_cmp(&dist(*b, mean)))
}

fn gate(scene: &Scene) -> Option<P2> {
    scene.props.iter().find_map(|((x, z), props)| {
        let gate = props.iter().find(|p| p.kind == PropKind::Gate)?;
        let (left, top) = BlockId { x: *x, z: *z }.origin();
        Some([
            f64::from(left + gate.position[0]),
            f64::from(top + gate.position[2]),
        ])
    })
}

/// One place for each station, in the middle of its entrances.
fn stations(entrances: &[Entrance]) -> BTreeMap<String, P2> {
    let mut found: BTreeMap<String, Vec<P2>> = BTreeMap::new();
    for entrance in entrances {
        found
            .entry(entrance.station.clone())
            .or_default()
            .push(entrance.at);
    }
    found
        .into_iter()
        .map(|(name, at)| {
            let sum = at.iter().fold([0.0; 2], |sum, p| add(sum, *p));
            (name, mul(sum, 1.0 / at.len() as f64))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::Projection;

    fn square(id: i64, first: i64, x: f64, size: f64, tags: &str) -> String {
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let projection = Projection::new(0.0, 0.0);
        let mut out = String::new();
        for (i, [u, v]) in corners.into_iter().enumerate() {
            let (lat, lon) = projection.to_geographic([x + u * size, 20.0 + v * size]);
            out += &format!(
                r#"<node id="{}" lat="{lat}" lon="{lon}"/>"#,
                first + i as i64
            );
        }
        out += &format!(r#"<way id="{id}">"#);
        for i in [0, 1, 2, 3, 0] {
            out += &format!(r#"<nd ref="{}"/>"#, first + i);
        }
        out + tags + "</way>"
    }

    #[test]
    fn names_what_is_known_and_only_draws_the_rest() {
        let park = r#"<tag k="leisure" v="park"/>"#;
        let xml = format!(
            r#"<osm>{}{}{}{}</osm>"#,
            square(8_840_623, 10, 20.0, 60.0, park),
            square(5, 20, 100.0, 40.0, park),
            square(8_100_248, 30, 160.0, 30.0, r#"<tag k="building" v="yes"/>"#),
            square(6, 40, 200.0, 30.0, r#"<tag k="building" v="yes"/>"#),
        );
        let Ok(osm) = Osm::parse(&xml, Projection::new(0.0, 0.0)) else {
            panic!("the survey should be readable");
        };
        let entrance = |x: f64| Entrance {
            station: "Sé".to_owned(),
            at: [x, 100.0],
            stairs: true,
        };
        let map = build(&Scene {
            osm: &osm,
            region: Region::new(0, 0, 0, 0),
            streets: &StreetGraph::default(),
            metro: &[entrance(40.0), entrance(60.0)],
            props: &BTreeMap::new(),
        });
        let told: Vec<_> = map
            .places
            .iter()
            .map(|p| (p.kind, p.name.as_str(), p.at))
            .collect();
        assert_eq!(
            told,
            [
                (PlaceKind::Landmark, "Copan", [175.0, 35.0]),
                (PlaceKind::Park, "Praça da República", [50.0, 50.0]),
                (PlaceKind::Metro, "Sé", [50.0, 100.0]),
            ]
        );
        let area = |kind: OutlineKind| -> f64 {
            let outlines = map.outlines.iter().filter(|o| o.kind == kind);
            let twice: i64 = outlines
                .flat_map(|o| o.corners.as_chunks::<3>().0)
                .map(|[a, b, c]| {
                    i64::from(b[0] - a[0]) * i64::from(c[1] - a[1])
                        - i64::from(b[1] - a[1]) * i64::from(c[0] - a[0])
                })
                .sum();
            twice as f64 / 200.0
        };
        assert!((area(OutlineKind::Green) - 5200.0).abs() < 30.0);
        assert!((area(OutlineKind::Building) - 900.0).abs() < 10.0);
    }
}
