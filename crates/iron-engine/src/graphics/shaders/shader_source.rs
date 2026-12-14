use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::error::{EngineError, EngineResult};

const CHECK_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShaderSources {
    pub(crate) vertex: String,
    pub(crate) fragment: String,
}

pub(crate) struct ShaderFiles {
    vertex_path: PathBuf,
    fragment_path: PathBuf,
    last_attempted_sources: ShaderSources,
    hot_reload_enabled: bool,
    last_check: Instant,
}

impl ShaderFiles {
    pub(crate) fn new(vertex_path: &Path, fragment_path: &Path, sources: ShaderSources) -> Self {
        Self {
            vertex_path: vertex_path.to_path_buf(),
            fragment_path: fragment_path.to_path_buf(),
            last_attempted_sources: sources,
            hot_reload_enabled: false,
            last_check: Instant::now(),
        }
    }

    pub(crate) fn read(vertex_path: &Path, fragment_path: &Path) -> EngineResult<ShaderSources> {
        Ok(ShaderSources {
            vertex: Self::read_file(vertex_path)?,
            fragment: Self::read_file(fragment_path)?,
        })
    }

    fn read_file(path: &Path) -> EngineResult<String> {
        fs::read_to_string(path).map_err(|source| EngineError::ShaderFileRead {
            path: path.to_path_buf(),
            source,
        })
    }

    pub(crate) fn read_sources(&self) -> EngineResult<ShaderSources> {
        Self::read(&self.vertex_path, &self.fragment_path)
    }

    pub(crate) fn set_hot_reload(&mut self, enabled: bool) {
        self.hot_reload_enabled = enabled;
        self.last_check = Instant::now();
    }

    pub(crate) fn should_check(&mut self) -> bool {
        if !self.hot_reload_enabled {
            return false;
        }

        if self.last_check.elapsed() < CHECK_INTERVAL {
            return false;
        }

        self.last_check = Instant::now();

        true
    }

    pub(crate) fn has_changed(&self, sources: &ShaderSources) -> bool {
        self.last_attempted_sources != *sources
    }

    pub(crate) fn record_attempt(&mut self, sources: ShaderSources) {
        self.last_attempted_sources = sources;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources() -> ShaderSources {
        ShaderSources {
            vertex: "vertex".into(),
            fragment: "fragment".into(),
        }
    }

    fn files() -> ShaderFiles {
        ShaderFiles::new(
            Path::new("vertex.glsl"),
            Path::new("fragment.glsl"),
            sources(),
        )
    }

    #[test]
    fn unchanged_sources() {
        assert!(!files().has_changed(&sources()));
    }

    #[test]
    fn changed_vertex_source() {
        let mut modified = sources();
        modified.vertex = "modified".into();

        assert!(files().has_changed(&modified));
    }

    #[test]
    fn changed_fragment_source() {
        let mut modified = sources();
        modified.fragment = "modified".into();

        assert!(files().has_changed(&modified));
    }

    #[test]
    fn recorded_attempt_is_not_repeated() {
        let mut files = files();

        let mut modified = sources();
        modified.fragment = "invalid GLSL".into();

        files.record_attempt(modified.clone());

        assert!(!files.has_changed(&modified));
    }

    #[test]
    fn hot_reload_disabled_by_default() {
        assert!(!files().should_check());
    }

    #[test]
    fn check_interval_is_respected() {
        let mut files = files();

        files.set_hot_reload(true);

        assert!(!files.should_check());

        files.last_check = Instant::now() - CHECK_INTERVAL;

        assert!(files.should_check());
        assert!(!files.should_check());
    }
}
