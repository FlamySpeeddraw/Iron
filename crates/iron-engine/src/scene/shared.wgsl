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
fn index_at(corner:u32)->u32{
 if INDEX_BITS==0u{return corner;}
 let word=select(corner,corner/2u,INDEX_BITS==16u);
 let value=bitcast<u32>(frame.data[INDEX_START+word/4u][word%4u]);
 if INDEX_BITS==16u{return (value>>((corner%2u)*16u))&65535u;}
 return value;
}
fn vertex_offset(v:u32,i:u32)->u32{
 if NATIVE_INDEX{return MESH_START+v*2u;}
 return MESH_START+index_at(bitcast<u32>(geometry(i).x)+v)*2u;
}
fn bone_matrix(row:u32)->mat4x4<f32>{
 return mat4x4<f32>(frame.data[row],frame.data[row+1u],frame.data[row+2u],frame.data[row+3u]);
}
fn skin_matrix(address:u32,history:u32)->mat4x4<f32>{
 let joints=bitcast<vec4<u32>>(frame.data[address])+vec4<u32>(history);
 let weights=frame.data[address+1u];
 return bone_matrix(joints.x)*weights.x+bone_matrix(joints.y)*weights.y+bone_matrix(joints.z)*weights.z+bone_matrix(joints.w)*weights.w;
}
fn morph_value(value:vec3<f32>,start:u32,channel:u32,history:u32)->vec3<f32>{
 if start==0u{return value;}
 let count=bitcast<u32>(frame.data[start].w);
 let base=bitcast<u32>(frame.data[start+1u].w)+history;
 var result=value;
 for(var j=0u;j<count;j++){
  let weight=frame.data[base+j/4u][j%4u];
  result+=weight*frame.data[start+2u*j+channel].xyz;
 }
 return result;
}
fn local_position(v:u32,i:u32,history:u32)->vec3<f32>{
 let row=vertex_offset(v,i);
 let vertex=frame.data[row];
 var p=vertex.xyz;
 if MORPH_ROWS!=0u{p=morph_value(p,bitcast<u32>(vertex.w),0u,history);}
 if SKIN_ROWS!=0u{
  let address=bitcast<u32>(frame.data[row+1u].w);
  if address!=0u{return (skin_matrix(address,history)*vec4<f32>(p,1.0)).xyz;}
 }
 return p;
}
fn vertex_normal(v:u32,i:u32)->vec3<f32>{
 let row=vertex_offset(v,i);
 let normal=frame.data[row+1u];
 let address=bitcast<u32>(normal.w);
 var n=normal.xyz;
 if MORPH_ROWS!=0u{
  let candidate=morph_value(n,bitcast<u32>(frame.data[row].w),1u,0u);
  if dot(candidate,candidate)>1e-20{n=candidate;}
 }
 if SKIN_ROWS!=0u && address!=0u{
  let m=skin_matrix(address,0u);
  let a=m[0].xyz;
  let b=m[1].xyz;
  let c=m[2].xyz;
  let cof=mat3x3<f32>(cross(b,c),cross(c,a),cross(a,b));
  let rotated=cof*n;
  if dot(rotated,rotated)>1e-20{return normal_world(rotated*select(1.0,-1.0,dot(a,cof[0])<0.0),i);}
 }
 return normal_world(n,i);
}
fn world(v:u32,i:u32)->vec3<f32>{
 let model=frame.data[i*6u];
 return model.xyz+basis(i)*local_position(v,i,0u);
}
fn light_space(p:vec3<f32>,level:u32)->vec3<f32>{
 let s=frame.cascade_matrix[level]*vec4<f32>(p,1.0);
 return vec3<f32>(s.xy*frame.cascade_filter.z,s.z);
}
