#version 430 core

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(rg16f, binding = 0) writeonly uniform image2D uOutput;

const float PI = 3.14159265359;
const uint SAMPLE_COUNT = 1024u;

vec2 hammersley(uint index)
{
    return vec2(
        float(index) / float(SAMPLE_COUNT),
        float(bitfieldReverse(index)) * 2.3283064365386963e-10
    );
}

vec3 importanceSampleGGX(vec2 Xi, float roughness)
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

    return vec3(
        cos(phi) * sinTheta,
        sin(phi) * sinTheta,
        cosTheta
    );
}

float geometrySchlickGGX(float NdotV, float roughness)
{
    float k = roughness * roughness * 0.5;

    return NdotV / max(
        NdotV * (1.0 - k) + k,
        1e-6
    );
}

vec2 integrateBRDF(float NdotV, float roughness)
{
    vec3 V = vec3(
        sqrt(max(1.0 - NdotV * NdotV, 0.0)),
        0.0,
        NdotV
    );

    float A = 0.0;
    float B = 0.0;

    for (uint i = 0u; i < SAMPLE_COUNT; ++i)
    {
        vec3 H = importanceSampleGGX(
            hammersley(i),
            roughness
        );

        vec3 L = normalize(
            2.0 * dot(V, H) * H - V
        );

        float NdotL = max(L.z, 0.0);
        float NdotH = max(H.z, 0.0);
        float VdotH = max(dot(V, H), 0.0);

        if (NdotL > 0.0)
        {
            float G =
                geometrySchlickGGX(NdotV, roughness)
                * geometrySchlickGGX(NdotL, roughness);

            float GVis = G * VdotH / max(
                NdotH * NdotV,
                1e-6
            );

            float Fc = pow(1.0 - VdotH, 5.0);

            A += (1.0 - Fc) * GVis;
            B += Fc * GVis;
        }
    }

    return vec2(A, B) / float(SAMPLE_COUNT);
}

void main()
{
    ivec2 id = ivec2(gl_GlobalInvocationID.xy);
    ivec2 size = imageSize(uOutput);

    if (any(greaterThanEqual(id, size)))
        return;

    vec2 uv = (vec2(id) + 0.5) / vec2(size);

    vec2 result = integrateBRDF(
        uv.x,
        uv.y
    );

    imageStore(
        uOutput,
        id,
        vec4(result, 0.0, 1.0)
    );
}