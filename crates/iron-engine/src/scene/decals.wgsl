struct Surface {
 base:vec4<f32>,
 properties:vec2<f32>,
}
fn project_decals(p:vec3<f32>,n:vec3<f32>,initial:Surface)->Surface{
 var result=initial;
 for(var j=0u;j<u32(frame.surface_settings.x);j++){
  let offset=j*5u;
  let center=frame.decals[offset];
  let axis=frame.decals[offset+1u];
  let delta=p-center.xyz;
  if dot(n,axis.xyz)<=0.0 || abs(dot(delta,axis.xyz))>axis.w{continue;}
  let tangent=frame.decals[offset+2u];
  let params=frame.decals[offset+4u];
  let uv=vec2<f32>(dot(delta,tangent.xyz)/tangent.w,dot(delta,cross(axis.xyz,tangent.xyz))/params.z);
  if any(abs(uv)>vec2<f32>(1.0)){continue;}
  let radius2=dot(uv,uv);
  if (params.w>0.0 && radius2>1.0) || (params.w==2.0 && radius2<0.64){continue;}
  result.base=mix(result.base,frame.decals[offset+3u],center.w);
  result.properties=mix(result.properties,params.xy,center.w);
 }
 return result;
}
