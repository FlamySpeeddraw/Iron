use crate::ResourceLeakReport;

use super::super::Renderer;

impl Renderer {
    pub(crate) fn resource_leak_report(&self) -> ResourceLeakReport {
        let mut report = ResourceLeakReport::new();

        report.extend(self.shaders.metadata_entries());
        report.extend(self.vertex_buffers.metadata_entries());
        report.extend(self.vertex_arrays.metadata_entries());
        report.extend(self.meshes.metadata_entries());
        report.extend(self.uniform_buffers.metadata_entries());
        report.extend(self.shader_storage_buffers.metadata_entries());
        report.extend(self.materials.metadata_entries());
        report.extend(self.textures.metadata_entries());
        report.extend(self.samplers.metadata_entries());
        report.extend(self.models.metadata_entries());
        report.extend(self.cubemaps.metadata_entries());
        report.extend(self.framebuffers.metadata_entries());
        report.extend(self.renderbuffers.metadata_entries());
        report.extend(self.instance_buffers.metadata_entries());
        report.extend(self.compute_shaders.metadata_entries());

        report.sort_by_lifetime();

        report
    }
}
