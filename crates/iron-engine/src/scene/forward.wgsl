@group(0) @binding(2) var environment:texture_2d<f32>;
fn sky_sample(coord:vec2<i32>)->vec3<f32>{return textureLoad(environment,coord,0).rgb;}
@fragment
fn main(@builtin(position) pixel:vec4<f32>,@location(0) p:vec3<f32>,@location(1) normal:vec3<f32>,@location(2) @interpolate(flat) i:u32)->@location(0) vec4<f32>{
 if PARTICLES && i==0xffffffffu{
  let alpha=normal.z*(1.0-smoothstep(0.25,1.0,dot(normal.xy,normal.xy)));
  if alpha<=0.0{discard;}
  return vec4<f32>(p,alpha);
 }
 if !covered(pixel.xy,i){discard;}
 return shade(p,normal,i,pixel.xy,1.0);
}
