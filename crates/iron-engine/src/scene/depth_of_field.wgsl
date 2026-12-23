@group(0) @binding(2) var source:texture_2d<f32>;

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let center=textureLoad(source,vec2<i32>(pos.xy),0);
 if frame.lens.y==0.0{return vec4<f32>(center.rgb,1);}
 let size=vec2<f32>(textureDimensions(source));
 let radius=abs(center.a);
 var sum=center.rgb;
 var total=1.0;
 var foreground=vec3<f32>(0);
 var coverage=0.0;
 for(var j=0u;j<32u;j++){
  let angle=f32(j)*2.39996323;
  let dir=vec2<f32>(cos(angle),sin(angle));
  let distance=sqrt((f32(j)+0.5)/32.0);
  let uv=pos.xy+dir*(radius*distance);
  if radius>0.5 && all(uv>=vec2<f32>(0)) && all(uv<size){
   let tap=textureLoad(source,vec2<i32>(uv),0);
   let same_side=select(tap.a>=0.0,tap.a<0.0,center.a<0.0);
   if same_side{
    let w=smoothstep(-0.5,0.5,abs(tap.a)-radius*distance);
    sum+=w*tap.rgb;
    total+=w;
   }
  }
  let offset=(f32(j)+0.5)*0.5;
  let near_uv=pos.xy+dir*offset;
  if all(near_uv>=vec2<f32>(0)) && all(near_uv<size){
   let tap=textureLoad(source,vec2<i32>(near_uv),0);
   if tap.a<min(center.a-0.5,-0.5){
    let w=smoothstep(-0.5,0.5,-tap.a-offset)*32.0*offset/max(tap.a*tap.a,1.0);
    foreground+=tap.rgb*w;
    coverage+=w;
   }
  }
 }
 let filtered=mix(center.rgb,sum/total,smoothstep(0.5,1.5,radius));
 let color=mix(filtered,foreground/max(coverage,0.00001),clamp(coverage/32.0,0.0,1.0));
 return vec4<f32>(color,1);
}
