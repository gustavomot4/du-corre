//! `race.json`: what a race needs to know of the track, read by
//! `tracks/interlagos_track.gd`. Metres and radians of the world.

use std::fmt::Write;

use super::pits;
use super::relief::on_track;
use super::survey::Survey;
use crate::geo::yaw_of;
use crate::terrain::Terrain;

pub const FILE: &str = "race.json";

/// Where the first two parts of the lap end, from the start of the measure. Not
/// published: a guess from the usual times of each part.
const SECTORS_M: [f64; 2] = [1190.0, 3185.0];
/// A car on its place of the grid stands behind the painted line.
const BEHIND_LINE_M: f64 = 2.6;

fn list(items: impl Iterator<Item = Vec<f64>>) -> String {
    let rows: Vec<String> = items
        .map(|v| {
            let v: Vec<String> = v.iter().map(|x| format!("{x:.3}")).collect();
            format!("[{}]", v.join(","))
        })
        .collect();
    format!("[{}]", rows.join(","))
}

pub fn json(survey: &Survey, terrain: &Terrain) -> String {
    let (track, pit) = (&survey.track, &survey.pit);
    let place = |s: f64, lat: f64| {
        let [x, z] = track.point(s, lat);
        let yaw = f64::from(yaw_of(track.at(s).ahead));
        vec![x, on_track(track, s, lat), z, yaw]
    };
    // A place on the ground of the pits.
    let stop = |s: f64, lat: f64| {
        let p = track.point(s, lat);
        let yaw = f64::from(yaw_of(track.at(s).ahead));
        vec![p[0], terrain.height(p), p[1], yaw]
    };
    let line = list(
        track
            .stations
            .iter()
            .map(|p| vec![p.at[0], p.y, p.at[1], p.half, p.racing, p.bank]),
    );
    let grid = list(
        super::ground::grid(survey)
            .into_iter()
            .map(|(s, lat)| place(s - BEHIND_LINE_M, lat)),
    );
    let lane = list(
        pit.stations
            .iter()
            .map(|p| vec![p.at[0], terrain.height(p.at), p.at[1], p.half]),
    );
    let boxes = list(pits::doors(track).map(|s| stop(s, -20.9)));
    let [first, last] = pits::garages(track);
    let along_pit = |s: f64, lat: f64| pit.beside(track.point(s, lat)).map_or(0.0, |b| b.s);
    let corners: Vec<String> = super::things::CORNERS
        .iter()
        .map(|(s, _, name)| format!("{{\"name\":\"{name}\",\"at\":{s:.1}}}"))
        .collect();
    let mut out = String::new();
    let _ = write!(
        out,
        "{{\"name\":\"Interlagos\",\"length\":{:.3},\"start\":{:.3},\"finish\":{:.3},\
         \"sectors\":[{:.1},{:.1}],\"line\":{line},\"grid\":{grid},\
         \"pit\":{{\"lane\":{lane},\"boxes\":{boxes},\"slow_from\":{:.1},\"slow_to\":{:.1},\"limit_kmh\":60}},\
         \"corners\":[{}]}}",
        track.length,
        survey.paint.start,
        survey.paint.finish,
        SECTORS_M[0],
        SECTORS_M[1],
        along_pit(first - 66.0, -14.6),
        along_pit(last + 4.0, -16.3),
        corners.join(","),
    );
    out
}
