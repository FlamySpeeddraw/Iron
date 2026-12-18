#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Viewport {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Viewport {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn full(width: i32, height: i32) -> Self {
        Self::new(0, 0, width, height)
    }

    pub const fn position(&self) -> (i32, i32) {
        (self.x, self.y)
    }

    pub const fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    pub const fn is_valid(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.x.checked_add(self.width).is_some()
            && self.y.checked_add(self.height).is_some()
    }

    pub fn aspect_ratio(&self) -> f32 {
        if !self.is_valid() {
            return 1.0;
        }

        self.width as f32 / self.height as f32
    }

    pub const fn with_position(mut self, x: i32, y: i32) -> Self {
        self.x = x;
        self.y = y;

        self
    }

    pub const fn with_size(mut self, width: i32, height: i32) -> Self {
        self.width = width;
        self.height = height;

        self
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        self.is_valid()
            && x >= self.x
            && y >= self.y
            && x < self.x + self.width
            && y < self.y + self.height
    }

    pub fn fits_within(&self, width: i32, height: i32) -> bool {
        self.is_valid()
            && self.x >= 0
            && self.y >= 0
            && self.x + self.width <= width
            && self.y + self.height <= height
    }

    pub fn from_top_left(
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        framebuffer_height: i32,
    ) -> Option<Self> {
        let bottom = framebuffer_height.checked_sub(y)?.checked_sub(height)?;

        let viewport = Self::new(x, bottom, width, height);

        viewport.is_valid().then_some(viewport)
    }

    pub fn from_normalized(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        framebuffer_width: i32,
        framebuffer_height: i32,
    ) -> Option<Self> {
        if framebuffer_width <= 0
            || framebuffer_height <= 0
            || !x.is_finite()
            || !y.is_finite()
            || !width.is_finite()
            || !height.is_finite()
            || x < 0.0
            || y < 0.0
            || width <= 0.0
            || height <= 0.0
            || x + width > 1.0
            || y + height > 1.0
        {
            return None;
        }

        let fw = framebuffer_width as f64;
        let fh = framebuffer_height as f64;

        let left = (x as f64 * fw).round() as i32;
        let bottom = (y as f64 * fh).round() as i32;

        let right = ((x + width) as f64 * fw).round() as i32;

        let top = ((y + height) as f64 * fh).round() as i32;

        let viewport = Self::new(left, bottom, right - left, top - bottom);

        viewport
            .fits_within(framebuffer_width, framebuffer_height)
            .then_some(viewport)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_viewport() {
        let viewport = Viewport::full(1280, 720);

        assert_eq!(viewport.position(), (0, 0));
        assert_eq!(viewport.size(), (1280, 720));
        assert!(viewport.is_valid());
    }

    #[test]
    fn reject_zero_dimensions() {
        assert!(!Viewport::full(0, 720).is_valid());
        assert!(!Viewport::full(1280, 0).is_valid());
    }

    #[test]
    fn reject_negative_dimensions() {
        assert!(!Viewport::full(-1, 720).is_valid());
        assert!(!Viewport::full(1280, -1).is_valid());
    }

    #[test]
    fn reject_overflow() {
        let viewport = Viewport::new(i32::MAX, 0, 10, 10);

        assert!(!viewport.is_valid());
    }

    #[test]
    fn aspect_ratio() {
        let viewport = Viewport::full(1920, 1080);

        assert!((viewport.aspect_ratio() - 16.0 / 9.0).abs() < 0.00001);
    }

    #[test]
    fn contains_point() {
        let viewport = Viewport::new(10, 20, 100, 200);

        assert!(viewport.contains(10, 20));
        assert!(viewport.contains(109, 219));
        assert!(!viewport.contains(110, 220));
        assert!(!viewport.contains(0, 0));
    }

    #[test]
    fn fits_within_framebuffer() {
        let viewport = Viewport::new(920, 20, 340, 200);

        assert!(viewport.fits_within(1280, 720));
        assert!(!viewport.fits_within(1024, 720));
    }

    #[test]
    fn convert_top_left() {
        let viewport = Viewport::from_top_left(20, 30, 200, 100, 720);

        assert_eq!(viewport, Some(Viewport::new(20, 590, 200, 100)),);
    }

    #[test]
    fn normalized_left_half() {
        let viewport = Viewport::from_normalized(0.0, 0.0, 0.5, 1.0, 1280, 720);

        assert_eq!(viewport, Some(Viewport::new(0, 0, 640, 720)),);
    }

    #[test]
    fn normalized_right_half() {
        let viewport = Viewport::from_normalized(0.5, 0.0, 0.5, 1.0, 1280, 720);

        assert_eq!(viewport, Some(Viewport::new(640, 0, 640, 720)),);
    }

    #[test]
    fn normalized_odd_width() {
        let left = Viewport::from_normalized(0.0, 0.0, 0.5, 1.0, 1281, 720).unwrap();

        let right = Viewport::from_normalized(0.5, 0.0, 0.5, 1.0, 1281, 720).unwrap();

        assert_eq!(left.x + left.width, right.x);
        assert_eq!(left.width + right.width, 1281);
    }

    #[test]
    fn reject_invalid_normalized_viewport() {
        assert!(Viewport::from_normalized(0.8, 0.0, 0.5, 1.0, 1280, 720,).is_none());
    }
}
