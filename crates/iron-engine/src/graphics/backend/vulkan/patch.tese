
#version 450
layout(triangles,equal_spacing,ccw) in;
layout(location=0) in vec4 points[];
layout(location=1) in vec4 axes[];
layout(location=0) out vec3 world;
layout(location=1) out float height;
layout(set=0,binding=0,std430) readonly buffer Frame {
 mat4 vp;
 vec4 viewport;
 vec4 displacement;
 vec4 data[];
} frame;
float texel(uvec2 p){
 uint i=p.y*floatBitsToUint(frame.displacement.x)+p.x;
 return frame.data[floatBitsToUint(frame.displacement.z)+i/4u][i%4u];
}
float sampleHeight(vec2 uv){
 uvec2 limit=floatBitsToUint(frame.displacement.xy)-1u;
 vec2 coord=clamp(uv,vec2(0),vec2(1))*vec2(limit);
 uvec2 a=uvec2(coord);
 uvec2 b=min(a+1u,limit);
 vec2 f=fract(coord);
 return mix(mix(texel(a),texel(uvec2(b.x,a.y)),f.x),mix(texel(uvec2(a.x,b.y)),texel(b),f.x),f.y);
}
void main(){
 vec4 p=points[0]*gl_TessCoord.x+points[1]*gl_TessCoord.y+points[2]*gl_TessCoord.z;
 vec4 n=axes[0]*gl_TessCoord.x+axes[1]*gl_TessCoord.y+axes[2]*gl_TessCoord.z;
 height=sampleHeight(vec2(p.w,n.w))*frame.displacement.w;
 vec3 axis=dot(n.xyz,n.xyz)>1e-12?normalize(n.xyz):axes[0].xyz;
 world=p.xyz+axis*height;
 vec4 clip=frame.vp*vec4(world,1);
 gl_Position=vec4(clip.x,-clip.y,0.5*(clip.z+clip.w),clip.w);
}
