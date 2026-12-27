//! The way out of a search: the nearest street beyond the circle they are
//! combing that no police car stands by.

use dc_vehicle::frame::Vec3;
use dc_world::{Roads, StreetClass, StreetGraph};

use crate::posts::{Posts, way_from};

/// How far beyond the circle a place may be, m.
const BEYOND_M: (f32, f32) = (14.0, 80.0);
/// A police car makes the places around it worth less, up to here, m, by this
/// many metres of driving for each metre it is nearer.
const DANGER_M: f32 = 110.0;
const DANGER: f32 = 2.0;
/// Turning round costs as much as driving this far, m.
const TURN_M: f32 = 60.0;
/// A police car this near watches the way out, m, and two of them closer than
/// this are one, m.
const WATCHED_M: f32 = 55.0;
const SAME_GATE_M: f32 = 22.0;
/// Ways worked out each time, and the longest one worth taking, m.
const TRIES: usize = 6;
const LONGEST_M: f32 = 750.0;

/// The circle being searched and who is out there.
#[derive(Debug, Clone, Copy)]
pub struct Cordon<'a> {
    pub center: Vec3,
    pub radius_m: f32,
    pub police: &'a [Vec3],
}

fn flat(a: Vec3, b: Vec3) -> f32 {
    (a.x - b.x).hypot(a.z - b.z)
}

/// What it costs to go from `at` to `p` for who is heading `towards`, on top of
/// the way there, m.
fn turning(at: Vec3, p: Vec3, towards: Vec3) -> f32 {
    let gap = p - at;
    let facing = (gap.x * towards.x + gap.z * towards.z) / flat(p, at).max(0.1);
    TURN_M * (1.0 - facing)
}

