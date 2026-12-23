@group(0) @binding(2) var gbuffer:texture_2d<f32>;
fn sky_sample(coord:vec2<i32>)->vec3<f32>{
 return round(clamp(sky_color(vec2<u32>(coord)),vec3<f32>(0),vec3<f32>(1))*255.0)/255.0;
}
@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let g=textureLoad(gbuffer,vec2<i32>(pos.xy),0);
 if g.w>=0.0{return g;}
 let i=u32(-g.w)-1u;
 let first=u32(g.z)*3u;
 if i>=frame.config.y || first>=bitcast<u32>(geometry(i).y){return g;}
 let weights=vec3<f32>(g.xy,1.0-g.x-g.y);
 var p=vec3<f32>(0);
 var normal=vec3<f32>(0);
 for(var j=0u;j<3u;j++){
  let v=first+j;
  p+=weights[j]*world(v,i);
  normal+=weights[j]*normal_world(frame.data[vertex_offset(v,i)+1u].xyz,i);
 }
 return shade(p,normal,i,pos.xy);
}
