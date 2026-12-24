use super::{BackendResult, Device, Pipelines};
use ash::vk;
use std::{collections::VecDeque, rc::Rc};

pub(super) struct Entry {
    shaders: [String; 3],
    extra: Vec<String>,
    composite: Vec<(String, Option<String>, bool)>,
    format: super::graph_targets::GraphFormats,
    pub pipelines: Pipelines,
}
#[derive(Default)]
pub(super) struct PipelineCache {
    pub entries: VecDeque<Rc<Entry>>,
    pub last_compile_error: Option<String>,
    pub reload: crate::ShaderReload,
    pub hits: u64,
}
impl Entry {
    pub fn variant(&self) -> String {
        format!(
            "targets={:?} alpha={} tessellation={} geometry={:?} initial_compute={}",
            self.format.graphics,
            self.format.alpha,
            self.format.tessellated,
            self.format.geometry,
            self.format.initial_compute
        )
    }
}
impl PipelineCache {
    pub fn resolve(
        &mut self,
        device: Rc<Device>,
        layout: vk::DescriptorSetLayout,
        format: super::graph_targets::GraphFormats,
        shaders: [&str; 3],
        composite: &[(&str, Option<&str>, bool)],
        additional: &[&str],
    ) -> BackendResult<Rc<Entry>> {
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
                    .eq(additional.iter().copied())
        }) {
            self.hits += 1;
            self.entries.remove(index).unwrap()
        } else {
            let pipelines = Pipelines::new(device, layout, &format, shaders, composite, additional)
                .inspect_err(|error| self.last_compile_error = Some(error.to_string()))?;
            if self.entries.len() >= 32 {
                self.entries.pop_front();
            }
            Rc::new(Entry {
                shaders: shaders.map(str::to_owned),
                extra: additional.iter().map(|s| s.to_string()).collect(),
                composite: composite
                    .iter()
                    .map(|&(s, v, b)| (s.to_owned(), v.map(str::to_owned), b))
                    .collect(),
                format,
                pipelines,
            })
        };
        let result = entry.clone();
        self.entries.push_back(entry);
        Ok(result)
    }
}

impl PipelineCache {
    pub fn replace(
        &mut self,
        device: Rc<Device>,
        layout: vk::DescriptorSetLayout,
        current: &Entry,
        slot: crate::backend::ShaderSlot,
        source: &str,
    ) -> BackendResult<Rc<Entry>> {
        use crate::backend::ShaderSlot::*;
        let mut shaders = current.shaders.each_ref().map(String::as_str);
        let mut extra = current.extra.iter().map(String::as_str).collect::<Vec<_>>();
        let mut post = current
            .composite
            .iter()
            .map(|(f, v, d)| (f.as_str(), v.as_deref(), *d))
            .collect::<Vec<_>>();
        let target = match slot {
            Compute if current.format.initial_compute > 0 => Some(&mut shaders[0]),
            Compute => None,
            Vertex => Some(&mut shaders[1]),
            Fragment => Some(&mut shaders[2]),
            AdditionalCompute(i) => extra.get_mut(i),
            PostVertex(i) => post.get_mut(i).and_then(|p| p.1.as_mut()),
            PostFragment(i) => post.get_mut(i).map(|p| &mut p.0),
        }
        .ok_or_else(|| super::BackendError(format!("Missing shader slot {slot:?}")))?;
        *target = source;
        self.resolve(
            device,
            layout,
            current.format.clone(),
            shaders,
            &post,
            &extra,
        )
    }
}
