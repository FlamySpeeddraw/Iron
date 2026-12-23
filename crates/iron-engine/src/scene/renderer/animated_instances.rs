use super::{
    Draw, DrawMode, EngineError, EngineResult, FRAME_WORDS, FrameResources, Mesh, RendererBackend,
    Scene, SceneRenderer,
};

pub struct AnimatedInstances {
    resources: FrameResources,
    header: [[u8; 4]; FRAME_WORDS],
}

impl AnimatedInstances {
    pub fn new(
        backend: &mut dyn RendererBackend,
        mesh: &Mesh,
        scene: &Scene,
        animation: &str,
    ) -> EngineResult<Self> {
        if mesh.occluder {
            return Err(EngineError(
                "Animated instances cannot be static occluders".into(),
            ));
        }
        if scene.shadows {
            return Err(EngineError(
                "GPU instance animation requires shadows disabled".into(),
            ));
        }
        let mut renderer = SceneRenderer::build(
            backend,
            &[mesh],
            scene.instances.len(),
            DrawMode::GpuDriven,
            None,
            Some(animation),
            super::Path::Forward,
        )?;
        renderer.update(backend, scene)?;
        Ok(Self {
            resources: renderer.resources,
            header: renderer.words[..FRAME_WORDS].try_into().unwrap(),
        })
    }

    pub fn update(
        &mut self,
        backend: &mut dyn RendererBackend,
        camera: &crate::Camera,
        animation: [f32; 4],
    ) -> EngineResult<()> {
        if backend.resources() != Some(self.resources) {
            return Err(EngineError(
                "Animated instance resources are stale or foreign".into(),
            ));
        }
        let [w, h] = backend.extent();
        let mut camera = camera.clone();
        camera.resize(w.max(1), h.max(1));
        let crate::Vector3 { x, y, z } = camera.position();
        self.header[8..12]
            .copy_from_slice(&[x, y, z, w.max(1) as f32 / h.max(1) as f32].map(f32::to_ne_bytes));
        self.header[20..36].copy_from_slice(
            &camera
                .view_projection_matrix()
                .to_array()
                .map(f32::to_ne_bytes),
        );
        self.header[36..].copy_from_slice(&animation.map(f32::to_ne_bytes));
        if self.header[8..]
            .iter()
            .any(|v| !f32::from_ne_bytes(*v).is_finite())
        {
            return Err(EngineError(
                "Non-finite animated instance parameters".into(),
            ));
        }
        backend.write_storage(self.header.as_flattened())?;
        backend.set_draw(Draw::Indirect { offset: 0 })
    }
}
