use super::{BackendResult, Device, Pipelines, ShaderStage, compile};
use ash::vk;
use std::rc::Rc;

impl Pipelines {
    pub(in crate::graphics::backend::vulkan) fn lines(
        device: Rc<Device>,
        format: vk::Format,
    ) -> BackendResult<Self> {
        let mut pipeline = Self::empty(device, 0);
        let d = &pipeline.device.raw;
        unsafe {
            pipeline.layout =
                d.create_pipeline_layout(&vk::PipelineLayoutCreateInfo::default(), None)?;
            let mut stages = Vec::with_capacity(2);
            for (source, stage, flags) in [
                (
                    include_str!("line_vertex.wgsl"),
                    ShaderStage::Vertex,
                    vk::ShaderStageFlags::VERTEX,
                ),
                (
                    include_str!("line_fragment.wgsl"),
                    ShaderStage::Fragment,
                    vk::ShaderStageFlags::FRAGMENT,
                ),
            ] {
                let (code, info) = compile(source, stage, &pipeline.device.limits)?;
                pipeline.shaders.push(info);
                let module = d.create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&code),
                    None,
                )?;
                pipeline.modules.push(module);
                stages.push(
                    vk::PipelineShaderStageCreateInfo::default()
                        .module(module)
                        .name(c"main")
                        .stage(flags),
                );
            }
            let bindings = [vk::VertexInputBindingDescription::default()
                .stride(super::super::debug::VERTEX_BYTES as u32)];
            let attributes = [
                vk::VertexInputAttributeDescription::default()
                    .format(vk::Format::R32G32B32A32_SFLOAT),
                vk::VertexInputAttributeDescription::default()
                    .location(1)
                    .offset(16)
                    .format(vk::Format::R32G32B32_SFLOAT),
            ];
            let input = vk::PipelineVertexInputStateCreateInfo::default()
                .vertex_binding_descriptions(&bindings)
                .vertex_attribute_descriptions(&attributes);
            let assembly = vk::PipelineInputAssemblyStateCreateInfo::default()
                .topology(vk::PrimitiveTopology::LINE_LIST);
            let viewport = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(1)
                .scissor_count(1);
            let raster = vk::PipelineRasterizationStateCreateInfo::default().line_width(1.);
            let samples = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);
            let attachments = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)];
            let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
            let dynamic = vk::PipelineDynamicStateCreateInfo::default()
                .dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
            let colors = [format];
            let mut rendering =
                vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&colors);
            let info = vk::GraphicsPipelineCreateInfo::default()
                .layout(pipeline.layout)
                .stages(&stages)
                .vertex_input_state(&input)
                .input_assembly_state(&assembly)
                .viewport_state(&viewport)
                .rasterization_state(&raster)
                .multisample_state(&samples)
                .color_blend_state(&blend)
                .dynamic_state(&dynamic)
                .push_next(&mut rendering);
            pipeline.graphics = d
                .create_graphics_pipelines(vk::PipelineCache::null(), &[info], None)
                .map_err(|(handles, error)| {
                    for handle in handles {
                        d.destroy_pipeline(handle, None)
                    }
                    error
                })?[0];
            for module in pipeline.modules.drain(..) {
                d.destroy_shader_module(module, None)
            }
        }
        Ok(pipeline)
    }
}
