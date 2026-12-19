#version 430 core

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aColor;

layout(std140) uniform CameraData
{
    mat4 uView;
    mat4 uProjection;
    mat4 uViewProjection;
    vec4 uCameraPosition;
};

struct Instance
{
    vec4 position;
    vec4 color;
};

layout(std430, binding = 0) readonly buffer InstanceBuffer
{
    Instance instances[];
};

out vec4 vColor;

void main() {
    Instance instance = instances[gl_InstanceID];

    vec3 position = aPosition + instance.position.xyz;

    vColor = vec4(aColor, 1.0) * instance.color;

    gl_Position = uViewProjection * vec4(position, 1.0);
}