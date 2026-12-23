
@group(0) @binding(0) var<storage,read> rows:array<vec4<f32>>;
struct Output{
 @builtin(position) clip:vec4<f32>,
 @location(0) point:vec4<f32>,
 @location(1) axis:vec4<f32>,
}
@vertex
fn main(@builtin(vertex_index) vertex:u32)->Output{
 let index=6u+2u*vertex;
 let p=rows[index];
 return Output(vec4<f32>(p.xyz,1),p,rows[index+1u]);
}
