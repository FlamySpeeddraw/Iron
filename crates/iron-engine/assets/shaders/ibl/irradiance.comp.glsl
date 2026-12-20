#version 430 core

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(binding = 0) uniform samplerCube uEnvironment;

layout(rgba16f, binding = 0) writeonly uniform imageCube uOutput;

const float PI = 3.14159265359;
const uint SAMPLE_COUNT = 1024u;

vec3 faceDirection(vec2 uv, int face)
{
    if (face == 0) return normalize(vec3(1.0, -uv.y, -uv.x));
    if (face == 1) return normalize(vec3(-1.0, -uv.y, uv.x));
    if (face == 2) return normalize(vec3(uv.x, 1.0, uv.y));
    if (face == 3) return normalize(vec3(uv.x, -1.0, -uv.y));
    if (face == 4) return normalize(vec3(uv.x, -uv.y, 1.0));

    return normalize(vec3(-uv.x, -uv.y, -1.0));
}

float radicalInverse(uint bits)
{
    return float(bitfieldReverse(bits)) * 2.3283064365386963e-10;
}

vec2 hammersley(uint index)
{
    return vec2(
        float(index) / float(SAMPLE_COUNT),
        radicalInverse(index)
    );
}

void main()
{
    ivec3 id = ivec3(gl_GlobalInvocationID);
    ivec2 size = imageSize(uOutput);

    if (any(greaterThanEqual(id.xy, size)) || id.z >= 6)
        return;

    vec2 uv = (vec2(id.xy) + 0.5) / vec2(size);
    uv = uv * 2.0 - 1.0;

    vec3 N = faceDirection(uv, id.z);

    vec3 up = abs(N.y) < 0.999
        ? vec3(0.0, 1.0, 0.0)
        : vec3(1.0, 0.0, 0.0);

    vec3 T = normalize(cross(up, N));
    vec3 B = cross(N, T);

    vec3 irradiance = vec3(0.0);

    for (uint i = 0u; i < SAMPLE_COUNT; ++i)
    {
        vec2 Xi = hammersley(i);

        float phi = 2.0 * PI * Xi.x;
        float radius = sqrt(Xi.y);

        vec3 sampleDirection = vec3(
            radius * cos(phi),
            radius * sin(phi),
            sqrt(1.0 - Xi.y)
        );

        vec3 L = normalize(
            T * sampleDirection.x
            + B * sampleDirection.y
            + N * sampleDirection.z
        );

        irradiance += textureLod(
            uEnvironment,
            L,
            0.0
        ).rgb;
    }

    irradiance /= float(SAMPLE_COUNT);

    imageStore(
        uOutput,
        id,
        vec4(irradiance, 1.0)
    );
}