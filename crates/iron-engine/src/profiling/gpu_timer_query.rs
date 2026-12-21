use glow::NativeQuery;

pub(crate) struct GpuTimerQuery {
    pub(crate) frame_index: u64,
    pub(crate) name: std::sync::Arc<str>,
    pub(crate) start: NativeQuery,
    pub(crate) end: NativeQuery,
}
