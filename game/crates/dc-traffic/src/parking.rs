//! Cars left along the kerb of the quieter streets: always in the same places,
//! more or fewer of them with the hour and the neighbourhood.

use std::collections::HashMap;

use dc_world::{Kerbs, StreetGraph};

use crate::chance::Chance;
use crate::geometry::{Line, Point, Pose, dot, right};
use crate::kinds::{KINDS, PATROL};
use crate::lanes::{Lane, LaneNet};

const SPOT_M: f32 = 5.6;
/// Clear of corners, m.
const CORNER_M: f32 = 11.0;
const CELL_M: f32 = 64.0;
const AXLES_M: f32 = 2.49;
/// Nobody parks where the street turns more than this (cosine) over the length
/// around the place: a car could not get past.
const BEND_REACH_M: f32 = 9.0;
const BEND: f32 = 0.94;
/// Where a street has room for one car between those at the kerb, nobody parks
/// this far before a light, m, nor this far after it, on the side where the
/// queue is passed.
const QUEUE_M: f32 = 55.0;
const BACK_IN_M: f32 = 30.0;
/// People leave the car this close to the street of the bars, m.
const BARS_M: f32 = 110.0;
/// One street fills up more than the next by this much either way.
const STREETS: f32 = 0.35;

/// Part of the places that is taken by the hour: (hour, part).
type Day = [(f32, f32); 8];
const CENTRE: Day = [
    (0.0, 0.10),
    (6.0, 0.08),
    (8.5, 0.30),
    (11.0, 0.40),
    (16.0, 0.38),
    (19.0, 0.22),
    (21.0, 0.14),
    (24.0, 0.10),
];
const HOMES: Day = [
    (0.0, 0.26),
    (6.0, 0.26),
    (8.5, 0.18),
    (11.0, 0.16),
    (16.0, 0.17),
    (19.0, 0.25),
    (21.0, 0.28),
    (24.0, 0.26),
];
const OUTSKIRTS: Day = [
    (0.0, 0.94),
    (6.0, 0.90),
    (8.5, 0.64),
    (11.0, 0.56),
    (16.0, 0.60),
    (19.0, 0.80),
    (21.0, 0.92),
    (24.0, 0.94),
];
/// Around the bars, wherever they are.
const BARS: Day = [
    (0.0, 0.95),
    (3.0, 0.60),
    (5.0, 0.08),
    (11.0, 0.30),
    (17.0, 0.40),
    (20.0, 0.85),
    (21.5, 0.95),
    (24.0, 0.95),
];

/// The part of the places that is taken at `hour`, 0..24.
pub fn parked_share(kerbs: Kerbs, hour: f32, by_the_bars: bool) -> f32 {
    let at = |day: &Day| {
        let hour = hour.rem_euclid(24.0);
        day.windows(2)
            .find(|w| hour <= w[1].0)
            .map_or(day[0].1, |w| {
                let t = (hour - w[0].0) / (w[1].0 - w[0].0);
                w[0].1 + (w[1].1 - w[0].1) * t
            })
    };
    let here = at(match kerbs {
        Kerbs::Centre => &CENTRE,
        Kerbs::Homes => &HOMES,
        Kerbs::Outskirts => &OUTSKIRTS,
    });
    if by_the_bars {
        here.max(at(&BARS))
    } else {
        here
    }
}

/// The places at the kerb, found by where they are.
#[derive(Debug, Default)]
pub struct Spots {
    pub all: Vec<Pose>,
    taken: Vec<bool>,
    /// The first places to be taken have the lowest rank, and whether each is
    /// by the bars.
    rank: Vec<f32>,
    by_the_bars: Vec<bool>,
    /// The place behind and the one ahead, for whoever stands there.
    beside: Vec<[Option<u32>; 2]>,
    /// Kind and style of the cars that came later.
    guests: HashMap<u32, (usize, u32)>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    /// The places of the police, which are not by any kerb.
    posts: Vec<u32>,
}

fn cell(p: Point) -> (i32, i32) {
    (
        (p[0] / CELL_M).floor() as i32,
        (p[2] / CELL_M).floor() as i32,
    )
}

