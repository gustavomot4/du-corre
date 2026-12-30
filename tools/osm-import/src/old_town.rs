//! The ground, the lamps and the trees round the historic buildings of the
//! centre, where the map alone is not enough: gardens cut below the street,
//! posts of black iron, imperial palms. What is built there is in `landmarks`.
//! Places come from the map and from photographs that were only looked at
//! (docs/mapa.md).

use crate::buildings::{Body, Kind};
use crate::college;
use crate::geo::{P2, Region, add, dist, dot, inside, lerp, mul, project, sub, unit};
use crate::landmarks::Landmark;
use crate::poly;
use crate::se_square;
use crate::terrain::Terrain;
use crate::{arena, bento, julio, luz, market};

/// A garden with a street above it on one side: Praça Ramos de Azevedo. From the
/// lower end of the wall to the upper one, as seen from the street with the
/// valley in front.
pub const RAMOS_WALL: [P2; 2] = [[1829.0, -1794.8], [1771.9, -1712.8]];
/// The rest of its outline, on from the second.
const RAMOS_REST: [P2; 6] = [
    [1771.0, -1710.2],
    [1807.3, -1683.6],
    [1819.6, -1670.4],
    [1829.8, -1671.1],
    [1885.1, -1749.4],
    [1878.2, -1757.5],
];
/// World height of the grass below the wall.
pub const RAMOS_FLOOR: f64 = -78.05;
/// How far the paving of the street goes on over the garden, up to the wall.
pub const RAMOS_WALK_M: f64 = 4.6;
/// The ground is cut from here on, before the edge of the garden, so that the
/// bank of the last cell of the terrain stays behind the wall and the steps. That cell can
/// carry the cut this far back towards the street.
const CUT_M: f64 = -2.7;
const CELL_REACH_M: f64 = 5.6;
/// Where the paving laid over that bank begins.
pub const RAMOS_PAVED_M: f64 = CUT_M - 0.1 - CELL_REACH_M;
/// Grass slopes this long lead down from its other sides.
const SLOPE_M: f64 = 11.0;

/// The outline of the garden.
fn ramos() -> Vec<P2> {
    RAMOS_WALL.into_iter().chain(RAMOS_REST).collect()
}

