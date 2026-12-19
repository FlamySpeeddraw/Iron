use crate::{Matrix4, Transform};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InstanceData {
    pub model: Matrix4,
    pub color: [f32; 4],
}

impl InstanceData {
    pub const FLOAT_COUNT: usize = 20;
    pub const SIZE: usize = 80;
    pub const STRIDE: i32 = 80;

    pub const MODEL_OFFSET: i32 = 0;
    pub const COLOR_OFFSET: i32 = 64;

    pub const FIRST_ATTRIBUTE: u32 = 4;
    pub const COLOR_ATTRIBUTE: u32 = 8;

    pub const fn new(model: Matrix4, color: [f32; 4]) -> Self {
        Self { model, color }
    }

    pub fn from_transform(transform: Transform, color: [f32; 4]) -> Self {
        Self::new(transform.to_matrix(), color)
    }

    pub fn to_array(self) -> [f32; 20] {
        let mut data = [0.0; Self::FLOAT_COUNT];

        data[..16].copy_from_slice(&self.model.to_array());

        data[16..].copy_from_slice(&self.color);

        data
    }

    pub fn is_valid(&self) -> bool {
        self.model.is_finite() && self.color.iter().all(|value| value.is_finite())
    }
}

impl Default for InstanceData {
    fn default() -> Self {
        Self {
            model: Matrix4::IDENTITY,
            color: [1.0; 4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vector3;

    #[test]
    fn correct_instance_size() {
        assert_eq!(InstanceData::SIZE, 80);
        assert_eq!(InstanceData::FLOAT_COUNT, 20);
        assert_eq!(InstanceData::STRIDE, 80);
    }

    #[test]
    fn correct_offsets() {
        assert_eq!(InstanceData::MODEL_OFFSET, 0);
        assert_eq!(InstanceData::COLOR_OFFSET, 64);
    }

    #[test]
    fn default_instance() {
        let instance = InstanceData::default();

        assert_eq!(instance.model, Matrix4::IDENTITY);
        assert_eq!(instance.color, [1.0; 4]);
    }

    #[test]
    fn correct_matrix_data() {
        let instance = InstanceData::default();
        let data = instance.to_array();

        assert_eq!(&data[..16], &Matrix4::IDENTITY.to_array(),);
    }

    #[test]
    fn correct_color_data() {
        let instance = InstanceData::new(Matrix4::IDENTITY, [0.1, 0.2, 0.3, 1.0]);

        let data = instance.to_array();

        assert_eq!(&data[16..], &[0.1, 0.2, 0.3, 1.0],);
    }

    #[test]
    fn instance_from_transform() {
        let transform = Transform::from_position(Vector3::new(1.0, 2.0, 3.0));

        let instance = InstanceData::from_transform(transform, [1.0; 4]);

        assert_eq!(instance.model, transform.to_matrix(),);
    }

    #[test]
    fn valid_instance() {
        assert!(InstanceData::default().is_valid());
    }

    #[test]
    fn reject_nan_color() {
        let instance = InstanceData::new(Matrix4::IDENTITY, [f32::NAN, 1.0, 1.0, 1.0]);

        assert!(!instance.is_valid());
    }

    #[test]
    fn reject_infinite_color() {
        let instance = InstanceData::new(Matrix4::IDENTITY, [1.0, f32::INFINITY, 1.0, 1.0]);

        assert!(!instance.is_valid());
    }
}
