use engine::{
    BufferUsage, DispatchIndirectCommand, DrawIndexedIndirectCommand, DrawIndirectCommand, Engine,
    EngineError, EngineResult, VertexAttribute, VertexLayout, Window, WindowConfig, WindowHandler,
};

const PREPARE: &str = r#"#version 430 core
layout(local_size_x=1) in;
layout(std430,binding=0) buffer Dispatch { uint groups[]; };
void main(){
    groups[0]=0xffffffffu;
    groups[3]=2u;
    groups[4]=1u;
    groups[5]=1u;
}
"#;

const GENERATE: &str = r#"#version 430 core
layout(local_size_x=1) in;
struct Indexed { uint count; uint instances; uint first; int base; uint start; };
layout(std430,binding=1) writeonly buffer Arrays { uvec4 draws[]; };
layout(std430,binding=2) writeonly buffer Elements { Indexed indexed[]; };
void main(){
    uint i=gl_WorkGroupID.x;
    draws[i]=uvec4(3u,1u,i*3u,0u);
    indexed[i]=Indexed(3u,1u,i*3u,0,0u);
}
"#;

const VERTEX: &str = r#"#version 430 core
layout(location=0) in vec2 position;
layout(std430,binding=3) buffer Result { uint visited; };
out vec3 tint;
void main(){
    atomicOr(visited,1u<<uint(gl_VertexID));
    tint=mix(vec3(0.08,0.86,0.74),vec3(0.96,0.41,0.14),position.x*0.5+0.5);
    gl_Position=vec4(position,0.0,1.0);
}
"#;
const FRAGMENT: &str = r#"#version 430 core
in vec3 tint;
out vec4 color;
void main(){color=vec4(tint,1.0);}
"#;

struct IndirectDemo;

impl WindowHandler for IndirectDemo {
    fn on_render(&mut self, window: &mut Window, _dt: f32) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let caps = ctx.indirect_capabilities();
        if !caps.draw || !caps.multi_draw || !caps.dispatch {
            return Err(EngineError::UnsupportedGraphicsFeature {
                feature: "Multi-draw and indirect dispatch",
            });
        }
        let layout = VertexLayout::new(
            8,
            vec![VertexAttribute {
                location: 0,
                components: 2,
                offset: 0,
            }],
        );
        let vertices = [
            -0.8, -0.5, -0.1, -0.5, -0.45, 0.5, 0.1, -0.5, 0.8, -0.5, 0.45, 0.5,
        ];
        let vertex = ctx.create_vertex_buffer(&vertices, BufferUsage::Static)?;
        let array = ctx.create_vertex_array(vertex, &layout)?;
        let mesh = ctx.create_mesh(&vertices, &[0, 1, 2, 3, 4, 5], &layout)?;
        let prepare = ctx.create_compute_shader(PREPARE)?;
        let generate = ctx.create_compute_shader(GENERATE)?;
        let shader = ctx.create_shader(VERTEX, FRAGMENT)?;
        let dispatch = ctx.create_dispatch_indirect_buffer(
            &[DispatchIndirectCommand { x: 1, y: 1, z: 1 }; 2],
            BufferUsage::Dynamic,
        )?;
        let draws = ctx.create_draw_indirect_buffer(
            array,
            &[DrawIndirectCommand::default(); 2],
            BufferUsage::Dynamic,
        )?;
        let indexed = ctx.create_indexed_indirect_buffer(
            mesh,
            &[DrawIndexedIndirectCommand::default(); 2],
            BufferUsage::Dynamic,
        )?;
        let result = ctx.create_shader_storage_buffer(4, BufferUsage::Dynamic)?;
        ctx.bind_indirect_buffer(dispatch, 0)?;
        ctx.bind_indirect_buffer(draws, 1)?;
        ctx.bind_indirect_buffer(indexed, 2)?;
        ctx.bind_shader_storage_buffer(result, 3)?;
        ctx.dispatch_compute(prepare, 1, 1, 1)?;
        assert!(matches!(
            ctx.dispatch_compute_indirect(generate, dispatch, 0),
            Err(EngineError::InvalidWorkgroupCount)
        ));
        ctx.dispatch_compute_indirect(generate, dispatch, 1)?;
        assert!(ctx.draw_indirect(shader, draws, 1, 2).is_err());
        assert!(
            ctx.update_indirect_buffer(
                draws,
                0,
                &[DrawIndirectCommand {
                    vertex_count: 7,
                    ..Default::default()
                }]
            )
            .is_err()
        );
        for (elements, first, count, expected) in [
            (false, 1, 1, 56u32),
            (true, 0, 1, 7),
            (false, 0, 2, 63),
            (true, 0, 2, 63),
        ] {
            ctx.update_shader_storage_buffer(result, 0, &[0; 4])?;
            if elements {
                ctx.draw_indexed_indirect(shader, indexed, first, count)?
            } else {
                ctx.draw_indirect(shader, draws, first, count)?
            }
            ctx.buffer_update_barrier()?;
            let mut bytes = [0; 4];
            ctx.read_shader_storage_buffer(result, 0, &mut bytes)?;
            assert_eq!(u32::from_ne_bytes(bytes), expected);
        }
        let mut rebased = DrawIndexedIndirectCommand {
            index_count: 3,
            instance_count: 1,
            base_vertex: 3,
            ..Default::default()
        };
        ctx.update_indirect_buffer(indexed, 1, &[rebased])?;
        rebased.base_vertex = -1;
        assert!(ctx.update_indirect_buffer(indexed, 1, &[rebased]).is_err());
        ctx.update_shader_storage_buffer(result, 0, &[0; 4])?;
        ctx.draw_indexed_indirect(shader, indexed, 1, 1)?;
        ctx.buffer_update_barrier()?;
        let mut bytes = [0; 4];
        ctx.read_shader_storage_buffer(result, 0, &mut bytes)?;
        assert_eq!(u32::from_ne_bytes(bytes), 56);
        ctx.delete_indirect_buffer(dispatch)?;
        ctx.delete_indirect_buffer(draws)?;
        assert!(ctx.draw_indirect(shader, draws, 0, 1).is_err());
        ctx.delete_indirect_buffer(indexed)?;
        ctx.delete_shader_storage_buffer(result)?;
        ctx.delete_compute_shader(prepare)?;
        ctx.delete_compute_shader(generate)?;
        ctx.delete_shader(shader)?;
        ctx.delete_mesh(mesh)?;
        ctx.delete_vertex_array(array)?;
        ctx.delete_vertex_buffer(vertex)?;
        assert_eq!(ctx.resource_statistics().live_resources, 0);
        println!(
            "Verified GPU-generated dispatch, single and multi-draw vertex masks, bounds and cleanup. {caps:?}"
        );
        window.close();
        Ok(())
    }
}
fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    engine.create_window(
        WindowConfig {
            title: "Iron Engine - Indirect rendering".into(),
            ..Default::default()
        },
        IndirectDemo,
    )?;
    engine.run(|_| {})
}
