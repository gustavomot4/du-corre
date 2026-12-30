//! The autodrome of Interlagos: the track as it was measured, the pits, the
//! stands and what is around them. Everything comes from `autodrome/data/`, so
//! it stands alone as the map of a race and can be set into the map of the city.

mod arena;
mod barriers;
mod gates;
mod ground;
pub mod kit;
pub mod letters;
mod pits;
mod race;
mod relief;
mod retaining;
mod stands;
mod survey;
mod things;

use std::collections::HashSet;

use dc_world::{
    Block, BlockId, Kerbs, Manifest, Outline, OutlineKind, Place, PlaceKind, PlaceMap, Spawn,
};
use rayon::prelude::*;

use crate::atlas;
use crate::build::{Notes, ORIGIN, World};
use crate::dem;
use crate::error::Result;
use crate::geo::{P2, Projection, Rect, Region, yaw_of};
use crate::ground::Partition;
use crate::mesh::BlockBuilder;
use crate::osm::{Osm, Way};
use crate::poly::Shapes;
use crate::terrain::Terrain;
use crate::venue::Venue;
use ground::Ground;
use kit::{Built, Floor, Kit};
use survey::Survey;

/// Altitude of y = 0, as in the rest of the city.
const BASE_M: f64 = 817.0;
const NAME: &str = "Autódromo de Interlagos";
/// The track is seen across the valley, so it keeps its shape from afar.
const FAR_CELL_M: f64 = 16.0;

pub struct Autodrome {
    survey: Survey,
    ground: Ground,
    blocks: Vec<BlockId>,
}

impl Autodrome {
    pub fn new() -> Self {
        let survey = Survey::shipped();
        let ground = Ground::new(&survey);
        let blocks = relief::blocks(&survey);
        Self {
            survey,
            ground,
            blocks,
        }
    }

    /// The autodrome, if this part of the city has it.
    pub fn within(region: Region) -> Option<Self> {
        let it = Self::new();
        it.blocks.iter().all(|id| region.has(*id)).then_some(it)
    }
}

impl Venue for Autodrome {
    fn has(&self, id: BlockId) -> bool {
        self.blocks.contains(&id)
    }

    fn holds(&self, p: P2) -> bool {
        self.ground.holds(p)
    }

    /// Takes away what the map of the city says of the place: here it is drawn
    /// from better measures. Streets that go in end at the wall.
    fn clear(&self, osm: &mut Osm) {
        let gone: HashSet<i64> = osm
            .nodes
            .iter()
            .filter(|n| self.ground.holds(n.at))
            .map(|n| n.id)
            .collect();
        let mut kept = Vec::with_capacity(osm.ways.len());
        for way in std::mem::take(&mut osm.ways) {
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
        osm.areas.retain(|a| {
            let ring = a.rings.first().map_or(&[][..], Vec::as_slice);
            let inner = ring.iter().filter(|p| self.ground.holds(**p)).count();
            a.tags.has("name") && !a.tags.has("building") || inner * 2 < ring.len().max(1)
        });
        osm.retain_nodes(|n| !gone.contains(&n.id));
    }

    /// The ground of the city stops at the wall.
    fn cut(&self, part: &Partition) -> Partition {
        part.without(&self.ground.shape())
    }

    /// The race.
    fn files(&self, terrain: &Terrain) -> Vec<(String, Vec<u8>)> {
        let text = race::json(&self.survey, terrain);
        vec![(race::FILE.to_owned(), text.into_bytes())]
    }

    fn credits(&self) -> &[&str] {
        &CREDITS[2..]
    }

    /// Bends the ground of the map to the heights of the track.
    fn shape(&self, terrain: &mut Terrain) {
        relief::shape(&self.survey, terrain);
    }

    /// Everything that stands on the ground, once `terrain` has its shape.
    fn build(&self, terrain: &Terrain) -> Built {
        let mut kit = Kit::new(terrain, &self.ground);
        barriers::build(&mut kit, &self.survey);
        gates::build(&mut kit, &self.survey);
        retaining::build(&mut kit, &self.survey);
        pits::build(&mut kit, &self.survey);
        stands::build(&mut kit, &self.survey);
        things::build(&mut kit, &self.survey);
        kit.finish()
    }

    fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let bounds = Region::one(id).rect();
        self.ground.emit(&self.survey, terrain, &bounds, block);
    }

