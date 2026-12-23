@group(0) @binding(2) var velocity:texture_2d<f32>;
@group(0) @binding(3) var current:texture_2d<f32>;
@group(0) @binding(4) var history:texture_2d<f32>;

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let q=vec2<i32>(pos.xy);
 let vector=textureLoad(velocity,q,0);
 let color=textureLoad(current,q,0).rgb;
 let fresh=vec4<f32>(color,vector.w);
 if vector.z<=0.0 || frame.data[frame.config.y*7u+5u].w==0.0{return fresh;}
 let size=vec2<i32>(textureDimensions(current));
 let motion=vector.xy;
 let prev=pos.xy-motion;
 if any(prev<vec2<f32>(0)) || any(prev>=vec2<f32>(size)){return fresh;}
 let expected=vector.z;
 let origin=vec2<i32>(floor(prev-0.5));
 let blend=fract(prev-0.5);
 var sum=vec3<f32>(0);
 var total=0.0;
 for(var y=0;y<2;y++){
  for(var x=0;x<2;x++){
   let at=origin+vec2<i32>(x,y);
   if any(at<vec2<i32>(0)) || any(at>=size){continue;}
   let sample_color=textureLoad(history,at,0);
   if sample_color.a<=0.0 || abs(sample_color.a-expected)>max(0.01,expected*0.015){continue;}
   let w=select(1.0-blend.x,blend.x,x==1)*select(1.0-blend.y,blend.y,y==1);
   total+=w;
   sum+=w*sample_color.rgb;
  }
 }
 if total<0.05{return fresh;}
 var lo=color;
 var hi=color;
 for(var y=-1;y<=1;y++){
  for(var x=-1;x<=1;x++){
   let c=textureLoad(current,clamp(q+vec2<i32>(x,y),vec2<i32>(0),size-1),0).rgb;
   lo=min(lo,c);
   hi=max(hi,c);
  }
 }
 let past=clamp(sum/total,lo,hi);
 let change=length(past-color)/(0.1+length(color)+length(past));
 let weight=0.9*total*(1.0-0.8*change)/(1.0+0.07*length(motion));
 return vec4<f32>(mix(color,past,weight),fresh.a);
}
