struct Output{
 @builtin(position) clip:vec4<f32>,
 @location(0) weights:vec2<f32>,
 @location(1) @interpolate(flat) triangle:u32,
 @location(2) @interpolate(flat) index:u32,
}
@vertex
fn main(@builtin(vertex_index) v:u32,@builtin(instance_index) index:u32)->Output{
 var i=index;
 if frame.config.z!=0u {i=bitcast<u32>(frame.data[select(frame.config.y,frame.config.x,frame.config.z==2u)*6u+index].x);}
 if v>=bitcast<u32>(geometry(i).y){
  return Output(vec4<f32>(0,0,-1,1),vec2<f32>(0),0u,i);
 }
 let pos=world(v,i);
 let p=frame.view_projection*vec4<f32>(pos,1.0);
 let corner=v%3u;
 let weights=vec2<f32>(f32(corner==0u),f32(corner==1u));
 return Output(vec4<f32>(p.xy,0.5*(p.z+p.w),p.w),weights,v/3u,i);
}