impl Cordon<'_> {
    pub fn holds(&self, at: Vec3) -> bool {
        flat(at, self.center) < self.radius_m
    }

    fn danger(&self, at: Vec3) -> f32 {
        let near = |p: &Vec3| (DANGER_M - flat(*p, at)).max(0.0) * DANGER;
        self.police.iter().map(near).sum()
    }

    /// Where the streets leave the circle, and whether nobody stands by there.
    pub fn gates(&self, graph: &StreetGraph) -> Vec<(Vec3, bool)> {
        let mut gates: Vec<(Vec3, bool)> = Vec::new();
        for street in &graph.streets {
            if street.class == StreetClass::Service {
                continue;
            }
            for pair in street.points.windows(2) {
                let [a, b] = [pair[0], pair[1]].map(|[x, y, z]| Vec3::new(x, y, z));
                let (inner, outer) = (flat(a, self.center), flat(b, self.center));
                if (inner < self.radius_m) == (outer < self.radius_m) {
                    continue;
                }
                let part = (self.radius_m - inner) / (outer - inner);
                let at = a + (b - a) * part;
                // The two halves of an avenue are one way out.
                if gates.iter().any(|(gate, _)| flat(*gate, at) < SAME_GATE_M) {
                    continue;
                }
                let watched = self.police.iter().any(|p| flat(*p, at) < WATCHED_M);
                gates.push((at, !watched));
            }
        }
        gates
    }

    /// The way for a player `at` heading `towards`, or none when already out.
    pub fn way_out(
        &self,
        roads: &Roads,
        posts: &Posts,
        at: Vec3,
        towards: Vec3,
    ) -> Option<Vec<Vec3>> {
        if !self.holds(at) {
            return None;
        }
        let mut places: Vec<(f32, Vec3)> = posts
            .places()
            .filter(|p| {
                let beyond = flat(*p, self.center) - self.radius_m;
                (BEYOND_M.0..BEYOND_M.1).contains(&beyond)
            })
            .map(|p| (flat(p, at) + turning(at, p, towards) + self.danger(p), p))
            .collect();
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        let from = [at.x, at.z];
        let reach = roads.reach_within(from, [towards.x, towards.z], LONGEST_M)?;
        // Neighbours lead the same way: spread the few tries out.
        let mut tried: Vec<Vec3> = Vec::new();
        let mut best: Option<(f32, Vec<Vec3>)> = None;
        for (_, place) in places {
            if tried.len() == TRIES {
                break;
            }
            if tried.iter().any(|t| flat(*t, place) < 45.0) {
                continue;
            }
            tried.push(place);
            let Some(way) = way_from(&reach, place, LONGEST_M) else {
                continue;
            };
            let length: f32 = way.windows(2).map(|w| flat(w[0], w[1])).sum();
            let met: f32 = way.iter().map(|p| self.danger(*p)).fold(0.0, f32::max);
            let soon = way.iter().find(|p| flat(**p, at) > 8.0).unwrap_or(&place);
            let cost = length + turning(at, *soon, towards) + self.danger(place) + met;
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, way));
            }
        }
        best.map(|(_, way)| way)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dc_world::Street;

    /// A cross of two streets, 800 m each way.
    fn cross() -> Roads {
        let arm = |end: [f32; 2], node: u32| Street {
            name: String::new(),
            class: StreetClass::Secondary,
            width_m: 9.0,
            one_way: false,
            bus_lane: false,
            start_node: 0,
            end_node: node,
            points: vec![[0.0; 3], [end[0], 0.0, end[1]]],
        };
        Roads::from(StreetGraph {
            streets: vec![
                arm([400.0, 0.0], 1),
                arm([-400.0, 0.0], 2),
                arm([0.0, 400.0], 3),
                arm([0.0, -400.0], 4),
            ],
        })
    }

    #[test]
    fn the_way_out_leaves_the_circle_and_keeps_off_the_police() {
        let graph = cross();
        let posts = Posts::new(&graph);
        let at = Vec3::new(0.0, 0.0, 30.0);
        let north = Vec3::new(0.0, 0.0, -1.0);
        let end = |police: &[Vec3]| {
            let cordon = Cordon {
                center: Vec3::ZERO,
                radius_m: 120.0,
                police,
            };
            let way = cordon.way_out(&graph, &posts, at, north);
            let last = way.and_then(|w| w.last().copied()).unwrap_or(Vec3::ZERO);
            assert!(!cordon.holds(last), "{last:?}");
            last
        };
        // Going back is the last thing to do.
        let free = end(&[]);
        assert!(free.z < 5.0, "{free:?}");
        // One street after the other is closed, until only that is left.
        let mut police = vec![Vec3::new(0.0, 0.0, -160.0)];
        assert!(end(&police).x.abs() > 100.0);
        police.push(Vec3::new(160.0, 0.0, 0.0));
        assert!(end(&police).x < -100.0);
        police.push(Vec3::new(-160.0, 0.0, 0.0));
        assert!(end(&police).z > 100.0);
    }

    #[test]
    fn every_street_is_a_gate_and_the_police_close_some() {
        let graph = cross();
        let cordon = Cordon {
            center: Vec3::ZERO,
            radius_m: 100.0,
            police: &[Vec3::new(90.0, 0.0, 10.0)],
        };
        let gates = cordon.gates(&graph);
        assert_eq!(gates.len(), 4);
        assert!(
            gates
                .iter()
                .all(|(at, _)| (flat(*at, Vec3::ZERO) - 100.0).abs() < 0.1)
        );
        assert_eq!(gates.iter().filter(|(_, free)| *free).count(), 3);
    }

    #[test]
    fn who_is_out_needs_no_way() {
        let graph = cross();
        let posts = Posts::new(&graph);
        let cordon = Cordon {
            center: Vec3::ZERO,
            radius_m: 100.0,
            police: &[],
        };
        let at = Vec3::new(150.0, 0.0, 0.0);
        let way = cordon.way_out(&graph, &posts, at, Vec3::new(1.0, 0.0, 0.0));
        assert!(way.is_none());
    }
}
