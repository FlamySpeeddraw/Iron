use super::{ShaderBinding, ShaderInspection, ShaderLanguage, ShaderMember, ShaderVariant};
use crate::backend::{BackendError, BackendResult};
use naga::{AddressSpace, Module, ShaderStage, TypeInner};

fn type_name(module: &Module, ty: naga::Handle<naga::Type>) -> String {
    use naga::common::wgsl::TryToWgsl;
    let t = &module.types[ty];
    if let Some(name) = &t.name {
        return name.clone();
    }
    match t.inner {
        TypeInner::Scalar(s) => s.to_wgsl_for_diagnostics(),
        TypeInner::Vector { size, scalar } => {
            format!("vec{}<{}>", size as u8, scalar.to_wgsl_for_diagnostics())
        }
        TypeInner::Matrix {
            columns,
            rows,
            scalar,
        } => format!(
            "mat{}x{}<{}>",
            columns as u8,
            rows as u8,
            scalar.to_wgsl_for_diagnostics()
        ),
        TypeInner::Array { base, size, .. } => {
            let name = type_name(module, base);
            match size {
                naga::ArraySize::Dynamic => format!("array<{name}>"),
                naga::ArraySize::Constant(count) => format!("array<{name}, {count}>"),
                naga::ArraySize::Pending(_) => format!("array<{name}, override>"),
            }
        }
        _ => format!("{:?}", t.inner),
    }
}

pub(in crate::graphics) fn reflect(
    module: &Module,
    entry: &naga::EntryPoint,
    usage: &naga::valid::FunctionInfo,
    source: &str,
) -> ShaderInspection {
    let ty_name = |ty| type_name(module, ty);
    let bindings = module
        .global_variables
        .iter()
        .filter_map(|(handle, g)| {
            let binding = g.binding?;
            let inner = &module.types[g.ty].inner;
            let members = match inner {
                TypeInner::Struct { members, .. } => members
                    .iter()
                    .map(|m| ShaderMember {
                        name: m.name.clone().unwrap_or_default(),
                        offset: m.offset,
                        ty: ty_name(m.ty),
                    })
                    .collect(),
                _ => Vec::new(),
            };
            Some(ShaderBinding {
                used: !usage[handle].is_empty(),
                group: binding.group,
                binding: binding.binding,
                name: g.name.clone().unwrap_or_default(),
                space: format!("{:?}", g.space),
                ty: ty_name(g.ty),
                size: (g.space == AddressSpace::Uniform).then(|| inner.size(module.to_ctx())),
                members,
            })
        })
        .collect();
    ShaderInspection {
        stage: format!("{:?}", entry.stage),
        slot: None,
        entry: entry.name.clone(),
        workgroup: (entry.stage == ShaderStage::Compute).then_some(entry.workgroup_size),
        source_bytes: source.len(),
        source_crc32: crc32fast::hash(source.as_bytes()),
        spirv_bytes: None,
        bindings: Some(bindings),
        definitions: Default::default(),
    }
}

impl ShaderVariant {
    pub fn inspect_wgsl(&self, source: &str) -> BackendResult<Vec<ShaderInspection>> {
        if self.language != ShaderLanguage::Wgsl {
            return Err(BackendError("WGSL variant required".into()));
        }
        let source = self
            .preprocess(source)
            .map_err(|e| BackendError(e.to_string()))?;
        let module = naga::front::wgsl::parse_str(&source)
            .map_err(|e| BackendError(e.emit_to_string(&source)))?;
        let validation = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .map_err(|e| BackendError(e.emit_to_string(&source)))?;
        Ok(module
            .entry_points
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                let mut info = reflect(&module, entry, validation.get_entry_point(i), &source);
                info.definitions.clone_from(&self.definitions);
                info
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variant_uniform_layout_and_entry_usage() {
        let mut variant = ShaderVariant::default();
        variant.define("COUNT", "2u").unwrap();
        let result = variant
            .inspect_wgsl(
                "
struct Camera { view:mat4x4<f32>, position:vec4<f32> }
@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(2) var<uniform> exposure: f32;
@compute @workgroup_size(COUNT) fn first(){let value=camera.view[0]*exposure;}
@compute @workgroup_size(1) fn second(){}
",
            )
            .unwrap();
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].definitions["COUNT"], "2u");
        assert_eq!(result[0].workgroup, Some([2, 1, 1]));
        let bindings = result[0].bindings.as_ref().unwrap();
        assert!(bindings.iter().all(|b| b.used));
        assert_eq!(bindings[0].size, Some(80));
        assert_eq!(bindings[0].members[1].offset, 64);
        assert_eq!(bindings[0].members[0].ty, "mat4x4<f32>");
        assert_eq!(bindings[1].size, Some(4));
        assert!(result[1].bindings.as_ref().unwrap().iter().all(|b| !b.used));
        assert!(variant.inspect_wgsl("invalid").is_err());
    }
}
