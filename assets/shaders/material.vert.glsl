#version 330 core

layout(location = 0) in vec3 aPosition;

uniform vec2 uOffset;
uniform float uScale;
uniform float uAspectRatio;

void main() {
    vec2 position = aPosition.xy * uScale;

    position += uOffset;
    position.x /= uAspectRatio;

    gl_Position = vec4(position, aPosition.z, 1.0);
}