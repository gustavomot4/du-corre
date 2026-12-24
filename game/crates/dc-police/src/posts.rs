//! Where the next police car comes from: a street nearby, facing the right way,
//! that the player is not looking at.

use dc_vehicle::frame::Vec3;
use dc_world::{Reach, Roads, Street, StreetClass, StreetGraph};

/// Not so near that it pops up, and not beyond the solid ground, m.
const NEAREST_M: f32 = 105.0;
const FURTHEST_M: f32 = 205.0;
const BEST_M: f32 = 140.0;
/// Ahead of the player counts as if it were this much closer, m, and so does
/// facing the way they are going: no turning round once they pass.
const AHEAD_M: f32 = 45.0;
const SAME_WAY_M: f32 = 35.0;
/// Behind their back, on the same street, it can come from much nearer, m.
const BEHIND_M: (f32, f32) = (52.0, 125.0);
const BEHIND_BEST_M: f32 = 62.0;
/// Behind and along, as cosines.
const BEHIND: f32 = -0.8;
const ALONG: f32 = 0.8;
/// Between two of them, m.
const APART_M: f32 = 45.0;
/// Longest drive to the player worth making, m.
const DRIVE_M: f32 = 480.0;
/// One place every so often along a street, and none this near a corner, m.
const EVERY_M: f32 = 30.0;
const CORNER_M: f32 = 9.0;

/// A place on the road, and the way traffic goes there, (x, z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Post {
    pub at: Vec3,
    pub heading: [f32; 2],
}

#[derive(Debug, Clone, Default)]
pub struct Posts {
    all: Vec<Post>,
}

impl Posts {
    pub fn new(graph: &StreetGraph) -> Self {
        let mut all = Vec::new();
        for street in &graph.streets {
            if street.class == StreetClass::Service {
                continue;
            }
            line_up(street, false, &mut all);
            if !street.one_way {
                line_up(street, true, &mut all);
            }
        }
        Self { all }
    }

    pub(crate) fn places(&self) -> impl Iterator<Item = Vec3> {
        self.all.iter().map(|post| post.at)
    }

    /// Places right behind a player `at` heading `towards`, best first, facing the
    /// way they are going.
    pub fn behind(&self, at: Vec3, towards: Vec3) -> Vec<Post> {
        let mut found: Vec<(f32, Post)> = self
            .all
            .iter()
            .filter_map(|post| {
                let gap = post.at - at;
                let away = gap.x.hypot(gap.z);
                let fits = (BEHIND_M.0..BEHIND_M.1).contains(&away)
                    && gap.dot(towards) < BEHIND * away
                    && along(post, towards) > ALONG;
                fits.then_some(((away - BEHIND_BEST_M).abs(), *post))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, post)| post).collect()
    }

    /// Places for a car to come from, best first, for a player `at` heading
    /// `towards`, away from `others`.
    pub fn around(&self, at: Vec3, towards: Vec3, others: &[Vec3]) -> Vec<Post> {
        let mut found: Vec<(f32, Post)> = self
            .all
            .iter()
            .filter_map(|post| {
                let gap = post.at - at;
                let away = gap.x.hypot(gap.z);
                let alone = others.iter().all(|o| {
                    let gap = post.at - *o;
                    gap.x.hypot(gap.z) > APART_M
                });
                if !(NEAREST_M..FURTHEST_M).contains(&away) || !alone {
                    return None;
                }
                let ahead = gap.dot(towards) / away;
                let same_way = along(post, towards);
                let worth = AHEAD_M * ahead + SAME_WAY_M * same_way;
                Some(((away - BEST_M).abs() - worth, *post))
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, post)| post).collect()
    }

    /// The way from a place to the player, unless it is a tour of the city.
    pub fn way(roads: &Roads, post: &Post, to: Vec3) -> Option<Vec<Vec3>> {
        way_to(roads, [post.at.x, post.at.z], post.heading, to, DRIVE_M)
    }
}

/// How much a place faces a direction, as a cosine.
fn along(post: &Post, towards: Vec3) -> f32 {
    post.heading[0] * towards.x + post.heading[1] * towards.z
}

/// Places along one side of a street, in the middle of what is free to drive on.
fn line_up(street: &Street, backwards: bool, out: &mut Vec<Post>) {
    let mut line: Vec<Vec3> = street
        .points
        .iter()
        .map(|[x, y, z]| Vec3::new(*x, *y, *z))
        .collect();
    if backwards {
        line.reverse();
    }
    let long: f32 = line.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let [inner, kerb] = street.clear_room();
    let aside = (inner + kerb) * 0.5;
    let mut next = CORNER_M + EVERY_M * 0.5;
    let mut before = 0.0;
    for pair in line.windows(2) {
        let step = pair[1] - pair[0];
        let length = step.length();
        let flat = step.x.hypot(step.z);
        while flat > 0.01 && next < before + length && next < long - CORNER_M {
            let heading = [step.x / flat, step.z / flat];
            let at = pair[0] + step * ((next - before) / length);
            // To the right of the way.
            let right = Vec3::new(-heading[1], 0.0, heading[0]);
            out.push(Post {
                at: at + right * aside,
                heading,
            });
            next += EVERY_M;
        }
        before += length;
    }
}

/// Along the streets from `from`, facing `heading`, both (x, z), to near `to`.
pub fn way_to(
    roads: &Roads,
    from: [f32; 2],
    heading: [f32; 2],
    to: Vec3,
    longest_m: f32,
) -> Option<Vec<Vec3>> {
    way_from(
        &roads.reach_within(from, heading, longest_m)?,
        to,
        longest_m,
    )
}

/// The same for one of many places from the same start.
pub(crate) fn way_from(reach: &Reach<'_>, to: Vec3, longest_m: f32) -> Option<Vec<Vec3>> {
    let drive = reach.drive_near([to.x, to.z])?;
    (drive.length_m < longest_m).then(|| {
        drive
            .points
            .iter()
            .map(|[x, y, z]| Vec3::new(*x, *y, *z))
            .collect()
    })
}
