//! Finds the drives: where the jobs of the day are picked up and dropped, and
//! which streets tonight's race takes.

use std::ops::Range;

use dc_world::{Drive, Reach, Roads, Stop};

use crate::career::Career;
use crate::chance::pick;
use crate::delivery::{Cargo, DeliveryOffer, Trip};
use crate::race::{RaceOffer, Rival};

/// Pickups are this far to drive, m.
const PICKUP_M: Range<f32> = 90.0..650.0;
/// One delivery of each length, m.
const DELIVERY_M: [Range<f32>; 3] = [650.0..1_100.0, 1_100.0..1_800.0, 1_800.0..2_900.0];
/// A race starts close by and goes this far, m.
const MEET_M: Range<f32> = 60.0..900.0;
/// Races leave from a street this close to where the cars meet, m.
const NEAR_MEETING_M: f32 = 260.0;
/// Where to look when nowhere that close will do.
const MEET_FAR_M: Range<f32> = 60.0..2_600.0;
const RACE_M: Range<f32> = 1_300.0..2_400.0;
/// Street needed after the finish, m.
const RUN_OFF_M: f32 = 160.0;
/// The rival leaves its side of the start for the lane between these, m.
const MERGE_M: Range<f32> = 30.0..120.0;
/// Two cars start side by side only where they fit, m.
const TWO_CARS_M: f32 = 6.4;
/// How many ways are compared to find one worth racing on.
const TRIES: usize = 24;
/// The start is this far before the end of a stretch at least, so nobody
/// begins in a corner. Checked along the drive, m.
const STRAIGHT_START_M: f32 = 45.0;

/// Room for the cars of a race that starts anywhere, m.
const STREET_M: f32 = 7.0;

/// The streets of a race.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    pub start: Stop,
    pub finish: Stop,
    pub drive: Drive,
    /// Where the street goes after the finish, to slow down in.
    pub run_off: Vec<[f32; 3]>,
}

/// Where the two cars stand before the start, facing `heading` (x, z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub player: [f32; 3],
    pub rival: [f32; 3],
    pub heading: [f32; 2],
}

impl Course {
    /// A race along `points`, with the finish `length_m` after the first one. `name`
    /// gives the street at a place, (x, z).
    pub fn along(
        points: &[[f32; 3]],
        length_m: f32,
        name: impl Fn([f32; 2]) -> String,
    ) -> Option<Self> {
        let mut gone = 0.0;
        let last = points.windows(2).position(|pair| {
            gone += (pair[1][0] - pair[0][0]).hypot(pair[1][2] - pair[0][2]);
            gone >= length_m
        })? + 1;
        let (raced, run_off) = (&points[..=last], &points[last..]);
        let stop = |at: [f32; 3], heading: [f32; 2]| Stop {
            street: name([at[0], at[2]]),
            at,
            heading,
            width_m: STREET_M,
            stretch: 0,
            backwards: false,
        };
        Some(Self {
            start: stop(raced[0], way(raced[0], raced[1])),
            finish: stop(raced[last], way(raced[last - 1], raced[last])),
            drive: Drive {
                points: raced.to_vec(),
                length_m: gone,
                width_m: STREET_M,
            },
            run_off: run_off.to_vec(),
        })
    }

    /// Side by side, the rival on the left.
    pub fn grid(&self) -> Grid {
        let start = self.drive.points.first().copied().unwrap_or(self.start.at);
        let heading = match self.drive.points.get(1) {
            Some(next) => way(start, *next),
            None => self.start.heading,
        };
        let aside = self.half_gap();
        Grid {
            player: shift(start, heading, aside),
            rival: shift(start, heading, -aside),
            heading,
        }
    }

