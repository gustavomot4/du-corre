//! The big green boards of the avenues and of the expressways, on an arm over the
//! lanes before each way out. What they say is what the map says is written there.

use std::collections::HashMap;

use dc_world::{BlockId, StreetClass, Surface};

use crate::buildings::Kind;
use crate::decks::Decks;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, add, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, Wall};
use crate::osm::Osm;
use crate::streets::{Edge, Network};
use crate::terrain::Terrain;

/// The list the letters are drawn from.
const SHEET: &str = include_str!("../../../game/godot/world/road_boards.gd");
/// Other spellings of the survey, small letters, and what the boards write.
const SPELLINGS: &[(&str, &str)] = &[
    ("itaim", "Itaim Bibi"),
    ("sto. amaro", "Santo Amaro"),
    ("interlagos e morumbi", "Interlagos"),
    ("autódromo de interlagos", "Autódromo"),
    ("cidade universitária", "Cid. Universitária"),
    ("ciudad universitária", "Cid. Universitária"),
    ("cidade universitaria", "Cid. Universitária"),
    ("c. universitária", "Cid. Universitária"),
    ("largo de pinheiros", "Lgo. de Pinheiros"),
    ("largo pinheiros", "Lgo. de Pinheiros"),
    ("marginal pinheiros", "Marg. Pinheiros"),
    ("marginal tietê", "Marg. Tietê"),
    ("faria lima", "Av. Faria Lima"),
    ("avenida faria lima", "Av. Faria Lima"),
    ("avenida brigadeiro faria lima", "Av. Faria Lima"),
    ("avenida rebouças", "Av. Rebouças"),
    ("avenida reboucas", "Av. Rebouças"),
    ("avenida brasil", "Av. Brasil"),
    ("avenida 9 de julho", "Av. Nove de Julho"),
    ("avenida juscelino kubitschek", "Av. J. Kubitschek"),
    ("avenida j. kubitschek", "Av. J. Kubitschek"),
    ("avenida bandeirantes", "Av. Bandeirantes"),
    ("avenida bandeirante", "Av. Bandeirantes"),
    ("av. bandeirantes", "Av. Bandeirantes"),
    ("avenida dos bandeirantes", "Av. Bandeirantes"),
    ("avenida r. marinho", "Av. R. Marinho"),
    ("avenida jornalista roberto marinho", "Av. R. Marinho"),
    ("avenida washington luis", "Av. Wash. Luís"),
    (
        "avenida engenheiro luís carlos berrini",
        "Av. L. C. Berrini",
    ),
    ("avenida l. c. berrini", "Av. L. C. Berrini"),
    ("avenida joão dias", "Av. João Dias"),
    ("avenida santo amaro", "Av. Santo Amaro"),
    ("ponte joão dias", "Pte. João Dias"),
    ("ponte morumbi", "Pte. Morumbi"),
    ("pte. e. matoso", "Pte. E. Matoso"),
    ("ponte e matoso", "Pte. E. Matoso"),
    ("ponte eusébio matoso", "Pte. E. Matoso"),
    ("ponte cidade jardim", "Pte. C. Jardim"),
    ("ponte cidade universitaria", "Pte. C. Universitária"),
    ("pte. c. universitária", "Pte. C. Universitária"),
    ("ponte laguna", "Pte. Laguna"),
    ("raposo tavares", "R. Tavares"),
    ("bittencourt", "R. Bittencourt"),
    ("régis bittencourt", "R. Bittencourt"),
    ("regis bittencourt", "R. Bittencourt"),
    ("castelo branco", "C. Branco"),
    ("rodovia dos imigrantes", "Imigrantes"),
    ("ancheita", "Anchieta"),
    ("joquei clube", "Jóquei Clube"),
    ("rua da consolação", "Consolação"),
    ("jardina", "Jardins"),
    ("pinheires", "Pinheiros"),
    ("jaguare", "Jaguaré"),
    ("praça panamericana", "Pça. Panamericana"),
    ("itaim bibi", "Itaim Bibi"),
    ("r bittencourt", "R. Bittencourt"),
    ("c branco", "C. Branco"),
    ("avenida francisco morato", "Butantã"),
    ("avenida cidade jardim", "Cidade Jardim"),
    ("avenida morumbi", "Morumbi"),
    ("pte. morumbi", "Pte. Morumbi"),
    ("brooklim", "Brooklin"),
    ("parque do ibirapuera", "Pq. Ibirapuera"),
    ("parque ibirapuera", "Pq. Ibirapuera"),
    ("avenida ibirapuera", "Av. Ibirapuera"),
    ("av. ibirapuera", "Av. Ibirapuera"),
    ("avenida 23 de maio", "Av. 23 de Maio"),
    ("avnida 23 de maio", "Av. 23 de Maio"),
    ("avenida vinte e três de maio", "Av. 23 de Maio"),
    ("avenida vinte e tres de maio", "Av. 23 de Maio"),
    ("avenida rubem berta", "Av. Rubem Berta"),
    ("avenida ruben berta", "Av. Rubem Berta"),
    ("avenida brazil", "Av. Brasil"),
    ("avenida pedro álvares cabral", "Av. P. Á. Cabral"),
    ("avenida paulista", "Av. Paulista"),
    ("rua sena madureira", "R. Sena Madureira"),
    ("r. sena madureira", "R. Sena Madureira"),
    ("rua tutóia", "R. Tutóia"),
    ("rua tutoia", "R. Tutóia"),
    ("aeroporto congonhas", "Congonhas"),
    ("túnel ayrton senna", "Túnel A. Senna"),
    ("tunel airton senna", "Túnel A. Senna"),
    ("italm", "Itaim"),
    ("paraiso", "Paraíso"),
    ("viia mariana", "Vila Mariana"),
    ("zone leste", "Zona Leste"),
    ("avenida jucelino kubitschek", "Av. J. Kubitschek"),
    ("moóca", "Mooca"),
    ("moôca", "Mooca"),
    ("zona leste mooca", "Mooca"),
    ("tatuape", "Tatuapé"),
    ("belem", "Belém"),
    ("aqua rasa", "Água Rasa"),
    ("agua rasa", "Água Rasa"),
    ("parque dom pedro", "Pq. Dom Pedro II"),
    ("pq. d. pedro", "Pq. Dom Pedro II"),
    ("rua dom pedro ii", "Pq. Dom Pedro II"),
    ("largo da concordia", "Lgo. da Concórdia"),
    ("largo da concórdia", "Lgo. da Concórdia"),
    ("mercardo municipal", "Mercado Municipal"),
    ("mercado municipal cantareira", "Mercado Municipal"),
    ("avenida radial leste", "Radial Leste"),
    ("avenida do estado", "Av. do Estado"),
    ("avenida salim farah maluf", "Av. Salim F. Maluf"),
    ("avenida celso garcia", "Av. Celso Garcia"),
    ("avenida aricanduva", "Av. Aricanduva"),
    ("avenida presidente wilson", "Av. Pres. Wilson"),
    ("vd. bresser", "Viaduto Bresser"),
    ("rodovia fernão dias", "Fernão Dias"),
    ("marginal tiête", "Marg. Tietê"),
    ("marginal tiete", "Marg. Tietê"),
    ("via anchieta", "Anchieta"),
    ("via imigrantes", "Imigrantes"),
    ("praça da liberdade", "Liberdade"),
    ("largo são josé do belem", "Belém"),
    ("largo são jose do belem", "Belém"),
    ("metro belem", "Belém"),
    ("jardim analia franco", "Vila Formosa"),
    ("presidente dutra", "Dutra"),
    ("via dutra", "Dutra"),
    ("rodovia ayrton senna", "Ayrton Senna"),
    ("rodovia dutra", "Dutra"),
    ("rodovia presidente dutra", "Dutra"),
    ("rodovia anhanguera", "Anhanguera"),
    ("via anhanguera", "Anhanguera"),
    ("rodovia bandeirantes", "Bandeirantes"),
    ("rodovia dos bandeirantes", "Bandeirantes"),
    ("via bandeirantes", "Bandeirantes"),
    ("rodovia castelo branco", "C. Branco"),
    ("via castelo branco", "C. Branco"),
    ("via fernão dias", "Fernão Dias"),
    ("via raposo tavares", "R. Tavares"),
    ("marg. tiete", "Marg. Tietê"),
    ("ceasa", "CEAGESP"),
    ("aeroporto guarulhos", "Guarulhos"),
    ("aeroporto de guarulhos", "Guarulhos"),
    ("avenida pacaembu", "Av. Pacaembu"),
    ("avenida inajar de souza", "Av. I. de Souza"),
    ("avenida ermano marchetti", "Av. E. Marchetti"),
    ("avenida cruzeiro do sul", "Av. Cruz. do Sul"),
    ("avenida braz leme", "Av. Braz Leme"),
    ("avenida pompeia", "Av. Pompeia"),
    ("avenida pompéia", "Av. Pompeia"),
    ("avenida sumaré", "Sumaré"),
    ("ponte piqueri", "Pte. do Piqueri"),
    ("ponte do piqueri", "Pte. do Piqueri"),
    ("ponte vila guilherme", "Pte. V. Guilherme"),
    ("ponte vila maria", "Pte. Vila Maria"),
    ("parque anhembi", "Pq. Anhembi"),
    ("anhembi", "Pq. Anhembi"),
    ("parque novo mundo", "Pq. Novo Mundo"),
    ("parque são domingos", "Pq. São Domingos"),
    ("vila nova cachoeirinha", "V. N. Cachoeirinha"),
    ("freguesia do o", "Freguesia do Ó"),
    ("são miguel paulista", "São Miguel"),
    ("viaduto elevado", "Elevado"),
    ("vila maria alta", "Vila Maria"),
    ("parque sao domingos", "Pq. São Domingos"),
    ("são paolo", "São Paulo"),
    ("rodoanel mário covas", "Rodoanel"),
    ("avenida marginal tietê central", "Marg. Tietê"),
    ("rodovias dutra", "Dutra"),
    ("via presidente dutra", "Dutra"),
    ("marg. pinheiros", "Marg. Pinheiros"),
    ("c. branco", "C. Branco"),
    ("avenida edgar facó", "Av. Edgar Facó"),
    ("avenida edgar faco", "Av. Edgar Facó"),
    ("avenida general edgar faco", "Av. Edgar Facó"),
    ("avenida e. marchetti", "Av. E. Marchetti"),
    (
        "avenida raimundo pereira de magalhães",
        "Av. R. P. Magalhães",
    ),
    ("avenida marquês de são vicente", "Av. M. S. Vicente"),
    ("avenida marques de são vicente", "Av. M. S. Vicente"),
    ("ponte da freguesia do ó", "Freguesia do Ó"),
    ("ponte freguesia do ó", "Freguesia do Ó"),
];

