use crate::{Camera, EngineError, EngineResult, Matrix4, Projection, Vector3, Vector4};

pub const CASCADE_COUNT: usize = 4;
pub const SHADOW_RESOLUTION: usize = 512;
pub(super) const PARAM_WORDS: usize = CASCADE_COUNT * 16 + 6 * 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CascadeConfig {
    pub max_distance: f32,
    pub split_lambda: f32,
    pub transition: f32,
    pub caster_padding: f32,
    pub depth_bias: f32,
    pub normal_bias: f32,
    /// Active side of each shadow map in texels, from 64 to SHADOW_RESOLUTION.
    pub resolution: usize,
    pub filter_radius: u32,
    pub visualize: bool,
}

impl Default for CascadeConfig {
    fn default() -> Self {
        Self {
            max_distance: 100.,
            split_lambda: 0.65,
            transition: 0.15,
            caster_padding: 40.,
            depth_bias: 0.35,
            normal_bias: 0.8,
            resolution: SHADOW_RESOLUTION,
            filter_radius: 1,
            visualize: false,
        }
    }
}

impl CascadeConfig {
    pub fn is_valid(self) -> bool {
        self.max_distance.is_finite()
            && self.max_distance > 0.
            && (0.0..=1.0).contains(&self.split_lambda)
            && (0.0..=0.5).contains(&self.transition)
            && [self.caster_padding, self.depth_bias, self.normal_bias]
                .into_iter()
                .all(|v| v.is_finite() && v >= 0.)
            && (64..=SHADOW_RESOLUTION).contains(&self.resolution)
            && self.filter_radius <= 2
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShadowCascade {
    pub near: f32,
    pub far: f32,
    pub blend_start: f32,
    pub texel_size: f32,
    pub matrix: Matrix4,
    pub depth_bias: f32,
}

pub fn shadow_cascades(
    camera: &Camera,
    sun: Vector3,
    config: CascadeConfig,
) -> EngineResult<[ShadowCascade; CASCADE_COUNT]> {
    let bad = || EngineError("Invalid shadow cascade configuration or projection".into());
    let light = sun.try_normalized().ok_or_else(bad)?;
    let up = if light.y.abs() > 0.98 {
        Vector3::X
    } else {
        Vector3::Y
    };
    let x = up.cross(light).normalized();
    let y = light.cross(x);
    let projection = camera.projection();
    let near = projection.near();
    let far = projection.far().min(config.max_distance);
    if !config.is_valid() || far <= near {
        return Err(bad());
    }
    let mut previous = near;
    let mut start = near;
    let mut valid = true;
    let cascades = std::array::from_fn(|i| {
        let t = (i + 1) as f32 / CASCADE_COUNT as f32;
        let linear = near + (far - near) * t;
        let end = if i + 1 == CASCADE_COUNT {
            far
        } else if projection.is_perspective() {
            let log = near * (far / near).powf(t);
            linear + (log - linear) * config.split_lambda
        } else {
            linear
        };
        let half_height = match projection {
            Projection::Perspective { fov_y, .. } => end * (fov_y * 0.5).tan(),
            Projection::Orthographic { height, .. } => height * 0.5,
        };
        let half_width = half_height * camera.aspect_ratio();
        let half_depth = (end - start) * 0.5;
        let center = camera.position() + camera.forward() * (start + half_depth);
        let radius = Vector3::new(half_width, half_height, half_depth).length();
        let resolution = config.resolution as f32;
        let extent = (radius * resolution / (resolution - 10.) * 16.).ceil() / 16.;
        let texel = 2. * extent / resolution;
        let depth = 2. * (extent + config.caster_padding);
        let row = |axis: Vector3, span: f32| {
            let snapped = (axis.dot(center) / texel).round() * texel;
            Vector4::from_vector3(axis / span, 0.5 - snapped / span)
        };
        let matrix = Matrix4::from_rows(
            row(x, 2. * extent),
            row(y, 2. * extent),
            row(-light, depth),
            Vector4::W,
        );
        let blend_start = end - (end - previous) * config.transition;
        let depth_bias = config.depth_bias * texel / depth;
        valid &= matrix.is_finite()
            && depth.is_finite()
            && depth_bias.is_finite()
            && (texel * config.normal_bias).is_finite()
            && end > previous
            && texel > 0.;
        let cascade = ShadowCascade {
            near: start,
            far: end,
            blend_start,
            texel_size: texel,
            matrix,
            depth_bias,
        };
        previous = end;
        start = blend_start;
        cascade
    });
    if !valid {
        return Err(bad());
    }
    Ok(cascades)
}

pub(super) fn write(
    words: &mut Vec<[u8; 4]>,
    cascades: &[ShadowCascade; CASCADE_COUNT],
    camera: &Camera,
    config: CascadeConfig,
) {
    for cascade in cascades {
        words.extend(cascade.matrix.to_array().map(f32::to_ne_bytes));
    }
    let forward = camera.forward();
    for row in [
        cascades.map(|c| c.far),
        cascades.map(|c| c.blend_start),
        cascades.map(|c| c.texel_size),
        cascades.map(|c| c.depth_bias),
        [forward.x, forward.y, forward.z, config.normal_bias],
        [
            config.filter_radius as f32,
            f32::from(config.visualize),
            config.resolution as f32,
            0.,
        ],
    ] {
        words.extend(row.map(f32::to_ne_bytes));
    }
}

#[cfg(test)]
mod tests;
