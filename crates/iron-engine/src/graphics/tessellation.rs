use crate::{
    Camera, EngineError, EngineResult, Geometry, HeightMap,
    backend::{Draw, FrameResources, RendererBackend},
};

#[derive(Clone, Copy, Debug)]
pub struct TessellationSettings {
    pub edge_pixels: f32,
    pub max_level: u32,
    pub displacement_scale: f32,
}
impl TessellationSettings {
    fn validate(self, limit: u32, peak: f32) -> EngineResult<()> {
        if !self.edge_pixels.is_finite()
            || self.edge_pixels <= 0.
            || self.max_level == 0
            || self.max_level > limit
            || !(peak * self.displacement_scale).is_finite()
        {
            return Err(EngineError(
                "Invalid tessellation factors or displacement scale".into(),
            ));
        }
        Ok(())
    }
}

pub struct PatchRenderer {
    resources: FrameResources,
    dimensions: [[u8; 4]; 3],
    limit: u32,
    peak: f32,
    vertices: u32,
}
impl PatchRenderer {
    pub fn new(
        backend: &mut dyn RendererBackend,
        geometry: &Geometry,
        map: &HeightMap,
    ) -> EngineResult<Self> {
        let limit = backend
            .max_tessellation_level()
            .filter(|&v| v > 0)
            .ok_or_else(|| EngineError("Triangle tessellation is unsupported".into()))?;
        let vertices = geometry.indices().len();
        let size = storage_size(vertices, map.samples().len())?;
        let mut data = Vec::new();
        data.try_reserve_exact(size / 4)
            .map_err(|e| EngineError(e.to_string()))?;
        data.resize(24, [0u8; 4]);
        for &index in geometry.indices() {
            let v = &geometry.vertices()[index as usize];
            data.extend(v.position.to_array().map(f32::to_ne_bytes));
            data.push(v.uv.x.to_ne_bytes());
            data.extend(v.normal.to_array().map(f32::to_ne_bytes));
            data.push(v.uv.y.to_ne_bytes());
        }
        data.extend(map.samples().iter().map(|h| h.to_ne_bytes()));
        data.resize(size / 4, [0; 4]);
        let [width, depth] = map.dimensions();
        data[18] = 1f32.to_ne_bytes();
        data[19] = 1f32.to_ne_bytes();
        data[20] = (width as u32).to_ne_bytes();
        data[21] = (depth as u32).to_ne_bytes();
        data[22] = ((vertices * 2) as u32).to_ne_bytes();
        backend.prepare_displaced_patches(size)?;
        let resources = backend
            .resources()
            .ok_or_else(|| EngineError("Missing patch resources".into()))?;
        backend.write_storage(data.as_flattened())?;
        let peak = map.samples().iter().fold(0f32, |p, h| p.max(h.abs()));
        Ok(Self {
            resources,
            dimensions: [data[20], data[21], data[22]],
            limit,
            peak,
            vertices: vertices as u32,
        })
    }
    pub fn update(
        &self,
        backend: &mut dyn RendererBackend,
        camera: &Camera,
        settings: TessellationSettings,
    ) -> EngineResult<()> {
        if backend.resources() != Some(self.resources) {
            return Err(EngineError("Patch resources are stale or foreign".into()));
        }
        settings.validate(self.limit, self.peak)?;
        let [w, h] = backend.extent().map(|v| v.max(1));
        let mut camera = camera.clone();
        if !camera.set_aspect_ratio(w as f32 / h as f32) {
            return Err(EngineError("Invalid patch projection".into()));
        }
        let vp = camera.view_projection_matrix();
        if !vp.is_finite() {
            return Err(EngineError("Invalid patch camera".into()));
        }
        let mut header = [[0u8; 4]; 24];
        header[..16].copy_from_slice(&vp.to_array().map(f32::to_ne_bytes));
        header[16..20].copy_from_slice(
            &[
                w as f32,
                h as f32,
                settings.edge_pixels,
                settings.max_level as f32,
            ]
            .map(f32::to_ne_bytes),
        );
        header[20..23].copy_from_slice(&self.dimensions);
        header[23] = settings.displacement_scale.to_ne_bytes();
        backend.write_storage(header.as_flattened())?;
        backend.set_draw(Draw::Direct {
            vertices: self.vertices,
            instances: 1,
        })
    }
}
fn storage_size(vertices: usize, samples: usize) -> EngineResult<usize> {
    vertices
        .checked_mul(8)
        .and_then(|v| v.checked_add(24))
        .and_then(|v| v.checked_add(samples))
        .and_then(|n| n.checked_next_multiple_of(4))
        .and_then(|n| n.checked_mul(4))
        .filter(|&n| n <= u32::MAX as usize)
        .ok_or_else(|| EngineError("Patch buffer exceeds address limits".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn patch_storage_aligns_displacement_rows() {
        assert_eq!(storage_size(3, 4).unwrap(), 208);
        assert_eq!(storage_size(6, 9).unwrap(), 336);
        assert!(storage_size(usize::MAX, 4).is_err());
        assert!(storage_size(3, usize::MAX).is_err());
        assert!(storage_size(3, u32::MAX as usize).is_err());
    }
    #[test]
    fn factors_require_supported_levels_and_finite_displacement() {
        let valid = TessellationSettings {
            edge_pixels: 12.,
            max_level: 32,
            displacement_scale: -2.,
        };
        assert!(valid.validate(32, 1.).is_ok());
        assert!(valid.validate(0, 1.).is_err());
        assert!(valid.validate(31, 1.).is_err());
        assert!(valid.validate(32, f32::MAX).is_err());
        for invalid in [
            TessellationSettings {
                edge_pixels: 0.,
                ..valid
            },
            TessellationSettings {
                max_level: 0,
                ..valid
            },
            TessellationSettings {
                edge_pixels: f32::NAN,
                ..valid
            },
            TessellationSettings {
                displacement_scale: f32::INFINITY,
                ..valid
            },
        ] {
            assert!(invalid.validate(64, 1.).is_err());
        }
    }
}
