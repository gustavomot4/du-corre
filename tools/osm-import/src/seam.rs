//! Where two areas meet. Each is made by itself and at another time, so the
//! heights along the border are written down once, and both sides keep to them.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;

use crate::error::{ImportError, Result};
use crate::geo::{P2, Region, lerp, sub};
use crate::terrain::{CELL_M, Terrain};

/// How far from the border the ground leans towards it, m.
const REACH_M: f64 = 110.0;

/// Heights in millimetres on the nodes of the terrain, by column and row
/// counted from the origin of the world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Seam(HashMap<(i32, i32), i32>);

impl Seam {
    /// The nodes on the border of the region with its open neighbours and one
    /// more on each side, which is what the light on the ground depends on.
    pub fn take(terrain: &Terrain, region: Region) -> Self {
        let mut out = HashMap::new();
        for (a, b) in region.seams() {
            let along = sub(b, a);
            let count = (along[0].abs().max(along[1].abs()) / CELL_M).round() as i32;
            let aside = [i32::from(along[0] == 0.0), i32::from(along[1] == 0.0)];
            for k in 0..=count {
                let p = lerp(a, b, f64::from(k) / f64::from(count));
                for side in -1..=1 {
                    let node: P2 =
                        [0, 1].map(|axis| p[axis] + f64::from(side * aside[axis]) * CELL_M);
                    let id = node.map(|v| (v / CELL_M).round() as i32);
                    let mm = (terrain.height(node) * 1000.0).round() as i32;
                    out.insert((id[0], id[1]), mm);
                }
            }
        }
        Self(out)
    }

    pub fn read(path: &Path) -> Result<Self> {
        if !path.is_file() {
            return Err(ImportError::NoSeam(path.to_owned()));
        }
        let text = std::fs::read_to_string(path).map_err(ImportError::io(path))?;
        Self::from_text(&text).ok_or_else(|| ImportError::Area {
            path: path.to_owned(),
            what: "a line is not three whole numbers".to_owned(),
        })
    }

    fn from_text(text: &str) -> Option<Self> {
        let lines = text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty());
        lines
            .map(|line| {
                let mut words = line.split(' ').map(|w| w.parse::<i32>().ok());
                match (words.next()??, words.next()??, words.next()??, words.next()) {
                    (x, z, mm, None) => Some(((x, z), mm)),
                    _ => None,
                }
            })
            .collect::<Option<_>>()
            .map(Self)
    }

    pub fn to_text(&self) -> String {
        let mut all: Vec<_> = self.0.iter().map(|((x, z), mm)| (*z, *x, *mm)).collect();
        all.sort_unstable();
        let mut out = format!(
            "# Ground along the border of two areas: column and row, {CELL_M} m each, and mm.\n\
             # Written by `osm-import seam`. Both areas are fitted to it: do not make it again\n\
             # without building both.\n"
        );
        for (z, x, mm) in all {
            let _ = writeln!(out, "{x} {z} {mm}");
        }
        out
    }

    /// Whether it has a height for every node of the border.
    #[cfg(test)]
    pub fn covers(&self, region: Region) -> bool {
        let flat = Terrain::sample(&region.rect(), |_| 0.0);
        Self::take(&flat, region)
            .0
            .keys()
            .all(|k| self.0.contains_key(k))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

/// Bends the terrain so that it passes through the seams, and gives back the
/// largest step that it had to make up for, m.
pub fn settle(terrain: &mut Terrain, seams: &[Seam]) -> f64 {
    let column = |v: f64| (v / CELL_M).round() as i32;
    let first = terrain.origin.map(column);
    let (nx, nz) = (terrain.nx as i32, terrain.nz as i32);
    let place = |x: i32, z: i32| {
        let (i, j) = (x - first[0], z - first[1]);
        ((0..nx).contains(&i) && (0..nz).contains(&j)).then(|| (j * nx + i) as usize)
    };
    let reach = (REACH_M / CELL_M).floor() as i32;
    // The sum of what the nodes of the seams ask, the sum of how much they
    // count, and how far the nearest is, by node.
    let mut asked: HashMap<usize, (f64, f64, f64)> = HashMap::new();
    let mut fixed: HashMap<usize, f64> = HashMap::new();
    let mut worst = 0.0f64;
    let mut all: Vec<_> = seams.iter().flat_map(|s| &s.0).collect();
    all.sort_unstable();
    for ((x, z), mm) in all {
        let Some(k) = place(*x, *z) else {
            continue;
        };
        let height = f64::from(*mm) / 1000.0;
        let by = height - terrain.heights[k];
        worst = worst.max(by.abs());
        fixed.insert(k, height);
        for dz in -reach..=reach {
            for dx in -reach..=reach {
                let away = f64::from(dx * dx + dz * dz);
                if away > f64::from(reach * reach) || away == 0.0 {
                    continue;
                }
                if let Some(k) = place(x + dx, z + dz) {
                    let near = asked.entry(k).or_insert((0.0, 0.0, f64::MAX));
                    let count = away.powf(-1.5);
                    near.0 += by * count;
                    near.1 += count;
                    near.2 = near.2.min(away.sqrt());
                }
            }
        }
    }
    for (k, (sum, count, away)) in asked {
        let t = 1.0 - (away / f64::from(reach)).min(1.0);
        terrain.heights[k] += sum / count * t * t * (3.0 - 2.0 * t);
    }
    for (k, height) in fixed {
        terrain.heights[k] = height;
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::Rect;

    fn ground(height: impl Fn(P2) -> f64) -> Terrain {
        let around = Rect {
            min: [0.0, 0.0],
            max: [512.0, 512.0],
        };
        Terrain::sample(&around, height)
    }

    #[test]
    fn both_sides_of_a_border_end_up_at_the_same_height() {
        let north = Region::new(0, 1, 0, 0).open_to(vec![Region::new(0, 1, 1, 1)]);
        let old = ground(|p| p[0] * 0.02);
        let seam = Seam::take(&old, north);
        // Two sides of 256 m on three rows, with the node they share once.
        assert_eq!(seam.len(), 129 * 3);
        assert_eq!(Seam::from_text(&seam.to_text()), Some(seam.clone()));
        let mut new = ground(|p| p[0] * 0.02 + 0.4 + 0.001 * p[1]);
        let step = settle(&mut new, std::slice::from_ref(&seam));
        assert!((step - 0.66).abs() < 0.001, "{step}");
        for x in [0.0, 130.0, 507.0] {
            assert!((new.height([x, 256.0]) - old.height([x, 256.0])).abs() < 0.001);
            // Nothing breaks on the way, and farther away nothing moved.
            for z in 100..420 {
                let h = |z: i32| new.height([x, f64::from(z)]);
                assert!((h(z + 1) - 2.0 * h(z) + h(z - 1)).abs() < 0.01, "{x} {z}");
            }
            assert!((new.height([x, 500.0]) - (x * 0.02 + 0.9)).abs() < 1e-9);
        }
        // The side that wrote it down does not move at all.
        let mut same = old.clone();
        assert!(settle(&mut same, &[seam]) < 0.001);
    }

    #[test]
    fn a_broken_line_is_refused() {
        for text in ["1 2", "1 2 3 4", "1 2 x"] {
            assert_eq!(Seam::from_text(text), None);
        }
    }
}
