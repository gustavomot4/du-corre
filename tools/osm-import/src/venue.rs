//! A large place that stands in the map with a ground and buildings of its own: the
//! autodrome and the airport. The city stops at its wall.

use dc_world::{BlockId, PlaceMap, Spawn, StreetGraph};

use crate::airport::Airport;
use crate::autodrome::Autodrome;
use crate::autodrome::kit::Built;
use crate::geo::{P2, Region};
use crate::ground::Partition;
use crate::mesh::BlockBuilder;
use crate::osm::Osm;
use crate::terrain::Terrain;

pub trait Venue: Sync {
    /// Whether some of it is in this block.
    fn has(&self, id: BlockId) -> bool;

    /// Whether this spot is on its ground, and not the city's.
    fn holds(&self, p: P2) -> bool;

    /// Takes away what the map of the city says of the place: here it is drawn
    /// from better measures. Streets that go in end at the wall.
    fn clear(&self, osm: &mut Osm);

    /// The ground of the city stops at the wall.
    fn cut(&self, part: &Partition) -> Partition;

    /// Bends the ground of the map to the heights of the place.
    fn shape(&self, terrain: &mut Terrain);

    /// Everything that stands on the ground, once `terrain` has its shape.
    fn build(&self, terrain: &Terrain) -> Built;

    /// The ground.
    fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder);

    /// The ground from afar, with what the city has around it.
    fn emit_far(
        &self,
        id: BlockId,
        around: &Partition,
        terrain: &Terrain,
        block: &mut BlockBuilder,
    );

    /// What the traffic must know of the streets around it.
    fn guide(&self, _streets: &mut StreetGraph) {}

    /// Its name and its shape, on the big map.
    fn mark(&self, region: Region, map: &mut PlaceMap);

    fn spawn(&self) -> Option<Spawn> {
        None
    }

    /// Whom to thank for its data, besides those of the whole map.
    fn credits(&self) -> &[&str] {
        &[]
    }

    /// Files that only this place has.
    fn files(&self, terrain: &Terrain) -> Vec<(String, Vec<u8>)>;
}

/// The one of this part of the city, if it has any.
pub fn within(region: Region, osm: &Osm) -> Option<Box<dyn Venue>> {
    if let Some(it) = Autodrome::within(region) {
        return Some(Box::new(it));
    }
    Airport::within(region, osm).map(|it| Box::new(it) as Box<dyn Venue>)
}
