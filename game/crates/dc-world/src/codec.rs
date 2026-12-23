//! Little-endian reader and writer shared by the binary files. Generated
//! output only: nothing in this format is versioned in git.

use core::fmt;

/// Refuses absurd lengths before allocating, so a truncated or foreign file
/// fails with an error instead of exhausting memory.
const MAX_ITEMS: usize = 8_000_000;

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

    pub fn indices(&mut self, items: &[u32]) {
        self.len(items.len());
        for v in items {
            self.u32(*v);
        }
    }

    pub fn text(&mut self, text: &str) {
        self.len(text.len());
        self.0.extend_from_slice(text.as_bytes());
    }
}

pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    #[cfg(test)]
    pub fn raw(bytes: &'a [u8]) -> Self {
        Self { bytes }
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

    /// Triangle indices, all below `vertices`.
    pub fn indices(&mut self, vertices: usize) -> Result<Vec<u32>, DecodeError> {
        let n = self.len()?;
        let bytes = self.take(n * 4)?;
        let out: Vec<u32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|raw| u32::from_le_bytes(*raw))
            .collect();
        if n % 3 != 0 || out.iter().any(|i| *i as usize >= vertices) {
            return Err(DecodeError::Invalid("triangle"));
        }
        Ok(out)
    }

    pub fn text(&mut self) -> Result<String, DecodeError> {
        let n = self.len()?;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|_| DecodeError::Invalid("text"))
    }
}
