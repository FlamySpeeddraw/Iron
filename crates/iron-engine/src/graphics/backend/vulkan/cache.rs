use super::{BackendResult, Device, FrameProgram, Pipelines};
use ash::vk;
use std::{collections::VecDeque, rc::Rc};

struct Entry {
    shaders: [String; 3],
    extra: Vec<String>,
    composite: Vec<(String, Option<String>, bool)>,
    format: super::graph_targets::GraphFormats,
    pipelines: Rc<Pipelines>,
}
#[derive(Default)]
pub(super) struct PipelineCache {
    entries: VecDeque<Entry>,
    pub hits: u64,
}
impl PipelineCache {
    pub fn resolve(
        &mut self,
        device: Rc<Device>,
        layout: vk::DescriptorSetLayout,
        format: super::graph_targets::GraphFormats,
        desc: &FrameProgram<'_>,
        composite: &[(&str, Option<&str>, bool)],
        additional: &[crate::backend::ComputeStage<'_>],
    ) -> BackendResult<Rc<Pipelines>> {
        let shaders = [desc.compute, desc.vertex, desc.fragment];
        let entry = if let Some(index) = self.entries.iter().position(|e| {
            e.format == format
                && e.composite
                    .iter()
                    .map(|(s, v, b)| (s.as_str(), v.as_deref(), *b))
                    .eq(composite.iter().copied())
                && e.shaders == shaders
                && e.extra
                    .iter()
                    .map(String::as_str)
                    .eq(additional.iter().map(|s| s.shader))
        }) {
            self.hits += 1;
            self.entries.remove(index).unwrap()
        } else {
            let pipelines = Rc::new(Pipelines::new(
                device, layout, &format, desc, composite, additional,
            )?);
            if self.entries.len() >= 32 {
                self.entries.pop_front();
            }
            Entry {
                shaders: shaders.map(str::to_owned),
                extra: additional.iter().map(|s| s.shader.to_owned()).collect(),
                composite: composite
                    .iter()
                    .map(|&(s, v, b)| (s.to_owned(), v.map(str::to_owned), b))
                    .collect(),
                format,
                pipelines,
            }
        };
        let result = entry.pipelines.clone();
        self.entries.push_back(entry);
        Ok(result)
    }
}
