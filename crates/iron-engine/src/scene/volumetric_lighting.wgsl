@group(0) @binding(3) var hdr:texture_2d<f32>;

fn phase_function(cosine:f32,g:f32)->f32{
 let d=max(1.0+g*g-2.0*g*clamp(cosine,-1.0,1.0),0.000001);
 return (1.0-g*g)/(12.5663706*d*sqrt(d));
}

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let pixel=vec2<i32>(pos.xy);
 let surface=textureLoad(hdr,pixel,0);
 let params=frame.volume;
 if params.x==0.0 && frame.fog_info.x==0.0{return surface;}
 let ray=volume_ray(pos.xy);
 let g=textureLoad(gbuffer,pixel,0);
 var distance=params.z;
 if g.w<0.0{
  distance=clamp(dot(position_at(g)-ray.origin,ray.direction),0.0,params.z);
 }
 var intervals:array<vec2<f32>,FOG_COUNT>;
 var offsets:array<u32,FOG_COUNT>;
 var count=0u;
 var start=select(distance,0.0,params.x>0.0);
 var end=select(0.0,distance,params.x>0.0);
 for(var i=0u;i<u32(frame.fog_info.x);i++){
  let span=fog_interval(ray,4u*i,distance);
  if span.y<=span.x{continue;}
  intervals[count]=span;
  offsets[count]=4u*i;
  count++;
  start=min(start,span.x);
  end=max(end,span.y);
 }
 if end<=start{return surface;}
 let stride=(end-start)/32.0;
 let jitter=fract(params.w+52.9829189*fract(dot(pos.xy,vec2<f32>(0.06711056,0.00583715))));
 var transmittance=vec3<f32>(1);
 var scatter=vec3<f32>(0);
 for(var k=0u;k<32u;k++){
  let lo=start+f32(k)*stride;
  let hi=lo+stride;
  var scattering=vec3<f32>(params.x*stride);
  var absorption=vec3<f32>(0);
  var first=select(hi,lo,params.x>0.0);
  var last=select(lo,hi,params.x>0.0);
  for(var i=0u;i<count;i++){
   let a=max(lo,intervals[i].x);
   let b=min(hi,intervals[i].y);
   if b<=a{continue;}
   first=min(first,a);
   last=max(last,b);
   scattering+=frame.fog[offsets[i]+2u].xyz*(b-a);
   absorption+=frame.fog[offsets[i]+3u].xyz*(b-a);
  }
  if last<=first{continue;}
  let optical_depth=scattering+absorption;
  let transmission=exp(-optical_depth);
  let albedo=scattering/max(optical_depth,vec3<f32>(1e-30));
  let p=ray.origin+ray.direction*mix(first,last,jitter);
  var incoming=vec3<f32>(0);
  if any(scattering>vec3<f32>(0)){
  for(var j=0u;j<u32(frame.settings.w);j++){
   let light=sample_light(j,p);
   if light.w<=0.0{continue;}
   var shadow=1.0;
   if f32(j)==frame.light.w{shadow=visibility(p,vec3<f32>(0));}
   let phase=phase_function(dot(light.xyz,ray.direction),params.y);
   incoming+=frame.lights[j*4u+1u].rgb*(light.w*phase*shadow);
  }
  }
  scatter+=incoming*albedo*(transmittance*(1.0-transmission));
  transmittance*=transmission;
  if all(transmittance<vec3<f32>(0.0001)){break;}
 }
 return vec4<f32>(min(scatter+surface.rgb*transmittance,vec3<f32>(65504)),surface.a);
}
