//! The autodrome of Interlagos: the track as it was measured, the pits, the
//! stands and what is around them. Everything comes from `autodrome/data/`, so
//! it stands alone as the map of a race and can be set into the map of the city.

mod barriers;
mod ground;
mod kit;
mod letters;
mod pits;
mod race;
mod relief;
mod stands;
mod survey;
mod things;

use dc_world::{Block, BlockId, Kerbs, Manifest, Spawn};
use rayon::prelude::*;

use crate::build::{Notes, ORIGIN, World};
use crate::dem;
use crate::error::Result;
use crate::geo::{P2, Projection, Rect, Region, yaw_of};
use crate::ground::Partition;
use crate::mesh::BlockBuilder;
use crate::terrain::Terrain;
use ground::Ground;
use kit::{Built, Kit};
use survey::Survey;

/// Altitude of y = 0, as in the rest of the city.
const BASE_M: f64 = 817.0;

pub struct Autodrome {
    survey: Survey,
    ground: Ground,
}

impl Autodrome {
    pub fn new() -> Self {
        let survey = Survey::shipped();
        let ground = Ground::new(&survey);
        Self { survey, ground }
    }

    pub fn blocks(&self) -> Vec<BlockId> {
        relief::blocks(&self.survey)
    }

    /// Bends the ground of the map to the heights of the track.
    pub fn shape(&self, terrain: &mut Terrain) {
        relief::shape(&self.survey, terrain);
    }

    /// Everything that stands on the ground, once `terrain` has its shape.
    pub fn build(&self, terrain: &Terrain) -> Built {
        let mut kit = Kit::new(terrain, &self.ground);
        barriers::build(&mut kit, &self.survey);
        pits::build(&mut kit, &self.survey);
        stands::build(&mut kit, &self.survey);
        things::build(&mut kit, &self.survey);
        kit.finish()
    }

    pub fn emit(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let bounds = Region::one(id).rect();
        self.ground.emit(&self.survey, terrain, &bounds, block);
    }

    pub fn emit_far(&self, id: BlockId, terrain: &Terrain, block: &mut BlockBuilder) {
        let bounds = Region::one(id).rect();
        let square = crate::poly::rect(&bounds);
        let (road, grass) = self.ground.seen_from_afar();
        let part = Partition {
            road: crate::poly::intersect(&road, &square),
            grass: crate::poly::intersect(&grass, &square),
            ..Partition::default()
        };
        crate::far::ground(block, &part, &bounds, terrain);
    }

    fn spawn(&self, name: &str, s: f64, lat: f64) -> Spawn {
        let p = self.survey.track.at(s);
        let [x, z] = self.survey.track.point(s, lat);
        let y = relief::on_track(&self.survey.track, s, lat);
        Spawn {
            name: name.to_owned(),
            position: [x as f32, y as f32, z as f32],
            yaw: yaw_of(p.ahead),
        }
    }
}

/// The autodrome alone, on the bare ground of the elevation model, and the file
/// with what a race needs.
pub fn alone(dem: &std::path::Path) -> Result<(World, (String, Vec<u8>))> {
    let projection = Projection::new(ORIGIN.0, ORIGIN.1);
    let autodrome = Autodrome::new();
    let ids = autodrome.blocks();
    let mut map = Rect::EMPTY;
    for id in &ids {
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
            autodrome.emit_far(*id, &terrain, &mut distant);
            built.emit_far(*id, &mut distant);
            let (mut near, mut distant) = (near.finish(), distant.finish());
            near.snap();
            distant.snap();
            (near, distant)
        })
        .unzip();
    let race = race::json(&autodrome.survey, &terrain).into_bytes();
    let world = World {
        manifest: Manifest {
            name: "Interlagos".to_owned(),
            attribution: CREDITS.map(str::to_owned).to_vec(),
            origin_lat: projection.lat0,
            origin_lon: projection.lon0,
            base_altitude_m: BASE_M as f32,
            kerbs: Kerbs::Centre,
            blocks: ids.iter().map(|b| [b.x, b.z]).collect(),
            beyond: Vec::new(),
            spawns: vec![autodrome.spawn("Reta dos boxes", 4200.0, 0.0)],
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
    };
    Ok((world, (race::FILE.to_owned(), race)))
}

const CREDITS: [&str; 4] = [
    "© colaboradores do OpenStreetMap (ODbL)",
    "Relevo: Copernicus DEM GLO-30. © DLR e.V. 2010-2014 e © Airbus Defence and Space GmbH 2014-2018, fornecido no âmbito do Copernicus pela União Europeia e pela ESA; todos os direitos reservados",
    "Alturas da pista: telemetria pública da Fórmula 1 reunida pelo TracingInsights (Apache-2.0)",
    "Larguras da pista: racetrack-database da TUM (LGPL-3.0)",
];