/// Lines on a board, and the size of it, m.
const MOST: usize = 3;
const WIDE_M: f64 = 4.4;
const LINE_M: f64 = 0.52;
const RIM_M: f64 = 0.24;
/// Room for the arrow beside the words.
const ARROW_M: f64 = 0.95;
/// Below the board, over the road.
const CLEAR_M: f64 = 5.6;
/// From the kerb to the post.
const POST_M: f64 = 0.75;
/// How long before the way out, best first.
const BEFORE_M: [f64; 6] = [90.0, 70.0, 110.0, 50.0, 130.0, 35.0];
/// Between two of them on the same side.
const APART_M: f64 = 38.0;

/// Numbers of `Trim::Board` in trim.gdshader besides those of the words.
pub const PANEL: u8 = 255;
pub const ARROW: u8 = 254;
pub const STEEL: u8 = 253;

struct Board {
    /// Foot of the post, the way of the traffic and which side it stands on.
    foot: P2,
    way: P2,
    hand: f64,
    ground: f64,
    /// From the post to the middle of the board.
    reach: f64,
    lines: Vec<u8>,
    /// Lean of the arrow: 0 goes on, 1 leaves on the right, 2 on the left.
    lean: u8,
}

#[derive(Default)]
pub struct Boards(Vec<Board>);

