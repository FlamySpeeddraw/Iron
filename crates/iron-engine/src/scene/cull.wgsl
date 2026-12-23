fn prepare_instance(k:u32){
 if k<bitcast<u32>(frame.settings.z) && (frame.config.z==1u || (frame.config.z==3u && frame.data[6u*k+3u].w==0.0)){
  let m=frame.data[6u*k];
  let planes=transpose(frame.view_projection);
  let center=vec4<f32>(m.xyz,1.0);
  let radius=m.w;
  var inside=true;
  for(var axis=0u;axis<3u;axis++){
   let a=planes[3]+planes[axis];
   let b=planes[3]-planes[axis];
   inside=inside && dot(a,center)>=-radius*length(a.xyz) && dot(b,center)>=-radius*length(b.xyz);
  }
  if inside{
   let slot=atomicAdd(&frame.instance_count,1u);
   if slot>=frame.config.y{return;} frame.data[6u*frame.config.y+slot]=vec4<f32>(bitcast<f32>(k),0,0,0);
  }
 }
}
