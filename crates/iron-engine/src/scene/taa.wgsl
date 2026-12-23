@group(0) @binding(3) var current:texture_2d<f32>;
@group(0) @binding(4) var history:texture_2d<f32>;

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
 let color=textureLoad(current,q,0).rgb;
 if g.w>=0.0{return vec4<f32>(color,0);}
 let p=position_at(g);
 let depth=length(p-frame.camera.xyz);
 let fresh=vec4<f32>(color,min(depth,65504.0));
 let start=frame.config.y*7u;
 let camera=frame.data[start+4u];
 if camera.w==0.0{return fresh;}
 let i=u32(-g.w)-1u;
 let base=start+5u+6u*i;
 if any(bitcast<vec2<u32>>(frame.data[base+2u].xy)!=bitcast<vec2<u32>>(geometry(i).xy)){return fresh;}
 let old=previous_position(g,base);
 let vp=mat4x4<f32>(frame.data[start],frame.data[start+1u],frame.data[start+2u],frame.data[start+3u]);
 let clip=vp*vec4<f32>(old,1);
 if clip.w<=0.0 || any(abs(clip.xyz)>=vec3<f32>(clip.w)){return fresh;}
 let size=vec2<i32>(textureDimensions(current));
 let prev=(clip.xy/clip.w*vec2<f32>(0.5,-0.5)+0.5)*vec2<f32>(size);
 let motion=pos.xy-prev;
 let expected=length(old-camera.xyz);
 let origin=vec2<i32>(floor(prev-0.5));
 let blend=fract(prev-0.5);
 var sum=vec3<f32>(0);
 var total=0.0;
 for(var y=0;y<2;y++){
  for(var x=0;x<2;x++){
   let at=origin+vec2<i32>(x,y);
   if any(at<vec2<i32>(0)) || any(at>=size){continue;}
   let sample_color=textureLoad(history,at,0);
   if sample_color.a<=0.0 || abs(sample_color.a-expected)>max(0.01,expected*0.015){continue;}
   let w=select(1.0-blend.x,blend.x,x==1)*select(1.0-blend.y,blend.y,y==1);
   total+=w;
   sum+=w*sample_color.rgb;
  }
 }
 if total<0.05{return fresh;}
 var lo=color;
 var hi=color;
 for(var y=-1;y<=1;y++){
  for(var x=-1;x<=1;x++){
   let c=textureLoad(current,clamp(q+vec2<i32>(x,y),vec2<i32>(0),size-1),0).rgb;
   lo=min(lo,c);
   hi=max(hi,c);
  }
 }
 let past=clamp(sum/total,lo,hi);
 let change=length(past-color)/(0.1+length(color)+length(past));
 let weight=0.9*total*(1.0-0.8*change)/(1.0+0.07*length(motion));
 return vec4<f32>(mix(color,past,weight),fresh.a);
}
