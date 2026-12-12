#version 330 core

layout(location = 0) in vec3 aPosition;

layout(std140) uniform Scene
{
    vec4 uTransform;
    vec4 uColor;
};

uniform float uOffsetX;

out vec4 vColor;

void main() {
    vec2 position = aPosition.xy * uTransform.z;

    position += uTransform.xy;
    position.x += uOffsetX;

    gl_Position = vec4(position, aPosition.z, 1.0);

    vColor = uColor;
}