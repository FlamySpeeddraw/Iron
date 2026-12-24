use super::*;
use engine::{DebugLabel, backend::CommandBuffer};

pub fn check(gpu: &mut VulkanBackend, expected: [u8; 4]) -> EngineResult<()> {
    let supported = gpu.supports_debug_markers();
    println!("Vulkan debug markers enabled = {supported}");
    let resources = gpu.resources().unwrap();
    let scene = DebugLabel::new("Animated model", [0.1, 0.7, 1., 1.])?;
    let draw = DebugLabel::new("Draw triangle", [0.25, 1., 0.35, 1.])?;
    let mut list = CommandBuffer::new(resources);
    let initial = gpu.statistics().submissions;
    assert!(list.render().end_debug_group().submit(gpu).is_err());
    list.clear();
    assert!(list.begin_debug_group(&scene).render().submit(gpu).is_err());
    assert_eq!(gpu.statistics().submissions, initial);
    list.clear();
    list.begin_debug_group(&scene)
        .begin_debug_group(&draw)
        .insert_debug_marker(&draw)
        .render()
        .end_debug_group()
        .end_debug_group();
    if !supported {
        assert!(list.submit(gpu).is_err());
        assert!(gpu.label_texture(resources.texture, "Frame").is_err());
        assert!(gpu.begin_debug_group(&scene).is_err());
        return Ok(());
    }
    gpu.label_texture(resources.texture, "Triangle frame image")?;
    gpu.label_storage_buffer(resources.storage, "Triangle geometry and animation")?;
    let texture = gpu.create_texture_rgba8([1, 1])?;
    let buffer = gpu.create_storage_buffer(16)?;
    gpu.label_texture(texture, "Albedo")?;
    gpu.label_storage_buffer(buffer, "Material")?;
    assert!(gpu.label_texture(texture, "bad\0name").is_err());
    gpu.destroy_texture(texture)?;
    gpu.destroy_storage_buffer(buffer)?;
    assert!(gpu.label_texture(texture, "Expired").is_err());
    assert!(gpu.label_storage_buffer(buffer, "Expired").is_err());
    gpu.begin_debug_group(&scene)?;
    for _ in 0..2 {
        let report = list.submit(gpu)?;
        assert_eq!(report.rendered, 1);
    }
    gpu.insert_debug_marker(&draw)?;
    gpu.end_debug_group()?;
    assert!(gpu.end_debug_group().is_err());
    assert_eq!(gpu.submit_sample()?.unwrap(), expected);
    Ok(())
}