    /// The rival's line: from its place on the grid into the lane once the cars
    /// have had time to spread out, and on past the finish.
    pub fn rival_way(&self) -> Vec<[f32; 3]> {
        let mut out: Vec<[f32; 3]> = Vec::new();
        let mut gone = 0.0;
        for pair in self.drive.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let long = (b[0] - a[0]).hypot(b[2] - a[2]);
            let ahead = way(a, b);
            let pieces = if gone < MERGE_M.end {
                (long / 4.0).ceil().max(1.0) as usize
            } else {
                1
            };
            for piece in 0..pieces {
                let t = piece as f32 / pieces as f32;
                let at = [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
                let done = gone + long * t;
                let share =
                    ((done - MERGE_M.start) / (MERGE_M.end - MERGE_M.start)).clamp(0.0, 1.0);
                let kept = 1.0 - share * share * (3.0 - 2.0 * share);
                out.push(shift(at, ahead, -self.half_gap() * kept));
            }
            gone += long;
        }
        out.extend(self.drive.points.last());
        out.extend(self.run_off.iter().skip(1));
        out
    }

    fn half_gap(&self) -> f32 {
        (self.start.width_m * 0.25).min(2.0)
    }
}

/// `at` moved to the right of `heading`.
fn shift(at: [f32; 3], heading: [f32; 2], right: f32) -> [f32; 3] {
    [
        at[0] - heading[1] * right,
        at[1],
        at[2] + heading[0] * right,
    ]
}

fn way(a: [f32; 3], b: [f32; 3]) -> [f32; 2] {
    let d = [b[0] - a[0], b[2] - a[2]];
    let long = d[0].hypot(d[1]).max(1e-6);
    [d[0] / long, d[1] / long]
}

/// The places in a map where something can be picked up or dropped.
#[derive(Debug, Clone, Default)]
pub struct Dispatch {
    stops: Vec<Stop>,
}

impl Dispatch {
    pub fn new(graph: &Roads) -> Self {
        Self {
            stops: graph.stops(),
        }
    }

    /// Up to three deliveries for a car at `from` facing `heading` (x, z), from
    /// the shortest to the longest.
    pub fn deliveries(
        &self,
        graph: &Roads,
        career: &Career,
        cargos: &[Cargo],
        from: [f32; 2],
        heading: [f32; 2],
    ) -> Vec<DeliveryOffer> {
        let Some(here) = graph.reach(from, heading) else {
            return Vec::new();
        };
        let near = self.within(&here, &PICKUP_M);
        let mut trips: Vec<Trip> = Vec::new();
        for (index, length) in DELIVERY_M.iter().enumerate() {
            let keys = |what| [what, career.luck_key(), index as u64];
            // Not the same corner twice while there is choice.
            let fresh: Vec<_> = near
                .iter()
                .filter(|(s, _)| trips.iter().all(|t| t.pickup.street != s.street))
                .collect();
            let choice = if fresh.is_empty() {
                near.iter().collect()
            } else {
                fresh
            };
            let Some((pickup, _)) = choice.get(pick(&keys(11), choice.len())) else {
                break;
            };
            let Some(there) = graph.reach([pickup.at[0], pickup.at[2]], pickup.heading) else {
                break;
            };
            let far: Vec<_> = self
                .within(&there, length)
                .into_iter()
                .filter(|(s, _)| s.street != pickup.street)
                .collect();
            if let Some((drop, length_m)) = far.get(pick(&keys(12), far.len())) {
                trips.push(Trip {
                    pickup: (*pickup).clone(),
                    drop: (*drop).clone(),
                    length_m: *length_m,
                });
            }
        }
        career.deliveries_for(trips, cargos)
    }

    /// The races on offer tonight. They leave from around `meeting`, x and z,
    /// if there is such a place.
    #[allow(clippy::too_many_arguments)]
    pub fn races(
        &self,
        graph: &Roads,
        career: &Career,
        rivals: &[Rival],
        from: [f32; 2],
        heading: [f32; 2],
        meeting: Option<[f32; 2]>,
    ) -> Vec<RaceOffer> {
        let Some(here) = graph.reach(from, heading) else {
            return Vec::new();
        };
        let starts = |range| -> Vec<&Stop> {
            self.within(&here, range)
                .into_iter()
                .map(|(stop, _)| stop)
                .filter(|stop| stop.width_m >= TWO_CARS_M)
                .collect()
        };
        let by_the_meeting = |[x, z]: [f32; 2]| -> Vec<&Stop> {
            let mut all = starts(&(0.0..f32::INFINITY));
            all.retain(|s| (s.at[0] - x).hypot(s.at[2] - z) < NEAR_MEETING_M);
            all
        };
        let near = meeting
            .map(by_the_meeting)
            .filter(|all| !all.is_empty())
            .unwrap_or_else(|| starts(&MEET_M));
        career
            .rivals(rivals)
            .into_iter()
            .enumerate()
            .filter_map(|(index, rival)| {
                let keys = [career.luck_key(), index as u64];
                let course = self
                    .course(graph, &near, keys)
                    .or_else(|| self.course(graph, &starts(&MEET_FAR_M), keys))?;
                Some(career.race_with(rival, course))
            })
            .collect()
    }

