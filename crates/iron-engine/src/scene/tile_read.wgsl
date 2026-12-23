fn light_mask(pixel:vec2<f32>,p:vec3<f32>,word:u32)->u32{
 let tile=min(vec2<u32>(pixel/frame.animation.xy*vec2<f32>(32,18)),vec2<u32>(31,17));
 let depth=dot(frame.light.xyz,p-frame.camera.xyz);
 let t=clamp((depth-frame.animation.w)/(frame.camera.w-frame.animation.w),0.0,1.0);
 let slice=min(u32(sqrt(t)*f32(SLICES)),SLICES-1u);
 return frame.shadow[4u*SHADOW_SIZE*SHADOW_SIZE+(word*SLICES+slice)*576u+tile.y*32u+tile.x];
}
fn covered(pixel:vec2<f32>,i:u32)->bool{
 let noise=fract(52.9829189*fract(dot(pixel,vec2<f32>(0.06711056,0.00583715))+f32(i%256u)*0.618034));
 return noise<frame.data[6u*i+4u].w;
}
