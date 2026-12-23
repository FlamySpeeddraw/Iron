@group(0) @binding(1) var environment:texture_storage_2d<rgba8unorm,write>;
fn write_environment(k:u32){
 if k<8192u{
  let uv=vec2<u32>(k%128u,k/128u);
  textureStore(environment,vec2<i32>(uv),vec4<f32>(sky_color(uv),1.0));
 }
}
