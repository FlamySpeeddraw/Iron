#version 430 core

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(binding = 0) uniform samplerCube uEnvironment;

layout(rgba16f, binding = 0) writeonly uniform imageCube uOutput;

uniform float uRoughness;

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

vec2 hammersley(uint index)
{
    return vec2(
        float(index) / float(SAMPLE_COUNT),
        float(bitfieldReverse(index)) * 2.3283064365386963e-10
    );
}

vec3 importanceSampleGGX(vec2 Xi, vec3 N, float roughness)
{
    float a = roughness * roughness;

    float phi = 2.0 * PI * Xi.x;

    float cosTheta = sqrt(
        (1.0 - Xi.y)
        / (1.0 + (a * a - 1.0) * Xi.y)
    );

    float sinTheta = sqrt(
        max(1.0 - cosTheta * cosTheta, 0.0)
    );

    vec3 H = vec3(
        cos(phi) * sinTheta,
        sin(phi) * sinTheta,
        cosTheta
    );

    vec3 up = abs(N.z) < 0.999
        ? vec3(0.0, 0.0, 1.0)
        : vec3(1.0, 0.0, 0.0);

    vec3 T = normalize(cross(up, N));
    vec3 B = cross(N, T);

    return normalize(
        T * H.x + B * H.y + N * H.z
    );
}

float distributionGGX(float NdotH, float roughness)
{
    float a = roughness * roughness;
    float a2 = a * a;

    float denominator =
        NdotH * NdotH * (a2 - 1.0) + 1.0;

    return a2 / max(
        PI * denominator * denominator,
        1e-12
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
    vec3 V = N;

    if (uRoughness <= 0.0)
    {
        imageStore(
            uOutput,
            id,
            vec4(textureLod(uEnvironment, N, 0.0).rgb, 1.0)
        );

        return;
    }

    vec3 color = vec3(0.0);
    float totalWeight = 0.0;

    float resolution = float(
        textureSize(uEnvironment, 0).x
    );

    float texelSolidAngle =
        4.0 * PI / (6.0 * resolution * resolution);

    for (uint i = 0u; i < SAMPLE_COUNT; ++i)
    {
        vec3 H = importanceSampleGGX(
            hammersley(i),
            N,
            uRoughness
        );

        vec3 L = normalize(
            2.0 * dot(V, H) * H - V
        );

        float NdotL = max(dot(N, L), 0.0);

        if (NdotL > 0.0)
        {
            float NdotH = max(dot(N, H), 0.0);
            float HdotV = max(dot(H, V), 0.0);

            float D = distributionGGX(
                NdotH,
                uRoughness
            );

            float pdf = max(
                D * NdotH / max(4.0 * HdotV, 1e-6),
                1e-6
            );

            float sampleSolidAngle =
                1.0 / (float(SAMPLE_COUNT) * pdf);

            float lod = max(
                0.5 * log2(sampleSolidAngle / texelSolidAngle),
                0.0
            );

            color += textureLod(
                uEnvironment,
                L,
                lod
            ).rgb * NdotL;

            totalWeight += NdotL;
        }
    }

    color /= max(totalWeight, 1e-6);

    imageStore(
        uOutput,
        id,
        vec4(color, 1.0)
    );
}