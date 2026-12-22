//! A path for a driver to follow, with the speed each stretch allows.
//!
//! The points are resampled at an even spacing, so distances along the route
//! map straight to indices. Each sample keeps the horizontal radius of the
//! bend and a speed profile that already includes the braking needed for the
//! bends and limits ahead.

use dc_core::frame::Vec3;

use crate::spec::GRAVITY;

/// Distance between resampled points, m.
pub const SPACING_M: f32 = 1.0;

/// Half the chord used to measure a bend's radius, m. Long enough to ignore
/// the small kinks of a polyline, short enough for a 15 m hairpin.
const RADIUS_SPAN_M: f32 = 6.0;

/// Radius reported for a straight, m.
const STRAIGHT_RADIUS_M: f32 = 10_000.0;

/// Window searched around the last known position, m.
const TRACKING_WINDOW_M: f32 = 40.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// Fewer than two distinct points, or a route shorter than one sample.
    TooShort,
    /// A point or a limit is NaN or infinite.
    NonFinite,
}

impl core::fmt::Display for RouteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooShort => f.write_str("route needs at least two points a few metres apart"),
            Self::NonFinite => f.write_str("route has a non-finite value"),
        }
    }
}

impl std::error::Error for RouteError {}

/// How fast the profile lets a car go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedPlan {
    /// Sideways acceleration allowed in bends, m/s².
    pub lateral_mps2: f32,
    /// Deceleration planned before bends and limits, m/s².
    pub brake_mps2: f32,
    /// Top speed anywhere on the route, m/s.
    pub max_mps: f32,
}

