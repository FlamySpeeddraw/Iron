use engine::{
    EngineError, EngineResult,
    backend::{GraphicsBackend, RendererBackend, VulkanBackend},
};

pub(super) fn check(gpu: &mut VulkanBackend) -> EngineResult<()> {
    let required = std::env::var_os("IRON_TEST_GPU_CAPTURE").is_some();
    let Some(before) = gpu.gpu_capture_status() else {
        assert!(gpu.request_gpu_capture().is_err());
        if required {
            return Err(EngineError(
                "GPU capture requested but no tool attached".into(),
            ));
        }
        return Ok(());
    };
    if !required {
        return Ok(());
    }
    gpu.request_gpu_capture()?;
    for _ in 0..4 {
        gpu.submit_sample()?;
        if gpu
            .gpu_capture_status()
            .is_some_and(|status| status.completed > before.completed)
        {
            return Ok(());
        }
    }
    Err(EngineError(format!(
        "No completed capture reported by {}",
        before.tool
    )))
}
