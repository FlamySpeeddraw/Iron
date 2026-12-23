@group(0) @binding(3) var ao:texture_2d<f32>;
fn visibility_at(pixel:vec2<i32>)->f32{
 if frame.surface_settings.w==0.0{return 1.0;}
 let center=textureLoad(ao,pixel,0);
 let p=position_at(textureLoad(gbuffer,pixel,0));
 let n=center.xyz*2.0-1.0;
 var sum=4.0*center.w;
 var total=4.0;
 for(var y=-1;y<=1;y++){
  for(var x=-1;x<=1;x++){
   if x==0 && y==0{continue;}
   let q=pixel+vec2<i32>(x,y);
   if any(q<vec2<i32>(0)) || any(q>=vec2<i32>(textureDimensions(ao))){continue;}
   let g=textureLoad(gbuffer,q,0);
   if g.w>=0.0{continue;}
   let value=textureLoad(ao,q,0);
   let alignment=smoothstep(0.75,1.0,dot(n,value.xyz*2.0-1.0));
   let distance=length(position_at(g)-p)/frame.surface_settings.y;
   let weight=alignment*(1.0-smoothstep(0.0,0.25,distance))*select(1.0,2.0,x*y==0);
   sum+=weight*value.w;
   total+=weight;
  }
 }
 return sum/total;
}
