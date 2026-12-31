//! The whole import: from the two raw files to the folder the game reads.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use dc_world::{
    Block, BlockId, Fixtures, Kerbs, LifeMap, Manifest, NameTable, PlaceMap, PropKind, Shops,
    StreetGraph, Surface, WalkMap,
};
use rayon::prelude::*;

use crate::adverts;
use crate::anhembi::{self, Anhembi};
use crate::area::{Area as CityArea, Railways};
use crate::atlas;
use crate::avenue::{self, Median};
use crate::barriers::Barriers;
use crate::beds::Beds;
use crate::boards::Boards;
use crate::border::{self, Border};
use crate::buildings::{self, Buildings, Tally};
use crate::canal::Canals;
use crate::canopy::Canopy;
use crate::decks::Decks;
use crate::error::{ImportError, Result};
use crate::geo::{Buckets, Projection, Rect, Region};
use crate::graph::Wish;
use crate::graves::Graves;
use crate::guides::Guides;
use crate::kiosks;
use crate::landmarks;
use crate::madalena;
use crate::markings::Bed;
use crate::mesh::BlockBuilder;
use crate::old_town;
use crate::osm::{Area, Osm};
use crate::paving::{CycleLanes, Paving};
use crate::pitches::Pitches;
use crate::platforms::Stations;
use crate::power::Power;
use crate::quercia::{self, Quercia};
use crate::rails::Rails;
use crate::river::River;
use crate::roadside::{self, Roadside};
use crate::sambadrome::Sambadrome;
use crate::seam::{self, Seam};
use crate::shrink::{self, Plan};
use crate::station::Station;
use crate::stayed::{self, Stayed};
use crate::street_art::StreetArt;
use crate::streets::Network;
use crate::terrain::Terrain;
use crate::tidy::{Tidied, tidy};
use crate::tracks::{self, Tracks};
use crate::trades::{Markets, Stock};
use crate::trains;
use crate::typology::Quarters;
use crate::venue;
use crate::watch_towers::{self, Towers};
use crate::woods::Woods;
use crate::yards::{self, Yards};
use crate::{
    banks, dem, far, graph, ground, iron, life, markings, plates, props, signs, trench, walks,
};

/// Middle of Avenida Paulista, by MASP.
pub const ORIGIN: (f64, f64) = (-23.5614, -46.6559);
/// Of that place, m. Every area counts its heights from here.
const ALTITUDE_M: f64 = 817.0;
/// Of measured ground, around the blocks that are made from it.
const RELIEF_ROOM_M: f64 = 80.0;

pub struct Options<'a> {
    pub area: &'a CityArea,
    /// The whole area, open to its neighbours, or a few blocks of it to look at
    /// something quickly.
    pub region: Region,
    /// Pieces of OpenStreetMap; what is in more than one counts once, as it is
    /// in the first.
    pub osm: Vec<String>,
    /// The ways of the area itself, where its neighbours brought more.
    pub own: Option<HashSet<i64>>,
    pub dem: PathBuf,
    /// The heights along the borders with the neighbours.
    pub seams: Vec<Seam>,
}

/// What is to be made, from data that is already read.
struct Ask<'a> {
    name: &'a str,
    region: Region,
    plan: &'a Plan,
    spawns: &'a [Wish],
    seams: &'a [Seam],
    own: Option<&'a HashSet<i64>>,
    /// Altitude of y = 0, or what the ground at the origin says.
    altitude: Option<f64>,
    /// Which ordinary buildings stand where.
    quarters: &'a Quarters,
    rails: Option<&'a Railways>,
    canals: &'a [crate::canal::Ask],
    boards: bool,
    pitches: bool,
    roadside: bool,
    /// Bare ground that was measured, instead of what the surface model hides.
    relief: Option<dem::Raster>,
    /// The trees somebody measured, instead of the usual ones.
    crowns: Option<Canopy>,
}

pub struct World {
    pub manifest: Manifest,
    pub streets: StreetGraph,
    pub walks: WalkMap,
    pub life: LifeMap,
    /// What the plates at the corners say.
    pub names: NameTable,
    /// Names and outlines for the big map.
    pub places: PlaceMap,
    pub full: Vec<Block>,
    pub far: Vec<Block>,
    /// The blocks around the map, only as they look from afar.
    pub beyond: Vec<Block>,
    pub notes: Notes,
    /// Files that only this area has.
    pub others: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, Default)]
