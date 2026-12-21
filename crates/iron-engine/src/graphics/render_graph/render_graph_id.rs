use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_RENDER_GRAPH_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderGraphId(u64);

impl RenderGraphId {
    pub(crate) fn new() -> Self {
        let id = NEXT_RENDER_GRAPH_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .expect("Render graph identifier overflow");

        Self(id)
    }

    pub const fn value(self) -> u64 {
        self.0
    }
}
