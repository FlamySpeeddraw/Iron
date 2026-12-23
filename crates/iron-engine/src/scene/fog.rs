use crate::{EngineError, EngineResult, Vector3};

pub const MAX_FOG_VOLUMES: usize = 16;
pub(super) type PackedFog = [[f32; 4]; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FogShape {
    Sphere { radius: f32 },
    Box { half_extents: Vector3 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogVolume {
    pub center: Vector3,
    pub shape: FogShape,
    pub density: f32,
    pub scattering: Vector3,
    pub absorption: Vector3,
}

impl FogVolume {
    pub(super) fn encode(self) -> EngineResult<PackedFog> {
        let (extent, kind) = match self.shape {
            FogShape::Sphere { radius } => (Vector3::ONE * radius, 0.),
            FogShape::Box { half_extents } => (half_extents, 1.),
        };
        let s = self.scattering * self.density;
        let a = self.absorption * self.density;
        if !self.center.is_finite()
            || !extent.is_finite()
            || extent.to_array().iter().any(|&v| v <= 0.)
            || !self.density.is_finite()
            || self.density < 0.
            || self
                .scattering
                .to_array()
                .into_iter()
                .chain(self.absorption.to_array())
                .any(|v| v < 0.)
            || !((s + a) * MAX_FOG_VOLUMES as f32).is_finite()
        {
            return Err(EngineError(
                "Invalid fog volume geometry or optical coefficients".into(),
            ));
        }
        Ok([
            [self.center.x, self.center.y, self.center.z, kind],
            [extent.x, extent.y, extent.z, 0.],
            [s.x, s.y, s.z, 0.],
            [a.x, a.y, a.z, 0.],
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn density_scales_both_coefficients() {
        let mut fog = FogVolume {
            center: Vector3::ZERO,
            shape: FogShape::Sphere { radius: 1. },
            density: 2.,
            scattering: Vector3::X,
            absorption: Vector3::Y,
        };
        let packed = fog.encode().unwrap();
        assert_eq!(packed[2], [2., 0., 0., 0.]);
        assert_eq!(packed[3], [0., 2., 0., 0.]);
        fog.density = -1.;
        assert!(fog.encode().is_err());
        fog.density = 0.;
        assert!(fog.encode().is_ok());
        fog.absorption = -Vector3::X;
        assert!(fog.encode().is_err());
        fog.absorption = Vector3::ZERO;
        fog.shape = FogShape::Box {
            half_extents: Vector3::X,
        };
        assert!(fog.encode().is_err());
        fog.shape = FogShape::Sphere { radius: f32::NAN };
        assert!(fog.encode().is_err());
    }
}
