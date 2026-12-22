//! Elevation model: reads the Copernicus tile and finds the ground under the
//! city.
//!
//! GLO-30 is a radar surface model: over downtown São Paulo it follows the
//! roofs, blurred over its 30 m pixels. The ground is recovered in two steps:
//! subtract what the mapped buildings add, then fit a stiff sheet that is
//! pushed up weakly by high pixels and held down strongly by low ones.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::tags::Tag;

use crate::error::{ImportError, Result};
use crate::field::Field;
use crate::geo::{P2, Projection, Rect, inside};
use crate::osm::Area;

/// Heights at `origin + (i, j) · step`, metres in the world frame.
#[derive(Debug, Clone)]
pub struct Raster {
    pub origin: P2,
    pub step: P2,
    pub nx: usize,
    pub nz: usize,
    pub values: Vec<f64>,
}

impl Raster {
    /// Catmull-Rom interpolation: passes through the samples with a continuous
    /// slope, which bilinear would break at every pixel.
    pub fn at(&self, p: P2) -> f64 {
        let axis = |k: usize, n: usize| {
            let u = ((p[k] - self.origin[k]) / self.step[k]).clamp(0.0, (n - 1) as f64);
            let i = (u.floor() as usize).min(n.saturating_sub(2));
            let t = u - i as f64;
            let w = [
                ((-0.5 * t + 1.0) * t - 0.5) * t,
                (1.5 * t - 2.5) * t * t + 1.0,
                ((-1.5 * t + 2.0) * t + 0.5) * t,
                (0.5 * t - 0.5) * t * t,
            ];
            (i, w)
        };
        let (i, wx) = axis(0, self.nx);
        let (j, wz) = axis(1, self.nz);
        let mut sum = 0.0;
        for (b, wz) in wz.iter().enumerate() {
            let jj = (j + b).saturating_sub(1).min(self.nz - 1);
            for (a, wx) in wx.iter().enumerate() {
                let ii = (i + a).saturating_sub(1).min(self.nx - 1);
                sum += wx * wz * self.values[jj * self.nx + ii];
            }
        }
        sum
    }
}

/// Reads the part of a GeoTIFF in degrees that covers `rect`.
pub fn read(path: &Path, projection: Projection, rect: &Rect) -> Result<Raster> {
    let file = File::open(path).map_err(ImportError::io(path))?;
    let mut limits = Limits::default();
    limits.decoding_buffer_size = 512 << 20;
    let mut tiff = Decoder::new(BufReader::new(file))?.with_limits(limits);
    let (w, h) = tiff.dimensions()?;
    let scale = tiff.get_tag_f64_vec(Tag::ModelPixelScaleTag)?;
    let tie = tiff.get_tag_f64_vec(Tag::ModelTiepointTag)?;
    let ([dx, dy, ..], [pi, pj, _, lon, lat, ..]) = (scale.as_slice(), tie.as_slice()) else {
        return Err(ImportError::Dem("no georeference"));
    };
    let keys = tiff.get_tag_u32_vec(Tag::GeoKeyDirectoryTag)?;
    // GTRasterTypeGeoKey = 2: the coordinate is the centre of the pixel.
    let is_point = keys
        .as_chunks::<4>()
        .0
        .iter()
        .any(|k| k[0] == 1025 && k[3] == 2);
    let centre = if is_point { 0.0 } else { 0.5 };
    let lon_of = |i: f64| lon + (i + centre - pi) * dx;
    let lat_of = |j: f64| lat - (j + centre - pj) * dy;

    let (north, west) = projection.to_geographic(rect.min);
    let (south, east) = projection.to_geographic(rect.max);
    let i0 = ((west - lon_of(0.0)) / dx).floor() - 2.0;
    let i1 = ((east - lon_of(0.0)) / dx).ceil() + 2.0;
    let j0 = ((lat_of(0.0) - north) / dy).floor() - 2.0;
    let j1 = ((lat_of(0.0) - south) / dy).ceil() + 2.0;
    if i0 < 0.0 || j0 < 0.0 || i1 >= f64::from(w) || j1 >= f64::from(h) {
        return Err(ImportError::Dem("the tile does not cover the area"));
    }
    let (i0, i1, j0, j1) = (i0 as usize, i1 as usize, j0 as usize, j1 as usize);
    let (nx, nz) = (i1 - i0 + 1, j1 - j0 + 1);

    // Only the chunks under the window: the full tile is 50 MB of floats.
    let (cw, ch) = tiff.chunk_dimensions();
    let (cw, ch) = (cw as usize, ch as usize);
    let across = (w as usize).div_ceil(cw);
    let mut values = vec![f64::NAN; nx * nz];
    for cj in j0 / ch..=j1 / ch {
        for ci in i0 / cw..=i1 / cw {
            let index = (cj * across + ci) as u32;
            let stride = tiff.chunk_data_dimensions(index).0 as usize;
            let DecodingResult::F32(data) = tiff.read_chunk(index)? else {
                return Err(ImportError::Dem("expected 32-bit floats"));
            };
            for (k, v) in data.iter().enumerate() {
                let (i, j) = (ci * cw + k % stride, cj * ch + k / stride);
                if (i0..=i1).contains(&i) && (j0..=j1).contains(&j) {
                    values[(j - j0) * nx + i - i0] = f64::from(*v);
                }
            }
        }
    }
    if values.iter().any(|v| !v.is_finite() || *v < -500.0) {
        return Err(ImportError::Dem("holes inside the area"));
    }
    let origin = projection.to_world(lat_of(j0 as f64), lon_of(i0 as f64));
    let next = projection.to_world(lat_of(j0 as f64 + 1.0), lon_of(i0 as f64 + 1.0));
    Ok(Raster {
        origin,
        step: [next[0] - origin[0], next[1] - origin[1]],
        nx,
        nz,
        values,
    })
}

