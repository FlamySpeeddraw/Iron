use super::{BackendError, BackendResult, device::Device};
use crate::{ShaderInspection, backend::ShaderSlot};
use ash::vk;
use naga::{ShaderStage, back::spv, valid};
use std::rc::Rc;

fn compile(
    source: &str,
    stage: ShaderStage,
    limits: &vk::PhysicalDeviceLimits,
) -> BackendResult<(Vec<u32>, ShaderInspection)> {
    compile_stage(source, stage, limits, false, false)
}
fn compile_stage(
    source: &str,
    stage: ShaderStage,
    limits: &vk::PhysicalDeviceLimits,
    dual: bool,
    image_compute: bool,
) -> BackendResult<(Vec<u32>, ShaderInspection)> {
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|e| BackendError(format!("{stage:?}: {}", e.emit_to_string(source))))?;
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::empty())
        .validate(&module)
        .map_err(|e| BackendError(format!("{stage:?}: {}", e.emit_to_string(source))))?;
    let (entry_index, entry) = module
        .entry_points
        .iter()
        .enumerate()
        .find(|(_, e)| e.stage == stage && e.name == "main")
        .ok_or_else(|| BackendError("Expected main entry point".into()))?;
    if stage == ShaderStage::Compute
        && (entry
            .workgroup_size
            .iter()
            .zip(limits.max_compute_work_group_size)
            .any(|(&n, max)| n > max)
            || entry
                .workgroup_size
                .iter()
                .map(|&n| n as u64)
                .product::<u64>()
                > limits.max_compute_work_group_invocations as u64)
    {
        return Err(BackendError(
            "Compute workgroup exceeds device limits".into(),
        ));
    }
    let mut options = spv::Options {
        fake_missing_bindings: false,
        ..Default::default()
    };
    let mut image_bindings = [false; 2];
    for (_, global) in module.global_variables.iter() {
        if let Some(binding) = global.binding {
            let valid = match (
                stage,
                binding.binding,
                global.space,
                &module.types[global.ty].inner,
            ) {
                (ShaderStage::Compute, 0, naga::AddressSpace::Storage { .. }, _) => !image_compute,
                (
                    ShaderStage::Vertex | ShaderStage::Fragment,
                    0,
                    naga::AddressSpace::Storage { access },
                    _,
                ) => !access.contains(naga::StorageAccess::STORE),
                (
                    ShaderStage::Compute,
                    1,
                    _,
                    naga::TypeInner::Image {
                        dim: naga::ImageDimension::D2,
                        arrayed: false,
                        class:
                            naga::ImageClass::Storage {
                                format: naga::StorageFormat::Rgba8Unorm,
                                access,
                            },
                    },
                ) => *access == naga::StorageAccess::STORE,
                (
                    ShaderStage::Fragment | ShaderStage::Compute,
                    2..=4,
                    _,
                    naga::TypeInner::Image {
                        dim: naga::ImageDimension::D2,
                        arrayed: false,
                        class:
                            naga::ImageClass::Sampled {
                                kind: naga::ScalarKind::Float,
                                multi: false,
                            },
                    },
                ) => stage == ShaderStage::Fragment || image_compute,
                _ => false,
            };
            if image_compute && (1..=2).contains(&binding.binding) {
                image_bindings[(binding.binding - 1) as usize] = true;
            }
            if binding.group != 0
                || !valid
                || (binding.binding >= 3 && (!dual || stage != ShaderStage::Fragment))
            {
                return Err(BackendError(format!(
                    "Invalid {stage:?} descriptor {binding:?}"
                )));
            }
            options.binding_map.insert(
                binding,
                spv::BindingInfo {
                    descriptor_set: 0,
                    binding: binding.binding,
                    binding_array_size: None,
                },
            );
        }
    }
    if image_compute && image_bindings.contains(&false) {
        return Err(BackendError(
            "Image compute requires storage binding 1 and sampled binding 2".into(),
        ));
    }
    let code = spv::write_vec(
        &module,
        &info,
        &options,
        Some(&spv::PipelineOptions {
            shader_stage: stage,
            entry_point: "main".into(),
        }),
    )
    .map_err(|e| BackendError(e.to_string()))?;
    let mut info = crate::graphics::shaders::wgsl::reflect(
        &module,
        entry,
        info.get_entry_point(entry_index),
        source,
    );
    info.spirv_bytes = Some(code.len() * 4);
    Ok((code, info))
}
pub(super) struct Pipelines {
    device: Rc<Device>,
    pub layout: vk::PipelineLayout,
    pub graphics: vk::Pipeline,
    pub composite: Vec<vk::Pipeline>,
    pub compute: Vec<vk::Pipeline>,
    pub shaders: Vec<ShaderInspection>,
    modules: Vec<vk::ShaderModule>,
}
mod lines;
impl Pipelines {
    fn empty(device: Rc<Device>, capacity: usize) -> Self {
        Self {
            device,
            layout: vk::PipelineLayout::null(),
            graphics: vk::Pipeline::null(),
            composite: Vec::with_capacity(capacity),
            compute: Vec::new(),
            shaders: Vec::new(),
            modules: Vec::new(),
        }
    }
    pub fn new(
        device: Rc<Device>,
        descriptor: vk::DescriptorSetLayout,
        format: &super::graph_targets::GraphFormats,
        [compute, vertex, fragment]: [&str; 3],
        composite: &[(&str, Option<&str>, bool)],
        additional: &[&str],
    ) -> BackendResult<Self> {
        let mut p = Self::empty(device, composite.len());
        let d = &p.device.raw;
        unsafe {
            p.layout = d.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default().set_layouts(&[descriptor]),
                None,
            )?;
            for (source, stage) in [
                (vertex, ShaderStage::Vertex),
                (fragment, ShaderStage::Fragment),
            ] {
                let (code, mut info) = compile(source, stage, &p.device.limits)?;
                info.slot = Some(if stage == ShaderStage::Vertex {
                    ShaderSlot::Vertex
                } else {
                    ShaderSlot::Fragment
                });
                p.shaders.push(info);
                p.modules.push(d.create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&code),
                    None,
                )?);
            }
            if !composite.is_empty() {
                let (code, info) = compile(
                    include_str!("fullscreen.wgsl"),
                    ShaderStage::Vertex,
                    &p.device.limits,
                )?;
                p.shaders.push(info);
                p.modules.push(d.create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&code),
                    None,
                )?);
                for (i, &(source, _, dual)) in composite.iter().enumerate() {
                    let (code, mut info) = compile_stage(
                        source,
                        ShaderStage::Fragment,
                        &p.device.limits,
                        dual,
                        false,
                    )?;
                    info.slot = Some(ShaderSlot::PostFragment(i));
                    p.shaders.push(info);
                    p.modules.push(d.create_shader_module(
                        &vk::ShaderModuleCreateInfo::default().code(&code),
                        None,
                    )?);
                }
            }
            let first_vertex = p.modules.len();
            for (i, source) in composite
                .iter()
                .enumerate()
                .filter_map(|(i, s)| s.1.map(|v| (i, v)))
            {
                let (code, mut info) = compile(source, ShaderStage::Vertex, &p.device.limits)?;
                info.slot = Some(ShaderSlot::PostVertex(i));
                p.shaders.push(info);
                p.modules.push(d.create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&code),
                    None,
                )?);
            }
            let start = p.modules.len();
            let initial = usize::from(format.initial_compute > 0);
            if initial > 0 {
                let (code, mut info) = compile(compute, ShaderStage::Compute, &p.device.limits)?;
                info.slot = Some(ShaderSlot::Compute);
                p.shaders.push(info);
                p.modules.push(d.create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&code),
                    None,
                )?);
            }
            for (i, extra) in additional.iter().enumerate() {
                let (code, mut info) = compile_stage(
                    extra,
                    ShaderStage::Compute,
                    &p.device.limits,
                    false,
                    i + initial >= format.initial_compute,
                )?;
                info.slot = Some(ShaderSlot::AdditionalCompute(i));
                p.shaders.push(info);
                p.modules.push(d.create_shader_module(
                    &vk::ShaderModuleCreateInfo::default().code(&code),
                    None,
                )?);
            }
            let end = p.modules.len();
            if format.tessellated {
                for (stage, source, bytes) in [
                    (
                        "TessellationControl",
                        include_str!("patch.tesc"),
                        include_bytes!(concat!(env!("OUT_DIR"), "/patch.tesc.spv")).as_slice(),
                    ),
                    (
                        "TessellationEvaluation",
                        include_str!("patch.tese"),
                        include_bytes!(concat!(env!("OUT_DIR"), "/patch.tese.spv")).as_slice(),
                    ),
                ] {
                    p.shaders.push(ShaderInspection {
                        stage: stage.into(),
                        entry: "main".into(),
                        slot: None,
                        source_bytes: source.len(),
                        source_crc32: crc32fast::hash(source.as_bytes()),
                        spirv_bytes: Some(bytes.len()),
                        bindings: None,
                        definitions: Default::default(),
                        workgroup: None,
                    });
                    let code = ash::util::read_spv(&mut std::io::Cursor::new(bytes))
                        .map_err(|e| BackendError(e.to_string()))?;
                    p.modules.push(d.create_shader_module(
                        &vk::ShaderModuleCreateInfo::default().code(&code),
                        None,
                    )?);
                }
            }
            let stage = |index: usize, flags| {
                vk::PipelineShaderStageCreateInfo::default()
                    .module(p.modules[index])
                    .stage(flags)
                    .name(c"main")
            };
            let cleanup = |(pipelines, error): (Vec<vk::Pipeline>, vk::Result)| {
                for handle in pipelines {
                    d.destroy_pipeline(handle, None)
                }
                BackendError::from(error)
            };
            let compute = (start..end)
                .map(|index| {
                    vk::ComputePipelineCreateInfo::default()
                        .stage(stage(index, vk::ShaderStageFlags::COMPUTE))
                        .layout(p.layout)
                })
                .collect::<Vec<_>>();
            if !compute.is_empty() {
                p.compute = d
                    .create_compute_pipelines(vk::PipelineCache::null(), &compute, None)
                    .map_err(cleanup)?;
            }
            let mut stages = vec![stage(0, vk::ShaderStageFlags::VERTEX)];
            if format.tessellated {
                stages.push(stage(end, vk::ShaderStageFlags::TESSELLATION_CONTROL));
                stages.push(stage(
                    end + 1,
                    vk::ShaderStageFlags::TESSELLATION_EVALUATION,
                ));
            }
            stages.push(stage(1, vk::ShaderStageFlags::FRAGMENT));
            let tessellation =
                vk::PipelineTessellationStateCreateInfo::default().patch_control_points(3);
            let vertex = vk::PipelineVertexInputStateCreateInfo::default();
            let assembly = vk::PipelineInputAssemblyStateCreateInfo::default().topology(
                if format.tessellated {
                    vk::PrimitiveTopology::PATCH_LIST
                } else {
                    vk::PrimitiveTopology::TRIANGLE_LIST
                },
            );
            let viewport = vk::PipelineViewportStateCreateInfo::default()
                .viewport_count(1)
                .scissor_count(1);
            let raster = vk::PipelineRasterizationStateCreateInfo::default()
                .line_width(1.0)
                .polygon_mode(vk::PolygonMode::FILL);
            let samples = vk::PipelineMultisampleStateCreateInfo::default()
                .rasterization_samples(vk::SampleCountFlags::TYPE_1);
            let attachments = [vk::PipelineColorBlendAttachmentState::default()
                .color_write_mask(vk::ColorComponentFlags::RGBA)];
            let blend = vk::PipelineColorBlendStateCreateInfo::default().attachments(&attachments);
            let dynamic = vk::PipelineDynamicStateCreateInfo::default()
                .dynamic_states(&[vk::DynamicState::VIEWPORT, vk::DynamicState::SCISSOR]);
            let formats = [format.graphics[0]];
            let mut rendering = vk::PipelineRenderingCreateInfo::default()
                .color_attachment_formats(&formats)
                .depth_attachment_format(vk::Format::D32_SFLOAT);
            let depth = vk::PipelineDepthStencilStateCreateInfo::default()
                .depth_test_enable(true)
                .depth_write_enable(true)
                .depth_compare_op(vk::CompareOp::LESS_OR_EQUAL);
            let graphics = vk::GraphicsPipelineCreateInfo::default()
                .push_next(&mut rendering)
                .stages(&stages)
                .depth_stencil_state(&depth)
                .vertex_input_state(&vertex)
                .input_assembly_state(&assembly)
                .viewport_state(&viewport)
                .rasterization_state(&raster)
                .multisample_state(&samples)
                .color_blend_state(&blend)
                .dynamic_state(&dynamic)
                .layout(p.layout);
            let alpha_attachment = [attachments[0]
                .blend_enable(true)
                .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
                .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
                .src_alpha_blend_factor(vk::BlendFactor::ONE)
                .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)];
            let alpha =
                vk::PipelineColorBlendStateCreateInfo::default().attachments(&alpha_attachment);
            let scene = if format.alpha {
                graphics.color_blend_state(&alpha)
            } else {
                graphics
            };
            let scene = if format.tessellated {
                scene.tessellation_state(&tessellation)
            } else {
                scene
            };
            p.graphics = d
                .create_graphics_pipelines(vk::PipelineCache::null(), &[scene], None)
                .map_err(cleanup)?[0];
            let mut custom_vertices = first_vertex..start;
            for (i, (_, vertex, _)) in composite.iter().enumerate() {
                let vertex_index = if vertex.is_some() {
                    custom_vertices.next().unwrap()
                } else if format.geometry[i] {
                    0
                } else {
                    2
                };
                let stages = [
                    stage(vertex_index, vk::ShaderStageFlags::VERTEX),
                    stage(3 + i, vk::ShaderStageFlags::FRAGMENT),
                ];
                let formats = [format.graphics[i + 1]];
                let mut target =
                    vk::PipelineRenderingCreateInfo::default().color_attachment_formats(&formats);
                if format.geometry[i] {
                    target = target.depth_attachment_format(vk::Format::D32_SFLOAT);
                }
                let state = if format.geometry[i] {
                    depth
                } else {
                    vk::PipelineDepthStencilStateCreateInfo::default()
                };
                let mut post = graphics.stages(&stages).depth_stencil_state(&state);
                post.p_next = std::ptr::null();
                p.composite.push(
                    d.create_graphics_pipelines(
                        vk::PipelineCache::null(),
                        &[post.push_next(&mut target)],
                        None,
                    )
                    .map_err(cleanup)?[0],
                );
            }
            for module in p.modules.drain(..) {
                d.destroy_shader_module(module, None)
            }
        }
        Ok(p)
    }
}
impl Drop for Pipelines {
    fn drop(&mut self) {
        unsafe {
            let d = &self.device.raw;
            for &pipeline in &self.composite {
                d.destroy_pipeline(pipeline, None);
            }
            d.destroy_pipeline(self.graphics, None);
            for &pipeline in &self.compute {
                d.destroy_pipeline(pipeline, None);
            }
            d.destroy_pipeline_layout(self.layout, None);
            for &module in &self.modules {
                d.destroy_shader_module(module, None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compute_limits_and_bindings() {
        let limits = vk::PhysicalDeviceLimits {
            max_compute_work_group_size: [64; 3],
            max_compute_work_group_invocations: 64,
            ..Default::default()
        };
        let valid = "@compute @workgroup_size(64) fn main() {}";
        assert!(compile(valid, ShaderStage::Compute, &limits).is_ok());
        assert!(compile(&valid.replace("64", "65"), ShaderStage::Compute, &limits).is_err());
        assert!(
            compile(
                &format!("@group(1) @binding(0) var<storage,read> x:array<u32>; {valid}"),
                ShaderStage::Compute,
                &limits
            )
            .is_err()
        );
    }
}
