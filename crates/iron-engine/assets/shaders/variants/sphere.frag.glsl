#version 430 core
#include "palette.glsl"
#include "lighting.glsl"

in vec2 vTexCoord;
out vec4 color;
uniform float time;
uniform float aspect;

void main() {
    vec2 p = (vTexCoord * 2.0 - 1.0) * vec2(max(aspect,1.0),max(1.0/aspect,1.0));
    float d = length(p);
    vec3 background = vec3(0.006,0.009,0.019) + pigment * 0.036 * exp(-2.2 * d * d);
    vec3 normal = normalize(vec3(p, sqrt(max(0.0,0.64 - d*d))));
    vec3 light = normalize(vec3(sin(time)*1.3,0.8,0.6+cos(time)*0.45));
    float edge = smoothstep(0.8 - fwidth(d),0.8 + fwidth(d),d);
    color = vec4(pow(mix(shade(normal,light),background,edge),vec3(1.0/2.2)),1.0);
}
