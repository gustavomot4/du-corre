//! Things found by where they are, whatever the size of the map: whoever asks
//! many times per second never walks through the whole city.

use std::collections::HashMap;

/// Indices kept by squares of the ground, (x, z).
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    side_m: f32,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl Default for Grid {
    fn default() -> Self {
        Self::new(48.0)
    }
}

impl Grid {
    pub fn new(side_m: f32) -> Self {
        Self {
            side_m,
            cells: HashMap::new(),
        }
    }

    /// Keeps `index` where a line runs. Indices have to come in rising order.
    pub fn add_line(&mut self, index: u32, line: impl IntoIterator<Item = [f32; 2]>) {
        let mut line = line.into_iter();
        let Some(mut a) = line.next() else {
            return;
        };
        self.add_box(index, a, a);
        for b in line {
            // In pieces, or a long slanted stretch would fill the box around it.
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            let pieces = (long / self.side_m).ceil().max(1.0);
            let spot = |k: f32| [0, 1].map(|i| a[i] + (b[i] - a[i]) * k / pieces);
            for k in 0..pieces as usize {
                let (from, to) = (spot(k as f32), spot(k as f32 + 1.0));
                let low = [0, 1].map(|i| from[i].min(to[i]));
                let high = [0, 1].map(|i| from[i].max(to[i]));
                self.add_box(index, low, high);
            }
            a = b;
        }
    }

    fn add_box(&mut self, index: u32, low: [f32; 2], high: [f32; 2]) {
        // A hair wider, against the rounding of whoever measures.
        let (low, high) = (low.map(|v| v - 0.01), high.map(|v| v + 0.01));
        for cell in self.cells_of(low, high) {
            let list = self.cells.entry(cell).or_default();
            if list.last() != Some(&index) {
                list.push(index);
            }
        }
    }

    fn cells_of(&self, low: [f32; 2], high: [f32; 2]) -> impl Iterator<Item = (i32, i32)> + use<> {
        let cell = |p: [f32; 2]| p.map(|v| (v / self.side_m).floor() as i32);
        let (low, high) = (cell(low), cell(high));
        (low[0]..=high[0]).flat_map(move |x| (low[1]..=high[1]).map(move |z| (x, z)))
    }

    /// Everything that may reach into a box, and some that do not quite: once
    /// each, in rising order.
    pub fn within(&self, low: [f32; 2], high: [f32; 2]) -> Vec<u32> {
        let mut out: Vec<u32> = self
            .cells_of(low, high)
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Everything that may be closer than `reach_m` to `at`, as `within` does.
    pub fn around(&self, at: [f32; 2], reach_m: f32) -> Vec<u32> {
        self.within(at.map(|v| v - reach_m), at.map(|v| v + reach_m))
    }

    /// The least of `measure`, a distance to `at`, among everything there is.
    pub fn nearest<T: Copy>(
        &self,
        at: [f32; 2],
        mut measure: impl FnMut(u32) -> Option<(f32, T)>,
    ) -> Option<T> {
        // Wider and wider, and in the end the whole map.
        for reach in [self.side_m, self.side_m * 4.0, self.side_m * 16.0, 1e5] {
            let mut best: Option<(f32, T)> = None;
            for index in self.near_or_all(at, reach) {
                if let Some((away, found)) = measure(index)
                    && best.is_none_or(|(least, _)| away < least)
                {
                    best = Some((away, found));
                }
            }
            if let Some((away, found)) = best
                && (away <= reach || reach >= 1e5)
            {
                return Some(found);
            }
        }
        None
    }

    fn near_or_all(&self, at: [f32; 2], reach: f32) -> Vec<u32> {
        if reach < 1e5 {
            return self.around(at, reach);
        }
        let mut out: Vec<u32> = self.cells.values().flatten().copied().collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        let mut grid = Grid::new(10.0);
        grid.add_line(0, [[0.0, 0.0], [100.0, 100.0]]);
        grid.add_line(1, [[5.0, 0.0], [5.0, 40.0]]);
        grid.add_line(2, [[-400.0, 0.0], [-400.0, 3.0]]);
        grid
    }

    #[test]
    fn what_is_near_comes_once_and_in_order() {
        assert_eq!(grid().around([4.0, 4.0], 12.0), [0, 1]);
        assert_eq!(grid().around([95.0, 95.0], 1.0), [0]);
        // The box around a slanted line is not the line.
        assert!(grid().around([95.0, 5.0], 5.0).is_empty());
        assert!(grid().around([200.0, 0.0], 5.0).is_empty());
    }

    #[test]
    fn the_nearest_is_found_however_far_it_is() {
        let to_the_third = |at: [f32; 2]| {
            grid().nearest(at, |i| {
                let x = [f32::INFINITY, 5.0, -400.0][i as usize];
                Some(((at[0] - x).abs(), i))
            })
        };
        assert_eq!(to_the_third([12.0, 3.0]), Some(1));
        assert_eq!(to_the_third([-3000.0, 3.0]), Some(2));
        assert_eq!(Grid::default().nearest([0.0; 2], |i| Some((0.0, i))), None);
    }
}
