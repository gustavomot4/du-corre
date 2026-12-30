//! The brown boards for who visits the city on foot: a post by the kerb with a name
//! on each blade and an arrow to where it is. The avenue has had 125 since 2014.

use dc_world::{BlockId, PropKind, Surface};

use crate::boards::{ARROW, PANEL, STEEL, labels};
use crate::buildings::Kind;
use crate::dressing::{Trim, paint};
use crate::geo::{P2, Rect, add, cross, dist, dot, lerp, mul, right, sub, unit};
use crate::ground::KERB_M;
use crate::mesh::{BlockBuilder, Vertex, Wall};
use crate::props::{ByBlock, Scene, Site, block_of, in_crossing};

/// What they show the way to: the name on the sheet and the way of the map.
const SIGHTS: [(&str, i64); 14] = [
    ("MASP", 1_370_081_491),
    ("Parque Trianon", 8_090_813),
    ("Casa das Rosas", 301_601_819),
    ("Conj. Nacional", 258_418_502),
    ("Igreja São Luís", 316_590_804),
    ("Japan House", 183_853_727),
    ("Sesc Paulista", 301_601_821),
    ("Pça. do Ciclista", 101_534_723),
    ("Pq. Mário Covas", 72_317_303),
    ("Theatro Municipal", 46_927_931),
    ("Catedral da Sé", 8_093_737),
    ("Pátio do Colégio", 205_784_140),
    ("Edifício Copan", 8_100_248),
    ("Edifício Itália", 251_211_619),
];
/// The streets that have them.
const STREETS: [&str; 8] = [
    crate::avenue::NAME,
    "Avenida São Luís",
    "Avenida Ipiranga",
    "Praça Ramos de Azevedo",
    "Rua Xavier de Toledo",
    "Rua Líbero Badaró",
    "Rua Boa Vista",
    "Praça da Sé",
];
/// Nobody walks further than this to see something, m.
const FAR_M: f64 = 1100.0;
/// Until here a place is beside whoever reads, and the arrow points across.
const BESIDE_M: f64 = 45.0;
const MOST: usize = 4;
/// Between two posts on the same sidewalk.
const APART_M: f64 = 95.0;

/// Half of a blade, how tall it is and the step from one to the next, m.
const HALF_M: f64 = 0.62;
const BLADE_M: f64 = 0.2;
const STEP_M: f64 = 0.215;
const CLEAR_M: f64 = 2.15;
const POST_M: f64 = 0.04;
/// The brown of the sheet, over the turn of the arrow.
const BROWN: u8 = 8;

struct Blade {
    word: u8,
    /// 0 straight on, 3 to the right, 4 to the left.
    turn: u8,
}

struct Guide {
    foot: P2,
    /// Away from the road.
    out: P2,
    ground: f64,
    /// What each of the two who meet there reads, and the way they walk.
    faces: [(P2, Vec<Blade>); 2],
}

#[derive(Default)]
pub struct Guides(Vec<Guide>);

