//! Plane geometry in the world frame: X east, Z south, metres.

use dc_world::{BLOCK_SIZE_M, BlockId};

pub type P2 = [f64; 2];

pub fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}

pub fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn mul(a: P2, k: f64) -> P2 {
    [a[0] * k, a[1] * k]
}

pub fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

pub fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}

pub fn dist(a: P2, b: P2) -> f64 {
    len(sub(a, b))
}

pub fn lerp(a: P2, b: P2, t: f64) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// Unit vector, or zero for a zero vector.
pub fn unit(a: P2) -> P2 {
    let l = len(a);
    if l > 1e-9 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 0.0]
    }
}

/// To the right of `d` when walking along it, seen from above (X east, Z south).
pub fn right(d: P2) -> P2 {
    [-d[1], d[0]]
}

/// Nearest point of the segment: (parameter 0..1, distance).
pub fn project(p: P2, a: P2, b: P2) -> (f64, f64) {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 0.0 {
        (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (t, dist(p, lerp(a, b, t)))
}

/// Yaw of a direction, around +Y from -Z, positive to the left (`dc_world::Prop`).
pub fn yaw_of(d: P2) -> f32 {
    (-d[0]).atan2(-d[1]) as f32
}

/// Twice the signed area; positive when counter-clockwise in (x, z) axes.
pub fn area2(ring: &[P2]) -> f64 {
    let mut sum = 0.0;
    for i in 0..ring.len() {
        sum += cross(ring[i], ring[(i + 1) % ring.len()]);
    }
    sum
}

/// Even-odd test against several rings at once, so holes just work.
pub fn inside(p: P2, rings: &[Vec<P2>]) -> bool {
    let mut odd = false;
    for ring in rings {
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                odd = !odd;
            }
        }
    }
    odd
}

/// Axis-aligned box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min: P2,
    pub max: P2,
}

impl Rect {
    pub const EMPTY: Self = Self {
        min: [f64::MAX, f64::MAX],
        max: [f64::MIN, f64::MIN],
    };

    pub fn around<'a>(points: impl IntoIterator<Item = &'a P2>) -> Self {
        let mut rect = Self::EMPTY;
        for p in points {
            rect.grow_to(*p);
        }
        rect
    }

    pub fn grow_to(&mut self, p: P2) {
        for k in 0..2 {
            self.min[k] = self.min[k].min(p[k]);
            self.max[k] = self.max[k].max(p[k]);
        }
    }

    pub fn grown(self, by: f64) -> Self {
        Self {
            min: [self.min[0] - by, self.min[1] - by],
            max: [self.max[0] + by, self.max[1] + by],
        }
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        (0..2).all(|k| self.min[k] <= other.max[k] && other.min[k] <= self.max[k])
    }

    pub fn contains(&self, p: P2) -> bool {
        (0..2).all(|k| p[k] >= self.min[k] && p[k] < self.max[k])
    }
}

/// Whole blocks `x0..=x1` × `z0..=z1`, without the `gaps`: the map grows by
/// joining pieces of the city, and they do not make a rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
    pub gaps: &'static [Region],
}

impl Region {
    pub const fn new(x0: i32, x1: i32, z0: i32, z1: i32) -> Self {
        Self {
            x0,
            x1,
            z0,
            z1,
            gaps: &[],
        }
    }

    pub const fn one(id: BlockId) -> Self {
        Self::new(id.x, id.x, id.z, id.z)
    }

    pub fn has(self, id: BlockId) -> bool {
        let within = |r: &Self| (r.x0..=r.x1).contains(&id.x) && (r.z0..=r.z1).contains(&id.z);
        within(&self) && !self.gaps.iter().any(within)
    }

    pub fn blocks(self) -> impl Iterator<Item = BlockId> {
        (self.z0..=self.z1)
            .flat_map(move |z| (self.x0..=self.x1).map(move |x| BlockId { x, z }))
            .filter(move |id| self.has(*id))
    }

    /// This and one more block all around, gaps included. The list of what is
    /// still left out lives as long as the program, which asks for it once.
    pub fn beyond(self) -> Self {
        let near = |x: i32, z: i32| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dz| {
                    self.has(BlockId {
                        x: x + dx,
                        z: z + dz,
                    })
                })
            })
        };
        let gaps: Vec<Self> = (self.z0 - 1..=self.z1 + 1)
            .flat_map(|z| (self.x0 - 1..=self.x1 + 1).map(move |x| (x, z)))
            .filter(|(x, z)| !near(*x, *z))
            .map(|(x, z)| Self::one(BlockId { x, z }))
            .collect();
        Self {
            x0: self.x0 - 1,
            x1: self.x1 + 1,
            z0: self.z0 - 1,
            z1: self.z1 + 1,
            gaps: Vec::leak(gaps),
        }
    }

    /// Inside, and at least `margin` metres from where the map ends.
    pub fn holds(self, p: P2, margin: f64) -> bool {
        let side = f64::from(BLOCK_SIZE_M);
        let block = |v: f64| (v / side).floor() as i32;
        [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .into_iter()
            .all(|(x, z)| {
                self.has(BlockId {
                    x: block(p[0] + x * margin),
                    z: block(p[1] + z * margin),
                })
            })
    }

    /// The smallest box around it.
    pub fn rect(self) -> Rect {
        let b = f64::from(BLOCK_SIZE_M);
        Rect {
            min: [f64::from(self.x0) * b, f64::from(self.z0) * b],
            max: [f64::from(self.x1 + 1) * b, f64::from(self.z1 + 1) * b],
        }
    }
}

