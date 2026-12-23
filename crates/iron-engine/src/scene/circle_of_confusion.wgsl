@group(0) @binding(3) var hdr:texture_2d<f32>;

@fragment
fn main(@builtin(position) pos:vec4<f32>)->@location(0) vec4<f32>{
 let q=vec2<i32>(pos.xy);
 let color=textureLoad(hdr,q,0).rgb;
 let g=textureLoad(gbuffer,q,0);
 if frame.lens.y==0.0{return vec4<f32>(color,0);}
 let focus=frame.lens.x;
 let scale=0.25*f32(textureDimensions(hdr).y)*length(transpose(frame.view_projection)[1].xyz);
 var defocus=1.0;
 if g.w<0.0{
  let depth=dot(position_at(g)-frame.camera.xyz,frame.light.xyz);
  if frame.reflection.w>0.0{
   defocus=(depth-focus)/focus;
  }else{
   defocus=(depth-focus)/max(depth,0.00001)/focus;
  }
 }else if frame.reflection.w==0.0{
  defocus=1.0/focus;
 }
 let radius=clamp(defocus*frame.lens.y*scale,-16.0,16.0);
 return vec4<f32>(color,radius);
}
