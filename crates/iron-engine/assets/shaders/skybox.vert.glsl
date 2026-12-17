#version 330 core

layout(location = 0) in vec3 aPosition;

out vec3 vDirection;

uniform mat4 uView;
uniform mat4 uProjection;

void main() {
    vDirection = aPosition;

    mat4 view = mat4(mat3(uView));

    vec4 position = uProjection * view * vec4(aPosition, 1.0);

    gl_Position = position.xyww;
}