impl Spots {
    /// All the places, still empty. `bars` runs along the streets that are full
    /// of people at night, x and z.
    pub fn build(graph: &StreetGraph, bars: &[[f32; 2]]) -> Self {
        let mut spots = Self::default();
        for (i, street) in graph.streets.iter().enumerate() {
            let sides = street.parked_sides();
            let line = Line::new(street.points.clone());
            let room = line.length() - 2.0 * CORNER_M;
            if sides == 0 || room < SPOT_M {
                continue;
            }
            let mut chance = Chance::new(0x9A2C ^ (i as u64) << 20);
            let count = (room / SPOT_M) as usize;
            let liked = chance.between(1.0 - STREETS, 1.0 + STREETS);
            for side in 0..sides {
                let mut before: Option<u32> = None;
                for k in 0..count {
                    let rank = chance.share() / liked;
                    let s = CORNER_M
                        + (k as f32 + 0.5) * room / count as f32
                        + chance.between(-0.35, 0.35);
                    let back = line.heading((s - BEND_REACH_M).max(0.0));
                    let ahead = line.heading((s + BEND_REACH_M).min(line.length()));
                    let aside = street.width_m * 0.5 - 1.02 + chance.between(-0.08, 0.1);
                    if dot(back, ahead) < BEND {
                        before = None;
                        continue;
                    }
                    let aside = if side == 0 { aside } else { -aside };
                    let axle = |ahead: f32| line.stretch(s + ahead, s + ahead + 0.01, aside)[0];
                    let (a, b) = (axle(AXLES_M * 0.5), axle(-AXLES_M * 0.5));
                    // On the left kerb of a two-way street they face back.
                    let turned = side == 1 && !street.one_way;
                    let (front, rear) = if turned { (b, a) } else { (a, b) };
                    spots
                        .cells
                        .entry(cell(a))
                        .or_default()
                        .push(spots.all.len() as u32);
                    let own = spots.all.len() as u32;
                    spots.all.push(Pose { front, rear });
                    spots.taken.push(false);
                    spots.rank.push(rank);
                    let near = |q: &[f32; 2]| (q[0] - a[0]).hypot(q[1] - a[2]) < BARS_M;
                    spots.by_the_bars.push(bars.iter().any(near));
                    // Ahead is where they face, whichever way the street runs.
                    let (behind, ahead) = if turned { (1, 0) } else { (0, 1) };
                    spots.beside.push([None; 2]);
                    if let Some(other) = before {
                        spots.beside[own as usize][behind] = Some(other);
                        spots.beside[other as usize][ahead] = Some(own);
                    }
                    before = Some(own);
                }
            }
        }
        spots
    }

    /// Leaves a way around the queue at the lights of the narrow streets, and
    /// back into the lane after them: the places on one side stay empty for
    /// good.
    #[must_use]
    pub fn keep_clear(mut self, net: &LaneNet) -> Self {
        for lane in net.lanes.iter().filter(|l| l.tight) {
            for (stop, _) in &lane.stops {
                self.bar(lane, stop - QUEUE_M, stop + 4.0);
            }
            let end = lane.line.length();
            if lane.stops.last().is_none_or(|(s, _)| end - s > BACK_IN_M) {
                continue;
            }
            for turn in &lane.next {
                let turn = &net.lanes[*turn as usize];
                for exit in turn.next.iter().filter(|_| turn.straight > 0.9) {
                    let exit = &net.lanes[*exit as usize];
                    if exit.tight {
                        self.bar(exit, 0.0, BACK_IN_M);
                    }
                }
            }
        }
        self
    }

    /// Nobody parks from `from` to `to` along a lane, on the side its cars leave
    /// free.
    fn bar(&mut self, lane: &Lane, from: f32, to: f32) {
        let middle = lane.line.at((from + to) * 0.5);
        for spot in self.around(middle, (to - from) * 0.5 + SPOT_M) {
            let at = self.all[spot as usize].middle();
            let Some(near) = lane.line.nearest(at, 0.0) else {
                continue;
            };
            let p = lane.line.at(near.along);
            let side = right(lane.line.heading(near.along));
            let across = dot([at[0] - p[0], at[2] - p[2]], side);
            let beside = near.distance < 4.5 && across * lane.opens < 0.0;
            if beside && (from..to).contains(&near.along) {
                self.rank[spot as usize] = f32::INFINITY;
            }
        }
    }

    /// Whether anybody may park there at all.
    pub fn is_allowed(&self, spot: u32) -> bool {
        self.rank[spot as usize].is_finite()
    }

