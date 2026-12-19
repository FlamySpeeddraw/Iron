#version 330 core

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aColor;

layout(location = 4) in mat4 aInstanceModel;
layout(location = 8) in vec4 aInstanceColor;

layout(std140) uniform CameraData
{
    mat4 uView;
    mat4 uProjection;
    mat4 uViewProjection;
    vec4 uCameraPosition;
};

out vec4 vColor;

void main() {
    vColor = vec4(aColor, 1.0) * aInstanceColor;

    gl_Position = uViewProjection * aInstanceModel * vec4(aPosition, 1.0);
}