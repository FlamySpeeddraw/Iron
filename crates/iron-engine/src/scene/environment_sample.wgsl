fn env_texel(pixel:vec2<i32>)->vec3<f32>{
 // Wrap longitude, clamp latitude at the poles.
 let q=vec2<i32>((pixel.x+128)%128,clamp(pixel.y,0,63));
 if HAS_ENV{return frame.data[ENV_START+u32(q.y*128+q.x)].rgb;}
 return sky_sample(q);
}
fn sample_env(d:vec3<f32>)->vec3<f32>{
 let latitude=select(d.y*0.5+0.5,acos(clamp(d.y,-1.0,1.0))/3.141593,HAS_ENV);
 let p=vec2<f32>(atan2(d.z,d.x)*0.159155+0.5,latitude)*vec2<f32>(128,64)-0.5;
 let q=vec2<i32>(floor(p));
 let f=fract(p);
 let a=mix(env_texel(q),env_texel(q+vec2<i32>(1,0)),f.x);
 let b=mix(env_texel(q+vec2<i32>(0,1)),env_texel(q+vec2<i32>(1,1)),f.x);
 return mix(a,b,f.y);
}
