@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let tile=vec2<u32>(id.x%32u,id.x/32u);
 let step=2.0/vec2<f32>(32,18);
 let lo=vec2<f32>(tile)*step-1.0;
 let hi=lo+step;
 let m=transpose(frame.view_projection);
 let axis=vec4<f32>(frame.light.xyz,-dot(frame.light.xyz,frame.camera.xyz));
 let t=vec2<f32>(f32(id.z),f32(id.z+1u))/f32(SLICES);
 let bounds=mix(vec2<f32>(frame.animation.w),vec2<f32>(frame.camera.w),t*t);
 let planes=array<vec4<f32>,6>(m[0]-lo.x*m[3],hi.x*m[3]-m[0],m[1]-lo.y*m[3],hi.y*m[3]-m[1],axis-vec4<f32>(0,0,0,bounds.x),vec4<f32>(0,0,0,bounds.y)-axis);
 var masks:array<u32,(LIGHT_COUNT+31u)/32u>;
 for(var j=0u;j<u32(frame.settings.w);j++){
  let source=frame.lights[4u*j];
  if source.w>0.0 && frame.animation.z>0.0{
   let color=frame.lights[4u*j+1u];
   let a=frame.lights[4u*j+2u];
   var d=0.0;
   for(var k=0u;k<6u;k++){
    let plane=planes[k];
    d=max(d,-dot(plane,vec4<f32>(source.xyz,1))/max(length(plane.xyz),1e-20));
   }
   if max(max(color.x,color.y),color.z)*color.w<frame.animation.z*(a.x+d*(a.y+d*a.z)){continue;}
  }
  masks[j/32u]|=1u<<(j%32u);
 }
 for(var word=0u;word<(LIGHT_COUNT+31u)/32u;word++){
  atomicStore(&frame.shadow[4u*SHADOW_SIZE*SHADOW_SIZE+(word*SLICES+id.z)*576u+id.x],masks[word]);
 }
}
