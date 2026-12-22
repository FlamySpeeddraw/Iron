use crate::{EngineError, EngineResult};
use std::path::Path;
pub struct EnvironmentMap {
    pub(crate) pixels: Vec<[f32; 4]>,
}
impl EnvironmentMap {
    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        let image = image::open(path).map_err(|e| EngineError(e.to_string()))?;
        let linear =
            image.color() == image::ColorType::Rgb32F || image.color() == image::ColorType::Rgba32F;
        let mut rgb = image.into_rgb32f();
        if !linear {
            for c in rgb.as_flat_samples_mut().samples {
                *c = if *c <= 0.04045 {
                    *c / 12.92
                } else {
                    ((*c + 0.055) / 1.055).powf(2.4)
                };
            }
        }
        let image = image::imageops::resize(&rgb, 128, 64, image::imageops::FilterType::Triangle);
        let mut pixels = Vec::with_capacity(8192);
        for p in image.pixels() {
            let [r, g, b] = p.0;
            if !p.0.iter().all(|c| c.is_finite()) {
                return Err(EngineError("Invalid environment pixel".into()));
            }
            pixels.push([r, g, b, 1.]);
        }
        Ok(Self { pixels })
    }
}
