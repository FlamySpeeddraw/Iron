use super::Viewport;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScissorRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ScissorRect {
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
        self.width >= 0
            && self.height >= 0
            && self.x.checked_add(self.width).is_some()
            && self.y.checked_add(self.height).is_some()
    }

    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        self.is_valid()
            && x >= self.x
            && y >= self.y
            && x < self.x + self.width
            && y < self.y + self.height
    }

    pub fn intersection(&self, other: Self) -> Option<Self> {
        if !self.is_valid() || !other.is_valid() {
            return None;
        }

        let left = self.x.max(other.x);
        let bottom = self.y.max(other.y);

        let right = (self.x + self.width).min(other.x + other.width);

        let top = (self.y + self.height).min(other.y + other.height);

        if right <= left || top <= bottom {
            return None;
        }

        Some(Self::new(left, bottom, right - left, top - bottom))
    }
}

impl From<Viewport> for ScissorRect {
    fn from(viewport: Viewport) -> Self {
        Self::new(viewport.x, viewport.y, viewport.width, viewport.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_rectangle() {
        let rect = ScissorRect::new(10, 20, 100, 200);

        assert!(rect.is_valid());
        assert!(!rect.is_empty());
    }

    #[test]
    fn empty_rectangle() {
        let rect = ScissorRect::new(0, 0, 0, 100);

        assert!(rect.is_valid());
        assert!(rect.is_empty());
    }

    #[test]
    fn reject_negative_dimensions() {
        assert!(!ScissorRect::new(0, 0, -1, 100).is_valid());
    }

    #[test]
    fn from_viewport() {
        let viewport = Viewport::new(20, 30, 400, 300);

        let rect = ScissorRect::from(viewport);

        assert_eq!(rect, ScissorRect::new(20, 30, 400, 300),);
    }

    #[test]
    fn contains_point() {
        let rect = ScissorRect::new(10, 10, 100, 100);

        assert!(rect.contains(10, 10));
        assert!(rect.contains(109, 109));
        assert!(!rect.contains(110, 110));
    }

    #[test]
    fn overlapping_rectangles() {
        let first = ScissorRect::new(0, 0, 100, 100);

        let second = ScissorRect::new(50, 50, 100, 100);

        assert_eq!(
            first.intersection(second),
            Some(ScissorRect::new(50, 50, 50, 50)),
        );
    }

    #[test]
    fn disjoint_rectangles() {
        let first = ScissorRect::new(0, 0, 100, 100);

        let second = ScissorRect::new(200, 200, 100, 100);

        assert_eq!(first.intersection(second), None,);
    }

    #[test]
    fn touching_rectangles() {
        let first = ScissorRect::new(0, 0, 100, 100);

        let second = ScissorRect::new(100, 0, 100, 100);

        assert_eq!(first.intersection(second), None,);
    }
}
