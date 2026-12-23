@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id:vec3<u32>){
 let tile=vec2<u32>(id.x%32u,id.x/32u);
 let step=2.0/vec2<f32>(32,18);
 let lo=vec2<f32>(tile)*step-1.0;
 let hi=lo+step;
 let m=transpose(frame.view_projection);
 let planes=array<vec4<f32>,6>(m[0]-lo.x*m[3],hi.x*m[3]-m[0],m[1]-lo.y*m[3],hi.y*m[3]-m[1],m[3]+m[2],m[3]-m[2]);
 var mask=0u;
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
  mask|=1u<<j;
 }
 atomicStore(&frame.shadow[4u*SHADOW_SIZE*SHADOW_SIZE+id.x],mask);
}
