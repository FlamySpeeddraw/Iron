use super::RenderGraphId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderResourceId {
    owner: RenderGraphId,
    index: u64,
}

impl RenderResourceId {
    pub(crate) const fn new(owner: RenderGraphId, index: u64) -> Self {
        Self { owner, index }
    }

    pub const fn owner(self) -> RenderGraphId {
        self.owner
    }

    pub const fn index(self) -> u64 {
        self.index
    }

    pub fn belongs_to(self, graph: RenderGraphId) -> bool {
        self.owner == graph
    }
}
