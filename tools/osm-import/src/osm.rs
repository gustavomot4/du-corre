//! Reads Overpass or `.osm` XML into plain structures in the world frame.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::error::{ImportError, Result};
use crate::geo::{P2, Projection, area2};

#[derive(Debug, Clone, Default)]
pub struct Tags(BTreeMap<String, String>);

impl Tags {
    pub fn of(pairs: &[(&str, String)]) -> Self {
        let own = |(k, v): &(&str, String)| ((*k).to_owned(), v.clone());
        Self(pairs.iter().map(own).collect())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.0.insert(key.to_owned(), value.to_owned());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    pub fn is(&self, key: &str, value: &str) -> bool {
        self.get(key) == Some(value)
    }

    pub fn is_any(&self, key: &str, values: &[&str]) -> bool {
        self.get(key).is_some_and(|v| values.contains(&v))
    }

    /// Set to anything but "no".
    pub fn yes(&self, key: &str) -> bool {
        self.get(key).is_some_and(|v| v != "no")
    }

    /// Metres. Accepts "12", "12.5 m", "12,5" and feet ("40 ft", "40'").
    pub fn metres(&self, key: &str) -> Option<f64> {
        parse_metres(self.get(key)?)
    }

    pub fn number(&self, key: &str) -> Option<f64> {
        self.get(key)?
            .trim()
            .parse()
            .ok()
            .filter(|v: &f64| v.is_finite())
    }

    pub fn layer(&self) -> i32 {
        self.number("layer").map_or(0, |v| v.round() as i32)
    }
}

fn parse_metres(text: &str) -> Option<f64> {
    // Of several, the first is the building's: "70;3.006".
    let text = text.split(';').next()?.trim().replace(',', ".");
    let split = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+'))
        .unwrap_or(text.len());
    let value: f64 = text[..split].parse().ok()?;
    let unit = match text[split..].trim() {
        "" | "m" | "metre" | "metres" | "meters" => 1.0,
        "ft" | "'" | "feet" => 0.3048,
        _ => return None,
    };
    Some(value * unit).filter(|v| v.is_finite())
}

/// Beyond the numbers that OpenStreetMap has given so far.
const NEW_NODES: i64 = 900_000_000_000_000;

#[derive(Debug, Clone)]
pub struct Node {
    pub id: i64,
    pub at: P2,
    pub tags: Tags,
}

#[derive(Debug, Clone)]
pub struct Way {
    pub id: i64,
    pub nodes: Vec<i64>,
    pub tags: Tags,
}

/// A closed way or an assembled multipolygon.
#[derive(Debug, Clone)]
pub struct Area {
    pub id: i64,
    pub tags: Tags,
    /// Outer and inner rings together: use the even-odd rule.
    pub rings: Vec<Vec<P2>>,
}

#[derive(Debug, Default)]
pub struct Osm {
    pub nodes: Vec<Node>,
    pub ways: Vec<Way>,
    pub areas: Vec<Area>,
    by_id: HashMap<i64, usize>,
}

impl Osm {
    /// Moves a node of the map.
    pub fn shift(&mut self, id: i64, by: P2) {
        if let Some(i) = self.by_id.get(&id) {
            let at = &mut self.nodes[*i].at;
            *at = [at[0] + by[0], at[1] + by[1]];
        }
    }

    /// A new node, which no map has.
    pub fn put(&mut self, at: P2) -> i64 {
        let id = NEW_NODES + i64::try_from(self.nodes.len()).unwrap_or_default();
        self.by_id.insert(id, self.nodes.len());
        self.nodes.push(Node {
            id,
            at,
            tags: Tags::default(),
        });
        id
    }

    pub fn node(&self, id: i64) -> Option<&Node> {
        self.by_id.get(&id).map(|i| &self.nodes[*i])
    }

    /// A new area, which no map has, with one tag.
    pub fn lay(&mut self, id: i64, (key, value): (&str, &str), ring: Vec<P2>) {
        let mut tags = Tags::default();
        tags.0.insert(key.into(), value.into());
        self.areas.push(Area {
            id,
            tags,
            rings: vec![ring],
        });
    }

