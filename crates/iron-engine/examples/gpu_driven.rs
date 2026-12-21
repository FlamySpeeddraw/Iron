use engine::{
    Aabb, BufferUsage, Engine, EngineError, EngineResult, FrustumCuller, GpuDrivenQueue, Matrix4,
    RenderCommand, RenderQueue, Vector3, VertexAttribute, VertexLayout, Window, WindowConfig,
    WindowHandler,
};

const VERTEX: &str = r#"#version 430 core
layout(location=0) in vec2 position;
layout(std430,binding=2) readonly buffer VisibleInstances { mat4 models[]; };
#ifdef VERIFY
layout(std430,binding=0) buffer Diagnostics { uint masks[6]; };
#endif
uniform mat4 uViewProjection;
out vec3 tint;
void main(){
    mat4 model=models[gl_InstanceID];
    vec2 p=model[3].xy;
    #ifdef VERIFY
    uint id=uint(round(p.x*4.0+6.0)+13.0*round(p.y*4.0+4.0));
    atomicOr(masks[id/32u],1u<<(id%32u));
    if(id<70u) atomicMax(masks[4],uint(gl_InstanceID)+1u);
    else atomicMax(masks[5],uint(gl_InstanceID)+1u);
    #endif
    tint=mix(vec3(0.06,0.7,0.84),vec3(1.0,0.36,0.17),fract(p.x*0.25+p.y));
    gl_Position=uViewProjection*model*vec4(position,0.0,1.0);
}
"#;
const FRAGMENT: &str = r#"#version 430 core
in vec3 tint;
out vec4 color;
void main(){color=vec4(tint,1.0);}
"#;

struct Demo {
    verify: bool,
    scene: Option<Scene>,
    time: f32,
    frames: u32,
}
struct Scene {
    gpu: GpuDrivenQueue,
    shader: engine::ShaderId,
    materials: [engine::MaterialId; 2],
    mesh: engine::MeshId,
}
impl Scene {
    fn destroy(mut self, ctx: &mut engine::RenderContext<'_>) -> EngineResult<()> {
        self.gpu.destroy(ctx)?;
        ctx.delete_mesh(self.mesh)?;
        for material in self.materials {
            ctx.delete_material(material)?;
        }
        ctx.delete_shader(self.shader)
    }
}
fn grid_id(matrix: Matrix4) -> usize {
    let m = matrix.to_array();
    ((m[12] * 4.0 + 6.0).round() + 13.0 * (m[13] * 4.0 + 4.0).round()) as usize
}

