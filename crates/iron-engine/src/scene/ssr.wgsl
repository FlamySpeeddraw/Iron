@group(0) @binding(3) var radiance:texture_2d<f32>;

fn filtered_hit(q:vec2<i32>,g:vec4<f32>,roughness:f32,distance:f32)->vec3<f32>{
 let size=vec2<i32>(textureDimensions(radiance));
 let stride=i32(clamp(roughness*distance*1.5,1.0,6.0));
 var sum=textureLoad(radiance,q,0).rgb*4.0;
 var weight=4.0;
 for(var y=-1;y<=1;y++){
  for(var x=-1;x<=1;x++){
   if x==0 && y==0{continue;}
   let neighbor=q+stride*vec2<i32>(x,y);
   if any(neighbor<vec2<i32>(0)) || any(neighbor>=size){continue;}
   let other=textureLoad(gbuffer,neighbor,0);
   if other.w!=g.w{continue;}
   let w=select(1.0,2.0,x*y==0)*smoothstep(0.0,0.5,roughness);
   sum+=textureLoad(radiance,neighbor,0).rgb*w;
   weight+=w;
  }
 }
 return sum/weight;
}

fn trace(origin:vec3<f32>,direction:vec3<f32>,roughness:f32)->vec4<f32>{
 let size=vec2<f32>(textureDimensions(gbuffer));
 var low=0.0;
 var high=0.0;
 var refining=false;
 var hit=vec2<i32>(0);
 var gap=0.0;
 var refinements=0u;
 for(var j=1u;j<=53u;j++){
  let t=f32(j)/48.0;
  let travel=select(frame.reflection.x*t*t,(low+high)*0.5,refining);
  if !refining && j>48u{break;}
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
   if refinements==6u{break;}
  }
 }
 if !refining || gap>frame.reflection.y{return vec4<f32>(0);}
 let g=textureLoad(gbuffer,hit,0);
 if dot(normal_at(g),direction)>=0.0{return vec4<f32>(0);}
 let uv=(vec2<f32>(hit)+0.5)/size;
 let border=min(uv,1.0-uv);
 let confidence=smoothstep(0.0,0.08,min(border.x,border.y))*(1.0-smoothstep(0.75,1.0,high/frame.reflection.x));
 return vec4<f32>(filtered_hit(hit,g,roughness,high),confidence);
}

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let q=vec2<i32>(pos.xy);
 let hdr=textureLoad(radiance,q,0);
 let g=textureLoad(gbuffer,q,0);
 if g.w>=0.0 || frame.reflection.z==0.0 || frame.cascade_filter.y>0.0{return hdr;}
 let i=u32(-g.w)-1u;
 let p=position_at(g);
 let n=normal_at(g);
 let surface=project_decals(p,n,Surface(frame.data[6u*i+1u],frame.data[6u*i+2u].zw));
 let roughness=max(surface.properties.x,0.07);
 let v=select(normalize(frame.camera.xyz-p),-frame.light.xyz,frame.reflection.w>0.0);
 if roughness>=0.85 || dot(v,n)<=0.0{return hdr;}
 let ray=reflect(-v,n);
 let hit=trace(p+n*min(0.02,frame.reflection.y*0.1),ray,roughness);
 if hit.w==0.0{return hdr;}
 let f0=mix(vec3<f32>(0.04),surface.base.rgb,surface.base.a);
 var cosine=dot(n,v);
 if frame.light.w>=0.0{
  let h=v+normalize(frame.lights[4u*u32(frame.light.w)].xyz);
  cosine=dot(v,h)*inverseSqrt(max(dot(h,h),1e-12));
 }
 let fresnel=f0+(1.0-f0)*pow(clamp(1.0-cosine,0.0,1.0),5.0);
 let weight=hdr.a*frame.reflection.z*hit.w*(1.0-roughness)*(1.0-smoothstep(0.45,0.85,roughness));
 let color=hdr.rgb+(hit.rgb-sample_env(ray))*fresnel*weight;
 return vec4<f32>(max(color,vec3<f32>(0)),1.0);
}
