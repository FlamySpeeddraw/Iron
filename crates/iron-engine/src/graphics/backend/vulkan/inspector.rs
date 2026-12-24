use super::{Program, VulkanBackend, texture::Texture, upload::Target};
use crate::{
    DeviceResource, ResourceInventory, ResourceStatistics, ResourceStatus, backend::SampledFormat,
};

fn entry(name: String, estimated_bytes: Option<u64>) -> DeviceResource {
    DeviceResource {
        name,
        estimated_bytes,
        status: ResourceStatus::Active,
        initialized: None,
        program_generation: None,
        sampled_texture: None,
    }
}

fn texture(name: String, t: &Texture) -> DeviceResource {
    let label = t
        .label
        .as_deref()
        .map_or_else(String::new, |s| format!(" {s:?}"));
    let name = format!(
        "{name}{label} {:?} {:?} levels={}",
        t.size,
        t.sampled.unwrap_or(SampledFormat::Rgba8),
        t.levels
    );
    DeviceResource {
        initialized: Some(t.initialized),
        ..entry(name, Some(t.bytes()))
    }
}

impl Program {
    fn inspect(&self, status: ResourceStatus, entries: &mut Vec<DeviceResource>) {
        let start = entries.len();
        entries.push(entry(
            "Storage".into(),
            Some(self.resources.storage.size as u64),
        ));
        entries.push(texture("Image".into(), &self.resources.texture));
        entries.push(DeviceResource {
            sampled_texture: self.resources.sampled,
            ..entry("Descriptors".into(), None)
        });
        entries.push(entry("Pipeline".into(), None));
        let targets = &self.targets;
        for (i, image) in targets.colors.iter().enumerate() {
            if self.plan.target_slot(i) != Some(i) {
                continue;
            }
            let format = self.plan.targets()[i].format;
            let (w, h) = (image.size.width, image.size.height);
            entries.push(entry(
                format!("T{i} {format:?} {w}x{h}"),
                (u64::from(w) * u64::from(h)).checked_mul(format.bytes_per_pixel() as u64),
            ));
        }
        if let Some((i, image)) = &targets.history {
            let format = self.plan.targets()[*i].format;
            let (w, h) = (image.size.width, image.size.height);
            entries.push(DeviceResource {
                initialized: Some(targets.history_ready),
                ..entry(
                    format!("History T{i} {format:?} {w}x{h}"),
                    (u64::from(w) * u64::from(h)).checked_mul(format.bytes_per_pixel() as u64),
                )
            });
        }
        if let Some(depth) = &targets.depth {
            let (w, h) = (depth.size.width, depth.size.height);
            entries.push(entry(
                format!("Depth32F {w}x{h}"),
                (u64::from(w) * u64::from(h)).checked_mul(4),
            ));
        }
        if let Some(debug) = &self.debug {
            entries.push(entry("Debug vertices".into(), Some(debug.bytes())));
            entries.push(entry("Debug pipeline".into(), None));
        }
        for item in &mut entries[start..] {
            item.status = status;
            item.program_generation = Some(self.generation);
        }
    }
}

impl VulkanBackend {
    pub(super) fn inventory(&self, statistics: ResourceStatistics) -> ResourceInventory {
        let mut entries =
            Vec::with_capacity(statistics.live_resources + statistics.deferred_resources);
        for (id, t) in &self.textures {
            entries.push(texture(format!("Texture {id:?}"), t));
        }
        for (id, b) in &self.buffers {
            entries.push(entry(format!("Storage {id:?}"), Some(b.size as u64)));
        }
        if let Some(upload) = &self.upload {
            let start = entries.len();
            match &upload.target {
                Target::Texture(id, t, staging) => {
                    entries.push(texture(format!("Texture {id:?}"), t));
                    entries.push(entry(
                        format!("Staging for {id:?}"),
                        Some(staging.size as u64),
                    ));
                }
                Target::Storage(id, b) => {
                    entries.push(entry(format!("Storage {id:?}"), Some(b.size as u64)))
                }
            }
            for item in &mut entries[start..] {
                item.status = ResourceStatus::Uploading;
            }
        }
        if let Some(p) = &self.program {
            p.inspect(ResourceStatus::Active, &mut entries);
        }
        for p in self.saved.values() {
            p.inspect(ResourceStatus::Retained, &mut entries);
        }
        if let Some(p) = &self.retired {
            p.inspect(ResourceStatus::Deferred, &mut entries);
        }
        entries
            .sort_by(|a, b| (a.program_generation, &a.name).cmp(&(b.program_generation, &b.name)));
        ResourceInventory {
            statistics,
            entries,
        }
    }
}
