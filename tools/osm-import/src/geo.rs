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

    pub fn middle(&self) -> P2 {
        lerp(self.min, self.max, 0.5)
    }

    pub fn contains(&self, p: P2) -> bool {
        (0..2).all(|k| p[k] >= self.min[k] && p[k] < self.max[k])
    }
}

/// Whole blocks `x0..=x1` × `z0..=z1`, without the `gaps`: the map grows by
/// joining pieces of the city, and they do not make a rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub x0: i32,
    pub x1: i32,
    pub z0: i32,
    pub z1: i32,
    pub gaps: &'static [Region],
    /// Blocks of the neighbouring areas: the map goes on there, but somebody
    /// else makes them.
    pub open: &'static [Region],
    /// Where the way to a neighbour is closed all the same.
    pub shut: &'static [Rect],
}

impl Region {
    pub const fn new(x0: i32, x1: i32, z0: i32, z1: i32) -> Self {
        Self {
            x0,
            x1,
            z0,
            z1,
            gaps: &[],
            open: &[],
            shut: &[],
        }
    }

    /// From rows of blocks: z, the first and the last x. What is missing in the
    /// box around them is a gap. Nothing without a block.
    pub fn of_rows(rows: &[[i32; 3]]) -> Option<Self> {
        if rows.is_empty() || rows.iter().any(|[_, x0, x1]| x0 > x1) {
            return None;
        }
        let (z0, z1) = (
            rows.iter().map(|r| r[0]).min()?,
            rows.iter().map(|r| r[0]).max()?,
        );
        let (x0, x1) = (
            rows.iter().map(|r| r[1]).min()?,
            rows.iter().map(|r| r[2]).max()?,
        );
        let there = |x: i32, z: i32| rows.iter().any(|r| r[0] == z && (r[1]..=r[2]).contains(&x));
        let gaps: Vec<Self> = (z0..=z1)
            .flat_map(|z| (x0..=x1).map(move |x| (x, z)))
            .filter(|(x, z)| !there(*x, *z))
            .map(|(x, z)| Self::one(BlockId { x, z }))
            .collect();
        Some(Self {
            gaps: Vec::leak(gaps),
            ..Self::new(x0, x1, z0, z1)
        })
    }

    /// The same blocks, beside those of the neighbours.
    pub fn open_to(self, neighbours: Vec<Self>) -> Self {
        Self {
            open: Vec::leak(neighbours),
            ..self
        }
    }

    /// Closed to the neighbours in these places.
    pub fn shut_in(self, places: Vec<Rect>) -> Self {
        Self {
            shut: Vec::leak(places),
            ..self
        }
    }

    /// Somebody else's block, where the map goes on.
    pub fn is_open(self, id: BlockId) -> bool {
        self.open.iter().any(|r| r.has(id))
    }

    /// Whether a block of one has a side in common with a block of the other.
    pub fn touches(self, other: Self) -> bool {
        self.blocks().any(|id| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(x, z)| {
                other.has(BlockId {
                    x: id.x + x,
                    z: id.z + z,
                })
            })
        })
    }

    /// The sides of its blocks beyond which a neighbour begins.
    pub fn seams(self) -> Vec<(P2, P2)> {
        let mut out = Vec::new();
        for id in self.blocks().filter(|_| !self.open.is_empty()) {
            let Rect { min, max } = Self::one(id).rect();
            for ((x, z), side) in [
                ((0, -1), (min, [max[0], min[1]])),
                ((0, 1), ([min[0], max[1]], max)),
                ((-1, 0), (min, [min[0], max[1]])),
                ((1, 0), ([max[0], min[1]], max)),
            ] {
                if self.is_open(BlockId {
                    x: id.x + x,
                    z: id.z + z,
                }) {
                    out.push(side);
                }
            }
        }
        out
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
            gaps: Vec::leak(gaps),
            ..Self::new(self.x0 - 1, self.x1 + 1, self.z0 - 1, self.z1 + 1)
        }
    }

    /// Inside, and at least `margin` metres from where the map ends.
    pub fn holds(self, p: P2, margin: f64) -> bool {
        let side = f64::from(BLOCK_SIZE_M);
        let block = |v: f64| (v / side).floor() as i32;
        let at = |x: f64, z: f64| BlockId {
            x: block(p[0] + x * margin),
            z: block(p[1] + z * margin),
        };
        self.has(at(0.0, 0.0))
            && [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
                .into_iter()
                .map(|(x, z)| at(x, z))
                .all(|id| self.has(id) || self.is_open(id))
    }

    /// A point on the border with a neighbour, moved a little to this side of
    /// it; any other point as it is.
    pub fn on_this_side(self, p: P2) -> P2 {
        const HAIR: f64 = 0.02;
        if self.open.is_empty() {
            return p;
        }
        let block = |p: P2| BlockId::containing(p[0] as f32, p[1] as f32);
        for by in [[HAIR, 0.0], [-HAIR, 0.0], [0.0, HAIR], [0.0, -HAIR]] {
            if self.has(block(add(p, by))) && self.is_open(block(sub(p, by))) {
                return add(p, by);
            }
        }
        p
    }

    /// Where a line crosses from this side to a neighbour or back, 0..1.
    pub fn crossing(self, a: P2, b: P2) -> Option<f64> {
        if self.open.is_empty() {
            return None;
        }
        let block = |p: P2| BlockId::containing(p[0] as f32, p[1] as f32);
        let (from, to) = (block(a), block(b));
        let over = self.has(from) && self.is_open(to) || self.is_open(from) && self.has(to);
        if !over {
            return None;
        }
        let side = f64::from(BLOCK_SIZE_M);
        let (axis, line) = if from.x != to.x {
            (0, from.x.max(to.x))
        } else {
            (1, from.z.max(to.z))
        };
        Some((f64::from(line) * side - a[axis]) / (b[axis] - a[axis]))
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
#[derive(Debug, Default, Clone)]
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
#[allow(clippy::unwrap_used)]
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
    fn a_region_of_rows_is_open_only_towards_its_neighbours() {
        let id = |x: i32, z: i32| BlockId { x, z };
        assert_eq!(Region::of_rows(&[]), None);
        assert_eq!(Region::of_rows(&[[0, 2, 1]]), None);
        // Two rows, the second with a hole.
        let own = Region::of_rows(&[[0, 0, 2], [1, 0, 0], [1, 2, 2]]).unwrap();
        assert_eq!(own.blocks().count(), 5);
        assert!(own.has(id(2, 1)) && !own.has(id(1, 1)));
        let south = Region::new(0, 2, 2, 2);
        assert!(own.touches(south) && !own.touches(Region::new(5, 5, 0, 0)));
        assert!(own.seams().is_empty());
        let own = own.open_to(vec![south]);
        assert_eq!(own.seams().len(), 2);
        // Four metres from the border: the end of the map or not.
        let near = [128.0, 508.0];
        assert!(own.holds(near, 10.0));
        assert!(!own.holds([128.0, 4.0], 10.0));
        // The other side is somebody else's, however near.
        assert!(!own.holds([128.0, 516.0], 0.0));
        assert_eq!(own.crossing([10.0, 511.0], [10.0, 513.0]), Some(0.5));
        assert_eq!(own.crossing([10.0, 505.0], [10.0, 507.0]), None);
        let at = own.on_this_side([10.0, 512.0]);
        assert!(at[1] < 512.0 && at[1] > 511.9);
        assert_eq!(own.on_this_side(near), near);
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
