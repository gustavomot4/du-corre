//! Polygon set operations on a fixed grid of 1/4096 m.
//!
//! Every polygon of the ground lives on the same integer lattice, so the 4 m
//! grid and the 256 m block borders are exact numbers and two blocks cut along
//! the same line get the same points. 1/4096 m is also exact in `f32` within a
//! block, so nothing moves when the mesh is written.

use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::core::simplify::Simplify;
use i_overlay::core::single::SingleIntOverlay;
use i_overlay::i_float::int::angle::Angle;
use i_overlay::i_float::int::point::IntPoint;
use i_overlay::mesh::int::arc::ArcOptions;
use i_overlay::mesh::int::outline::offset::IntOutlineOffset;
use i_overlay::mesh::int::style::{IntLineJoin, IntOutlineStyle};
use i_overlay::string::slice::IntSlice;
use i_triangle::int::triangulatable::IntTriangulatable;

use crate::geo::{P2, Rect, area2};

pub const UNITS_PER_M: f64 = 4096.0;

pub type Pt = IntPoint<i32>;
/// Outer ring counter-clockwise in (x, z), then holes clockwise.
pub type Shape = Vec<Vec<Pt>>;
pub type Shapes = Vec<Shape>;

pub fn pt(p: P2) -> Pt {
    Pt::new(
        (p[0] * UNITS_PER_M).round() as i32,
        (p[1] * UNITS_PER_M).round() as i32,
    )
}

pub fn p2(p: Pt) -> P2 {
    [f64::from(p.x) / UNITS_PER_M, f64::from(p.y) / UNITS_PER_M]
}

/// A single ring, turned counter-clockwise so overlapping pieces add up
/// instead of cancelling under the non-zero rule.
pub fn piece(ring: &[P2]) -> Shape {
    let mut points: Vec<Pt> = ring.iter().map(|p| pt(*p)).collect();
    if area2(ring) < 0.0 {
        points.reverse();
    }
    vec![points]
}

pub fn rect(r: &Rect) -> Shapes {
    vec![piece(&[
        r.min,
        [r.max[0], r.min[1]],
        r.max,
        [r.min[0], r.max[1]],
    ])]
}

/// Rings that follow the even-odd rule (footprints with courtyards).
pub fn from_rings(rings: &[Vec<P2>]) -> Shapes {
    let shape: Shape = rings
        .iter()
        .map(|r| r.iter().map(|p| pt(*p)).collect())
        .collect();
    shape.simplify(FillRule::EvenOdd, Default::default())
}

pub fn union(shapes: &Shapes) -> Shapes {
    shapes.simplify(FillRule::NonZero, Default::default())
}

pub fn subtract(a: &Shapes, b: &Shapes) -> Shapes {
    a.overlay(b, OverlayRule::Difference, FillRule::NonZero)
}

pub fn intersect(a: &Shapes, b: &Shapes) -> Shapes {
    a.overlay(b, OverlayRule::Intersect, FillRule::NonZero)
}

pub fn join(a: &Shapes, b: &Shapes) -> Shapes {
    a.overlay(b, OverlayRule::Union, FillRule::NonZero)
}

/// Grows (or shrinks, when negative) by `by_m` with round corners.
pub fn offset(shapes: &Shapes, by_m: f64) -> Shapes {
    let arc = ArcOptions {
        max_step: Angle::from_bits(u32::MAX / 24),
        ..ArcOptions::default()
    };
    let style = IntOutlineStyle::new((by_m * UNITS_PER_M).round() as i32)
        .line_join(IntLineJoin::Round(arc));
    // The only error is leaving the coordinate range, 260 km away.
    shapes.outline(&style).unwrap_or_default()
}

/// Rounds the corners of the empty side: grow, then shrink back.
pub fn close(shapes: &Shapes, radius_m: f64) -> Shapes {
    offset(&offset(shapes, radius_m), -radius_m)
}

fn ring_area(ring: &[Pt]) -> f64 {
    let mut sum = 0i64;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        sum += i64::from(a.x) * i64::from(b.y) - i64::from(a.y) * i64::from(b.x);
    }
    sum as f64 / (2.0 * UNITS_PER_M * UNITS_PER_M)
}

pub fn shape_area(shape: &Shape) -> f64 {
    shape.iter().map(|r| ring_area(r)).sum()
}

pub fn area(shapes: &Shapes) -> f64 {
    shapes.iter().map(shape_area).sum()
}

pub fn keep_larger_than(mut shapes: Shapes, area_m2: f64) -> Shapes {
    shapes.retain(|s| shape_area(s) > area_m2);
    shapes
}

pub fn bounds(shape: &Shape) -> Rect {
    let mut r = Rect::EMPTY;
    for p in shape.iter().flatten() {
        r.grow_to(p2(*p));
    }
    r
}

pub fn to_rings(shape: &Shape) -> Vec<Vec<P2>> {
    shape
        .iter()
        .map(|r| r.iter().map(|p| p2(*p)).collect())
        .collect()
}

/// Cuts into pieces along the lines.
pub fn slice(shapes: &Shapes, lines: &[[Pt; 2]]) -> Shapes {
    shapes.slice_by_lines(lines, FillRule::NonZero)
}

