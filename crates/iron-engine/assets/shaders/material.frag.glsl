#version 330 core

in vec2 vTexCoord;

uniform sampler2D uAlbedo;
uniform vec4 uTint;
uniform vec2 uTiling;

out vec4 FragColor;

void main() {
    vec2 uv = vTexCoord * uTiling;

    vec4 albedo = texture(uAlbedo, uv);

    FragColor = albedo * uTint;
}