fn transform(i: usize) -> Matrix4 {
    Matrix4::from_translation(Vector3::new(
        ((i % 13) as f32 - 6.0) * 0.25,
        ((i / 13) as f32 - 4.0) * 0.25,
        0.0,
    )) * Matrix4::from_scale(Vector3::new(
        if i.is_multiple_of(2) { 0.8 } else { 1.0 },
        1.0,
        1.0,
    ))
}
impl Demo {
    fn prepare_scene(&mut self, window: &mut Window, diagnostic: bool) -> EngineResult<()> {
        let mut ctx = window.render_context();
        let shader = if diagnostic {
            ctx.create_shader(
                &VERTEX.replace("#version 430 core", "#version 430 core\n#define VERIFY"),
                FRAGMENT,
            )?
        } else {
            ctx.create_shader(VERTEX, FRAGMENT)?
        };
        let material = ctx.create_material(shader)?;
        let second = ctx.clone_material(material)?;
        let state = ctx.material_render_state(material)?;
        let mesh = ctx.create_mesh(
            &[-0.09, -0.09, 0.09, -0.09, 0.0, 0.09],
            &[0, 1, 2],
            &VertexLayout::new(
                8,
                vec![VertexAttribute {
                    location: 0,
                    components: 2,
                    offset: 0,
                }],
            ),
        )?;
        let bounds = Aabb::new(
            Vector3::new(-0.09, -0.09, 0.0),
            Vector3::new(0.09, 0.09, 0.0),
        )
        .unwrap();
        let mut queue = RenderQueue::new();
        for i in 0..117 {
            assert!(queue.push(RenderCommand::new(
                mesh,
                if i < 70 { material } else { second },
                shader,
                transform(i),
                state,
                0.0
            )));
        }
        if !diagnostic {
            let gpu = GpuDrivenQueue::prepare(&mut ctx, &mut queue, |_| Ok(bounds))?;
            self.scene = Some(Scene {
                gpu,
                shader,
                materials: [material, second],
                mesh,
            });
            return Ok(());
        }
        let diagnostics = ctx.create_shader_storage_buffer(24, BufferUsage::Dynamic)?;
        ctx.bind_shader_storage_buffer(diagnostics, 0)?;
        let initial = ctx.resource_statistics().estimated_gpu_bytes;
        let mut transparent = RenderQueue::new();
        transparent.push(queue.commands()[0].with_phase(engine::RenderPhase::Transparent));
        assert!(matches!(
            GpuDrivenQueue::prepare(&mut ctx, &mut transparent, |_| Ok(bounds)),
            Err(EngineError::UnsupportedGraphicsFeature { .. })
        ));
        let mut calls = 0;
        assert!(
            GpuDrivenQueue::prepare(&mut ctx, &mut queue, |_| {
                calls += 1;
                if calls == 2 {
                    return Err(EngineError::InvalidGraphicsResource);
                }
                Ok(bounds)
            })
            .is_err()
        );
        assert_eq!(ctx.resource_statistics().estimated_gpu_bytes, initial);
        let mut gpu = GpuDrivenQueue::prepare(&mut ctx, &mut queue, |_| Ok(bounds))?;
        assert_eq!(gpu.batch_count(), 2);
        assert!(
            gpu.update_transform(&mut ctx, 117, Matrix4::IDENTITY)
                .is_err()
        );
        let mut flags = vec![0; gpu.instance_count()];
        assert!(gpu.read_visibility(&mut ctx, &mut flags).is_err());
        let mut ids: Vec<_> = queue
            .commands()
            .iter()
            .map(|cmd| grid_id(cmd.model_matrix))
            .collect();
        let moved = ids.iter().position(|&id| id == 0).unwrap();
        for shift in [0.0, 5.0, -0.55, 0.0] {
            if shift < 0.0 {
                gpu.update_transform(&mut ctx, moved, transform(58))?;
                ids[moved] = 58;
                assert!(gpu.read_visibility(&mut ctx, &mut flags).is_err());
            }
            let vp = Matrix4::from_translation(Vector3::new(shift, 0.0, 0.0));
            let culler = FrustumCuller::from_view_projection(vp).unwrap();
            ctx.set_uniform_mat4(shader, "uViewProjection", vp.to_array())?;
            ctx.update_shader_storage_buffer(diagnostics, 0, &[0; 24])?;
            gpu.execute(&mut ctx, culler.frustum())?;
            gpu.read_visibility(&mut ctx, &mut flags)?;
            let mut expected = [0u32; 6];
            let mut counts = [0u32; 2];
            for (index, &id) in ids.iter().enumerate() {
                let visible = culler.is_visible(bounds, transform(id));
                assert_eq!(flags[index], u32::from(visible));
                if visible {
                    expected[id / 32] |= 1 << (id % 32);
                    counts[usize::from(queue.commands()[index].material == second)] += 1;
                }
            }
            expected[4..].copy_from_slice(&counts);
            let mut bytes = [0; 24];
            ctx.read_shader_storage_buffer(diagnostics, 0, &mut bytes)?;
            assert_eq!(bytes, expected.map(u32::to_ne_bytes).as_flattened());
            println!("Camera shift {shift}, visible instances {counts:?}, two indirect draws");
        }
        gpu.destroy(&mut ctx)?;
        assert_eq!(ctx.resource_statistics().estimated_gpu_bytes, initial);
        ctx.delete_shader_storage_buffer(diagnostics)?;
        ctx.delete_mesh(mesh)?;
        ctx.delete_material(second)?;
        ctx.delete_material(material)?;
        ctx.delete_shader(shader)?;
        assert_eq!(ctx.resource_statistics().live_resources, 0);
        Ok(())
    }
}
impl WindowHandler for Demo {
    fn on_init(&mut self, window: &mut Window) -> EngineResult<()> {
        if self.verify {
            self.prepare_scene(window, true)?;
        }
        self.prepare_scene(window, false)
    }
    fn on_render(&mut self, window: &mut Window, dt: f32) -> EngineResult<()> {
        if (self.verify && self.frames >= 60) || window.input().is_key_pressed(engine::Key::Escape)
        {
            window.close();
            return Ok(());
        }
        let scene = self
            .scene
            .as_mut()
            .ok_or(EngineError::InvalidGraphicsResource)?;
        self.frames += 1;
        self.time += if self.verify { 0.1 } else { dt };
        let mut ctx = window.render_context();
        let vp = Matrix4::from_translation(Vector3::new(
            1.25 * (self.time * 0.55).sin(),
            0.45 * (self.time * 0.8).cos(),
            0.0,
        ));
        ctx.set_uniform_mat4(scene.shader, "uViewProjection", vp.to_array())?;
        let culler =
            FrustumCuller::from_view_projection(vp).ok_or(EngineError::InvalidGraphicsResource)?;
        scene.gpu.execute(&mut ctx, culler.frustum())
    }
    fn on_destroy(&mut self, window: &mut Window) {
        let mut ctx = window.render_context();
        if let Some(scene) = self.scene.take()
            && let Err(error) = scene.destroy(&mut ctx)
        {
            eprintln!("{error}")
        }
        if self.verify && self.frames == 60 {
            assert_eq!(ctx.resource_statistics().live_resources, 0);
            println!(
                "Verified {} frames without visibility readback",
                self.frames
            )
        }
    }
}
fn main() -> EngineResult<()> {
    let mut engine = Engine::new()?;
    engine.create_window(
        WindowConfig {
            title: "Iron Engine - GPU-driven queue".into(),
            ..Default::default()
        },
        Demo {
            verify: std::env::args().any(|a| a == "--verify"),
            scene: None,
            time: 0.0,
            frames: 0,
        },
    )?;
    engine.run(|_| {})
}