pub struct Notes {
    pub gain: f64,
    /// Buildings left and gone where the city got smaller.
    pub shrunk: [usize; 2],
    pub bodies: usize,
    /// How many ordinary buildings are of each typology.
    pub typologies: BTreeMap<&'static str, usize>,
    pub tally: Tally,
    pub decks: usize,
    /// Metres of street lowered to pass under a bridge.
    pub dug: usize,
    /// Places where a street breaks, before and after the ironing.
    pub bumps: (usize, usize),
    /// What the ground had to make up for along the borders of the area, m.
    pub step: f64,
    /// Bridges with no room to land, turned into crossings at street level.
    pub flattened: Vec<String>,
    pub zebras: usize,
    pub fences_m: f64,
    /// Closed at the edge of the map: streets and the rest.
    pub closed_m: [f64; 2],
    pub plates: plates::Count,
    pub signs: signs::Count,
    /// Stop signs written on the asphalt, and arrows.
    pub painted: [usize; 2],
    /// Stretches between two poles with cables.
    pub spans: usize,
    pub tidied: Tidied,
    /// Metres of track on the ground and in the air, and portals for the wires.
    pub tracks: [f64; 2],
    pub gantries: usize,
    /// Platforms and the roofs over them and over the tracks.
    pub stations: [usize; 2],
    pub graves: usize,
    /// Walls painted along a pavement.
    pub paintings: usize,
    /// Pitches and flights of steps.
    pub pitches: [usize; 2],
    pub roadside: roadside::Count,
    /// Who rents the shops, as a table, and streets of shops.toml that the map
    /// does not have.
    pub table: String,
    pub missing: Vec<String>,
    /// Newsstands by street, and the entrances of each metro station.
    pub stands: BTreeMap<&'static str, usize>,
    pub metro: Vec<kiosks::Entrance>,
    /// Posts that show visitors the way.
    pub guides: usize,
    pub areas: BTreeMap<&'static str, f64>,
    pub steps: Vec<(&'static str, f64)>,
}

/// Prints and remembers how long each step took.
struct Clock(Instant, Vec<(&'static str, f64)>);

impl Clock {
    fn lap(&mut self, what: &'static str) {
        self.1.push((what, self.0.elapsed().as_secs_f64()));
        self.0 = Instant::now();
    }
}

/// The whole area.
pub fn run(options: Options) -> Result<World> {
    match make(options, false)? {
        Made::World(world) => Ok(*world),
        Made::Ground(_) => Err(ImportError::Osm("only the ground was made")),
    }
}

/// Only the ground everything will stand on.
pub fn ground_of(options: Options) -> Result<Terrain> {
    match make(options, true)? {
        Made::Ground(terrain) => Ok(terrain),
        Made::World(_) => Err(ImportError::Osm("more than the ground was made")),
    }
}

enum Made {
    Ground(Terrain),
    World(Box<World>),
}

fn make(options: Options, only_ground: bool) -> Result<Made> {
    let mut clock = Clock(Instant::now(), Vec::new());
    let projection = Projection::new(ORIGIN.0, ORIGIN.1);
    let osm = Osm::join(&options.osm, projection)?;
    drop(options.osm);
    clock.lap("read OpenStreetMap");
    let area = options.area;
    let source = area.plan.source(&options.region.beyond().rect());
    let surface = dem::read(&options.dem, projection, &source.grown(260.0))?;
    let mut ask = Ask {
        name: &area.name,
        region: options.region,
        plan: &area.plan,
        spawns: &area.spawns,
        seams: &options.seams,
        own: options.own.as_ref(),
        altitude: Some(ALTITUDE_M),
        quarters: &area.quarters,
        rails: area.rails.as_ref(),
        canals: &area.canals,
        boards: area.boards,
        pitches: area.pitches,
        roadside: area.roadside,
        relief: match &area.relief {
            Some(path) => {
                // The terrain is sampled a little beyond the blocks it is for.
                let rect = options.region.beyond().rect().grown(RELIEF_ROOM_M);
                Some(dem::read(path, projection, &rect)?)
            }
            None => None,
        },
        crowns: match &area.crowns {
            Some(path) => Some(Canopy::read(path, area.region)?),
            None => None,
        },
    };
    let mut made = assemble(osm, &surface, projection, &mut ask, only_ground, &mut clock)?;
    if let Made::World(world) = &mut made {
        world.notes.steps = clock.1;
    }
    Ok(made)
}

#[cfg(test)]
pub fn assemble_for_tests(
    osm: Osm,
    surface: &dem::Raster,
    projection: Projection,
    region: Region,
    plan: &Plan,
    quarters: &Quarters,
) -> Result<World> {
    let mut ask = Ask {
        name: "Test",
        region,
        plan,
        spawns: &graph::first_spawns(),
        seams: &[],
        own: None,
        altitude: None,
        quarters,
        rails: None,
        canals: &[],
        boards: false,
        pitches: false,
        roadside: false,
        relief: None,
        crowns: None,
    };
    let mut clock = Clock(Instant::now(), Vec::new());
    match assemble(osm, surface, projection, &mut ask, false, &mut clock)? {
        Made::World(world) => Ok(*world),
        Made::Ground(_) => Err(ImportError::Osm("only the ground was made")),
    }
}

fn assemble(
    mut osm: Osm,
    surface: &dem::Raster,
    projection: Projection,
    ask: &mut Ask,
    only_ground: bool,
    clock: &mut Clock,
) -> Result<Made> {
    let canopy = ask.crowns.take();
    let region = ask.region;
    // One more block around is only seen from inside, but it has to be there.
    let wide = region.beyond();
    let map = wide.rect();
    let shops = Shops::shipped()?;
    if let Some(railways) = ask.rails {
        tracks::open_halls(&mut osm, &railways.halls);
    }
    madalena::plant(&mut osm);
    let tagged = buildings::tagged(&osm);
    let heights: Vec<(&Area, f64)> = tagged
        .iter()
        .filter(|t| !t.part)
        .map(|t| (t.area, t.top.unwrap_or(8.0)))
        .collect();
    let trees: Vec<&Area> = osm
        .areas
        .iter()
        .filter(|a| a.tags.is("leisure", "park") || a.tags.is("natural", "wood"))
        .collect();
    let recovery = match &ask.relief {
        Some(ground) => dem::Recovery {
            gain: 0.0,
            ground: ground.clone(),
        },
        None => dem::ground_under(surface, &heights, &trees),
    };
    let origin = || recovery.ground.at([0.0, 0.0]).round();
    let base = ask.altitude.unwrap_or_else(origin);
    clock.lap("find the ground");
    let venue = venue::within(region, &osm);
    if let Some(venue) = &venue {
        venue.clear(&mut osm);
    }
    let samba = Sambadrome::within(region);
    if let Some(samba) = &samba {
        samba.clear(&mut osm);
    }
    let shrunk = shrink::apply(&mut osm, ask.plan, &map, ask.own);
    avenue::straighten(&mut osm);
    let osm = &osm;
    let tagged = buildings::tagged(osm);
    clock.lap("shrink the city");

    let footprints: Vec<_> = tagged
        .iter()
        .filter(|t| !t.part)
        .map(|t| t.area.rings.clone())
        .collect();
    let mut index = Buckets::default();
    for (i, rings) in footprints.iter().enumerate() {
        index.insert(i, &Rect::around(rings.iter().flatten()));
    }
    let net = Network::build(osm, &footprints, &index);
    let tracks = Tracks::new(osm, &net, ask.rails.is_some());
    // Whoever shapes the ground knows the tracks as well.
    let land = &tracks.land;
    clock.lap("streets");

    let mut bare = Terrain::sample(&map, |p| recovery.ground.at(shrunk.back(p)) - base);
    banks::raise(osm, &mut bare);
    let pins = match ask.relief {
        Some(_) => banks::meet(land, &mut bare),
        None => Vec::new(),
    };
    let mut terrain = bare.fit_streets(land, &pins);
    clock.lap("fit the terrain");
    // Neighbouring cuttings disturb each other a little; the second round
    // settles what is left.
    let mut dug = 0;
    for _ in 0..2 {
        let needs = Decks::build(land, &terrain).needs;
        dug = dug.max(trench::dig(land, &mut terrain, &needs));
    }
    let bumps = iron::press(land, &mut terrain);
    old_town::sink(&mut terrain);
    let river = ask
        .plan
        .works
        .then(|| River::find(osm, ask.plan.lined, ask.canals));
    let river = river.flatten();
    if let Some(river) = &river {
        river.dig(&net, &mut terrain, base);
    }
    // Where `tracks` has them, these are left out.
    let mut rails = if ask.plan.works && ask.rails.is_none() {
        Rails::find(osm, &terrain)
    } else {
        Rails::default()
    };
    rails.level(&net, &mut terrain);
    rails.stand(&net);
    let step = seam::settle(&mut terrain, ask.seams);
    let decks = Decks::build(land, &terrain);
    decks.press(land, &mut terrain);
    if let Some(venue) = &venue {
        venue.shape(&mut terrain);
    }
    if let Some(samba) = &samba {
        samba.shape(&mut terrain);
    }
    clock.lap("bridges and the streets below them");
    if only_ground {
        return Ok(Made::Ground(terrain));
    }

    let barriers = Barriers::build(&net);
    let stayed = Stayed::build(&net, &decks, &terrain);
    let quercia = Quercia::build(&net, &decks, &terrain);
    let masts = landmarks::sumare::Masts::find(osm, &terrain);
    let towers = Towers::build(region, &terrain);
    let anhembi = Anhembi::build(osm, region, &terrain);
    let power = if ask.plan.works {
        Power::find(osm, &net, &terrain)
    } else {
        Power::default()
    };
    let boards = if ask.boards {
        Boards::find(osm, &net, &decks, &terrain)
    } else {
        Boards::default()
    };
    let canals = Canals::find(osm, ask.canals, &terrain, river.as_ref().map(|r| (r, base)));
    let lanes = CycleLanes::new(osm);
    let mouths = decks.mouths(land, &terrain);
    let banks = match &ask.relief {
        Some(_) => ground::banks(&map, |p| terrain.height(p)),
        None => Vec::new(),
    };
    let partition = ground::partition(
        &net,
        osm,
        &lanes,
        &map,
        &mouths,
        &tracks.bed,
        river.as_ref(),
        ask.plan.greens.map(|greens| ground::Built {
            lawns: greens.lawns,
            banks: &banks,
            outlines: &footprints,
            index: &index,
        }),
    );
    let paving = Paving::new(&net, osm, river.as_ref());
    let above = decks.footprint();
    let mut all_parts = partition.by_block(wide);
    if let Some(venue) = &venue {
        for (id, part) in wide.blocks().zip(&mut all_parts) {
            if venue.has(id) {
                *part = venue.cut(part);
            }
        }
    }
    if let Some(samba) = &samba {
        for (id, part) in wide.blocks().zip(&mut all_parts) {
            if samba.has(id) {
                *part = samba.cut(part);
            }
        }
    }
    clock.lap("divide the ground");

    let mut houses = Buildings::build(&tagged, &net, &all_parts, &above, wide, &terrain, &shops);
    houses.settle(ask.quarters, &net, |p| shrunk.back(p));
    let roadside = if ask.roadside {
        let around = roadside::Around {
            osm,
            net: &net,
            houses: &houses,
            terrain: &terrain,
            region,
        };
        Roadside::build(&around, &shops)
    } else {
        Roadside::default()
    };
    let canopy = canopy.map(|mut canopy| {
        canopy.close(&net, &houses, &decks);
        canopy
    });
    let (inner, mut outer): (Vec<_>, Vec<_>) = wide
        .blocks()
        .zip(all_parts)
        .partition(|(id, _)| region.has(*id));
    // A neighbour makes its own blocks, near and far.
    outer.retain(|(id, _)| !region.is_open(*id));
    let mut parts: Vec<_> = inner.into_iter().map(|(_, part)| part).collect();
    // First of all, since who goes first is painted on the asphalt.
    let (mut streets, rights) = graph::streets(&net, region, &terrain, &decks);
    if let Some(venue) = &venue {
        venue.guide(&mut streets);
    }
    let mut plan = markings::Plan::new(&net, osm, &rights);
    let median = Median::build(&net, osm, &mut plan);
    let kiosks = kiosks::place(&kiosks::Scene {
        net: &net,
        osm,
        plan: &plan,
        parts: &parts,
        region,
        houses: &houses,
        decks: &decks,
        lanes: &lanes,
        terrain: &terrain,
        projection,
    });
    houses.add(kiosks.bodies);
    houses.add(old_town::monuments(region, &terrain));
    let (stands, metro) = (kiosks.stands, kiosks.metro);
    let markets = Markets::new(&shops, &net, |p| shrunk.back(p))?;
    let mut stock = Stock::new(&shops);
    houses.stock(&net, &terrain, &markets, &mut stock);
    let scene = adverts::Scene {
        net: &net,
        terrain: &terrain,
        houses: &houses,
        markets: &markets,
    };
    let panels = adverts::place(&scene, &mut stock);
    houses.advertise(panels);
    let mut by_block = houses.by_block();
    border::bring_in(&mut by_block, &houses, region);
    let station = Station::find(osm, &terrain, &shops).map(|s| {
        let [x, z] = s.middle();
        (BlockId::containing(x as f32, z as f32), s)
    });
    let (at, station) = station.unzip();
    clock.lap("buildings");
    let woods = Woods::find(
        osm,
        &parts,
        region,
        &terrain,
        ask.plan.greens.is_some(),
        [ask.roadside, canopy.is_some()],
    );
    woods.widen(&mut parts, region);
    let yards = Yards::build(
        &parts,
        region,
        osm,
        &yards::Around {
            net: &net,
            houses: &houses,
            decks: &decks,
            woods: &woods,
            station: station.as_ref(),
            greens: ask.plan.greens,
        },
    );
    yards.plant(&mut parts);
    woods.lay(&mut parts, region);
    ground::pave_fronts(&net, osm, &mut parts);
    let mut squares: Vec<_> = region
        .blocks()
        .map(|id| Region::one(id).rect())
        .zip(&mut parts)
        .collect();
    let waters = canals.take(&mut squares, &mouths);
    let beds = Beds::find(osm, region);
    let art = StreetArt::build(&net, &houses, &yards, &terrain);
    clock.lap("yards and parks");

    let scene = props::Scene {
        net: &net,
        osm,
        parts: &parts,
        region,
        houses: &houses,
        decks: &decks,
        terrain: &terrain,
        plan: &plan,
        median: &median,
        lanes: &lanes,
        yards: &yards,
        woods: &woods,
        greens: ask.plan.greens,
        canopy: canopy.as_ref(),
    };
    let set = props::place(&scene, station.as_ref());
    let (mut props, wires) = (set.props, set.wires);
    let roofed: Vec<_> = ask.rails.map_or_else(Vec::new, |r| {
        let halls = osm.areas.iter().filter(|a| r.halls.contains(&a.id));
        halls.map(|a| &a.rings).collect()
    });
    // Nothing grows on the tracks or under a station, nor stands inside what the map has no kerb for.
    for (id, list) in &mut props {
        let (x, z) = dc_world::BlockId { x: id.0, z: id.1 }.origin();
        list.retain(|prop| {
            let at = [x + prop.position[0], z + prop.position[2]].map(f64::from);
            let green = matches!(prop.kind, PropKind::Tree | PropKind::Grove | PropKind::Bush);
            // The wall of the airport can take the sidewalk of a street.
            let past_the_wall =
                prop.kind == PropKind::StreetLight && venue.as_ref().is_some_and(|v| v.holds(at));
            !(canals.holds(at) && !decks.covers(at, 0.6)
                || green && rails.on_bed(at, 1.6)
                || green && roofed.iter().any(|r| crate::geo::inside(at, r))
                || past_the_wall
                || power.stands_on(at)
                || masts.stands_on(at)
                || roadside.stands_on(at, if green { 1.0 } else { 0.3 })
                || stayed::stands_on(at)
                || quercia::stands_on(at)
                || watch_towers::stands_on(at)
                || anhembi::stands_on(at))
        });
    }
    roadside.furnish(&mut props);
    clock.lap("crossings and props");
    let mut life = life::build(&scene, station.as_ref(), &mut props);
    clock.lap("who stays in the streets");
    let border = Border::find(&border::Around {
        region,
        parts: &parts,
        houses: &houses,
        decks: &decks,
    });
    border.warn(&terrain, &mut props);
    clock.lap("where the map ends");
    let guides = Guides::find(&scene, &props);
    let walks = walks::build(&scene, &partition.road, &props, &life, &|p| {
        power.stands_on(p)
    });
    let mut places = atlas::build(&atlas::Scene {
        osm,
        region,
        streets: &streets,
        metro: &metro,
        props: &props,
    });
    if let Some(venue) = &venue {
        venue.mark(region, &mut places);
    }
    if let Some(samba) = &samba {
        samba.mark(&mut places);
    }
    let railway = tracks.lay(region, &terrain, &decks, &houses);
    let bare = Railways::default();
    let railways = ask.rails.unwrap_or(&bare);
    let stations = Stations::build(osm, &tracks, railways, region, &terrain, &decks);
    let pitches = if ask.pitches {
        Pitches::find(osm, &net, &terrain)
    } else {
        Pitches::default()
    };
    let graves = Graves::build(osm, region, &net, &houses, &terrain, &props);
    clock.lap("walks");

    let built = venue.as_ref().map(|v| (v, v.build(&terrain)));
    let stand = samba.as_ref().map(|s| (s, s.build(&terrain)));
    let blocks: Vec<_> = region.blocks().collect();
    let made: Vec<(Block, Block)> = blocks
        .par_iter()
        .zip(&parts)
        .zip(&waters)
        .map(|((id, part), water)| {
            let bounds = Region::one(*id).rect();
            let mine = by_block.get(&(id.x, id.z)).map_or(&[][..], Vec::as_slice);
            let mut full = BlockBuilder::new(*id);
            ground::build(&mut full, part, &paving, &mouths, &bounds, &terrain);
            canals.emit(water, &bounds, &terrain, &decks, true, &mut full);
            for deck in &decks.list {
                deck.emit(land, &paving, &mut full, &bounds, &terrain, true);
            }
            for i in mine {
                houses.emit(*i, &net, &terrain, &mut full);
            }
            landmarks::grounds(&houses.bodies, &terrain, &bounds, true, &mut full);
            yards.emit(*id, &terrain, &mut full);
            beds.emit(*id, &terrain, &mut full);
            art.emit(*id, &terrain, &mut full);
            graves.emit(*id, &mut full);
            pitches.emit(*id, &terrain, &mut full);
            woods.emit(*id, &mut full);
            if let Some(canopy) = &canopy {
                canopy.emit(*id, &terrain, true, &mut full);
            }
            let station = station.as_ref().filter(|_| at == Some(*id));
            if let Some(station) = station {
                station.emit(&terrain, true, &mut full);
            }
            wires.emit(*id, &mut full);
            railway.emit(*id, &terrain, &mut full);
            stations.emit(*id, &tracks, &terrain, &decks, true, &mut full);
            border.emit(*id, &terrain, &decks, &mut full);
            barriers.emit(*id, &terrain, true, &mut full);
            rails.emit(*id, &net, true, &mut full);
            power.emit(*id, true, &mut full);
            masts.emit(*id, &shops, true, &mut full);
            boards.emit(*id, &mut full);
            roadside.emit(*id, true, &mut full);
            guides.emit(*id, &mut full);
            if let Some(stayed) = &stayed {
                stayed.emit(*id, true, &mut full);
            }
            if let Some(quercia) = &quercia {
                quercia.emit(*id, true, &mut full);
            }
            if let Some(towers) = &towers {
                towers.emit(*id, true, &mut full);
            }
            if let Some(anhembi) = &anhembi {
                anhembi.emit(*id, true, &mut full);
            }
            markings::paint(
                &mut full,
                &plan.within(&bounds, Bed::Road),
                &part.cycle_road,
                &part.road,
                &bounds,
                &terrain,
            );
            markings::paint_track(
                &mut full,
                &plan.within(&bounds, Bed::Track),
                &part.cycle,
                &bounds,
                &terrain,
            );
            let on_decks = plan.within(&bounds, Bed::Deck);
            for deck in &decks.list {
                deck.paint(&mut full, &on_decks, &bounds);
            }
            full.props = props.get(&(id.x, id.z)).cloned().unwrap_or_default();
            if let Some((venue, built)) = built.as_ref().filter(|b| b.0.has(*id)) {
                venue.emit(*id, &terrain, &mut full);
                built.emit(*id, &mut full);
            }
            let stand = stand.as_ref().filter(|s| s.0.has(*id));
            if let Some((samba, built)) = stand {
                samba.emit(*id, &terrain, true, &mut full);
                built.emit(*id, &mut full);
            }
            let mut distant = BlockBuilder::new(*id);
            // The city at night is lit from these, near and far alike.
            distant.props = full
                .props
                .iter()
                .filter(|p| p.kind.is_light())
                .copied()
                .collect();
            match &built {
                Some((venue, built)) if venue.has(*id) => {
                    venue.emit_far(*id, part, &terrain, &mut distant);
                    built.emit_far(*id, &mut distant);
                }
                _ => match stand {
                    Some((samba, built)) => {
                        let hole = samba.hole(*id, water);
                        far::ground(&mut distant, part, &hole, &bounds, &terrain);
                        samba.emit(*id, &terrain, false, &mut distant);
                        built.emit_far(*id, &mut distant);
                    }
                    None => far::ground(&mut distant, part, water, &bounds, &terrain),
                },
            }
            canals.emit(water, &bounds, &terrain, &decks, false, &mut distant);
            if let Some(canopy) = &canopy {
                canopy.emit(*id, &terrain, false, &mut distant);
            }
            for deck in &decks.list {
                deck.emit(land, &paving, &mut distant, &bounds, &terrain, false);
            }
            for i in mine {
                houses.emit_far(*i, &net, &terrain, &mut distant);
            }
            landmarks::grounds(&houses.bodies, &terrain, &bounds, false, &mut distant);
            if let Some(station) = station {
                station.emit(&terrain, false, &mut distant);
            }
            barriers.emit(*id, &terrain, false, &mut distant);
            rails.emit(*id, &net, false, &mut distant);
            power.emit(*id, false, &mut distant);
            masts.emit(*id, &shops, false, &mut distant);
            roadside.emit(*id, false, &mut distant);
            if let Some(stayed) = &stayed {
                stayed.emit(*id, false, &mut distant);
            }
            if let Some(quercia) = &quercia {
                quercia.emit(*id, false, &mut distant);
            }
            if let Some(towers) = &towers {
                towers.emit(*id, false, &mut distant);
            }
            if let Some(anhembi) = &anhembi {
                anhembi.emit(*id, false, &mut distant);
            }
            railway.emit_far(*id, &terrain, &mut distant);
            stations.emit(*id, &tracks, &terrain, &decks, false, &mut distant);
            let (mut full, mut distant) = (full.finish(), distant.finish());
            full.snap();
            distant.snap();
            (full, distant)
        })
        .collect();
    let (mut full, mut far): (Vec<_>, Vec<_>) = made.into_iter().unzip();
    let tidied = tidy(&streets, &mut full, &mut far, &mut life);
    let beyond: Vec<Block> = outer
        .par_iter()
        .map(|(id, part)| {
            let bounds = Region::one(*id).rect();
            let mut distant = BlockBuilder::new(*id);
            far::ground(&mut distant, part, &Vec::new(), &bounds, &terrain);
            if let Some(canopy) = &canopy {
                canopy.emit(*id, &terrain, false, &mut distant);
            }
            for deck in &decks.list {
                deck.emit(land, &paving, &mut distant, &bounds, &terrain, false);
            }
            for i in by_block.get(&(id.x, id.z)).into_iter().flatten() {
                houses.emit_far(*i, &net, &terrain, &mut distant);
            }
            distant.finish()
        })
        .collect();
    clock.lap("blocks");

    let mut spawns = graph::spawns(ask.spawns, &net, &terrain)?;
    spawns.extend(venue.iter().filter_map(|v| v.spawn()));
    clock.lap("street graph");

    let mut areas: BTreeMap<&'static str, f64> = BTreeMap::new();
    for (layer, shapes) in partition.layers() {
        *areas.entry(surface_name(layer.surface())).or_default() += crate::poly::area(shapes);
    }
    let mut credits = vec![
        "© colaboradores do OpenStreetMap (ODbL)".to_owned(),
        "Relevo: Copernicus DEM GLO-30. © DLR e.V. 2010-2014 e © Airbus Defence and Space GmbH 2014-2018, fornecido no âmbito do Copernicus pela União Europeia e pela ESA; todos os direitos reservados".to_owned(),
    ];
    if let Some(venue) = &venue {
        credits.extend(venue.credits().iter().map(|c| (*c).to_owned()));
    }
    if ask.relief.is_some() {
        credits.push("Chão, copas e alturas: levantamento a laser da Prefeitura de São Paulo, 2017 (GeoSampa, GPL-3.0)".to_owned());
    }
    let mut others: Vec<_> = venue.iter().flat_map(|v| v.files(&terrain)).collect();
    let runs = trains::runs(&tracks, osm, region, &terrain, &decks);
    if !runs.is_empty() {
        others.push(trains::file(&runs));
    }
    Ok(Made::World(Box::new(World {
        manifest: Manifest {
            name: ask.name.to_owned(),
            attribution: credits,
            origin_lat: projection.lat0,
            origin_lon: projection.lon0,
            base_altitude_m: base as f32,
            kerbs: Kerbs::Centre,
            blocks: blocks.iter().map(|b| [b.x, b.z]).collect(),
            beyond: outer.iter().map(|(b, _)| [b.x, b.z]).collect(),
            spawns,
        },
        streets,
        walks,
        life,
        names: set.names,
        places,
        full,
        far,
        beyond,
        notes: Notes {
            gain: recovery.gain,
            shrunk: [shrunk.kept, shrunk.dropped],
            bodies: houses.bodies.len(),
            typologies: houses.typologies(),
            tally: houses.tally,
            areas,
            decks: decks.list.len(),
            dug,
            bumps,
            step,
            flattened: net
                .flattened
                .iter()
                .map(|i| {
                    let e = &net.edges[*i];
                    let [x, z] = e.at(e.length() / 2.0).0;
                    format!("{} ({x:.0}, {z:.0})", e.name)
                })
                .collect(),
            zebras: plan.zebras.len(),
            fences_m: yards.length(),
            closed_m: border.length(),
            plates: set.plates,
            signs: set.signs,
            painted: [plan.words, plan.arrows],
            spans: wires.spans,
            tidied,
            tracks: railway.length,
            gantries: railway.gantries,
            stations: stations.count(),
            graves: graves.count(),
            paintings: art.count(),
            pitches: pitches.count(),
            roadside: roadside.count,
            table: stock.tally.table(&shops),
            missing: markets.missing,
            stands,
            metro,
            guides: guides.count(),
            steps: Vec::new(),
        },
        others,
    })))
}

pub fn surface_name(s: Surface) -> &'static str {
    match s {
        Surface::Asphalt => "asphalt",
        Surface::Cobble => "cobble",
        Surface::Sidewalk => "sidewalk",
        Surface::Kerb => "kerb",
        Surface::Lot => "lot",
        Surface::Grass => "grass",
        Surface::Water => "water",
        Surface::Marking => "marking",
        Surface::Facade => "facade",
        Surface::Roof => "roof",
        Surface::Concrete => "concrete",
        Surface::Trim => "trim",
        Surface::Bars => "bars",
        Surface::Wire => "wire",
        Surface::Venue => "venue",
    }
}

/// Every file of the output with its bytes, in a fixed order.
pub fn files(world: &World) -> Result<Vec<(String, Vec<u8>)>> {
    let mut out = vec![
        (
            "world.toml".to_owned(),
            world.manifest.to_toml()?.into_bytes(),
        ),
        ("streets.bin".to_owned(), world.streets.encode()),
        ("walks.bin".to_owned(), world.walks.encode()),
        ("life.bin".to_owned(), world.life.encode()),
        ("names.bin".to_owned(), world.names.encode()),
        (
            "fixtures.bin".to_owned(),
            Fixtures::of(&world.full).encode(),
        ),
        (
            "places.toml".to_owned(),
            world
                .places
                .to_toml()
                .map_err(ImportError::Places)?
                .into_bytes(),
        ),
    ];
    for (folder, blocks) in [
        ("blocks", &world.full),
        ("far", &world.far),
        ("far", &world.beyond),
    ] {
        let bytes: Vec<_> = blocks
            .par_iter()
            .map(|b| (format!("{folder}/{}.dcb", b.id.name()), b.encode()))
            .collect();
        out.extend(bytes);
    }
    out.extend(world.others.iter().cloned());
    Ok(out)
}

pub fn write(files: &[(String, Vec<u8>)], out: &Path) -> Result<()> {
    for folder in ["blocks", "far"] {
        let path = out.join(folder);
        std::fs::create_dir_all(&path).map_err(ImportError::io(&path))?;
    }
    files.par_iter().try_for_each(|(name, bytes)| {
        let path = out.join(name);
        std::fs::write(&path, bytes).map_err(ImportError::io(&path))
    })
}

/// Compares with what is on disk: the files that differ or are missing.
pub fn differences(files: &[(String, Vec<u8>)], out: &Path) -> Vec<String> {
    files
        .par_iter()
        .filter(|(name, bytes)| std::fs::read(out.join(name)).ok().as_deref() != Some(bytes))
        .map(|(name, _)| name.clone())
        .collect()
}

fn triangles(b: &Block) -> usize {
    b.meshes.iter().map(|m| m.indices.len() / 3).sum()
}

pub fn summary(world: &World, files: &[(String, Vec<u8>)]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    let n = &world.notes;
    let count = |blocks: &[Block]| {
        let mut t: Vec<usize> = blocks.iter().map(triangles).collect();
        t.sort_unstable();
        let pick = |i: usize| t.get(i).copied().unwrap_or(0);
        (
            t.iter().sum::<usize>(),
            pick(t.len() / 2),
            pick(t.len().saturating_sub(1)),
        )
    };
    let _ = writeln!(
        s,
        "blocks: {}, and {} around them seen from afar; {:.0} m of street and {:.0} m of lots closed at the edge",
        world.full.len(),
        world.beyond.len(),
        world.notes.closed_m[0],
        world.notes.closed_m[1],
    );
    for (what, blocks) in [
        ("full", &world.full),
        ("far", &world.far),
        ("beyond", &world.beyond),
    ] {
        let (sum, median, worst) = count(blocks);
        let _ = writeln!(
            s,
            "{what}: {sum} triangles, median {median}, worst {worst} per block"
        );
    }
    let mut by_surface: BTreeMap<&str, usize> = BTreeMap::new();
    let mut solid: BTreeMap<&str, usize> = BTreeMap::new();
    let mut props: BTreeMap<String, usize> = BTreeMap::new();
    for b in &world.full {
        for m in &b.meshes {
            *by_surface.entry(surface_name(m.surface)).or_default() += m.indices.len() / 3;
        }
        for c in &b.colliders {
            *solid.entry(surface_name(c.surface)).or_default() += c.indices.len() / 3;
        }
        for p in &b.props {
            *props.entry(format!("{:?}", p.kind)).or_default() += 1;
        }
    }
    let _ = writeln!(s, "drawn triangles: {by_surface:?}");
    let _ = writeln!(s, "solid triangles: {solid:?}");
    let _ = writeln!(s, "props: {props:?}; {} zebra crossings", n.zebras);
    let _ = writeln!(s, "newsstands: {:?}", n.stands);
    let doors: Vec<String> = n
        .metro
        .iter()
        .map(|e| {
            let what = if e.stairs { "stairs" } else { "board" };
            format!("{} ({:.0}, {:.0}) {what}", e.station, e.at[0], e.at[1])
        })
        .collect();
    let _ = writeln!(s, "metro entrances: {}", doors.join(", "));
    let _ = writeln!(s, "posts that show visitors the way: {}", n.guides);
    let shown: Vec<&str> = world
        .places
        .places
        .iter()
        .map(|p| p.name.as_str())
        .collect();
    let _ = writeln!(
        s,
        "on the big map: {} places, {} triangles of outlines: {}",
        shown.len(),
        world
            .places
            .outlines
            .iter()
            .map(|o| o.corners.len() / 3)
            .sum::<usize>(),
        shown.join(", ")
    );
    let signs: Vec<String> = n
        .signs
        .iter()
        .map(|(face, [asked, stand])| format!("{face:?} {stand} of {asked}"))
        .collect();
    let mut a_block: Vec<usize> = world
        .full
        .iter()
        .map(|b| {
            let signs = b.props.iter().filter(|p| p.kind == PropKind::Sign);
            signs.count()
        })
        .collect();
    a_block.sort_unstable();
    let _ = writeln!(
        s,
        "signs: {}; median {} and at most {} in a block; {} stop words and {} arrows painted",
        signs.join(", "),
        a_block.get(a_block.len() / 2).unwrap_or(&0),
        a_block.last().unwrap_or(&0),
        n.painted[0],
        n.painted[1]
    );
    let _ = writeln!(
        s,
        "corners: {} posts with {} names; every name shown at {} of {} junctions",
        n.plates.posts,
        world.names.texts().len(),
        n.plates.complete,
        n.plates.junctions
    );
    let km = |v: f64| v / 1000.0;
    let length: f64 = world
        .streets
        .streets
        .iter()
        .flat_map(|e| e.points.windows(2))
        .map(|w| f64::from((w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2])))
        .sum();
    let _ = writeln!(
        s,
        "streets: {} stretches, {:.1} km",
        world.streets.streets.len(),
        km(length)
    );
    let paths: f64 = world
        .walks
        .walks
        .iter()
        .flat_map(|w| w.points.windows(2))
        .map(|w| f64::from((w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2])))
        .sum();
    let _ = writeln!(
        s,
        "walks: {} lines, {:.1} km; {} crossings, {} with lights",
        world.walks.walks.len(),
        km(paths),
        world.walks.crossings.len(),
        world
            .walks
            .crossings
            .iter()
            .filter(|c| c.cars.is_some())
            .count()
    );
    let _ = writeln!(
        s,
        "buildings: {} volumes, {} cut by the street, {} dropped, {} with guessed height",
        n.bodies, n.tally.cut, n.tally.dropped, n.tally.guessed
    );
    let mut sorts: Vec<_> = n.typologies.iter().collect();
    sorts.sort_by_key(|(id, many)| (std::cmp::Reverse(**many), **id));
    let sorts: Vec<String> = sorts.iter().map(|(id, n)| format!("{id} {n}")).collect();
    let _ = writeln!(s, "typologies: {}", sorts.join(", "));
    println!(
        "shrunk:  {} buildings kept between the places, {} gone",
        n.shrunk[0], n.shrunk[1]
    );
    let fronts: usize = world
        .full
        .iter()
        .flat_map(|b| b.meshes.iter().filter(|m| m.surface == Surface::Facade))
        .map(|m| {
            let corners = m
                .indices
                .iter()
                .filter(|i| m.colors[**i as usize][1] & buildings::SHOP != 0);
            corners.count() / 6
        })
        .sum();
    let _ = writeln!(s, "shop fronts: {fronts}");
    s.push_str(&n.table);
    let _ = writeln!(
        s,
        "streets of shops.toml not on this map: {}",
        n.missing.join(", ")
    );
    let _ = writeln!(
        s,
        "yards: {:.1} km of walls and railings; {} spans of cables; {} pieces of wall opened over the streets, {} misplaced things and {} people removed",
        km(n.fences_m),
        n.spans,
        n.tidied.triangles,
        n.tidied.props,
        n.tidied.people
    );
    let _ = writeln!(
        s,
        "bridges: {} decks, {} m of street lowered under them; at street level instead: {}",
        n.decks,
        n.dug,
        n.flattened.join(", ")
    );
    let _ = writeln!(
        s,
        "railways: {:.1} km on the ground, {:.1} km on viaducts, {} portals, {} platforms, {} roofs; {} tombs; {} paintings on walls, {} pitches, {} flights of steps",
        km(n.tracks[0]),
        km(n.tracks[1]),
        n.gantries,
        n.stations[0],
        n.stations[1],
        n.graves,
        n.paintings,
        n.pitches[0],
        n.pitches[1]
    );
    let _ = writeln!(
        s,
        "bumps in the streets: {} before the ironing, {} after; {:.2} m made up for at the borders",
        n.bumps.0, n.bumps.1, n.step
    );
    let r = &n.roadside;
    let _ = writeln!(
        s,
        "beside the roads: {} flights of stairs, {} footbridges, {} roofs, {} tolls, {} masts",
        r.stairs, r.footbridges, r.roofs, r.tolls, r.masts
    );
    let areas: Vec<String> = n
        .areas
        .iter()
        .map(|(k, v)| format!("{k} {:.3}", v / 1e6))
        .collect();
    let _ = writeln!(s, "areas (km2): {}", areas.join(", "));
    let _ = writeln!(
        s,
        "building height seen by the radar: {:.0} %",
        n.gain * 100.0
    );
    let total: usize = files.iter().map(|(_, b)| b.len()).sum();
    let _ = writeln!(
        s,
        "output: {} files, {:.1} MB",
        files.len(),
        total as f64 / 1e6
    );
    let steps: Vec<String> = n.steps.iter().map(|(k, v)| format!("{k} {v:.1}")).collect();
    let _ = writeln!(s, "seconds: {}", steps.join(", "));
    s
}