fn blades(at: P2, way: P2, sights: &[(u8, P2)]) -> Vec<Blade> {
    let mut near: Vec<(f64, Blade)> = sights
        .iter()
        .filter_map(|(word, place)| {
            let to = sub(*place, at);
            let (far, along) = (dist(*place, at), dot(to, way));
            let turn = if along.abs() < BESIDE_M && far < 160.0 {
                if cross(way, to) > 0.0 { 3 } else { 4 }
            } else if along > far * 0.6 {
                0
            } else {
                return None;
            };
            (far < FAR_M).then_some((far, Blade { word: *word, turn }))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(MOST);
    near.into_iter().map(|(_, blade)| blade).collect()
}

impl Guides {
    pub fn find(scene: &Scene, props: &ByBlock) -> Self {
        let known = labels();
        let sights: Vec<(u8, P2)> = SIGHTS
            .iter()
            .filter_map(|(name, id)| {
                let word = known.iter().position(|k| k == name)?;
                let way = scene.osm.ways.iter().find(|w| w.id == *id)?;
                let around = Rect::around(scene.osm.points(way).iter());
                let word = u8::try_from(word).ok()?;
                Some((word, lerp(around.min, around.max, 0.5)))
            })
            .collect();
        if sights.is_empty() {
            return Self::default();
        }
        let site = Site::new(scene);
        let clear = |q: P2| {
            let (i, j) = block_of(q);
            let (x, z) = dc_world::BlockId { x: i, z: j }.origin();
            props.get(&(i, j)).is_none_or(|list| {
                list.iter().all(|p| {
                    let at = [x + p.position[0], z + p.position[2]].map(f64::from);
                    let room = match p.kind {
                        PropKind::Tree | PropKind::Pole | PropKind::NamePost => 3.0,
                        _ => 1.5,
                    };
                    dist(at, q) > room
                })
            })
        };
        let mut out: Vec<Guide> = Vec::new();
        for (i, e) in scene.net.edges.iter().enumerate() {
            if e.bridge || e.link || !STREETS.contains(&e.name.as_str()) {
                continue;
            }
            for side in [1.0, -1.0] {
                // By the corners, where whoever does not know the way stops.
                let ends = [e.trim[0], e.length() - e.trim[1]];
                let steps = [6.0, 8.0, 10.0, 12.0, 15.0, 18.0, 22.0, 27.0];
                for (end, sense) in ends.into_iter().zip([1.0, -1.0]) {
                    let found = steps.iter().find_map(|d| {
                        let s = end + sense * d;
                        if s < 3.0 || s > e.length() - 3.0 || in_crossing(scene.plan, i, s, 1.5) {
                            return None;
                        }
                        let (p, way, half) = e.at(s);
                        let outward = mul(right(way), side);
                        let kerb = site.kerb(p, outward, half)?;
                        let foot = add(p, mul(outward, kerb + 0.55));
                        let good = site.free(foot, 0.4, 1.6)
                            && site.walkable(add(foot, mul(outward, 1.6)), 0.3)
                            && clear(foot)
                            && clear(add(foot, mul(outward, HALF_M)));
                        good.then_some((foot, way, outward))
                    });
                    let Some((foot, way, outward)) = found else {
                        continue;
                    };
                    if out.iter().any(|g| {
                        let same = dot(g.out, outward) > 0.5;
                        dist(g.foot, foot) < if same { APART_M } else { 6.0 }
                    }) {
                        continue;
                    }
                    let back = mul(way, -1.0);
                    let faces = [way, back].map(|w| (w, blades(foot, w, &sights)));
                    if faces.iter().all(|(_, b)| b.is_empty()) {
                        continue;
                    }
                    out.push(Guide {
                        foot,
                        out: outward,
                        ground: scene.terrain.height(foot) + KERB_M,
                        faces,
                    });
                }
            }
        }
        Self(out)
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    pub fn emit(&self, id: BlockId, block: &mut BlockBuilder) {
        for g in &self.0 {
            if BlockId::containing(g.foot[0] as f32, g.foot[1] as f32) == id {
                g.emit(block);
            }
        }
    }
}

impl Guide {
    fn emit(&self, block: &mut BlockBuilder) {
        let rows = self.faces.iter().map(|(_, b)| b.len()).max().unwrap_or(0);
        let top = self.ground + CLEAR_M + rows as f64 * STEP_M;
        let middle = add(self.foot, mul(self.out, HALF_M + POST_M));
        for (way, blades) in &self.faces {
            for k in 0..rows {
                let y = top - (k + 1) as f64 * STEP_M;
                face(block, middle, *way, y, blades.get(k));
            }
        }
        // The post, a little taller than the last blade.
        let ring = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
        let along = right(self.out);
        let corner = |k: usize| {
            let [a, b] = ring[k % 4];
            let step = add(mul(self.out, a * POST_M), mul(along, b * POST_M));
            add(self.foot, step)
        };
        for k in 0..4 {
            let (a, b) = (corner(k), corner(k + 1));
            let wall = Wall {
                a,
                b,
                bottom: [self.ground - 0.3; 2],
                top: [top + 0.06; 2],
                normal: unit(sub(lerp(a, b, 0.5), self.foot)),
                u: [0.0, 2.0 * POST_M],
                v0: [self.ground; 2],
                color: paint(BROWN, Trim::Board, STEEL, Kind::Public),
            };
            for t in wall.triangles() {
                block.draw(Surface::Trim, t);
                block.collide(Surface::Concrete, t);
            }
        }
    }
}

/// One blade as whoever walks along `way` sees it. With no words it is only brown.
fn face(block: &mut BlockBuilder, middle: P2, way: P2, y: f64, blade: Option<&Blade>) {
    let across = right(way);
    let mut sheet = |x: [f64; 2], h: [f64; 2], out: f64, uv: [P2; 2], c: [u8; 4]| {
        let point = |x: f64| add(add(middle, mul(across, x)), mul(way, -out));
        let ends = [point(x[0]), point(x[1])];
        let corner = |k: usize, top: usize| Vertex {
            at: [ends[k][0], y + h[top], ends[k][1]],
            normal: [-way[0], 0.0, -way[1]],
            uv: [uv[k][0], uv[top][1]],
            color: c,
        };
        for t in crate::mesh::quad([corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)]) {
            block.draw(Surface::Trim, t);
        }
    };
    let color = |detail: u8, turn: u8, kind: u8| {
        let mut c = paint(BROWN + turn, Trim::Board, detail, Kind::Public);
        c[3] = kind;
        c
    };
    sheet(
        [-HALF_M, HALF_M],
        [0.0, BLADE_M],
        0.012,
        [[-HALF_M, 0.0], [HALF_M, BLADE_M]],
        color(PANEL, 0, (BLADE_M * 32.0).round() as u8),
    );
    let Some(blade) = blade else {
        return;
    };
    // The arrow goes on the side it points to.
    let arrow = BLADE_M * 0.42;
    let at_right = blade.turn == 3;
    let x = if at_right { 1.0 } else { -1.0 } * (HALF_M - arrow - 0.02);
    sheet(
        [x - arrow, x + arrow],
        [BLADE_M / 2.0 - arrow, BLADE_M / 2.0 + arrow],
        0.018,
        [[-1.0, -1.0], [1.0, 1.0]],
        color(ARROW, blade.turn, 0),
    );
    let room = 2.0 * arrow + 0.04;
    let left = if at_right {
        -HALF_M + 0.02
    } else {
        -HALF_M + room
    };
    let long = 2.0 * HALF_M - room - 0.02;
    let tall = long / 8.0;
    sheet(
        [left, left + long],
        [(BLADE_M - tall) / 2.0, (BLADE_M + tall) / 2.0],
        0.018,
        [[0.0, 0.0], [1.0, 1.0]],
        color(blade.word, 0, 0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sight_is_on_the_sheet_and_has_a_place() {
        let known = labels();
        for (name, id) in SIGHTS {
            assert!(known.contains(&name), "{name}");
            assert!(id > 0, "{name}");
        }
    }

    #[test]
    fn the_arrow_points_to_the_side_of_the_sight() {
        // Walking to the north, which is -z, the right hand is +x.
        let read = |place: P2| blades([0.0, 0.0], [0.0, -1.0], &[(7, place)]);
        assert_eq!(read([0.0, -400.0])[0].turn, 0);
        assert_eq!(read([60.0, -10.0])[0].turn, 3);
        assert_eq!(read([-60.0, 10.0])[0].turn, 4);
        assert!(read([0.0, 400.0]).is_empty());
        assert!(read([0.0, -3000.0]).is_empty());
    }
}
