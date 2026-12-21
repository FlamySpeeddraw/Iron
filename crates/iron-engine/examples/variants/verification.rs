use engine::{EngineResult, RenderContext, ShaderVariant};
use std::path::Path;

pub(super) fn verify_reload(ctx: &mut RenderContext<'_>, vertex: &Path) -> EngineResult<()> {
    let dir = std::env::temp_dir().join(format!(
        "iron-reload-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let fragment = dir.join("reload.frag");
    let include = dir.join("color.glsl");
    std::fs::write(
        &fragment,
        r#"#version 430 core
#include "color.glsl"
out vec4 color;
void main() { color = tint(); }
"#,
    )
    .unwrap();
    let mut variant = ShaderVariant::default();
    variant.define("TINT", 1)?;
    let write_tint = |name: &str| {
        std::fs::write(
            &include,
            format!(
                "#if TINT\nuniform float {name};\nvec4 tint() {{return vec4({name});}}\n#endif\n"
            ),
        )
        .unwrap();
    };
    write_tint("first");
    let id = ctx.create_shader_variant_from_files(vertex, &fragment, &variant)?;
    assert!(ctx.has_uniform(id, "first")?);
    let initial = ctx.shader_cache_statistics();
    write_tint("second");
    ctx.reload_shader(id)?;
    let changed = ctx.shader_cache_statistics();
    assert_eq!(changed.hits, initial.hits + 1);
    assert_eq!(changed.misses, initial.misses + 1);
    assert!(!ctx.has_uniform(id, "first")?);
    assert!(ctx.has_uniform(id, "second")?);
    std::fs::remove_file(include).unwrap();
    assert!(ctx.reload_shader(id).is_err());
    ctx.set_uniform_float(id, "second", 0.5)?;
    ctx.delete_shader(id)?;
    std::fs::remove_file(fragment).unwrap();
    std::fs::remove_dir(dir).unwrap();
    println!("Verified include reload and recovery");
    Ok(())
}

pub(super) fn verify_cache(ctx: &mut RenderContext<'_>) -> EngineResult<()> {
    let source = r#"#version 430 core
#if ENABLED
layout(local_size_x=1) in;
layout(std430,binding=0) buffer Data { uint result; };
void main() { result = FACTOR * 7u; }
#else
#include "unused.glsl"
#endif
"#;
    let mut variant = ShaderVariant::default();
    variant.define("ENABLED", 1)?.define("FACTOR", "6u")?;
    let buffer = ctx.create_shader_storage_buffer(4, engine::BufferUsage::Dynamic)?;
    ctx.bind_shader_storage_buffer(buffer, 0)?;
    let before = ctx.shader_cache_statistics();
    for _ in 0..2 {
        let shader = ctx.create_compute_shader_variant(source, &variant)?;
        ctx.dispatch_compute(shader, 1, 1, 1)?;
        ctx.buffer_update_barrier()?;
        let mut bytes = [0; 4];
        ctx.read_shader_storage_buffer(buffer, 0, &mut bytes)?;
        assert_eq!(u32::from_ne_bytes(bytes), 42);
        ctx.delete_compute_shader(shader)?;
    }
    ctx.delete_shader_storage_buffer(buffer)?;
    let after = ctx.shader_cache_statistics();
    assert_eq!(after.hits, before.hits + 1);
    assert_eq!(after.misses, before.misses + 1);
    for value in 1..=100 {
        variant.define("FACTOR", format!("{value}u"))?;
        let shader = ctx.create_compute_shader_variant(source, &variant)?;
        ctx.delete_compute_shader(shader)?;
    }
    let stats = ctx.shader_cache_statistics();
    println!("Compilation cache: {stats:?}");
    assert!(stats.evictions > 0);
    ctx.clear_shader_cache();
    assert_eq!(ctx.shader_cache_statistics().entries, 0);
    Ok(())
}
