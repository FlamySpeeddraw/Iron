#version 430 core

layout(local_size_x = 256) in;

struct Instance
{
    vec4 position;
    vec4 color;
};

layout(std430, binding = 0) buffer InstanceBuffer
{
    Instance instances[];
};

uniform float uTime;
uniform uint uGridSize;
uniform uint uInstanceCount;

void main() {
    uint id = gl_GlobalInvocationID.x;

    if (id >= uInstanceCount) {
        return;
    }

    uint x = id % uGridSize;
    uint z = id / uGridSize;

    float center = float(uGridSize - 1u) * 0.5;

    float px = (float(x) - center) * 1.5;
    float pz = (float(z) - center) * 1.5;

    float phase =
        float(x) * 0.15 +
        float(z) * 0.15 +
        uTime;

    float height = sin(phase) * 3.0;

    instances[id].position = vec4(
        px,
        height,
        pz,
        1.0
    );

    instances[id].color = vec4(
        float(x) / float(uGridSize),
        0.5 + sin(phase) * 0.4,
        float(z) / float(uGridSize),
        1.0
    );
}