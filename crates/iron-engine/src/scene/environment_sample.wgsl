fn sample_env(d:vec3<f32>)->vec3<f32>{
 let uv=vec2<f32>(atan2(d.z,d.x)*0.159155+0.5,d.y*0.5+0.5);
 let start=frame.config.y*7u+bitcast<u32>(frame.settings.z)*2u;
 if DATA_COUNT>start{
  let coord=vec2<u32>(clamp(vec2<f32>(uv.x,acos(clamp(d.y,-1.0,1.0))/3.141593)*vec2<f32>(128,64),vec2<f32>(0),vec2<f32>(127,63)));
  return frame.data[start+coord.y*128u+coord.x].rgb;
 }
 return sky_sample(vec2<i32>(uv*vec2<f32>(127,63)));
}
