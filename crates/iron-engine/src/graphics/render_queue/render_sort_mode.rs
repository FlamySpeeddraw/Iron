#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RenderSortMode {
    SubmissionOrder,
    FrontToBack,
    BackToFront,
    #[default]
    StateOptimized,
}