    /// The same places with other lines between them.
    pub fn with_ways(&self, ways: Vec<Way>) -> Self {
        let used: HashSet<i64> = ways.iter().flat_map(|w| w.nodes.clone()).collect();
        let mut out = Self {
            nodes: self
                .nodes
                .iter()
                .filter(|n| used.contains(&n.id))
                .cloned()
                .collect(),
            ways,
            ..Self::default()
        };
        out.retain_nodes(|_| true);
        out
    }

    pub fn points(&self, way: &Way) -> Vec<P2> {
        way.nodes
            .iter()
            .filter_map(|id| self.node(*id).map(|n| n.at))
            .collect()
    }

    pub fn retain_nodes(&mut self, keep: impl Fn(&Node) -> bool) {
        self.nodes.retain(keep);
        self.by_id = self
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id, i))
            .collect();
    }

    /// The numbers of the ways in a file, without reading the rest of it.
    pub fn ways_in(xml: &str) -> impl Iterator<Item = i64> + '_ {
        xml.split("<way id=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next()?.parse().ok())
    }

    #[cfg(test)]
    pub fn parse(xml: &str, projection: Projection) -> Result<Self> {
        Self::join(&[xml.to_owned()], projection)
    }

    /// Several files as one: what is in more than one, by its id, counts once.
    pub fn join(files: &[String], projection: Projection) -> Result<Self> {
        let mut out = Self::default();
        // Members of building relations: their outline must not be built twice.
        let mut relations = Vec::new();
        let mut seen = HashSet::new();
        for xml in files {
            out.read(xml, projection, &mut relations, &mut seen)?;
        }
        if out.ways.is_empty() {
            return Err(ImportError::Osm("no ways in the file"));
        }
        out.assemble_areas(relations);
        Ok(out)
    }

    fn read(
        &mut self,
        xml: &str,
        projection: Projection,
        relations: &mut Vec<(i64, Tags, Vec<i64>)>,
        seen: &mut HashSet<i64>,
    ) -> Result<()> {
        let doc = roxmltree::Document::parse_with_options(
            xml,
            roxmltree::ParsingOptions {
                nodes_limit: u32::MAX,
                ..Default::default()
            },
        )?;
        let root = doc.root_element();
        if root.tag_name().name() != "osm" {
            return Err(ImportError::Osm("the root element is not <osm>"));
        }
        for element in root.children().filter(roxmltree::Node::is_element) {
            let id: i64 = match element.attribute("id").and_then(|v| v.parse().ok()) {
                Some(id) => id,
                None => continue,
            };
            let tags = Tags(
                element
                    .children()
                    .filter(|c| c.has_tag_name("tag"))
                    .filter_map(|c| {
                        Some((c.attribute("k")?.to_owned(), c.attribute("v")?.to_owned()))
                    })
                    .collect(),
            );
            match element.tag_name().name() {
                "node" => {
                    let coordinate =
                        |k: &str| element.attribute(k).and_then(|v| v.parse::<f64>().ok());
                    let (Some(lat), Some(lon)) = (coordinate("lat"), coordinate("lon")) else {
                        continue;
                    };
                    // Overpass repeats a tagged node, bare, among the points of
                    // its way; the one with tags wins.
                    if let Some(known) = self.by_id.get(&id) {
                        if self.nodes[*known].tags.0.is_empty() {
                            self.nodes[*known].tags = tags;
                        }
                        continue;
                    }
                    self.by_id.insert(id, self.nodes.len());
                    self.nodes.push(Node {
                        id,
                        at: projection.to_world(lat, lon),
                        tags,
                    });
                }
                "way" if !seen.insert(id) => {}
                "way" => self.ways.push(Way {
                    id,
                    nodes: element
                        .children()
                        .filter(|c| c.has_tag_name("nd"))
                        .filter_map(|c| c.attribute("ref")?.parse().ok())
                        .collect(),
                    tags,
                }),
                // Relations and ways count separately in OpenStreetMap.
                "relation" if tags.is("type", "multipolygon") && seen.insert(-id) => {
                    let members: Vec<i64> = element
                        .children()
                        .filter(|c| c.has_tag_name("member") && c.attribute("type") == Some("way"))
                        .filter_map(|c| c.attribute("ref")?.parse().ok())
                        .collect();
                    relations.push((id, tags, members));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn assemble_areas(&mut self, relations: Vec<(i64, Tags, Vec<i64>)>) {
        let index: HashMap<i64, usize> = self
            .ways
            .iter()
            .enumerate()
            .map(|(i, w)| (w.id, i))
            .collect();
        let mut absorbed = HashSet::new();
        let mut areas = Vec::new();
        for (id, tags, members) in relations {
            let mut open: Vec<Vec<i64>> = members
                .iter()
                .filter_map(|m| index.get(m).map(|i| self.ways[*i].nodes.clone()))
                .filter(|n| n.len() > 1)
                .collect();
            let mut rings = Vec::new();
            while let Some(mut ring) = open.pop() {
                while ring.first() != ring.last() {
                    let end = ring[ring.len() - 1];
                    let Some(next) = open
                        .iter()
                        .position(|w| w[0] == end || w[w.len() - 1] == end)
                    else {
                        break;
                    };
                    let mut piece = open.swap_remove(next);
                    if piece[0] != end {
                        piece.reverse();
                    }
                    ring.extend_from_slice(&piece[1..]);
                }
                if ring.len() > 3 && ring.first() == ring.last() {
                    rings.push(self.ring(&ring));
                }
            }
            if rings.is_empty() {
                continue;
            }
            if tags.has("building") || tags.has("building:part") {
                absorbed.extend(members);
            }
            areas.push(Area {
                id: -id,
                tags,
                rings,
            });
        }
        for way in &self.ways {
            if way.nodes.len() > 3
                && way.nodes.first() == way.nodes.last()
                && !(way.tags.has("building") && absorbed.contains(&way.id))
            {
                let ring = self.ring(&way.nodes);
                if ring.len() >= 3 && area2(&ring).abs() > 0.5 {
                    areas.push(Area {
                        id: way.id,
                        tags: way.tags.clone(),
                        rings: vec![ring],
                    });
                }
            }
        }
        self.areas = areas;
    }

    fn ring(&self, ids: &[i64]) -> Vec<P2> {
        let mut ring: Vec<P2> = ids
            .iter()
            .filter_map(|id| self.node(*id).map(|n| n.at))
            .collect();
        ring.dedup();
        if ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
        ring
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_parsed_and_nonsense_refused() {
        assert_eq!(parse_metres("12.5 m"), Some(12.5));
        assert_eq!(parse_metres("12,5"), Some(12.5));
        assert_eq!(parse_metres("10 ft"), Some(3.048));
        assert_eq!(parse_metres("tall"), None);
        assert_eq!(parse_metres("3 floors"), None);
    }

    #[test]
    fn a_multipolygon_joins_its_ways_and_replaces_them() {
        let xml = r#"<osm>
            <node id="1" lat="0" lon="0"/><node id="2" lat="0" lon="0.001"/>
            <node id="3" lat="0.001" lon="0.001"/><node id="4" lat="0.001" lon="0"/>
            <way id="10"><nd ref="1"/><nd ref="2"/><nd ref="3"/></way>
            <way id="11"><nd ref="1"/><nd ref="4"/><nd ref="3"/></way>
            <relation id="5"><member type="way" ref="10" role="outer"/>
              <member type="way" ref="11" role="outer"/>
              <tag k="type" v="multipolygon"/><tag k="building" v="yes"/></relation></osm>"#;
        let osm = Osm::parse(xml, Projection::new(0.0, 0.0)).map_err(|e| e.to_string());
        let osm = osm.as_ref().map(|o| &o.areas);
        assert!(matches!(osm, Ok(a) if a.len() == 1 && a[0].rings[0].len() == 4 && a[0].id == -5));
    }
}
