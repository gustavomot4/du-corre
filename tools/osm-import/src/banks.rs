//! The banks of earth a street climbs to reach its bridge. The survey of the
//! ground was cleaned of everything that stands on it, and of these with the rest.

use crate::geo::{P2, dist, lerp, project};
use crate::osm::Osm;
use crate::streets::usual_width;
use crate::terrain::Terrain;

/// From the kerb to where the slope begins, and metres across for each one down.
const CREST_M: f64 = 2.4;
const SLOPE: f64 = 1.3;

/// A way with `embankment=yes`, and in `embankment:height` how high it goes above
/// the ground at its first and at its last point.
struct Bank {
    line: Vec<P2>,
    along: Vec<f64>,
    heights: [f64; 2],
    half: f64,
}

fn banks(osm: &Osm) -> Vec<Bank> {
    let ways = osm.ways.iter().filter(|w| w.tags.yes("embankment"));
    ways.filter_map(|w| {
        let (a, b) = w.tags.get("embankment:height")?.split_once(';')?;
        let line = osm.points(w);
        let mut along = vec![0.0];
        for w in line.windows(2) {
            along.push(along[along.len() - 1] + dist(w[0], w[1]));
        }
        (line.len() > 1).then_some(Bank {
            heights: [a.parse().ok()?, b.parse().ok()?],
            half: usual_width(&w.tags)? / 2.0 + CREST_M,
            line,
            along,
        })
    })
    .collect()
}

/// Puts them on the ground.
pub fn raise(osm: &Osm, terrain: &mut Terrain) {
    let mut up = vec![0.0f64; terrain.heights.len()];
    for bank in banks(osm) {
        let long = bank.along[bank.along.len() - 1].max(1e-9);
        let most = bank.heights[0].max(bank.heights[1]);
        for (k, w) in bank.line.windows(2).enumerate() {
            let near = crate::geo::Rect::around(w).grown(bank.half + most * SLOPE);
            for (i, j) in terrain.nodes_in(&near) {
                let p = terrain.node(i, j);
                let (t, away) = project(p, w[0], w[1]);
                let t = t.clamp(0.0, 1.0);
                let away = away.max(dist(p, lerp(w[0], w[1], t)));
                let s = bank.along[k] + (bank.along[k + 1] - bank.along[k]) * t;
                let crest = bank.heights[0] + (bank.heights[1] - bank.heights[0]) * s / long;
                let here = crest - (away - bank.half).max(0.0) / SLOPE;
                let q = j * terrain.nx + i;
                up[q] = up[q].max(here);
            }
        }
    }
    for (height, up) in terrain.heights.iter_mut().zip(up) {
        *height += up;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{Projection, Rect};

    #[test]
    fn a_bank_is_as_high_as_it_says_and_ends_beside_the_street() {
        let xml = r#"<osm><node id="1" lat="0" lon="0"/><node id="2" lat="0" lon="0.001"/>
            <way id="9"><nd ref="1"/><nd ref="2"/><tag k="highway" v="primary"/>
            <tag k="lanes" v="2"/><tag k="embankment" v="yes"/>
            <tag k="embankment:height" v="5;0"/></way></osm>"#;
        let osm = Osm::parse(xml, Projection::new(0.0, 0.0)).unwrap_or_default();
        let around = Rect {
            min: [-40.0, -40.0],
            max: [160.0, 40.0],
        };
        let mut terrain = Terrain::sample(&around, |_| 1.0);
        raise(&osm, &mut terrain);
        assert!((terrain.height([0.0, 0.0]) - 6.0).abs() < 0.1);
        assert!((terrain.height([56.0, 0.0]) - 3.5).abs() < 0.2);
        assert!((terrain.height([0.0, 28.0]) - 1.0).abs() < 1e-9);
    }
}