/// Metres from the edge of the street into the garden, along the whole wall.
fn past_the_wall(p: P2) -> f64 {
    let along = unit(sub(RAMOS_WALL[1], RAMOS_WALL[0]));
    // `right` of the way in is the way along.
    dot(sub(p, RAMOS_WALL[0]), [along[1], -along[0]])
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cuts the garden out of the hillside.
pub fn sink(terrain: &mut Terrain) {
    luz::sink(terrain);
    bento::sink(terrain);
    arena::sink(terrain);
    let ring = ramos();
    let rings = [ring.clone()];
    let bounds = crate::geo::Rect::around(&ring).grown(2.0);
    let along = unit(sub(RAMOS_WALL[1], RAMOS_WALL[0]));
    let into = [along[1], -along[0]];
    let nodes: Vec<(usize, usize)> = terrain.nodes_in(&bounds).collect();
    for (i, j) in nodes {
        let p = terrain.node(i, j);
        let deep = past_the_wall(p);
        let on_the_street =
            (CUT_M..0.1).contains(&deep) && inside(add(p, mul(into, 0.3 - deep)), &rings);
        if !on_the_street && !inside(p, &rings) {
            continue;
        }
        let edge = (1..ring.len())
            .map(|k| project(p, ring[k], ring[(k + 1) % ring.len()]).1)
            .fold(f64::MAX, f64::min);
        let floor = RAMOS_FLOOR - 0.45 * smooth((deep - 18.0) / 40.0);
        let at = j * terrain.nx + i;
        let was = terrain.heights[at];
        terrain.heights[at] = was.min(was + (floor - was) * smooth(edge / SLOPE_M));
    }
}

/// Where nothing else may stand: terraces, stairs and the pool.
pub fn taken(p: P2) -> bool {
    let along = unit(sub(RAMOS_WALL[1], RAMOS_WALL[0]));
    let (x, z) = (dot(sub(p, RAMOS_WALL[0]), along), past_the_wall(p));
    let long = dist(RAMOS_WALL[0], RAMOS_WALL[1]);
    let paving = (RAMOS_PAVED_M..RAMOS_WALK_M + 2.0).contains(&z);
    let pool = (41.0..85.0).contains(&x) && (0.0..18.5).contains(&z);
    (-1.0..long + 1.0).contains(&x) && (paving || pool)
        || se_square::taken(p)
        || college::taken(p)
        || luz::taken(p)
        || bento::taken(p)
        || arena::taken(p)
}

/// Lawns people walk up to: no rail round them.
pub fn is_open_lawn(p: P2) -> bool {
    inside(p, &[ramos()]) || se_square::holds(p) || college::holds(p)
}

/// Squares the map draws in a way of its own, all paved.
/// Round the Copan the shops and the lobbies open on the pavement: no walls of yards.
const COPAN_BLOCKS: [P2; 7] = [
    [1072.0, -1625.0],
    [1090.0, -1600.0],
    [1240.0, -1600.0],
    [1262.0, -1740.0],
    [1205.0, -1815.0],
    [1125.0, -1800.0],
    [1095.0, -1690.0],
];

/// Where one walks from the shops to the kerbs: before the Copan, round the white slab
/// and on the other side of the avenue.
const COPAN_FRONT: [P2; 8] = [
    [1100.0, -1604.0],
    [1110.0, -1608.0],
    [1121.0, -1637.0],
    [1146.0, -1652.0],
    [1186.0, -1651.0],
    [1186.0, -1660.0],
    [1150.0, -1668.0],
    [1108.0, -1656.0],
];
const SLAB_LOT: [P2; 8] = [
    [1186.0, -1651.0],
    [1214.0, -1678.0],
    [1232.0, -1684.0],
    [1216.0, -1752.0],
    [1196.0, -1752.0],
    [1118.0, -1676.0],
    [1150.0, -1668.0],
    [1186.0, -1660.0],
];
/// The corner of the Edifício Itália, between the two avenues.
const ITALIA_LOT: [P2; 8] = [
    [1212.0, -1758.0],
    [1248.0, -1800.0],
    [1262.0, -1810.0],
    [1286.0, -1804.0],
    [1292.0, -1790.0],
    [1284.0, -1736.0],
    [1262.0, -1722.0],
    [1232.0, -1750.0],
];
const RENATA_LOT: [P2; 4] = [
    [1092.0, -1690.0],
    [1124.0, -1700.0],
    [1142.0, -1764.0],
    [1094.0, -1756.0],
];

/// Praça Antônio Prado, from the Martinelli to the Edifício Altino Arantes.
const PRADO: [P2; 10] = [
    [2153.4, -1750.2],
    [2166.2, -1776.4],
    [2170.0, -1777.5],
    [2208.6, -1739.0],
    [2212.6, -1726.0],
    [2196.0, -1711.0],
    [2186.0, -1716.0],
    [2178.4, -1734.4],
    [2168.0, -1742.0],
    [2158.6, -1749.0],
];

const PRADO_LAMPS: [P2; 6] = [
    [2163.0, -1757.0],
    [2173.5, -1750.5],
    [2170.0, -1769.0],
    [2189.5, -1741.0],
    [2192.0, -1726.0],
    [2204.5, -1721.5],
];
const PRADO_TREES: [P2; 3] = [[2169.0, -1761.5], [2178.5, -1759.5], [2182.0, -1735.0]];

pub fn is_open_ground(p: P2) -> bool {
    inside(p, &[COPAN_BLOCKS.to_vec()])
        || inside(p, &[ITALIA_LOT.to_vec()])
        || inside(p, &[PRADO.to_vec()])
        || luz::is_open(p)
        || julio::holds(p)
        || inside(p, &[julio::yard()])
        || market::holds(p)
        || bento::holds(p)
        || arena::is_open(p)
}

pub fn squares() -> Vec<Vec<P2>> {
    let mut all = vec![
        college::outline(),
        COPAN_FRONT.to_vec(),
        SLAB_LOT.to_vec(),
        RENATA_LOT.to_vec(),
        ITALIA_LOT.to_vec(),
        PRADO.to_vec(),
    ];
    all.extend(luz::outlines());
    all.extend(julio::outlines());
    all.push(market::yard());
    all.push(bento::outline());
    all.extend(arena::outlines());
    all
}

/// The solid heart of each monument, which draws the rest round it.
pub fn monuments(region: Region, terrain: &Terrain) -> Vec<Body> {
    let along = unit(sub(RAMOS_WALL[1], RAMOS_WALL[0]));
    let into = [along[1], -along[0]];
    let at = add(RAMOS_WALL[0], add(mul(along, 63.2), mul(into, 3.6)));
    let mut out = Vec::new();
    if region.holds(at, 0.0) {
        let c = |a: f64, b: f64| add(at, add(mul(along, a), mul(into, b)));
        let ring = [c(-1.7, -1.7), c(1.7, -1.7), c(1.7, 1.7), c(-1.7, 1.7)];
        let street = terrain.height(add(at, mul(into, -7.0))) + crate::ground::KERB_M;
        out.push(solid(
            Landmark::RamosGarden,
            &ring,
            [street - 1.0, street],
            4.0,
        ));
    }
    // The square is drawn from one of its beds, in the lighter of its two blocks.
    for (landmark, at, r, tall) in [
        (
            Landmark::ZeroMark,
            se_square::on_map(se_square::ZERO),
            0.42,
            1.3,
        ),
        (
            Landmark::SeSquare,
            se_square::on_map([85.0, 133.0]),
            0.4,
            0.5,
        ),
        (
            Landmark::Founders,
            college::on_map(college::COLUMN),
            2.9,
            8.0,
        ),
        (
            Landmark::Footbridge,
            add(arena::BRIDGE, mul(arena::OVER, arena::BRIDGE_M + 1.0)),
            0.5,
            0.5,
        ),
    ] {
        if region.holds(at, 0.0) {
            let c = |a: f64, b: f64| add(at, [a * r, b * r]);
            let ring = [c(-1.0, -1.0), c(1.0, -1.0), c(1.0, 1.0), c(-1.0, 1.0)];
            let street = terrain.height(at) + crate::ground::KERB_M;
            out.push(solid(landmark, &ring, [street - 0.5, street], tall));
        }
    }
    out
}

fn solid(landmark: Landmark, ring: &[P2], [foot, street]: P2, tall: f64) -> Body {
    let shape = poly::piece(ring);
    Body {
        seed: landmark as u64,
        paint: 0,
        rings: poly::to_rings(&shape),
        bounds: poly::bounds(&shape),
        shape,
        kind: Kind::Landmark,
        landmark: Some(landmark),
        built: None,
        part: false,
        floors: 1,
        floating: false,
        foot,
        street,
        top: street + tall,
    }
}

/// Streets and squares lit by posts of black iron with one globe.
const OLD_LAMPS: [&str; 29] = [
    "Rua Barão de Itapetininga",
    "Rua Conselheiro Crispiniano",
    "Rua Vinte e Quatro de Maio",
    "Rua Dom José de Barros",
    "Rua Sete de Abril",
    "Rua Marconi",
    "Rua Formosa",
    "Rua Quinze de Novembro",
    "Rua São Bento",
    "Rua Direita",
    "Rua José Bonifácio",
    "Rua do Comércio",
    "Rua da Quitanda",
    "Rua Álvares Penteado",
    "Rua João Brícola",
    "Rua Anchieta",
    "Rua Três de Dezembro",
    "Rua Senador Feijó",
    "Largo São Bento",
    "Largo da Misericórdia",
    "Praça do Patriarca",
    "Rua Roberto Simonsen",
    "Rua 15 de Novembro",
    "Rua do Tesouro",
    "Rua Araújo",
    "Rua Unaí",
    "Avenida São Luís",
    "Largo do Café",
    "Beco do Pinto",
];
/// And with three, where cars go too.
const TRIPLE_LAMPS: [&str; 14] = [
    "Praça Antônio Prado",
    "Avenida Ipiranga",
    "Praça Ramos de Azevedo",
    "Viaduto do Chá",
    "Rua Coronel Xavier de Toledo",
    "Praça da Sé",
    "Rua Boa Vista",
    "Rua Líbero Badaró",
    "Praça Doutor João Mendes",
    "Viaduto Santa Ifigênia",
    "Praça Padre Manoel da Nóbrega",
    "Largo Pátio do Colégio",
    "Viaduto Boa Vista",
    "Rua Floriano Peixoto",
];

/// The post a street of the old centre has instead of the usual one.
pub fn lamp_of(street: &str) -> Option<dc_world::PropKind> {
    if OLD_LAMPS.contains(&street) {
        return Some(dc_world::PropKind::OldLamp);
    }
    TRIPLE_LAMPS
        .contains(&street)
        .then_some(dc_world::PropKind::TripleLamp)
}

/// Streets of the old centre with the cables below the pavement and other posts.
const BURIED: [&str; 10] = [
    "Rua Epitácio Pessoa",
    "Rua Major Sertório",
    "Rua da Consolação",
    "Praça Clóvis Beviláqua",
    "Rua Benjamim Constant",
    "Rua Quintino Bocaiuva",
    "Rua Venceslau Brás",
    "Rua General Carneiro",
    "Rua Anita Garibaldi",
    "Largo São Francisco",
];

/// Whether the cables of a street run below it: all over the old centre.
pub fn is_buried(street: &str) -> bool {
    lamp_of(street).is_some() || BURIED.contains(&street)
}

/// What is planted in a row: from one point to another, every so many metres.
type Row = (P2, P2, f64);

/// The imperial palms between the garden and the valley, and those by the wall.
const PALMS: [Row; 3] = [
    ([1853.5, -1700.5], [1881.5, -1741.0], 6.2),
    ([1826.0, -1689.5], [1845.0, -1701.0], 7.4),
    ([1833.0, -1775.0], [1846.0, -1767.0], 7.6),
];
/// Lamps with one globe along the paths of the garden.
const GARDEN_LAMPS: [P2; 9] = [
    [1794.5, -1707.5],
    [1811.5, -1721.0],
    [1820.5, -1733.0],
    [1829.5, -1752.5],
    [1814.5, -1687.8],
    [1847.0, -1703.0],
    [1857.5, -1725.0],
    [1864.0, -1750.0],
    [1838.5, -1765.5],
];
/// Leafy trees of the garden.
const TREES: [P2; 13] = [
    [1803.0, -1699.0],
    [1812.0, -1704.0],
    [1822.5, -1701.5],
    [1833.5, -1709.0],
    [1841.0, -1719.0],
    [1842.5, -1733.0],
    [1834.5, -1745.5],
    [1821.5, -1755.0],
    [1826.0, -1770.0],
    [1861.0, -1733.5],
    [1872.0, -1750.5],
    [1791.0, -1712.5],
    [1838.0, -1690.0],
];
/// Low palms, ferns and round shrubs.
const SHRUBS: [P2; 12] = [
    [1799.0, -1718.5],
    [1801.5, -1720.0],
    [1815.5, -1739.0],
    [1817.5, -1742.5],
    [1825.5, -1727.5],
    [1828.5, -1731.0],
    [1830.0, -1724.5],
    [1833.0, -1728.0],
    [1827.0, -1721.0],
    [1836.0, -1723.5],
    [1811.0, -1712.0],
    [1820.0, -1711.0],
];

/// One thing to be planted, and how it looks and how large it is.
pub struct Planted {
    pub kind: dc_world::PropKind,
    pub at: P2,
    pub scale: f64,
}

pub fn planted() -> Vec<Planted> {
    use dc_world::PropKind;
    let mut out = Vec::new();
    let mut put = |kind, at: P2, scale| out.push(Planted { kind, at, scale });
    for (a, b, every) in PALMS {
        let n = (dist(a, b) / every).round().max(1.0) as usize;
        for k in 0..=n {
            put(PropKind::Palm, lerp(a, b, k as f64 / n as f64), 1.0);
        }
    }
    for at in GARDEN_LAMPS {
        put(PropKind::OldLamp, at, 1.0);
    }
    for (k, at) in TREES.into_iter().enumerate() {
        put(PropKind::Grove, at, 0.95 + 0.07 * (k % 4) as f64);
    }
    for (k, at) in SHRUBS.into_iter().enumerate() {
        put(PropKind::Bush, at, 1.1 + 0.2 * (k % 3) as f64);
    }
    for at in [[1119.5, -1654.0], [1132.0, -1661.0], [1110.0, -1628.0]] {
        put(PropKind::OldLamp, at, 1.0);
    }
    put(PropKind::Grove, [1125.5, -1656.5], 0.7);
    for at in PRADO_LAMPS {
        put(PropKind::TripleLamp, at, 1.0);
    }
    for (k, at) in PRADO_TREES.into_iter().enumerate() {
        put(PropKind::Grove, at, 0.72 + 0.08 * k as f64);
    }
    out.extend(se_square::planted());
    out.extend(college::planted());
    out.extend(luz::planted());
    out.extend(julio::planted());
    out.extend(market::planted());
    out.extend(bento::planted());
    out.extend(arena::planted());
    out
}

/// How the city hall paves a square, `g` of its ground: 8 more than the style of
/// `ground.gdshader`.
pub fn pavement(p: P2) -> Option<u8> {
    const FANS: u8 = 8 + 7;
    /// Black and white tiles with the map of the state, and sawn granite.
    const CITY: u8 = 8 + 2;
    const GRANITE: u8 = 8 + 6;
    /// Concrete and the bays of a car park, by `luz_floor.gdshaderinc`.
    const CONCRETE: u8 = 8 + 11;
    /// Red slabs with bands of grey, by `julio_floor.gdshaderinc`.
    const BANDS: u8 = 8 + 12;
    /// Small red tiles and grey slabs, by `bento_floor.gdshaderinc`.
    const BENTO: u8 = 8 + 13;
    /// Slabs round a stadium and its car parks, by `arena_floor.gdshaderinc`.
    const STADIUM: u8 = 8 + 14;
    /// Portuguese mosaic in dark waves.
    const WAVES: u8 = 8 + 5;
    /// The square of the cathedral, by `se_floor.gdshaderinc`.
    const SE: u8 = 8 + 8;
    /// And where the city began, by `college_floor.gdshaderinc`.
    const COLLEGE: u8 = 8 + 9;
    /// Pale stones in a grid of granite, by `prado_floor.gdshaderinc`.
    const GRID: u8 = 8 + 10;
    if college::holds(p) {
        return Some(COLLEGE);
    }
    if se_square::holds(p) {
        return Some(SE);
    }
    if julio::holds(p) {
        return Some(BANDS);
    }
    if bento::holds(p) {
        return Some(BENTO);
    }
    if arena::holds(p) {
        return Some(STADIUM);
    }
    if inside(p, &[julio::yard()]) || market::holds(p) {
        return Some(CONCRETE);
    }
    if let Some(floor) = luz::floor(p) {
        return Some(match floor {
            luz::Floor::Granite => GRANITE,
            luz::Floor::Concrete => CONCRETE,
        });
    }
    if inside(p, &[PRADO.to_vec()]) {
        return Some(GRID);
    }
    if inside(p, &[COPAN_FRONT.to_vec()]) {
        return Some(CITY);
    }
    if inside(p, &[ITALIA_LOT.to_vec()]) {
        return Some(WAVES);
    }
    if inside(p, &[SLAB_LOT.to_vec()]) {
        return Some(GRANITE);
    }
    inside(p, &[ramos()]).then_some(FANS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::right;

    #[test]
    fn the_garden_lies_on_the_far_side_of_its_wall() {
        let ring = ramos();
        let middle = mul(ring.iter().fold([0.0; 2], |a, b| add(a, *b)), 0.125);
        assert!(past_the_wall(middle) > 20.0);
        let along = unit(sub(RAMOS_WALL[1], RAMOS_WALL[0]));
        let turned = right([along[1], -along[0]]);
        assert!(dist(turned, along) < 1e-9);
        // The street above it and its own middle are free, the pool is not.
        assert!(!taken([1785.0, -1765.0]) && !taken(middle));
        assert!(taken([1806.0, -1741.0]));
        for thing in planted() {
            let square = se_square::holds(thing.at)
                || college::holds(thing.at)
                || luz::holds(thing.at)
                || julio::holds(thing.at)
                || market::holds(thing.at)
                || bento::holds(thing.at)
                || arena::is_open(thing.at);
            assert!(square || !taken(thing.at), "{:?}", thing.at);
        }
    }
}
