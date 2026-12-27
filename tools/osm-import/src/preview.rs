//! A small software rasteriser to look at the output without a GPU.

use std::path::Path;

use dc_world::{Block, Prop, PropKind, Surface};

use crate::buildings::SHOP;
use crate::dressing::Trim;
use crate::error::{ImportError, Result};

pub struct Image {
    pub w: usize,
    pub h: usize,
    pixels: Vec<[u8; 3]>,
    depth: Vec<f32>,
}

/// How triangles become pixels.
pub enum View {
    /// World rectangle seen from above: west, north, metres per pixel.
    Top { west: f32, north: f32, scale: f32 },
    /// Same, coloured by height between two limits.
    Height {
        west: f32,
        north: f32,
        scale: f32,
        low: f32,
        high: f32,
    },
    /// Through a camera: eye, yaw (contract convention), pitch, focal in pixels.
    Eye {
        eye: [f32; 3],
        yaw: f32,
        pitch: f32,
        focal: f32,
    },
}

fn base_color(s: Surface, data: [u8; 4]) -> [f32; 3] {
    match s {
        Surface::Asphalt => [0.27, 0.28, 0.30],
        Surface::Cobble => [0.42, 0.36, 0.32],
        Surface::Sidewalk => [0.72, 0.70, 0.66],
        Surface::Kerb => [0.95, 0.93, 0.85],
        Surface::Lot => [0.55, 0.50, 0.44],
        Surface::Grass => [0.36, 0.55, 0.28],
        Surface::Water => [0.25, 0.45, 0.70],
        Surface::Marking => [0, 1, 2].map(|k| f32::from(data[k]) / 255.0),
        Surface::Concrete => [0.80, 0.55, 0.80],
        Surface::Trim => trim_color(data[1]),
        Surface::Bars | Surface::Wire => [0.15, 0.15, 0.17],
        Surface::Venue => [0.78, 0.78, 0.74],
        Surface::Facade | Surface::Roof => {
            if data[1] & SHOP != 0 {
                return [0.95, 0.55, 0.15];
            }
            let c = [
                [0.80, 0.42, 0.32],
                [0.85, 0.72, 0.40],
                [0.75, 0.78, 0.85],
                [0.45, 0.62, 0.80],
                [0.85, 0.85, 0.70],
                [0.60, 0.60, 0.60],
            ][usize::from(data[1] & 15).min(5)];
            c.map(|v: f32| v * (0.82 + f32::from(data[0]) / 255.0 * 0.18))
        }
    }
}

fn camera(p: [f32; 3], eye: [f32; 3], yaw: f32, pitch: f32) -> [f32; 3] {
    let d = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
    let ((sy, cy), (sp, cp)) = (yaw.sin_cos(), pitch.sin_cos());
    let x = d[0] * cy - d[2] * sy;
    let f = -(d[0] * sy + d[2] * cy);
    [x, d[1] * cp - f * sp, f * cp + d[1] * sp]
}

/// The parts of the kiosks, one from another.
fn trim_color(part: u8) -> [f32; 3] {
    const KIOSK: u8 = Trim::Kiosk as u8;
    const RACK: u8 = Trim::Rack as u8;
    const FRIDGE: u8 = Trim::Fridge as u8;
    const ADVERT: u8 = Trim::Advert as u8;
    const SIGN: u8 = Trim::Sign as u8;
    match part {
        KIOSK => [0.20, 0.42, 0.30],
        RACK => [0.95, 0.45, 0.55],
        FRIDGE => [0.70, 0.92, 1.0],
        ADVERT => [0.95, 0.75, 0.10],
        SIGN => [0.85, 0.15, 0.12],
        _ => [0.90, 0.88, 0.82],
    }
}

