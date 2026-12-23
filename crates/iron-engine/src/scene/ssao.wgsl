@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let params=frame.surface_settings.yzw;
 let g=textureLoad(gbuffer,vec2<i32>(pos.xy),0);
 if g.w>=0.0 || params.z==0.0{return vec4<f32>(0,0,0,1);}
 let p=position_at(g);
 let n=normal_at(g);
 let size=vec2<f32>(textureDimensions(gbuffer));
 let m=transpose(frame.view_projection);
 let clip_w=dot(m[3],vec4<f32>(p,1));
 let radius=min(size.y,params.x*0.5*size.y*length(m[1].xyz)/max(clip_w,0.00001));
 let angle=6.2831853*fract(52.9829189*fract(dot(pos.xy,vec2<f32>(0.06711056,0.00583715))));
 var occlusion=0.0;
 for(var j=0u;j<16u;j++){
  let a=angle+f32(j)*2.399963;
  let uv=pos.xy+vec2<f32>(cos(a),sin(a))*radius*((f32(j)+0.5)/16.0);
  if any(uv<vec2<f32>(0)) || any(uv>=size){continue;}
  let sample_g=textureLoad(gbuffer,vec2<i32>(uv),0);
  if sample_g.w>=0.0{continue;}
  let delta=position_at(sample_g)-p;
  let d=length(delta);
  if d<0.00001 || d>=params.x{continue;}
  let cosine=max(dot(n,delta)/d-params.y,0.0);
  occlusion+=cosine*(1.0-smoothstep(0.0,params.x,d));
 }
 let visibility=clamp(1.0-params.z*occlusion/16.0,0.0,1.0);
 return vec4<f32>(n*0.5+0.5,visibility);
}