    /// Fills and empties the places as `share` says, given whether they are by
    /// the bars. Those closer than some metres to a point stay as they are, as
    /// do the ones that are `kept`. True if anything changed.
    pub fn settle(
        &mut self,
        share: impl Fn(bool) -> f32,
        seen: Option<(Point, f32)>,
        kept: impl Fn(u32) -> bool,
    ) -> bool {
        let shares = [share(false), share(true)];
        let mut any = false;
        for spot in 0..self.all.len() {
            let own = spot as u32;
            let wanted = self.rank[spot] < shares[usize::from(self.by_the_bars[spot])];
            if wanted == self.taken[spot] || self.posts.contains(&own) || kept(own) {
                continue;
            }
            let at = self.all[spot].front;
            if seen.is_some_and(|(p, m)| (at[0] - p[0]).hypot(at[2] - p[2]) < m) {
                continue;
            }
            self.taken[spot] = wanted;
            self.guests.remove(&own);
            any = true;
        }
        any
    }

    /// A police car stands here, with its middle `at`, and always comes back.
    pub fn add_post(&mut self, at: Point, heading: [f32; 2]) {
        let own = self.all.len() as u32;
        let axles = KINDS[PATROL].axles_m;
        let axle = |ahead: f32| {
            [
                at[0] + heading[0] * ahead,
                at[1],
                at[2] + heading[1] * ahead,
            ]
        };
        let (front, rear) = (axle(axles * 0.5), axle(-axles * 0.5));
        self.cells.entry(cell(front)).or_default().push(own);
        self.all.push(Pose { front, rear });
        self.taken.push(true);
        self.rank.push(0.0);
        self.by_the_bars.push(false);
        self.beside.push([None; 2]);
        self.guests.insert(own, (PATROL, scramble(own)));
        self.posts.push(own);
    }

    pub fn posts(&self) -> &[u32] {
        &self.posts
    }

    /// Another car takes over the posts far enough `from` somebody. True if any
    /// did.
    pub fn man_posts(&mut self, from: Point, hidden_m: f32) -> bool {
        let mut any = false;
        for i in 0..self.posts.len() {
            let spot = self.posts[i];
            let at = self.all[spot as usize].front;
            let far = (at[0] - from[0]).hypot(at[2] - from[2]) > hidden_m;
            if far && !self.is_taken(spot) {
                self.taken[spot as usize] = true;
                self.guests.insert(spot, (PATROL, scramble(spot)));
                any = true;
            }
        }
        any
    }

    pub fn is_taken(&self, spot: u32) -> bool {
        self.taken[spot as usize]
    }

    /// Whether there is room to drive in over the place behind, or out over the
    /// one ahead. At the end of a row there always is.
    pub fn is_free_behind(&self, spot: u32) -> bool {
        self.beside[spot as usize][0].is_none_or(|s| !self.is_taken(s))
    }

    pub fn is_free_ahead(&self, spot: u32) -> bool {
        self.ahead(spot).is_none_or(|s| !self.is_taken(s))
    }

    /// The next place in the row, the way they face.
    pub(crate) fn ahead(&self, spot: u32) -> Option<u32> {
        self.beside[spot as usize][1]
    }

    /// Kind (index in `KINDS`) and style of the car in a place.
    pub fn look(&self, spot: u32) -> (usize, u32) {
        self.guests.get(&spot).copied().unwrap_or_else(|| {
            let style = scramble(spot);
            (parked_kind(style), style)
        })
    }

    /// Its car drove off.
    pub fn empty(&mut self, spot: u32) {
        self.taken[spot as usize] = false;
        self.guests.remove(&spot);
    }

    /// A car came to stand there, more or less straight.
    pub fn take(&mut self, spot: u32, pose: Pose, kind: usize, style: u32) {
        self.taken[spot as usize] = true;
        self.all[spot as usize] = pose;
        self.guests.insert(spot, (kind, style));
    }

    /// Indices of the cars closer than `reach` to `p`.
    pub fn near(&self, p: Point, reach: f32) -> Vec<u32> {
        let mut all = self.around(p, reach);
        all.retain(|i| self.is_taken(*i));
        all
    }

    /// Indices of the places closer than `reach` to `p`, taken or not.
    pub fn around(&self, p: Point, reach: f32) -> Vec<u32> {
        let low = cell([p[0] - reach, 0.0, p[2] - reach]);
        let high = cell([p[0] + reach, 0.0, p[2] + reach]);
        let mut out = Vec::new();
        for x in low.0..=high.0 {
            for z in low.1..=high.1 {
                for i in self.cells.get(&(x, z)).map_or(&[][..], Vec::as_slice) {
                    let at = self.all[*i as usize].front;
                    if (at[0] - p[0]).hypot(at[2] - p[2]) < reach {
                        out.push(*i);
                    }
                }
            }
        }
        out
    }
}

