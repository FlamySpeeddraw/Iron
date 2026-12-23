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
  let light=sample_light(j,p);
  let l=light.xyz;
  let power=light.w;
  let color=frame.lights[4u*j+1u];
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
 return vec4<f32>(result,ambient);
}