/// How much of a building's volume the radar reports. The signal from narrow
/// streets and facades lands between roof and ground.
pub struct Recovery {
    pub gain: f64,
    pub ground: Raster,
}

const SUBSAMPLES: usize = 8;

/// `buildings` with their heights; `trees` are parks and woods, whose crowns
/// also hide the ground.
pub fn ground_under(surface: &Raster, buildings: &[(&Area, f64)], trees: &[&Area]) -> Recovery {
    let (nx, nz) = (surface.nx, surface.nz);
    // Roof heights on a grid of about 3.6 m, then averaged per pixel.
    let fine = [
        surface.step[0] / SUBSAMPLES as f64,
        surface.step[1] / SUBSAMPLES as f64,
    ];
    let corner = [
        surface.origin[0] - surface.step[0] / 2.0,
        surface.origin[1] - surface.step[1] / 2.0,
    ];
    let paint = |areas: &mut dyn Iterator<Item = (&Area, f64)>| {
        let (fx, fz) = (nx * SUBSAMPLES, nz * SUBSAMPLES);
        let mut out = vec![0.0f64; fx * fz];
        for (area, height) in areas {
            let r = Rect::around(area.rings.iter().flatten());
            let cell = |v: f64, k: usize, n: usize| {
                ((v - corner[k]) / fine[k]).floor().clamp(0.0, n as f64) as usize
            };
            for j in cell(r.min[1], 1, fz)..(cell(r.max[1], 1, fz) + 1).min(fz) {
                for i in cell(r.min[0], 0, fx)..(cell(r.max[0], 0, fx) + 1).min(fx) {
                    let p = [
                        corner[0] + (i as f64 + 0.5) * fine[0],
                        corner[1] + (j as f64 + 0.5) * fine[1],
                    ];
                    let v = &mut out[j * fx + i];
                    if *v < height && inside(p, &area.rings) {
                        *v = height;
                    }
                }
            }
        }
        let mut mean = vec![0.0; nx * nz];
        for (k, v) in out.iter().enumerate() {
            let (i, j) = (k % fx / SUBSAMPLES, k / fx / SUBSAMPLES);
            mean[j * nx + i] += v / (SUBSAMPLES * SUBSAMPLES) as f64;
        }
        mean
    };
    // The radar resolution is a little coarser than the pixel.
    let blur = |v: &[f64]| {
        let mut out = vec![0.0; v.len()];
        for j in 0..nz {
            for i in 0..nx {
                let (mut sum, mut total) = (0.0, 0.0);
                for (dj, kj) in [(-1isize, 1.0), (0, 2.0), (1, 1.0)] {
                    for (di, ki) in [(-1isize, 1.0), (0, 2.0), (1, 1.0)] {
                        let (a, b) = (i.wrapping_add_signed(di), j.wrapping_add_signed(dj));
                        if a < nx && b < nz {
                            sum += ki * kj * v[b * nx + a];
                            total += ki * kj;
                        }
                    }
                }
                out[j * nx + i] = sum / total;
            }
        }
        out
    };
    let volume = blur(&paint(&mut buildings.iter().copied()));
    let cover = blur(&paint(&mut buildings.iter().map(|(a, _)| (*a, 1.0))));
    let crowns = blur(&paint(&mut trees.iter().map(|a| (*a, 1.0))));

    // The gain is the slope of surface against volume once both lose their
    // broad shapes, so hills do not pass for buildings.
    let detail = |v: &[f64]| {
        let mut broad = v.to_vec();
        for _ in 0..12 {
            broad = blur(&broad);
        }
        v.iter()
            .zip(broad)
            .map(|(a, b)| a - b)
            .collect::<Vec<f64>>()
    };
    let (ds, dv) = (detail(&surface.values), detail(&volume));
    let xy: f64 = ds.iter().zip(&dv).map(|(a, b)| a * b).sum();
    let xx: f64 = dv.iter().map(|v| v * v).sum();
    let gain = if xx > 1e-6 {
        (xy / xx).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let lowered: Vec<f64> = surface
        .values
        .iter()
        .zip(&volume)
        .map(|(s, v)| s - gain * v)
        .collect();
    let mut sheet = lowered.clone();
    for _ in 0..14 {
        let mut field = Field::new(nx, nz);
        field.bend(surface.step, |_, _| 55.0f64.powi(4));
        for (k, target) in lowered.iter().enumerate() {
            // Built-up pixels and tree crowns are guesses; open ones are data.
            let trust = (1.0 - 0.8 * cover[k].min(1.0)) * (1.0 - 0.6 * crowns[k].min(1.0));
            let side = if *target > sheet[k] { 0.1 } else { 0.9 };
            field.pull(k % nx, k / nx, *target, trust * side);
        }
        sheet = field.solve(&sheet, 1e-6, 2000).0;
    }
    Recovery {
        gain,
        ground: Raster {
            values: sheet,
            ..surface.clone()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::osm::Tags;

    #[test]
    fn the_sheet_ignores_towers_on_a_slope() {
        let (nx, nz) = (30, 30);
        let mut surface = Raster {
            origin: [0.0, 0.0],
            step: [30.0, 30.0],
            nx,
            nz,
            values: (0..nx * nz)
                .map(|k| 700.0 + 0.05 * 30.0 * (k % nx) as f64)
                .collect(),
        };
        let truth = surface.clone();
        let tower = Area {
            id: 1,
            tags: Tags::default(),
            rings: vec![vec![
                [400.0, 400.0],
                [460.0, 400.0],
                [460.0, 460.0],
                [400.0, 460.0],
            ]],
        };
        for j in 13..=15 {
            for i in 13..=15 {
                surface.values[j * nx + i] += 35.0;
            }
        }
        let got = ground_under(&surface, &[(&tower, 50.0)], &[]);
        let p = [430.0, 430.0];
        assert!(
            (got.ground.at(p) - truth.at(p)).abs() < 3.0,
            "{}",
            got.ground.at(p)
        );
        assert!((got.ground.at([100.0, 700.0]) - truth.at([100.0, 700.0])).abs() < 0.5);
    }

    /// Floating-point predictor (3), as in the Copernicus tiles: two rows of
    /// four floats, written by hand.
    #[test]
    fn floating_point_predictor_is_understood() {
        let rows = [[812.5f32, 813.0, 811.25, 700.0], [1.0, -2.0, 3.5, 0.0]];
        let mut packed = Vec::new();
        for row in rows {
            let be: Vec<[u8; 4]> = row.iter().map(|v| v.to_be_bytes()).collect();
            let mut bytes: Vec<u8> = (0..4).flat_map(|b| be.iter().map(move |v| v[b])).collect();
            for k in (1..bytes.len()).rev() {
                bytes[k] = bytes[k].wrapping_sub(bytes[k - 1]);
            }
            packed.extend(bytes);
        }
        let mut tags: Vec<(u16, u16, u32, u32)> = vec![
            (256, 4, 1, 4),
            (257, 4, 1, 2),
            (258, 3, 1, 32),
            (259, 3, 1, 1),
            (262, 3, 1, 1),
            (273, 4, 1, 0),
            (277, 3, 1, 1),
            (278, 4, 1, 2),
            (279, 4, 1, packed.len() as u32),
            (317, 3, 1, 3),
            (339, 3, 1, 3),
        ];
        let data_at = 8 + 2 + tags.len() as u32 * 12 + 4;
        tags[5].3 = data_at;
        let mut file = b"II*\0\x08\0\0\0".to_vec();
        file.extend((tags.len() as u16).to_le_bytes());
        for (tag, kind, count, value) in tags {
            file.extend(tag.to_le_bytes());
            file.extend(kind.to_le_bytes());
            file.extend(count.to_le_bytes());
            file.extend(value.to_le_bytes());
        }
        file.extend([0; 4]);
        file.extend(packed);
        let read = Decoder::new(std::io::Cursor::new(file)).and_then(|mut d| d.read_image());
        assert!(
            matches!(&read, Ok(DecodingResult::F32(v)) if *v == rows.as_flattened()),
            "{read:?}"
        );
    }
}
