#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;

out vec4 FragColor;

void main()
{
    FragColor = texture(uInputTexture, vTexCoord);
}