//! Cars left along the kerb of the quieter streets, always in the same places.

use std::collections::HashMap;

use dc_world::StreetGraph;

use crate::chance::Chance;
use crate::geometry::{Line, Point, Pose, dot};
use crate::kinds::{KINDS, PATROL};

const SPOT_M: f32 = 5.6;
/// Clear of corners, m.
const CORNER_M: f32 = 11.0;
const CELL_M: f32 = 64.0;
const AXLES_M: f32 = 2.49;
/// Nobody parks where the street turns more than this (cosine) over the length
/// around the place: a car could not get past.
const BEND_REACH_M: f32 = 9.0;
const BEND: f32 = 0.94;

/// The places at the kerb, found by where they are.
#[derive(Debug, Default)]
pub struct Spots {
    pub all: Vec<Pose>,
    taken: Vec<bool>,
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
    /// `share` of the places are taken.
    pub fn build(graph: &StreetGraph, share: f32) -> Self {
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
            for side in 0..sides {
                let mut before: Option<u32> = None;
                for k in 0..count {
                    let taken = chance.share() <= share;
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
                    spots.taken.push(taken);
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
        let spots = Spots::build(
            &StreetGraph {
                streets: vec![quiet],
            },
            1.0,
        );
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
    fn a_post_is_manned_again_once_nobody_looks() {
        let mut spots = Spots::build(&StreetGraph::default(), 1.0);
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
