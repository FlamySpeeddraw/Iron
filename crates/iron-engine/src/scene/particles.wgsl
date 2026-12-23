const STATE:u32=PARTICLE_START+2u+2u*EMITTERS;
var<workgroup> keys:array<vec2<u32>,POOL>;
fn random(seed:u32)->f32{
 var x=seed;
 x=(x^(x>>16u))*0x7feb352du;
 x=(x^(x>>15u))*0x846ca68bu;
 return f32(x^(x>>16u))/4294967296.0;
}
fn emit(dt:f32,count:u32){
 var cursor=0u;
 var seed=bitcast<u32>(frame.data[PARTICLE_START+1u].x);
 for(var j=0u;j<EMITTERS;j++){
  let accumulator=PARTICLE_START+2u+2u*j;
  if j>=count{
   frame.data[accumulator]=vec4<f32>(0);
   continue;
  }
  let e=7u*frame.config.y+1u+6u*j;
  let identity=frame.data[e+5u];
  let same=all(bitcast<vec4<u32>>(identity)==bitcast<vec4<u32>>(frame.data[accumulator+1u]));
  let carry=select(0.0,frame.data[accumulator].x,same);
  let source=frame.data[e];
  let amount=carry+source.w*dt;
  frame.data[accumulator]=vec4<f32>(fract(amount),0,0,0);
  frame.data[accumulator+1u]=identity;
  let velocity=frame.data[e+1u];
  let force=frame.data[e+2u];
  for(var k=0u;k<u32(min(amount,f32(POOL)));k++){
   let age=(fract(amount)+f32(k))/max(source.w,1e-20);
   if age>=velocity.w{break;}
   while cursor<POOL && frame.data[STATE+cursor*4u].w>0.0{cursor++;}
   if cursor>=POOL{break;}
   let base=STATE+cursor*4u;
   cursor++;
   seed+=3u;
   let jitter=vec3<f32>(random(seed),random(seed+1u),random(seed+2u))*2.0-1.0;
   let speed=velocity.xyz+jitter*frame.data[e+4u].x;
   frame.data[base]=vec4<f32>(source.xyz+age*(speed+0.5*age*force.xyz),velocity.w-age);
   frame.data[base+1u]=vec4<f32>(speed+age*force.xyz,velocity.w);
   frame.data[base+2u]=force;
   frame.data[base+3u]=frame.data[e+3u];
  }
 }
 frame.data[PARTICLE_START+1u]=vec4<f32>(bitcast<f32>(seed),0,0,0);
}
@compute @workgroup_size(128)
fn main(@builtin(local_invocation_index) lane:u32){
 let params=frame.data[7u*frame.config.y];
 let dt=params.x;
 for(var i=lane;i<POOL;i+=128u){
  let base=STATE+4u*i;
  let state=frame.data[base];
  if state.w<=0.0{continue;}
  let v=frame.data[base+1u];
  let a=frame.data[base+2u].xyz;
  frame.data[base]=vec4<f32>(state.xyz+dt*(v.xyz+0.5*dt*a),max(state.w-dt,0.0));
  frame.data[base+1u]=vec4<f32>(v.xyz+dt*a,v.w);
 }
 storageBarrier();
 if lane==0u{emit(dt,u32(params.y));}
 storageBarrier();
 for(var i=lane;i<POOL;i+=128u){
  let state=frame.data[STATE+4u*i];
  let clip=frame.view_projection*vec4<f32>(state.xyz,1);
  var key=0u;
  if state.w>0.0 && clip.w>0.0 && abs(clip.z)<=clip.w{
   key=bitcast<u32>(max(0.0,1.0+clip.z/clip.w))+1u;
  }
  keys[i]=vec2<u32>(key,i);
 }
 workgroupBarrier();
 for(var width=2u;width<=POOL;width*=2u){
  for(var step=width/2u;step>0u;step/=2u){
   for(var i=lane;i<POOL;i+=128u){
    let j=i^step;
    if i<j{
     let a=keys[i];
     let b=keys[j];
     let less=a.x<b.x || (a.x==b.x && a.y>b.y);
     if less==((i&width)==0u){keys[i]=b;keys[j]=a;}
    }
   }
   workgroupBarrier();
  }
 }
 for(var i=lane;i<POOL;i+=128u){
  if keys[i].x!=0u{frame.data[MESH_START-POOL+i]=vec4<f32>(f32(keys[i].y),0,0,0);}
  if (i==0u || keys[i-1u].x!=0u) && keys[i].x==0u{
   frame.data[PARTICLE_START]=bitcast<vec4<f32>>(vec4<u32>(6u,i,268435456u,0u));
  }
 }
 if lane==0u && keys[POOL-1u].x!=0u{
  frame.data[PARTICLE_START]=bitcast<vec4<f32>>(vec4<u32>(6u,POOL,268435456u,0u));
 }
}
