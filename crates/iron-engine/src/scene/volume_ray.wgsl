struct VolumeRay{
 origin:vec3<f32>,
 direction:vec3<f32>,
}
fn volume_ray(pixel:vec2<f32>)->VolumeRay{
 let ndc=(pixel/vec2<f32>(textureDimensions(gbuffer))-0.5)*vec2<f32>(2,-2);
 let rows=transpose(frame.view_projection);
 let x=rows[0]-ndc.x*rows[3];
 let y=rows[1]-ndc.y*rows[3];
 let eye=frame.camera.xyz;
 if frame.reflection.w>0.0{
  let h=vec4<f32>(eye,1);
  let origin=eye-x.xyz*dot(x,h)/dot(x.xyz,x.xyz)-y.xyz*dot(y,h)/dot(y.xyz,y.xyz);
  return VolumeRay(origin,frame.light.xyz);
 }
 let axis=normalize(cross(x.xyz,y.xyz));
 return VolumeRay(eye,axis*sign(dot(axis,frame.light.xyz)));
}