pub fn labels() -> Vec<&'static str> {
    let list = SHEET.split("const LABELS").nth(1).unwrap_or_default();
    let list = list.split("\n]").next().unwrap_or_default();
    list.split('"').skip(1).step_by(2).collect()
}

/// The number of what a board would write for a name of the map.
fn number(known: &[&str], raw: &str) -> Option<u8> {
    let small = raw.trim().to_lowercase();
    let told = SPELLINGS.iter().find(|(from, _)| *from == small);
    let find = |name: &str| known.iter().position(|k| k.to_lowercase() == name);
    let at = match told {
        Some((_, to)) => find(&to.to_lowercase()),
        None => find(&small),
    };
    at.and_then(|i| u8::try_from(i).ok())
}

impl Boards {
    pub fn find(osm: &Osm, net: &Network, decks: &Decks, terrain: &Terrain) -> Self {
        let known = labels();
        let mut of_node: HashMap<i64, Vec<(usize, f64)>> = HashMap::new();
        for (i, e) in net.edges.iter().enumerate() {
            for (id, s) in &e.nodes {
                of_node.entry(*id).or_default().push((i, *s));
            }
        }
        let mut out: Vec<Board> = Vec::new();
        for way in &osm.ways {
            let Some(first) = way.nodes.first() else {
                continue;
            };
            let big = way.tags.get("highway").is_some_and(|h| {
                ["motorway", "trunk", "primary"].contains(&h.trim_end_matches("_link"))
            });
            if !big || !way.tags.is("oneway", "yes") {
                continue;
            }
            let told = ["destination", "destination:street"];
            let mut lines: Vec<u8> = Vec::new();
            for name in told.iter().filter_map(|k| way.tags.get(k)) {
                for n in name.split(';').filter_map(|n| number(&known, n)) {
                    if !lines.contains(&n) && lines.len() < MOST {
                        lines.push(n);
                    }
                }
            }
            if lines.is_empty() {
                continue;
            }
            let points = osm.points(way);
            let Some(leaves) = points.get(1).map(|b| unit(sub(*b, points[0]))) else {
                continue;
            };
            // The street that comes to where this one begins.
            let comes = of_node.get(first).into_iter().flatten().filter(|(i, s)| {
                let e = &net.edges[*i];
                *s > 30.0 && e.one_way && e.class <= StreetClass::Primary && !e.bridge
            });
            let Some((edge, s)) = comes.max_by(|a, b| {
                let key = |(i, s): &(usize, f64)| (!net.edges[*i].link, *s);
                let (a, b) = (key(a), key(b));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            }) else {
                continue;
            };
            let e = &net.edges[*edge];
            let turn = cross(e.at((s - 4.0).max(0.0)).1, leaves);
            let link = way
                .tags
                .get("highway")
                .is_some_and(|h| h.ends_with("_link"));
            let lean = match (link || turn.abs() > 0.2, turn > 0.0) {
                (false, _) => 0,
                (true, true) => 1,
                (true, false) => 2,
            };
            let hand = if lean == 2 { -1.0 } else { 1.0 };
            let place = BEFORE_M
                .iter()
                .filter_map(|b| Board::at(e, s - b, hand, net, decks, terrain))
                .find(|b| {
                    out.iter()
                        .all(|o| dist(o.foot, b.foot) > APART_M || dot(o.way, b.way) < 0.0)
                });
            if let Some(mut board) = place {
                board.lines = lines;
                board.lean = lean;
                out.push(board);
            }
        }
        Self(out)
    }

