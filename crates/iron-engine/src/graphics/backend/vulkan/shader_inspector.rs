use super::VulkanBackend;
use crate::{ShaderGroup, ShaderInventory};
impl VulkanBackend {
    pub fn inspect_shaders(&self) -> ShaderInventory<'_> {
        let mut groups = Vec::new();
        for (name, p) in self
            .program
            .iter()
            .map(|p| ("Active", p))
            .chain(self.saved.values().map(|p| ("Retained", p)))
            .chain(self.retired.iter().map(|p| ("Deferred", p)))
        {
            groups.push(ShaderGroup {
                name,
                generation: Some(p.generation),
                variant: p.pipeline_entry.variant(),
                shaders: &p.pipeline_entry.pipelines.shaders,
            });
            if let Some(debug) = &p.debug {
                groups.push(ShaderGroup {
                    name: "Debug",
                    variant: "lines".into(),
                    generation: Some(p.generation),
                    shaders: &debug.pipeline.shaders,
                });
            }
        }
        for entry in &self.cache.entries {
            let shaders = entry.pipelines.shaders.as_slice();
            if !groups.iter().any(|g| std::ptr::eq(g.shaders, shaders)) {
                groups.push(ShaderGroup {
                    name: "Cached",
                    variant: entry.variant(),
                    generation: None,
                    shaders,
                });
            }
        }
        ShaderInventory {
            groups,
            cache_hits: self.cache.hits,
            last_compile_error: self.cache.last_compile_error.as_deref(),
            reload: &self.cache.reload,
        }
    }
}
