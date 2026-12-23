
@fragment
fn main(@location(0) world:vec3<f32>,@location(1) height:f32)->@location(0) vec4<f32>{
 let n=normalize(cross(dpdx(world),dpdy(world)));
 let light=0.25+0.75*abs(dot(n,normalize(vec3<f32>(-0.42,0.82,0.4))));
 let color=mix(vec3<f32>(0.06,0.36,0.42),vec3<f32>(0.98,0.78,0.34),clamp(height*0.45,0.0,1.0));
 return vec4<f32>(color*light,1.0);
}