/// Rough shapes where props stand, only to check places and directions: every
/// one has a part that sticks out towards its local -Z.
fn stand_in(prop: &Prop) -> Vec<([[f32; 3]; 3], [f32; 3])> {
    let (color, height, arm) = match prop.kind {
        PropKind::Tree => ([0.12, 0.38, 0.14], 7.0 * prop.scale, 0.0),
        PropKind::StreetLight => ([1.0, 0.85, 0.1], 8.0, 2.5),
        PropKind::TrafficLight => ([0.95, 0.1, 0.1], 5.0, 1.2),
        PropKind::Pole => ([0.1, 0.1, 0.1], 9.0, 0.8),
        PropKind::BusStop => ([0.1, 0.3, 0.95], 2.6, 1.0),
        PropKind::Downlight => ([1.0, 0.95, 0.7], 0.1, 0.2),
        PropKind::Bin => ([0.1, 0.5, 0.2], 1.1, 0.2),
        PropKind::Bags => ([0.05, 0.05, 0.06], 0.5, 0.4),
        PropKind::Sign => ([0.95, 0.95, 0.95], 2.75, 0.3),
        PropKind::Phone => ([1.0, 0.45, 0.05], 2.05, 0.4),
        PropKind::Cone => ([1.0, 0.35, 0.0], 0.7, 0.2),
        PropKind::Neon => ([1.0, 0.2, 0.6], 0.1, 0.2),
        PropKind::Table => ([0.9, 0.7, 0.1], 0.8, 0.5),
        PropKind::Bench => ([0.5, 0.35, 0.2], 0.5, 0.7),
        PropKind::Cloth => ([0.8, 0.3, 0.5], 0.1, 0.9),
        PropKind::GardenLamp => ([0.2, 0.2, 0.2], 3.4, 0.2),
        PropKind::Grove => ([0.08, 0.30, 0.10], 9.0 * prop.scale, 0.0),
        PropKind::NamePost => ([0.07, 0.24, 0.53], 2.95, 0.6),
        PropKind::Bush => ([0.25, 0.50, 0.12], 0.8, 0.5),
        PropKind::BusTotem => ([0.1, 0.3, 0.95], 2.9, 0.2),
        PropKind::Lantern => ([0.9, 0.1, 0.05], 6.4, 0.9),
        PropKind::Gate => ([0.9, 0.1, 0.05], 9.0, 0.3),
        PropKind::Railing => ([0.05, 0.05, 0.05], 1.1, 0.1),
        PropKind::Mast => ([0.6, 0.65, 0.7], 15.5, 0.9),
        PropKind::Column => ([0.02, 0.02, 0.02], 7.6, 0.3),
        PropKind::OldLamp => ([0.05, 0.05, 0.05], 4.6, 0.3),
        PropKind::TripleLamp => ([0.05, 0.05, 0.05], 7.2, 0.6),
        PropKind::Palm => ([0.12, 0.42, 0.14], 15.0 * prop.scale, 0.0),
        PropKind::AvenueLight => ([0.7, 0.75, 0.8], 7.5, 1.0),
    };
    let (s, c) = prop.yaw.sin_cos();
    // Local x to the right, y up, z back.
    let at = |x: f32, y: f32, z: f32| {
        let p = prop.position;
        [p[0] + x * c + z * s, p[1] + y, p[2] - x * s + z * c]
    };
    let mut out = Vec::new();
    let mut block = |x: [f32; 2], y: [f32; 2], z: [f32; 2]| {
        let v = |i: usize| at(x[i & 1], y[i >> 1 & 1], z[i >> 2 & 1]);
        for f in [
            [0, 1, 3, 2],
            [4, 5, 7, 6],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 2, 6, 4],
            [1, 3, 7, 5],
        ] {
            out.push(([v(f[0]), v(f[1]), v(f[2])], color));
            out.push(([v(f[0]), v(f[2]), v(f[3])], color));
        }
    };
    if matches!(prop.kind, PropKind::Tree | PropKind::Grove) {
        let r = 2.0 * prop.scale;
        block([-0.15, 0.15], [0.0, 3.0], [-0.15, 0.15]);
        block([-r, r], [3.0, height], [-r * 0.5, r * 0.5]);
        block([-r * 0.5, r * 0.5], [3.0, height], [-r, r]);
    } else {
        block([-0.12, 0.12], [0.0, height], [-0.12, 0.12]);
        block([-0.12, 0.12], [height - 0.4, height], [-arm, 0.0]);
    }
    out
}

