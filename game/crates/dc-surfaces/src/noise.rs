//! Noise that comes back to where it started, so that a sheet joins itself.

/// A number in 0..1 for a lattice point.
pub fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

pub fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Sixteen ways to lean, none of them along the lattice.
const WAYS: [[f32; 2]; 16] = [
    [0.9808, 0.1951],
    [0.8315, 0.5556],
    [0.5556, 0.8315],
    [0.1951, 0.9808],
    [-0.1951, 0.9808],
    [-0.5556, 0.8315],
    [-0.8315, 0.5556],
    [-0.9808, 0.1951],
    [-0.9808, -0.1951],
    [-0.8315, -0.5556],
    [-0.5556, -0.8315],
    [-0.1951, -0.9808],
    [0.1951, -0.9808],
    [0.5556, -0.8315],
    [0.8315, -0.5556],
    [0.9808, -0.1951],
];

/// Smooth noise around 0.5 over a sheet, `u` and `v` in 0..1, with `cells` across
/// and up it. Slopes on a lattice, or blots would come out square.
pub fn noise(u: f32, v: f32, cells: [i32; 2], seed: u32) -> f32 {
    let (x, y) = (u * cells[0] as f32, v * cells[1] as f32);
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let ease = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let wrap = |k: i32, n: i32| {
        if k >= n {
            k - n
        } else if k < 0 {
            k + n
        } else {
            k
        }
    };
    let at = |dx: i32, dy: i32| {
        let luck = hash(
            wrap(i as i32 + dx, cells[0]),
            wrap(j as i32 + dy, cells[1]),
            seed,
        );
        let way = WAYS[(luck * 15.999) as usize];
        way[0] * (fx - dx as f32) + way[1] * (fy - dy as f32)
    };
    let level = mix(
        mix(at(0, 0), at(1, 0), ease(fx)),
        mix(at(0, 1), at(1, 1), ease(fx)),
        ease(fy),
    );
    (0.5 + 0.85 * level).clamp(0.0, 1.0)
}

/// The pebble or the piece a point is on, in a jittered grid of `cells` a side.
pub struct Cell {
    /// Distance to the middle of the piece, in cells.
    pub middle: f32,
    /// Distance to the border with its nearest neighbour, in cells.
    pub border: f32,
    /// Where the point is from the middle, in cells.
    pub from: [f32; 2],
    /// A number of its own, 0..1.
    pub luck: f32,
}

pub fn cell(u: f32, v: f32, cells: i32, jitter: f32, seed: u32) -> Cell {
    let (x, y) = (u * cells as f32, v * cells as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let mut points = [[0.0_f32; 2]; 9];
    let mut nearest = (f32::MAX, 0, 0.0);
    for (k, point) in points.iter_mut().enumerate() {
        let (gx, gy) = (i + k as i32 % 3 - 1, j + k as i32 / 3 - 1);
        let (wx, wy) = (gx.rem_euclid(cells), gy.rem_euclid(cells));
        let shift = |s: u32| 0.5 + jitter * (hash(wx, wy, seed + s) - 0.5);
        *point = [gx as f32 + shift(1) - x, gy as f32 + shift(2) - y];
        let d = point[0] * point[0] + point[1] * point[1];
        if d < nearest.0 {
            nearest = (d, k, hash(wx, wy, seed + 3));
        }
    }
    let home = points[nearest.1];
    let mut border = f32::MAX;
    for (k, point) in points.iter().enumerate() {
        if k == nearest.1 {
            continue;
        }
        let way = [point[0] - home[0], point[1] - home[1]];
        let long = way[0].hypot(way[1]).max(1e-6);
        let half = [(point[0] + home[0]) * 0.5, (point[1] + home[1]) * 0.5];
        border = border.min((half[0] * way[0] + half[1] * way[1]) / long);
    }
    Cell {
        middle: nearest.0.sqrt(),
        border,
        from: [-home[0], -home[1]],
        luck: nearest.2,
    }
}
