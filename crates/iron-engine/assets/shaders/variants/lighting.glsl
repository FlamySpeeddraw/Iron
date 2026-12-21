#include "palette.glsl"

vec3 shade(vec3 n, vec3 light) {
    vec3 surface = pigment;
#if BANDS
    float latitude = dot(n, normalize(vec3(0.35, 0.9, 0.2)));
    float band = smoothstep(0.35, 0.45, cos(latitude * 29.0));
    surface = mix(surface, vec3(0.96, 0.84, 0.57), band);
#endif
    float diffuse = max(dot(n, light), 0.0);
    float specular = pow(max(dot(n, normalize(light + vec3(0,0,1))), 0.0), 96.0);
    float rim = pow(1.0 - n.z, 3.0);
    return surface * (0.055 + 0.94 * diffuse) + vec3(specular) + rim * vec3(0.23,0.28,0.38);
}