/// Equirectangular projection around the origin. Over 3 km the error against
/// the ellipsoid is a few centimetres, far below the precision of the map.
#[derive(Debug, Clone, Copy)]
pub struct Projection {
    pub lat0: f64,
    pub lon0: f64,
    per_lat: f64,
    per_lon: f64,
}

impl Projection {
    pub fn new(lat0: f64, lon0: f64) -> Self {
        let phi = lat0.to_radians();
        Self {
            lat0,
            lon0,
            // WGS 84 series for the length of one degree.
            per_lat: 111_132.92 - 559.82 * (2.0 * phi).cos() + 1.175 * (4.0 * phi).cos(),
            per_lon: 111_412.84 * phi.cos() - 93.5 * (3.0 * phi).cos(),
        }
    }

    pub fn to_world(self, lat: f64, lon: f64) -> P2 {
        [
            (lon - self.lon0) * self.per_lon,
            (self.lat0 - lat) * self.per_lat,
        ]
    }

    /// (lat, lon).
    pub fn to_geographic(self, p: P2) -> (f64, f64) {
        (
            self.lat0 - p[1] / self.per_lat,
            self.lon0 + p[0] / self.per_lon,
        )
    }
}

/// SplitMix64: the only source of variety in the importer, always seeded with
/// OpenStreetMap ids or grid cells so the same map comes out every time.
pub fn hash(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Uniform in 0..1 for the `n`-th draw of a seed.
pub fn draw(seed: u64, n: u64) -> f64 {
    (hash(seed ^ hash(n.wrapping_add(1))) >> 11) as f64 / (1u64 << 53) as f64
}

/// Items by 32 m cell, for "what is near here" questions.
#[derive(Debug, Default)]
pub struct Buckets {
    cells: std::collections::HashMap<(i32, i32), Vec<u32>>,
}

const BUCKET_M: f64 = 32.0;

impl Buckets {
    fn range(rect: &Rect) -> (i32, i32, i32, i32) {
        let f = |v: f64| (v / BUCKET_M).floor() as i32;
        (
            f(rect.min[0]),
            f(rect.max[0]),
            f(rect.min[1]),
            f(rect.max[1]),
        )
    }

    pub fn insert(&mut self, item: usize, rect: &Rect) {
        let (x0, x1, z0, z1) = Self::range(rect);
        for z in z0..=z1 {
            for x in x0..=x1 {
                self.cells.entry((x, z)).or_default().push(item as u32);
            }
        }
    }

    /// Everything whose box may touch `rect`, ascending and without repeats.
    pub fn query(&self, rect: &Rect) -> Vec<usize> {
        let (x0, x1, z0, z1) = Self::range(rect);
        let mut out = Vec::new();
        for z in z0..=z1 {
            for x in x0..=x1 {
                if let Some(items) = self.cells.get(&(x, z)) {
                    out.extend(items.iter().map(|i| *i as usize));
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn near(&self, p: P2, reach: f64) -> Vec<usize> {
        self.query(&Rect { min: p, max: p }.grown(reach))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn north_is_minus_z_and_yaw_matches_the_contract() {
        let p = Projection::new(-23.5614, -46.6559);
        let north = p.to_world(-23.5514, -46.6559);
        assert!(north[0].abs() < 1e-9 && (north[1] + 1107.7).abs() < 1.0);
        let (lat, lon) = p.to_geographic(north);
        assert!((lat + 23.5514).abs() < 1e-12 && (lon + 46.6559).abs() < 1e-12);
        // Facing north is yaw 0; facing west is a quarter turn to the left.
        assert!(yaw_of([0.0, -1.0]).abs() < 1e-6);
        assert!((yaw_of([-1.0, 0.0]) - core::f32::consts::FRAC_PI_2).abs() < 1e-6);
        // Heading north, the right-hand side is east.
        assert_eq!(right([0.0, -1.0]), [1.0, 0.0]);
    }

    #[test]
    fn buckets_find_neighbours_across_cells() {
        let mut b = Buckets::default();
        b.insert(
            7,
            &Rect {
                min: [-40.0, 0.0],
                max: [40.0, 1.0],
            },
        );
        assert_eq!(b.near([39.0, 5.0], 3.0), vec![7]);
        assert!(b.near([200.0, 200.0], 3.0).is_empty());
    }
}
