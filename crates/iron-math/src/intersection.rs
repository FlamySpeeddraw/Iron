#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Intersection {
    Outside,
    Intersecting,
    Inside,
}

impl Intersection {
    pub const fn is_outside(self) -> bool {
        matches!(self, Self::Outside)
    }

    pub const fn is_inside(self) -> bool {
        matches!(self, Self::Inside)
    }

    pub const fn is_intersecting(self) -> bool {
        matches!(self, Self::Intersecting)
    }

    pub const fn is_visible(self) -> bool {
        !self.is_outside()
    }
}
