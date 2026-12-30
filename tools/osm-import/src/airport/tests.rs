//! A small airport, made up: one runway in two pieces, a taxiway beside it, one gate
//! with a bridge.
#![allow(clippy::unwrap_used)]

use super::routes;
use super::survey::Survey;
use super::*;
use crate::build::ORIGIN;
use crate::geo::{Projection, dist, sub, unit};

/// Nodes in metres, by number, and ways.
fn osm(nodes: &[(i64, f64, f64)], rest: &str) -> Osm {
    let projection = Projection::new(ORIGIN.0, ORIGIN.1);
    let mut xml = String::from("<osm>");
    for (id, x, z) in nodes {
        let (lat, lon) = projection.to_geographic([*x, *z]);
        xml.push_str(&format!(
            "<node id=\"{id}\" lat=\"{lat:.9}\" lon=\"{lon:.9}\"/>"
        ));
    }
    xml.push_str(rest);
    xml.push_str("</osm>");
    Osm::parse(&xml, projection).unwrap()
}

fn way(id: i64, nodes: &[i64], tags: &[(&str, &str)]) -> String {
    let refs: String = nodes.iter().map(|n| format!("<nd ref=\"{n}\"/>")).collect();
    let tags: String = tags
        .iter()
        .map(|(k, v)| format!("<tag k=\"{k}\" v=\"{v}\"/>"))
        .collect();
    format!("<way id=\"{id}\">{refs}{tags}</way>")
}

fn small() -> Osm {
    let nodes = [
        // The wall.
        (1, 10.0, 10.0),
        (2, 700.0, 10.0),
        (3, 700.0, 2030.0),
        (4, 10.0, 2030.0),
        // The runway, drawn from south to north, and what is before its threshold.
        (10, 500.0, 1960.0),
        (11, 500.0, 200.0),
        (12, 500.0, 100.0),
        // Where the taxiway meets it, and the corners of the taxiway.
        (13, 500.0, 1300.0),
        (14, 500.0, 150.0),
        (15, 300.0, 1300.0),
        (16, 300.0, 700.0),
        (17, 300.0, 150.0),
        // The terminal and its bridge.
        (20, 100.0, 500.0),
        (21, 200.0, 500.0),
        (22, 200.0, 900.0),
        (23, 100.0, 900.0),
        (30, 200.0, 720.0),
        (31, 222.0, 720.0),
        (32, 222.0, 718.0),
        (33, 203.0, 718.0),
        (34, 203.0, 717.0),
        (35, 214.0, 717.0),
        (36, 214.0, 700.0),
    ];
    let runway = [("aeroway", "runway"), ("ref", "17R/35L")];
    let rest = [
        way(
            100,
            &[1, 2, 3, 4, 1],
            &[("aeroway", "aerodrome"), ("icao", "XXXX")],
        ),
        way(101, &[10, 13, 11], &runway),
        way(
            102,
            &[11, 14, 12],
            &[("aeroway", "runway"), ("runway", "displaced_threshold")],
        ),
        way(
            103,
            &[13, 15, 16, 17, 14],
            &[("aeroway", "taxiway"), ("ref", "A")],
        ),
        way(
            104,
            &[20, 21, 22, 23, 20],
            &[("aeroway", "terminal"), ("building", "yes")],
        ),
        way(
            105,
            &[36, 35, 34, 33, 32, 31, 30],
            &[("aeroway", "jet_bridge")],
        ),
    ];
    osm(&nodes, &rest.concat())
}

fn region() -> Region {
    let rows: Vec<[i32; 3]> = (0..8).map(|z| [z, 0, 2]).collect();
    Region::of_rows(&rows).unwrap()
}

#[test]
fn a_runway_goes_from_north_to_south_with_what_is_before_its_threshold() {
    let survey = Survey::read(region(), &small()).unwrap();
    assert_eq!(survey.runways.len(), 1);
    let r = &survey.runways[0];
    assert!((r.long - 1860.0).abs() < 1.0, "{}", r.long);
    assert!((r.displaced[0] - 100.0).abs() < 1.0 && r.displaced[1] == 0.0);
    assert!(r.ahead[1] > 0.99 && dist(r.from, [500.0, 100.0]) < 1.0);
    assert_eq!(r.names, ["17R".to_owned(), "35L".to_owned()]);
}

#[test]
fn a_bridge_starts_at_the_terminal_and_the_plane_looks_at_it() {
    let survey = Survey::read(region(), &small()).unwrap();
    let bridge = &survey.bridges[0];
    assert!(dist(bridge[0], [200.0, 720.0]) < 1.0);
    let stands = routes::stands(&survey);
    assert_eq!(stands.len(), 1);
    let stand = &stands[0];
    // To the west, its door at the bridge and its nose off the wall.
    assert!(stand.way[0] < -0.99, "{:?}", stand.way);
    assert!(
        stand.nose[0] > 203.0 && stand.nose[0] < 214.0,
        "{:?}",
        stand.nose
    );
    // Its line leaves the taxiway straight behind it.
    assert!((stand.line[0][0] - 300.0).abs() < 1.5);
}

#[test]
fn a_plane_goes_in_and_out_without_turning_on_the_spot() {
    let survey = Survey::read(region(), &small()).unwrap();
    let mut stands = routes::stands(&survey);
    stands[0].name = "2".to_owned();
    let trips = routes::trips(&survey, &stands);
    assert_eq!(trips.len(), 1);
    let trip = &trips[0];
    // From the runway to the gate, back to the taxiway and to the runway again.
    assert!((trip.arrive[0][0] - 500.0).abs() < 1.0);
    let ends = |line: &[P2]| (line[0], line[line.len() - 1]);
    let (_, gate) = ends(&trip.arrive);
    let (from, pushed) = ends(&trip.push);
    let (out, line_up) = ends(&trip.leave);
    assert!(dist(gate, from) < 0.1 && dist(pushed, out) < 0.1);
    assert!((line_up[0] - 500.0).abs() < 1.0 && line_up[1] < 300.0);
    for line in [&trip.arrive, &trip.push, &trip.leave] {
        for w in line.windows(3) {
            let (a, b) = (unit(sub(w[1], w[0])), unit(sub(w[2], w[1])));
            assert!(crate::geo::dot(a, b) > 0.7, "{w:?}");
        }
    }
}

#[test]
fn the_ground_is_whole_and_the_paint_lies_on_it() {
    let survey = Survey::read(region(), &small()).unwrap();
    let ground = Ground::new(&survey, &[]);
    let (road, grass) = ground.seen_from_afar();
    let whole = crate::poly::area(&ground.shape());
    assert!((whole - 690.0 * 2020.0).abs() < 60.0);
    let (road, grass) = (crate::poly::area(&road), crate::poly::area(&grass));
    // The runway and its edges are 53 m wide.
    assert!(road > 1860.0 * 53.0 && road < whole * 0.2, "{road}");
    assert!(grass > whole * 0.7 && road + grass < whole, "{grass}");
}
