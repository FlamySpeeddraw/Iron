use engine::{
    ResourceBudget, SampledTexture,
    backend::{
        BackendError, BackendResult, CommandBuffer, Draw, FrameProgram, GraphicsResourceBackend,
        RendererBackend, VulkanBackend,
    },
};

fn capture(gpu: &mut VulkanBackend) -> BackendResult<SampledTexture> {
    for _ in 0..8 {
        assert!(gpu.poll_events());
        if let Some(frame) = gpu.submit_image()? {
            return Ok(frame);
        }
    }
    Err(BackendError("No image presented".into()))
}

fn check_commands(gpu: &mut dyn RendererBackend) -> BackendResult<()> {
    let resources = gpu.resources().unwrap();
    let input = [17u8; 16];
    let mut output = [0u8; 16];
    let report = CommandBuffer::new(resources)
        .upload(&input)
        .render()
        .read(&mut output)
        .submit(gpu)?;
    assert_eq!(
        (
            report.uploads,
            report.rendered,
            report.readbacks,
            report.skipped
        ),
        (1, 1, 1, 0)
    );
    assert_eq!(output, input);
    let mut oversized = [0; 20];
    let before = gpu.statistics().submissions;
    assert!(
        CommandBuffer::new(resources)
            .upload(&[42; 16])
            .render()
            .read(&mut oversized)
            .submit(gpu)
            .is_err()
    );
    assert_eq!(gpu.statistics().submissions, before);
    gpu.read_storage(&mut output)?;
    assert_eq!(output, input);
    Ok(())
}

#[test]
#[ignore = "Requires a Vulkan window with UNORM transfer-source presentation"]
fn direct_and_hdr_match_reference() -> BackendResult<()> {
    let mut gpu = VulkanBackend::new(319, 241, "Iron | Image comparison", false)?;
    let program = FrameProgram {
        compute: "@compute @workgroup_size(1) fn main() {}",
        vertex: include_str!("../../src/graphics/backend/vulkan/fullscreen.wgsl"),
        fragment: "@group(0) @binding(0) var<storage,read> data:array<u32>;
@fragment fn main(@builtin(position) p:vec4<f32>)->@location(0) vec4<f32>{
let x=u32(p.x); let y=u32(p.y);
return vec4<f32>(f32(x%251u),f32(y%241u),f32((x*3u+y*7u+(data[0]&255u))%256u),255.)/255.;
}",
        image_size: [1, 1],
        buffer_bytes: 16,
        workgroups: [1; 3],
    };
    let draw = Draw::Direct {
        vertices: 3,
        instances: 1,
    };
    gpu.prepare(&program)?;
    gpu.set_draw(draw)?;
    let old = gpu.resources().unwrap();
    check_commands(&mut gpu)?;
    let memory = gpu.device().resource_statistics();
    gpu.set_resource_budget(Some(ResourceBudget::new(memory.estimated_gpu_bytes)));
    assert!(gpu.submit_image().is_err());
    gpu.set_resource_budget(None);
    let direct = capture(&mut gpu)?;
    assert_eq!(gpu.device().resource_statistics(), memory);
    let size = gpu.extent();
    let reference = |x: u32, y: u32| {
        [
            (x % 251) as u8,
            (y % 241) as u8,
            ((3 * x + 7 * y + 17) % 256) as u8,
            255,
        ]
    };
    super::comparison::compare(&direct, size, [0; 4], reference).map_err(BackendError)?;
    let graph = program.hdr_graph()?;
    gpu.prepare_hdr(&program,graph,"@group(0) @binding(2) var hdr:texture_2d<f32>; @fragment fn main(@builtin(position) p:vec4<f32>)->@location(0) vec4<f32>{return textureLoad(hdr,vec2<i32>(p.xy),0);}")?;
    assert!(CommandBuffer::new(old).render().submit(&mut gpu).is_err());
    let plan = gpu.frame_plan().unwrap();
    assert_eq!(plan.compiled().pass_count(), 3);
    assert!(plan.compiled().dependencies().edge_count() >= 2);
    gpu.set_draw(draw)?;
    check_commands(&mut gpu)?;
    let hdr = capture(&mut gpu)?;
    super::comparison::compare(&hdr, size, [1, 1, 1, 0], reference).map_err(BackendError)?;
    gpu.resize(383, 257)?;
    let resized = capture(&mut gpu)?;
    let extent = gpu.extent();
    assert_eq!(gpu.capabilities()?.extent, extent);
    super::comparison::compare(&resized, extent, [1, 1, 1, 0], reference).map_err(BackendError)?;
    gpu.release()
}
