#version 330 core

layout (location = 0) in vec3 aPosition;

out float vPositionX;

void main()
{
    vPositionX = aPosition.x;

    gl_Position = vec4(aPosition, 1.0);
}