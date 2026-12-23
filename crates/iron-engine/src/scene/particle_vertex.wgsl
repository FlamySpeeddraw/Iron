@vertex
fn main(@builtin(vertex_index) v:u32,@builtin(instance_index) index:u32)->Output{
 if v<268435456u{return mesh_vertex(v,index);}
 let corners=array<vec2<f32>,6>(vec2<f32>(-1,-1),vec2<f32>(1,-1),vec2<f32>(1,1),vec2<f32>(-1,-1),vec2<f32>(1,1),vec2<f32>(-1,1));
 let uv=corners[v-268435456u];
 let slot=u32(frame.data[MESH_START-POOL+index].x);
 let base=PARTICLE_START+2u+2u*EMITTERS+4u*slot;
 let state=frame.data[base];
 let radius=frame.data[base+2u].w;
 let color=frame.data[base+3u];
 let clip=frame.view_projection*vec4<f32>(state.xyz,1);
 let rows=transpose(frame.view_projection);
 let scale=vec2<f32>(length(rows[0].xyz),length(rows[1].xyz));
 let fade=smoothstep(0.0,0.3,state.w/frame.data[base+1u].w);
 return Output(vec4<f32>(clip.xy+uv*radius*scale,0.5*(clip.z+clip.w),clip.w),color.rgb,vec3<f32>(uv,color.a*fade),0xffffffffu);
}
