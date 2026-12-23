@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let pixel=vec2<i32>(pos.xy);
 let hdr=textureLoad(radiance,pixel,0);
 let g=textureLoad(gbuffer,pixel,0);
 let params=frame.indirect;
 if g.w>=0.0 || params.z==0.0 || hdr.a<=0.0 || frame.cascade_filter.y>0.0{return vec4<f32>(0);}
 let i=u32(-g.w)-1u;
 let p=position_at(g);
 let n=normal_at(g);
 let surface=project_decals(p,n,Surface(frame.data[6u*i+1u],frame.data[6u*i+2u].zw));
 let v=normalize(frame.camera.xyz-p);
 let diffuse=(1.0-surface_fresnel(surface,n,v))*surface.base.rgb*(1.0-surface.base.a);
 if all(diffuse<=vec3<f32>(0)){return vec4<f32>(0);}
 let axis=select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(n.y)>0.9);
 let tangent=normalize(cross(axis,n));
 let bitangent=cross(n,tangent);
 var seed=u32(pixel.x)+u32(pixel.y)*65537u;
 seed=(seed^(seed>>16u))*0x7feb352du;
 seed=(seed^(seed>>15u))*0x846ca68bu;
 seed^=seed>>16u;
 let rotation=6.2831853*fract(frame.volume.w+f32(seed&65535u)/65536.0);
 let offset=fract(3.0*frame.volume.w+f32(seed>>16u)/65536.0);
 let fallback=sample_env(n)*0.32;
 var correction=vec3<f32>(0);
 for(var j=0u;j<u32(params.w);j++){
  let t=(f32(j)+offset)/params.w;
  let phi=rotation+2.39996323*f32(j);
  let ray=n*sqrt(1.0-t)+sqrt(t)*(tangent*cos(phi)+bitangent*sin(phi));
  let hit=trace(p+n*min(0.02,params.y*0.1),ray,params.x,params.y,10u,3u);
  if hit.confidence<=0.0{continue;}
  let incoming=textureLoad(radiance,hit.pixel,0).rgb;
  correction+=(incoming-fallback)*hit.confidence;
 }
 let result=diffuse*correction*(hdr.a*params.z/params.w);
 return vec4<f32>(clamp(result,vec3<f32>(-65504),vec3<f32>(65504)),min(length(p-frame.camera.xyz),65504.0));
}
