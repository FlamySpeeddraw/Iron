use crate::{EngineError, EngineResult, HeightMap};
use std::path::Path;
impl HeightMap {
    pub fn load(
        path: impl AsRef<Path>,
        spacing: f32,
        scale: f32,
        offset: f32,
    ) -> EngineResult<Self> {
        let image = image::open(path)
            .map_err(|e| EngineError(e.to_string()))?
            .to_luma32f();
        let (w, h) = image.dimensions();
        let mut samples = image.into_raw();
        for height in &mut samples {
            *height = height.mul_add(scale, offset);
        }
        Self::new(w as usize, h as usize, spacing, samples)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_preserves_sixteen_bit_elevation_steps() {
        let path = std::env::temp_dir().join(format!(
            "iron-height-{}-{}.png",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let image =
            image::ImageBuffer::<image::Luma<u16>, _>::from_raw(2, 2, vec![0, 32767, 32768, 65535])
                .unwrap();
        let mut file = std::fs::File::create_new(&path).unwrap();
        image.write_to(&mut file, image::ImageFormat::Png).unwrap();
        drop(file);
        let map = HeightMap::load(&path, 0.5, 65535., -32768.);
        std::fs::remove_file(path).unwrap();
        let map = map.unwrap();
        assert_eq!(map.dimensions(), [2, 2]);
        assert_eq!(map.spacing(), 0.5);
        for (i, h) in [-32768., -1., 0., 32767.].into_iter().enumerate() {
            assert!((map.height(i % 2, i / 2).unwrap() - h).abs() < 0.01);
        }
    }
}
