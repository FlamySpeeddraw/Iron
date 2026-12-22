fn basis(i:u32)->mat3x3<f32>{
 let j=6u*i+3u;
 return mat3x3<f32>(frame.data[j].xyz,frame.data[j+1u].xyz,frame.data[j+2u].xyz);
}
fn normal_world(n:vec3<f32>,i:u32)->vec3<f32>{
 let m=basis(i);
 let cofactors=mat3x3<f32>(cross(m[1],m[2]),cross(m[2],m[0]),cross(m[0],m[1]));
 return normalize(cofactors*n)*sign(dot(m[0],cofactors[0]));
}
fn geometry(i:u32)->vec4<f32>{return frame.data[i*6u+2u];}
fn vertex_offset(v:u32,i:u32)->u32{
 return frame.config.y*7u+(bitcast<u32>(geometry(i).x)+v)*2u;
}
fn world(v:u32,i:u32)->vec3<f32>{
 let model=frame.data[i*6u];
 return model.xyz+basis(i)*frame.data[vertex_offset(v,i)].xyz;
}
fn light_space(p:vec3<f32>)->vec3<f32>{
 let l=normalize(frame.light.xyz);
 let x=normalize(cross(select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(l.y)>0.98),l));
 let y=cross(l,x);
 return vec3<f32>(vec2<f32>(dot(p,x),dot(p,y))*16.0+128.0,0.5-dot(p,l)/32.0);
}