impl Image {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            pixels: vec![[150, 180, 215]; w * h],
            depth: vec![f32::MAX; w * h],
        }
    }

    fn fill(&mut self, t: [[f32; 3]; 3], color: [f32; 3]) {
        let [a, b, c] = t;
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            return;
        }
        let low = |k: usize| a[k].min(b[k]).min(c[k]).max(0.0) as usize;
        let high = |k: usize, n: usize| (a[k].max(b[k]).max(c[k]).ceil().max(0.0) as usize).min(n);
        let paint = color.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
        for y in low(1)..high(1, self.h) {
            for x in low(0)..high(0, self.w) {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let edge = |u: [f32; 3], v: [f32; 3]| {
                    ((v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0])) / area
                };
                let (wc, wa, wb) = (edge(a, b), edge(b, c), edge(c, a));
                if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                    continue;
                }
                let z = wa * a[2] + wb * b[2] + wc * c[2];
                let at = y * self.w + x;
                if z < self.depth[at] {
                    self.depth[at] = z;
                    self.pixels[at] = paint;
                }
            }
        }
    }

    pub fn draw(&mut self, block: &Block, view: &View) {
        let (ox, oz) = block.id.origin();
        for mesh in &block.meshes {
            for t in mesh.indices.as_chunks::<3>().0 {
                let v = t.map(|i| {
                    let p = mesh.positions[i as usize];
                    [p[0] + ox, p[1], p[2] + oz]
                });
                let n = mesh.normals[t[0] as usize];
                let sun = (n[0] * -0.45 + n[1] * 0.75 + n[2] * -0.48).max(0.0);
                let shade = 0.45 + 0.6 * sun;
                let data = mesh.colors[t[0] as usize];
                // By day the newsstands are open.
                if mesh.surface == Surface::Trim && data[1] == Trim::Shutter as u8 {
                    continue;
                }
                let mut color =
                    base_color(mesh.surface, mesh.colors[t[0] as usize]).map(|c| c * shade);
                // Neighbouring shop fronts in two shades: u counts them.
                if mesh.surface == Surface::Facade && mesh.colors[t[0] as usize][1] & SHOP != 0 {
                    let count = (mesh.uvs[t[0] as usize][0] / 200.0 + 0.01) as i32;
                    color = color.map(|c| c * if count % 2 == 0 { 1.0 } else { 0.7 });
                }
                match *view {
                    View::Top { west, north, scale } => {
                        self.fill(
                            v.map(|p| [(p[0] - west) / scale, (p[2] - north) / scale, -p[1]]),
                            color,
                        );
                    }
                    View::Height {
                        west,
                        north,
                        scale,
                        low,
                        high,
                    } => {
                        if matches!(mesh.surface, Surface::Facade | Surface::Roof) {
                            continue;
                        }
                        let y = (v[0][1] + v[1][1] + v[2][1]) / 3.0;
                        let k = ((y - low) / (high - low)).clamp(0.0, 1.0);
                        // Contours every 5 m over a blue to red ramp.
                        let line = if (y / 5.0).rem_euclid(1.0) < 0.08 {
                            0.6
                        } else {
                            1.0
                        };
                        let road = if mesh.surface == Surface::Asphalt {
                            0.75
                        } else {
                            1.0
                        };
                        color = [k, 1.0 - (2.0 * k - 1.0).abs(), 1.0 - k]
                            .map(|c| (0.2 + 0.8 * c) * line * road);
                        self.fill(
                            v.map(|p| [(p[0] - west) / scale, (p[2] - north) / scale, -p[1]]),
                            color,
                        );
                    }
                    View::Eye {
                        eye,
                        yaw,
                        pitch,
                        focal,
                    } => {
                        // Back faces are culled, as the game will do.
                        let e = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                        let (p, q) = (e(v[2], v[0]), e(v[1], v[0]));
                        let front = [
                            p[1] * q[2] - p[2] * q[1],
                            p[2] * q[0] - p[0] * q[2],
                            p[0] * q[1] - p[1] * q[0],
                        ];
                        let to = e(eye, v[0]);
                        if front[0] * to[0] + front[1] * to[1] + front[2] * to[2] > 0.0 {
                            self.clipped(v.map(|p| camera(p, eye, yaw, pitch)), focal, color);
                        }
                    }
                }
            }
        }
        for prop in &block.props {
            for (t, color) in stand_in(prop) {
                let v = t.map(|p| [p[0] + ox, p[1], p[2] + oz]);
                match *view {
                    View::Top { west, north, scale } => {
                        self.fill(
                            v.map(|p| [(p[0] - west) / scale, (p[2] - north) / scale, -p[1]]),
                            color,
                        );
                    }
                    View::Height { .. } => {}
                    View::Eye {
                        eye,
                        yaw,
                        pitch,
                        focal,
                    } => {
                        self.clipped(v.map(|p| camera(p, eye, yaw, pitch)), focal, color);
                    }
                }
            }
        }
    }

    /// Cuts at the near plane and projects.
    fn clipped(&mut self, t: [[f32; 3]; 3], focal: f32, color: [f32; 3]) {
        const NEAR: f32 = 0.3;
        let mut rim: Vec<[f32; 3]> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            if a[2] >= NEAR {
                rim.push(a);
            }
            if (a[2] >= NEAR) != (b[2] >= NEAR) {
                let s = (NEAR - a[2]) / (b[2] - a[2]);
                rim.push([a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s, NEAR]);
            }
        }
        let fog = |z: f32| 1.0 - (-z / 900.0).exp();
        let (w, h) = (self.w as f32 / 2.0, self.h as f32 / 2.0);
        for k in 1..rim.len().max(1) - 1 {
            let tri = [rim[0], rim[k], rim[k + 1]];
            let f = fog((tri[0][2] + tri[1][2] + tri[2][2]) / 3.0);
            let sky = [0.59, 0.70, 0.84];
            let mixed = [0, 1, 2].map(|i| color[i] * (1.0 - f) + sky[i] * f);
            // Depth as -1/z interpolates correctly in screen space.
            self.fill(
                tri.map(|p| {
                    [
                        w + p[0] / p[2] * focal,
                        h - p[1] / p[2] * focal,
                        -1.0 / p[2],
                    ]
                }),
                mixed,
            );
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let file = std::fs::File::create(path).map_err(ImportError::io(path))?;
        let mut png =
            png::Encoder::new(std::io::BufWriter::new(file), self.w as u32, self.h as u32);
        png.set_color(png::ColorType::Rgb);
        png.write_header()?
            .write_image_data(self.pixels.as_flattened())?;
        Ok(())
    }
}
