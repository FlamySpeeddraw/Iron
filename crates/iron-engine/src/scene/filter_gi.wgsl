@group(0) @binding(2) var indirect:texture_2d<f32>;
@group(0) @binding(3) var lighting:texture_2d<f32>;

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let pixel=vec2<i32>(pos.xy);
 let hdr=textureLoad(lighting,pixel,0);
 let center=textureLoad(indirect,pixel,0);
 if center.a<=0.0{return hdr;}
 let size=vec2<i32>(textureDimensions(indirect));
 var sum=vec3<f32>(0);
 var total=0.0;
 for(var y=-2;y<=2;y++){
  for(var x=-2;x<=2;x++){
   let q=clamp(pixel+vec2<i32>(x,y),vec2<i32>(0),size-1);
   let tap=textureLoad(indirect,q,0);
   if tap.a<=0.0{continue;}
   let depth=abs(tap.a-center.a)/max(0.01,center.a);
   let difference=textureLoad(lighting,q,0).rgb-hdr.rgb;
   let spatial=exp(-0.2*f32(x*x+y*y));
   let w=spatial*(1.0-smoothstep(0.005,0.04,depth))/(1.0+20.0*dot(difference,difference));
   sum+=tap.rgb*w;
   total+=w;
  }
 }
 return vec4<f32>(clamp(hdr.rgb+sum/total,vec3<f32>(0),vec3<f32>(65504)),hdr.a);
}
