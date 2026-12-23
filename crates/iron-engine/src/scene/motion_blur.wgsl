@group(0) @binding(2) var velocity:texture_2d<f32>;
@group(0) @binding(3) var resolved:texture_2d<f32>;

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let q=vec2<i32>(pos.xy);
 let center=textureLoad(resolved,q,0);
 let params=frame.data[frame.config.y*7u+5u];
 let vector=textureLoad(velocity,q,0);
 let motion=(vector.xy-params.xy)*params.z;
 let speed=length(motion);
 if vector.z<=0.0 || speed<1.0{return center;}
 let span=motion*min(1.0,32.0/speed);
 let count=i32(ceil(min(speed,16.0)*0.5));
 let size=vec2<f32>(textureDimensions(resolved));
 var sum=center.rgb;
 var total=1.0;
 for(var j=-count;j<=count;j++){
  if j==0{continue;}
  let uv=pos.xy+span*(0.5*f32(j)/f32(count));
  if any(uv<vec2<f32>(0)) || any(uv>=size){continue;}
  let other=textureLoad(resolved,vec2<i32>(uv),0);
  if other.a<=0.0{continue;}
  let difference=abs(other.a-center.a)/max(center.a,0.001);
  let weight=1.0-smoothstep(0.02,0.1,difference);
  sum+=other.rgb*weight;
  total+=weight;
 }
 return vec4<f32>(sum/total,center.a);
}
