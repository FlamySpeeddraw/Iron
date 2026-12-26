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
 let hit=trace(p+n*min(0.02,frame.reflection.y*0.1),ray,frame.reflection.x,frame.reflection.y,u32(frame.lens.z),7u);
 if hit.confidence==0.0{return hdr;}
 let fresnel=surface_fresnel(surface,n,v);
 let reflected=filtered_hit(hit.pixel,textureLoad(gbuffer,hit.pixel,0),roughness,hit.travel);
 let weight=hdr.a*frame.reflection.z*hit.confidence*(1.0-roughness)*(1.0-smoothstep(0.45,0.85,roughness));
 let color=hdr.rgb+(reflected-sample_env(ray))*fresnel*weight;
 return vec4<f32>(max(color,vec3<f32>(0)),1.0);
}
