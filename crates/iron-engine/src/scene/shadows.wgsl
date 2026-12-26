fn shadow_point(v:u32,i:u32)->vec3<f32>{
 if NATIVE_INDEX{return world(index_at(v),i);}
 return world(v,i);
}
fn edge(a:vec2<f32>,b:vec2<f32>)->f32{return a.x*b.y-a.y*b.x;}
fn raster(i:u32,level:u32,a:vec3<f32>,b:vec3<f32>,c:vec3<f32>){
 let area=edge(b.xy-a.xy,c.xy-a.xy);
 if abs(area)<0.00001{return;}
 let lo=vec2<i32>(max(min(a.xy,min(b.xy,c.xy)),vec2<f32>(0)));
 let hi=vec2<i32>(min(max(a.xy,max(b.xy,c.xy)),vec2<f32>(f32(u32(frame.cascade_filter.z)-1u))));
 for(var y=lo.y;y<=hi.y;y++){
  for(var x=lo.x;x<=hi.x;x++){
   let p=vec2<f32>(f32(x),f32(y))+0.5;
   let u=edge(b.xy-p,c.xy-p)/area;
   let v=edge(c.xy-p,a.xy-p)/area;
   let w=1.0-u-v;
   let z=u*a.z+v*b.z+w*c.z;
   if min(u,min(v,w))>=0.0 && z>=0.0 && z<=1.0{
    if TILED && fract(52.9829189*fract(dot(p,vec2<f32>(0.06711056,0.00583715))+f32(i%256u)*0.618034))>=frame.data[6u*i+4u].w{continue;}
    atomicMin(&frame.shadow[(level*u32(frame.cascade_filter.z)+u32(y))*u32(frame.cascade_filter.z)+u32(x)],bitcast<u32>(z));
   }
  }
 }
}
@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let k=id.x;
 if frame.config.w==0u {return;}
 let tris=frame.vertex_count/3u;
 let i=k/tris;
 if i>=bitcast<u32>(frame.settings.z) {return;}
 let v=(k%tris)*3u;
 if v>=bitcast<u32>(geometry(i).y){return;}
 let a=shadow_point(v,i);
 let b=shadow_point(v+1u,i);
 let c=shadow_point(v+2u,i);
 for(var level=0u;level<4u;level++){
  raster(i,level,light_space(a,level),light_space(b,level),light_space(c,level));
 }
}
