#[cfg(feature = "vulkan")]
fn main() {
    use glslang::{Compiler, CompilerOptions, ShaderInput, ShaderSource, ShaderStage};
    let compiler = Compiler::acquire().expect("Initialize GLSL compiler");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for (name, stage) in [
        ("patch.tesc", ShaderStage::TesselationControl),
        ("patch.tese", ShaderStage::TesselationEvaluation),
    ] {
        let path = format!("src/graphics/backend/vulkan/{name}");
        println!("cargo:rerun-if-changed={path}");
        let source = ShaderSource::from(std::fs::read_to_string(&path).unwrap());
        let input =
            ShaderInput::new(&source, stage, &CompilerOptions::default(), None, None).unwrap();
        let shader = compiler
            .create_shader(input)
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let words = shader.compile().unwrap_or_else(|e| panic!("{path}: {e}"));
        let bytes: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        std::fs::write(output.join(format!("{name}.spv")), bytes).unwrap();
    }
}
#[cfg(not(feature = "vulkan"))]
fn main() {}
