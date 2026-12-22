use super::{BackendError, BackendResult, FrameResources, RendererBackend};

enum Command<'a> {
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
        let size = backend.statistics().buffer_bytes;
        for command in &self.commands {
            let len = match command {
                Command::Upload(bytes) => bytes.len(),
                Command::Read(bytes) => bytes.len(),
                Command::Render => continue,
            };
            if len == 0 || len > size {
                return Err(BackendError(
                    "Command transfer outside storage range".into(),
                ));
            }
        }
        let mut report = CommandReport::default();
        for command in &mut self.commands {
            match command {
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
