use std::path::PathBuf;

use crate::Vector3;

#[derive(Debug, Clone, PartialEq)]
pub struct ModelMaterialData {
    pub name: String,
    pub diffuse_color: Vector3,
    pub specular_color: Vector3,
    pub shininess: f32,
    pub opacity: f32,
    pub diffuse_texture: Option<PathBuf>,
}

impl Default for ModelMaterialData {
    fn default() -> Self {
        Self {
            name: String::from("Default"),
            diffuse_color: Vector3::ONE,
            specular_color: Vector3::splat(0.5),
            shininess: 32.0,
            opacity: 1.0,
            diffuse_texture: None,
        }
    }
}

impl ModelMaterialData {
    pub fn is_valid(&self) -> bool {
        self.diffuse_color.is_finite()
            && self.specular_color.is_finite()
            && self.diffuse_color.x >= 0.0
            && self.diffuse_color.y >= 0.0
            && self.diffuse_color.z >= 0.0
            && self.specular_color.x >= 0.0
            && self.specular_color.y >= 0.0
            && self.specular_color.z >= 0.0
            && self.shininess.is_finite()
            && self.shininess >= 0.0
            && self.opacity.is_finite()
            && self.opacity >= 0.0
            && self.opacity <= 1.0
    }
}
