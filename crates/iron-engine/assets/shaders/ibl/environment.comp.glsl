#version 430 core

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(binding = 0) uniform sampler2D uEnvironment;

layout(rgba16f, binding = 0) writeonly uniform imageCube uOutput;

const float PI = 3.14159265359;

vec3 faceDirection(vec2 uv, int face)
{
    if (face == 0) return normalize(vec3(1.0, -uv.y, -uv.x));
    if (face == 1) return normalize(vec3(-1.0, -uv.y, uv.x));
    if (face == 2) return normalize(vec3(uv.x, 1.0, uv.y));
    if (face == 3) return normalize(vec3(uv.x, -1.0, -uv.y));
    if (face == 4) return normalize(vec3(uv.x, -uv.y, 1.0));

    return normalize(vec3(-uv.x, -uv.y, -1.0));
}

void main()
{
    ivec3 id = ivec3(gl_GlobalInvocationID);

    ivec2 size = imageSize(uOutput);

    if (any(greaterThanEqual(id.xy, size)) || id.z >= 6)
        return;

    vec2 uv = (vec2(id.xy) + 0.5) / vec2(size);
    uv = uv * 2.0 - 1.0;

    vec3 direction = faceDirection(uv, id.z);

    vec2 sampleUv = vec2(
        atan(direction.z, direction.x) / (2.0 * PI) + 0.5,
        asin(clamp(direction.y, -1.0, 1.0)) / PI + 0.5
    );

    vec3 color = textureLod(
        uEnvironment,
        sampleUv,
        0.0
    ).rgb;

    imageStore(
        uOutput,
        id,
        vec4(color, 1.0)
    );
}