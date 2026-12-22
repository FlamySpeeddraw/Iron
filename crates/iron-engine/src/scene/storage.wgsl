struct Frame {
 vertex_count:u32,
 instance_count:atomic<u32>,
 first_vertex:u32,
 first_instance:u32,
 config:vec4<u32>,
 camera:vec4<f32>,
 light:vec4<f32>,
 settings:vec4<f32>,
 view_projection:mat4x4<f32>,
 animation:vec4<f32>,
 shadow:array<atomic<u32>,65536>,
 lights:array<vec4<f32>,128>,
 data:array<vec4<f32>>,
}
@group(0) @binding(0) var<storage,read_write> frame:Frame;
