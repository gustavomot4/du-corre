//! Lines on the road. x points east, y up and z south, metres; headings and
//! distances along a line ignore the slope, which streets keep small.

pub type Point = [f32; 3];

/// Where a car's axles stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub front: Point,
    pub rear: Point,
}

impl Pose {
    pub fn middle(&self) -> Point {
        [0, 1, 2].map(|i| (self.front[i] + self.rear[i]) * 0.5)
    }

    /// Unit heading on the ground, (x, z).
    pub fn heading(&self) -> [f32; 2] {
        direction(self.rear, self.front)
    }
}

pub fn direction(a: Point, b: Point) -> [f32; 2] {
    let d = [b[0] - a[0], b[2] - a[2]];
    let length = d[0].hypot(d[1]).max(1e-6);
    [d[0] / length, d[1] / length]
}

pub fn distance(a: Point, b: Point) -> f32 {
    (b[0] - a[0]).hypot(b[2] - a[2])
}

pub fn lerp(a: Point, b: Point, t: f32) -> Point {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

pub fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// To the right of a heading, seen from above.
pub fn right(d: [f32; 2]) -> [f32; 2] {
    [-d[1], d[0]]
}

/// A polyline measured along its length.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub points: Vec<Point>,
    along: Vec<f32>,
}

/// The closest place of a line to a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nearest {
    pub along: f32,
    pub distance: f32,
}

impl Line {
    pub fn new(points: Vec<Point>) -> Self {
        let mut along = Vec::with_capacity(points.len());
        let mut sum = 0.0;
        for (i, p) in points.iter().enumerate() {
            if i > 0 {
                sum += distance(points[i - 1], *p);
            }
            along.push(sum);
        }
        Self { points, along }
    }

    pub fn length(&self) -> f32 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The corners of the box around it, (x, z).
    pub fn bounds(&self) -> ([f32; 2], [f32; 2]) {
        let mut low = [f32::INFINITY; 2];
        let mut high = [f32::NEG_INFINITY; 2];
        for p in &self.points {
            for (k, v) in [p[0], p[2]].into_iter().enumerate() {
                low[k] = low[k].min(v);
                high[k] = high[k].max(v);
            }
        }
        (low, high)
    }

    fn segment(&self, s: f32) -> usize {
        self.along
            .partition_point(|a| *a <= s)
            .clamp(1, self.points.len().max(2) - 1)
            - 1
    }

    pub fn at(&self, s: f32) -> Point {
        let i = self.segment(s);
        let (Some(a), Some(b)) = (self.points.get(i), self.points.get(i + 1)) else {
            return self.points.first().copied().unwrap_or_default();
        };
        let span = (self.along[i + 1] - self.along[i]).max(1e-6);
        lerp(*a, *b, ((s - self.along[i]) / span).clamp(0.0, 1.0))
    }

    pub fn heading(&self, s: f32) -> [f32; 2] {
        let i = self.segment(s);
        match (self.points.get(i), self.points.get(i + 1)) {
            (Some(a), Some(b)) => direction(*a, *b),
            _ => [0.0, -1.0],
        }
    }

    /// The closest place to `p`, looking only from `from` onwards.
    pub fn nearest(&self, p: Point, from: f32) -> Option<Nearest> {
        let mut best: Option<Nearest> = None;
        for i in 0..self.points.len().saturating_sub(1) {
            if self.along[i + 1] < from {
                continue;
            }
            let (a, b) = (self.points[i], self.points[i + 1]);
            let d = [b[0] - a[0], b[2] - a[2]];
            let length2 = dot(d, d).max(1e-9);
            let t = (dot([p[0] - a[0], p[2] - a[2]], d) / length2).clamp(0.0, 1.0);
            let along = (self.along[i] + t * (self.along[i + 1] - self.along[i])).max(from);
            let found = Nearest {
                along,
                distance: distance(p, self.at(along)),
            };
            if best.is_none_or(|b| found.distance < b.distance) {
                best = Some(found);
            }
        }
        best
    }

    /// The stretch from `a` to `b`, moved `aside` metres to the right.
    pub fn stretch(&self, a: f32, b: f32, aside: f32) -> Vec<Point> {
        let mut marks = vec![a];
        marks.extend(
            self.along
                .iter()
                .copied()
                .filter(|s| *s > a + 0.3 && *s < b - 0.3),
        );
        marks.push(b);
        marks
            .iter()
            .map(|s| {
                // The bisector at a bend, or the lane would cut the corner.
                let before = self.heading((s - 0.05).max(0.0));
                let after = self.heading((s + 0.05).min(self.length()));
                let way = [before[0] + after[0], before[1] + after[1]];
                let size = way[0].hypot(way[1]).max(1e-3);
                let n = right([way[0] / size, way[1] / size]);
                let p = self.at(*s);
                [p[0] + n[0] * aside, p[1], p[2] + n[1] * aside]
            })
            .collect()
    }
}

/// A smooth way from one heading to another.
pub fn curve(from: Point, out: [f32; 2], to: Point, into: [f32; 2]) -> Vec<Point> {
    let reach = distance(from, to) * 0.42;
    let a = [from[0] + out[0] * reach, from[1], from[2] + out[1] * reach];
    let b = [to[0] - into[0] * reach, to[1], to[2] - into[1] * reach];
    let steps = ((distance(from, to) / 1.5).ceil() as usize).clamp(2, 24);
    (0..=steps)
        .map(|k| {
            let t = k as f32 / steps as f32;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let mut p =
                [0, 1, 2].map(|i| w[0] * from[i] + w[1] * a[i] + w[2] * b[i] + w[3] * to[i]);
            p[1] = from[1] + (to[1] - from[1]) * t;
            p
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_gives_places_headings_and_the_closest_point() {
        let line = Line::new(vec![[0.0, 0.0, 0.0], [10.0, 1.0, 0.0], [10.0, 1.0, 10.0]]);
        assert_eq!(line.length(), 20.0);
        assert_eq!(line.at(5.0), [5.0, 0.5, 0.0]);
        assert_eq!(line.heading(15.0), [0.0, 1.0]);
        assert_eq!(line.at(99.0), [10.0, 1.0, 10.0]);
        let near = line.nearest([4.0, 0.0, 2.0], 0.0);
        assert!(near.is_some_and(|n| n.along == 4.0 && n.distance == 2.0));
        // Looking only ahead, the same point is seen from the second half.
        let ahead = line.nearest([4.0, 0.0, 2.0], 11.0);
        assert!(ahead.is_some_and(|n| n.along >= 11.0 && n.distance > 5.0));
    }

    #[test]
    fn a_lane_beside_the_line_is_on_its_right() {
        let line = Line::new(vec![[0.0, 0.0, 0.0], [0.0, 0.0, 50.0]]);
        // Heading south, the right-hand side is west.
        assert_eq!(
            line.stretch(5.0, 45.0, 2.0),
            vec![[-2.0, 0.0, 5.0], [-2.0, 0.0, 45.0]]
        );
    }

    #[test]
    fn a_turn_leaves_and_arrives_along_the_streets() {
        let turn = Line::new(curve(
            [0.0, 0.0, 0.0],
            [0.0, -1.0],
            [8.0, 0.4, -8.0],
            [1.0, 0.0],
        ));
        assert!(turn.heading(0.0)[1] < -0.95);
        assert!(turn.heading(turn.length())[0] > 0.95);
        assert!((11.0..14.0).contains(&turn.length()), "{}", turn.length());
    }
}
