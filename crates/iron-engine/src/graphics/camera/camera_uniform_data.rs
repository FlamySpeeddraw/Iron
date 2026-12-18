use super::Camera;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraUniformData {
    data: [f32; 52],
}

impl CameraUniformData {
    pub const FLOAT_COUNT: usize = 52;
    pub const SIZE: usize = Self::FLOAT_COUNT * size_of::<f32>();

    pub const VIEW_OFFSET: usize = 0;
    pub const PROJECTION_OFFSET: usize = 64;
    pub const VIEW_PROJECTION_OFFSET: usize = 128;
    pub const POSITION_OFFSET: usize = 192;

    pub fn new(camera: &Camera) -> Self {
        let mut data = [0.0; Self::FLOAT_COUNT];

        data[0..16].copy_from_slice(&camera.view_matrix().to_array());

        data[16..32].copy_from_slice(&camera.projection_matrix().to_array());

        data[32..48].copy_from_slice(&camera.view_projection_matrix().to_array());

        let position = camera.position();

        data[48..52].copy_from_slice(&[position.x, position.y, position.z, 1.0]);

        Self { data }
    }

    pub const fn as_slice(&self) -> &[f32] {
        &self.data
    }

    pub const fn as_array(&self) -> &[f32; 52] {
        &self.data
    }

    pub fn into_array(self) -> [f32; 52] {
        self.data
    }
}

impl From<&Camera> for CameraUniformData {
    fn from(camera: &Camera) -> Self {
        Self::new(camera)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Vector3;

    #[test]
    fn correct_buffer_size() {
        assert_eq!(CameraUniformData::SIZE, 208);
        assert_eq!(CameraUniformData::FLOAT_COUNT, 52);
    }

    #[test]
    fn correct_offsets() {
        assert_eq!(CameraUniformData::VIEW_OFFSET, 0);
        assert_eq!(CameraUniformData::PROJECTION_OFFSET, 64);
        assert_eq!(CameraUniformData::VIEW_PROJECTION_OFFSET, 128,);
        assert_eq!(CameraUniformData::POSITION_OFFSET, 192);
    }

    #[test]
    fn correct_view_matrix() {
        let camera = Camera::default();
        let data = CameraUniformData::new(&camera);

        assert_eq!(&data.as_slice()[0..16], &camera.view_matrix().to_array(),);
    }

    #[test]
    fn correct_projection_matrix() {
        let camera = Camera::default();
        let data = CameraUniformData::new(&camera);

        assert_eq!(
            &data.as_slice()[16..32],
            &camera.projection_matrix().to_array(),
        );
    }

    #[test]
    fn correct_view_projection_matrix() {
        let camera = Camera::default();
        let data = CameraUniformData::new(&camera);

        assert_eq!(
            &data.as_slice()[32..48],
            &camera.view_projection_matrix().to_array(),
        );
    }

    #[test]
    fn correct_camera_position() {
        let mut camera = Camera::default();

        camera.set_position(Vector3::new(1.0, 2.0, 3.0));

        let data = CameraUniformData::new(&camera);

        assert_eq!(&data.as_slice()[48..52], &[1.0, 2.0, 3.0, 1.0],);
    }

    #[test]
    fn unchanged_camera_data() {
        let camera = Camera::default();

        assert_eq!(
            CameraUniformData::new(&camera),
            CameraUniformData::new(&camera),
        );
    }

    #[test]
    fn changed_camera_data() {
        let mut camera = Camera::default();

        let first = CameraUniformData::new(&camera);

        camera.set_position(Vector3::new(5.0, 0.0, 0.0));

        let second = CameraUniformData::new(&camera);

        assert_ne!(first, second);
    }
}
