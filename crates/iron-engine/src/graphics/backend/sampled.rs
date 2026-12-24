use super::{BackendError, BackendResult};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampledFormat {
    Rgba8,
    Bc1,
    Bc3,
}

impl SampledFormat {
    pub(crate) fn bytes(self, [w, h]: [u32; 2]) -> u64 {
        let (w, h) = (u64::from(w), u64::from(h));
        match self {
            Self::Rgba8 => (w * h).saturating_mul(4),
            Self::Bc1 | Self::Bc3 => (w.div_ceil(4) * h.div_ceil(4))
                .saturating_mul(if self == Self::Bc1 { 8 } else { 16 }),
        }
    }
}

pub struct SampledTexture {
    pub(crate) size: [u32; 2],
    pub(crate) format: SampledFormat,
    pub(crate) levels: u32,
    pub(crate) data: Vec<u8>,
}

impl SampledTexture {
    pub fn new(
        size: [u32; 2],
        format: SampledFormat,
        levels: u32,
        data: Vec<u8>,
    ) -> BackendResult<Self> {
        let invalid = || BackendError("Invalid sampled texture dimensions or mip chain".into());
        if size.contains(&0)
            || levels == 0
            || levels > size[0].max(size[1]).ilog2() + 1
            || SampledFormat::Rgba8.bytes(size) > isize::MAX as u64
        {
            return Err(invalid());
        }
        let mut bytes = 0u64;
        for i in 0..levels {
            bytes = bytes
                .checked_add(format.bytes(size.map(|x| (x >> i).max(1))))
                .ok_or_else(invalid)?;
        }
        if bytes != data.len() as u64 {
            return Err(invalid());
        }
        Ok(Self {
            size,
            format,
            levels,
            data,
        })
    }
    pub fn size(&self) -> [u32; 2] {
        self.size
    }
    pub fn format(&self) -> SampledFormat {
        self.format
    }
    pub fn levels(&self) -> u32 {
        self.levels
    }
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    pub fn mip(&self, level: u32) -> Option<([u32; 2], &[u8])> {
        if level >= self.levels {
            return None;
        }
        let mut rest = self.data.as_slice();
        let mut size = self.size;
        for _ in 0..level {
            rest = &rest[self.format.bytes(size) as usize..];
            size = size.map(|x| (x / 2).max(1));
        }
        Some((size, &rest[..self.format.bytes(size) as usize]))
    }
}
