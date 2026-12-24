use super::RenderGraphView;
use crate::{RenderAccessMode, RenderResource, RenderResourceDescriptor, ResourceState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceWarning {
    Unused,
    UnconsumedWrite,
}

#[derive(Debug)]
pub struct ResourceInspection<'a> {
    pub resource: &'a RenderResource,
    pub estimated_bytes: Option<u64>,
    pub allocation: Option<usize>,
    pub target: Option<usize>,
    pub accesses: &'a [(usize, RenderAccessMode)],
    pub reads: usize,
    pub writes: usize,
    pub last_state: Option<ResourceState>,
    pub warning: Option<ResourceWarning>,
}

fn estimate(descriptor: RenderResourceDescriptor, [width, height]: [u32; 2]) -> Option<u64> {
    use RenderResourceDescriptor::*;
    let (size, format, depth) = match descriptor {
        UniformBuffer { size, .. } | ShaderStorageBuffer { size, .. } => return Some(size as u64),
        Texture { size, format, .. } => (size, format, false),
        RenderTarget {
            size,
            color_format,
            depth,
            ..
        } => (size, color_format, depth),
    };
    let (w, h) = size.resolve(width, height)?;
    (u64::from(w) * u64::from(h))
        .checked_mul(format.bytes_per_pixel() as u64 + if depth { 4 } else { 0 })
}

impl RenderGraphView<'_> {
    pub fn inspect_resources(
        &self,
        extent: [u32; 2],
    ) -> impl ExactSizeIterator<Item = ResourceInspection<'_>> {
        self.rows.values().map(move |row| {
            let resource = row.resource;
            let reads = row
                .accesses
                .iter()
                .filter(|(_, mode)| mode.is_read())
                .count();
            let writes = row
                .accesses
                .iter()
                .filter(|(_, mode)| mode.is_write())
                .count();
            let last_state = row.accesses.last().map(|&(i, mode)| {
                super::super::synchronization::state(
                    resource.kind(),
                    self.passes[i].kind(),
                    mode.is_write(),
                )
            });
            let warning = if row.accesses.is_empty() {
                Some(ResourceWarning::Unused)
            } else if resource.is_transient() && reads == 0 && writes > 0 {
                Some(ResourceWarning::UnconsumedWrite)
            } else {
                None
            };
            ResourceInspection {
                resource,
                estimated_bytes: estimate(resource.descriptor(), extent),
                allocation: self.compiled.allocation_slot(resource.id()),
                target: row.target,
                accesses: &row.accesses,
                reads,
                writes,
                last_state,
                warning,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RenderResourceSize, TextureFormat};
    #[test]
    fn logical_sizes_are_checked() {
        let target = RenderResourceDescriptor::render_target(
            RenderResourceSize::half_resolution(),
            TextureFormat::Rgba16F,
            true,
        );
        assert_eq!(estimate(target, [64, 32]), Some(32 * 16 * 12));
        let image = RenderResourceDescriptor::texture(
            RenderResourceSize::full_resolution(),
            TextureFormat::Rgba32F,
        );
        assert_eq!(estimate(image, [u32::MAX; 2]), None);
    }
}