/// Triangles, counter-clockwise in (x, z): the up-facing front face in Godot.
pub fn triangulate(shape: &Shape, mut emit: impl FnMut([Pt; 3])) {
    if let [ring] = shape.as_slice()
        && ring.len() == 3
    {
        emit([ring[0], ring[1], ring[2]]);
        return;
    }
    let raw = shape.triangulate();
    let points = raw.points();
    for t in raw.triangle_indices::<u32>().as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| points[i as usize]);
        let twice = i64::from(b.x - a.x) * i64::from(c.y - a.y)
            - i64::from(b.y - a.y) * i64::from(c.x - a.x);
        match twice.signum() {
            1 => emit([a, b, c]),
            -1 => emit([a, c, b]),
            _ => {}
        }
    }
}

/// Douglas-Peucker on every ring; rings that collapse disappear.
pub fn simplify(shapes: &Shapes, tolerance_m: f64) -> Shapes {
    let mut out: Shapes = Vec::with_capacity(shapes.len());
    for shape in shapes {
        let mut kept: Shape = Vec::new();
        for (i, ring) in shape.iter().enumerate() {
            let ring = simplify_ring(ring, tolerance_m);
            if ring.len() >= 3 {
                kept.push(ring);
            } else if i == 0 {
                break;
            }
        }
        if !kept.is_empty() {
            out.push(kept);
        }
    }
    // Thinning may make two edges cross; the union repairs that.
    union(&out)
}

pub fn simplify_ring(ring: &[Pt], tolerance_m: f64) -> Vec<Pt> {
    if ring.len() < 4 {
        return ring.to_vec();
    }
    let points: Vec<P2> = ring.iter().map(|p| p2(*p)).collect();
    // Start from the two points farthest apart along x + z, which are corners.
    let key = |p: &P2| p[0] + 0.618 * p[1];
    let (mut lo, mut hi) = (0, 0);
    for i in 1..points.len() {
        if key(&points[i]) < key(&points[lo]) {
            lo = i;
        }
        if key(&points[i]) > key(&points[hi]) {
            hi = i;
        }
    }
    let n = points.len();
    let mut keep = vec![false; n];
    keep[lo] = true;
    keep[hi] = true;
    let mut stack = vec![(lo, hi), (hi, lo + n)];
    if hi < lo {
        stack = vec![(hi, lo), (lo, hi + n)];
    }
    while let Some((a, b)) = stack.pop() {
        let (mut worst, mut at) = (tolerance_m, None);
        for i in a + 1..b {
            let (_, d) = crate::geo::project(points[i % n], points[a % n], points[b % n]);
            if d > worst {
                (worst, at) = (d, Some(i));
            }
        }
        if let Some(i) = at {
            keep[i % n] = true;
            stack.push((a, i));
            stack.push((i, b));
        }
    }
    ring.iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(p, _)| *p)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: f64, z: f64, side: f64) -> Shapes {
        rect(&Rect {
            min: [x, z],
            max: [x + side, z + side],
        })
    }

    #[test]
    fn set_operations_keep_areas() {
        let (a, b) = (square(0.0, 0.0, 10.0), square(5.0, 5.0, 10.0));
        assert!((area(&join(&a, &b)) - 175.0).abs() < 1e-6);
        assert!((area(&subtract(&a, &b)) - 75.0).abs() < 1e-6);
        assert!((area(&intersect(&a, &b)) - 25.0).abs() < 1e-6);
        let grown = area(&offset(&a, 2.0));
        assert!(
            (grown - (100.0 + 80.0 + 4.0 * core::f64::consts::PI)).abs() < 0.4,
            "{grown}"
        );
        // A gap of 1 m closes with a radius of 0.6 m; one of 3 m stays.
        let beside = |x: f64| vec![a[0].clone(), square(x, 0.0, 10.0)[0].clone()];
        assert_eq!(close(&beside(11.0), 0.6).len(), 1);
        assert_eq!(close(&beside(13.0), 0.6).len(), 2);
    }

    #[test]
    fn slicing_and_triangulating_preserve_the_area() {
        let ring = square(0.0, 0.0, 12.0);
        let hole = square(3.0, 3.0, 5.0);
        let holed = subtract(&ring, &hole);
        let mut lines = Vec::new();
        for k in 1..3 {
            let c = f64::from(k) * 4.0;
            lines.push([pt([c, 0.0]), pt([c, 12.0])]);
            lines.push([pt([0.0, c]), pt([12.0, c])]);
        }
        let parts = slice(&holed, &lines);
        assert!(parts.len() >= 8);
        let mut total = 0.0;
        for part in &parts {
            triangulate(part, |[a, b, c]| {
                let t = area2(&[p2(a), p2(b), p2(c)]);
                assert!(t > 0.0);
                total += t / 2.0;
            });
        }
        assert!((total - 119.0).abs() < 1e-3, "{total}");
    }

    #[test]
    fn simplifying_drops_only_what_is_within_tolerance() {
        let ring = piece(&[
            [0.0, 0.0],
            [5.0, 0.01],
            [10.0, 0.0],
            [10.0, 10.0],
            [0.0, 10.0],
        ]);
        assert_eq!(simplify_ring(&ring[0], 0.05).len(), 4);
        assert_eq!(simplify_ring(&ring[0], 0.001).len(), 5);
    }
}
