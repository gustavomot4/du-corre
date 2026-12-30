//! The airport of Congonhas: the runways on their table land, the terminal, its
//! bridges, the hangars and the wall around them. Everything is where the map of
//! the city has it; the details come from photographs and are estimates.

mod field;
mod front;
mod ground;
mod markings;
mod relief;
mod routes;
mod sheds;
mod shell;
mod survey;
mod terminal;
#[cfg(test)]
mod tests;
mod yard;

use std::collections::HashSet;

use dc_world::{
    BlockId, Outline, OutlineKind, Place, PlaceKind, PlaceMap, StreetClass, StreetGraph,
};

use crate::atlas;
use crate::autodrome::kit::{Built, Floor, Kit};
use crate::geo::{P2, Rect, Region, inside};
use crate::ground::Partition;
use crate::mesh::BlockBuilder;
use crate::osm::{Osm, Way};
use crate::poly::Shapes;
use crate::terrain::Terrain;
use crate::venue::Venue;
use ground::Ground;
use routes::{Parked, Stand, Trip};
use survey::Survey;

const NAME: &str = "Aeroporto de Congonhas";
/// The runways are seen from far, so they keep their shape.
const FAR_CELL_M: f64 = 32.0;

pub struct Airport {
    survey: Survey,
    ground: Ground,
    stands: Vec<Stand>,
    trips: Vec<Trip>,
    parked: Vec<Parked>,
    blocks: Vec<BlockId>,
}

impl Airport {
    /// The airport, if this part of the city has one with runways.
    pub fn within(region: Region, osm: &Osm) -> Option<Self> {
        let survey = Survey::read(region, osm)?;
        let r = Rect::around(&survey.site);
        let id = |p: P2| BlockId::containing(p[0] as f32, p[1] as f32);
        let (a, b) = (id(r.min), id(r.max));
        let site = std::slice::from_ref(&survey.site);
        let shape = crate::poly::from_rings(site);
        let blocks = (a.z..=b.z)
            .flat_map(|z| (a.x..=b.x).map(move |x| BlockId { x, z }))
            .filter(|id| {
                let square = crate::poly::rect(&Region::one(*id).rect());
                !crate::poly::intersect(&shape, &square).is_empty()
            })
            .collect();
        let stands = routes::stands(&survey);
        let lines: Vec<Vec<P2>> = stands.iter().map(|s| s.line.clone()).collect();
        let ground = Ground::new(&survey, &lines);
        let trips = routes::trips(&survey, &stands);
        let parked = yard::parked(&survey, &stands, &trips, &ground);
        Some(Self {
            survey,
            ground,
            stands,
            trips,
            parked,
            blocks,
        })
    }
}

impl Venue for Airport {
    fn has(&self, id: BlockId) -> bool {
        self.blocks.contains(&id)
    }

    /// Nobody may park on the way to the terminal.
    fn guide(&self, streets: &mut StreetGraph) {
        for s in &mut streets.streets {
            let near = s.points.iter().all(|p| {
                let p = [f64::from(p[0]), f64::from(p[2])];
                survey::away_from(p, &self.survey.terminal) < survey::ACCESS_M
            });
            if near && s.class == StreetClass::Residential && self.survey.access.contains(&s.name) {
                s.class = StreetClass::Secondary;
            }
        }
    }

    fn holds(&self, p: P2) -> bool {
        self.ground.holds(p)
    }

    fn clear(&self, osm: &mut Osm) {
        let gone: HashSet<i64> = osm
            .nodes
            .iter()
            .filter(|n| self.ground.holds(n.at))
            .map(|n| n.id)
            .collect();
        let mut kept = Vec::with_capacity(osm.ways.len());
        let ways = std::mem::take(&mut osm.ways);
        for way in ways {
            // The footbridge has a shape of its own.
            if way.tags.is("highway", "footway")
                && way.tags.yes("bridge")
                && osm.points(&way) == self.survey.footbridge
            {
                continue;
            }
            if !way.nodes.iter().any(|n| gone.contains(n)) {
                kept.push(way);
                continue;
            }
            for run in way.nodes.split(|n| gone.contains(n)) {
                if run.len() > 1 {
                    kept.push(Way {
                        nodes: run.to_vec(),
                        ..way.clone()
                    });
                }
            }
        }
        osm.ways = kept;
        let site = std::slice::from_ref(&self.survey.site);
        let mine: HashSet<i64> = self.survey.sheds.iter().map(|s| s.id).collect();
        osm.areas.retain(|a| {
            let ring = a.rings.first().map_or(&[][..], Vec::as_slice);
            let within = ring.iter().filter(|p| inside(**p, site)).count();
            if a.tags.is_any(
                "aeroway",
                &["terminal", "hangar", "apron", "runway", "taxiway"],
            ) {
                return within == 0;
            }
            !mine.contains(&a.id)
                && ring != self.survey.porch.as_slice()
                && within * 2 < ring.len().max(1)
        });
        osm.retain_nodes(|n| !gone.contains(&n.id));
    }

    fn cut(&self, part: &Partition) -> Partition {
        part.without(&self.ground.shape())
    }

    fn shape(&self, terrain: &mut Terrain) {
        relief::shape(&self.survey, &self.ground.paved, terrain);
    }

    fn build(&self, terrain: &Terrain) -> Built {
        let mut kit = Kit::new(terrain, &self.ground);
        terminal::build(&mut kit, &self.survey, &self.stands);
        sheds::build(&mut kit, &self.survey);
        field::build(&mut kit, &self.survey, &self.ground);
        front::build(&mut kit, &self.survey);
        yard::build(&mut kit, &self.stands, &self.parked);
        kit.finish()
    }

    fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let bounds = Region::one(id).rect();
        self.ground.emit(&self.survey, terrain, &bounds, block);
    }

    fn emit_far(
        &self,
        id: BlockId,
        around: &Partition,
        terrain: &Terrain,
        block: &mut BlockBuilder,
    ) {
        let bounds = Region::one(id).rect();
        let square = crate::poly::rect(&bounds);
        let (road, grass) = self.ground.seen_from_afar();
        let mine = |shapes: &Shapes| crate::poly::intersect(shapes, &square);
        let part = Partition {
            road: crate::poly::join(&around.road, &mine(&road)),
            grass: crate::poly::join(&around.grass, &mine(&grass)),
            ..around.clone()
        };
        crate::far::ground_by(FAR_CELL_M, block, &part, &Vec::new(), &bounds, terrain);
    }

    fn mark(&self, region: Region, map: &mut PlaceMap) {
        let strips: Shapes = self
            .survey
            .runways
            .iter()
            .map(|r| crate::poly::piece(&r.strip([0.0, r.long], [-22.5, 22.5])))
            .chain([crate::poly::piece(&self.survey.terminal)])
            .collect();
        let mut corners = atlas::corners(&strips, region);
        let kind = OutlineKind::Building;
        match map.outlines.iter_mut().find(|o| o.kind == kind) {
            Some(outline) => outline.corners.append(&mut corners),
            None => map.outlines.push(Outline { kind, corners }),
        }
        let [x, z] = survey::middle(&self.survey.terminal);
        map.places.retain(|p| p.name != NAME);
        map.places.push(Place {
            kind: PlaceKind::Landmark,
            name: NAME.to_owned(),
            at: [x.round() as f32, z.round() as f32],
        });
    }

    fn files(&self, terrain: &Terrain) -> Vec<(String, Vec<u8>)> {
        vec![routes::file(
            &self.survey,
            &self.trips,
            &self.parked,
            terrain,
        )]
    }
}
