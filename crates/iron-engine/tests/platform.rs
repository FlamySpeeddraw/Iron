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
    gpu.prepare(&FrameProgram {
        compute: "@compute @workgroup_size(1) fn main() {}",
        vertex: include_str!("../src/graphics/backend/vulkan/fullscreen.wgsl"),
        fragment: "@fragment fn main()->@location(0) vec4<f32>{return vec4<f32>(1.,0.,0.,1.);}",
        image_size: [1, 1],
        buffer_bytes: 16,
        workgroups: [1; 3],
    })?;
    gpu.set_draw(Draw::Direct {
        vertices: 3,
        instances: 1,
    })?;
    for vsync in [false, true] {
        gpu.set_vsync(vsync);
        let mut pixel = None;
        for _ in 0..8 {
            assert!(gpu.poll_events());
            pixel = gpu.submit_sample()?;
            if pixel.is_some() {
                break;
            }
        }
        assert_eq!(pixel, Some([255, 0, 0, 255]));
    }
    let report = gpu.diagnostics(None);
    assert!(!report.has_errors(), "{report}");
    assert_eq!(report.submissions.pending_submissions(), 0);
    gpu.release()
}
