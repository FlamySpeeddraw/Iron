fn sky_sample(coord:vec2<i32>)->vec3<f32>{
 return round(clamp(sky_color(vec2<u32>(coord)),vec3<f32>(0),vec3<f32>(1))*255.0)/255.0;
}