impl Default for SpeedPlan {
    fn default() -> Self {
        Self {
            lateral_mps2: 0.8 * GRAVITY,
            brake_mps2: 5.0,
            max_mps: 160.0 / 3.6,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Route {
    points: Vec<Vec3>,
    /// Actual spacing: SPACING_M stretched so the samples fit the length.
    spacing: f32,
    radius: Vec<f32>,
    limit: Vec<f32>,
    speed: Vec<f32>,
    closed: bool,
    plan: SpeedPlan,
}

impl Route {
    /// Builds a route through `points`. A closed route joins the last point
    /// back to the first; an open one ends with the car stopped.
    pub fn new(points: &[Vec3], closed: bool, plan: SpeedPlan) -> Result<Self, RouteError> {
        if points.iter().any(|p| !p.is_finite())
            || !(plan.lateral_mps2.is_finite()
                && plan.brake_mps2.is_finite()
                && plan.max_mps.is_finite())
        {
            return Err(RouteError::NonFinite);
        }
        let (points, spacing) = resample(points, closed)?;
        let count = points.len();
        let mut route = Self {
            spacing,
            radius: vec![STRAIGHT_RADIUS_M; count],
            limit: vec![f32::INFINITY; count],
            speed: vec![0.0; count],
            points,
            closed,
            plan,
        };
        route.measure_bends();
        route.plan_speed();
        Ok(route)
    }

    /// Length along the route, m. A closed route includes the closing leg.
    pub fn length(&self) -> f32 {
        if self.closed {
            self.points.len() as f32 * self.spacing
        } else {
            (self.points.len() - 1) as f32 * self.spacing
        }
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Caps the speed between two distances along the route, then plans the
    /// braking for it. On a closed route the stretch may wrap past the start.
    pub fn limit_speed(
        &mut self,
        start_m: f32,
        end_m: f32,
        max_mps: f32,
    ) -> Result<(), RouteError> {
        if !(start_m.is_finite() && end_m.is_finite() && max_mps.is_finite()) {
            return Err(RouteError::NonFinite);
        }
        let span = if self.closed {
            (end_m - start_m).rem_euclid(self.length())
        } else {
            end_m - start_m
        };
        let mut distance = 0.0;
        while distance <= span {
            let i = self.index(start_m + distance);
            self.limit[i] = self.limit[i].min(max_mps.max(0.0));
            distance += self.spacing;
        }
        self.plan_speed();
        Ok(())
    }

    /// Point at a distance along the route. Closed routes wrap; open ones
    /// clamp to their ends.
    pub fn point_at(&self, distance_m: f32) -> Vec3 {
        let (i, j, t) = self.segment(distance_m);
        self.points[i] + (self.points[j] - self.points[i]) * t
    }

    /// Unit direction of travel at a distance along the route.
    pub fn direction_at(&self, distance_m: f32) -> Vec3 {
        let (i, j, _) = self.segment(distance_m);
        let d = self.points[j] - self.points[i];
        let len = d.length();
        if len > 0.0 {
            d * (1.0 / len)
        } else {
            Vec3::ZERO
        }
    }

    /// Horizontal radius of the bend at a distance along the route, m.
    pub fn radius_at(&self, distance_m: f32) -> f32 {
        self.radius[self.index(distance_m)]
    }

    /// Speed the plan allows at a distance along the route, m/s, already
    /// slowed for every bend and limit ahead.
    pub fn speed_at(&self, distance_m: f32) -> f32 {
        let (i, j, t) = self.segment(distance_m);
        self.speed[i] + (self.speed[j] - self.speed[i]) * t
    }

    /// Distance along the route nearest to `point`. With a `hint` (the last
    /// known distance) only the stretch around it is searched, which is both
    /// cheaper and safe where the route passes close to itself.
    pub fn closest_distance(&self, point: Vec3, hint: Option<f32>) -> f32 {
        let segments = self.segment_count();
        let (first, count) = match hint {
            Some(h) if h.is_finite() => {
                let window = (TRACKING_WINDOW_M / self.spacing) as isize;
                let centre = (self.wrap(h) / self.spacing) as isize;
                let count = ((2 * window + 1) as usize).min(segments);
                let first = centre - window;
                if self.closed {
                    (first, count)
                } else {
                    // Slid back inside, or a route shorter than the window
                    // would be searched where it has no segments.
                    (first.clamp(0, (segments - count) as isize), count)
                }
            }
            _ => (0, segments),
        };
        let mut best = (f32::INFINITY, 0.0);
        for k in 0..count {
            let s = (first + k as isize).rem_euclid(segments as isize) as usize;
            let a = self.points[s];
            let b = self.points[(s + 1) % self.points.len()];
            let ab = b - a;
            let t = ((point - a).dot(ab) / ab.dot(ab).max(1e-6)).clamp(0.0, 1.0);
            let d = (a + ab * t - point).length();
            if d < best.0 {
                best = (d, (s as f32 + t) * self.spacing);
            }
        }
        best.1
    }

    fn segment_count(&self) -> usize {
        if self.closed {
            self.points.len()
        } else {
            self.points.len() - 1
        }
    }

    fn wrap(&self, distance_m: f32) -> f32 {
        if self.closed {
            distance_m.rem_euclid(self.length())
        } else {
            distance_m.clamp(0.0, self.length())
        }
    }

    fn index(&self, distance_m: f32) -> usize {
        let (i, j, t) = self.segment(distance_m);
        if t < 0.5 { i } else { j }
    }

    /// Indices of the segment at a distance and how far along it, 0..1.
    fn segment(&self, distance_m: f32) -> (usize, usize, f32) {
        let d = self.wrap(if distance_m.is_finite() {
            distance_m
        } else {
            0.0
        }) / self.spacing;
        let count = self.points.len();
        let i = (d.floor() as usize).min(self.segment_count().saturating_sub(1));
        let j = if self.closed {
            (i + 1) % count
        } else {
            (i + 1).min(count - 1)
        };
        (i, j, (d - i as f32).clamp(0.0, 1.0))
    }

    /// Radius at each sample. The chord of the measure already spans several
    /// samples, so a dense polyline reads smooth; a coarse one reads a little
    /// tighter at its corners, which only errs on the slow side.
    fn measure_bends(&mut self) {
        for i in 0..self.points.len() {
            self.radius[i] = self.measure_radius(i as f32 * self.spacing);
        }
    }

    fn measure_radius(&self, distance_m: f32) -> f32 {
        let flat = |p: Vec3| Vec3::new(p.x, 0.0, p.z);
        let a = flat(self.point_at(distance_m - RADIUS_SPAN_M));
        let b = flat(self.point_at(distance_m));
        let c = flat(self.point_at(distance_m + RADIUS_SPAN_M));
        // Circumradius of the three points.
        let area2 = (b - a).cross(c - a).length();
        if area2 < 1e-4 {
            return STRAIGHT_RADIUS_M;
        }
        let r = (b - a).length() * (c - b).length() * (a - c).length() / (2.0 * area2);
        r.min(STRAIGHT_RADIUS_M)
    }

    /// Corner speeds first, then a backward pass so the car can always brake
    /// down to what comes next.
    fn plan_speed(&mut self) {
        let count = self.points.len();
        for i in 0..count {
            let corner = (self.plan.lateral_mps2 * self.radius[i]).sqrt();
            self.speed[i] = corner.min(self.plan.max_mps).min(self.limit[i]).max(0.0);
        }
        if !self.closed {
            self.speed[count - 1] = 0.0;
        }
        let step = 2.0 * self.plan.brake_mps2.max(0.1) * self.spacing;
        if self.closed {
            // Twice round carries the braking for a bend just past the start.
            for k in 0..2 * count {
                let i = count - 1 - k % count;
                let next = (i + 1) % count;
                self.speed[i] = self.speed[i].min((self.speed[next].powi(2) + step).sqrt());
            }
        } else {
            for i in (0..count - 1).rev() {
                self.speed[i] = self.speed[i].min((self.speed[i + 1].powi(2) + step).sqrt());
            }
        }
    }
}

/// Points at an even spacing along the polyline, and that spacing.
fn resample(points: &[Vec3], closed: bool) -> Result<(Vec<Vec3>, f32), RouteError> {
    let mut path: Vec<Vec3> = Vec::with_capacity(points.len() + 1);
    for &p in points {
        if path.last().is_none_or(|&last| (p - last).length() > 1e-3) {
            path.push(p);
        }
    }
    if closed && path.len() > 1 && (path[0] - path[path.len() - 1]).length() <= 1e-3 {
        path.pop();
    }
    if closed && let Some(&first) = path.first() {
        path.push(first);
    }
    let total: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    if path.len() < 2 || total < 2.0 * SPACING_M {
        return Err(RouteError::TooShort);
    }
    // Closed: as many samples as fit, evenly; the last joins the first.
    // Open: both ends kept, the spacing rounded to fit.
    let samples = (total / SPACING_M).round().max(2.0) as usize;
    let step = total / samples as f32;
    let wanted = if closed { samples } else { samples + 1 };
    let mut out = Vec::with_capacity(wanted);
    let mut segment = 0;
    let mut segment_start = 0.0;
    for k in 0..wanted {
        let target = k as f32 * step;
        while segment + 2 < path.len()
            && segment_start + (path[segment + 1] - path[segment]).length() < target
        {
            segment_start += (path[segment + 1] - path[segment]).length();
            segment += 1;
        }
        let a = path[segment];
        let b = path[segment + 1];
        let len = (b - a).length().max(1e-6);
        out.push(a + (b - a) * ((target - segment_start) / len).clamp(0.0, 1.0));
    }
    Ok((out, step))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    fn circle(radius: f32, count: usize) -> Vec<Vec3> {
        (0..count)
            .map(|i| {
                let a = i as f32 / count as f32 * TAU;
                Vec3::new(radius * a.cos(), 0.0, radius * a.sin())
            })
            .collect()
    }

    #[test]
    fn closed_circle_has_its_length_and_radius() {
        let route = Route::new(&circle(50.0, 256), true, SpeedPlan::default())
            .unwrap_or_else(|e| panic!("route: {e}"));
        let expected = TAU * 50.0;
        assert!(
            (route.length() - expected).abs() < 2.0,
            "{}",
            route.length()
        );
        for d in [0.0, 80.0, 200.0] {
            assert!(
                (route.radius_at(d) - 50.0).abs() < 2.5,
                "{}",
                route.radius_at(d)
            );
        }
        let corner = (SpeedPlan::default().lateral_mps2 * 50.0).sqrt();
        assert!((route.speed_at(10.0) - corner).abs() < 0.5);
    }

    #[test]
    fn closest_distance_finds_the_point_and_wraps() {
        let route = Route::new(&circle(50.0, 64), true, SpeedPlan::default())
            .unwrap_or_else(|e| panic!("route: {e}"));
        let d = 100.0;
        let p = route.point_at(d) + Vec3::new(0.0, 0.5, 0.0);
        assert!((route.closest_distance(p, None) - d).abs() < 0.3);
        assert!((route.closest_distance(p, Some(90.0)) - d).abs() < 0.3);
        let near_start = route.point_at(route.length() - 0.5);
        let found = route.closest_distance(near_start, Some(0.5));
        assert!((found - (route.length() - 0.5)).abs() < 0.3, "{found}");
    }

    #[test]
    fn a_route_shorter_than_the_search_window_is_followed_to_its_end() {
        let points = [Vec3::ZERO, Vec3::new(0.0, 0.0, -20.0)];
        let route = Route::new(&points, false, SpeedPlan::default())
            .unwrap_or_else(|e| panic!("route: {e}"));
        for (at, hint) in [(6.0, 4.0), (19.0, 18.0), (1.0, 0.0)] {
            let found = route.closest_distance(Vec3::new(0.0, 0.0, -at), Some(hint));
            assert!((found - at).abs() < 0.01, "{found} instead of {at}");
        }
    }

    #[test]
    fn speed_drops_before_a_bend_at_the_planned_rate() {
        // 300 m straight, then a 20 m quarter turn.
        let mut points: Vec<Vec3> = (0..=30)
            .map(|i| Vec3::new(0.0, 0.0, -10.0 * i as f32))
            .collect();
        for k in 1..=20 {
            let a = k as f32 / 20.0 * core::f32::consts::FRAC_PI_2;
            points.push(Vec3::new(
                -20.0 + 20.0 * a.cos(),
                0.0,
                -300.0 - 20.0 * a.sin(),
            ));
        }
        let plan = SpeedPlan::default();
        let route = Route::new(&points, false, plan).unwrap_or_else(|e| panic!("route: {e}"));
        let corner = (plan.lateral_mps2 * 20.0).sqrt();
        let in_bend = route.speed_at(310.0);
        assert!((in_bend - corner).abs() < 1.5, "{in_bend} vs {corner}");
        // 100 m before the bend the plan allows what braking reaches.
        let before = route.speed_at(195.0);
        let reachable = (corner * corner + 2.0 * plan.brake_mps2 * 100.0).sqrt();
        assert!((before - reachable).abs() < 1.5, "{before} vs {reachable}");
        assert_eq!(
            route.speed_at(route.length()),
            0.0,
            "an open route ends stopped"
        );
        assert_eq!(route.speed_at(0.0), plan.max_mps);
    }

    #[test]
    fn limits_are_braked_for_and_can_wrap() {
        let mut route = Route::new(&circle(200.0, 128), true, SpeedPlan::default())
            .unwrap_or_else(|e| panic!("route: {e}"));
        let length = route.length();
        route
            .limit_speed(length - 5.0, 5.0, 10.0)
            .unwrap_or_else(|e| panic!("limit: {e}"));
        assert!((route.speed_at(0.0) - 10.0).abs() < 1e-3);
        assert!((route.speed_at(length - 4.0) - 10.0).abs() < 1e-3);
        let before = route.speed_at(length - 25.0);
        // 20 m of braking at 5 m/s² from 10 m/s: sqrt(100 + 200).
        assert!((before - 300f32.sqrt()).abs() < 0.5, "{before}");
    }

    #[test]
    fn bad_routes_are_rejected() {
        let p = Vec3::new(1.0, 0.0, 0.0);
        assert_eq!(
            Route::new(&[p, p], false, SpeedPlan::default()).err(),
            Some(RouteError::TooShort)
        );
        assert_eq!(
            Route::new(
                &[p, Vec3::new(f32::NAN, 0.0, 0.0)],
                false,
                SpeedPlan::default()
            )
            .err(),
            Some(RouteError::NonFinite)
        );
    }
}