    /// The widest of a few ways out of a few places: avenues make better races
    /// than back streets.
    fn course(&self, graph: &Roads, starts: &[&Stop], keys: [u64; 2]) -> Option<Course> {
        let mut best: Option<Course> = None;
        for round in 0..3_u64 {
            let start = *starts.get(pick(&[21, keys[0], keys[1], round], starts.len()))?;
            let Some(reach) = graph.reach([start.at[0], start.at[2]], start.heading) else {
                continue;
            };
            let ends = self.within(&reach, &RACE_M);
            for attempt in 0..TRIES as u64 {
                let Some((finish, _)) =
                    ends.get(pick(&[22, keys[0], keys[1], round, attempt], ends.len()))
                else {
                    break;
                };
                let Some(drive) = reach.drive_to(finish) else {
                    continue;
                };
                if !starts_straight(&drive)
                    || best
                        .as_ref()
                        .is_some_and(|b| b.drive.width_m >= drive.width_m)
                {
                    continue;
                }
                best = Some(Course {
                    start: start.clone(),
                    finish: (*finish).clone(),
                    drive,
                    run_off: graph.onward(finish, RUN_OFF_M),
                });
            }
        }
        best
    }

    /// Stops whose drive is of the wanted length, m, with that length.
    fn within(&self, reach: &Reach<'_>, wanted: &Range<f32>) -> Vec<(&Stop, f32)> {
        self.stops
            .iter()
            .filter_map(|stop| Some((stop, reach.length_to(stop)?)))
            .filter(|(_, length)| wanted.contains(length))
            .collect()
    }
}

