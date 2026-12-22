@group(0) @binding(2) var hdr:texture_2d<f32>;
@group(0) @binding(0) var<storage,read> params:array<vec4<f32>>;
@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let coord=vec2<i32>(pos.xy);
 let settings=params[4];
 var color=textureLoad(hdr,coord,0).rgb;
 if settings.y>0.0{
  var glow=vec3<f32>(0.0);
  let limit=vec2<i32>(textureDimensions(hdr))-1;
  for(var y=-3;y<=3;y++){
   for(var x=-3;x<=3;x++){
    let q=clamp(coord+vec2<i32>(x,y)*3,vec2<i32>(0),limit);
    let sample_color=textureLoad(hdr,q,0).rgb;
    glow+=max(sample_color-1.0,vec3<f32>(0))*exp(-0.25*f32(x*x+y*y));
   }
  }
  color+=glow*settings.y/12.28;
 }
 let x=color*settings.x;
 let mapped=clamp((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14),vec3<f32>(0),vec3<f32>(1));
 return vec4<f32>(pow(mapped,vec3<f32>(1.0/2.2)),1.0);
}
