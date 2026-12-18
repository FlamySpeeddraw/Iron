#version 330 core

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aColor;

layout(std140) uniform CameraData
{
    mat4 uView;
    mat4 uProjection;
    mat4 uViewProjection;
    vec4 uCameraPosition;
};

uniform mat4 uModel;

out vec3 vColor;

void main() {
    vColor = aColor;

    gl_Position = uViewProjection * uModel * vec4(aPosition, 1.0);
}