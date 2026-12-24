use crate::{
    EngineError, EngineResult, SampledFormat, SampledTexture, TextureAsset, TextureId,
    backend::GraphicsResourceBackend,
};
use std::path::Path;
use texpresso::Format;

impl TextureAsset {
    pub fn compress(&self, mipmaps: bool) -> EngineResult<SampledTexture> {
        let (format, codec) = if self.pixels().as_chunks::<4>().0.iter().all(|p| p[3] == 255) {
            (SampledFormat::Bc1, Format::Bc1)
        } else {
            (SampledFormat::Bc3, Format::Bc3)
        };
        let mut data = Vec::new();
        let mut levels = 0;
        let mut size = self.size();
        let mut pixels = std::borrow::Cow::Borrowed(self.pixels());
        loop {
            let [w, h] = size;
            let start = data.len();
            data.resize(start + format.bytes(size) as usize, 0);
            codec.compress(
                &pixels,
                w as usize,
                h as usize,
                Default::default(),
                &mut data[start..],
            );
            levels += 1;
            if !mipmaps || size == [1, 1] {
                break;
            }
            let src = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(w, h, pixels.as_ref())
                .ok_or_else(|| EngineError("Invalid mip source".into()))?;
            size = size.map(|x| (x / 2).max(1));
            pixels = std::borrow::Cow::Owned(
                image::imageops::resize(
                    &src,
                    size[0],
                    size[1],
                    image::imageops::FilterType::Triangle,
                )
                .into_raw(),
            );
        }
        SampledTexture::new(self.size(), format, levels, data)
    }
}

impl SampledTexture {
    pub fn decompress(&self) -> EngineResult<Self> {
        let mut data = Vec::new();
        for level in 0..self.levels {
            let (size, bytes) = self.mip(level).unwrap();
            let codec = match self.format {
                SampledFormat::Bc1 => Format::Bc1,
                SampledFormat::Bc3 => Format::Bc3,
                SampledFormat::Rgba8 => {
                    data.extend_from_slice(bytes);
                    continue;
                }
            };
            let start = data.len();
            let len = SampledFormat::Rgba8.bytes(size) as usize;
            data.try_reserve(len)
                .map_err(|e| EngineError(e.to_string()))?;
            data.resize(start + len, 0);
            codec.decompress(
                bytes,
                size[0] as usize,
                size[1] as usize,
                &mut data[start..],
            );
        }
        Self::new(self.size, SampledFormat::Rgba8, self.levels, data)
    }

    pub fn upload(&self, backend: &mut dyn GraphicsResourceBackend) -> EngineResult<TextureId> {
        if backend.supports_sampled_texture(self) {
            return backend.upload_sampled_texture(self);
        }
        if self.format != SampledFormat::Rgba8 {
            let fallback = self.decompress()?;
            if backend.supports_sampled_texture(&fallback) {
                return backend.upload_sampled_texture(&fallback);
            }
        }
        Err(EngineError(
            "Unsupported sampled texture or mip chain".into(),
        ))
    }

    pub fn save(&self, path: impl AsRef<Path>) -> EngineResult<()> {
        use std::io::Write;
        let write = || -> std::io::Result<()> {
            let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
            file.write_all(b"IRTX")?;
            let tag = match self.format {
                SampledFormat::Rgba8 => 0,
                SampledFormat::Bc1 => 1,
                SampledFormat::Bc3 => 3,
            };
            let mut header = vec![1, tag, self.levels as u8, 0];
            for n in self.size {
                header.extend(n.to_le_bytes());
            }
            file.write_all(&header)?;
            file.write_all(&checksum(&header, &self.data).to_le_bytes())?;
            file.write_all(&self.data)?;
            file.flush()
        };
        write().map_err(|e| EngineError(e.to_string()))
    }

    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        let mut bytes = std::fs::read(path).map_err(|e| EngineError(e.to_string()))?;
        let invalid = || EngineError("Invalid IRTX texture".into());
        if bytes.len() < 20
            || &bytes[..5] != b"IRTX\x01"
            || bytes[7] != 0
            || bytes[16..20] != checksum(&bytes[4..16], &bytes[20..]).to_le_bytes()
        {
            return Err(invalid());
        }
        let format = match bytes[5] {
            0 => SampledFormat::Rgba8,
            1 => SampledFormat::Bc1,
            3 => SampledFormat::Bc3,
            _ => return Err(invalid()),
        };
        let size = [8, 12].map(|i| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap()));
        let levels = u32::from(bytes[6]);
        bytes.drain(..20);
        Self::new(size, format, levels, bytes)
    }
}
fn checksum(header: &[u8], data: &[u8]) -> u32 {
    let mut hash = crc32fast::Hasher::new();
    hash.update(header);
    hash.update(data);
    hash.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_sizes_and_odd_mips() -> EngineResult<()> {
        for (alpha, format, block) in [(255, SampledFormat::Bc1, 8), (128, SampledFormat::Bc3, 16)]
        {
            let source = TextureAsset::from_rgba8([9, 7], [255, 0, 0, alpha].repeat(63))?;
            let texture = source.compress(true)?;
            assert_eq!(texture.format(), format);
            assert_eq!(texture.levels(), 4);
            assert_eq!(texture.data().len(), 9 * block);
            let decoded = texture.decompress()?;
            for (i, size) in [[9, 7], [4, 3], [2, 1], [1, 1]].into_iter().enumerate() {
                let (actual, pixels) = decoded.mip(i as u32).unwrap();
                assert_eq!(actual, size);
                assert!(
                    pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .all(|p| *p == [255, 0, 0, alpha])
                );
            }
            assert!(texture.mip(4).is_none());
            assert!(texture.data().len() < decoded.data().len());
            assert_eq!(source.compress(false)?.data(), texture.mip(0).unwrap().1);
        }
        Ok(())
    }

    #[test]
    fn offline_roundtrip_and_corruption() -> EngineResult<()> {
        let texture =
            TextureAsset::from_rgba8([1, 5], [0, 255, 0, 75].repeat(5))?.compress(true)?;
        let path = std::env::temp_dir().join(format!("iron-texture-{}.irtx", std::process::id()));
        texture.save(&path)?;
        let loaded = SampledTexture::load(&path)?;
        assert_eq!(loaded.size(), [1, 5]);
        assert_eq!(loaded.format(), SampledFormat::Bc3);
        assert_eq!(loaded.levels(), 3);
        assert_eq!(loaded.data(), texture.data());
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[20] ^= 1;
        std::fs::write(&path, bytes).unwrap();
        assert!(SampledTexture::load(&path).is_err());
        std::fs::remove_file(path).unwrap();
        Ok(())
    }

    #[test]
    fn invalid_layouts() {
        for (size, levels, len) in [
            ([0, 2], 1, 8),
            ([4, 4], 0, 0),
            ([4, 4], 4, 32),
            ([5, 4], 1, 8),
            ([1, 1], 1, 9),
            ([u32::MAX; 2], 1, 8),
        ] {
            assert!(SampledTexture::new(size, SampledFormat::Bc1, levels, vec![0; len]).is_err());
        }
    }
}
