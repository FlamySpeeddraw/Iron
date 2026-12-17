use crate::{DirectionalLight, PointLight, SpotLight};

#[derive(Debug, Clone)]
pub enum LightComponent {
    Directional(DirectionalLight),
    Point(PointLight),
    Spot(SpotLight),
}

impl LightComponent {
    pub fn directional(light: DirectionalLight) -> Self {
        Self::Directional(light)
    }

    pub fn point(light: PointLight) -> Self {
        Self::Point(light)
    }

    pub fn spot(light: SpotLight) -> Self {
        Self::Spot(light)
    }

    pub fn is_directional(&self) -> bool {
        matches!(self, Self::Directional(_))
    }

    pub fn is_point(&self) -> bool {
        matches!(self, Self::Point(_))
    }

    pub fn is_spot(&self) -> bool {
        matches!(self, Self::Spot(_))
    }
}
