#version 430 core

in float vPositionX;

layout(std430, binding = 0) readonly buffer Colors
{
    vec4 uColors[];
};

out vec4 FragColor;

void main() {
    int count = uColors.length();

    if (count == 0) {
        FragColor = vec4(1.0);
        return;
    }

    float position = (vPositionX + 0.8) / 1.6;

    int index = clamp(int(position * float(count)), 0, count - 1);

    FragColor = uColors[index];
}