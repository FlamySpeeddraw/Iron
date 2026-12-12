#version 330 core

layout(location = 0) in vec3 aPosition;

uniform float uScale;

void main() {
    gl_Position = vec4(aPosition * uScale, 1.0);
}