    pub fn emit(&self, id: BlockId, block: &mut BlockBuilder) {
        for b in &self.0 {
            if BlockId::containing(b.foot[0] as f32, b.foot[1] as f32) == id {
                b.emit(block);
            }
        }
    }
}

impl Board {
    fn at(
        e: &Edge,
        s: f64,
        hand: f64,
        net: &Network,
        decks: &Decks,
        terrain: &Terrain,
    ) -> Option<Self> {
        if s < e.trim[0] + 6.0 || s > e.length() - e.trim[1] - 6.0 {
            return None;
        }
        let (p, way, half) = e.at(s);
        let foot = add(p, mul(right(way), hand * (half + POST_M)));
        let reach = POST_M + 0.5 + WIDE_M / 2.0;
        let over = add(foot, mul(right(way), -hand * reach));
        let ahead = [-25.0, 0.0, 4.0].iter().any(|d| {
            decks.covers(add(over, mul(way, *d)), 3.0) || decks.covers(add(foot, mul(way, *d)), 1.5)
        });
        if ahead || net.on_carriageway(foot, 0.35, false) {
            return None;
        }
        Some(Self {
            foot,
            way,
            hand,
            ground: terrain.height(foot),
            reach,
            lines: Vec::new(),
            lean: 0,
        })
    }

