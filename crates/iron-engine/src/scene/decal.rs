use super::Material;
use crate::{EngineError, EngineResult, Vector3};

pub const MAX_DECALS: usize = 32;
pub(super) type PackedDecal = [[f32; 4]; 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecalShape {
    Rectangle,
    Ellipse,
    Ring,
}

#[derive(Clone, Copy, Debug)]
pub struct Decal {
    pub center: Vector3,
    pub normal: Vector3,
    pub tangent: Vector3,
    pub half_extents: Vector3,
    pub shape: DecalShape,
    pub material: Material,
    pub opacity: f32,
}

impl Decal {
    pub(super) fn encode(self) -> EngineResult<PackedDecal> {
        let invalid = || EngineError("Invalid decal projection or material".into());
        let n = self.normal.try_normalized().ok_or_else(invalid)?;
        let b = n.cross(self.tangent).try_normalized().ok_or_else(invalid)?;
        let t = b.cross(n);
        let e = self.half_extents;
        let m = self.material;
        if !self.center.is_finite()
            || !e.is_finite()
            || e.x <= 0.
            || e.y <= 0.
            || e.z <= 0.
            || !m.albedo.iter().all(|v| v.is_finite() && *v >= 0.)
            || !m.emission.is_finite()
            || m.emission < 0.
            || ![self.opacity, m.metallic, m.roughness]
                .iter()
                .all(|v| (0.0..=1.0).contains(v))
        {
            return Err(invalid());
        }
        let shape = match self.shape {
            DecalShape::Rectangle => 0.,
            DecalShape::Ellipse => 1.,
            DecalShape::Ring => 2.,
        };
        let [r, g, b] = m.albedo;
        Ok([
            [self.center.x, self.center.y, self.center.z, self.opacity],
            [n.x, n.y, n.z, e.z],
            [t.x, t.y, t.z, e.x],
            [r, g, b, m.metallic],
            [m.roughness, m.emission, e.y, shape],
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_projection_and_orthogonalizes_tangent() {
        let mut d = Decal {
            center: Vector3::ZERO,
            normal: Vector3::Y,
            tangent: Vector3::X + Vector3::Y,
            half_extents: Vector3::ONE,
            shape: DecalShape::Rectangle,
            material: Material {
                albedo: [1.; 3],
                metallic: 0.,
                roughness: 1.,
                emission: 0.,
            },
            opacity: 1.,
        };
        assert_eq!(d.encode().unwrap()[2], [1., 0., 0., 1.]);
        d.tangent = d.normal;
        assert!(d.encode().is_err());
        d.tangent = Vector3::X;
        d.half_extents.z = 0.;
        assert!(d.encode().is_err());
        d.half_extents.z = 1.;
        d.opacity = f32::NAN;
        assert!(d.encode().is_err());
    }
}