    /// The ground from afar, with what the city has around it.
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

    /// Its name and the track, on the big map.
    fn mark(&self, region: Region, map: &mut PlaceMap) {
        let track = &self.survey.track;
        let rings = track.band(0.0, track.length, 12.0, |p| [-p.half, p.half]);
        let road: Shapes = rings.iter().map(|r| crate::poly::piece(r)).collect();
        let mut corners = atlas::corners(&road, region);
        let kind = OutlineKind::Building;
        match map.outlines.iter_mut().find(|o| o.kind == kind) {
            Some(outline) => outline.corners.append(&mut corners),
            None => map.outlines.push(Outline { kind, corners }),
        }
        let [x, z] = self.ground.middle();
        map.places.push(Place {
            kind: PlaceKind::Landmark,
            name: NAME.to_owned(),
            at: [x.round() as f32, z.round() as f32],
        });
    }

    /// On the pole.
    fn spawn(&self) -> Option<Spawn> {
        let track = &self.survey.track;
        let (s, lat) = ground::grid(&self.survey)[0];
        let [x, z] = track.point(s, lat);
        Some(Spawn {
            name: NAME.to_owned(),
            position: [x as f32, relief::on_track(track, s, lat) as f32, z as f32],
            yaw: yaw_of(track.at(s).ahead),
        })
    }
}

/// The autodrome alone, on the bare ground of the elevation model.
pub fn alone(dem: &std::path::Path) -> Result<World> {
    let projection = Projection::new(ORIGIN.0, ORIGIN.1);
    let autodrome = Autodrome::new();
    let ids = &autodrome.blocks;
    let mut map = Rect::EMPTY;
    for id in ids {
        let r = Region::one(*id).rect();
        map.grow_to(r.min);
        map.grow_to(r.max);
    }
    let raster = dem::read(dem, projection, &map.grown(260.0))?;
    let mut terrain = Terrain::sample(&map, |p: P2| raster.at(p) - BASE_M);
    autodrome.shape(&mut terrain);
    let built = autodrome.build(&terrain);
    let (full, far): (Vec<Block>, Vec<Block>) = ids
        .par_iter()
        .map(|id| {
            let mut near = BlockBuilder::new(*id);
            autodrome.emit(*id, &terrain, &mut near);
            built.emit(*id, &mut near);
            let mut distant = BlockBuilder::new(*id);
            let lights = near.props.iter().filter(|p| p.kind.is_light());
            distant.props = lights.copied().collect();
            autodrome.emit_far(*id, &Partition::default(), &terrain, &mut distant);
            built.emit_far(*id, &mut distant);
            let (mut near, mut distant) = (near.finish(), distant.finish());
            near.snap();
            distant.snap();
            (near, distant)
        })
        .unzip();
    Ok(World {
        manifest: Manifest {
            name: "Interlagos".to_owned(),
            attribution: CREDITS.map(str::to_owned).to_vec(),
            origin_lat: projection.lat0,
            origin_lon: projection.lon0,
            base_altitude_m: BASE_M as f32,
            kerbs: Kerbs::Centre,
            blocks: ids.iter().map(|b| [b.x, b.z]).collect(),
            beyond: Vec::new(),
            spawns: autodrome.spawn().into_iter().collect(),
        },
        streets: dc_world::StreetGraph::default(),
        walks: dc_world::WalkMap::default(),
        life: dc_world::LifeMap::default(),
        names: dc_world::NameTable::default(),
        places: dc_world::PlaceMap::default(),
        full,
        far,
        beyond: Vec::new(),
        notes: Notes::default(),
        others: autodrome.files(&terrain),
    })
}

pub const CREDITS: [&str; 4] = [
    "© colaboradores do OpenStreetMap (ODbL)",
    "Relevo: Copernicus DEM GLO-30. © DLR e.V. 2010-2014 e © Airbus Defence and Space GmbH 2014-2018, fornecido no âmbito do Copernicus pela União Europeia e pela ESA; todos os direitos reservados",
    "Alturas da pista: telemetria pública da Fórmula 1 reunida pelo TracingInsights (Apache-2.0)",
    "Larguras da pista: racetrack-database da TUM (LGPL-3.0)",
];
