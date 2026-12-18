use super::{Camera, CameraClearMode, ViewportLayout};

#[derive(Debug, Clone)]
pub struct CameraView<C = Camera> {
    camera: C,
    layout: ViewportLayout,
    clear_mode: CameraClearMode,
    order: i32,
    enabled: bool,
}

impl<C> CameraView<C> {
    pub fn new(camera: C, layout: ViewportLayout) -> Self {
        Self {
            camera,
            layout,
            clear_mode: CameraClearMode::Default,
            order: 0,
            enabled: true,
        }
    }

    pub fn camera(&self) -> &C {
        &self.camera
    }

    pub fn camera_mut(&mut self) -> &mut C {
        &mut self.camera
    }

    pub fn set_camera(&mut self, camera: C) {
        self.camera = camera;
    }

    pub fn layout(&self) -> ViewportLayout {
        self.layout
    }

    pub fn set_layout(&mut self, layout: ViewportLayout) {
        self.layout = layout;
    }

    pub fn clear_mode(&self) -> CameraClearMode {
        self.clear_mode
    }

    pub fn set_clear_mode(&mut self, clear_mode: CameraClearMode) {
        self.clear_mode = clear_mode;
    }

    pub fn order(&self) -> i32 {
        self.order
    }

    pub fn set_order(&mut self, order: i32) {
        self.order = order;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn with_order(mut self, order: i32) -> Self {
        self.order = order;

        self
    }

    pub fn with_clear_mode(mut self, clear_mode: CameraClearMode) -> Self {
        self.clear_mode = clear_mode;

        self
    }

    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_view_parameters() {
        let view = CameraView::new(Camera::default(), ViewportLayout::fullscreen());

        assert!(view.is_enabled());
        assert_eq!(view.order(), 0);

        assert_eq!(view.clear_mode(), CameraClearMode::Default,);
    }

    #[test]
    fn disable_view() {
        let mut view = CameraView::new(Camera::default(), ViewportLayout::fullscreen());

        view.set_enabled(false);

        assert!(!view.is_enabled());
    }

    #[test]
    fn custom_order() {
        let view = CameraView::new(Camera::default(), ViewportLayout::fullscreen()).with_order(10);

        assert_eq!(view.order(), 10);
    }

    #[test]
    fn custom_clear_mode() {
        let view = CameraView::new(Camera::default(), ViewportLayout::fullscreen())
            .with_clear_mode(CameraClearMode::None);

        assert!(!view.clear_mode().clears_buffers());
    }

    #[test]
    fn update_layout() {
        let mut view = CameraView::new(Camera::default(), ViewportLayout::fullscreen());

        view.set_layout(ViewportLayout::left_half());

        assert_eq!(view.layout(), ViewportLayout::left_half(),);
    }

    #[test]
    fn generic_camera_reference() {
        let view = CameraView::new(42u32, ViewportLayout::fullscreen());

        assert_eq!(*view.camera(), 42);
    }
}
