fn cascade_visibility(level:u32,p:vec3<f32>,n:vec3<f32>)->f32{
 let s=light_space(p+n*frame.cascade_texel[level]*frame.cascade_view.w,level);
 let radius=i32(frame.cascade_filter.x);
 let size=u32(frame.cascade_filter.z);
 let base=vec2<i32>(floor(s.xy-0.5));
 if s.z<=0.0 || s.z>=1.0 || any(base<vec2<i32>(radius)) || any(base+radius+1>=vec2<i32>(i32(size))){return 1.0;}
 let receiver=bitcast<u32>(max(s.z-frame.cascade_bias[level],0.0));
 // Interpolate adjacent PCF windows by weighting only their outer taps.
 let fraction=fract(s.xy-0.5);
 var visible=0.0;
 for(var y=-radius;y<=radius+1;y++){
  for(var x=-radius;x<=radius+1;x++){
   let offset=vec2<i32>(x,y);
   let pixel=vec2<u32>(base+offset);
   let depth=frame.shadow[(level*size+pixel.y)*size+pixel.x];
   let w=clamp(vec2<f32>(f32(radius+1))-abs(vec2<f32>(offset)-fraction),vec2<f32>(0),vec2<f32>(1));
   visible+=select(0.0,w.x*w.y,receiver<=depth);
  }
 }
 let side=2*radius+1;
 return visible/f32(side*side);
}
fn visibility(p:vec3<f32>,n:vec3<f32>)->f32{
 if frame.config.w==0u{return 1.0;}
 let distance=dot(p-frame.camera.xyz,frame.cascade_view.xyz);
 for(var level=0u;level<4u;level++){
  let end=frame.cascade_end[level];
  if distance>=end {continue;}
  let current=cascade_visibility(level,p,n);
  let start=frame.cascade_blend[level];
  if distance<=start {return current;}
  var next=1.0;
  if level<3u {next=cascade_visibility(level+1u,p,n);}
  return mix(current,next,smoothstep(start,end,distance));
 }
 return 1.0;
}
fn sample_light(j:u32,p:vec3<f32>)->vec4<f32>{
  let offset=4u*j;
  let source=frame.lights[offset];

  var l=source.xyz;
  var power=frame.lights[offset+1u].w;
  if source.w>0.0{
   let delta=source.xyz-p;
   let distance=length(delta);
   if distance<0.00001{return vec4<f32>(0);}
   l=delta/distance;
   let falloff=frame.lights[offset+2u];
   power/=falloff.x+distance*(falloff.y+distance*falloff.z);
   if source.w==2.0{
    let cone=frame.lights[offset+3u];
    power*=smoothstep(cone.w,falloff.w,dot(-l,normalize(cone.xyz)));
   }
  }else{
   l=normalize(l);
  }
  return vec4<f32>(l,power);
}
