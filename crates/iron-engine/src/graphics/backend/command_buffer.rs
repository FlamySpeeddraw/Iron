use super::{BackendError, BackendResult, DebugLabel, FrameResources, RendererBackend};

enum Command<'a> {
    Begin(&'a DebugLabel),
    End,
    Marker(&'a DebugLabel),
    Upload(&'a [u8]),
    Render,
    Read(&'a mut [u8]),
}
pub struct CommandBuffer<'a> {
    resources: FrameResources,
    commands: Vec<Command<'a>>,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandReport {
    pub uploads: usize,
    pub rendered: usize,
    pub readbacks: usize,
    pub skipped: usize,
}

impl<'a> CommandBuffer<'a> {
    pub fn new(resources: FrameResources) -> Self {
        Self {
            resources,
            commands: Vec::new(),
        }
    }
    pub fn begin_debug_group(&mut self, label: &'a DebugLabel) -> &mut Self {
        self.commands.push(Command::Begin(label));
        self
    }
    pub fn end_debug_group(&mut self) -> &mut Self {
        self.commands.push(Command::End);
        self
    }
    pub fn insert_debug_marker(&mut self, label: &'a DebugLabel) -> &mut Self {
        self.commands.push(Command::Marker(label));
        self
    }
    pub fn upload(&mut self, bytes: &'a [u8]) -> &mut Self {
        self.commands.push(Command::Upload(bytes));
        self
    }
    pub fn render(&mut self) -> &mut Self {
        self.commands.push(Command::Render);
        self
    }
    pub fn read(&mut self, bytes: &'a mut [u8]) -> &mut Self {
        self.commands.push(Command::Read(bytes));
        self
    }
    pub fn clear(&mut self) {
        self.commands.clear()
    }
    pub fn submit(&mut self, backend: &mut dyn RendererBackend) -> BackendResult<CommandReport> {
        if backend.resources() != Some(self.resources) {
            return Err(BackendError("Stale or foreign frame resources".into()));
        }
        Self::validate(
            &self.commands,
            backend.statistics().buffer_bytes,
            backend.supports_debug_markers(),
        )?;
        let mut depth = 0;
        let result = self.execute(backend, &mut depth);
        while depth > 0 {
            backend.end_debug_group()?;
            depth -= 1;
        }
        result
    }
    fn validate(commands: &[Command<'_>], size: usize, markers: bool) -> BackendResult<()> {
        let mut depth = 0usize;
        for command in commands {
            let len = match command {
                Command::Upload(bytes) => bytes.len(),
                Command::Read(bytes) => bytes.len(),
                Command::Render => continue,
                _ if !markers => return Err(super::markers::unavailable()),
                Command::Begin(_) => {
                    depth += 1;
                    continue;
                }
                Command::End => {
                    depth = depth
                        .checked_sub(1)
                        .ok_or_else(|| BackendError("Unmatched debug group end".into()))?;
                    continue;
                }
                Command::Marker(_) => continue,
            };
            if len == 0 || len > size {
                return Err(BackendError(
                    "Command transfer outside storage range".into(),
                ));
            }
        }
        if depth != 0 {
            return Err(BackendError("Unclosed debug group".into()));
        }
        Ok(())
    }
    fn execute(
        &mut self,
        backend: &mut dyn RendererBackend,
        depth: &mut usize,
    ) -> BackendResult<CommandReport> {
        let mut report = CommandReport::default();
        for command in &mut self.commands {
            match command {
                Command::Begin(label) => {
                    backend.begin_debug_group(label)?;
                    *depth += 1;
                }
                Command::End => {
                    backend.end_debug_group()?;
                    *depth -= 1;
                }
                Command::Marker(label) => backend.insert_debug_marker(label)?,
                Command::Upload(bytes) => {
                    backend.write_storage(bytes)?;
                    report.uploads += 1;
                }
                Command::Render => {
                    if backend.submit()? {
                        report.rendered += 1
                    } else {
                        report.skipped += 1;
                        break;
                    }
                }
                Command::Read(bytes) => {
                    backend.read_storage(bytes)?;
                    report.readbacks += 1;
                }
            }
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unsupported_or_unbalanced_markers_before_submission() {
        let label = DebugLabel::new("Preview", [1.; 4]).unwrap();
        let balanced = [
            Command::Begin(&label),
            Command::Marker(&label),
            Command::Render,
            Command::End,
        ];
        assert!(CommandBuffer::validate(&balanced, 16, true).is_ok());
        assert!(CommandBuffer::validate(&balanced, 16, false).is_err());
        assert!(CommandBuffer::validate(&balanced[1..], 16, true).is_err());
        assert!(CommandBuffer::validate(&balanced[..3], 16, true).is_err());
        assert!(CommandBuffer::validate(&[Command::Render], 16, false).is_ok());
    }
}
