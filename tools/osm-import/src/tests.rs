//! The whole import over a made-up neighbourhood of four blocks: an avenue
//! that crosses a street on a hillside, a bridge, shops, a tower and a park.

#![allow(clippy::unwrap_used)]

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use dc_world::{Block, BlockId, Company, PropKind, Surface};

use crate::build::{self, World};
use crate::buildings::{Kind, NIGHT_LIFE, SHOP};
use crate::dem::Raster;
use crate::dressing::Trim;
use crate::geo::{Buckets, P2, Projection, Rect, Region, dist};
use crate::mesh::face_normal;
use crate::osm::Osm;
use crate::shrink::Plan;
use crate::streets::Network;
use crate::typology::Quarters;
use crate::verify::{Probe, borders};
use crate::{ground, poly};

const REGION: Region = Region::new(-1, 0, -1, 0);
pub const AS_IS: Plan = Plan {
    places: &[],
    streets: &[],
    gone: &[],
    works: false,
    raised: &[],
    sunk: &[],
    tunnels: &[],
    paved: &[],
    room: false,
    slide: None,
    lined: false,
    greens: None,
};

/// Streets drawn by hand, in metres: a tag list and the points of each.
pub fn sketch(streets: &[(&str, &[P2])]) -> Network {
    let projection = Projection::new(build::ORIGIN.0, build::ORIGIN.1);
    let mut nodes: Vec<P2> = Vec::new();
    let (mut places, mut ways) = (String::new(), String::new());
    for (id, (tags, points)) in streets.iter().enumerate() {
        ways += &format!(r#"<way id="{}">"#, id + 1);
        for p in *points {
            let known = nodes.iter().position(|n| n == p);
            let k = known.unwrap_or_else(|| {
                nodes.push(*p);
                let (lat, lon) = projection.to_geographic(*p);
                let id = nodes.len();
                places += &format!(r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}"/>"#);
                id - 1
            });
            ways += &format!(r#"<nd ref="{}"/>"#, k + 1);
        }
        for tag in tags.split(' ') {
            let (k, v) = tag.split_once('=').unwrap();
            ways += &format!(r#"<tag k="{k}" v="{v}"/>"#);
        }
        ways += "</way>";
    }
    let osm = Osm::parse(&format!("<osm>{places}{ways}</osm>"), projection).unwrap();
    Network::build(&osm, &[], &Buckets::default())
}

pub fn hillside(p: P2) -> f64 {
    800.0 + 0.055 * p[1] + 3.0 * (p[0] / 90.0).sin()
}

fn map() -> (Osm, Raster, Projection) {
    let projection = Projection::new(build::ORIGIN.0, build::ORIGIN.1);
    let points: [(i64, P2, &str); 41] = [
        (1, [-250.0, -20.0], ""),
        (2, [0.0, -20.0], r#"<tag k="highway" v="traffic_signals"/>"#),
        (3, [250.0, -20.0], ""),
        (4, [0.0, -250.0], ""),
        (5, [0.0, 250.0], ""),
        // The bridge goes from 7 to 8, over the street from 4 to 5.
        (6, [-250.0, 120.0], ""),
        (7, [-70.0, 120.0], ""),
        (8, [70.0, 120.0], ""),
        (9, [250.0, 120.0], ""),
        (10, [9.0, -200.0], ""),
        (11, [24.0, -200.0], ""),
        (12, [24.0, -150.0], ""),
        (13, [9.0, -150.0], ""),
        (14, [60.0, 20.0], ""),
        (15, [90.0, 20.0], ""),
        (16, [90.0, 45.0], ""),
        (17, [60.0, 45.0], ""),
        // A park large enough for a forest, and its paths.
        (18, [-250.0, 130.0], ""),
        (19, [-80.0, 130.0], ""),
        (20, [-80.0, 250.0], ""),
        (21, [-250.0, 250.0], ""),
        (40, [-160.0, 130.0], ""),
        (41, [-160.0, 200.0], ""),
        (42, [-90.0, 215.0], ""),
        (43, [-230.0, 180.0], ""),
        // Sticks out over the avenue: has to be cut.
        (22, [-120.0, -60.0], ""),
        (23, [-100.0, -60.0], ""),
        (24, [-100.0, -18.0], ""),
        (25, [-120.0, -18.0], ""),
        (26, [-250.0, -100.0], ""),
        // A museum on columns: the whole at once and one of its columns.
        (30, [120.0, 20.0], ""),
        (31, [180.0, 20.0], ""),
        (32, [180.0, 45.0], ""),
        (33, [120.0, 45.0], ""),
        (34, [117.0, 20.0], ""),
        (35, [120.0, 23.0], ""),
        (36, [117.0, 23.0], ""),
        // Two stops, on the wide sidewalk and on a narrow one, and the metro.
        (44, [100.0, -29.0], r#"<tag k="highway" v="bus_stop"/>"#),
        (45, [6.0, 60.0], r#"<tag k="highway" v="bus_stop"/>"#),
        (
            46,
            [180.0, -20.0],
            r#"<tag k="railway" v="station"/><tag k="name" v="Toda Vida"/>"#,
        ),
        (
            47,
            [190.0, -32.0],
            r#"<tag k="railway" v="subway_entrance"/>"#,
        ),
    ];
    let mut xml = String::from("<osm>");
    for (id, p, tags) in points {
        let (lat, lon) = projection.to_geographic(p);
        xml += &format!(r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}">{tags}</node>"#);
    }
    let mut way = |id: i64, nodes: &[i64], tags: &[(&str, &str)]| {
        xml += &format!(r#"<way id="{id}">"#);
        nodes
            .iter()
            .for_each(|n| xml += &format!(r#"<nd ref="{n}"/>"#));
        tags.iter()
            .for_each(|(k, v)| xml += &format!(r#"<tag k="{k}" v="{v}"/>"#));
        xml += "</way>";
    };
    let haddock = [
        ("name", "Rua Haddock Lobo"),
        ("highway", "residential"),
        ("oneway", "-1"),
    ];
    way(
        100,
        &[1, 2, 3],
        &[
            ("name", "Avenida Paulista"),
            ("highway", "primary"),
            ("oneway", "yes"),
            ("lanes", "3"),
        ],
    );
    way(
        101,
        &[4, 2, 5],
        &[
            ("name", "Rua Augusta"),
            ("highway", "tertiary"),
            ("lanes", "2"),
        ],
    );
    way(102, &[6, 7], &haddock);
    way(
        103,
        &[7, 8],
        &[
            haddock[0],
            haddock[1],
            haddock[2],
            ("bridge", "yes"),
            ("layer", "1"),
        ],
    );
    way(104, &[8, 9], &haddock);
    way(
        110,
        &[10, 11, 12, 13, 10],
        &[("building", "retail"), ("building:levels", "2")],
    );
    way(
        111,
        &[14, 15, 16, 17, 14],
        &[("building", "office"), ("height", "60")],
    );
    way(112, &[18, 19, 20, 21, 18], &[("leisure", "park")]);
    way(
        117,
        &[40, 41, 42],
        &[("highway", "footway"), ("width", "3")],
    );
    way(118, &[41, 43], &[("highway", "footway")]);
    way(
        113,
        &[22, 23, 24, 25, 22],
        &[("building", "commercial"), ("height", "9")],
    );
    let raised = [("height", "22"), ("min_height", "8.4")];
    way(
        114,
        &[30, 31, 32, 33, 30],
        &[
            ("building", "yes"),
            ("tourism", "museum"),
            ("museum", "art"),
            raised[0],
            raised[1],
        ],
    );
    way(
        115,
        &[30, 31, 32, 33, 30],
        &[("building:part", "yes"), raised[0], raised[1]],
    );
    way(
        116,
        &[34, 30, 35, 36, 34],
        &[
            ("building:part", "column"),
            ("building:colour", "red"),
            ("height", "25"),
        ],
    );
    xml += "</osm>";
    let osm = Osm::parse(&xml, projection).unwrap();
    let (origin, n) = ([-600.0, -600.0], 41);
    let values = (0..n * n)
        .map(|k| {
            hillside([
                origin[0] + 30.0 * (k % n) as f64,
                origin[1] + 30.0 * (k / n) as f64,
            ])
        })
        .collect();
    (
        osm,
        Raster {
            origin,
            step: [30.0, 30.0],
            nx: n,
            nz: n,
            values,
        },
        projection,
    )
}

fn make() -> World {
    let (osm, raster, projection) = map();
    build::assemble_for_tests(
        osm,
        &raster,
        projection,
        REGION,
        &AS_IS,
        &Quarters::default(),
    )
    .unwrap()
}

static WORLD: LazyLock<World> = LazyLock::new(make);

fn probe() -> Probe {
    Probe::new(&WORLD.full)
}

fn inside_map() -> impl Iterator<Item = P2> {
    (0..4000).map(|k| {
        [
            -255.0 + 510.0 * crate::geo::draw(k, 1),
            -255.0 + 510.0 * crate::geo::draw(k, 2),
        ]
    })
}

#[test]
fn the_same_input_gives_the_same_bytes() {
    let (a, b) = (
        build::files(&WORLD).unwrap(),
        build::files(&make()).unwrap(),
    );
    // The index, the streets, the walks, who stays, the names, the lamps and
    // stops, the places of the big map, two files a block and one for each of
    // those around the map.
    assert_eq!(a.len(), 7 + 2 * 4 + 12);
    assert!(a == b);
}

#[test]
fn the_ground_is_divided_without_gaps_or_overlaps() {
    let (osm, _, _) = map();
    let net = Network::build(&osm, &[], &Buckets::default());
    let area = REGION.rect();
    let part = ground::partition(
        &net,
        &osm,
        &Default::default(),
        &area,
        &Vec::new(),
        &Vec::new(),
        None,
        None,
    );
    let layers = part.layers();
    let sum: f64 = layers.iter().map(|(_, s)| poly::area(s)).sum();
    let all: poly::Shapes = layers.iter().flat_map(|(_, s)| s.iter().cloned()).collect();
    assert!((sum - 512.0 * 512.0).abs() < 0.5, "{sum}");
    assert!((poly::area(&poly::union(&all)) - 512.0 * 512.0).abs() < 0.5);
}

#[test]
fn there_is_ground_everywhere_and_blocks_meet() {
    let probe = probe();
    assert!(inside_map().all(|p| !probe.floors(p).is_empty()));
    let probes: HashMap<BlockId, Probe> = WORLD
        .full
        .iter()
        .map(|b| (b.id, Probe::new(std::slice::from_ref(b))))
        .collect();
    let (tested, bad, step) = borders(&WORLD.full, &probes);
    assert_eq!((tested, bad), (4 * 1024, 0));
    assert!(step < 0.01, "{step}");
}

#[test]
fn heights_are_continuous_across_surfaces() {
    // The only step between surfaces is the kerb.
    let probe = probe();
    for p in inside_map().filter(|p| p[1].abs() < 90.0) {
        let q = [p[0] + 0.02, p[1] + 0.02];
        let (a, b) = (probe.floors(p)[0], probe.floors(q)[0]);
        let raised =
            |s: Surface| f64::from(u8::from(!matches!(s, Surface::Asphalt | Surface::Cobble)));
        let kerb = ground::KERB_M * (raised(a.1) - raised(b.1));
        assert!((a.0 - b.0 - kerb).abs() < 0.03, "{p:?}: {a:?} {b:?}");
    }
}

#[test]
fn every_triangle_faces_where_its_normal_points() {
    for block in WORLD.full.iter().chain(&WORLD.far) {
        for m in &block.meshes {
            for t in m.indices.as_chunks::<3>().0 {
                let at = t.map(|i| m.positions[i as usize].map(f64::from));
                let n = face_normal(at);
                let size = n.iter().map(|v| v * v).sum::<f64>().sqrt();
                let along: f64 = (0..3)
                    .map(|k| n[k] * f64::from(m.normals[t[0] as usize][k]))
                    .sum();
                assert!(along > 0.0 || size < 1e-3, "{:?} {at:?}", m.surface);
                if matches!(
                    m.surface,
                    Surface::Asphalt | Surface::Sidewalk | Surface::Marking
                ) && size > 1e-3
                {
                    assert!(n[1] > 0.0);
                }
            }
        }
    }
}

#[test]
fn one_way_streets_run_with_the_traffic() {
    let of = |name: &'static str| WORLD.streets.streets.iter().filter(move |s| s.name == name);
    assert!(
        of("Avenida Paulista")
            .all(|s| s.one_way && s.points[0][0] < s.points[s.points.len() - 1][0])
    );
    // Tagged oneway=-1: drawn eastwards, driven westwards.
    assert!(
        of("Rua Haddock Lobo")
            .all(|s| s.one_way && s.points[0][0] > s.points[s.points.len() - 1][0])
    );
    assert!(of("Rua Augusta").all(|s| !s.one_way));
    // The two halves of the avenue share the node where the street crosses.
    let (mut starts, mut ends) = (Vec::new(), Vec::new());
    for s in of("Avenida Paulista") {
        starts.push(s.start_node);
        ends.push(s.end_node);
    }
    assert_eq!(starts.iter().filter(|n| ends.contains(n)).count(), 1);
}

#[test]
fn a_bridge_is_a_deck_over_its_own_ground() {
    let probe = probe();
    let floors = probe.floors([0.7, 120.3]);
    assert_eq!(floors.len(), 2, "{floors:?}");
    assert!(
        (4.5..7.5).contains(&(floors[1].0 - floors[0].0)),
        "{floors:?}"
    );
    assert!(floors.iter().all(|f| f.1 == Surface::Asphalt));
    // The graph follows the deck, and driving over it meets no step, wall or kerb.
    let bridge: Vec<_> = WORLD
        .streets
        .streets
        .iter()
        .filter(|s| s.name == "Rua Haddock Lobo")
        .collect();
    let top = bridge
        .iter()
        .flat_map(|s| &s.points)
        .min_by(|a, b| a[0].abs().total_cmp(&b[0].abs()))
        .unwrap();
    assert!((f64::from(top[1]) - floors[1].0).abs() < 0.3);
    let mut last: Option<f64> = None;
    for k in -2400..2400 {
        let p = [f64::from(k) * 0.1 + 0.03, 120.0];
        let near = last.unwrap_or(hillside(p) - 800.0);
        let h = probe
            .floors(p)
            .into_iter()
            .map(|f| f.0)
            .min_by(|a, b| (a - near).abs().total_cmp(&(b - near).abs()));
        let h = h.unwrap();
        assert!(last.is_none_or(|l| (h - l).abs() < 0.03), "step at {p:?}");
        let behind = [p[0] - 0.1, p[1]];
        assert!(!probe.wall_between(behind, p, h));
        let from = (behind, last.unwrap_or(h));
        assert!(!probe.kerb_between(from, (p, h)), "kerb at {p:?}");
        last = Some(h);
    }
}

/// Corners in the world, their UVs and the colour of the triangle.
pub type Painted = ([[f64; 3]; 3], [[f32; 2]; 3], [u8; 4]);

pub fn facades(blocks: &[Block]) -> Vec<Painted> {
    painted(blocks, Surface::Facade)
}

pub fn painted(blocks: &[Block], surface: Surface) -> Vec<Painted> {
    let mut out = Vec::new();
    for b in blocks {
        let (ox, oz) = b.id.origin();
        for m in b.meshes.iter().filter(|m| m.surface == surface) {
            for t in m.indices.as_chunks::<3>().0 {
                let at = t.map(|i| {
                    let p = m.positions[i as usize];
                    [f64::from(p[0] + ox), f64::from(p[1]), f64::from(p[2] + oz)]
                });
                out.push((at, t.map(|i| m.uvs[i as usize]), m.colors[t[0] as usize]));
            }
        }
    }
    out
}

#[test]
fn each_shop_front_starts_at_its_own_pavement() {
    let probe = probe();
    let mut fronts: HashMap<(u8, i32), (Rect, f64, u8)> = HashMap::new();
    let shop = |c: [u8; 4]| c[1] & SHOP != 0;
    for (at, uv, color) in facades(&WORLD.full).into_iter().filter(|f| shop(f.2)) {
        let k = (uv.iter().map(|u| u[0]).fold(f32::MAX, f32::min) / 200.0).floor() as i32;
        let sill = at[0][1] - f64::from(uv[0][1]);
        let f = fronts
            .entry((color[0], k))
            .or_insert((Rect::EMPTY, sill, color[3]));
        assert!((f.1 - sill).abs() < 1e-3);
        at.iter().for_each(|p| f.0.grow_to([p[0], p[2]]));
        assert!(
            uv.iter()
                .all(|u| u[1] < 4.001 && u[0] - 200.0 * (k as f32) < 11.3)
        );
    }
    assert!(fronts.len() > 6, "{}", fronts.len());
    for (bounds, sill, width) in fronts.values() {
        let (a, b) = (bounds.min, bounds.max);
        assert!((dist(a, b) - f64::from(*width) / 16.0).abs() < 0.05);
        let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let floor = probe.floors(middle)[0].0;
        assert!((floor - sill).abs() < 0.05, "{floor} {sill}");
    }
}

#[test]
fn bars_face_the_street_of_the_night_and_their_neon_hangs_over_the_door() {
    let bar = |c: [u8; 4]| c[1] & SHOP != 0 && c[1] & NIGHT_LIFE != 0;
    let bars: Vec<P2> = facades(&WORLD.full)
        .into_iter()
        .filter(|f| bar(f.2))
        .map(|(at, _, _)| [at[0][0], at[0][2]])
        .collect();
    assert!(!bars.is_empty());
    // Rua Augusta runs along x = 0 in this neighbourhood.
    assert!(bars.iter().all(|p| p[0].abs() < 14.0), "{bars:?}");
    let probe = probe();
    let mut lights = 0;
    for b in &WORLD.full {
        let (ox, oz) = b.id.origin();
        for p in b.props.iter().filter(|p| p.kind == PropKind::Neon) {
            let at = [f64::from(p.position[0] + ox), f64::from(p.position[2] + oz)];
            let above = f64::from(p.position[1]) - probe.floors(at)[0].0;
            assert!((1.9..3.6).contains(&above), "{above}");
            assert!((0.0..6.0).contains(&p.scale) && p.scale.fract() == 0.0);
            assert!(bars.iter().any(|q| dist(*q, at) < 8.0));
            lights += 1;
        }
    }
    assert!(lights > 0);
}

const STAND_PARTS: [Trim; 4] = [Trim::Kiosk, Trim::Rack, Trim::Fridge, Trim::Shutter];

#[test]
fn every_newsstand_can_close_its_front_and_has_a_colour_of_its_own() {
    let stands: usize = WORLD.notes.stands.values().sum();
    assert!(stands > 0);
    let trims = painted(&WORLD.full, Surface::Trim);
    // Two triangles for the front, two for the end and two for the racks behind.
    let shutters: Vec<&Painted> = trims
        .iter()
        .filter(|f| f.2[1] == Trim::Shutter as u8)
        .collect();
    assert_eq!(shutters.len(), stands * 6);
    let front = |f: &&&Painted| {
        let high = f.0.iter().map(|p| p[1]).fold(f64::MIN, f64::max);
        let low = f.0.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
        (high - low - 2.15).abs() < 0.01
    };
    assert_eq!(shutters.iter().filter(front).count(), stands * 4);
    for f in &shutters {
        // Measured down from the roll: the foot of the sheet has the largest v.
        let foot = (0..3)
            .min_by(|a, b| f.0[*a][1].total_cmp(&f.0[*b][1]))
            .unwrap();
        assert!(f.1[foot][1] > 1.7, "{:?}", f.1);
    }
    let seeds: HashSet<u8> = shutters.iter().map(|f| f.2[0]).collect();
    assert!(stands == 1 || seeds.len() > 1, "{seeds:?}");
}

#[test]
fn a_newsstand_has_someone_to_sell_behind_the_counter() {
    // The sheet of each, by its seed.
    let mut stands: HashMap<u8, Vec<P2>> = HashMap::new();
    for (at, _, color) in painted(&WORLD.full, Surface::Trim) {
        if color[1] == Trim::Kiosk as u8 {
            let corners = at.map(|p| [p[0], p[2]]);
            stands.entry(color[0]).or_default().extend(corners);
        }
    }
    let sellers: Vec<P2> = WORLD
        .life
        .gatherings
        .iter()
        .filter(|g| g.company == Company::Seller)
        .map(|g| [g.spots[0].at[0], g.spots[0].at[2]].map(f64::from))
        .collect();
    for corners in stands.values() {
        let around = Rect::around(corners.iter());
        let within = |p: &P2| (0..2).all(|k| p[k] > around.min[k] && p[k] < around.max[k]);
        assert!(sellers.iter().any(within), "{around:?} {sellers:?}");
    }
}

#[test]
fn a_stop_has_a_shelter_only_where_people_can_go_round_it() {
    let stops: Vec<(PropKind, P2)> = WORLD
        .full
        .iter()
        .flat_map(|b| {
            let (x, z) = b.id.origin();
            b.props.iter().map(move |p| {
                let at = [p.position[0] + x, p.position[2] + z].map(f64::from);
                (p.kind, at)
            })
        })
        .filter(|p| matches!(p.0, PropKind::BusStop | PropKind::BusTotem))
        .collect();
    let near = |p: P2| stops.iter().find(|s| dist(s.1, p) < 6.0).map(|s| s.0);
    assert_eq!(near([100.0, -29.0]), Some(PropKind::BusStop));
    assert_eq!(near([6.0, 60.0]), Some(PropKind::BusTotem));
}

#[test]
fn the_metro_has_stairs_where_the_map_has_an_entrance() {
    let [entrance] = WORLD.notes.metro.as_slice() else {
        panic!("{:?}", WORLD.notes.metro);
    };
    assert_eq!(entrance.station, "Toda Vida");
    assert!(entrance.stairs, "{entrance:?}");
    assert!(dist(entrance.at, [190.0, -32.0]) < 60.0, "{entrance:?}");
}

#[test]
fn a_newsstand_leaves_room_to_walk_past_it() {
    let probe = probe();
    let corners: Vec<P2> = painted(&WORLD.full, Surface::Trim)
        .into_iter()
        .filter(|f| STAND_PARTS.iter().any(|part| f.2[1] == *part as u8))
        .flat_map(|(at, _, _)| at.map(|p| [p[0], p[2]]))
        .collect();
    assert!(!corners.is_empty());
    for p in corners {
        // The avenue runs along z = -20: free pavement in front and behind.
        let away = (p[1] + 20.0).signum();
        for z in [-0.6, 0.6] {
            let q = [p[0], p[1] + z * away];
            assert_ne!(probe.floors(q)[0].1, Surface::Asphalt, "{q:?}");
        }
    }
}

#[test]
fn walls_stay_whole_above_the_shops() {
    // Whatever the split, drawn walls cover exactly the solid ones.
    let area = |t: &[[f64; 3]; 3]| face_normal(*t).iter().map(|v| v * v).sum::<f64>().sqrt() / 2.0;
    let drawn: f64 = facades(&WORLD.full).iter().map(|f| area(&f.0)).sum();
    let solid: f64 = WORLD
        .full
        .iter()
        .flat_map(|b| b.colliders.iter().filter(|c| c.surface == Surface::Facade))
        .flat_map(|c| {
            c.indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|t| t.map(|i| c.positions[i as usize].map(f64::from)))
        })
        .map(|t| area(&t))
        .sum();
    assert!((drawn / solid - 1.0).abs() < 1e-4, "{drawn} {solid}");
}

#[test]
fn no_building_stands_on_a_carriageway() {
    let probe = probe();
    // Building 113 was drawn over the avenue.
    assert_eq!(WORLD.notes.tally.cut, 1);
    for k in -250..249 {
        let (p, q) = ([f64::from(k), -20.0], [f64::from(k) + 1.0, -20.0]);
        assert!(!probe.wall_between(p, q, probe.floors(p)[0].0));
    }
}

#[test]
fn the_raised_museum_has_glass_paint_and_lights_below() {
    let drawn = |surface: Surface| {
        WORLD.full.iter().flat_map(move |b| {
            b.meshes
                .iter()
                .filter(move |m| m.surface == surface)
                .flat_map(|m| m.colors.iter().copied())
        })
    };
    let of = |kind: Kind| drawn(Surface::Facade).find(|c| c[1] & 15 == kind as u8);
    // Where the glass begins and how tall it is, in eighths of a metre.
    assert_eq!(of(Kind::Gallery).map(|c| [c[2], c[3]]), Some([67, 109]));
    let red = of(Kind::Painted).unwrap()[0];
    assert!(red >> 5 > 4 && red >> 2 & 7 < 2 && red & 3 < 2, "{red:b}");
    let lights = WORLD.full.iter().flat_map(|b| &b.props);
    let lights = lights.filter(|p| p.kind == PropKind::Downlight).count();
    assert_eq!(lights, 5 * 2);
}

#[test]
fn walks_stay_on_the_pavement_and_crossings_join_two_sides() {
    let probe = probe();
    let walks = &WORLD.walks;
    assert!(walks.walks.len() > 4, "{}", walks.walks.len());
    for p in walks.walks.iter().flat_map(|w| &w.points) {
        let at = [f64::from(p[0]), f64::from(p[2])];
        let floor = probe
            .floors(at)
            .into_iter()
            .find(|f| (f.0 - f64::from(p[1])).abs() < 0.03);
        assert!(floor.is_some_and(|f| f.1 == Surface::Sidewalk), "{p:?}");
    }
    assert_eq!(walks.crossings.len(), WORLD.notes.zebras);
    assert!(walks.crossings.iter().any(|c| c.cars.is_some()));
}

#[test]
fn props_stand_clear_and_the_lights_are_seen_from_afar() {
    let probe = probe();
    let mut kinds: HashMap<PropKind, usize> = HashMap::new();
    for (full, far) in WORLD.full.iter().zip(&WORLD.far) {
        assert!(far.colliders.is_empty());
        assert!(
            far.props
                .iter()
                .eq(full.props.iter().filter(|p| p.kind.is_light()))
        );
        let (ox, oz) = full.id.origin();
        for p in &full.props {
            *kinds.entry(p.kind).or_default() += 1;
            let at = [f64::from(p.position[0] + ox), f64::from(p.position[2] + oz)];
            let near = |f: &(f64, Surface)| (f.0 - f64::from(p.position[1])).abs() < 0.03;
            if matches!(p.kind, PropKind::Downlight | PropKind::Neon) {
                assert!(!probe.floors(at).iter().any(near), "{p:?}");
                continue;
            }
            let floor = probe.floors(at).into_iter().find(near);
            assert!(floor.is_some_and(|f| f.1 != Surface::Asphalt), "{p:?}");
        }
    }
    assert!(
        kinds[&PropKind::StreetLight] > 20 && kinds[&PropKind::Tree] > 40,
        "{kinds:?}"
    );
    assert!(
        PropKind::ALL
            .iter()
            .any(|k| k.loose().is_some() && kinds.contains_key(k))
    );
    // Three arms stop at the signal; the wide one-way arm has a light on each side.
    // On the avenue the lights hang on its columns.
    assert_eq!(kinds[&PropKind::TrafficLight], 2);
    assert_eq!(kinds[&PropKind::Column], 2);
}

#[test]
fn a_large_park_is_a_forest_with_open_gates_and_paths_people_take() {
    let probe = probe();
    let count = |kind: PropKind| {
        let props = WORLD.full.iter().flat_map(|b| &b.props);
        props.filter(|p| p.kind == kind).count()
    };
    assert!(count(PropKind::Grove) > 250, "{}", count(PropKind::Grove));
    assert!(count(PropKind::Bush) > count(PropKind::Grove));
    assert!(count(PropKind::Bench) > 5 && count(PropKind::GardenLamp) > 5);
    // Paved all the way, between leaves.
    let floor = |p: P2| probe.floors(p).last().copied().unwrap();
    for z in [128.0, 140.0, 170.0, 199.0] {
        assert_eq!(floor([-160.0, z]).1, Surface::Sidewalk, "{z}");
    }
    assert_eq!(floor([-164.0, 165.0]).1, Surface::Grass);
    // The railing stops whoever does not come through the gate.
    let wall = |x: f64| {
        let mut steps = (0..40).map(|k| 120.0 + f64::from(k) * 0.4);
        steps.any(|z| probe.wall_between([x, z], [x, z + 0.4], floor([x, z]).0))
    };
    assert_eq!([-160.0, -150.0, -175.0].map(wall), [false, true, true]);
    let strolls = |x: f64, z: f64| {
        let near = |p: &[f32; 3]| dist([f64::from(p[0]), f64::from(p[2])], [x, z]) < 4.0;
        WORLD.walks.walks.iter().any(|w| w.points.iter().any(near))
    };
    assert!(strolls(-160.0, 165.0) && strolls(-195.0, 190.0) && !strolls(-120.0, 160.0));
}

#[test]
fn nobody_leaves_the_map() {
    let probe = probe();
    let terrain_at = |p: P2| probe.floors(p).first().map(|f| f.0);
    for k in 0..4 * 512 {
        // A step of a metre at a time, from well inside to the outline.
        let along = f64::from(k % 512) - 255.5;
        let at = |out: f64| match k / 512 {
            0 => [along, out],
            1 => [along, -out],
            2 => [out, along],
            _ => [-out, along],
        };
        let steps: Vec<P2> = (0..12).map(|s| at(244.5 + f64::from(s))).collect();
        let crossed = (1..steps.len()).any(|s| {
            terrain_at(steps[s]).is_some_and(|y| probe.wall_between(steps[s - 1], steps[s], y))
        });
        assert!(crossed, "open at {:?}", steps[11]);
    }
    assert_eq!(WORLD.beyond.len(), 12);
    assert_eq!(WORLD.manifest.beyond.len(), 12);
    assert!(
        WORLD
            .beyond
            .iter()
            .all(|b| b.colliders.is_empty() && !b.meshes.is_empty())
    );
}
