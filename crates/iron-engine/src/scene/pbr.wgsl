fn sample_env(d:vec3<f32>)->vec3<f32>{
 let uv=vec2<f32>(atan2(d.z,d.x)*0.159155+0.5,d.y*0.5+0.5);
 let start=frame.config.y*7u+bitcast<u32>(frame.settings.z)*2u;
 if DATA_COUNT>start{
  let coord=vec2<u32>(clamp(vec2<f32>(uv.x,acos(clamp(d.y,-1.0,1.0))/3.141593)*vec2<f32>(128,64),vec2<f32>(0),vec2<f32>(127,63)));
  return frame.data[start+coord.y*128u+coord.x].rgb;
 }
 return sky_sample(vec2<i32>(uv*vec2<f32>(127,63)));
}
fn cascade_visibility(level:u32,p:vec3<f32>,n:vec3<f32>)->f32{
 let s=light_space(p+n*frame.cascade_texel[level]*frame.cascade_view.w,level);
 let radius=i32(frame.cascade_filter.x);
 if s.z<=0.0 || s.z>=1.0 || any(s.xy<vec2<f32>(f32(radius))) || any(s.xy>=vec2<f32>(f32(SHADOW_SIZE)-f32(radius))){return 1.0;}
 let receiver=bitcast<u32>(max(s.z-frame.cascade_bias[level],0.0));
 var visible=0.0;
 for(var y=-radius;y<=radius;y++){
  for(var x=-radius;x<=radius;x++){
   let pixel=vec2<u32>(vec2<i32>(s.xy)+vec2<i32>(x,y));
   let depth=frame.shadow[(level*SHADOW_SIZE+pixel.y)*SHADOW_SIZE+pixel.x];
   visible+=select(0.0,1.0,receiver<=depth);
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
fn smith(x:f32,k:f32)->f32{return x/(x*(1.0-k)+k);}
fn shade(p:vec3<f32>,normal:vec3<f32>,i:u32,pixel:vec2<f32>,ambient:f32)->vec4<f32>{
 let n=normalize(normal);
 let v=normalize(frame.camera.xyz-p);
 let surface=project_decals(p,n,Surface(frame.data[6u*i+1u],frame.data[6u*i+2u].zw));
 let base=surface.base;
 let r=max(surface.properties.x,0.07);
 let nv=max(dot(n,v),0.0001);
 let a2=r*r*r*r;
 let f0=mix(vec3<f32>(0.04),base.rgb,base.a);
 let k=(r+1.0)*(r+1.0)/8.0;
 let view_mask=smith(nv,k);
 var env_f=f0+(1.0-f0)*pow(clamp(1.0-nv,0.0,1.0),5.0);
 var direct=vec3<f32>(0.0);
 var word=0u;
 var mask=light_mask(pixel,p,word);
 loop{
  if mask==0u{
   word++;
   if word*32u>=u32(frame.settings.w){break;}
   mask=light_mask(pixel,p,word);
   continue;
  }
  let j=word*32u+firstTrailingBit(mask);
  if j>=u32(frame.settings.w){break;}
  mask=mask&(mask-1u);
  let offset=4u*j;
  let source=frame.lights[offset];
  let color=frame.lights[offset+1u];
  var l=source.xyz;
  var power=color.w;
  if source.w>0.0{
   let delta=source.xyz-p;
   let distance=length(delta);
   if distance<0.00001{continue;}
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
  let half_sum=l+v;
  let h=half_sum*inverseSqrt(max(dot(half_sum,half_sum),1e-12));
  let f=f0+(1.0-f0)*pow(clamp(1.0-dot(v,h),0.0,1.0),5.0);
  let primary=f32(j)==frame.light.w;
  if primary{env_f=f;}
  let nl=max(dot(n,l),0.0);
  if nl<=0.0 || power<=0.0{continue;}
  let nh=max(dot(n,h),0.0);
  let d=nh*nh*(a2-1.0)+1.0;
  let distribution=a2/(3.141593*d*d);
  let spec=f*distribution*smith(nl,k)*view_mask/max(4.0*nl*nv,0.0001);
  let diffuse=(1.0-f)*base.rgb*(1.0-base.a);
  var shadow=1.0;
  if primary{shadow=visibility(p,n);}
  direct+=(diffuse/3.141593+spec)*color.rgb*power*nl*shadow;
 }
 let diffuse=(1.0-env_f)*base.rgb*(1.0-base.a);
 let indirect=diffuse*sample_env(n)*0.32+env_f*mix(sample_env(reflect(-v,n)),sample_env(n),r);
 var result=indirect*ambient+direct+base.rgb*surface.properties.y;
 if frame.config.w!=0u && frame.cascade_filter.y>0.0 {
  let depth=dot(p-frame.camera.xyz,frame.cascade_view.xyz);
  let palette=array<vec3<f32>,4>(vec3<f32>(0.12,0.87,0.65),vec3<f32>(0.18,0.48,1.0),vec3<f32>(1.0,0.55,0.09),vec3<f32>(0.94,0.14,0.49));
  for(var level=0u;level<4u;level++){
   if depth<frame.cascade_end[level] {
    result=mix(result,palette[level],0.35);
    break;
   }
  }
 }
 return vec4<f32>(result,1.0);
}
