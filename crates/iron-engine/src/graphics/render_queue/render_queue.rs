use super::{RenderCommand, RenderPhase, RenderSortKey, RenderSortMode};

#[derive(Debug, Default)]
pub struct RenderQueue {
    commands: Vec<RenderCommand>,
    sort_mode: RenderSortMode,
    sorted: bool,
}

impl RenderQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            commands: Vec::with_capacity(capacity),
            sort_mode: RenderSortMode::default(),
            sorted: false,
        }
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.commands.capacity()
    }

    pub fn reserve(&mut self, additional: usize) {
        self.commands.reserve(additional);
    }

    pub fn clear(&mut self) {
        self.commands.clear();
        self.sorted = false;
    }

    pub fn sort_mode(&self) -> RenderSortMode {
        self.sort_mode
    }

    pub fn set_sort_mode(&mut self, mode: RenderSortMode) {
        if self.sort_mode != mode {
            self.sort_mode = mode;
            self.sorted = false;
        }
    }

    pub fn is_sorted(&self) -> bool {
        self.sorted
    }

    pub fn commands(&self) -> &[RenderCommand] {
        &self.commands
    }

    pub fn iter(&self) -> impl Iterator<Item = &RenderCommand> {
        self.commands.iter()
    }

    pub fn phase_commands(&self, phase: RenderPhase) -> impl Iterator<Item = &RenderCommand> {
        self.commands
            .iter()
            .filter(move |command| command.phase == phase)
    }

    pub fn phase_count(&self, phase: RenderPhase) -> usize {
        self.phase_commands(phase).count()
    }

    pub fn opaque_count(&self) -> usize {
        self.phase_count(RenderPhase::Opaque)
    }

    pub fn alpha_masked_count(&self) -> usize {
        self.phase_count(RenderPhase::AlphaMasked)
    }

    pub fn transparent_count(&self) -> usize {
        self.phase_count(RenderPhase::Transparent)
    }

    pub fn push(&mut self, command: RenderCommand) -> bool {
        if !command.is_valid() {
            return false;
        }

        self.commands.push(command);
        self.sorted = false;

        true
    }

    pub fn extend(&mut self, commands: impl IntoIterator<Item = RenderCommand>) -> usize {
        let previous_count = self.len();

        for command in commands {
            self.push(command);
        }

        self.len() - previous_count
    }

    pub fn sort(&mut self) {
        if self.sorted {
            return;
        }

        let mode = self.sort_mode;

        self.commands.sort_by_cached_key(|command| CachedSortKey {
            key: RenderSortKey::from_command(command),
            mode,
        });

        self.sorted = true;
    }
}

struct CachedSortKey {
    key: RenderSortKey,
    mode: RenderSortMode,
}

impl PartialEq for CachedSortKey {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for CachedSortKey {}

impl PartialOrd for CachedSortKey {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CachedSortKey {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key.compare(&other.key, self.mode)
    }
}
