mod snapshot;
mod source;
#[cfg(test)]
mod tests;
use crate::{
    EngineError, EngineResult, JobHandle, JobSystem, SampledTexture, TextureId,
    backend::{ReloadBackend, ShaderSlot},
};
use snapshot::Snapshot;
pub use source::ReloadSource;
use std::{
    path::Path,
    time::{Duration, Instant},
};

fn error(e: impl std::fmt::Display) -> EngineError {
    EngineError(format!("Asset reload: {e}"))
}

struct Revision<T> {
    value: T,
    snapshot: Snapshot,
}

impl<T: ReloadSource> Revision<T> {
    fn load(before: Snapshot) -> EngineResult<Self> {
        let path = before.root();
        let value = T::read_source(path)?;
        let after = Snapshot::read(path, value.dependencies())?;
        if after == before {
            return Ok(Self {
                value,
                snapshot: after,
            });
        }
        if after.same_paths(&before) {
            return Err(error("Source changed during loading"));
        }
        drop(value);
        let value = T::read_source(path)?;
        if Snapshot::read(path, value.dependencies())? != after {
            return Err(error("Dependencies changed during loading"));
        }
        Ok(Self {
            value,
            snapshot: after,
        })
    }
}

pub struct HotAsset<T> {
    current: Revision<T>,
    pending: Option<JobHandle<EngineResult<Option<Revision<T>>>>>,
    last_check: Option<Instant>,
    interval: Duration,
}

impl<T: ReloadSource> HotAsset<T> {
    pub fn load(path: impl AsRef<Path>) -> EngineResult<Self> {
        let path = std::path::absolute(path).map_err(error)?;
        Ok(Self {
            current: Revision::load(Snapshot::read(&path, std::iter::empty())?)?,
            pending: None,
            last_check: None,
            interval: Duration::from_millis(250),
        })
    }
    pub fn value(&self) -> &T {
        &self.current.value
    }
    pub fn path(&self) -> &Path {
        self.current.snapshot.root()
    }
    pub fn set_interval(&mut self, interval: Duration) {
        self.interval = interval
    }
    pub fn is_checking(&self) -> bool {
        self.pending.is_some()
    }
    pub fn poll_program<B: ReloadBackend, S>(
        &mut self,
        jobs: &JobSystem,
        backend: &mut B,
        state: &mut S,
        build: impl FnOnce(&mut dyn crate::backend::RendererBackend, &T) -> EngineResult<S>,
    ) -> EngineResult<bool> {
        self.poll(jobs, |candidate| {
            *state = backend.replace_program(|gpu| build(gpu, candidate))?;
            Ok(())
        })
    }

    pub fn poll(
        &mut self,
        jobs: &JobSystem,
        apply: impl FnOnce(&T) -> EngineResult<()>,
    ) -> EngineResult<bool> {
        if let Some(job) = &self.pending {
            let result = job.try_take();
            if matches!(result, Ok(None)) {
                return Ok(false);
            }
            self.pending = None;
            let Some(revision) = result.map_err(error)?.unwrap()? else {
                return Ok(false);
            };
            apply(&revision.value)?;
            self.current = revision;
            return Ok(true);
        }
        if self
            .last_check
            .is_some_and(|last| last.elapsed() < self.interval)
        {
            return Ok(false);
        }
        let previous = self.current.snapshot.clone();
        let job = jobs
            .submit(move || previous.changed()?.map(Revision::load).transpose())
            .map_err(error)?;
        self.pending = Some(job);
        self.last_check = Some(Instant::now());
        Ok(false)
    }
}

impl HotAsset<String> {
    pub fn poll_shader(
        &mut self,
        jobs: &JobSystem,
        backend: &mut dyn ReloadBackend,
        slot: ShaderSlot,
    ) -> EngineResult<bool> {
        self.poll(jobs, |source| backend.replace_shader(slot, source))
    }
}
impl HotAsset<SampledTexture> {
    pub fn poll_texture(
        &mut self,
        jobs: &JobSystem,
        backend: &mut dyn ReloadBackend,
        id: TextureId,
    ) -> EngineResult<bool> {
        self.poll(jobs, |source| backend.replace_sampled_texture(id, source))
    }
}
