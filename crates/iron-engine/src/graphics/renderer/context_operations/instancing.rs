use crate::{EngineResult, InstanceBufferId, InstanceData, MeshId, ShaderId};

use super::super::RenderContext;

impl RenderContext<'_> {
    pub fn mesh_supports_instancing(&self, mesh: MeshId) -> EngineResult<bool> {
        self.renderer.mesh_supports_instancing(mesh)
    }

    pub fn create_instance_buffer(&mut self, capacity: usize) -> EngineResult<InstanceBufferId> {
        self.ensure_current();

        self.renderer.create_instance_buffer(capacity)
    }

    pub fn update_instance_buffer(
        &mut self,
        id: InstanceBufferId,
        instances: &[InstanceData],
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.update_instance_buffer(id, instances)
    }

    pub fn instance_buffer_capacity(&self, id: InstanceBufferId) -> EngineResult<usize> {
        self.renderer.instance_buffer_capacity(id)
    }

    pub fn instance_buffer_count(&self, id: InstanceBufferId) -> EngineResult<usize> {
        self.renderer.instance_buffer_count(id)
    }

    pub fn delete_instance_buffer(&mut self, id: InstanceBufferId) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.delete_instance_buffer(id)
    }

    pub fn draw_mesh_instanced(
        &mut self,
        mesh: MeshId,
        shader: ShaderId,
        instances: InstanceBufferId,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.draw_mesh_instanced(mesh, shader, instances)
    }

    pub fn draw_mesh_instances(
        &mut self,
        mesh: MeshId,
        shader: ShaderId,
        count: u32,
    ) -> EngineResult<()> {
        self.ensure_current();

        self.renderer.draw_mesh_instances(mesh, shader, count)
    }
}