fn starts_straight(drive: &Drive) -> bool {
    let (Some(first), Some(second)) = (drive.points.first(), drive.points.get(1)) else {
        return false;
    };
    let ahead = way(*first, *second);
    let mut gone = 0.0;
    for pair in drive.points.windows(2) {
        let here = way(pair[0], pair[1]);
        if ahead[0] * here[0] + ahead[1] * here[1] < 0.98 {
            return false;
        }
        gone += (pair[1][0] - pair[0][0]).hypot(pair[1][2] - pair[0][2]);
        if gone >= STRAIGHT_START_M {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use dc_world::{Street, StreetClass, StreetGraph};

    /// A grid of two-way streets, 120 m apart, with one avenue across it.
    fn grid(size: u32) -> Roads {
        let node = |x: u32, z: u32| z * size + x;
        let mut streets = Vec::new();
        for z in 0..size {
            for x in 0..size {
                let here = [x as f32 * 120.0, 0.0, z as f32 * 120.0];
                let ways = [
                    (
                        x + 1 < size,
                        node(x + 1, z),
                        [120.0, 0.0],
                        format!("Rua {z}"),
                    ),
                    (
                        z + 1 < size,
                        node(x, z + 1),
                        [0.0, 120.0],
                        format!("Travessa {x}"),
                    ),
                ];
                for (exists, end, step, name) in ways {
                    if !exists {
                        continue;
                    }
                    let avenue = name == "Rua 4";
                    streets.push(Street {
                        name: if avenue { "Avenida".to_owned() } else { name },
                        class: if avenue {
                            StreetClass::Primary
                        } else {
                            StreetClass::Residential
                        },
                        width_m: if avenue { 20.0 } else { 9.0 },
                        one_way: false,
                        bus_lane: false,
                        start_node: node(x, z),
                        end_node: end,
                        points: vec![here, [here[0] + step[0], 0.0, here[2] + step[1]]],
                    });
                }
            }
        }
        StreetGraph { streets }.into()
    }

    #[test]
    fn three_jobs_of_growing_length_that_stay_put_until_one_is_done() {
        let graph = grid(20);
        let dispatch = Dispatch::new(&graph);
        let cargos = Cargo::shipped().unwrap_or_else(|e| panic!("{e}"));
        let mut career = Career::default();
        let look = |career: &Career| {
            dispatch.deliveries(&graph, career, &cargos, [1_000.0, 960.0], [1.0, 0.0])
        };
        let offers = look(&career);
        assert_eq!(offers.len(), 3);
        for (offer, wanted) in offers.iter().zip(&DELIVERY_M) {
            assert!(wanted.contains(&offer.trip.length_m), "{offer:?}");
            assert_ne!(offer.trip.pickup.street, offer.trip.drop.street);
            assert!(offer.pay_cents > 3_000 && offer.pay_cents < 20_000);
        }
        assert!(offers[0].pay_cents < offers[2].pay_cents);
        assert_eq!(offers, look(&career));
        career.finish_delivery(None);
        assert_ne!(offers, look(&career));
    }

    #[test]
    fn races_start_straight_where_two_cars_fit() {
        let graph = grid(20);
        let dispatch = Dispatch::new(&graph);
        let rivals = Rival::shipped().unwrap_or_else(|e| panic!("{e}"));
        let career = Career::default();
        let from = ([1_000.0, 500.0], [1.0, 0.0]);
        let races = dispatch.races(&graph, &career, &rivals, from.0, from.1, None);
        assert_eq!(races.len(), 1);
        let course = &races[0].course;
        assert_eq!(course.start.street, "Avenida");
        assert!(RACE_M.contains(&course.drive.length_m), "{course:?}");
        assert!(starts_straight(&course.drive));
        // Side by side with room between the doors, then into the lane.
        let grid = course.grid();
        let apart = (grid.player[0] - grid.rival[0]).hypot(grid.player[2] - grid.rival[2]);
        assert!(apart > 3.0, "{apart}");
        let line = course.rival_way();
        assert!((line[0][0] - grid.rival[0]).hypot(line[0][2] - grid.rival[2]) < 0.01);
        let lane = &course.drive.points;
        assert_eq!(line.last(), course.run_off.last());
        assert!(line.contains(&lane[lane.len() - 1]));
    }

    #[test]
    fn races_leave_from_where_the_cars_meet() {
        let graph = grid(20);
        let dispatch = Dispatch::new(&graph);
        let rivals = Rival::shipped().unwrap_or_else(|e| panic!("{e}"));
        let career = Career::default();
        let from = ([200.0, 1_900.0], [0.0, -1.0]);
        let meeting = [1_700.0, 600.0];
        let races = dispatch.races(&graph, &career, &rivals, from.0, from.1, Some(meeting));
        let at = races[0].course.start.at;
        let away = (at[0] - meeting[0]).hypot(at[2] - meeting[1]);
        assert!(away < NEAR_MEETING_M, "{away}");
        // A place without streets around does not stop anybody.
        let nowhere = Some([9e4, 9e4]);
        let races = dispatch.races(&graph, &career, &rivals, from.0, from.1, nowhere);
        assert_eq!(races.len(), 1);
    }

    #[test]
    fn a_map_without_streets_offers_nothing() {
        let graph = Roads::default();
        let dispatch = Dispatch::new(&graph);
        let career = Career::default();
        assert!(
            dispatch
                .deliveries(&graph, &career, &[], [0.0; 2], [1.0, 0.0])
                .is_empty()
        );
    }

    #[test]
    fn a_race_on_the_spot_ends_where_it_was_told_to() {
        let points: Vec<_> = (0..40).map(|i| [i as f32 * 50.0, 0.0, 0.0]).collect();
        let Some(course) = Course::along(&points, 920.0, |at| format!("Rua {}", at[0])) else {
            panic!("there is street enough");
        };
        assert_eq!(course.finish.at, [950.0, 0.0, 0.0]);
        assert_eq!(course.finish.street, "Rua 950");
        assert_eq!(course.start.heading, [1.0, 0.0]);
        assert_eq!(course.drive.length_m, 950.0);
        assert_eq!(course.run_off.first(), course.drive.points.last());
        assert!(Course::along(&points, 5000.0, |_| String::new()).is_none());
    }
}