    fn emit(&self, block: &mut BlockBuilder) {
        let tall = self.lines.len() as f64 * LINE_M + 2.0 * RIM_M;
        // Read by who comes: its left is on the left of the traffic.
        let across = right(self.way);
        let middle = add(self.foot, mul(across, -self.hand * self.reach));
        let low = self.ground + CLEAR_M;
        let color = |detail: u8, kind: u8| {
            let mut c = paint(self.lean, Trim::Board, detail, Kind::Public);
            c[3] = kind;
            c
        };
        // A flat piece facing the traffic, `out` metres before the board.
        let mut sheet =
            |x: [f64; 2], y: [f64; 2], out: f64, uv: [P2; 2], c: [u8; 4], back: bool| {
                let turn = if back { -1.0 } else { 1.0 };
                let point = |x: f64| add(add(middle, mul(across, x)), mul(self.way, -out));
                let ends = [point(x[0]), point(x[1])];
                let corner = |k: usize, top: usize| Vertex {
                    at: [ends[k][0], y[top], ends[k][1]],
                    normal: [-self.way[0] * turn, 0.0, -self.way[1] * turn],
                    uv: [uv[k][0], uv[top][1]],
                    color: c,
                };
                for t in crate::mesh::quad([corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)])
                {
                    block.draw(Surface::Trim, t);
                }
            };
        let half = WIDE_M / 2.0;
        let whole = [[-half, 0.0], [half, tall]];
        let size = (tall * 32.0) as u8;
        sheet(
            [-half, half],
            [low, low + tall],
            0.0,
            whole,
            color(PANEL, size),
            false,
        );
        sheet(
            [-half, half],
            [low, low + tall],
            -0.06,
            whole,
            color(STEEL, 0),
            true,
        );
        // The arrow stands on the side it points to.
        let left = if self.lean == 1 { 0.0 } else { ARROW_M };
        let words = [-half + left + 0.12, half - (ARROW_M - left) - 0.12];
        for (k, line) in self.lines.iter().enumerate() {
            let top = low + tall - RIM_M - k as f64 * LINE_M;
            sheet(
                words,
                [top - LINE_M, top],
                0.012,
                [[0.0, 0.0], [1.0, 1.0]],
                color(*line, 0),
                false,
            );
        }
        let from = if self.lean == 1 {
            half - ARROW_M
        } else {
            -half
        };
        let y = low + tall / 2.0;
        sheet(
            [from + 0.06, from + ARROW_M - 0.06],
            [y - ARROW_M / 2.0 + 0.06, y + ARROW_M / 2.0 - 0.06],
            0.012,
            [[-1.0, -1.0], [1.0, 1.0]],
            color(ARROW, 0),
            false,
        );
        // The post and the two bars that hold it.
        let end = add(middle, mul(across, -self.hand * half * 0.8));
        let arm = low + tall * 0.5;
        for y in [arm - 0.45, arm + 0.35] {
            beam(
                block,
                [self.foot, end],
                [y, y + 0.12],
                0.06,
                0.12,
                self.way,
                color(STEEL, 0),
            );
        }
        let n = mul(self.way, 0.13);
        beam(
            block,
            [sub(self.foot, n), add(self.foot, n)],
            [self.ground - 0.4, low + tall],
            0.13,
            0.12,
            across,
            color(STEEL, 0),
        );
        for side in 0..4 {
            let ring = [[0.13, 0.13], [-0.13, 0.13], [-0.13, -0.13], [0.13, -0.13]];
            let q = |k: usize| {
                add(
                    self.foot,
                    add(mul(across, ring[k][0]), mul(self.way, ring[k][1])),
                )
            };
            let (a, b) = (q(side), q((side + 1) % 4));
            let wall = Wall {
                a,
                b,
                bottom: [self.ground - 0.4; 2],
                top: [self.ground + 6.0; 2],
                normal: unit(sub(lerp(a, b, 0.5), self.foot)),
                u: [0.0, 0.26],
                v0: [self.ground; 2],
                color: color(STEEL, 0),
            };
            for t in wall.triangles() {
                block.collide(Surface::Concrete, t);
            }
        }
    }
}

/// A bar between two points of the plan, seen from every side. It begins `behind`
/// metres on the far side of what it holds.
fn beam(
    block: &mut BlockBuilder,
    ends: [P2; 2],
    y: [f64; 2],
    half: f64,
    behind: f64,
    out: P2,
    color: [u8; 4],
) {
    let shift = if y[1] - y[0] < 1.0 { behind } else { 0.0 };
    let shelf = crate::dressing::Shelf {
        a: ends[0],
        b: ends[1],
        outward: out,
        out: [shift - half, shift + half],
        y,
        v0: y[0],
    };
    use crate::dressing::{BACK, BOTTOM, ENDS, FRONT, TOP};
    shelf.emit(
        block,
        Surface::Trim,
        FRONT | BACK | ENDS | TOP | BOTTOM,
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_spelling_ends_in_a_word_of_the_sheet() {
        let known = labels();
        assert!(known.len() > 60 && known.len() < usize::from(STEEL));
        for (from, to) in SPELLINGS {
            assert!(known.contains(to), "{to}");
            assert_eq!(*from, from.to_lowercase());
            assert!(number(&known, from).is_some());
        }
        assert_eq!(number(&known, " Interlagos "), Some(0));
        assert_eq!(number(&known, "Hospital São Luiz"), None);
    }
}
