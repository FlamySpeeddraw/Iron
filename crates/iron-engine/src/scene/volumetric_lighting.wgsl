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
 if params.x==0.0{return surface;}
 let ray=volume_ray(pos.xy);
 let g=textureLoad(gbuffer,pixel,0);
 var distance=params.z;
 if g.w<0.0{
  distance=clamp(dot(position_at(g)-ray.origin,ray.direction),0.0,params.z);
 }
 let stride=distance/32.0;
 let transmission=exp(-params.x*stride);
 let jitter=fract(params.w+52.9829189*fract(dot(pos.xy,vec2<f32>(0.06711056,0.00583715))));
 var transmittance=1.0;
 var scatter=vec3<f32>(0);
 for(var k=0u;k<32u;k++){
  let p=ray.origin+ray.direction*((f32(k)+jitter)*stride);
  var incoming=vec3<f32>(0);
  for(var j=0u;j<u32(frame.settings.w);j++){
   let light=sample_light(j,p);
   if light.w<=0.0{continue;}
   var shadow=1.0;
   if f32(j)==frame.light.w{shadow=visibility(p,vec3<f32>(0));}
   let phase=phase_function(dot(light.xyz,ray.direction),params.y);
   incoming+=frame.lights[j*4u+1u].rgb*(light.w*phase*shadow);
  }
  scatter+=incoming*(transmittance*(1.0-transmission));
  transmittance*=transmission;
  if transmittance<0.0001{break;}
 }
 return vec4<f32>(min(scatter+surface.rgb*transmittance,vec3<f32>(65504)),surface.a);
}
