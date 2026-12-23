@group(0) @binding(2) var gbuffer:texture_2d<f32>;
fn position_at(g:vec4<f32>)->vec3<f32>{
 let i=u32(-g.w)-1u;
 let v=u32(g.z)*3u;
 return world(v,i)*g.x+world(v+1u,i)*g.y+world(v+2u,i)*(1.0-g.x-g.y);
}
fn normal_at(g:vec4<f32>)->vec3<f32>{
 let i=u32(-g.w)-1u;
 let first=u32(g.z)*3u;
 let weights=vec3<f32>(g.xy,1.0-g.x-g.y);
 var normal=vec3<f32>(0);
 for(var j=0u;j<3u;j++){
  normal+=weights[j]*normal_world(frame.data[vertex_offset(first+j,i)+1u].xyz,i);
 }
 return normalize(normal);
}
