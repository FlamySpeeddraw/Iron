#version 330 core

in float vPositionX;

uniform vec3 uColors[4];

out vec4 FragColor;

void main()
{
    float position = (vPositionX + 0.8) / 1.6;

    int index = clamp(
        int(position * 4.0),
        0,
        3
    );

    FragColor = vec4(uColors[index], 1.0);
}