fn previous_position(g:vec4<f32>,base:u32)->vec3<f32>{
 let i=u32(-g.w)-1u;
 let v=u32(g.z)*3u;
 let weights=vec3<f32>(g.xy,1.0-g.x-g.y);
 var local=vec3<f32>(0);
 for(var j=0u;j<3u;j++){
  local+=weights[j]*frame.data[vertex_offset(v+j,i)].xyz;
 }
 let axes=mat3x3<f32>(frame.data[base+3u].xyz,frame.data[base+4u].xyz,frame.data[base+5u].xyz);
 return frame.data[base].xyz+axes*local;
}

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let q=vec2<i32>(pos.xy);
 let g=textureLoad(gbuffer,q,0);

 var p:vec3<f32>;
 if g.w>=0.0{
  if frame.volume.x==0.0 && frame.fog_info.x==0.0{return vec4<f32>(0);}
  let ray=volume_ray(pos.xy);
  p=ray.origin+ray.direction*frame.volume.z;
 }else{p=position_at(g);}
 let depth=length(p-frame.camera.xyz);
 let fresh=vec4<f32>(0,0,0,min(depth,65504.0));
 let start=frame.config.y*7u;
 let camera=frame.data[start+4u];
 if camera.w==0.0{return fresh;}
 var old=p;
 if g.w<0.0{
 let i=u32(-g.w)-1u;
 let base=start+6u+6u*i;
 if any(bitcast<vec2<u32>>(frame.data[base+2u].xy)!=bitcast<vec2<u32>>(geometry(i).xy)){return fresh;}
 old=previous_position(g,base);
 }
 let vp=mat4x4<f32>(frame.data[start],frame.data[start+1u],frame.data[start+2u],frame.data[start+3u]);
 let clip=vp*vec4<f32>(old,1);
 if clip.w<=0.0 || abs(clip.z)>=clip.w{return fresh;}
 let size=vec2<i32>(textureDimensions(gbuffer));
 let prev=(clip.xy/clip.w*vec2<f32>(0.5,-0.5)+0.5)*vec2<f32>(size);
 let motion=pos.xy-prev;
 let expected=length(old-camera.xyz);
 return vec4<f32>(clamp(motion,vec2<f32>(-65504),vec2<f32>(65504)),min(expected,65504.0),fresh.w);
}
