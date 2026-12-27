//! Which blocks to have around the player, and in how much detail. Pure rules:
//! reading files and uploading meshes happen elsewhere.

use std::collections::BTreeMap;

use crate::block::{BLOCK_SIZE_M, BlockId};

/// How much of a block is wanted. Ordered from least to most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Detail {
    /// Simplified, only to look at.
    Far,
    /// Everything, with something to drive on.
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    /// Blocks closer than this come in full, m.
    pub full_m: f32,
    /// Blocks closer than this are at least simplified, m.
    pub far_m: f32,
    /// A block is only let go this much further out, m, so that driving along
    /// a border does not load and drop it over and over.
    pub slack_m: f32,
}

impl Default for Ring {
    fn default() -> Self {
        Self {
            full_m: 260.0,
            far_m: 2_600.0,
            slack_m: 80.0,
        }
    }
}

/// One change to make. The list from [`Ring::plan`] is ordered by urgency.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Load(BlockId, Detail),
    Drop(BlockId, Detail),
}

impl BlockId {
    /// Distance from a point to the block, m. Zero inside it.
    pub fn distance(self, x_m: f32, z_m: f32) -> f32 {
        let (left, top) = self.origin();
        let gap = |v: f32, low: f32| (low - v).max(v - low - BLOCK_SIZE_M).max(0.0);
        gap(x_m, left).hypot(gap(z_m, top))
    }
}

/// Somebody the map is loaded around, (x, z) in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Watcher {
    pub here: (f32, f32),
    /// Where they will be in a moment. It only changes the order, so that the road
    /// ahead comes first.
    pub ahead: (f32, f32),
}

impl Ring {
    /// Compares what is held (loaded or on its way) with what the players need.
    /// With several of them a block stays as long as any one is near.
    ///
    /// The simplified version stays while the full one is up: it is small, and
    /// it has to be there again the moment the full one goes.
    pub fn plan(
        &self,
        blocks: &[BlockId],
        held: &BTreeMap<BlockId, Vec<Detail>>,
        watchers: &[Watcher],
    ) -> Vec<Step> {
        let mut loads = Vec::new();
        let mut drops = Vec::new();
        for &id in blocks {
            let away = |of: fn(&Watcher) -> (f32, f32)| {
                let each = watchers.iter().map(of).map(|(x, z)| id.distance(x, z));
                each.fold(f32::INFINITY, f32::min)
            };
            let distance = away(|w| w.here);
            for (detail, reach) in [(Detail::Full, self.full_m), (Detail::Far, self.far_m)] {
                let has = held.get(&id).is_some_and(|d| d.contains(&detail));
                if !has && distance <= reach {
                    // Something to drive on beats something to look at.
                    let rank = u8::from(detail == Detail::Far);
                    let urgency = distance.min(away(|w| w.ahead));
                    loads.push((rank, urgency, distance, Step::Load(id, detail)));
                } else if has && distance > reach + self.slack_m {
                    drops.push(Step::Drop(id, detail));
                }
            }
        }
        loads.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(a.1.total_cmp(&b.1))
                .then(a.2.total_cmp(&b.2))
        });
        drops.extend(loads.into_iter().map(|(.., step)| step));
        drops
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(half: i32) -> Vec<BlockId> {
        (-half..half)
            .flat_map(|x| (-half..half).map(move |z| BlockId { x, z }))
            .collect()
    }

    fn one(here: (f32, f32), ahead: (f32, f32)) -> [Watcher; 1] {
        [Watcher { here, ahead }]
    }

    /// Applies a plan as if every load finished at once.
    fn apply(held: &mut BTreeMap<BlockId, Vec<Detail>>, plan: &[Step]) {
        for step in plan {
            match *step {
                Step::Load(id, detail) => held.entry(id).or_default().push(detail),
                Step::Drop(id, detail) => {
                    held.entry(id).or_default().retain(|d| *d != detail);
                }
            }
        }
    }

    fn full(held: &BTreeMap<BlockId, Vec<Detail>>) -> Vec<BlockId> {
        held.iter()
            .filter(|(_, d)| d.contains(&Detail::Full))
            .map(|(id, _)| *id)
            .collect()
    }

    #[test]
    fn distance_is_to_the_nearest_edge() {
        let id = BlockId { x: 0, z: 0 };
        assert_eq!(id.distance(10.0, 10.0), 0.0);
        assert_eq!(id.distance(-30.0, 100.0), 30.0);
        assert_eq!(id.distance(256.0 + 3.0, 256.0 + 4.0), 5.0);
    }

    #[test]
    fn the_block_under_the_player_comes_first_and_in_full() {
        let plan = Ring::default().plan(
            &grid(6),
            &BTreeMap::new(),
            &one((300.0, 300.0), (300.0, 200.0)),
        );
        assert_eq!(
            plan.first(),
            Some(&Step::Load(BlockId { x: 1, z: 1 }, Detail::Full))
        );
        let first_far = plan
            .iter()
            .position(|s| matches!(s, Step::Load(_, Detail::Far)));
        let last_full = plan
            .iter()
            .rposition(|s| matches!(s, Step::Load(_, Detail::Full)));
        assert!(first_far > last_full);
    }

    #[test]
    fn crossing_a_border_back_and_forth_loads_nothing_twice() {
        let ring = Ring::default();
        let blocks = grid(8);
        let mut held = BTreeMap::new();
        for x in [250.0, 262.0] {
            let plan = ring.plan(&blocks, &held, &one((x, 100.0), (x, 100.0)));
            apply(&mut held, &plan);
        }
        for x in [250.0, 262.0, 249.0, 263.0] {
            let plan = ring.plan(&blocks, &held, &one((x, 100.0), (x, 100.0)));
            assert_eq!(plan, Vec::new(), "at {x}");
        }
    }

    #[test]
    fn a_long_drive_holds_a_bounded_number_of_full_blocks() {
        let ring = Ring::default();
        let blocks = grid(12);
        let mut held = BTreeMap::new();
        for step in 0..400 {
            let at = (-2_000.0 + step as f32 * 10.0, 120.0);
            let plan = ring.plan(&blocks, &held, &one(at, (at.0 + 100.0, at.1)));
            apply(&mut held, &plan);
            let full = full(&held);
            assert!(full.contains(&BlockId::containing(at.0, at.1)));
            assert!(full.len() <= 20, "{}", full.len());
        }
    }

    #[test]
    fn players_far_apart_each_have_their_streets() {
        let ring = Ring::default();
        let blocks = grid(40);
        let mut held = BTreeMap::new();
        let homes = [(-8_000.0, 0.0), (100.0, 100.0), (7_000.0, -9_000.0)];
        let players = homes.map(|here| Watcher { here, ahead: here });
        let plan = ring.plan(&blocks, &held, &players);
        apply(&mut held, &plan);
        for (x, z) in homes {
            assert!(full(&held).contains(&BlockId::containing(x, z)), "{x} {z}");
        }
        // One of them leaves the game: only those streets go.
        let plan = ring.plan(&blocks, &held, &players[..2]);
        apply(&mut held, &plan);
        let left = full(&held);
        assert!(left.contains(&BlockId::containing(-8_000.0, 0.0)));
        assert!(!left.contains(&BlockId::containing(7_000.0, -9_000.0)));
    }
}
