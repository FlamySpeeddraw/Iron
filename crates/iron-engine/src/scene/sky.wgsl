fn sky_color(uv:vec2<u32>)->vec3<f32>{
  let t=(f32(uv.y)+0.5)/64.0;
  let sky=mix(vec3<f32>(0.08,0.055,0.06),vec3<f32>(0.32,0.57,0.95),t);
  let strip=pow(max(0.0,cos(f32(uv.x)*0.147)),14.0)*smoothstep(0.45,0.8,t);
  return sky+strip;
}