fn scramble(index: u32) -> u32 {
    let h = index.wrapping_mul(0x9E37_79B1);
    let h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
    h ^ (h >> 13)
}

/// Hatches and sedans mostly, some pickups and vans; no taxi and no bus.
fn parked_kind(style: u32) -> usize {
    match style % 20 {
        0..=9 => 0,
        10..=16 => 1,
        17..=18 => 3,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lanes::tests::street;
    use dc_world::StreetClass;

    #[test]
    fn cars_are_left_by_the_kerb_of_quiet_streets_only() {
        let ends = [[0.0, 0.0], [0.0, 120.0]];
        let quiet = street(StreetClass::Residential, 8.0, false, [0, 1], ends);
        let avenue = street(StreetClass::Primary, 13.0, true, [0, 1], ends);
        assert_eq!((quiet.parked_sides(), avenue.parked_sides()), (2, 0));
        let mut spots = Spots::build(
            &StreetGraph {
                streets: vec![quiet],
            },
            &[],
        );
        assert!(spots.near([0.0, 0.0, 60.0], 300.0).is_empty());
        spots.settle(|_| 9.0, None, |_| false);
        assert!(spots.all.len() > 25, "{}", spots.all.len());
        for pose in &spots.all {
            let p = pose.middle();
            assert!((2.7..=3.15).contains(&p[0].abs()), "{p:?}");
            assert!((9.0..=111.0).contains(&p[2]));
            // Traffic keeps right: who parks on the west side heads south.
            assert_eq!(pose.heading()[1] > 0.0, p[0] < 0.0);
        }
        assert_eq!(spots.near([0.0, 0.0, 60.0], 300.0).len(), spots.all.len());
        assert!(spots.near([0.0, 0.0, 60.0], 10.0).len() < 8);
    }

    #[test]
    fn the_centre_empties_at_night_and_the_outskirts_fill_up() {
        for k in 0..=240 {
            let hour = k as f32 * 0.1;
            let (rich, poor) = (
                parked_share(Kerbs::Homes, hour, false),
                parked_share(Kerbs::Outskirts, hour, false),
            );
            assert!(rich * 1.9 < poor, "{hour}: {rich} {poor}");
        }
        let centre = |hour, bars| parked_share(Kerbs::Centre, hour, bars);
        assert!(centre(22.5, false) < 0.15 && centre(14.0, false) > 0.3);
        assert!(centre(22.5, true) > 0.9 && centre(14.0, true) < 0.45);
    }

    #[test]
    fn cars_come_and_go_with_the_hour_out_of_sight() {
        let ends = [[0.0, 0.0], [0.0, 600.0]];
        let graph = StreetGraph {
            streets: vec![street(StreetClass::Residential, 8.0, false, [0, 1], ends)],
        };
        // The bars are at the far end.
        let mut spots = Spots::build(&graph, &[[0.0, 600.0]]);
        let share = |bars| if bars { 5.0 } else { 0.0 };
        assert!(spots.settle(share, None, |_| false));
        let (near, far) = ([0.0, 0.0, 100.0], [0.0, 0.0, 600.0]);
        assert!(spots.near(near, 100.0).is_empty() && spots.near(far, 80.0).len() > 20);
        // Whatever the player can see waits, and so does a car somebody needs.
        let seen = Some((far, 90.0));
        let before = spots.near(far, 88.0);
        spots.settle(|_| 0.0, seen, |_| false);
        assert_eq!(spots.near(far, 88.0), before);
        let kept = before[0];
        spots.settle(|_| 0.0, None, |s| s == kept);
        assert_eq!(spots.near(far, 700.0), [kept]);
        assert!(!spots.settle(|_| 0.0, None, |s| s == kept));
    }

    #[test]
    fn a_post_is_manned_again_once_nobody_looks() {
        let mut spots = Spots::build(&StreetGraph::default(), &[]);
        spots.add_post([10.0, 0.0, 0.0], [0.0, 1.0]);
        let post = spots.posts()[0];
        assert_eq!(spots.look(post).0, PATROL);
        assert!(!spots.man_posts([500.0, 0.0, 0.0], 100.0));
        spots.empty(post);
        assert!(!spots.man_posts([0.0; 3], 100.0) && !spots.is_taken(post));
        assert!(spots.man_posts([500.0, 0.0, 0.0], 100.0) && spots.is_taken(post));
        assert_eq!(spots.look(post).0, PATROL);
    }
}
