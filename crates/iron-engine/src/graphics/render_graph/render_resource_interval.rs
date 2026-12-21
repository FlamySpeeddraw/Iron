use super::RenderResourceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderResourceInterval {
    resource: RenderResourceId,
    first_use: usize,
    last_use: usize,
}

impl RenderResourceInterval {
    pub(crate) const fn new(resource: RenderResourceId, first_use: usize, last_use: usize) -> Self {
        Self {
            resource,
            first_use,
            last_use,
        }
    }

    pub const fn resource(self) -> RenderResourceId {
        self.resource
    }

    pub const fn first_use(self) -> usize {
        self.first_use
    }

    pub const fn last_use(self) -> usize {
        self.last_use
    }

    pub const fn duration(self) -> usize {
        self.last_use - self.first_use + 1
    }

    pub const fn contains(self, pass_index: usize) -> bool {
        pass_index >= self.first_use && pass_index <= self.last_use
    }

    pub const fn overlaps(self, other: Self) -> bool {
        self.first_use <= other.last_use && other.first_use <= self.last_use
    }

    pub(crate) fn include(&mut self, pass_index: usize) {
        self.first_use = self.first_use.min(pass_index);
        self.last_use = self.last_use.max(pass_index);
    }
}
