@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let k=id.x;
 if k<frame.config.x {
  let base=6u*k;
  let position=frame.data[base];
  let color=frame.data[base+1u];
  let result=animate(k,position.xyz,color.xyz,frame.animation);
  frame.data[base]=vec4<f32>(result[0],position.w);
  frame.data[base+1u]=vec4<f32>(result[1],color.w);
 }
 write_environment(k);
 prepare_instance(k);
}
