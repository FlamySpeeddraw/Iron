@group(0) @binding(3) var radiance:texture_2d<f32>;

struct ScreenHit{
 pixel:vec2<i32>,
 travel:f32,
 confidence:f32,
}
fn trace(origin:vec3<f32>,direction:vec3<f32>,distance:f32,thickness:f32,steps:u32,refine:u32)->ScreenHit{
 let size=vec2<f32>(textureDimensions(gbuffer));
 var low=0.0;
 var high=0.0;
 var refining=false;
 var hit=vec2<i32>(0);
 var gap=0.0;
 var refinements=0u;
 for(var j=1u;j<=steps+refine;j++){
  let t=f32(j)/f32(steps);
  let travel=select(distance*t*t,(low+high)*0.5,refining);
  if !refining && j>steps{break;}
  let point=origin+direction*travel;
  let clip=frame.view_projection*vec4<f32>(point,1.0);
  if clip.w<=0.0 || any(abs(clip.xyz)>=vec3<f32>(clip.w)){break;}
  let uv=clip.xy/clip.w*vec2<f32>(0.5,-0.5)+0.5;
  let q=min(vec2<i32>(uv*size),vec2<i32>(size)-1);
  let sample_g=textureLoad(gbuffer,q,0);
  var behind=false;
  if sample_g.w<0.0{
   let delta=dot(point-position_at(sample_g),frame.light.xyz);
   if delta>=0.0{
    behind=true;
    high=travel;
    hit=q;
    gap=delta;
    refining=true;
   }
  }
  if !behind{low=travel;}
  if refining{
   refinements++;
   if refinements>refine{break;}
  }
 }
 if !refining || gap>thickness{return ScreenHit(vec2<i32>(0),0.0,0.0);}
 let g=textureLoad(gbuffer,hit,0);
 if dot(normal_at(g),direction)>=0.0{return ScreenHit(vec2<i32>(0),0.0,0.0);}
 let uv=(vec2<f32>(hit)+0.5)/size;
 let border=min(uv,1.0-uv);
 let confidence=smoothstep(0.0,0.08,min(border.x,border.y))*(1.0-smoothstep(0.75,1.0,high/distance));
 return ScreenHit(hit,high,confidence);
}

fn surface_fresnel(surface:Surface,n:vec3<f32>,v:vec3<f32>)->vec3<f32>{
 let f0=mix(vec3<f32>(0.04),surface.base.rgb,surface.base.a);
 var cosine=dot(n,v);
 if frame.light.w>=0.0{
  let h=v+normalize(frame.lights[4u*u32(frame.light.w)].xyz);
  cosine=dot(v,h)*inverseSqrt(max(dot(h,h),1e-12));
 }
 let fresnel=f0+(1.0-f0)*pow(clamp(1.0-cosine,0.0,1.0),5.0);
 return fresnel;
}
