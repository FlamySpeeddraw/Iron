#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform float uRadius = 0.75;
uniform float uSoftness = 0.45;
uniform float uIntensity = 0.8;

out vec4 FragColor;

void main()
{
    vec4 color = texture(
        uInputTexture,
        vTexCoord
    );

    vec2 position = vTexCoord * 2.0 - 1.0;

    float distanceFromCenter = length(position);

    float radius = max(uRadius, 0.0);
    float softness = max(uSoftness, 0.0001);

    float vignette = smoothstep(
        radius,
        radius + softness,
        distanceFromCenter
    );

    float factor = 1.0 - vignette
        * clamp(uIntensity, 0.0, 1.0);

    FragColor = vec4(
        color.rgb * factor,
        color.a
    );
}