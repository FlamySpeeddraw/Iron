
#version 450
layout(vertices=3) out;
layout(location=0) in vec4 positions[];
layout(location=1) in vec4 normals[];
layout(location=0) out vec4 points[];
layout(location=1) out vec4 axes[];
layout(set=0,binding=0,std430) readonly buffer Frame {
 mat4 vp;
 vec4 viewport;
 vec4 displacement;
 vec4 data[];
} frame;
float level(vec3 a,vec3 b){
 vec4 p=frame.vp*vec4(a,1);
 vec4 q=frame.vp*vec4(b,1);
 if(min(p.w,q.w)<=0.001) return frame.viewport.w;
 vec2 edge=(p.xy/p.w-q.xy/q.w)*frame.viewport.xy*0.5;
 return clamp(ceil(length(edge)/frame.viewport.z),1.0,frame.viewport.w);
}
void main(){
 points[gl_InvocationID]=positions[gl_InvocationID];
 axes[gl_InvocationID]=normals[gl_InvocationID];
 if(gl_InvocationID==0){
  float a=level(positions[1].xyz,positions[2].xyz);
  float b=level(positions[2].xyz,positions[0].xyz);
  float c=level(positions[0].xyz,positions[1].xyz);
  gl_TessLevelOuter[0]=a;
  gl_TessLevelOuter[1]=b;
  gl_TessLevelOuter[2]=c;
  gl_TessLevelInner[0]=max(a,max(b,c));
 }
}
