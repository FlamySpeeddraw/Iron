#version 330 core

in vec2 vTexCoord;

uniform sampler2D uInputTexture;
uniform float uIntensity = 1.0;

out vec4 FragColor;

void main()
{
    vec4 color = texture(uInputTexture, vTexCoord);

    vec3 inverted = vec3(1.0) - color.rgb;

    vec3 result = mix(
        color.rgb,
        inverted,
        clamp(uIntensity, 0.0, 1.0)
    );

    FragColor = vec4(result, color.a);
}