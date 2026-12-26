@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let k=id.x;
 write_environment(k);
 prepare_instance(k);
 if frame.config.w!=0u && k<8192u {
  for(var pixel=k;pixel<4u*u32(frame.cascade_filter.z)*u32(frame.cascade_filter.z);pixel+=8192u){
   atomicStore(&frame.shadow[pixel],bitcast<u32>(1.0));
  }
 }
}
