use crate::{
    DirectionalLight, EngineError, EngineResult, Matrix4, PointLight, Quaternion, SpotLight,
    Vector3,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightComponent {
    Directional(DirectionalLight),
    Point(PointLight),
    Spot(SpotLight),
}
impl LightComponent {
    pub const fn directional(direction: Vector3, intensity: f32) -> Self {
        Self::Directional(DirectionalLight::new(direction, Vector3::ONE, intensity))
    }
    pub const fn point(light: PointLight) -> Self {
        Self::Point(light)
    }
    pub const fn spot(light: SpotLight) -> Self {
        Self::Spot(light)
    }
    pub(crate) fn transformed(
        mut self,
        world: Matrix4,
        rotation: Quaternion,
    ) -> EngineResult<Self> {
        let valid = match &mut self {
            Self::Directional(l) => {
                l.direction = rotation.rotate_vector(l.direction);
                l.is_valid()
            }
            Self::Point(l) => {
                l.position = world.transform_point_3d(l.position);
                l.is_valid()
            }
            Self::Spot(l) => {
                l.position = world.transform_point_3d(l.position);
                l.direction = rotation.rotate_vector(l.direction);
                l.is_valid()
            }
        };
        if !valid {
            return Err(EngineError("Invalid scene light".into()));
        }
        Ok(self)
    }
}
