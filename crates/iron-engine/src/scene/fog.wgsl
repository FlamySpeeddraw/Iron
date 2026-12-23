fn fog_interval(ray:VolumeRay,offset:u32,limit:f32)->vec2<f32>{
 let shape=frame.fog[offset];
 let extent=frame.fog[offset+1u].xyz;
 let local=ray.origin-shape.xyz;
 if shape.w==0.0{
  let axis=dot(local,ray.direction);
  let lateral=cross(local,ray.direction);
  let square=extent.x*extent.x-dot(lateral,lateral);
  if square<=0.0{return vec2<f32>(0);}
  let half_length=sqrt(square);
  return clamp(vec2<f32>(-axis-half_length,-axis+half_length),vec2<f32>(0),vec2<f32>(limit));
 }
 var lo=0.0;
 var hi=limit;
 for(var j=0u;j<3u;j++){
  let d=ray.direction[j];
  if abs(d)<1e-8{
   if abs(local[j])>extent[j]{return vec2<f32>(0);}
  }else{
   let a=(-extent[j]-local[j])/d;
   let b=(extent[j]-local[j])/d;
   lo=max(lo,min(a,b));
   hi=min(hi,max(a,b));
  }
 }
 return vec2<f32>(lo,hi);
}
