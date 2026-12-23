@fragment
fn main(@location(0) weights:vec2<f32>,@location(1) @interpolate(flat) triangle:u32,@location(2) @interpolate(flat) i:u32)->@location(0) vec4<f32>{
 return vec4<f32>(weights,f32(triangle),-f32(i+1u));
}
