@group(0) @binding(1) var environment:texture_storage_2d<rgba8unorm,write>;
fn edge(a:vec2<f32>,b:vec2<f32>)->f32{return a.x*b.y-a.y*b.x;}
fn raster(a:vec3<f32>,b:vec3<f32>,c:vec3<f32>){
 let area=edge(b.xy-a.xy,c.xy-a.xy);
 if abs(area)<0.00001{return;}
 let lo=vec2<i32>(max(min(a.xy,min(b.xy,c.xy)),vec2<f32>(0)));
 let hi=vec2<i32>(min(max(a.xy,max(b.xy,c.xy)),vec2<f32>(255)));
 for(var y=lo.y;y<=hi.y;y++){
  for(var x=lo.x;x<=hi.x;x++){
   let p=vec2<f32>(f32(x),f32(y))+0.5;
   let u=edge(b.xy-p,c.xy-p)/area;
   let v=edge(c.xy-p,a.xy-p)/area;
   let w=1.0-u-v;
   let z=u*a.z+v*b.z+w*c.z;
   if min(u,min(v,w))>=0.0 && z>=0.0 && z<=1.0{
    atomicMin(&frame.shadow[y*256+x],bitcast<u32>(z));
   }
  }
 }
}
fn prepare_instance(k:u32){
 if k<8192u{
  let uv=vec2<u32>(k%128u,k/128u);
  let t=(f32(uv.y)+0.5)/64.0;
  let sky=mix(vec3<f32>(0.08,0.055,0.06),vec3<f32>(0.32,0.57,0.95),t);
  let strip=pow(max(0.0,cos(f32(uv.x)*0.147)),14.0)*smoothstep(0.45,0.8,t);
  textureStore(environment,vec2<i32>(uv),vec4<f32>(sky+strip,1.0));
 }
 if k<frame.config.x && (frame.config.z==1u || (frame.config.z==3u && frame.data[6u*k+3u].w==0.0)){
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
 let tris=frame.vertex_count/3u;
 let i=k/tris;
 if frame.config.w!=0u && i<frame.config.x{
  let v=(k%tris)*3u;
  if v>=bitcast<u32>(geometry(i).y){return;}
  raster(light_space(world(v,i)),light_space(world(v+1u,i)),light_space(world(v+2u,i)));
 }
}
