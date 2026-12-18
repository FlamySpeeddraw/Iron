use crate::Viewport;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum ViewportLayout {
    #[default]
    Fullscreen,

    Fixed(Viewport),

    Normalized {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    },

    BottomRight {
        width: f32,
        height: f32,
        margin: i32,
    },
}

impl ViewportLayout {
    pub const fn fullscreen() -> Self {
        Self::Fullscreen
    }

    pub const fn fixed(viewport: Viewport) -> Self {
        Self::Fixed(viewport)
    }

    pub const fn normalized(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self::Normalized {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn bottom_right(width: f32, height: f32, margin: i32) -> Self {
        Self::BottomRight {
            width,
            height,
            margin,
        }
    }

    pub const fn left_half() -> Self {
        Self::normalized(0.0, 0.0, 0.5, 1.0)
    }

    pub const fn right_half() -> Self {
        Self::normalized(0.5, 0.0, 0.5, 1.0)
    }

    pub const fn top_half() -> Self {
        Self::normalized(0.0, 0.5, 1.0, 0.5)
    }

    pub const fn bottom_half() -> Self {
        Self::normalized(0.0, 0.0, 1.0, 0.5)
    }

    pub fn resolve(&self, framebuffer_width: i32, framebuffer_height: i32) -> Option<Viewport> {
        if framebuffer_width <= 0 || framebuffer_height <= 0 {
            return None;
        }

        let viewport = match *self {
            Self::Fullscreen => Viewport::full(framebuffer_width, framebuffer_height),

            Self::Fixed(viewport) => viewport,

            Self::Normalized {
                x,
                y,
                width,
                height,
            } => Viewport::from_normalized(
                x,
                y,
                width,
                height,
                framebuffer_width,
                framebuffer_height,
            )?,

            Self::BottomRight {
                width,
                height,
                margin,
            } => {
                if !width.is_finite()
                    || !height.is_finite()
                    || width <= 0.0
                    || height <= 0.0
                    || width > 1.0
                    || height > 1.0
                    || margin < 0
                {
                    return None;
                }

                let width = (framebuffer_width as f64 * width as f64).round() as i32;

                let height = (framebuffer_height as f64 * height as f64).round() as i32;

                let x = framebuffer_width.checked_sub(width)?.checked_sub(margin)?;

                Viewport::new(x, margin, width, height)
            }
        };

        viewport
            .fits_within(framebuffer_width, framebuffer_height)
            .then_some(viewport)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_layout() {
        let layout = ViewportLayout::fullscreen();

        assert_eq!(layout.resolve(1280, 720), Some(Viewport::full(1280, 720)),);
    }

    #[test]
    fn fixed_layout() {
        let viewport = Viewport::new(20, 20, 320, 180);

        let layout = ViewportLayout::fixed(viewport);

        assert_eq!(layout.resolve(1280, 720), Some(viewport),);
    }

    #[test]
    fn left_half_layout() {
        assert_eq!(
            ViewportLayout::left_half().resolve(1280, 720),
            Some(Viewport::new(0, 0, 640, 720)),
        );
    }

    #[test]
    fn right_half_layout() {
        assert_eq!(
            ViewportLayout::right_half().resolve(1280, 720),
            Some(Viewport::new(640, 0, 640, 720)),
        );
    }

    #[test]
    fn bottom_right_layout() {
        let layout = ViewportLayout::bottom_right(0.25, 0.25, 16);

        assert_eq!(
            layout.resolve(1280, 720),
            Some(Viewport::new(944, 16, 320, 180)),
        );
    }

    #[test]
    fn automatic_resize() {
        let layout = ViewportLayout::bottom_right(0.25, 0.25, 16);

        assert_eq!(
            layout.resolve(1920, 1080),
            Some(Viewport::new(1424, 16, 480, 270)),
        );
    }

    #[test]
    fn reject_invalid_framebuffer() {
        let layout = ViewportLayout::fullscreen();

        assert!(layout.resolve(0, 720).is_none());
        assert!(layout.resolve(1280, 0).is_none());
    }

    #[test]
    fn reject_invalid_margin() {
        let layout = ViewportLayout::bottom_right(0.25, 0.25, -1);

        assert!(layout.resolve(1280, 720).is_none());
    }

    #[test]
    fn reject_invalid_scale() {
        let layout = ViewportLayout::bottom_right(1.5, 0.25, 16);

        assert!(layout.resolve(1280, 720).is_none());
    }

    #[test]
    fn reject_outside_framebuffer() {
        let layout = ViewportLayout::fixed(Viewport::new(1200, 0, 200, 200));

        assert!(layout.resolve(1280, 720).is_none());
    }
}
