use crate::{EngineError, EngineResult};
use glow::HasContext;
use std::collections::VecDeque;

const MAX_STAGES: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShaderStage {
    Vertex,
    Fragment,
    Compute,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ShaderCacheStatistics {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub entries: usize,
}

struct CompiledStage {
    stage: ShaderStage,
    source: Box<str>,
    handle: glow::NativeShader,
}

#[derive(Default)]
pub(crate) struct ShaderCache {
    entries: VecDeque<CompiledStage>,
    statistics: ShaderCacheStatistics,
}

impl ShaderCache {
    pub(crate) fn statistics(&self) -> ShaderCacheStatistics {
        ShaderCacheStatistics {
            entries: self.entries.len(),
            ..self.statistics
        }
    }

    pub(crate) fn compile(
        &mut self,
        gl: &glow::Context,
        stage: ShaderStage,
        source: &str,
    ) -> EngineResult<glow::NativeShader> {
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.stage == stage && entry.source.as_ref() == source)
        {
            self.statistics.hits = self.statistics.hits.saturating_add(1);
            let entry = self.entries.remove(index).unwrap();
            let handle = entry.handle;
            self.entries.push_front(entry);
            return Ok(handle);
        }
        self.statistics.misses = self.statistics.misses.saturating_add(1);
        let (kind, label) = match stage {
            ShaderStage::Vertex => (glow::VERTEX_SHADER, "Vertex"),
            ShaderStage::Fragment => (glow::FRAGMENT_SHADER, "Fragment"),
            ShaderStage::Compute => (glow::COMPUTE_SHADER, "Compute"),
        };
        let handle = unsafe {
            let shader = gl.create_shader(kind).map_err(|error| match stage {
                ShaderStage::Compute => EngineError::ComputeShaderCreation(error),
                _ => EngineError::ShaderCreation(error),
            })?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                return Err(match stage {
                    ShaderStage::Compute => EngineError::ComputeShaderCompilation(log),
                    _ => EngineError::ShaderCompilation { stage: label, log },
                });
            }
            shader
        };
        if self.entries.len() == MAX_STAGES
            && let Some(old) = self.entries.pop_back()
        {
            unsafe {
                gl.delete_shader(old.handle);
            }
            self.statistics.evictions = self.statistics.evictions.saturating_add(1);
        }
        self.entries.push_front(CompiledStage {
            stage,
            source: source.into(),
            handle,
        });
        Ok(handle)
    }

    pub(crate) fn clear(&mut self, gl: &glow::Context) {
        for entry in self.entries.drain(..) {
            unsafe {
                gl.delete_shader(entry.handle);
            }
        }
        self.statistics = Default::default();
    }
}
