#![cfg(feature = "vulkan")]
use engine::backend::{
    BackendResult, Draw, FrameProgram, GraphicsApi, GraphicsBackend, GraphicsResourceBackend,
    RendererBackend, VulkanBackend, WindowSystem,
};

#[test]
#[ignore = "Requires a window system and a Vulkan 1.3 device"]
fn present_and_read_back() -> BackendResult<()> {
    let mut gpu = VulkanBackend::new(320, 240, "Iron | Platform", false)?;
    let system = gpu.window_system();
    assert!(
        GraphicsApi::Vulkan
            .platform_support()
            .window_systems
            .contains(&system)
    );
    if cfg!(windows) {
        assert_eq!(system, WindowSystem::Win32);
    }
    if let Ok(expected) = std::env::var("IRON_TEST_WINDOW_SYSTEM") {
        assert_eq!(format!("{system:?}"), expected);
    }
    println!("{system:?} / {}", gpu.device_name());
    let caps = gpu.capabilities()?;
    assert_eq!(caps.extent, gpu.extent());
    assert_eq!(caps.max_tessellation_level, gpu.max_tessellation_level());
    assert_eq!(caps.debug_markers, gpu.supports_debug_markers());
    assert!(caps.pixel_readback);
    assert!(
        gpu.diagnostics(None)
            .to_string()
            .contains("VK_KHR_swapchain")
    );
    let program = FrameProgram {
        compute: "@compute @workgroup_size(1) fn main() {}",
        vertex: include_str!("../src/graphics/backend/vulkan/fullscreen.wgsl"),
        fragment: "@fragment fn main()->@location(0) vec4<f32>{return vec4<f32>(1.,0.,0.,1.);}",
        image_size: [1, 1],
        buffer_bytes: 16,
        workgroups: [1; 3],
    };
    gpu.prepare(&program)?;
    gpu.set_draw(Draw::Direct {
        vertices: 3,
        instances: 1,
    })?;
    for vsync in [false, true] {
        gpu.set_vsync(vsync);
        assert_red(&mut gpu)?;
    }
    use engine::backend::RecoveryState;
    let draw = Draw::Direct {
        vertices: 3,
        instances: 1,
    };
    let composite = "@group(0) @binding(2) var hdr:texture_2d<f32>; @fragment fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{return textureLoad(hdr,vec2<i32>(pos.xy),0);}";
    gpu.prepare_hdr(&program, program.hdr_graph()?, composite)?;
    gpu.set_draw(draw)?;
    let saved = gpu.retain_program()?;
    gpu.prepare_hdr(&program, program.hdr_graph()?, composite)?;
    gpu.set_draw(draw)?;
    let memory = gpu.device().resource_statistics();
    gpu.set_resource_budget(Some(engine::ResourceBudget::new(
        memory.estimated_gpu_bytes,
    )));
    assert!(gpu.create_storage_buffer(64).is_err());
    assert!(gpu.prepare(&program).is_err());
    assert!(gpu.resize(1024, 768).is_err());
    assert_eq!(memory, gpu.device().resource_statistics());
    gpu.set_resource_budget(None);
    assert_red(&mut gpu)?;
    gpu.resize(480, 320)?;
    assert_eq!(gpu.recovery_state(), RecoveryState::RebuildPending);
    assert_red(&mut gpu)?;
    assert_eq!(gpu.capabilities()?.extent, gpu.extent());
    gpu.select_program(saved)?;
    assert_red(&mut gpu)?;
    let stale = gpu.create_storage_buffer(64)?;
    gpu.recreate()?;
    assert!(gpu.frame_plan().is_none());
    assert!(gpu.select_program(saved).is_err());
    let current = gpu.create_storage_buffer(64)?;
    assert_ne!(current, stale);
    assert!(gpu.destroy_storage_buffer(stale).is_err());
    gpu.destroy_storage_buffer(current)?;
    gpu.prepare(&program)?;
    gpu.set_draw(draw)?;
    assert_red(&mut gpu)?;
    assert_eq!(gpu.recovery_state(), RecoveryState::Ready);
    let report = gpu.diagnostics(None);
    assert!(!report.has_errors(), "{report}");
    assert_eq!(report.submissions.pending_submissions(), 0);
    gpu.release()
}

fn assert_red(gpu: &mut VulkanBackend) -> BackendResult<()> {
    let mut pixel = None;
    for _ in 0..8 {
        assert!(gpu.poll_events());
        pixel = gpu.submit_sample()?;
        if pixel.is_some() {
            break;
        }
    }
    assert_eq!(pixel, Some([255, 0, 0, 255]));
    Ok(())
}
