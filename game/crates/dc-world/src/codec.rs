//! Little-endian reader and writer shared by the binary files. Generated
//! output only: nothing in this format is versioned in git.

use core::fmt;
use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;

/// Refuses absurd lengths before allocating, so a truncated or foreign file
/// fails with an error instead of exhausting memory.
const MAX_ITEMS: usize = 8_000_000;
/// The same for what a compressed part grows to, bytes.
const MAX_UNPACKED: u64 = 1 << 28;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Not a file of this kind.
    Magic,
    /// Written by another version of the importer.
    Version(u32),
    Truncated,
    /// A field holds a value outside its range.
    Invalid(&'static str),
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic => write!(f, "not a Du Corre map file"),
            Self::Version(v) => write!(f, "map file version {v} is not supported; rebuild the map"),
            Self::Truncated => write!(f, "map file ends too early"),
            Self::Invalid(what) => write!(f, "map file has an invalid {what}"),
        }
    }
}

impl std::error::Error for DecodeError {}

#[derive(Default)]
pub(crate) struct Writer(pub Vec<u8>);

impl Writer {
    pub fn new(magic: &[u8; 4], version: u32) -> Self {
        let mut out = Self(magic.to_vec());
        out.u32(version);
        out
    }

    pub fn u8(&mut self, v: u8) {
        self.0.push(v);
    }

    pub fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }

    pub fn len(&mut self, v: usize) {
        self.u32(u32::try_from(v).unwrap_or(u32::MAX));
    }

    pub fn floats<const N: usize>(&mut self, items: &[[f32; N]]) {
        self.len(items.len());
        for item in items {
            for v in item {
                self.f32(*v);
            }
        }
    }

    pub fn text(&mut self, text: &str) {
        self.len(text.len());
        self.0.extend_from_slice(text.as_bytes());
    }

    /// Whole numbers that change little from one to the next: only how much each
    /// changes, the same byte of all of them together, which packs very well.
    fn steps(&mut self, items: impl Iterator<Item = i32> + Clone) {
        let zigzag = |step: i32| (step << 1 ^ step >> 31).cast_unsigned();
        let mut last = 0i32;
        let steps: Vec<u32> = items
            .map(|v| zigzag(v.wrapping_sub(std::mem::replace(&mut last, v))))
            .collect();
        for byte in 0..4 {
            self.0.extend(steps.iter().map(|v| (v >> (8 * byte)) as u8));
        }
    }

    /// Vertices in steps of one part in `per_unit`, one axis after the other.
    pub fn vertices<const N: usize>(&mut self, items: &[[f32; N]], per_unit: f32) {
        self.len(items.len());
        for axis in 0..N {
            self.steps(items.iter().map(|v| (v[axis] * per_unit).round() as i32));
        }
    }

    pub fn triangles(&mut self, items: &[u32]) {
        self.len(items.len());
        self.steps(items.iter().map(|v| v.cast_signed()));
    }

    pub fn colors(&mut self, items: &[[u8; 4]]) {
        self.len(items.len());
        for channel in 0..4 {
            let mut last = 0u8;
            self.0.extend(items.iter().map(|c| {
                let step = c[channel].wrapping_sub(last);
                last = c[channel];
                step
            }));
        }
    }

    /// Everything after the first `keep` bytes, compressed.
    pub fn packed(self, keep: usize) -> Vec<u8> {
        let (head, body) = self.0.split_at(keep);
        let mut out = ZlibEncoder::new(head.to_vec(), Compression::new(6));
        // Writing to memory cannot fail; an empty file would be refused.
        if out.write_all(body).is_err() {
            return Vec::new();
        }
        out.finish().unwrap_or_default()
    }
}

/// What [`Writer::packed`] compressed.
pub(crate) fn unpack(bytes: &[u8]) -> Result<Vec<u8>, DecodeError> {
    let mut out = Vec::with_capacity(bytes.len() * 7);
    ZlibDecoder::new(bytes)
        .take(MAX_UNPACKED)
        .read_to_end(&mut out)
        .map_err(|_| DecodeError::Truncated)?;
    Ok(out)
}

pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    /// Without the mark and the version, for what was packed.
    pub fn raw(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    pub fn rest(self) -> &'a [u8] {
        self.bytes
    }

    pub fn new(bytes: &'a [u8], magic: &[u8; 4], version: u32) -> Result<Self, DecodeError> {
        let mut reader = Self { bytes };
        if reader.take(4)? != magic {
            return Err(DecodeError::Magic);
        }
        match reader.u32()? {
            v if v == version => Ok(reader),
            v => Err(DecodeError::Version(v)),
        }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        let (head, tail) = self
            .bytes
            .split_at_checked(n)
            .ok_or(DecodeError::Truncated)?;
        self.bytes = tail;
        Ok(head)
    }

    fn word(&mut self) -> Result<[u8; 4], DecodeError> {
        self.take(4)?.try_into().map_err(|_| DecodeError::Truncated)
    }

    pub fn u8(&mut self) -> Result<u8, DecodeError> {
        Ok(self.take(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16, DecodeError> {
        let bytes = self
            .take(2)?
            .try_into()
            .map_err(|_| DecodeError::Truncated)?;
        Ok(u16::from_le_bytes(bytes))
    }

    pub fn u32(&mut self) -> Result<u32, DecodeError> {
        self.word().map(u32::from_le_bytes)
    }

    pub fn i32(&mut self) -> Result<i32, DecodeError> {
        self.word().map(i32::from_le_bytes)
    }

    pub fn f32(&mut self) -> Result<f32, DecodeError> {
        match self.word().map(f32::from_le_bytes)? {
            v if v.is_finite() => Ok(v),
            _ => Err(DecodeError::Invalid("number")),
        }
    }

    pub fn len(&mut self) -> Result<usize, DecodeError> {
        match self.u32()? as usize {
            n if n <= MAX_ITEMS => Ok(n),
            _ => Err(DecodeError::Invalid("length")),
        }
    }

    pub fn floats<const N: usize>(&mut self) -> Result<Vec<[f32; N]>, DecodeError> {
        let n = self.len()?;
        // Checks the size before reserving.
        let bytes = self.take(n * N * 4)?;
        let mut out = vec![[0.0f32; N]; n];
        for (v, raw) in out
            .as_flattened_mut()
            .iter_mut()
            .zip(bytes.as_chunks::<4>().0)
        {
            *v = f32::from_le_bytes(*raw);
            if !v.is_finite() {
                return Err(DecodeError::Invalid("number"));
            }
        }
        Ok(out)
    }

    fn steps(&mut self, n: usize) -> Result<impl Iterator<Item = i32> + 'a, DecodeError> {
        let [a, b, c, d] = [self.take(n)?, self.take(n)?, self.take(n)?, self.take(n)?];
        let mut last = 0i32;
        Ok(a.iter()
            .zip(b)
            .zip(c.iter().zip(d))
            .map(move |((a, b), (c, d))| {
                let v = u32::from_le_bytes([*a, *b, *c, *d]);
                last = last.wrapping_add((v >> 1).cast_signed() ^ -(v & 1).cast_signed());
                last
            }))
    }

    pub fn vertices<const N: usize>(
        &mut self,
        per_unit: f32,
    ) -> Result<Vec<[f32; N]>, DecodeError> {
        let n = self.len()?;
        // Checks the size before reserving.
        if self.bytes.len() < n * N * 4 {
            return Err(DecodeError::Truncated);
        }
        let mut out = vec![[0.0f32; N]; n];
        for axis in 0..N {
            for (v, step) in out.iter_mut().zip(self.steps(n)?) {
                v[axis] = step as f32 / per_unit;
            }
        }
        Ok(out)
    }

    /// Triangle indices, all below `vertices`.
    pub fn triangles(&mut self, vertices: usize) -> Result<Vec<u32>, DecodeError> {
        let n = self.len()?;
        let out: Vec<u32> = self.steps(n)?.map(i32::cast_unsigned).collect();
        if n % 3 != 0 || out.iter().any(|i| *i as usize >= vertices) {
            return Err(DecodeError::Invalid("triangle"));
        }
        Ok(out)
    }

    pub fn colors(&mut self) -> Result<Vec<[u8; 4]>, DecodeError> {
        let n = self.len()?;
        let bytes = self.take(n * 4)?;
        let mut out = vec![[0u8; 4]; n];
        for channel in 0..4 {
            let mut last = 0u8;
            for (color, step) in out.iter_mut().zip(&bytes[channel * n..]) {
                last = last.wrapping_add(*step);
                color[channel] = last;
            }
        }
        Ok(out)
    }

    pub fn text(&mut self) -> Result<String, DecodeError> {
        let n = self.len()?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| DecodeError::Invalid("text"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_packed_comes_back_the_same() {
        let points: Vec<[f32; 3]> = (0..500)
            .map(|k| [k as f32 * 0.25, -3.5, (k % 7) as f32 / 1024.0])
            .collect();
        let colors: Vec<[u8; 4]> = (0..500u32).map(|k| (k * 7919).to_le_bytes()).collect();
        let mut out = Writer(b"head".to_vec());
        out.vertices(&points, 1024.0);
        out.triangles(&[0, 499, 3, 7, 7, 1]);
        out.colors(&colors);
        let bytes = out.packed(4);
        assert_eq!(&bytes[..4], b"head");
        let body = unpack(&bytes[4..]).unwrap_or_default();
        let mut input = Reader::raw(&body);
        assert_eq!(input.vertices::<3>(1024.0), Ok(points));
        assert_eq!(input.triangles(500), Ok(vec![0, 499, 3, 7, 7, 1]));
        assert_eq!(input.colors(), Ok(colors));
        assert!(input.rest().is_empty());
        assert!(unpack(&bytes[4..bytes.len() - 9]).is_err());
    }
}
