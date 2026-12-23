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
 return shade(position_at(g),normal_at(g),i,pos.xy,visibility_at(vec2<i32>(pos.xy)));
}
