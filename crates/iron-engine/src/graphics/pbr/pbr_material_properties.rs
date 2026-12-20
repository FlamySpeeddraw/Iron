use crate::Vector3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PbrMaterialProperties {
    pub albedo: Vector3,
    pub metallic: f32,
    pub roughness: f32,
    pub ambient_occlusion: f32,
    pub emissive: Vector3,
    pub emissive_strength: f32,
    pub opacity: f32,
}

impl PbrMaterialProperties {
    pub const MIN_ROUGHNESS: f32 = 0.045;

    pub const fn new(albedo: Vector3, metallic: f32, roughness: f32) -> Self {
        Self {
            albedo,
            metallic,
            roughness,
            ambient_occlusion: 1.0,
            emissive: Vector3::ZERO,
            emissive_strength: 0.0,
            opacity: 1.0,
        }
    }

    pub const fn dielectric(albedo: Vector3, roughness: f32) -> Self {
        Self::new(albedo, 0.0, roughness)
    }

    pub const fn metal(albedo: Vector3, roughness: f32) -> Self {
        Self::new(albedo, 1.0, roughness)
    }

    pub const fn with_albedo(mut self, albedo: Vector3) -> Self {
        self.albedo = albedo;
        self
    }

    pub const fn with_metallic(mut self, metallic: f32) -> Self {
        self.metallic = metallic;
        self
    }

    pub const fn with_roughness(mut self, roughness: f32) -> Self {
        self.roughness = roughness;
        self
    }

    pub const fn with_ambient_occlusion(mut self, ambient_occlusion: f32) -> Self {
        self.ambient_occlusion = ambient_occlusion;
        self
    }

    pub const fn with_emissive(mut self, color: Vector3, strength: f32) -> Self {
        self.emissive = color;
        self.emissive_strength = strength;
        self
    }

    pub const fn with_opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    pub fn is_metallic(&self) -> bool {
        self.metallic == 1.0
    }

    pub fn is_dielectric(&self) -> bool {
        self.metallic == 0.0
    }

    pub fn is_emissive(&self) -> bool {
        self.emissive_strength > 0.0 && self.emissive != Vector3::ZERO
    }

    pub fn is_transparent(&self) -> bool {
        self.opacity < 1.0
    }

    pub fn effective_roughness(&self) -> f32 {
        self.roughness.clamp(Self::MIN_ROUGHNESS, 1.0)
    }

    pub fn emissive_color(&self) -> Vector3 {
        self.emissive * self.emissive_strength
    }

    pub fn reflectance(&self) -> Vector3 {
        let dielectric = Vector3::new(0.04, 0.04, 0.04);

        dielectric * (1.0 - self.metallic) + self.albedo * self.metallic
    }

    pub fn is_valid(&self) -> bool {
        Self::valid_color(self.albedo)
            && Self::valid_color(self.emissive)
            && Self::valid_factor(self.metallic)
            && Self::valid_factor(self.roughness)
            && Self::valid_factor(self.ambient_occlusion)
            && Self::valid_factor(self.opacity)
            && self.emissive_strength.is_finite()
            && self.emissive_strength >= 0.0
            && self.emissive_color().is_finite()
    }

    fn valid_factor(value: f32) -> bool {
        (0.0..=1.0).contains(&value)
    }

    fn valid_color(color: Vector3) -> bool {
        Self::valid_factor(color.x) && Self::valid_factor(color.y) && Self::valid_factor(color.z)
    }
}

impl Default for PbrMaterialProperties {
    fn default() -> Self {
        Self::new(Vector3::ONE, 0.0, 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_properties() {
        let properties = PbrMaterialProperties::default();

        assert!(properties.is_valid());
        assert_eq!(properties.albedo, Vector3::ONE);
        assert_eq!(properties.metallic, 0.0);
        assert_eq!(properties.roughness, 0.5);
        assert_eq!(properties.ambient_occlusion, 1.0);
        assert_eq!(properties.opacity, 1.0);
    }

    #[test]
    fn dielectric_material() {
        let properties = PbrMaterialProperties::dielectric(Vector3::ONE, 0.5);

        assert!(properties.is_valid());
        assert!(properties.is_dielectric());
        assert!(!properties.is_metallic());
    }

    #[test]
    fn metallic_material() {
        let properties = PbrMaterialProperties::metal(Vector3::ONE, 0.2);

        assert!(properties.is_valid());
        assert!(properties.is_metallic());
        assert!(!properties.is_dielectric());
    }

    #[test]
    fn reject_invalid_metallic() {
        let properties = PbrMaterialProperties::default().with_metallic(1.5);

        assert!(!properties.is_valid());
    }

    #[test]
    fn reject_invalid_roughness() {
        let properties = PbrMaterialProperties::default().with_roughness(-0.1);

        assert!(!properties.is_valid());
    }

    #[test]
    fn reject_invalid_albedo() {
        let properties = PbrMaterialProperties::default().with_albedo(Vector3::new(2.0, 0.5, 0.5));

        assert!(!properties.is_valid());
    }

    #[test]
    fn reject_invalid_ambient_occlusion() {
        let properties = PbrMaterialProperties::default().with_ambient_occlusion(1.5);

        assert!(!properties.is_valid());
    }

    #[test]
    fn reject_non_finite_values() {
        let properties = PbrMaterialProperties::default().with_metallic(f32::NAN);

        assert!(!properties.is_valid());
    }

    #[test]
    fn minimum_roughness() {
        let properties = PbrMaterialProperties::default().with_roughness(0.0);

        assert!(properties.is_valid());
        assert_eq!(
            properties.effective_roughness(),
            PbrMaterialProperties::MIN_ROUGHNESS,
        );
    }

    #[test]
    fn emissive_material() {
        let properties =
            PbrMaterialProperties::default().with_emissive(Vector3::new(1.0, 0.5, 0.0), 4.0);

        assert!(properties.is_valid());
        assert!(properties.is_emissive());
        assert_eq!(properties.emissive_color(), Vector3::new(4.0, 2.0, 0.0),);
    }

    #[test]
    fn reject_negative_emissive_strength() {
        let properties = PbrMaterialProperties::default().with_emissive(Vector3::ONE, -1.0);

        assert!(!properties.is_valid());
    }

    #[test]
    fn transparent_material() {
        let properties = PbrMaterialProperties::default().with_opacity(0.5);

        assert!(properties.is_valid());
        assert!(properties.is_transparent());
    }

    #[test]
    fn reject_invalid_opacity() {
        let properties = PbrMaterialProperties::default().with_opacity(2.0);

        assert!(!properties.is_valid());
    }

    #[test]
    fn dielectric_reflectance() {
        let properties = PbrMaterialProperties::default();

        assert_eq!(properties.reflectance(), Vector3::new(0.04, 0.04, 0.04),);
    }

    #[test]
    fn metallic_reflectance() {
        let albedo = Vector3::new(1.0, 0.5, 0.2);

        let properties = PbrMaterialProperties::metal(albedo, 0.5);

        assert_eq!(properties.reflectance(), albedo);
    }
}
